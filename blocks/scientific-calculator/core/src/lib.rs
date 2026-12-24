//! Scientific calculator core shared by the chat skill block and the web page.
//!
//! The evaluator is intentionally self-contained and wasm-safe: it implements a
//! small Pratt parser, worksheet-style assignments, `ans`, angle modes, and
//! deterministic text/JSON formatting.
//!
//! Numbers are exact fractions for as long as that is possible, and complex
//! `f64` values with an error bound after that. See `Value`.

use num_complex::Complex64;
use serde::Serialize;
use std::collections::BTreeMap;
use std::f64::consts::{E, PI, TAU};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngleUnit {
    Radians,
    Degrees,
    Gradians,
}

impl AngleUnit {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "radians" | "rad" => Ok(Self::Radians),
            "degrees" | "deg" => Ok(Self::Degrees),
            "gradians" | "grad" => Ok(Self::Gradians),
            other => Err(format!("unknown angle_unit '{other}'")),
        }
    }

    /// A whole turn, and the radians in one unit, unless the unit is radians.
    fn turn(self) -> Option<(f64, f64)> {
        match self {
            Self::Radians => None,
            Self::Degrees => Some((360.0, PI / 180.0)),
            Self::Gradians => Some((400.0, PI / 200.0)),
        }
    }

    /// What follows the angle in polar output.
    fn suffix(self) -> &'static str {
        match self {
            Self::Radians => " rad",
            Self::Degrees => "°",
            Self::Gradians => " grad",
        }
    }

    fn to_radians(self, z: Complex64) -> Complex64 {
        match self {
            Self::Radians => z,
            Self::Degrees => z * (PI / 180.0),
            Self::Gradians => z * (PI / 200.0),
        }
    }

    fn from_radians(self, v: Value) -> Value {
        match self.turn() {
            None => v,
            Some((turn, _)) => {
                let z = v.z * (turn / 2.0 / PI);
                let part = |z: f64, err: f64| err * (turn / 2.0 / PI) + 3.0 * half_ulp(z);
                Value::new(
                    z,
                    Complex64::new(part(z.re, v.err.re), part(z.im, v.err.im)),
                )
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notation {
    Auto,
    Fixed,
    Scientific,
    Engineering,
}

impl Notation {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "auto" => Ok(Self::Auto),
            "fixed" => Ok(Self::Fixed),
            "scientific" => Ok(Self::Scientific),
            "engineering" => Ok(Self::Engineering),
            other => Err(format!("unknown notation '{other}'")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComplexForm {
    Rectangular,
    Polar,
}

impl ComplexForm {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "rectangular" => Ok(Self::Rectangular),
            "polar" => Ok(Self::Polar),
            other => Err(format!("unknown complex_form '{other}'")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Json,
}

impl OutputFormat {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "text" => Ok(Self::Text),
            "json" => Ok(Self::Json),
            other => Err(format!("unknown output_format '{other}'")),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Options {
    pub expression: String,
    pub variables: String,
    pub angle_unit: AngleUnit,
    pub precision: usize,
    pub notation: Notation,
    pub complex_form: ComplexForm,
    pub group_digits: bool,
    pub output_format: OutputFormat,
}

impl Options {
    pub fn new(expression: impl Into<String>) -> Self {
        Self {
            expression: expression.into(),
            variables: String::new(),
            angle_unit: AngleUnit::Radians,
            precision: 12,
            notation: Notation::Auto,
            complex_form: ComplexForm::Rectangular,
            group_digits: false,
            output_format: OutputFormat::Text,
        }
    }
}

/// 2^53. Below this, every whole number has its own `f64`.
const MAX_EXACT_F64: f64 = 9_007_199_254_740_992.0;

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        // 64-bit division is much faster, above all in wasm.
        if let (Ok(mut x), Ok(mut y)) = (u64::try_from(a), u64::try_from(b)) {
            while y != 0 {
                (x, y) = (y, x % y);
            }
            return i128::from(x);
        }
        (a, b) = (b, a % b);
    }
    a as i128
}

/// `a * b` as a 256-bit number, high half first.
fn wide_product(a: u128, b: u128) -> (u128, u128) {
    const LOW: u128 = u64::MAX as u128;
    let (a1, a0, b1, b0) = (a >> 64, a & LOW, b >> 64, b & LOW);
    let (low, mid1, mid2) = (a0 * b0, a0 * b1, a1 * b0);
    let mid = (low >> 64) + (mid1 & LOW) + (mid2 & LOW);
    (
        a1 * b1 + (mid1 >> 64) + (mid2 >> 64) + (mid >> 64),
        (low & LOW) | (mid << 64),
    )
}

/// The whole number whose `q`th power is `x`, if there is one.
fn whole_root(x: i128, q: i128) -> Option<i128> {
    if x < 0 || q < 1 {
        return None;
    }
    if x <= 1 || q == 1 {
        return Some(x);
    }
    let q = u32::try_from(q).ok().filter(|q| *q <= 126)?;
    // lo^q <= x < hi^q
    let (mut lo, mut hi) = (1i128, 1i128 << (127 / q + 1));
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        match mid.checked_pow(q) {
            Some(power) if power <= x => lo = mid,
            _ => hi = mid,
        }
    }
    (lo.checked_pow(q) == Some(x)).then_some(lo)
}

/// An exact fraction `n / d` in lowest terms with `d > 0`. This is what a typed
/// number such as `0.1` is, and what `+ - * /` make of such numbers. Every
/// operation gives `None` if the result does not fit, and the caller then goes
/// on with `f64`s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rat {
    n: i128,
    d: i128,
}

impl Rat {
    const ZERO: Self = Self { n: 0, d: 1 };
    const ONE: Self = Self { n: 1, d: 1 };

    /// Without `i128::MIN`, negating cannot overflow.
    fn new(n: i128, d: i128) -> Option<Self> {
        if d == 0 || n == i128::MIN || d == i128::MIN {
            return None;
        }
        let g = gcd(n, d);
        let (n, d) = (n / g, d / g);
        Some(if d < 0 {
            Self { n: -n, d: -d }
        } else {
            Self { n, d }
        })
    }

    fn int(n: i128) -> Option<Self> {
        Self::new(n, 1)
    }

    /// The exact value of a number as typed, such as `12`, `0.57` or `1.5e-3`.
    fn literal(text: &str) -> Option<Self> {
        let (mantissa, exp) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
        let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let digits = format!("{int}{frac}");
        let significant = digits.trim_start_matches('0').trim_end_matches('0');
        if significant.is_empty() {
            return Some(Self::ZERO);
        }
        let dropped = i64::try_from(digits.len() - digits.trim_end_matches('0').len()).ok()?;
        let shift =
            exp.parse::<i64>().ok()?.checked_add(dropped)? - i64::try_from(frac.len()).ok()?;
        let n = significant.parse::<i128>().ok()?;
        let scale = 10i128.checked_pow(u32::try_from(shift.unsigned_abs()).ok()?)?;
        if shift < 0 {
            Self::new(n, scale)
        } else {
            Self::int(n.checked_mul(scale)?)
        }
    }

    fn whole(self) -> Option<i128> {
        (self.d == 1).then_some(self.n)
    }

    fn is_zero(self) -> bool {
        self.n == 0
    }

    fn neg(self) -> Self {
        Self {
            n: -self.n,
            d: self.d,
        }
    }

    fn abs(self) -> Self {
        Self {
            n: self.n.abs(),
            d: self.d,
        }
    }

    fn add(self, rhs: Self) -> Option<Self> {
        let g = gcd(self.d, rhs.d);
        let n = self
            .n
            .checked_mul(rhs.d / g)?
            .checked_add(rhs.n.checked_mul(self.d / g)?)?;
        Self::new(n, (self.d / g).checked_mul(rhs.d)?)
    }

    fn sub(self, rhs: Self) -> Option<Self> {
        self.add(rhs.neg())
    }

    fn mul(self, rhs: Self) -> Option<Self> {
        // Reduced crosswise first, so that only a result that does not fit
        // overflows.
        let (g1, g2) = (gcd(self.n, rhs.d), gcd(rhs.n, self.d));
        Self::new(
            (self.n / g1).checked_mul(rhs.n / g2)?,
            (self.d / g2).checked_mul(rhs.d / g1)?,
        )
    }

    /// `None` for a division by zero as well.
    fn div(self, rhs: Self) -> Option<Self> {
        self.mul(Self::new(rhs.d, rhs.n)?)
    }

    fn cmp(self, rhs: Self) -> std::cmp::Ordering {
        if self.n.signum() != rhs.n.signum() {
            return self.n.cmp(&rhs.n);
        }
        let left = wide_product(self.n.unsigned_abs(), rhs.d.unsigned_abs());
        let right = wide_product(rhs.n.unsigned_abs(), self.d.unsigned_abs());
        if self.n < 0 {
            right.cmp(&left)
        } else {
            left.cmp(&right)
        }
    }

    fn floor(self) -> i128 {
        self.n.div_euclid(self.d)
    }

    fn ceil(self) -> i128 {
        -(-self.n).div_euclid(self.d)
    }

    fn trunc(self) -> i128 {
        self.n / self.d
    }

    /// The nearest whole number; a half rounds away from 0.
    fn round(self) -> i128 {
        let (whole, rest) = (self.n.abs() / self.d, self.n.abs() % self.d);
        let whole = if rest >= self.d - rest {
            whole + 1
        } else {
            whole
        };
        if self.n < 0 {
            -whole
        } else {
            whole
        }
    }

    fn powi(self, k: i128) -> Option<Self> {
        if k < 0 {
            return Self::new(self.d, self.n)?.powi(k.checked_neg()?);
        }
        if self.d == 1 && self.n.abs() <= 1 {
            // 1^(10^30) needs no loop.
            let odd = k % 2 == 1;
            return Some(if k == 0 || (self.n == -1 && !odd) {
                Self::ONE
            } else {
                self
            });
        }
        let k = u32::try_from(k).ok()?;
        Self::new(self.n.checked_pow(k)?, self.d.checked_pow(k)?)
    }

    /// The exact `q`th root of a number that is not negative, if it has one.
    fn root(self, q: i128) -> Option<Self> {
        Self::new(whole_root(self.n, q)?, whole_root(self.d, q)?)
    }

    /// The nearest `f64`.
    fn to_f64(self) -> f64 {
        let fits = |x: i128| x.unsigned_abs() <= MAX_EXACT_F64 as u128;
        if self.d == 1 || (fits(self.n) && fits(self.d)) {
            // One rounding at most.
            return self.n as f64 / self.d as f64;
        }
        let (digits, exp, _) = decimal_digits(self.n.unsigned_abs(), self.d.unsigned_abs(), 24);
        let digits: String = digits.iter().map(|d| char::from(b'0' + d)).collect();
        let sign = if self.n < 0 { "-" } else { "" };
        format!("{sign}{digits}e{}", exp + 1 - digits.len() as i32)
            .parse()
            .unwrap_or(self.n as f64 / self.d as f64)
    }

    /// Whether `to_f64` is the number itself.
    fn is_f64(self) -> bool {
        // 53 bits, times or over a power of two.
        let n = self.n.unsigned_abs();
        let bits = n >> n.trailing_zeros().min(127);
        bits <= MAX_EXACT_F64 as u128 && self.d.count_ones() == 1
    }
}

/// The first `count + 1` significant decimal digits of `n / d`, or fewer if
/// the number ends before that; the power of ten of the first digit; and
/// whether digits other than 0 follow.
fn decimal_digits(n: u128, d: u128, count: usize) -> (Vec<u8>, i32, bool) {
    if n == 0 {
        return (Vec::new(), 0, false);
    }
    let (whole, mut rest) = (n / d, n % d);
    let mut digits: Vec<u8> = Vec::new();
    if whole > 0 {
        digits.extend(whole.to_string().bytes().map(|b| b - b'0'));
    }
    let mut exp = digits.len() as i32 - 1;
    let next = |rest: &mut u128| match rest.checked_mul(10) {
        Some(scaled) => {
            *rest = scaled % d;
            (scaled / d) as u8
        }
        // Ten additions stay within 128 bits: `rest < d < 2^127`.
        None => {
            let (mut digit, mut sum) = (0u8, 0u128);
            for _ in 0..10 {
                sum += *rest;
                if sum >= d {
                    sum -= d;
                    digit += 1;
                }
            }
            *rest = sum;
            digit
        }
    };
    while digits.is_empty() {
        match next(&mut rest) {
            0 => exp -= 1,
            digit => digits.push(digit),
        }
    }
    while digits.len() <= count && rest != 0 {
        digits.push(next(&mut rest));
    }
    let kept = digits.len().min(count + 1);
    let more = rest != 0 || digits[kept..].iter().any(|digit| *digit != 0);
    digits.truncate(kept);
    (digits, exp, more)
}

/// An exact complex number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Exact {
    re: Rat,
    im: Rat,
}

impl Exact {
    const ZERO: Self = Self::real(Rat::ZERO);

    const fn real(re: Rat) -> Self {
        Self { re, im: Rat::ZERO }
    }

    fn add(self, rhs: Self) -> Option<Self> {
        Some(Self {
            re: self.re.add(rhs.re)?,
            im: self.im.add(rhs.im)?,
        })
    }

    fn mul(self, rhs: Self) -> Option<Self> {
        if self.im.is_zero() && rhs.im.is_zero() {
            return Some(Self::real(self.re.mul(rhs.re)?));
        }
        Some(Self {
            re: self.re.mul(rhs.re)?.sub(self.im.mul(rhs.im)?)?,
            im: self.re.mul(rhs.im)?.add(self.im.mul(rhs.re)?)?,
        })
    }

    /// `None` for a division by zero as well.
    fn div(self, rhs: Self) -> Option<Self> {
        if rhs.im.is_zero() {
            return Some(Self {
                re: self.re.div(rhs.re)?,
                im: self.im.div(rhs.re)?,
            });
        }
        let size = rhs.re.mul(rhs.re)?.add(rhs.im.mul(rhs.im)?)?;
        let top = self.mul(Self {
            re: rhs.re,
            im: rhs.im.neg(),
        })?;
        Some(Self {
            re: top.re.div(size)?,
            im: top.im.div(size)?,
        })
    }

    fn powi(self, k: i128) -> Option<Self> {
        if self.im.is_zero() {
            return Some(Self::real(self.re.powi(k)?));
        }
        if k < 0 {
            return Self::real(Rat::ONE).div(self.powi(k.checked_neg()?)?);
        }
        let (mut result, mut base, mut k) = (Self::real(Rat::ONE), self, k);
        loop {
            if k % 2 == 1 {
                result = result.mul(base)?;
            }
            k /= 2;
            if k == 0 {
                return Some(result);
            }
            base = base.mul(base)?;
        }
    }
}

/// A result. `exact` is the number itself, if that is known: typed numbers
/// are, and so is what `+ - * /`, whole powers, `floor` and the like make of
/// them, as long as numerator and denominator fit an `i128`. Then `0.1 + 0.2`
/// is 3/10 and nothing has to be guessed.
///
/// `z` is the nearest `f64`, which is all there is after `sin`, `sqrt(2)` or
/// `pi`. `err` then bounds how far rounding may have moved `z` from the true
/// value. It tells `floor(e^ln(5))`, where 4.999999999999999 stands for 5, from
/// `floor(4.999999999999999)`.
#[derive(Debug, Clone, Copy)]
struct Value {
    z: Complex64,
    /// Error bounds of the real and the imaginary part.
    err: Complex64,
    exact: Option<Exact>,
}

impl Value {
    /// A value that is only known as an `f64`. One that came out as 0 counts
    /// as exactly 0, so that a small number added to it is not taken for its
    /// rounding error, as in `sin(pi)+1e-16`.
    ///
    /// Adding `0.0` turns `-0.0` into `0.0`. The sign of a zero imaginary part
    /// picks the branch of `ln`, `^` and friends, so it must never depend on
    /// how a real number was typed.
    fn new(z: Complex64, err: Complex64) -> Self {
        if z == Complex64::new(0.0, 0.0) {
            return Self::exact(Exact::ZERO);
        }
        // A bound that is not a number says that nothing is known.
        let bound = |x: f64, e: f64| match e {
            _ if x == 0.0 => 0.0,
            e if e >= 0.0 => e,
            _ => f64::INFINITY,
        };
        Self {
            z: Complex64::new(z.re + 0.0, z.im + 0.0),
            err: Complex64::new(bound(z.re, err.re), bound(z.im, err.im)),
            exact: None,
        }
    }

    fn exact(exact: Exact) -> Self {
        let bound = |part: Rat, x: f64| {
            if part.is_f64() {
                0.0
            } else {
                1.01 * half_ulp(x)
            }
        };
        let z = Complex64::new(exact.re.to_f64(), exact.im.to_f64());
        Self {
            z,
            err: Complex64::new(bound(exact.re, z.re), bound(exact.im, z.im)),
            exact: Some(exact),
        }
    }

    fn rat(x: Rat) -> Self {
        Self::exact(Exact::real(x))
    }

    fn int(n: i128) -> Self {
        Rat::int(n).map_or_else(|| Self::real(n as f64, 0.0), Self::rat)
    }

    /// `x`, rounded to an `f64` after an error of at most `err`.
    fn real(x: f64, err: f64) -> Self {
        Self::new(
            Complex64::new(x, 0.0),
            Complex64::new(err + half_ulp(x), 0.0),
        )
    }

    /// `z` with an error of at most `err` in each part.
    fn complex(z: Complex64, err: f64) -> Self {
        Self::new(z, Complex64::new(err, err))
    }

    /// The result of `floor` and friends, which is a whole number by definition.
    fn whole(x: f64) -> Self {
        if x.abs() <= MAX_EXACT_F64 {
            Self::int(x as i128)
        } else {
            Self::real(x, 0.0)
        }
    }

    /// The exact value, if it is known and real.
    fn rational(self) -> Option<Rat> {
        self.exact.filter(|e| e.im.is_zero()).map(|e| e.re)
    }

    fn is_real(self) -> bool {
        self.z.im == 0.0
    }

    /// Not a pole such as tan(90°), which is the only infinite value there is.
    fn is_finite(self) -> bool {
        self.z.re.is_finite() && self.z.im.is_finite()
    }

    /// A number that is not 0, but too close to it for an `f64`, such as
    /// `1e-200^2`. All that can be done with it is to add it to a number that
    /// it does not change: `1 + 1e-200^2` is 1 to 400 places. Anything else
    /// is an error, because a 0 in its place would be a wrong answer.
    ///
    /// It is the one value whose `z` is 0 without being exactly 0.
    fn tiny() -> Self {
        let zero = Complex64::new(0.0, 0.0);
        Self {
            z: zero,
            err: zero,
            exact: None,
        }
    }

    fn is_tiny(self) -> bool {
        self.exact.is_none() && self.z == Complex64::new(0.0, 0.0)
    }

    /// `self`, unless it left the range of an `f64`. `nonzero` says that the
    /// true value cannot be 0, so that a 0 here is a number too small to hold.
    fn in_range(self, nonzero: bool) -> Result<Self, String> {
        if !self.is_finite() {
            Err(UNDEFINED.into())
        } else if nonzero && self.z.norm() < f64::MIN_POSITIVE {
            Ok(Self::tiny())
        } else {
            Ok(self)
        }
    }

    /// The real part, moved to the nearest multiple of `1/parts` if rounding
    /// alone can explain the difference. Only for values that are not exact.
    fn settled(self, parts: f64) -> f64 {
        let x = self.z.re;
        let near = (x * parts).round() / parts;
        let tolerance = self.err.re.min(1e-12 * x.abs().max(1.0)).min(0.5 / parts);
        if (x - near).abs() <= tolerance {
            near
        } else {
            x
        }
    }

    /// How much the error of `self` can change `f(self)`, which is `z`. This
    /// follows from how much `f` changes close by, in the direction of each
    /// part that has an error: a typed `2.1i` is not moved off the imaginary
    /// axis, where `asinh` and `atan` have their branch cuts.
    fn spread(self, z: Complex64, f: impl Fn(Complex64) -> Complex64) -> f64 {
        // Wide enough that rounding `z + step` does not matter.
        const STEPS: f64 = 16.0;
        if self.err.norm().is_infinite() {
            return f64::INFINITY;
        }
        let along = |step: Complex64| {
            if step == Complex64::new(0.0, 0.0) {
                return 0.0;
            }
            // `max` skips NaN, from a step out of the domain.
            [step, -step].iter().fold(0.0, |most: f64, step| {
                most.max((f(self.z + step) - z).norm() / STEPS)
            })
        };
        along(Complex64::new(self.err.re * STEPS, 0.0))
            + along(Complex64::new(0.0, self.err.im * STEPS))
    }

    fn apply(self, f: impl Fn(Complex64) -> Complex64) -> Self {
        let z = f(self.z);
        let own = if self.is_real() && z.im == 0.0 {
            4.0 * half_ulp(z.re)
        } else {
            4.0 * f64::EPSILON * (z.norm() + self.z.norm().min(1.0))
        };
        Self::complex(z, self.spread(z, f) + own)
    }

    /// `op` on two exact values, if both are and the result still is.
    fn both_exact(self, rhs: Self, op: impl FnOnce(Exact, Exact) -> Option<Exact>) -> Option<Self> {
        op(self.exact?, rhs.exact?).map(Self::exact)
    }

    fn neg(self) -> Self {
        if self.is_tiny() {
            return self;
        }
        match self.exact {
            Some(e) => Self::exact(Exact {
                re: e.re.neg(),
                im: e.im.neg(),
            }),
            None => Self::new(-self.z, self.err),
        }
    }

    fn add(self, rhs: Self) -> Result<Self, String> {
        if let Some(v) = self.both_exact(rhs, Exact::add) {
            return Ok(v);
        }
        let part = |a: f64, b: f64, err: f64| {
            let err = err + half_ulp(a + b);
            (drop_residue(a + b, err), err)
        };
        let (re, re_err) = part(self.z.re, rhs.z.re, self.err.re + rhs.err.re);
        let (im, im_err) = part(self.z.im, rhs.z.im, self.err.im + rhs.err.im);
        Self::new(Complex64::new(re, im), Complex64::new(re_err, im_err)).in_range(false)
    }

    fn mul(self, rhs: Self) -> Result<Self, String> {
        if let Some(v) = self.both_exact(rhs, Exact::mul) {
            return Ok(v);
        }
        let product = if self.is_real() && rhs.is_real() {
            let (a, b) = (self.err.re, rhs.err.re);
            let err = self.z.re.abs() * b + rhs.z.re.abs() * a + a * b;
            Self::real(self.z.re * rhs.z.re, err)
        } else {
            Self::new(
                self.z * rhs.z,
                product_err(self.z, self.err, rhs.z, rhs.err),
            )
        };
        let zero = Complex64::new(0.0, 0.0);
        product.in_range(self.z != zero && rhs.z != zero)
    }

    fn div(self, rhs: Self) -> Result<Self, String> {
        let zero = Complex64::new(0.0, 0.0);
        if rhs.z == zero {
            return Err(DIVISION_BY_ZERO.into());
        }
        self.quotient(rhs).in_range(self.z != zero)
    }

    /// `self / rhs`, infinite if `rhs` is 0: the pole of `tan` and friends.
    fn quotient(self, rhs: Self) -> Self {
        if let Some(v) = self.both_exact(rhs, Exact::div) {
            return v;
        }
        // Negative, and so unknown, if the divisor could as well be 0.
        let bound =
            |size: f64| (self.err.norm() + size * rhs.err.norm()) / (rhs.z.norm() - rhs.err.norm());
        if self.is_real() && rhs.is_real() {
            let x = self.z.re / rhs.z.re;
            return Self::real(x, bound(x.abs()));
        }
        let size = rhs.z.norm_sqr();
        if !size.is_normal() || 2.0 * rhs.err.norm() >= rhs.z.norm() {
            // The squared size of the divisor over- or underflowed, or the
            // divisor is hardly known.
            let z = self.z.fdiv(rhs.z);
            return Self::complex(z, bound(z.norm()) + 4.0 * f64::EPSILON * z.norm());
        }
        // a / b = a * conj(b) / |b|^2, with an error for each part.
        let z = self.z / rhs.z;
        let top = product_err(self.z, self.err, rhs.z.conj(), rhs.err);
        let below = 2.0 * (rhs.z.re.abs() * rhs.err.re + rhs.z.im.abs() * rhs.err.im) / size
            + 2.0 * f64::EPSILON;
        let part = |top: f64, x: f64| top / size + x.abs() * below;
        Self::new(z, Complex64::new(part(top.re, z.re), part(top.im, z.im)))
    }

    /// Remainder with the sign of the first number.
    fn rem(self, rhs: Self, name: &str) -> Result<Self, String> {
        let (a, b) = (real_arg(self, name)?, real_arg(rhs, name)?);
        if b == 0.0 {
            return Err(DIVISION_BY_ZERO.into());
        }
        let exact = |a: Rat, b: Rat| a.sub(b.mul(Rat::int(a.div(b)?.trunc())?)?);
        if let Some(rest) = self
            .rational()
            .zip(rhs.rational())
            .and_then(|(a, b)| exact(a, b))
        {
            return Ok(Self::rat(rest));
        }
        // e^ln(3) % 3 is 0, although the f64 falls a little short of 3.
        let times = (a / b).round();
        let err = self.err.re + times.abs() * rhs.err.re;
        // Known to within a whole divisor or so: any remainder is possible.
        if 2.0 * err >= b.abs() {
            return Err(format!(
                "{name} needs exact numbers to find a remainder, and these are too large to be known exactly (the limit is about 38 digits)"
            ));
        }
        if times != 0.0 && err < 1e-3 * b.abs() && times.mul_add(-b, a).abs() <= err {
            return Ok(Self::int(0));
        }
        Ok(Self::real(a % b, err))
    }

    /// Principal value of `self ^ rhs`.
    fn pow(self, rhs: Self) -> Result<Self, String> {
        let zero = Complex64::new(0.0, 0.0);
        if self.z == zero && rhs.z.re < 0.0 {
            return Err(DIVISION_BY_ZERO.into());
        }
        if self.z == zero && rhs.z.re > 0.0 {
            return Ok(Self::int(0));
        }
        if let Some(v) = self.exact_power(rhs) {
            return Ok(v);
        }
        let (base, exp) = (self.snap()(self.z), rhs.z);
        let z = power(base, exp);
        let size = z.norm();
        let mut err = Self::new(base, self.err).spread(z, |z| power(z, exp))
            + rhs.spread(z, |z| power(base, z))
            + 4.0 * half_ulp(size);
        if z.im != 0.0 {
            let (r, theta) = base.to_polar();
            err += 2.0 * f64::EPSILON * size * exp.norm() * (r.ln().abs() + theta.abs());
        }
        let clean = |part: f64| match drop_residue(part / size, err / size) {
            0.0 => 0.0,
            _ => part,
        };
        let result = if z.im == 0.0 || !size.is_normal() {
            Self::complex(z, err)
        } else {
            Self::complex(Complex64::new(clean(z.re), clean(z.im)), err)
        };
        result.in_range(self.z != zero)
    }

    /// What puts a negative real number with a noisy imaginary part back on
    /// the real axis, so that the noise does not choose the branch of `ln` and
    /// `^`. An exact number has no noise.
    fn snap(self) -> impl Fn(Complex64) -> Complex64 + Copy {
        let (exact, err) = (self.exact.is_some(), self.err.im);
        move |z| {
            if !exact && z.re < 0.0 && is_noise(z.im, err, z.re) {
                Complex64::new(z.re, 0.0)
            } else {
                z
            }
        }
    }

    /// `self ^ rhs` where that is a fraction again: a whole power, or a root
    /// that comes out even, as in `0.25^0.5` or `8^(2/3)`.
    fn exact_power(self, rhs: Self) -> Option<Self> {
        let (base, exp) = (self.exact?, rhs.rational()?);
        if exp.d == 1 {
            return base.powi(exp.n).map(Self::exact);
        }
        // A negative base has a complex principal value.
        let base = self.rational().filter(|base| base.n >= 0)?;
        base.root(exp.d)?.powi(exp.n).map(Self::rat)
    }
}

/// How far each part of `a * b` can be off, given how far the parts of `a`
/// and `b` can be. A small part next to a large one keeps its own digits.
fn product_err(a: Complex64, a_err: Complex64, b: Complex64, b_err: Complex64) -> Complex64 {
    // One product of two parts, and its rounding.
    let term = |p: f64, q: f64, p_err: f64, q_err: f64| {
        p.abs() * q_err + q.abs() * p_err + p_err * q_err + f64::EPSILON * (p * q).abs()
    };
    Complex64::new(
        term(a.re, b.re, a_err.re, b_err.re) + term(a.im, b.im, a_err.im, b_err.im),
        term(a.re, b.im, a_err.re, b_err.im) + term(a.im, b.re, a_err.im, b_err.re),
    )
}

const TEN: Rat = Rat { n: 10, d: 1 };
const TWO: Rat = Rat { n: 2, d: 1 };

const DIVISION_BY_ZERO: &str = "result is undefined: division by zero";

/// Principal value of `base ^ exp`.
fn power(base: Complex64, exp: Complex64) -> Complex64 {
    if exp.im == 0.0 {
        let whole = exp.re.fract() == 0.0;
        if base.im == 0.0 && (base.re >= 0.0 || whole) {
            return Complex64::new(base.re.powf(exp.re), 0.0);
        }
        if whole && exp.re.abs() <= 1024.0 {
            let power = base.powu(exp.re.abs() as u32);
            if exp.re >= 0.0 {
                return power;
            }
            // If it overflowed, the formula below still finds 1 / power.
            if power.is_finite() {
                return Value::int(1).quotient(Value::complex(power, 0.0)).z;
            }
        }
    }
    let (r, theta) = base.to_polar();
    let size = r.powf(exp.re) * (-exp.im * theta).exp();
    let angle = exp.re * theta + exp.im * r.ln();
    Complex64::new(size * angle.cos(), size * angle.sin())
}

/// The most that rounding to the `f64` `x` can have changed a number.
fn half_ulp(x: f64) -> f64 {
    let x = x.abs();
    if x == f64::MAX {
        (x - f64::from_bits(x.to_bits() - 1)) / 2.0
    } else if x.is_finite() {
        (f64::from_bits(x.to_bits() + 1) - x) / 2.0
    } else {
        0.0
    }
}

/// `0` if `x` is no larger than its error bound `err`, as in `0.1 + 0.2 - 0.3`
/// or `sin(pi)`. The fixed limit keeps real differences between large numbers.
fn drop_residue(x: f64, err: f64) -> f64 {
    if x.abs() < 5e-13 && x.abs() <= err {
        0.0
    } else {
        x
    }
}

/// Whether `part` of a complex number, known to within `err`, is rounding
/// noise next to the `other` part: far smaller, and no better known than its
/// own size. A typed `-1 - 1e-20i` is not noise.
fn is_noise(part: f64, err: f64, other: f64) -> bool {
    part.abs() <= 1e-14 * other.abs() && part.abs() <= 64.0 * err
}

#[derive(Debug, Serialize)]
struct JsonLine {
    input: String,
    result: String,
    real: f64,
    imaginary: f64,
}

#[derive(Debug, Serialize)]
struct JsonOutput {
    results: Vec<JsonLine>,
    variables: BTreeMap<String, String>,
}

/// Backwards-compatible single-expression entry point used by the scaffold and
/// a few generated examples.
pub fn run(input: &str) -> Result<String, String> {
    evaluate(Options::new(input))
}

pub fn evaluate(opts: Options) -> Result<String, String> {
    if !(1..=200).contains(&opts.precision) {
        return Err("precision must be between 1 and 200 significant digits".into());
    }
    let length = opts.expression.chars().count() + opts.variables.chars().count();
    if length > MAX_INPUT {
        return Err(format!(
            "input is too long: {length} characters (the limit is {MAX_INPUT})"
        ));
    }

    let mut vars = builtin_vars();
    for (line, stmt) in statements(&opts.variables) {
        eval_statement(stmt, &mut vars, opts.angle_unit)
            .map_err(|e| format!("variables, {}: {e}", place(line, stmt)))?;
    }

    let mut lines = Vec::new();
    let worksheet = statements(&opts.expression).nth(1).is_some();
    for (line, stmt) in statements(&opts.expression) {
        let (input, value) = eval_statement(stmt, &mut vars, opts.angle_unit).map_err(|e| {
            if worksheet {
                format!("{}: {e}", place(line, stmt))
            } else {
                e
            }
        })?;
        vars.insert("ans".to_string(), value);
        lines.push((input, value));
    }
    if lines.is_empty() {
        return Err("expression is empty".into());
    }

    let mut formatted_vars = BTreeMap::new();
    for (k, v) in vars
        .iter()
        .filter(|(k, _)| k.as_str() != "ans" && !CONSTANTS.contains(&k.as_str()))
    {
        formatted_vars.insert(k.clone(), format_value(*v, &opts));
    }

    match opts.output_format {
        OutputFormat::Text => {
            let rendered: Vec<String> = lines
                .into_iter()
                .map(|(input, value)| {
                    let out = format_value(value, &opts);
                    if input.contains('=') {
                        format!("{input} -> {out}")
                    } else {
                        out
                    }
                })
                .collect();
            Ok(rendered.join("\n"))
        }
        OutputFormat::Json => {
            let results = lines
                .into_iter()
                .map(|(input, value)| {
                    let (real, imaginary) = json_parts(value);
                    JsonLine {
                        input,
                        result: format_value(value, &opts),
                        real,
                        imaginary,
                    }
                })
                .collect();
            serde_json::to_string_pretty(&JsonOutput {
                results,
                variables: formatted_vars,
            })
            .map_err(|e| format!("json encode failed: {e}"))
        }
    }
}

fn builtin_vars() -> BTreeMap<String, Value> {
    BTreeMap::from([
        ("pi".to_string(), Value::real(PI, 0.0)),
        ("π".to_string(), Value::real(PI, 0.0)),
        ("e".to_string(), Value::real(E, 0.0)),
        ("tau".to_string(), Value::real(TAU, 0.0)),
        (
            "phi".to_string(),
            Value::real((1.0 + 5.0_f64.sqrt()) / 2.0, f64::EPSILON),
        ),
        (
            "i".to_string(),
            Value::exact(Exact {
                re: Rat::ZERO,
                im: Rat::ONE,
            }),
        ),
    ])
}

/// The statements that are not blank, each with its line number.
fn statements(s: &str) -> impl Iterator<Item = (usize, &str)> {
    s.split('\n')
        .enumerate()
        .flat_map(|(i, line)| line.split(';').map(move |stmt| (i + 1, stmt.trim())))
        .filter(|(_, stmt)| !stmt.is_empty())
}

/// Names a statement in an error message.
fn place(line: usize, stmt: &str) -> String {
    format!("line {line} ('{}')", shorten(stmt))
}

/// Input as quoted in an error message.
fn shorten(s: &str) -> String {
    const SHOWN: usize = 40;
    let mut shown: String = s.chars().take(SHOWN).collect();
    if s.chars().nth(SHOWN).is_some() {
        shown.push('…');
    }
    shown
}

fn eval_statement(
    stmt: &str,
    vars: &mut BTreeMap<String, Value>,
    angle: AngleUnit,
) -> Result<(String, Value), String> {
    if let Some((name, rhs)) = split_assignment(stmt) {
        if is_reserved(name) {
            return Err(format!("'{name}' is a reserved constant/function name"));
        }
        let value = Parser::new(rhs, vars, angle).parse()?;
        vars.insert(name.to_string(), value);
        Ok((format!("{name} = {rhs}"), value))
    } else {
        Ok((stmt.to_string(), Parser::new(stmt, vars, angle).parse()?))
    }
}

fn split_assignment(stmt: &str) -> Option<(&str, &str)> {
    let idx = stmt.find('=')?;
    if stmt[idx + 1..].contains('=') {
        return None;
    }
    let name = stmt[..idx].trim();
    let rhs = stmt[idx + 1..].trim();
    if rhs.is_empty() || !is_identifier(name) {
        return None;
    }
    Some((name, rhs))
}

fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

const CONSTANTS: [&str; 6] = ["pi", "π", "e", "tau", "phi", "i"];

const FUNCTIONS: [&str; 42] = [
    "sin", "cos", "tan", "sec", "csc", "cot", "asin", "acos", "atan", "atan2", "sinh", "cosh",
    "tanh", "asinh", "acosh", "atanh", "ln", "log", "log2", "sqrt", "cbrt", "root", "pow", "abs",
    "sign", "floor", "ceil", "round", "trunc", "mod", "min", "max", "hypot", "gcd", "lcm", "ncr",
    "npr", "fact", "re", "im", "arg", "conj",
];

/// Capital `E` and `I` stay free, for example for energy and current. So do
/// capitalized function names, which a call `f(x)` cannot confuse.
fn is_reserved(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    let constant = lower == "ans" || CONSTANTS.contains(&lower.as_str());
    (constant && (s.len() > 1 || s == lower)) || FUNCTIONS.contains(&s)
}

/// What to type instead of a function name other calculators use.
fn spelling_hint(name: &str) -> Option<&'static str> {
    Some(match name {
        "exp" => "use e^x",
        "log10" | "lg" => "use log(x), which is base 10",
        "arcsin" => "use asin(x)",
        "arccos" => "use acos(x)",
        "arctan" => "use atan(x)",
        "arcsinh" | "arsinh" => "use asinh(x)",
        "arccosh" | "arcosh" => "use acosh(x)",
        "arctanh" | "artanh" => "use atanh(x)",
        "sgn" => "use sign(x)",
        "factorial" => "use fact(n) or n!",
        "comb" | "choose" | "nck" => "use ncr(n, k)",
        "perm" | "npk" => "use npr(n, k)",
        _ => return None,
    })
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64, Option<Rat>),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Percent,
    Bang,
    LParen,
    RParen,
    Comma,
    End,
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let symbol = match self {
            Token::Num(n, _) => return write!(f, "{n}"),
            Token::Ident(name) => return write!(f, "'{name}'"),
            Token::End => return write!(f, "the end of the expression"),
            Token::Plus => '+',
            Token::Minus => '-',
            Token::Star => '*',
            Token::Slash => '/',
            Token::Caret => '^',
            Token::Percent => '%',
            Token::Bang => '!',
            Token::LParen => '(',
            Token::RParen => ')',
            Token::Comma => ',',
        };
        write!(f, "'{symbol}'")
    }
}

