//! Numbers that are not fractions: a midpoint with 2560 bits and a radius that is certain to
//! contain the true value. The range of f64 has 2046 binary places, so sums in which large
//! terms cancel still have all their digits, and what cannot be told from 0 really is below it.
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

const BITS: u64 = 2560;
/// Binary places of the fixed-point numbers inside the functions below.
const PLACES: u64 = BITS + 128;
/// The functions are good to 2^SLACK units in the last of these places. The estimates in the
/// comments stay well below it.
const SLACK: u64 = 64;
/// Results outside 2^-1022 to 2^1024 are refused.
const TOP: i64 = 1024;
const BOTTOM: i64 = -1022;
/// Radii below this are not distinguished, to keep the numbers short.
const FLOOR: i64 = -5000;

pub const RANGE: &str = "a number in this calculation is too large or too small (the limits are about 1e308 and 1e-308)";
const LOST: &str = "large numbers in this calculation cancel, and no digit of the rest is certain: rewrite the expression without the difference of nearly equal numbers";

/// (middle ± radius) * 2^exponent. Either the middle is 0 and the value below 2^-1022, or at
/// least one digit and the sign are certain; `new` refuses everything else.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Ball {
    middle: BigInt,
    radius: BigInt,
    exponent: i64,
}

type Known = HashMap<(&'static str, Ball), Result<Ball, String>>;

thread_local! {
    /// Results of the slow functions. An expression with several “in” is calculated once for
    /// every reading, with mostly the same numbers.
    static KNOWN: RefCell<Known> = RefCell::default();
}

/// Called at the start of every calculation, so that the memory stays small.
pub fn forget() {
    KNOWN.with_borrow_mut(Known::clear);
}

fn shift(n: &BigInt, by: i64) -> BigInt {
    if by >= 0 { n << by as u64 } else { n >> by.unsigned_abs() }
}

/// The same for a radius, rounded up.
fn shift_up(n: &BigInt, by: i64) -> BigInt {
    if by >= 0 { n << by as u64 } else { (n >> by.unsigned_abs()) + 1 }
}

fn one(places: u64) -> BigInt {
    BigInt::one() << places
}

impl Ball {
    fn new(mut middle: BigInt, mut radius: BigInt, mut exponent: i64) -> Result<Ball, String> {
        let extra = middle.bits().max(radius.bits()).saturating_sub(BITS);
        if extra > 0 {
            middle >>= extra;
            radius = (radius >> extra) + 2;
            exponent += extra as i64;
        }
        if middle.abs() <= &radius << 4 {
            let mut bound = middle.abs() + radius;
            if bound.bits() as i64 + exponent > BOTTOM {
                return Err(LOST.into());
            }
            if exponent < FLOOR {
                bound = shift_up(&bound, exponent - FLOOR);
                exponent = FLOOR;
            }
            return Ok(Ball { middle: BigInt::zero(), radius: bound, exponent });
        }
        let size = middle.bits() as i64 + exponent;
        if !(BOTTOM + 1..=TOP).contains(&size) {
            return Err(RANGE.into());
        }
        Ok(Ball { middle, radius, exponent })
    }

    pub fn from_fraction(q: &BigRational) -> Result<Ball, String> {
        let up = (BITS + q.denom().bits()).saturating_sub(q.numer().bits());
        let (quotient, rest) = (q.numer() << up).div_rem(q.denom());
        Ball::new(quotient, BigInt::from(u8::from(!rest.is_zero())), -(up as i64))
    }

    pub fn pi() -> Result<Ball, String> {
        Ball::from_fixed(pi().clone(), BigInt::zero())
    }

    pub fn is_zero(&self) -> bool {
        self.middle.is_zero()
    }

    pub fn is_negative(&self) -> bool {
        self.middle.is_negative()
    }

    pub fn middle(&self) -> BigRational {
        if self.exponent >= 0 { BigRational::from_integer(shift(&self.middle, self.exponent)) } else { BigRational::new(self.middle.clone(), one(self.exponent.unsigned_abs())) }
    }

    /// How many decimal digits are certain.
    pub fn digits(&self) -> u32 {
        let bits = self.middle.bits().saturating_sub(self.radius.bits() + 1);
        (bits as f64 * std::f64::consts::LOG10_2) as u32
    }

    /// The whole part, rounded towards 0. A value that cannot be told from a whole number is it.
    pub fn whole_part(&self) -> BigInt {
        let q = self.middle();
        let near = q.round();
        let radius = BigRational::from_integer(self.radius.clone()) * if self.exponent >= 0 { BigRational::from_integer(one(self.exponent as u64)) } else { BigRational::new(BigInt::one(), one(self.exponent.unsigned_abs())) };
        if (&q - &near).abs() <= radius { near.to_integer() } else { q.to_integer() }
    }

    pub fn neg(&self) -> Ball {
        Ball { middle: -&self.middle, ..self.clone() }
    }

    pub fn add(&self, other: &Ball) -> Result<Ball, String> {
        let exponent = self.exponent.min(other.exponent);
        let (a, b) = (self.exponent - exponent, other.exponent - exponent);
        Ball::new(shift(&self.middle, a) + shift(&other.middle, b), shift(&self.radius, a) + shift(&other.radius, b), exponent)
    }

    pub fn mul(&self, other: &Ball) -> Result<Ball, String> {
        let radius = self.middle.abs() * &other.radius + other.middle.abs() * &self.radius + &self.radius * &other.radius;
        Ball::new(&self.middle * &other.middle, radius, self.exponent + other.exponent)
    }

    /// For a value other than 0.
    pub fn inverse(&self) -> Result<Ball, String> {
        let size = self.middle.abs();
        let up = BITS + size.bits();
        let top = one(up);
        // 1/(m - r) - 1/m = r / (m (m - r))
        let radius = (&top * &self.radius) / (&size * (&size - &self.radius)) + 2;
        let quotient = top / size;
        Ball::new(if self.is_negative() { -quotient } else { quotient }, radius, -(up as i64) - self.exponent)
    }

    pub fn ln10() -> Result<Ball, String> {
        static LN10: OnceLock<Result<Ball, String>> = OnceLock::new();
        LN10.get_or_init(|| Ball::from_fraction(&BigRational::from_integer(10.into()))?.ln()).clone()
    }

    fn fixed(&self) -> BigInt {
        shift(&self.middle, self.exponent + PLACES as i64)
    }

    fn fixed_radius(&self) -> BigInt {
        shift_up(&self.radius, self.exponent + PLACES as i64)
    }

    fn remember(&self, name: &'static str, f: fn(&Ball) -> Result<Ball, String>) -> Result<Ball, String> {
        let key = (name, self.clone());
        if let Some(known) = KNOWN.with_borrow(|k| k.get(&key).cloned()) {
            return known;
        }
        let result = f(self);
        KNOWN.with_borrow_mut(|k| k.insert(key, result.clone()));
        result
    }

    fn from_fixed(value: BigInt, radius: BigInt) -> Result<Ball, String> {
        Ball::new(value, radius + one(SLACK), -(PLACES as i64))
    }

    pub fn exp(&self) -> Result<Ball, String> {
        self.remember("exp", Ball::new_exp)
    }

    fn new_exp(&self) -> Result<Ball, String> {
        let (x, radius) = (self.fixed(), self.fixed_radius());
        if x.abs() > one(PLACES + 10) {
            return Err(RANGE.into());
        }
        if radius > one(PLACES) {
            return Err(LOST.into());
        }
        let (turns, rest) = (&x + (ln2() >> 1u32)).div_mod_floor(ln2());
        let value = exp_small(&(rest - (ln2() >> 1u32)), PLACES);
        // e^r - 1 <= 2 r for r <= 1, and the value is below 2.
        Ball::new(value, radius * 4 + one(SLACK), turns.to_i64().ok_or(RANGE)? - PLACES as i64)
    }

    /// For a value above 0.
    pub fn ln(&self) -> Result<Ball, String> {
        self.remember("ln", Ball::new_ln)
    }

    fn new_ln(&self) -> Result<Ball, String> {
        // value = f * 2^k with f from 0.75 to 1.5, so that nothing cancels close to 1.
        let mut k = self.middle.bits() as i64 + self.exponent;
        let mut f = shift(&self.middle, self.exponent - k + PLACES as i64);
        if f < BigInt::from(3) << (PLACES - 2) {
            f <<= 1u32;
            k -= 1;
        }
        let start = (&f >> (PLACES - 60)).to_f64().unwrap_or(1.0) / 60f64.exp2();
        let (mut y, mut places) = (BigInt::from((start.ln() * 60f64.exp2()) as i64), 60);
        // Halley's method: y + 2 (f - e^y) / (f + e^y) has three times as many digits as y.
        for next in [192, 576, 1664, PLACES] {
            y <<= next - places;
            places = next;
            let (f, e) = (&f >> (PLACES - places), exp_small(&y, places));
            y += ((&f - &e) << (places + 1)) / (f + e);
        }
        // ln m - ln(m - r) <= r / (m - r)
        let radius = (&self.radius << PLACES) / (&self.middle - &self.radius) + 1;
        Ball::from_fixed(y + ln2() * k, radius)
    }

    /// Sine, or cosine with a quarter turn more. For values up to about 1e6.
    fn wave(&self, quarters: u32) -> Result<Ball, String> {
        let (n, rest) = self.fixed().div_mod_floor(&(pi() >> 1u32));
        let quadrant = (n + quarters).mod_floor(&BigInt::from(4)).to_u32().unwrap_or(0);
        let value = wave_small(&rest, quadrant % 2 == 1);
        Ball::from_fixed(if quadrant < 2 { value } else { -value }, self.fixed_radius())
    }

    pub fn sin(&self) -> Result<Ball, String> {
        self.remember("sin", Ball::new_sin)
    }

    fn new_sin(&self) -> Result<Ball, String> {
        self.wave(0)
    }

    pub fn cos(&self) -> Result<Ball, String> {
        self.remember("cos", Ball::new_cos)
    }

    fn new_cos(&self) -> Result<Ball, String> {
        self.wave(1)
    }

    pub fn atan(&self) -> Result<Ball, String> {
        self.remember("atan", Ball::new_atan)
    }

    fn new_atan(&self) -> Result<Ball, String> {
        let x = self.fixed();
        let value = if x.abs() <= one(PLACES) {
            atan_small(x)
        } else {
            let half = pi() >> 1u32;
            let rest = atan_small(one(2 * PLACES) / &x);
            if x.is_negative() { -half - rest } else { half - rest }
        };
        Ball::from_fixed(value, self.fixed_radius())
    }

    /// Arguments that rounding moved past 1 count as 1.
    pub fn asin(&self) -> Result<Ball, String> {
        self.remember("asin", Ball::new_asin)
    }

    fn new_asin(&self) -> Result<Ball, String> {
        let (x, radius, one) = (self.fixed(), self.fixed_radius(), one(PLACES));
        // sqrt(1 - x^2)
        let other = |x: &BigInt| (&one * &one - x * x).max(BigInt::zero()).sqrt();
        // asin x = 2 atan(x / (1 + sqrt(1 - x^2)))
        let at = |x: BigInt| {
            let x = x.clamp(-&one, one.clone());
            let below = &one + other(&x);
            atan_small((x << PLACES) / below) * 2
        };
        let end = x.abs() + &radius;
        if end < one {
            // The slope is at most 1 / sqrt(1 - end^2), and the root of a number above 0 is not 0.
            let slack = (radius << PLACES) / other(&end) + 1;
            return Ball::from_fixed(at(x), slack);
        }
        let (low, high) = (at(&x - &radius), at(x + radius));
        Ball::from_fixed((&low + &high) >> 1u32, high - low)
    }
}

/// e^x for |x| < 1, from x / 2^20 and squaring back, which multiplies rounding errors by 2^20.
/// The series is split into 8 sums, for 1, x, ... x^7 times powers of x^8, so that most of its
/// steps are divisions by a small number.
fn exp_small(x: &BigInt, places: u64) -> BigInt {
    const HALVINGS: u32 = 20;
    let times = |a: &BigInt, b: &BigInt| -> BigInt { (a * b) >> places };
    let x = x >> HALVINGS;
    let square = times(&x, &x);
    let fourth = times(&square, &square);
    let eighth = times(&fourth, &fourth);
    let mut sums: [BigInt; 8] = Default::default();
    let (mut term, mut n) = (one(places), 0u32);
    while !term.is_zero() {
        sums[(n % 8) as usize] += &term;
        n += 1;
        term /= n;
        if n % 8 == 0 {
            term = times(&term, &eighth);
        }
    }
    let mut sum = sums.iter().rev().fold(BigInt::zero(), |sum, part| times(&sum, &x) + part);
    for _ in 0..HALVINGS {
        sum = times(&sum, &sum);
    }
    sum
}

/// sin x or cos x for x from 0 to pi/2, from the series.
fn wave_small(x: &BigInt, cosine: bool) -> BigInt {
    let square = (x * x) >> PLACES;
    let (mut term, mut n) = if cosine { (one(PLACES), 1u32) } else { (x.clone(), 2) };
    let mut sum = term.clone();
    while !term.is_zero() {
        term = -((&term * &square) >> PLACES) / (n * (n + 1));
        sum += &term;
        n += 2;
    }
    sum
}

/// atan x for |x| <= 1, after halving the angle 8 times.
fn atan_small(x: BigInt) -> BigInt {
    if x.is_negative() {
        return -atan_small(-x);
    }
    let (one, mut x) = (one(2 * PLACES), x);
    for _ in 0..8 {
        let below = (BigInt::one() << PLACES) + (&one + &x * &x).sqrt();
        x = (x << PLACES) / below;
    }
    let square = (&x * &x) >> PLACES;
    let (mut power, mut sum) = (x.clone(), x);
    for n in 1u32.. {
        power = (power * &square) >> PLACES;
        if power.is_zero() {
            break;
        }
        let term = &power / (2 * n + 1);
        if n % 2 == 1 { sum -= term } else { sum += term }
    }
    sum << 8u32
}

/// The sum of s^k / ((2k+1) n^(2k+1)): atan(1/n) for s = -1 and artanh(1/n) for s = 1.
fn series(n: u32, sign: i32) -> BigInt {
    let mut power = one(PLACES) / n;
    let mut sum = power.clone();
    for k in 1u32.. {
        power = power * sign / (n * n);
        if power.is_zero() {
            break;
        }
        sum += &power / (2 * k + 1);
    }
    sum
}

fn pi() -> &'static BigInt {
    static PI: OnceLock<BigInt> = OnceLock::new();
    // Machin: pi = 16 atan(1/5) - 4 atan(1/239)
    PI.get_or_init(|| series(5, -1) * 16 - series(239, -1) * 4)
}

fn ln2() -> &'static BigInt {
    static LN2: OnceLock<BigInt> = OnceLock::new();
    LN2.get_or_init(|| series(3, 1) * 2)
}