struct Lexer<'a> {
    s: &'a str,
    /// Where the last token starts and ends.
    start: usize,
    i: usize,
    /// Where the token before it ends.
    before: usize,
}

impl<'a> Lexer<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            s,
            start: 0,
            i: 0,
            before: 0,
        }
    }

    fn next(&mut self) -> Result<Token, String> {
        self.before = self.i;
        self.skip_ws();
        self.start = self.i;
        let rest = &self.s[self.i..];
        let Some(c) = rest.chars().next() else {
            return Ok(Token::End);
        };
        match c {
            '+' => {
                self.i += 1;
                Ok(Token::Plus)
            }
            '-' | '−' => {
                self.i += c.len_utf8();
                Ok(Token::Minus)
            }
            '*' if rest.starts_with("**") => Err("use ^ for powers, not **: 2^3".into()),
            '*' | '×' => {
                self.i += c.len_utf8();
                Ok(Token::Star)
            }
            '/' | '÷' => {
                self.i += c.len_utf8();
                Ok(Token::Slash)
            }
            '^' => {
                self.i += 1;
                Ok(Token::Caret)
            }
            '%' => {
                self.i += 1;
                Ok(Token::Percent)
            }
            '!' => {
                self.i += 1;
                Ok(Token::Bang)
            }
            '(' => {
                self.i += 1;
                Ok(Token::LParen)
            }
            ')' => {
                self.i += 1;
                Ok(Token::RParen)
            }
            ',' => {
                self.i += 1;
                Ok(Token::Comma)
            }
            '0'..='9' | '.' => self.number(),
            c if c.is_alphabetic() || c == '_' || c == 'π' => self.ident(),
            _ => {
                let hint = match c {
                    '√' => ": use sqrt(x)",
                    '|' => ": use abs(x)",
                    '°' => ": leave it out and set the angle unit to degrees",
                    '²' | '³' => ": use ^2 or ^3",
                    '[' | ']' | '{' | '}' => ": use round brackets ( )",
                    '=' => &self.equals_hint(),
                    _ => "",
                };
                let position = self.s[..self.i].chars().count() + 1;
                Err(format!(
                    "unexpected character '{c}' at position {position}{hint}"
                ))
            }
        }
    }

    /// What to do about a `=` that does not assign anything.
    fn equals_hint(&self) -> String {
        // `2+2=` and `2+2=?` ask for the result, as on a pocket calculator.
        let body = self
            .s
            .trim_end_matches(|c: char| c.is_whitespace() || c == '=' || c == '?');
        if body.is_empty() || !self.s[body.len()..].contains('=') {
            ": it only assigns a value to a plain a-z name, as in x = 5".into()
        } else if is_identifier(body) && !is_reserved(body) {
            let name = shorten(body);
            format!(": write a value after it, as in {name} = 5, or only {name} to see its value")
        } else {
            format!(": leave out the = at the end and write {}", shorten(body))
        }
    }

    fn skip_ws(&mut self) {
        while let Some(c) = self.s[self.i..].chars().next() {
            if c.is_whitespace() {
                self.i += c.len_utf8();
            } else {
                break;
            }
        }
    }

    fn number(&mut self) -> Result<Token, String> {
        let start = self.i;
        let mut seen_digit = false;
        while let Some(c) = self.s[self.i..].chars().next() {
            if c.is_ascii_digit() {
                seen_digit = true;
                self.i += 1;
            } else if c == '.' {
                self.i += 1;
            } else {
                break;
            }
        }
        if let Some(c) = self.s[self.i..].chars().next() {
            if c == 'e' || c == 'E' {
                let save = self.i;
                self.i += 1;
                if let Some(sign) = self.s[self.i..].chars().next() {
                    if sign == '+' || sign == '-' {
                        self.i += 1;
                    }
                }
                let before = self.i;
                while let Some(d) = self.s[self.i..].chars().next() {
                    if d.is_ascii_digit() {
                        self.i += 1;
                    } else {
                        break;
                    }
                }
                if before == self.i {
                    self.i = save;
                }
            }
        }
        if !seen_digit {
            return Err("a '.' needs digits next to it, as in 0.5".into());
        }
        let text = &self.s[start..self.i];
        let n = text
            .parse::<f64>()
            .map_err(|_| format!("invalid number '{text}'"))?;
        let exact = Rat::literal(text);
        // An f64 cannot hold these, and neither infinity nor 0 would do.
        if n.is_infinite() {
            return Err(format!(
                "{} is too large: numbers above 1.8e308 cannot be used",
                shorten(text)
            ));
        }
        if n < f64::MIN_POSITIVE && exact != Some(Rat::ZERO) {
            return Err(format!(
                "{} is too small: numbers closer to 0 than 2.2e-308 cannot be used",
                shorten(text)
            ));
        }
        Ok(Token::Num(n, exact))
    }

    fn ident(&mut self) -> Result<Token, String> {
        let start = self.i;
        while let Some(c) = self.s[self.i..].chars().next() {
            if c.is_alphanumeric() || c == '_' || c == 'π' {
                self.i += c.len_utf8();
            } else {
                break;
            }
        }
        Ok(Token::Ident(self.s[start..self.i].to_string()))
    }
}

/// Whether the `%` between `left` and `right` looks like a percent sign, as in
/// `20% + 5`, `100 - 20%-5` or `50% 200`. The remainder `7 % -3` is spaced like
/// an operation on the number -3.
fn reads_as_percent(left: &str, right: &str) -> bool {
    let next = right.trim_start();
    let space_before = left.ends_with(char::is_whitespace);
    let space_after = next.len() < right.len();
    if let Some(operand) = next.strip_prefix(['-', '−']) {
        !(space_before && space_after) || operand.starts_with(char::is_whitespace)
    } else {
        next.starts_with('+') || (space_after && !space_before)
    }
}

/// The error for a `%` that follows `token`, which was typed as `text`.
fn percent_error(token: &Token, text: &str) -> String {
    let instead = match token {
        Token::Num(..) | Token::Ident(_) => {
            let n = shorten(text);
            format!("write {n}/100 for {n} percent, or 200*{n}/100 for {n} percent of 200")
        }
        _ => "divide by 100 for percent".into(),
    };
    format!("% means modulo (the remainder), not percent: {instead}")
}

/// How many brackets, signs, powers and operators may be open at once. The CLI's
/// wasm runtime traps at about 1006 nested `expr` calls.
const MAX_NESTING: usize = 1000;

/// Characters in the expression and the variables together. The slowest input of
/// this length takes a few seconds.
const MAX_INPUT: usize = 100_000;

const UNDEFINED: &str =
    "result is undefined or too large: check for a division by zero or a value above 1.8e308";

const TOO_SMALL: &str =
    "result is too small: it is not 0, but closer to 0 than 2.2e-308, the smallest number this calculator holds";

#[derive(Clone, Copy, PartialEq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Pow,
}

/// `a op b`. A pole such as tan(90°) is infinite, and the only use for it is
/// as a divisor: 1/tan(90°) is 0. Anything else would have to guess its sign.
fn binary(op: Op, a: Value, b: Value) -> Result<Value, String> {
    if a.is_tiny() || b.is_tiny() {
        // The sum is the other number, which is no longer exact.
        let sum = |v: Value| {
            if v.z == Complex64::new(0.0, 0.0) {
                Value::tiny()
            } else {
                Value::new(v.z, v.err)
            }
        };
        return match op {
            Op::Add => Ok(sum(if a.is_tiny() { b } else { a })),
            Op::Sub => Ok(sum(if a.is_tiny() { b.neg() } else { a })),
            _ => Err(TOO_SMALL.into()),
        };
    }
    if !a.is_finite() || !b.is_finite() {
        return if op == Op::Div && a.is_finite() && !b.z.is_nan() {
            Ok(Value::int(0))
        } else {
            Err(UNDEFINED.into())
        };
    }
    match op {
        Op::Add => a.add(b),
        Op::Sub => a.add(b.neg()),
        Op::Mul => a.mul(b),
        Op::Div => a.div(b),
        Op::Rem => a.rem(b, "%"),
        Op::Pow => a.pow(b),
    }
}

/// The error for arguments that look like one number with thousands commas,
/// if `args`, the arguments as typed, do. `max(1,500)` has to mean two
/// numbers, but nobody types `000` or `050` for a number of its own, and
/// `max(1,500, 2,500)` gives itself away by where its spaces are.
fn comma_groups(name: &str, args: &[&str]) -> Result<(), String> {
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    // What stands before a thousands comma: up to three digits.
    let head = |s: &str| {
        let s = s.strip_prefix(['-', '−', '+']).unwrap_or(s);
        (1..=3).contains(&s.len()) && digits(s) && (s == "0" || !s.starts_with('0'))
    };
    // What follows one: three digits, and perhaps decimals.
    let tail = |s: &str| {
        let (whole, decimals) = s.split_once('.').unwrap_or((s, ""));
        whole.len() == 3 && digits(whole) && digits(decimals)
    };
    let space = char::is_whitespace;
    let spaced = |i: usize| args[i].ends_with(space) || args[i + 1].starts_with(space);
    let commas = 0..args.len().saturating_sub(1);
    let any_spaced = commas.clone().any(spaced);
    let group = |i: &usize| head(args[*i].trim()) && tail(args[*i + 1].trim());
    let zeros = |i: &usize| group(i) && args[*i + 1].trim().starts_with('0');
    let tight = |i: &usize| group(i) && any_spaced && !spaced(*i);
    let (found, advice) = match (commas.clone().find(zeros), commas.clone().find(tight)) {
        (Some(i), _) => (i, ""),
        (None, Some(i)) => (
            i,
            ", or put a space after every comma if these are separate numbers",
        ),
        (None, None) => return Ok(()),
    };
    let (a, b) = (args[found].trim(), args[found + 1].trim());
    Err(format!(
        "'{a},{b}' in {name}(...) looks like one number with a thousands comma: write {a}{b} without the comma{advice}"
    ))
}

struct Parser<'a> {
    lexer: Lexer<'a>,
    cur: Token,
    vars: &'a BTreeMap<String, Value>,
    angle: AngleUnit,
    /// `cur` as typed.
    text: &'a str,
    /// The last two tokens before `cur` and how they were typed, newest first.
    before: [(Token, &'a str); 2],
    depth: usize,
    /// Results that wait for their operator or function, newest last. They
    /// are kept here and not in local variables, so that a level of nesting
    /// takes little of the stack however large a `Value` is.
    values: Vec<Value>,
}

impl<'a> Parser<'a> {
    fn new(s: &'a str, vars: &'a BTreeMap<String, Value>, angle: AngleUnit) -> Self {
        Self {
            lexer: Lexer::new(s),
            cur: Token::End,
            vars,
            angle,
            text: "",
            before: [(Token::End, ""), (Token::End, "")],
            depth: 0,
            values: Vec::new(),
        }
    }

    fn parse(mut self) -> Result<Value, String> {
        self.bump()?;
        self.expr(0)?;
        let value = self.pop();
        match &self.cur {
            Token::End => {}
            Token::Comma => {
                return Err("unexpected ',': commas only separate function arguments, so write 1000 instead of 1,000 and 3.14 instead of 3,14".into())
            }
            Token::RParen => return Err("unexpected ')': it has no matching '('".into()),
            other => return Err(format!("unexpected {other}")),
        }
        if value.is_tiny() {
            return Err(TOO_SMALL.into());
        }
        if !value.is_finite() {
            return Err(UNDEFINED.into());
        }
        Ok(value)
    }

    fn bump(&mut self) -> Result<(), String> {
        let next = self.lexer.next()?;
        let last = std::mem::replace(&mut self.cur, next);
        let [second_last, _] =
            std::mem::replace(&mut self.before, [(last, self.text), (Token::End, "")]);
        self.before[1] = second_last;
        self.text = &self.lexer.s[self.lexer.start..self.lexer.i];
        if let Token::Num(..) = self.cur {
            let n = shorten(self.text);
            match &self.before {
                [(Token::Num(..), last), _] => {
                    return Err(format!(
                        "two numbers in a row ({} and {n}): put an operator between them, or remove the space inside the number",
                        shorten(last)
                    ))
                }
                [(Token::Ident(e), _), (Token::Num(..), first)] if e.eq_ignore_ascii_case("e") => {
                    let first = shorten(first);
                    return Err(format!(
                        "'{first} {e} {n}' is unclear: write {first}e{n} without spaces for a power of ten, or {first}*e*{n} for the constant e"
                    ))
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// The value of a name that is not followed by `(`.
    fn name(&self, name: &str) -> Result<Value, String> {
        let lower = name.to_ascii_lowercase();
        if let Some(value) = self.vars.get(name).or_else(|| self.vars.get(&lower)) {
            return Ok(*value);
        }
        let mut other_case = self
            .vars
            .iter()
            .filter(|(known, _)| known.eq_ignore_ascii_case(name));
        if let (Some((_, value)), None) = (other_case.next(), other_case.next()) {
            return Ok(*value);
        }
        Err(if lower == "ans" {
            "ans has no value yet: it is the result of the previous line".into()
        } else if lower == "mod" {
            "write mod(a, b) or a % b for the remainder".into()
        } else if FUNCTIONS.contains(&lower.as_str()) {
            if self.cur == Token::Caret {
                format!("{lower} needs its argument first: write {lower}(x)^2")
            } else {
                format!("{lower} needs parentheses: {lower}(x)")
            }
        } else if let Some(hint) = spelling_hint(&lower) {
            format!("unknown function '{name}': {hint}")
        } else if name.contains(['²', '³']) {
            format!("unknown name '{name}': use ^2 or ^3 for powers")
        } else {
            format!("unknown variable or constant '{name}'")
        })
    }

    fn call(&self, name: &str, args: &[Value]) -> Result<Value, String> {
        let lower = name.to_ascii_lowercase();
        if FUNCTIONS.contains(&lower.as_str()) {
            return call_fn(&lower, args, self.angle);
        }
        Err(
            if self.vars.contains_key(name) || self.vars.contains_key(&lower) {
                format!("'{name}' is not a function: write {name}*(...) to multiply")
            } else if let Some(hint) = spelling_hint(&lower) {
                format!("unknown function '{name}': {hint}")
            } else {
                format!(
                    "unknown function '{name}'; available: {}",
                    FUNCTIONS.join(", ")
                )
            },
        )
    }

    /// Rejects the current `%` if it looks like a percent sign.
    fn check_modulo(&self) -> Result<(), String> {
        let Lexer { s, start, i, .. } = self.lexer;
        if !reads_as_percent(&s[..start], &s[i..]) {
            return Ok(());
        }
        let (token, text) = &self.before[0];
        Err(percent_error(token, text) + ". For the remainder, write mod(a, b)")
    }

    fn pop(&mut self) -> Value {
        self.values.pop().unwrap_or_else(|| Value::int(0))
    }

    /// Replaces the two newest values with the result of `op` on them.
    #[inline(never)]
    fn apply(&mut self, op: Op) -> Result<(), String> {
        let (b, a) = (self.pop(), self.pop());
        self.values.push(binary(op, a, b)?);
        Ok(())
    }

    /// Replaces the values from `first` on with the result of `name` on them.
    #[inline(never)]
    fn finish_call(&mut self, name: &str, first: usize, typed: &[&str]) -> Result<(), String> {
        comma_groups(name, typed)?;
        let result = self.call(name, &self.values[first..])?;
        self.values.truncate(first);
        self.values.push(result);
        Ok(())
    }

    #[inline(never)]
    fn factorial(&mut self) -> Result<(), String> {
        let n = self.pop();
        self.values.push(factorial_value(n)?);
        Ok(())
    }

    /// Parses an expression and leaves its value as the newest of `values`.
    fn expr(&mut self, min_bp: u8) -> Result<(), String> {
        if self.depth > MAX_NESTING {
            return Err(format!(
                "expression is nested too deeply (limit {MAX_NESTING} levels; every open bracket, sign and operator counts as one)"
            ));
        }
        self.depth += 1;
        let result = self.expr_inner(min_bp);
        self.depth -= 1;
        result?;
        // `min` and `max` would skip a NaN, such as the one from tan(90)*0.
        match self.values.last() {
            Some(v) if v.z.is_nan() => Err(UNDEFINED.into()),
            _ => Ok(()),
        }
    }

    fn expr_inner(&mut self, min_bp: u8) -> Result<(), String> {
        match self.cur.clone() {
            Token::Num(n, exact) => {
                self.bump()?;
                self.values
                    .push(exact.map_or_else(|| Value::real(n, 0.0), Value::rat));
            }
            Token::Ident(name) => {
                self.bump()?;
                if self.cur == Token::LParen {
                    self.bump()?;
                    let first = self.values.len();
                    let source: &'a str = self.lexer.s;
                    let mut typed = Vec::new();
                    if self.cur != Token::RParen {
                        loop {
                            // From the bracket or comma before the argument.
                            let start = self.lexer.before;
                            self.expr(0)?;
                            typed.push(&source[start..self.lexer.start]);
                            if self.cur == Token::Comma {
                                self.bump()?;
                                continue;
                            }
                            break;
                        }
                    }
                    if self.cur != Token::RParen {
                        return Err(format!(
                            "expected ')' after the arguments of {name}, got {}",
                            self.cur
                        ));
                    }
                    self.bump()?;
                    self.finish_call(&name, first, &typed)?;
                } else {
                    let value = self.name(&name)?;
                    self.values.push(value);
                }
            }
            // A sign binds looser than `^` (7) and tighter than `*` (5), so
            // -2^2 is -(2^2) and 2^-3^2 is 2^(-(3^2)).
            Token::Minus => {
                self.bump()?;
                self.expr(7)?;
                if let Some(value) = self.values.last_mut() {
                    *value = value.neg();
                }
            }
            Token::Plus => {
                self.bump()?;
                self.expr(7)?;
            }
            Token::LParen => {
                self.bump()?;
                self.expr(0)?;
                if self.cur != Token::RParen {
                    return Err(format!("expected ')', got {}", self.cur));
                }
                self.bump()?;
            }
            _ if self.before[0].0 == Token::Percent => {
                let (token, text) = &self.before[1];
                return Err(percent_error(token, text));
            }
            other => return Err(format!("expected a number, name or '(', got {other}")),
        }

        loop {
            if should_implicit_multiply(&self.cur) && min_bp <= 5 {
                self.expr(6)?;
                self.apply(Op::Mul)?;
                continue;
            }
            // The operator, how tightly it binds, and what its right side
            // must bind more tightly than.
            let (op, left, right) = match self.cur {
                Token::Bang => {
                    if min_bp > 10 {
                        break;
                    }
                    self.bump()?;
                    self.factorial()?;
                    continue;
                }
                Token::Plus => (Op::Add, 1, 2),
                Token::Minus => (Op::Sub, 1, 2),
                Token::Star => (Op::Mul, 5, 6),
                Token::Slash => (Op::Div, 5, 6),
                Token::Percent => (Op::Rem, 5, 6),
                Token::Caret => (Op::Pow, 7, 7),
                _ => break,
            };
            if left < min_bp {
                break;
            }
            if op == Op::Rem {
                self.check_modulo()?;
            }
            self.bump()?;
            self.expr(right)?;
            self.apply(op)?;
        }
        Ok(())
    }
}

fn should_implicit_multiply(tok: &Token) -> bool {
    matches!(tok, Token::Num(..) | Token::Ident(_) | Token::LParen)
}

fn expect_arity(name: &str, args: &[Value], arities: &[usize]) -> Result<(), String> {
    if arities.contains(&args.len()) {
        return Ok(());
    }
    let expected: Vec<String> = arities.iter().map(usize::to_string).collect();
    let plural = if arities == [1] { "" } else { "s" };
    let hint = if name == "round" {
        "; it rounds to a whole number"
    } else {
        ""
    };
    Err(format!(
        "{name} expects {} argument{plural}, got {}{hint}",
        expected.join(" or "),
        args.len()
    ))
}

fn real_arg(v: Value, name: &str) -> Result<f64, String> {
    // A tiny imaginary part is taken for rounding residue, unless it is exact.
    if v.z.im.abs() > 1e-12 || (v.exact.is_some() && !v.is_real()) {
        Err(format!("{name} expects a real argument"))
    } else {
        Ok(v.z.re)
    }
}

fn real_args(args: &[Value], name: &str) -> Result<Vec<f64>, String> {
    args.iter().map(|v| real_arg(*v, name)).collect()
}

fn int_arg(v: Value, name: &str) -> Result<i128, String> {
    let x = real_arg(v, name)?;
    if let Some(exact) = v.rational() {
        return exact
            .whole()
            .ok_or_else(|| format!("{name} expects an integer"));
    }
    if (x - x.round()).abs() > 1e-12 && v.settled(1.0).fract() != 0.0 {
        return Err(format!("{name} expects an integer"));
    }
    if x.is_nan() || x.abs() >= MAX_EXACT_F64 {
        return Err(format!(
            "{name} needs an exact integer, and this value is too large to be known exactly"
        ));
    }
    Ok(x.round() as i128)
}

/// `f` on the real line where it is defined, else the complex function `g`. The
/// complex formulas lose digits for small arguments, as in `asinh(1e-10)`.
fn real_or(
    z: Complex64,
    defined: impl FnOnce(f64) -> bool,
    f: impl FnOnce(f64) -> f64,
    g: impl FnOnce(Complex64) -> Complex64,
) -> Complex64 {
    if z.im == 0.0 && defined(z.re) {
        Complex64::new(f(z.re), 0.0)
    } else {
        g(z)
    }
}

/// `v`, or exactly 1 or -1 if only rounding keeps it from that. Those are the
/// ends of the real domain of `asin` and others, where a residue would turn
/// into a visible error or an imaginary part.
fn unit_settled(v: Value) -> Value {
    if v.exact.is_none() && v.is_real() && v.settled(1.0).abs() == 1.0 {
        Value::whole(v.settled(1.0))
    } else {
        v
    }
}

/// `atan(z)`, by its series near 0, where the formula in terms of `ln` cancels.
fn complex_atan(z: Complex64) -> Complex64 {
    if z.norm() > 1e-2 {
        return z.atan();
    }
    let s = z * z;
    z * (1.0 - s * (1.0 / 3.0 - s * (1.0 / 5.0 - s * (1.0 / 7.0 - s / 9.0))))
}

/// `asinh(z)`, by its series near 0 for the same reason.
fn complex_asinh(z: Complex64) -> Complex64 {
    if z.norm() > 1e-2 {
        return rotated(z, |z| complex_asin(z, false));
    }
    let s = z * z;
    z * (1.0 - s * (1.0 / 6.0 - s * (3.0 / 40.0 - s * (15.0 / 336.0 - s * (105.0 / 3456.0)))))
}

/// `asin(z)`, or `acos(z)`, by W. Kahan's formulas ("Branch cuts for complex
/// elementary functions", 1987). The textbook `-i ln(iz + sqrt(1 - z^2))`
/// loses every digit for a large `z`, where the two terms cancel. For a real
/// `z` outside -1 to 1 these give the same values as that formula, since the
/// imaginary part of such a `z` is always `+0.0` here.
fn complex_asin(z: Complex64, acos: bool) -> Complex64 {
    let one = Complex64::new(1.0, 0.0);
    let (below, above) = ((one - z).sqrt(), (one + z).sqrt());
    if acos {
        Complex64::new(
            2.0 * below.re.atan2(above.re),
            (above.conj() * below).im.asinh(),
        )
    } else {
        Complex64::new(
            z.re.atan2((below * above).re),
            (below.conj() * above).im.asinh(),
        )
    }
}

/// `tanh(z)`. Far from the imaginary axis it is 1 or -1 to more digits than an
/// `f64` has, while the quotient of `sinh` and `cosh` overflows.
fn complex_tanh(z: Complex64) -> Complex64 {
    if z.re.abs() <= 20.0 {
        // Accurate next to a pole as well, unlike a formula with one sum.
        return z.sinh() / z.cosh();
    }
    let rest = 4.0 * z.im.sin() * z.im.cos() * (-2.0 * z.re.abs()).exp();
    Complex64::new(z.re.signum(), rest)
}

/// `-i * f(i * z)`, which turns `asinh` into `asin` and `atan` into `atanh`.
fn rotated(z: Complex64, f: impl FnOnce(Complex64) -> Complex64) -> Complex64 {
    -Complex64::i() * f(Complex64::i() * z)
}

/// The sine of `twelfths` of a turn, where it is a rational number.
fn exact_sin(twelfths: f64) -> Option<f64> {
    let n = twelfths.rem_euclid(12.0);
    Some(match n {
        0.0 | 6.0 => 0.0,
        1.0 | 5.0 => 0.5,
        3.0 => 1.0,
        7.0 | 11.0 => -0.5,
        9.0 => -1.0,
        _ => return None,
    })
}

fn trig(name: &str, v: Value, angle: AngleUnit) -> Value {
    if !v.is_real() {
        let one = Complex64::new(1.0, 0.0);
        return v.apply(|z| {
            let z = angle.to_radians(z);
            match name {
                "sin" => z.sin(),
                "cos" => z.cos(),
                "tan" => rotated(z, complex_tanh),
                "sec" => one / z.cos(),
                "csc" => one / z.sin(),
                _ => one / rotated(z, complex_tanh),
            }
        });
    }
    // Whole turns are removed first, while the angle is still an exact number
    // of degrees or gradians: sin(10^37°) is sin(280°).
    let exact_rest = v.rational().zip(angle.turn()).and_then(|(x, (turn, _))| {
        let turn = Rat::int(turn as i128)?;
        // At most half a turn either way: a small angle keeps its digits.
        x.sub(turn.mul(Rat::int(x.div(turn)?.round())?)?)
    });
    let (x, input_err, conversion_err, twelfths) = match angle.turn() {
        None => (v.z.re, v.err.re, 0.0, f64::NAN),
        Some((turn, unit)) => {
            let rest = exact_rest.map_or(v, Value::rat);
            let (rest, err) = (rest.z.re % turn, rest.err.re);
            let x = rest * unit;
            (x, err * unit, 3.0 * half_ulp(x), rest * 12.0 / turn)
        }
    };
    // An exact angle is a standard one only if it is one exactly, and then so
    // is the result.
    let standard = match (v.rational(), angle.turn()) {
        (Some(x), None) => Some(if x.is_zero() { 0.0 } else { f64::NAN }),
        (Some(_), Some((turn, _))) => exact_rest.map(|rest| {
            match Rat::new(12, turn as i128).and_then(|part| rest.mul(part)) {
                Some(twelfths) if twelfths.d <= 2 => twelfths.n as f64 / twelfths.d as f64,
                _ => f64::NAN,
            }
        }),
        _ => None,
    };
    let twelfths = standard.unwrap_or(twelfths);
    let exactly = |y: f64| Value::int((2.0 * y) as i128).quotient(Value::int(2));
    let value = |approx: f64, exact: Option<f64>| match exact {
        Some(y) if standard.is_some() => exactly(y),
        Some(y) => Value::complex(Complex64::new(y, 0.0), input_err),
        None => {
            let err = input_err + conversion_err + 2.0 * half_ulp(approx);
            Value::real(drop_residue(approx, err), err)
        }
    };
    let sin = value(x.sin(), exact_sin(twelfths));
    let cos = value(x.cos(), exact_sin(twelfths + 3.0));
    // tan(45) is 1.
    let diagonal = twelfths.rem_euclid(3.0) == 1.5;
    // A zero divisor gives infinity, which is reported as undefined unless a
    // later step makes it finite, as in 1/tan(90).
    match name {
        "sin" => sin,
        "cos" => cos,
        "tan" | "cot" if diagonal => {
            let sign = if twelfths.rem_euclid(6.0) == 1.5 {
                1.0
            } else {
                -1.0
            };
            if standard.is_some() {
                exactly(sign)
            } else {
                Value::complex(Complex64::new(sign, 0.0), 2.0 * input_err)
            }
        }
        "tan" if sin.z.re == 0.0 || cos.z.re == 0.0 => sin.quotient(cos),
        "tan" => {
            let y = x.tan();
            let slope = 1.0 + y * y;
            Value::real(y, (input_err + conversion_err) * slope + 2.0 * half_ulp(y))
        }
        "sec" => Value::int(1).quotient(cos),
        "csc" => Value::int(1).quotient(sin),
        _ => cos.quotient(sin),
    }
}

/// `sqrt(x)` where it is a fraction again, or `i` times one.
fn exact_sqrt(x: Rat) -> Option<Value> {
    let root = x.abs().root(2)?;
    Some(Value::exact(if x.n < 0 {
        Exact {
            re: Rat::ZERO,
            im: root,
        }
    } else {
        Exact::real(root)
    }))
}

/// The logarithm of `x` to `base` where it is a whole number or one over a
/// whole number, as in `log(1000)`, `log(0.001)` and `log(2, 8)`.
fn exact_log(x: Value, base: Rat) -> Option<Value> {
    let x = x.rational()?;
    if x.n <= 0 || base.n <= 0 || base == Rat::ONE {
        return None;
    }
    let estimate = |of: Rat, to: Rat| {
        let k = (of.to_f64().ln() / to.to_f64().ln()).round();
        (k.abs() <= 127.0).then_some(k as i128)
    };
    if let Some(k) = estimate(x, base).filter(|k| base.powi(*k) == Some(x)) {
        return Some(Value::int(k));
    }
    let k = estimate(base, x).filter(|k| *k != 0 && x.powi(*k) == Some(base))?;
    Some(Value::rat(Rat::new(1, k)?))
}

/// A function of finite arguments. The only infinite result is a pole of
/// `tan` and friends, and the only function that takes one is `atan`, which
/// undoes it: everything else is an error instead of a guess.
fn call_fn(name: &str, args: &[Value], angle: AngleUnit) -> Result<Value, String> {
    if args.iter().any(|v| v.is_tiny()) {
        return Err(TOO_SMALL.into());
    }
    if name != "atan" && args.iter().any(|v| !v.is_finite()) {
        return Err(UNDEFINED.into());
    }
    let v = function(name, args, angle)?;
    let pole = matches!(name, "tan" | "sec" | "csc" | "cot") && v.is_real() && !v.z.re.is_nan();
    if v.is_finite() || pole {
        Ok(v)
    } else {
        Err(UNDEFINED.into())
    }
}

fn function(name: &str, args: &[Value], angle: AngleUnit) -> Result<Value, String> {
    use Complex64 as C;
    match name {
        "log" => expect_arity(name, args, &[1, 2])?,
        "min" | "max" if args.is_empty() => {
            return Err(format!("{name} expects at least one argument"))
        }
        "min" | "max" => {}
        "root" | "gcd" | "lcm" | "ncr" | "npr" | "hypot" | "atan2" | "pow" | "mod" => {
            expect_arity(name, args, &[2])?
        }
        _ => expect_arity(name, args, &[1])?,
    }
    let v = args[0];
    // Results that are fractions again, such as sqrt(0.25) and log(1000).
    let exact = match name {
        "sqrt" => v.rational().and_then(exact_sqrt),
        "log" if args.len() == 1 => exact_log(v, TEN),
        "log2" => exact_log(v, TWO),
        "abs" => v.rational().map(|x| Value::rat(x.abs())),
        _ => None,
    };
    if let Some(exact) = exact {
        return Ok(exact);
    }
    let snap = v.snap();
    Ok(match name {
        "sin" | "cos" | "tan" | "sec" | "csc" | "cot" => trig(name, v, angle),
        "asin" => angle.from_radians(unit_settled(v).apply(|z| {
            real_or(
                z,
                |x| x.abs() <= 1.0,
                f64::asin,
                |z| {
                    if z.norm() > 1e-2 {
                        complex_asin(z, false)
                    } else {
                        rotated(z, complex_asinh)
                    }
                },
            )
        })),
        "acos" => angle.from_radians(
            unit_settled(v)
                .apply(|z| real_or(z, |x| x.abs() <= 1.0, f64::acos, |z| complex_asin(z, true))),
        ),
        "atan" => angle.from_radians(v.apply(|z| real_or(z, |_| true, f64::atan, complex_atan))),
        "sinh" => v.apply(|z| real_or(z, |_| true, f64::sinh, |z| z.sinh())),
        "cosh" => v.apply(|z| real_or(z, |_| true, f64::cosh, |z| z.cosh())),
        "tanh" => v.apply(|z| real_or(z, |_| true, f64::tanh, complex_tanh)),
        "asinh" => v.apply(|z| real_or(z, |_| true, f64::asinh, complex_asinh)),
        "acosh" => unit_settled(v).apply(|z| real_or(z, |x| x >= 1.0, f64::acosh, |z| z.acosh())),
        "atanh" => unit_settled(v).apply(|z| {
            real_or(
                z,
                |x| x.abs() <= 1.0,
                f64::atanh,
                |z| {
                    if z.norm() > 1e-2 {
                        z.atanh()
                    } else {
                        rotated(z, complex_atan)
                    }
                },
            )
        }),
        "ln" | "log" | "log2" if v.z == C::new(0.0, 0.0) => {
            return Err(format!("{name}(0) is undefined: no power of the base is 0"))
        }
        "log" if args.len() == 2 && args[1].z == C::new(0.0, 0.0) => {
            return Err("a logarithm to base 0 is undefined".into())
        }
        "ln" => v.apply(|z| real_or(z, |x| x >= 0.0, f64::ln, |z| snap(z).ln())),
        "log" if args.len() == 2 => match args[1].rational().and_then(|b| exact_log(v, b)) {
            Some(exact) => exact,
            None => {
                let ln = |v: Value| v.apply(|z| v.snap()(z).ln());
                ln(v).div(ln(args[1]))?
            }
        },
        "log" => v.apply(|z| real_or(z, |x| x >= 0.0, f64::log10, |z| snap(z).log10())),
        "log2" => v.apply(|z| {
            real_or(
                z,
                |x| x >= 0.0,
                f64::log2,
                |z| snap(z).ln() / std::f64::consts::LN_2,
            )
        }),
        "sqrt" => v.apply(|z| {
            let z = snap(z);
            if z.im == 0.0 && z.re < 0.0 {
                C::new(0.0, (-z.re).sqrt())
            } else {
                real_or(z, |_| true, f64::sqrt, |z| z.sqrt())
            }
        }),
        "cbrt" if v.is_real() => {
            // The real root, with the sign of the number.
            let exact = |x: Rat| Rat::new(x.n.signum(), 1)?.mul(x.abs().root(3)?);
            match v.rational().and_then(exact) {
                Some(root) => Value::rat(root),
                None => v.apply(|z| C::new(z.re.cbrt(), 0.0)),
            }
        }
        "cbrt" => v.pow(Value::int(1).quotient(Value::int(3)))?,
        "root" => v.pow(Value::int(1).div(args[1])?)?,
        "pow" => v.pow(args[1])?,
        "abs" => exact_size(v, Value::int(0))
            .unwrap_or_else(|| Value::real(v.z.norm(), v.err.norm() + half_ulp(v.z.norm()))),
        "sign" => {
            let x = real_arg(v, name)?;
            Value::whole(if x == 0.0 { 0.0 } else { x.signum() })
        }
        "floor" | "ceil" | "round" | "trunc" => {
            real_arg(v, name)?;
            match (name, v.rational()) {
                ("floor", Some(x)) => Value::int(x.floor()),
                ("ceil", Some(x)) => Value::int(x.ceil()),
                ("round", Some(x)) => Value::int(x.round()),
                (_, Some(x)) => Value::int(x.trunc()),
                _ => {
                    let whole = match name {
                        "floor" => v.settled(1.0).floor(),
                        "ceil" => v.settled(1.0).ceil(),
                        // 28.499999999999996 from e^ln(28.5) stands for 28.5.
                        "round" => v.settled(2.0).round(),
                        _ => v.settled(1.0).trunc(),
                    };
                    // A value that may be off by a half does not say which
                    // whole number it stands for, so the result is no more
                    // exact than the value.
                    if v.err.re < 0.5 {
                        Value::whole(whole)
                    } else {
                        Value::real(whole, v.err.re)
                    }
                }
            }
        }
        "gcd" => Value::int(gcd(int_arg(v, name)?, int_arg(args[1], name)?)),
        "lcm" => {
            let (a, b) = (int_arg(v, name)?.abs(), int_arg(args[1], name)?.abs());
            if a == 0 || b == 0 {
                Value::int(0)
            } else {
                Value::int(a / gcd(a, b)).mul(Value::int(b))?
            }
        }
        "ncr" => comb(int_arg(v, name)?, int_arg(args[1], name)?)?,
        "npr" => perm(int_arg(v, name)?, int_arg(args[1], name)?)?,
        "hypot" => {
            let size = real_arg(v, name)?.hypot(real_arg(args[1], name)?);
            exact_size(v, args[1])
                .unwrap_or_else(|| Value::real(size, v.err.re + args[1].err.re + half_ulp(size)))
        }
        "atan2" => {
            let (y, x) = (real_arg(v, name)?, real_arg(args[1], name)?);
            angle.from_radians(direction(y.atan2(x), y, x, v.err.re, args[1].err.re))
        }
        "min" | "max" => {
            real_args(args, name)?;
            // The argument itself, so that an exact one stays exact.
            let before = |a: &Value, b: &Value| match a.rational().zip(b.rational()) {
                Some((a, b)) => a.cmp(b),
                None => a.z.re.total_cmp(&b.z.re),
            };
            let chosen = if name == "min" {
                args.iter().copied().min_by(before)
            } else {
                args.iter().copied().max_by(before)
            };
            chosen.unwrap_or(v)
        }
        "mod" => v.rem(args[1], name)?,
        "fact" => factorial_value(v)?,
        "re" | "im" | "conj" if v.exact.is_some() => {
            let (re, im) = v.exact.map_or((Rat::ZERO, Rat::ZERO), |e| (e.re, e.im));
            match name {
                "re" => Value::rat(re),
                "im" => Value::rat(im),
                _ => Value::exact(Exact { re, im: im.neg() }),
            }
        }
        "re" => Value::real(v.z.re, v.err.re),
        "im" => Value::real(v.z.im, v.err.im),
        "arg" => angle.from_radians(argument(v)),
        "conj" => Value::new(v.z.conj(), v.err),
        _ => return Err(format!("unknown function '{name}'")),
    })
}

/// `theta`, the angle in radians of the point `x`, `y`.
fn direction(theta: f64, y: f64, x: f64, y_err: f64, x_err: f64) -> Value {
    let size = y.hypot(x);
    let err = (x / size).abs() * (y_err / size) + (y / size).abs() * (x_err / size);
    Value::real(theta, err + half_ulp(theta))
}

fn argument(v: Value) -> Value {
    let z = v.snap()(v.z);
    direction(z.arg(), z.im, z.re, v.err.im, v.err.re)
}

/// `sqrt(a^2 + b^2)` for the two parts of `a`, or for two real numbers, where
/// it is a fraction again: `abs(3+4i)` and `hypot(3, 4)` are 5.
fn exact_size(a: Value, b: Value) -> Option<Value> {
    let (a, b) = (a.exact?, b.exact?);
    let square = |x: Rat| x.mul(x);
    let sum = square(a.re)?
        .add(square(a.im)?)?
        .add(square(b.re)?)?
        .add(square(b.im)?)?;
    sum.root(2).map(Value::rat)
}

/// The product of `num / den` steps, each of which must give a whole number.
/// It is exact while it fits an `i128`. After that it is a pair of `f64`s (a
/// value and its rounding error), so that hundreds of steps stay accurate.
fn product(name: &str, steps: impl Iterator<Item = (i128, i128)>) -> Result<Value, String> {
    // Leaves room for `hi * num`, which can pass 1.8e308 before the division.
    const SCALE: f64 = (1u128 << 100) as f64;
    let mut exact = Some(1i128);
    let (mut hi, mut lo) = (0.0f64, 0.0f64);
    for (num, den) in steps {
        if let Some(n) = exact {
            exact = n.checked_mul(num).map(|n| n / den);
            if exact.is_some() {
                continue;
            }
            hi = n as f64;
            lo = (n - hi as i128) as f64 / SCALE;
            hi /= SCALE;
        }
        let (num, den) = (num as f64, den as f64);
        let p = hi * num;
        let e = hi.mul_add(num, -p) + lo * num;
        hi = (p + e) / den;
        lo = ((-hi).mul_add(den, p) + e) / den;
        if !(hi * SCALE).is_finite() {
            return Err(format!("{name} result is too large (above 1.8e308)"));
        }
    }
    let value = hi * SCALE;
    Ok(exact.map_or_else(|| Value::real(value, half_ulp(value)), Value::int))
}

fn comb(n: i128, k: i128) -> Result<Value, String> {
    if n < 0 || k < 0 || k > n {
        return Err("ncr expects 0 <= k <= n".into());
    }
    // The result is at least 2^i after step i, so a huge k stops early.
    product("ncr", (1..=k.min(n - k)).map(|i| (n + 1 - i, i)))
}

fn perm(n: i128, k: i128) -> Result<Value, String> {
    if n < 0 || k < 0 || k > n {
        return Err("npr expects 0 <= k <= n".into());
    }
    product("npr", (0..k).map(|i| (n - i, 1)))
}

fn factorial_value(v: Value) -> Result<Value, String> {
    if v.is_tiny() {
        return Err(TOO_SMALL.into());
    }
    let n = int_arg(v, "factorial")?;
    if !(0..=170).contains(&n) {
        return Err("factorial expects an integer from 0 to 170".into());
    }
    product("factorial", (2..=n).map(|i| (i, 1)))
}

/// The two parts as JSON numbers: the nearest double of an exact value, and
/// otherwise the digits that would be shown at the highest setting, so that
/// `sqrt(2)^2` is 2 here too and not 2.0000000000000004.
fn json_parts(value: Value) -> (f64, f64) {
    let z = value.z;
    if value.exact.is_some() {
        return (z.re, z.im);
    }
    let part = |x: f64, err: f64, other: f64| {
        if !x.is_finite() || is_noise(x, err, other) {
            return if x.is_finite() { 0.0 } else { x };
        }
        let (digits, exp) = Decimal::new(x.abs(), err).round(MAX_DIGITS as i32);
        let shown: f64 = with_exponent(&digits, exp, exp).parse().unwrap_or(x.abs());
        shown.copysign(x)
    };
    (
        part(z.re, value.err.re, z.im),
        part(z.im, value.err.im, z.re),
    )
}

fn format_value(value: Value, opts: &Options) -> String {
    let z = value.z;
    let (re, im) = match value.exact {
        Some(e) => (Number::Exact(e.re), Number::Exact(e.im.abs())),
        None => (
            Number::Float(z.re, value.err.re),
            Number::Float(z.im.abs(), value.err.im),
        ),
    };
    let negligible = |part: f64, err: f64, other: f64| match value.exact {
        Some(_) => part == 0.0,
        None => is_noise(part, err, other),
    };
    if negligible(z.im, value.err.im, z.re) {
        return format_real(re, opts);
    }
    if opts.complex_form == ComplexForm::Polar {
        let angle = opts.angle_unit.from_radians(argument(value));
        return format!(
            "{} ∠ {}{}",
            format_real(Number::Float(z.norm(), value.err.norm()), opts),
            format_real(Number::Float(angle.z.re, angle.err.re), opts),
            opts.angle_unit.suffix()
        );
    }
    let mut size = format_real(im, opts);
    let one = match value.exact {
        Some(e) => e.im.abs() == Rat::ONE,
        None => z.im.abs() == 1.0,
    };
    if size == "1" || one {
        size.clear();
    }
    let negative = z.im < 0.0;
    if negligible(z.re, value.err.re, z.im) {
        format!("{}{size}i", if negative { "-" } else { "" })
    } else {
        format!(
            "{} {} {size}i",
            format_real(re, opts),
            if negative { "-" } else { "+" }
        )
    }
}

/// Digits an `f64` holds reliably.
const MAX_DIGITS: usize = 15;
/// From this many significant digits on, exact whole numbers are not rounded.
const FULL_INTEGER_DIGITS: usize = 12;

/// A number to show: an exact one, or an `f64` that may be off by an error.
#[derive(Clone, Copy)]
enum Number {
    Exact(Rat),
    Float(f64, f64),
}

impl Number {
    fn is_negative(self) -> bool {
        match self {
            Self::Exact(x) => x.n < 0,
            Self::Float(x, _) => x < 0.0,
        }
    }

    /// The digits of an exact whole number.
    fn whole(self) -> Option<String> {
        match self {
            Self::Exact(x) => x.whole().map(|n| n.unsigned_abs().to_string()),
            Self::Float(..) => None,
        }
    }

    /// How many digits there are to show: all of an exact number.
    fn most_digits(self) -> usize {
        match self {
            Self::Exact(_) => usize::MAX,
            Self::Float(..) => MAX_DIGITS,
        }
    }

    /// The power of ten of the first digit.
    fn exp(self) -> i32 {
        match self {
            Self::Exact(x) => decimal_digits(x.n.unsigned_abs(), x.d.unsigned_abs(), 0).1,
            Self::Float(x, err) => Decimal::new(x, err).exp,
        }
    }

    /// The first `p` digits without trailing zeros, the power of ten of the
    /// first one, and whether that is the whole number. A 5 after them rounds
    /// up, as on a calculator.
    fn round(self, p: i32) -> (String, i32, bool) {
        let (x, p) = match (self, usize::try_from(p)) {
            (Self::Float(x, err), _) => {
                let (digits, exp) = Decimal::new(x, err).round(p);
                let lossless = with_exponent(&digits, exp, exp).parse() == Ok(x.abs());
                return (digits, exp, lossless);
            }
            (Self::Exact(x), Ok(p)) => (x, p),
            (Self::Exact(x), Err(_)) => return ("0".into(), 0, x.is_zero()),
        };
        let (mut digits, mut exp, more) = decimal_digits(x.n.unsigned_abs(), x.d.unsigned_abs(), p);
        let next = digits.get(p).copied().unwrap_or(0);
        digits.truncate(p);
        if next >= 5 {
            // 9.99 rounds up to 10.0, which adds a digit.
            match digits.iter().rposition(|digit| *digit != 9) {
                Some(last) => {
                    digits[last] += 1;
                    digits.truncate(last + 1);
                }
                None => {
                    digits = vec![1];
                    exp += 1;
                }
            }
        }
        while digits.last() == Some(&0) {
            digits.pop();
        }
        if digits.is_empty() {
            return ("0".into(), 0, x.is_zero());
        }
        let digits = digits
            .iter()
            .map(|digit| char::from(b'0' + digit))
            .collect();
        (digits, exp, next == 0 && !more)
    }
}

fn format_real(number: Number, opts: &Options) -> String {
    if matches!(number, Number::Float(x, _) if !x.is_finite()) {
        // The magnitude of a complex number with two huge parts.
        return "above 1.8e308".into();
    }
    let p = opts.precision.min(number.most_digits());
    // In fixed notation the digits setting counts decimal places.
    let (digits, exp, lossless) = match (opts.notation, number.whole()) {
        (Notation::Fixed, None) => {
            let wanted = (number.exp() + 1).saturating_add(opts.precision as i32);
            let most = i32::try_from(number.most_digits()).unwrap_or(i32::MAX);
            number.round(wanted.min(most))
        }
        _ => number.round(p as i32),
    };
    let body = match opts.notation {
        Notation::Scientific => with_exponent(&digits, exp, exp),
        Notation::Engineering if digits == "0" => "0".into(),
        Notation::Engineering => with_exponent(&digits, exp, exp.div_euclid(3) * 3),
        Notation::Fixed => number.whole().unwrap_or_else(|| plain(&digits, exp)),
        Notation::Auto => {
            // Short numbers stay in plain form: up to 21 digits before the
            // point, or up to 12 places after it.
            let use_plain = if exp >= p as i32 {
                lossless && exp <= 20
            } else {
                exp >= -6 || digits.len() as i32 - 1 - exp <= 12
            };
            match number.whole() {
                Some(n) if p >= FULL_INTEGER_DIGITS && !lossless => n,
                _ if use_plain => plain(&digits, exp),
                _ => with_exponent(&digits, exp, exp),
            }
        }
    };
    let sign = if number.is_negative() && body != "0" {
        "-"
    } else {
        ""
    };
    let s = format!("{sign}{body}");
    if opts.group_digits {
        group_number(&s)
    } else {
        s
    }
}

/// The digits of an `f64`, the first of which stands for `10^exp`.
struct Decimal {
    x: f64,
    err: f64,
    digits: String,
    exp: i32,
}

impl Decimal {
    fn new(x: f64, err: f64) -> Self {
        let x = x.abs();
        // More digits than two different `f64`s can share.
        let s = format!("{x:.25e}");
        let (mantissa, exp) = s.split_once('e').unwrap_or((&s, "0"));
        Self {
            x,
            err,
            digits: mantissa.replace('.', ""),
            exp: exp.parse().unwrap_or(0),
        }
    }

    /// How many digits the error leaves standing: those that count for at
    /// least as much as the error is large. The first digit always stands.
    ///
    /// Without this, `sqrt(2)*1e6 - 1414213` would show 12 digits of which
    /// the last 3 come from rounding.
    fn sound_digits(&self) -> i32 {
        if self.err > 0.0 && self.x > 0.0 {
            let digits = (f64::from(self.exp) + 1.0 - self.err.log10()).floor();
            digits.clamp(1.0, 99.0) as i32
        } else {
            99
        }
    }

    /// The first `p` (at most 15) digits that the error leaves standing,
    /// without trailing zeros, and the power of ten of the first one.
    fn round(&self, p: i32) -> (String, i32) {
        let Ok(p) = usize::try_from(p.min(self.sound_digits())) else {
            return ("0".into(), 0);
        };
        let kept = &self.digits[..p.min(self.digits.len())];
        let up = p < self.digits.len() && self.reaches_tie(kept, p as i32);
        let rounded = kept.parse::<u64>().unwrap_or(0) + u64::from(up);
        if rounded == 0 {
            return ("0".into(), 0);
        }
        let digits = rounded.to_string();
        // Rounding 9.99 up to 10.0 adds a digit.
        let exp = self.exp + (digits.len() - kept.len()) as i32;
        (digits.trim_end_matches('0').to_string(), exp)
    }

    /// Whether the value is at least halfway from `kept`, its first `p`
    /// digits, to the next number up. One that rounding alone keeps from
    /// halfway counts as being there: e^ln(2.5) stands for 2.5.
    fn reaches_tie(&self, kept: &str, p: i32) -> bool {
        let number = |s: String| s.parse::<f64>().unwrap_or(0.0);
        let unit = number(format!("1e{}", self.exp - p + 1));
        let tie = number(format!("{kept}5e{}", self.exp - p));
        let below = tie - self.x;
        let err = self.err + half_ulp(tie);
        // The error must be far smaller than the last digit kept, or results
        // that are merely close to halfway would round up as well.
        below <= 0.0 || (1e4 * err <= unit && below <= err)
    }
}

/// Writes digits whose first one stands for `10^exp` without an exponent.
fn plain(digits: &str, exp: i32) -> String {
    if exp < 0 {
        return format!("0.{}{digits}", "0".repeat((-exp - 1) as usize));
    }
    let whole = exp as usize + 1;
    if digits.len() <= whole {
        format!("{digits}{}", "0".repeat(whole - digits.len()))
    } else {
        format!("{}.{}", &digits[..whole], &digits[whole..])
    }
}

fn with_exponent(digits: &str, exp: i32, shown_exp: i32) -> String {
    format!("{}e{shown_exp}", plain(digits, exp - shown_exp))
}

fn group_number(s: &str) -> String {
    let (mant, exp) = s.split_once(['e', 'E']).map_or((s, ""), |(a, b)| (a, b));
    let (sign, body) = mant
        .strip_prefix('-')
        .map_or(("", mant), |rest| ("-", rest));
    let (int, frac) = body.split_once('.').map_or((body, ""), |(a, b)| (a, b));
    let mut out = String::new();
    for (i, ch) in int.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    let int_grouped: String = out.chars().rev().collect();
    let mut result = format!("{sign}{int_grouped}");
    if !frac.is_empty() {
        result.push('.');
        result.push_str(frac);
    }
    if !exp.is_empty() {
        result.push('e');
        result.push_str(exp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(expr: &str) -> String {
        evaluate(Options::new(expr)).unwrap()
    }

    #[test]
    fn evaluates_scientific_functions_and_constants() {
        let mut opts = Options::new("sin(90) + cos(0)");
        opts.angle_unit = AngleUnit::Degrees;
        assert_eq!(evaluate(opts).unwrap(), "2");
        assert_eq!(eval("sqrt(16) + 3! + ncr(5,2)"), "20");
        assert!(eval("2pi").starts_with("6.283185"));
    }

    #[test]
    fn supports_variables_multiline_and_ans() {
        let mut opts = Options::new("x = 7\ny = x^2\ny + ans");
        opts.variables = "a = 3".into();
        assert_eq!(evaluate(opts).unwrap(), "x = 7 -> 7\ny = x^2 -> 49\n98");
    }

    #[test]
    fn supports_complex_numbers() {
        assert_eq!(eval("sqrt(-1)"), "i");
        assert_eq!(eval("(2+3i) + conj(2+3i)"), "4");
        assert!(eval("abs(3+4i)").starts_with('5'));
    }

    #[test]
    fn formats_json_and_grouping() {
        let mut opts = Options::new("10000+5");
        opts.group_digits = true;
        opts.output_format = OutputFormat::Json;
        let out = evaluate(opts).unwrap();
        assert!(out.contains("10,005"), "{out}");
    }

    #[test]
    fn rejects_bad_inputs() {
        assert!(evaluate(Options::new("unknown + 1"))
            .unwrap_err()
            .contains("unknown"));
        assert!(evaluate(Options::new("fact(200)"))
            .unwrap_err()
            .contains("factorial"));
    }

    // Expected values below come from Python 3 (`math`, `cmath`, exact `int`s)
    // unless a comment names another source.

    fn eval_with(expr: &str, change: impl FnOnce(&mut Options)) -> String {
        let mut opts = Options::new(expr);
        change(&mut opts);
        evaluate(opts).unwrap()
    }

    fn check(cases: &[(&str, &str)]) {
        for (expr, expected) in cases {
            assert_eq!(eval(expr), *expected, "{expr}");
        }
    }

    fn error(expr: &str) -> String {
        evaluate(Options::new(expr)).expect_err(expr)
    }

    #[test]
    fn power_binds_tighter_than_a_sign() {
        check(&[
            ("-2^2", "-4"),
            ("0-2^2", "-4"),
            ("(-2)^2", "4"),
            ("x=3;-x^2", "x = 3 -> 3\n-9"),
            ("2*-3^2", "-18"),
            ("5 - -2^2", "9"),
            ("-pi^2", "-9.86960440109"),
            ("-2^0.5", "-1.41421356237"),
            ("x=1;e^-x^2", "x = 1 -> 1\n0.367879441171"),
            ("2^-3^2", "0.001953125"),
            ("2^3^2", "512"),
            ("2^-1*3", "1.5"),
            ("-3!", "-6"),
            ("--2^2", "4"),
            ("+2^2", "4"),
            ("-2pi", "-6.28318530718"),
        ]);
    }

    #[test]
    fn small_results_are_not_shown_as_zero() {
        check(&[
            ("1e-13", "1e-13"),
            ("1.6e-19", "1.6e-19"),
            ("6.626e-34*3e8", "1.9878e-25"),
            ("2^-50", "8.881784197e-16"),
            ("1/1e15", "1e-15"),
            ("(1e-7)^2", "1e-14"),
            ("0.000000000001234", "1.234e-12"),
            ("1e-10/3", "3.33333333333e-11"),
            ("1/1e200", "1e-200"),
            ("1/(1e200i)", "-1e-200i"),
            ("asinh(1e-10/3)", "3.33333333333e-11"),
            ("atanh(1e-10/3)", "3.33333333333e-11"),
            ("atan(1e-13i)", "1e-13i"),
            ("asin(1e-13i)", "1e-13i"),
            // pi - 3.14159265358 = 9.7932384626e-12 (Python `decimal`). The
            // f64 next to 3.14159265358 gives ...3177..., so the digits
            // after 9.793 are not shown.
            ("sin(3.14159265358)", "9.793e-12"),
        ]);
        assert_eq!(eval_with("1e-20", |o| o.precision = 30), "1e-20");
        let json = eval_with("1.6e-19", |o| o.output_format = OutputFormat::Json);
        assert!(json.contains(r#""result": "1.6e-19""#), "{json}");
        // Plain decimals that were already shown correctly.
        check(&[("1e-10", "0.0000000001"), ("0.000012345", "0.000012345")]);
    }

    #[test]
    fn rounding_residue_is_still_zero() {
        check(&[
            ("sin(pi)", "0"),
            ("cos(pi/2)", "0"),
            ("0.1+0.2-0.3", "0"),
            ("sqrt(2)^2-2", "0"),
            ("e^(i*pi)", "-1"),
            ("e^(i*pi)+1", "0"),
            // Real differences survive.
            ("2^53-(2^53-1)", "1"),
            ("1e15+0.125-1e15", "0.125"),
            ("sin(1e16)", "0.779688006607"),
        ]);
        let degrees = |e| eval_with(e, |o| o.angle_unit = AngleUnit::Degrees);
        assert_eq!(degrees("cos(90)"), "0");
        assert_eq!(degrees("sin(360000000000)"), "0");
        assert_eq!(degrees("cot(90)"), "0");
    }

    #[test]
    fn precision_counts_significant_digits() {
        // Python: '%.3g' etc.; exponents are written without '+' and zeros.
        let at = |e, p, n| {
            eval_with(e, |o| {
                o.precision = p;
                o.notation = n;
            })
        };
        assert_eq!(at("0.000123456", 3, Notation::Auto), "0.000123");
        assert_eq!(at("123456", 3, Notation::Auto), "1.23e5");
        assert_eq!(at("12345.6789", 3, Notation::Auto), "1.23e4");
        assert_eq!(at("2/3", 3, Notation::Scientific), "6.67e-1");
        assert_eq!(at("0.000012345", 3, Notation::Engineering), "12.3e-6");
        assert_eq!(at("999.9996", 3, Notation::Engineering), "1e3");
        // An exact number has all its digits; an f64 has 15.
        assert_eq!(at("1/3", 20, Notation::Auto), "0.33333333333333333333");
        assert_eq!(at("sqrt(2)", 200, Notation::Auto), "1.4142135623731");
        check(&[
            ("1234567.891", "1234567.891"),
            ("2/3*1e6", "666666.666667"),
            ("1e12/7", "142857142857"),
            ("1e15+0.3", "1e15"),
            ("1.5e25", "1.5e25"),
            ("170!", "7.25741561531e306"),
        ]);
        // In fixed notation it is the number of decimal places.
        assert_eq!(at("200/3", 2, Notation::Fixed), "66.67");
        assert_eq!(at("1234567.891", 12, Notation::Fixed), "1234567.891");
        assert_eq!(at("-1e-13", 12, Notation::Fixed), "0");
    }

    #[test]
    fn exact_whole_numbers_are_shown_in_full() {
        check(&[
            ("20!", "2432902008176640000"),
            ("2^53", "9007199254740992"),
            ("2^100", "1267650600228229401496703205376"),
            ("ncr(62,31)", "465428353255261088"),
            ("12345678901234+1", "12345678901235"),
            ("floor(1234567890123.7)", "1234567890123"),
            ("1.5e3", "1500"),
            ("1.20", "1.2"),
        ]);
    }

    #[test]
    fn negative_reals_use_the_principal_branch() {
        check(&[
            ("ln(-1)", "3.14159265359i"),
            ("ln(0-1)", "3.14159265359i"),
            ("ln(1/-1)", "3.14159265359i"),
            ("ln(conj(-1))", "3.14159265359i"),
            ("x=-1; ln(x)", "x = -1 -> -1\n3.14159265359i"),
            ("log(-100)", "2 + 1.36437635384i"),
            ("(-8)^(1/3)", "1 + 1.73205080757i"),
            ("(0-8)^(1/3)", "1 + 1.73205080757i"),
            ("(-1)^0.5", "i"),
            ("(-4)^0.5", "2i"),
            ("sqrt(-4)", "2i"),
            ("root(-27,3)", "1.5 + 2.59807621135i"),
        ]);
    }

    #[test]
    fn polar_angle_names_its_unit() {
        let polar = |unit| {
            eval_with("1+i", |o| {
                o.angle_unit = unit;
                o.complex_form = ComplexForm::Polar;
            })
        };
        assert_eq!(
            polar(AngleUnit::Radians),
            "1.41421356237 ∠ 0.785398163397 rad"
        );
        assert_eq!(polar(AngleUnit::Degrees), "1.41421356237 ∠ 45°");
        assert_eq!(polar(AngleUnit::Gradians), "1.41421356237 ∠ 50 grad");
    }

    #[test]
    fn cbrt_of_a_negative_number_is_real() {
        check(&[("cbrt(-8)", "-2"), ("cbrt(-27)", "-3"), ("cbrt(27)", "3")]);
    }

    #[test]
    fn large_integer_functions_do_not_wrap() {
        check(&[
            ("lcm(1e10,1e10+1)", "100000000010000000000"),
            ("lcm(4294967296,4294967297)", "18446744078004518912"),
            ("lcm(0,0)", "0"),
            ("gcd(1e19,2)", "2"),
            ("gcd(1e30,4)", "4"),
            ("gcd(1e23,10)", "10"),
            ("ncr(67,33)", "14226520737620288370"),
            ("ncr(100,50)", "100891344545564193334812497256"),
            ("npr(170,170)", "7.25741561531e306"),
        ]);
        let digits15 = |e| eval_with(e, |o| o.precision = 15);
        assert_eq!(digits15("ncr(1000,500)"), "2.70288240945437e299");
        assert_eq!(digits15("170!"), "7.257415615308e306");
        assert!(error("ncr(1e18,5e17)").contains("too large"));
        assert!(error("gcd(pi*1e20,2)").contains("too large"));
        assert!(error("gcd(1/3*1e20,2)").contains("expects an integer"));
    }

    #[test]
    fn errors_say_what_to_type() {
        for (expr, hint) in [
            ("exp(1)", "use e^x"),
            ("log10(1000)", "use log(x)"),
            ("arctan(1)", "use atan(x)"),
            ("10 mod 3", "mod(a, b)"),
            ("sin 30", "sin needs parentheses"),
            ("x=1;sin^2(x)", "write sin(x)^2"),
            ("2**3", "use ^ for powers"),
            ("50%", "% means modulo"),
            ("50%*2", "% means modulo"),
            ("√9", "use sqrt(x)"),
            ("|−3|", "use abs(x)"),
            ("sin(30°)", "angle unit to degrees"),
            ("5²", "use ^2"),
            ("round(2.567,2)", "expects 1 argument, got 2"),
            ("1,000+1", "write 1000 instead of 1,000"),
            ("foo(2)", "available: sin, cos"),
            ("2+", "the end of the expression"),
            ("2)", "no matching '('"),
            ("1/0", "division by zero"),
        ] {
            let message = error(expr);
            assert!(message.contains(hint), "{expr}: {message}");
        }
    }

    #[test]
    fn unclear_input_is_rejected() {
        assert!(error("2 3").contains("two numbers in a row"));
        assert!(error("1 000 000").contains("two numbers in a row"));
        assert!(error("2 e 3").contains("2e3"));
        assert!(error("ans+1").contains("no value yet"));
        // Documented: implicit multiplication ranks with `*` and `/`.
        check(&[("1/2pi", "1.57079632679"), ("6/2(1+2)", "9")]);
        check(&[("2e^2", "14.7781121979"), ("2e3", "2000")]);
    }

    #[test]
    fn complex_and_zero_formatting_is_consistent() {
        check(&[
            ("1e-13i", "1e-13i"),
            ("1e-5+1e-13i", "0.00001 + 1e-13i"),
            ("conj(1+i)", "1 - i"),
            ("1+i", "1 + i"),
            ("1/i", "-i"),
            ("-0", "0"),
            ("(2+3i)^2", "-5 + 12i"),
        ]);
        let in_notation = |n| eval_with("1234567.891", |o| o.notation = n);
        assert_eq!(in_notation(Notation::Scientific), "1.234567891e6");
        assert_eq!(in_notation(Notation::Engineering), "1.234567891e6");
        // math.degrees(math.acosh(2)) = 75.4561292902; cos must undo it.
        let degrees = |e| eval_with(e, |o| o.angle_unit = AngleUnit::Degrees);
        assert_eq!(degrees("acos(2)"), "75.4561292902i");
        assert_eq!(degrees("cos(acos(2))"), "2");
    }

    #[test]
    fn deep_nesting_is_an_error() {
        // Unoptimized frames need more than a test thread's 2 MB. The page
        // spec checks the limit against a real wasm stack.
        let run = || {
            let nested = |n: usize| format!("{}1{}", "(".repeat(n), ")".repeat(n));
            assert_eq!(eval(&nested(1000)), "1");
            for expr in [
                nested(2000),
                "-".repeat(99_999) + "1",
                "2^".repeat(49_999) + "1",
            ] {
                assert!(error(&expr).contains("nested too deeply"));
            }
        };
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(run)
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn names_keep_their_case_and_sign_of_zero_is_zero() {
        check(&[
            ("X=5;X+1", "X = 5 -> 5\n6"),
            ("E=200;E/2", "E = 200 -> 200\n100"),
        ]);
        check(&[("PI", "3.14159265359"), ("SIN(0)", "0"), ("sign(0)", "0")]);
    }

    fn degrees(expr: &str) -> String {
        eval_with(expr, |o| o.angle_unit = AngleUnit::Degrees)
    }

    // Expected values: Python 3 `fractions` for the decimals, and the exact
    // identities log(10^n) = n, (n^3)^(1/3) = n, e^ln(n) = n.
    #[test]
    fn whole_number_functions_ignore_rounding_residue() {
        check(&[
            ("floor(8.2-0.2)", "8"),
            ("floor((0.1+0.7)*10)", "8"),
            ("floor(0.57*100)", "57"),
            ("floor(4.35*100)", "435"),
            ("floor(9.95*100)", "995"),
            ("trunc(1.15*100)", "115"),
            ("trunc(0.29*100)", "29"),
            ("trunc(-0.29*100)", "-29"),
            ("ceil(0.1*3*10)", "3"),
            ("floor(log(1000,10))", "3"),
            ("floor(log(1000000,10))", "6"),
            ("floor(1000^(1/3))", "10"),
            ("floor(root(1000,3))", "10"),
            ("floor(64^(1/3))", "4"),
            ("floor(e^ln(5))", "5"),
            (
                "x=0.57;y=x*100;floor(y)",
                "x = 0.57 -> 0.57\ny = x*100 -> 57\n57",
            ),
            ("floor(4.35*1e15)", "4350000000000000"),
            // round() and % depend on a hidden floor as well.
            ("round(0.285*100)/100", "0.29"),
            ("round(1.005*100)/100", "1.01"),
            ("1 % 0.1", "0"),
            ("mod(0.3,0.1)", "0"),
            ("-1 % 0.1", "0"),
            ("0.35 % 0.1", "0.05"),
        ]);
        assert_eq!(degrees("floor(tan(45))"), "1");
        assert_eq!(degrees("floor(2*sin(30))"), "1");
        assert_eq!(degrees("floor(asin(0.5))"), "30");
    }

    #[test]
    fn whole_number_functions_keep_real_differences() {
        check(&[
            ("floor(2.999999999999999)", "2"),
            ("floor(3-1e-15)", "2"),
            ("ceil(3+1e-15)", "4"),
            ("floor(sqrt(9-1e-14))", "2"),
            ("round(0.49999999999999994)", "0"),
            ("floor(-2.5)", "-3"),
            ("trunc(-2.5)", "-2"),
        ]);
    }

    // Expected values: Python `decimal` with ROUND_HALF_UP.
    #[test]
    fn display_rounds_half_up() {
        let fixed = |e| {
            eval_with(e, |o| {
                o.notation = Notation::Fixed;
                o.precision = 2;
            })
        };
        for (expr, expected) in [
            ("10.25/2", "5.13"),
            ("1/8", "0.13"),
            ("5/8", "0.63"),
            ("0.375", "0.38"),
            ("-1/8", "-0.13"),
            ("0.005", "0.01"),
            ("0.00499", "0"),
            ("9.995", "10"),
            // No exact f64, and stored just below the tie.
            ("2.675", "2.68"),
            ("1.005", "1.01"),
            ("1.1*1.15", "1.27"),
            ("7561*0.565", "4271.97"),
            ("2.674999999999999", "2.67"),
            ("1/8+5i/8", "0.13 + 0.63i"),
        ] {
            assert_eq!(fixed(expr), expected, "{expr}");
        }
        for (expr, precision, notation, expected) in [
            ("2.5", 1, Notation::Auto, "3"),
            ("1.5", 1, Notation::Auto, "2"),
            ("1234.5", 4, Notation::Auto, "1235"),
            ("1245", 3, Notation::Auto, "1.25e3"),
            ("2.5", 1, Notation::Scientific, "3e0"),
            ("9.5", 1, Notation::Scientific, "1e1"),
            ("1234.5", 4, Notation::Engineering, "1.235e3"),
            // The nearest f64 is 123456789012345504.
            (
                "123456789012345499",
                15,
                Notation::Scientific,
                "1.23456789012345e17",
            ),
            ("1/3", 15, Notation::Auto, "0.333333333333333"),
        ] {
            let shown = eval_with(expr, |o| {
                o.precision = precision;
                o.notation = notation;
            });
            assert_eq!(shown, expected, "{expr}");
        }
    }

    // sin 30° = cos 60° = 1/2 and tan 45° = 1 exactly.
    #[test]
    fn standard_angles_are_exact() {
        for (expr, expected) in [
            ("asin(2sin(30))", "90"),
            ("acos(2cos(60))", "0"),
            ("acos(2*sin(30))", "0"),
            ("acos(-2cos(-60))", "180"),
            ("acos(tan(45))", "0"),
            ("ln(cot(405))", "0"),
            ("sin(210)", "-0.5"),
            ("cos(120)", "-0.5"),
            ("tan(135)", "-1"),
            ("csc(150)", "2"),
        ] {
            assert_eq!(degrees(expr), expected, "{expr}");
        }
        let json = eval_with("sin(30)", |o| {
            o.angle_unit = AngleUnit::Degrees;
            o.output_format = OutputFormat::Json;
        });
        assert!(json.contains(r#""real": 0.5,"#), "{json}");
        // cos(pi/3) is 1/2 as well, and 2cos(pi/3) is above 1 as an f64.
        check(&[("acos(2cos(pi/3))", "0")]);
        // This one is typed, not residue: arcsin(1 + 2^-52) is complex.
        assert!(eval("asin(1.0000000000000002)").ends_with('i'));
    }

    // Expected values: the same sums in Python `decimal`.
    #[test]
    fn small_differences_are_not_residue() {
        check(&[
            ("1e-13+300-300", "1e-13"),
            ("300+1e-13-300", "1e-13"),
            ("3 - 2.999999999999999", "1e-15"),
            ("1.0000000000000002-1", "2e-16"),
            ("1e-30-atan2(0,2)", "1e-30"),
            ("1e-30+re(i*10)", "1e-30"),
            ("0.3-0.1-0.2", "0"),
            ("tau-2pi", "0"),
            ("phi^2-phi-1", "0"),
        ]);
    }

    #[test]
    fn division_by_zero_is_an_error_anywhere() {
        for expr in [
            "1/0",
            "1/(1/0)",
            "atan(1/0)",
            "min(1/0,2)",
            "min(0/0,2)",
            "1/0^-1",
            "root(0.5,0)",
            "5%0",
        ] {
            assert!(error(expr).contains("division by zero"), "{expr}");
        }
        // cot(90°) is 0, and atan undoes tan.
        assert_eq!(degrees("1/tan(90)"), "0");
        assert_eq!(degrees("atan(tan(90))"), "90");
    }

    #[test]
    fn names_ignore_case_unless_that_is_ambiguous() {
        check(&[
            ("X=5;x", "X = 5 -> 5\n5"),
            ("x=1;X=2;x+X", "x = 1 -> 1\nX = 2 -> 2\n3"),
            ("I=2;I*3", "I = 2 -> 2\n6"),
            ("MAX=10;MAX*2", "MAX = 10 -> 10\n20"),
        ]);
        for expr in ["pi=3", "PI=3", "Tau=1", "ANS=1", "e=1"] {
            assert!(error(expr).contains("reserved"), "{expr}");
        }
        assert!(error("Ab=1;aB=2;ab").contains("unknown variable"));
    }

    #[test]
    fn errors_name_the_failing_statement() {
        assert!(error("1+1\n2+\n3").starts_with("line 2 ('2+'): expected a number"));
        assert!(error("1+1;2+").starts_with("line 1 ('2+'): "));
        assert!(error("2+").starts_with("expected a number"));
        let mut opts = Options::new("1+1");
        opts.variables = "r = 5\nbad line here".into();
        assert_eq!(
            evaluate(opts).unwrap_err(),
            "variables, line 2 ('bad line here'): unknown variable or constant 'bad'"
        );
        let long = error(&format!("1\n{}+", "é".repeat(100)));
        assert!(
            long.starts_with(&format!("line 2 ('{}…')", "é".repeat(40))),
            "{long}"
        );
    }

    // `%` followed by a sign, or spaced like a percent sign, used to be a
    // modulo by the next number: `20% + 5` was 0. Python gives the remainders
    // as math.fmod(7, -3) = 1 and math.fmod(-7, 3) = -1.
    #[test]
    fn percent_style_input_is_rejected() {
        for (expr, instead) in [
            ("20% + 5", "write 20/100 for 20 percent"),
            ("15% + 20", "write 15/100"),
            ("100 - 20% + 5", "write 20/100"),
            ("200 + 10% - 5", "write 10/100"),
            ("50% 200", "write 50/100"),
            ("20%+5", "write 20/100"),
            ("20%-5", "write 20/100"),
            ("20% -5", "write 20/100"),
            ("20 % + 5", "write 20/100"),
            ("20 % − 5", "write 20/100"),
            ("20 %-5", "write 20/100"),
            ("x=8;x% + 5", "write x/100"),
            ("50% (2+3)", "write 50/100"),
            ("(20)% + 5", "divide by 100"),
            ("sqrt(4% + 5)", "write 4/100"),
        ] {
            let message = error(expr);
            assert!(message.contains("% means modulo"), "{expr}: {message}");
            assert!(message.contains(instead), "{expr}: {message}");
            assert!(message.contains("mod(a, b)"), "{expr}: {message}");
        }
        check(&[
            ("17 % 5", "2"),
            ("17%5", "2"),
            ("17 %5", "2"),
            ("17%(5)", "2"),
            ("7 % -3", "1"),
            ("7%(-3)", "1"),
            ("mod(7,-3)", "1"),
            ("-7 % 3", "-1"),
            ("100 - 20 % 6 + 5", "103"),
        ]);
    }

    #[test]
    fn errors_quote_what_was_typed() {
        for (expr, hint) in [
            ("200*10%", "write 10/100 for 10 percent"),
            ("200 + 10%", "write 10/100 for 10 percent"),
            ("7.50%*2", "write 7.50/100"),
            ("sqrt(4)%", "divide by 100"),
            ("1 000", "(1 and 000)"),
            ("1.50 2.0", "(1.50 and 2.0)"),
            ("2.0 e 3", "write 2.0e3"),
            (
                "2+2=",
                "at position 4: leave out the = at the end and write 2+2",
            ),
            ("2+2 = ?", "leave out the = at the end and write 2+2"),
            ("x=2+2=", "leave out the = at the end and write x=2+2"),
            ("pi=", "leave out the = at the end and write pi"),
            ("x=", "write a value after it, as in x = 5"),
            ("2=x", "only assigns a value"),
        ] {
            let message = error(expr);
            assert!(message.contains(hint), "{expr}: {message}");
        }
        let long = format!("{}%", "9".repeat(5000));
        assert!(error(&long).len() < 500);
    }

    // sin(n*pi) is 0, and 0 + x is x.
    #[test]
    fn adding_a_small_number_to_zero_keeps_it() {
        check(&[
            ("sin(pi)+1e-16", "1e-16"),
            ("sin(2pi)+1e-17", "1e-17"),
            ("1e-17-sin(pi)", "1e-17"),
            ("cos(pi/2)+1e-17", "1e-17"),
            ("tan(pi)+1e-17", "1e-17"),
            ("ln(0.1+0.2+0.7)+1e-17", "1e-17"),
            ("sqrt(sin(pi))+1e-16", "1e-16"),
            ("sin(pi)+1e-16i", "1e-16i"),
        ]);
    }

    // Expected values: Python `fractions`, rounded by `decimal` ROUND_HALF_UP.
    #[test]
    fn ties_after_several_steps_round_up() {
        check(&[
            (
                "(9251.508 * (3942.65 + 5955.900)) - 0.23475",
                "91576514.2787",
            ),
            ("(9887.962+9184.369)/0.5*597.73/4", "5700052.20432"),
            ("0.62^2/16+8925.5*707.1-(108.1773-0.31)", "6311113.20673"),
            ("4270.75*83.38*(5.1-0.543)", "1622725.5302"),
            (
                "-((9251.508 * (3942.65 + 5955.900)) - 0.23475)",
                "-91576514.2787",
            ),
            (
                "x=9251.508;y=3942.65+5955.900;x*y-0.23475",
                "x = 9251.508 -> 9251.508\ny = 3942.65+5955.900 -> 9898.55\n91576514.2787",
            ),
            // One unit in the last typed place below the tie.
            (
                "(9251.508 * (3942.65 + 5955.900)) - 0.234751",
                "91576514.2786",
            ),
        ]);
    }

    // One bracket of `2(3+2(3+...` keeps a product, a bracket and a sum open.
    #[test]
    fn remainder_of_an_inexact_large_number_is_refused() {
        // Python: 7**50 % 1000 == 249; a double of 7^50 cannot know that.
        for expr in ["7^50 % 1000", "3^200 % 13", "mod(2^200, 1000)", "40! % 1000003"] {
            assert!(error(expr).contains("too large to be known exactly"), "{expr}");
        }
        // Python: pow(2, 100, 7) == 2, pow(7, 44, 1000) == 401.
        assert_eq!(run("2^100 % 7").unwrap(), "2");
        assert_eq!(run("7^44 % 1000").unwrap(), "401");
        assert_eq!(run("e^2 % 2").unwrap(), "1.38905609893");
    }

    #[test]
    fn the_largest_double_can_be_typed() {
        assert_eq!(run("1.7976931348623157e308").unwrap(), "1.79769313486e308");
    }

    #[test]
    fn input_length_is_limited() {
        assert_eq!(run(&format!("1{}", " ".repeat(99_999))).unwrap(), "1");
        assert!(error(&format!("1{}", " ".repeat(100_000))).contains("the limit is 100000"));
    }

    #[test]
    fn nesting_counts_operators_too() {
        let run = || {
            let nested = |n: usize| format!("{}1{}", "2(3+".repeat(n), ")".repeat(n));
            // 3 levels each: f(n) = 6 + 2 f(n-1) = 7*2^n - 6.
            assert_eq!(eval(&nested(20)), "7340026");
            assert!(evaluate(Options::new(nested(333))).is_ok());
            assert!(error(&nested(450)).contains("every open bracket, sign and operator"));
        };
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(run)
            .unwrap()
            .join()
            .unwrap();
    }

    // 1000000000000.5 has 14 significant digits; the page describes both.
    #[test]
    fn exponent_past_the_digits_setting_goes_away_with_more_digits() {
        check(&[("1e12+0.5", "1e12"), ("123456789012", "123456789012")]);
        assert_eq!(
            eval_with("1e12+0.5", |o| o.precision = 15),
            "1000000000000.5"
        );
    }

    // Expected values: Python `decimal` and `fractions`, which hold the typed
    // numbers exactly. As doubles, these gave 0.100000000006, 0.990000000005,
    // 0.889999999898, 0.0100000000093, 0.200000000001 and 0.0999999999767.
    #[test]
    fn typed_decimals_are_exact() {
        check(&[
            ("100000.1 - 100000", "0.1"),
            ("99999.99 - 99999", "0.99"),
            ("1234567.89 - 1234567", "0.89"),
            ("1000000.01 - 1000000", "0.01"),
            ("20000.3-20000.1", "0.2"),
            ("mod(100000.1,1)", "0.1"),
            ("1000000.1 % 1", "0.1"),
            ("-7.5 % 2", "-1.5"),
            ("1e30 % 7", "1"),
            ("5 % 0.3", "0.2"),
            ("1/3*3", "1"),
            ("2/3+1/3", "1"),
            ("1/8+1/3", "0.458333333333"),
            ("1e9*1.000000001 - 1e9 - 1", "0"),
            ("x=0.1;y=x*3;y-0.3", "x = 0.1 -> 0.1\ny = x*3 -> 0.3\n0"),
            // The same in the imaginary part, and in complex products.
            ("100000.1i - 100000i", "0.1i"),
            ("0.1i+0.2i-0.3i", "0"),
            ("(1+2i)/(3-4i)", "-0.2 + 0.4i"),
            ("(1+i)^10", "32i"),
            ("(2+3i)*(4-5i)", "23 + 2i"),
            ("1e20+i", "100000000000000000000 + i"),
        ]);
        // An exact number has as many digits as are asked for.
        let digits = |e, p| eval_with(e, |o| o.precision = p);
        assert_eq!(digits("1/7", 30), "0.142857142857142857142857142857");
        assert_eq!(digits("1e15+0.3", 20), "1000000000000000.3");
        assert_eq!(digits("123456789012345678.5", 30), "123456789012345678.5");
        assert_eq!(digits("2/3", 20), "0.66666666666666666667");
        let json = |e| eval_with(e, |o| o.output_format = OutputFormat::Json);
        assert!(json("0.1+0.2").contains(r#""real": 0.3,"#));
        // Not 2.0000000000000004 and 1.2246467991473532e-16.
        assert!(json("sqrt(2)^2").contains(r#""real": 2.0,"#));
        assert!(json("sin(pi)").contains(r#""real": 0.0,"#));
        assert!(json("e^(i pi)").contains(r#""imaginary": 0.0"#));
        assert!(json("-sqrt(-2)").contains(r#""imaginary": -1.4142135623731"#));
    }

    // Random expressions with the results of Python `fractions`, rounded half
    // up by Python to 12 significant digits and to 2 decimal places.
    #[test]
    fn exact_arithmetic_matches_python() {
        for (expr, expected) in PYTHON_AUTO_12 {
            assert_eq!(eval(expr), *expected, "{expr}");
        }
        for (expr, expected) in PYTHON_MONEY_FIXED_2 {
            let shown = eval_with(expr, |o| {
                o.notation = Notation::Fixed;
                o.precision = 2;
            });
            assert_eq!(shown, *expected, "{expr}");
        }
    }

    // Roots and logarithms that come out even: 0.5^2 = 0.25, 4^3 = 8^2,
    // 10^3 = 1000, 8^(1/3) = 2, 3^2 + 4^2 = 5^2.
    #[test]
    fn even_roots_and_logarithms_are_exact() {
        check(&[
            ("sqrt(0.25)", "0.5"),
            ("sqrt(2.25)-1.5", "0"),
            ("sqrt(-0.25)", "0.5i"),
            ("8^(2/3)", "4"),
            ("0.001^(1/3) - 0.1", "0"),
            ("root(1024,10)", "2"),
            ("cbrt(-0.008)", "-0.2"),
            ("4^-0.5", "0.5"),
            ("log(1000)*1e15 - 3e15", "0"),
            ("log(1e-30)", "-30"),
            ("log(2,8)*3", "1"),
            ("log2(0.125)", "-3"),
            ("hypot(0.3,0.4)", "0.5"),
            ("abs(3+4i)", "5"),
        ]);
    }

    #[test]
    fn logarithms_of_and_to_zero_are_errors() {
        assert!(error("log(5,0)").contains("base 0"));
        for expr in ["ln(0)", "log(0)", "log2(0)", "log(0,5)", "1/ln(0)"] {
            assert!(error(expr).contains("(0) is undefined"), "{expr}");
        }
        assert!(error("log(5,1)").contains("division by zero"));
    }

    #[test]
    fn thousands_commas_in_arguments_are_rejected() {
        for (expr, instead) in [
            ("log(1,000)", "write 1000 "),
            ("log(10,000)", "write 10000 "),
            ("max(1,500, 2,000)", "write 2000 "),
            ("min(2,500, 3,000)", "write 3000 "),
            ("pow(2,000)", "write 2000 "),
            ("atan2(1,000)", "write 1000 "),
            ("max(1,000.5)", "write 1000.5 "),
            ("sqrt(1,000)", "write 1000 "),
            ("max(sin(1,000),2)", "write 1000 "),
            // Only the uneven spacing tells these from separate numbers.
            ("max(1,500, 2,500)", "write 1500 "),
            ("max(1,500 ,2)", "write 1500 "),
            ("max(-1,500, 2)", "write -1500 "),
        ] {
            let message = error(expr);
            assert!(message.contains("thousands comma"), "{expr}: {message}");
            assert!(message.contains(instead), "{expr}: {message}");
        }
        check(&[
            ("max(1,500)", "500"),
            ("max(1, 500, 3)", "500"),
            ("max(1,500,2,500)", "500"),
            ("max(1,5000, 2)", "5000"),
            ("max(1.5,500, 2)", "500"),
            ("max(10, 200, 3000)", "3000"),
            ("atan2(1,100)", "0.00999966668667"),
            ("lcm(0,0)", "0"),
        ]);
    }

    #[test]
    fn numbers_out_of_range_are_errors() {
        for expr in ["1e-200^2", "1e-300*1e-300", "2^-1080", "7^-400", "e^-1000"] {
            assert!(error(expr).starts_with("result is too small"), "{expr}");
        }
        for expr in [
            "1e-200^2*1e300",
            "sin(1e-200^2)",
            "x=1e-200^2",
            "0+1e-200^2",
        ] {
            assert!(error(expr).contains("result is too small"), "{expr}");
        }
        assert!(error("1e-400").starts_with("1e-400 is too small"));
        for expr in ["1e400", "root(2,1e400)", "atan(1e400)", "1e400-1e400"] {
            assert!(error(expr).starts_with("1e400 is too large"), "{expr}");
        }
        for expr in ["1e200^2", "1/(1e200^2)", "atan(1e200^2)", "1e308+1e308"] {
            assert!(error(expr).contains("above 1.8e308"), "{expr}");
        }
        // Next to a larger number, a tiny one changes none of its digits.
        check(&[
            ("1e-200^2+1", "1"),
            ("1-1e-200^2", "1"),
            ("1/(e^-800+1)", "1"),
            ("1e-300/1e-5", "1e-295"),
            ("0*1e-300", "0"),
        ]);
    }

    // tan(90°) has no value. Only 1/tan and atan can make something of it.
    #[test]
    fn poles_are_not_used_as_numbers() {
        for expr in [
            "tan(90)",
            "sec(90)",
            "csc(180)",
            "min(tan(90),2)",
            "tan(90)+1",
            "e^-tan(90)",
            "tan(90)-tan(90)",
            "log(5,tan(90))",
        ] {
            let mut opts = Options::new(expr);
            opts.angle_unit = AngleUnit::Degrees;
            assert!(evaluate(opts).unwrap_err().contains("undefined"), "{expr}");
        }
        assert_eq!(degrees("1/tan(90)"), "0");
        assert_eq!(degrees("atan(tan(270))"), "-90");
    }

    // Whole turns come off the exact angle: 10^37 = 280 and 10^22 + 30 = 310
    // modulo 360, and 19^18 = 41 modulo 400 (Python integers). The values are
    // math.sin and math.cos of those angles.
    #[test]
    fn large_angles_in_degrees_are_reduced_exactly() {
        assert_eq!(degrees("sin(1e37)"), "-0.984807753012");
        assert_eq!(degrees("cos(1e38)"), "0.173648177667");
        assert_eq!(degrees("sin(1e22+30)"), "-0.766044443119");
        assert_eq!(degrees("sin(30^20)"), "0");
        assert_eq!(degrees("cos(45^17)"), "0.707106781187");
        assert_eq!(degrees("csc(-(37e-8))"), "-154853458.143");
        let gradians = |e| eval_with(e, |o| o.angle_unit = AngleUnit::Gradians);
        assert_eq!(gradians("sin(19^18)"), "0.600420225326");
        assert_eq!(gradians("sin(100/3)"), "0.5");
        assert_eq!(gradians("tan(50)"), "1");
    }

    // Expected values: Python `cmath`. For a real argument outside -1 to 1,
    // Python takes the other side of the branch cut, which is the conjugate.
    #[test]
    fn inverse_functions_of_large_numbers_are_accurate() {
        check(&[
            ("acos(93e3)", "12.1335019527i"),
            ("asin(-199408823.5)", "-1.57079632679 + 19.8040148453i"),
            ("asinh(-3e6)", "-15.6072700272"),
            ("asinh(67e6/(0.40i))", "-19.6296410898 - 1.57079632679i"),
            (
                "acos(-198141926.1670651-662472792.5630264i)",
                "1.86142212156 + 21.0474771522i",
            ),
            // The real part is 0.00034523429745657; next to the other part,
            // only 10 of its digits are certain.
            (
                "asin(242902.12067149227+703586268.2554413i)",
                "0.0003452342975 + 21.0648482944i",
            ),
            // On the branch cut of asinh, with digits no double holds.
            (
                "asinh(1567932.2931509623i)",
                "14.9584154791 + 1.57079632679i",
            ),
            (
                "atan(1.313160803404947e-19-1.1088033916306488i)",
                "1.57079632679 - 1.48216672281i",
            ),
            ("tanh(1400001.6331+1.03i)", "1"),
            ("tan(3+800i)", "i"),
            // The conventions that the page states.
            ("asin(2)", "1.57079632679 - 1.31695789692i"),
            ("acos(2)", "1.31695789692i"),
            ("atanh(2)", "0.549306144334 - 1.57079632679i"),
            ("acos(-2)", "3.14159265359 - 1.31695789692i"),
            // A typed imaginary part is not rounding noise.
            ("sqrt(-4-1e-20i)", "-2i"),
            ("ln(-1-1e-20i)", "-3.14159265359i"),
            ("arg(-1-1e-20i)", "-3.14159265359"),
        ]);
    }

    // True values, from Python `decimal` with 60 digits:
    // sqrt(2)*10^6 - 1414213 = 0.56237309504880..., pi*10^6 - 3141592 =
    // 0.65358979323846..., ln(1.0000000001) = 9.9999999995e-11. A double holds
    // the first 9, 9 and 6 digits of these.
    #[test]
    fn digits_lost_to_rounding_are_not_shown() {
        check(&[
            ("sqrt(2)*1e6 - 1414213", "0.562373095"),
            ("pi*1e6-3141592", "0.653589793"),
            ("ln(1.0000000001)", "0.0000000001"),
            ("(pi*1e10+1e-5)-pi*1e10", "0.00001"),
            // Nothing is lost here.
            ("sqrt(2)", "1.41421356237"),
            ("(1e10+1e-5i)*pi", "31415926535.9 + 0.0000314159265359i"),
            ("e^pi - pi^e", "0.681534914418"),
        ]);
        assert_eq!(
            eval_with("sqrt(2)", |o| o.precision = 15),
            "1.4142135623731"
        );
        // The true value is 0; what is left of it has one digit.
        let leftover = eval("sin(1e6 pi)");
        assert_eq!(
            leftover.trim_start_matches(['-', '0', '.']).len(),
            1,
            "{leftover}"
        );
        // floor of a number that could be anything is not a known whole number.
        assert_eq!(eval("floor(1/sin(1e6 pi))"), "-4000000000");
    }

    const PYTHON_AUTO_12: &[(&str, &str)] = &[
        ("abs((trunc(5.1432)-24.5366))", "19.5366"),
        ("(85.663 + 97579.607381)", "97665.270381"),
        ("(0.2412*83.72784)", "20.195155008"),
        ("floor(15580.997223)", "15580"),
        ("(345 - ((32*14705.53142)*85975.05347))", "-40457882859.5"),
        ("695", "695"),
        ("((2 - 24)+(2.8854*30.3740))", "65.6411396"),
        (
            "mod((-mod(98., 1.6e-11)), (-max(6.626e-11, 618, 0.812)))",
            "0",
        ),
        ("221", "221"),
        ("((-.801)-trunc(66.))", "-66.801"),
        ("max(.590, 1.0, 0.2014)", "1"),
        ("max(85954.62503, trunc(7.7340))", "85954.62503"),
        ("(0.49 * 6.626e8)", "324674000"),
        ("min((0.5+6), (.190 + 35343.394))", "6.5"),
        ("37489.5942", "37489.5942"),
        ("((12784.07456 % 8)-sign(96976.2059))", "-0.92544"),
        ("2.5e4", "25000"),
        ("(0.08-125158)", "-125157.92"),
        ("(7806.51 - (38+81))", "7687.51"),
        ("(44.653944 - 66.)", "-21.346056"),
        ("(23672.377+.214)", "23672.591"),
        (".821", "0.821"),
        ("((675830884249 / 26) - (8.2352+795257))", "25992700282.8"),
        ("(sign(5163.5)/(396007+817))", "0.00000252000887043"),
        ("66.", "66"),
        ("(ceil((.625)^2) % ((6.0 - 30))^-2)", "0"),
        ("5.3", "5.3"),
        ("(10812.5166 * 93.1914)", "1007633.55948"),
        ("(((.606 - 855065)-343) % 784874705623)", "-855407.394"),
        ("mod(716114068613, 2)", "1"),
        ("min(158125)", "158125"),
        ("1.6e7", "16000000"),
        ("floor((4.98712/191923))", "0"),
        ("0.353", "0.353"),
        ("78", "78"),
        ("round((-ceil(0.4175)))", "-1"),
        ("abs(5.22764)", "5.22764"),
        ("3.2", "3.2"),
        ("((45. / 256568))^1", "0.000175392098781"),
        ("(.184 + 6)", "6.184"),
        ("max(21629685416, .718)", "21629685416"),
        ("46.", "46"),
        ("((82298.2348-83754.95267) % 48.)", "-16.71787"),
        ("47.997252", "47.997252"),
        ("64.34632", "64.34632"),
        ("(.646)^-2", "2.3962656596"),
        ("mod((541309 * 587368553189), 7)", "2"),
        ("((3. - 9) % 63.)", "-6"),
        ("(-mod((9.22 / 8), floor(141264978968)))", "-1.1525"),
        ("0.4", "0.4"),
        ("((7.711927)^1 % (289559*6.626e6))", "7.711927"),
        ("95.", "95"),
        ("sign(min(0.69))", "1"),
        ("94.2130", "94.213"),
        ("((-(-2.5e-3)) - min(407088, 17, 1886.68143))", "-16.9975"),
        ("abs(round(709))", "709"),
        ("min((19.0711*.72))", "13.731192"),
        ("mod((31 - 3e7), sign(6.))", "0"),
        ("528497", "528497"),
        ("(-0.522)", "-0.522"),
    ];
    const PYTHON_MONEY_FIXED_2: &[(&str, &str)] = &[
        ("(23918.37/76193)", "0.31"),
        (
            "(192688.73 / ((501903.070*5.88) - mod(2186.5, 31096.301)))",
            "0.07",
        ),
        ("((-217424.31)/(21287.47)^4)", "0"),
        ("2885964.09", "2885964.09"),
        (
            "(ceil(164424.8) - ((14 - 6.40)*(311550.696-3072.73)))",
            "-2180007.54",
        ),
        ("sign(7871819.0)", "1"),
        ("(min(1843.4) * (3.972 + 57.616))", "113531.32"),
        ("(541.995 * 6553722)", "3552084555.39"),
        ("(35.980-960475.1)", "-960439.12"),
        ("(round(25257.1) / 30.610)", "825.12"),
        ("7371718.51", "7371718.51"),
        (
            "(((515 / 42.12) % max(3824.01, 106125.01, 8278219.80)))^-2",
            "0.01",
        ),
        ("20281.01", "20281.01"),
        ("(6121.04 + 7.97)", "6129.01"),
        ("(-(6126025.6 - 5633.3))", "-6120392.3"),
        (
            "round(max((48928.0+630581.3), min(9.76, 6083.02, 98796.3)))",
            "679509",
        ),
        ("204888.206", "204888.21"),
        ("(2138.8 - 111237)", "-109098.2"),
        ("(abs(652.306)+144524.4)", "145176.71"),
        ("((4085.88)^2-(434443.62+418975))", "15840996.75"),
        ("abs(ceil((7356*427)))", "3141012"),
        ("trunc(4.42)", "4"),
        ("63038.6", "63038.6"),
        ("4008.72", "4008.72"),
        ("((35-1308.702) % (752028.22 - 9702.887))", "-1273.7"),
        ("(8.27 + floor(8080.1))", "8088.27"),
        ("683637.0", "683637"),
        (
            "(((-1929.991)-(89.91 - 4351114.44)) % ((-8.57) * ceil(39.13)))",
            "333.74",
        ),
        (
            "((3593.65*32857.257) - ((236.45 - 7535.81)/9.444))",
            "118078254.53",
        ),
        ("6262", "6262"),
        (
            "((33747.79 - 6.5)+(trunc(83.28)/mod(34314.087, 817637)))",
            "33741.29",
        ),
        ("15675.76", "15675.76"),
        ("(70356.60 * (80872.04/4.87))", "1168353546.09"),
        ("(-floor(88))", "-88"),
        ("(702932 + mod(962609, 7439546.991))", "1665541"),
        ("(((2.1)^3 * (7.7)^4) - 486.13)", "32069.1"),
        ("54.43", "54.43"),
        ("(min(9575, 6.704) % 9022)", "6.7"),
        ("(6953510.51*35381)", "246022155354.31"),
        ("(3.19*2.75)", "8.77"),
    ];
}
