//! The formula with floating-point numbers: its value, a limit for the rounding error of that
//! value, and its derivative (forward automatic differentiation).
use crate::ast::{Ast, F};
use std::cell::Cell;
use std::f64::consts::PI;

const EPS: f64 = f64::EPSILON;
/// The smallest number above 0.
const TINY: f64 = 5e-324;
/// 2^-900. Smaller results are stored with a power of two of their own, so that (x - 1.3)^55 has
/// a value and a sign everywhere next to 1.3.
const LOW: f64 = 1.183_052_186_166_774_7e-271;
/// The powers of two change in steps of this.
const SHIFT: i64 = 400;
/// Next to its power of two, a number is from 2^(TOP - SHIFT) to 2^TOP. Then the product of two
/// is not too small, and the slope of x at 1e-320 is not too large.
const TOP: i64 = -80;
/// The lowest power of two that is kept apart; even 500 of them multiplied fit into an i64.
const LEAST: f64 = -1e15;

pub const TOO_LARGE: &str = "the numbers are too large";

/// A value, a limit for its rounding error, and the slope. All three are times 2^s.
#[derive(Clone, Copy, Debug)]
pub struct Val {
    pub v: f64,
    pub e: f64,
    pub d: f64,
    /// Not 0 only for numbers that are too close to 0 for an f64.
    pub s: i64,
}

/// 2^n
fn two(n: i64) -> f64 {
    match n {
        1024.. => f64::INFINITY,
        -1022..=1023 => f64::from_bits(((n + 1023) as u64) << 52),
        -1074..=-1023 => f64::from_bits(1 << (n + 1074)),
        _ => 0.0,
    }
}

/// x * 2^n, in two steps because 2^n alone can be too small or too large.
fn times(x: f64, n: i64) -> f64 {
    // 0 times infinity is not a number.
    if x == 0.0 { x } else { x * two(n / 2) * two(n - n / 2) }
}

/// x * 2^n, but never 0 or infinite if x is not.
fn shift(x: f64, n: i64) -> f64 {
    let y = times(x, n);
    if x == 0.0 || !x.is_finite() || n == 0 { x } else if y == 0.0 { TINY.copysign(x) } else { y.clamp(f64::MIN, f64::MAX) }
}

/// A whole number that is stored exactly.
fn whole(x: f64) -> bool {
    x.abs() <= 9_007_199_254_740_992.0 && x.fract() == 0.0
}

impl Val {
    fn new(v: f64, e: f64, d: f64) -> Val {
        Val { v, e, d, s: 0 }
    }

    /// 1 or -1, or 0 if the rounding error is larger than the value.
    pub fn sign(&self) -> i8 {
        if self.v.abs() <= self.e || self.v == 0.0 { 0 } else if self.v > 0.0 { 1 } else { -1 }
    }

    /// Zero without any rounding.
    pub fn is_zero(&self) -> bool {
        self.v == 0.0 && self.e == 0.0
    }

    /// The value as an ordinary number; 0 if it is too close to 0 for one.
    pub fn number(&self) -> f64 {
        times(self.v, self.s)
    }

    pub fn slope(&self) -> f64 {
        times(self.d, self.s)
    }

    /// Times 2^-s, for comparing with a value that has this s. Too small numbers keep their sign.
    pub fn scaled(&self, s: i64) -> Val {
        let n = self.s.saturating_sub(s);
        Val { v: shift(self.v, n), e: shift(self.e, n), d: shift(self.d, n), s }
    }

    fn size(&self) -> f64 {
        self.v.abs().max(self.e)
    }

    /// The same with v (or e, if that is larger) from 2^(TOP - SHIFT) to 2^TOP.
    fn centred(self) -> Val {
        let mut a = self;
        if a.size() == 0.0 || !a.size().is_finite() {
            return a;
        }
        while a.size() < two(TOP - SHIFT) {
            a = a.scaled(a.s.saturating_sub(SHIFT));
        }
        while a.size() > two(TOP) {
            a = a.scaled(a.s.saturating_add(SHIFT));
        }
        a
    }

    /// With s = 0 if the number is not too small for that.
    fn tidy(self) -> Val {
        if self.s == 0 {
            return self;
        }
        let size = self.size();
        // Exactly zero, but the slope can be something else.
        if size == 0.0 || (size.log2() as i64).saturating_add(self.s) > -900 {
            let n = self.s;
            // Too large is an error, not the largest number.
            return Val { v: times(self.v, n), e: times(self.e, n), d: shift(self.d, n), s: 0 };
        }
        self.centred()
    }
}

/// What applies to the whole formula.
#[derive(Debug, Default)]
pub struct Setting {
    pub degrees: bool,
    /// The work so far: about 1 for a sum or product.
    pub work: Cell<u64>,
}

impl Setting {
    fn spend(&self, n: u64) {
        self.work.set(self.work.get() + n);
    }
}

/// Why there is no value.
pub type No = &'static str;

#[derive(Debug)]
pub enum Node {
    Const(Val),
    X,
    Neg(Box<Node>),
    Sum(Vec<(bool, Node)>),
    Prod(Vec<(bool, Node)>),
    /// With the exponent as a fraction if it is one.
    Pow(Box<Node>, Box<Node>, Option<(i64, i64)>),
    Call(F, Box<Node>),
}

/// A tree in which every part without the unknown is already a number.
pub fn compile(a: &Ast, set: &Setting) -> Result<Node, No> {
    let list = |ts: &[(bool, Ast)]| ts.iter().map(|(s, t)| compile(t, set).map(|n| (*s, n))).collect::<Result<Vec<_>, No>>();
    let node = match a {
        Ast::Num(n) => Node::Const(Val::new(n.v, if n.exact { 0.0 } else { n.v.abs() * EPS }, 0.0)),
        Ast::Pi => Node::Const(Val::new(PI, PI * EPS, 0.0)),
        Ast::E => Node::Const(Val::new(std::f64::consts::E, std::f64::consts::E * EPS, 0.0)),
        Ast::Var(_) => return Ok(Node::X),
        Ast::Neg(a) => Node::Neg(Box::new(compile(a, set)?)),
        Ast::Sum(ts) => Node::Sum(list(ts)?),
        Ast::Prod(ts) => Node::Prod(list(ts)?),
        Ast::Pow(b, x) => Node::Pow(Box::new(compile(b, set)?), Box::new(compile(x, set)?), x.written_fraction()),
        Ast::Call(f, u) => Node::Call(*f, Box::new(compile(u, set)?)),
    };
    if a.has_var() {
        return Ok(node);
    }
    node.at(0.0, 0.0, set).map(Node::Const)
}

impl Node {
    pub fn at(&self, x: f64, ex: f64, set: &Setting) -> Result<Val, No> {
        set.spend(1);
        let out = match self {
            Node::Const(v) => return Ok(*v),
            Node::X => return Ok(Val::new(x, ex, 1.0)),
            Node::Neg(a) => {
                let a = a.at(x, ex, set)?;
                Val { v: -a.v, d: -a.d, ..a }
            }
            Node::Sum(ts) => {
                let mut s = Val::new(0.0, 0.0, 0.0);
                for (i, (minus, t)) in ts.iter().enumerate() {
                    let t = t.at(x, ex, set)?;
                    let t = if *minus { Val { v: -t.v, d: -t.d, ..t } } else { t };
                    s = if i == 0 { t } else { add(s, t) };
                }
                s
            }
            Node::Prod(fs) => {
                let mut p = Val::new(1.0, 0.0, 0.0);
                for (i, (under, f)) in fs.iter().enumerate() {
                    let f = f.at(x, ex, set)?;
                    p = if i == 0 && !under { f } else { product(p, f, *under)? };
                }
                p
            }
            Node::Pow(b, x1, frac) => {
                set.spend(6);
                power(b.at(x, ex, set)?, x1.at(x, ex, set)?, *frac)?
            }
            Node::Call(f, u) => call(*f, u.at(x, ex, set)?, set)?,
        };
        if !out.v.is_finite() || !out.e.is_finite() {
            return Err(TOO_LARGE);
        }
        Ok(out)
    }
}

fn add(a: Val, b: Val) -> Val {
    let zero = |a: &Val| a.size() == 0.0 && a.d == 0.0;
    if a.s != b.s && !zero(&a) && !zero(&b) {
        let s = a.s.max(b.s);
        return add(a.scaled(s), b.scaled(s));
    }
    let v = a.v + b.v;
    let part = v - a.v;
    // What was lost by rounding.
    let exact = (a.v - (v - part)) + (b.v - part) == 0.0;
    let s = if a.s != b.s && zero(&a) { b.s } else { a.s };
    Val { v, e: a.e + b.e + if exact { 0.0 } else { EPS * v.abs() }, d: a.d + b.d, s }.tidy()
}

fn product(p: Val, f: Val, under: bool) -> Result<Val, No> {
    if under && (f.v.abs() <= f.e || f.v == 0.0) {
        return Err("it divides by zero");
    }
    let of = |p: Val, f: Val| {
        let whole = p.s == 0 && f.s == 0 && whole(p.v) && whole(f.v);
        if under {
            let v = p.v / f.v;
            let exact = v == 0.0 || (whole && self::whole(v) && v * f.v == p.v);
            Val { v, e: (p.e + v.abs() * f.e) / f.v.abs() + if exact { 0.0 } else { EPS * v.abs() }, d: (p.d - v * f.d) / f.v, s: p.s.saturating_sub(f.s) }
        } else {
            let v = p.v * f.v;
            let exact = v == 0.0 || (whole && self::whole(v));
            Val { v, e: p.e * (f.v.abs() + f.e) + p.v.abs() * f.e + if exact { 0.0 } else { EPS * v.abs() }, d: p.d * f.v + p.v * f.d, s: p.s.saturating_add(f.s) }
        }
    };
    let out = of(p, f);
    // Too small to be exact or to be stored at all, or a part of it was too large.
    let again = !out.size().is_finite() || (out.size() < LOW && p.size() != 0.0 && f.size() != 0.0);
    let out = if again { of(p.centred(), f.centred()) } else { out };
    Ok(out.tidy())
}

/// 2^l with a power of two of its own.
fn power_of_two(l: f64) -> (f64, i64) {
    let l = l.max(LEAST);
    let k = if l > -900.0 { 0.0 } else { ((l - TOP as f64) / SHIFT as f64).ceil() * SHIFT as f64 };
    ((l - k).exp2(), k as i64)
}

/// b^n for b*2^s above 0, with a power of two and the relative rounding error.
fn power_of(b: f64, s: i64, n: f64) -> (f64, i64, f64) {
    if s == 0 {
        let v = b.powf(n);
        if v >= LOW || b == 0.0 {
            return (v, 0, if whole(b) && whole(n) && whole(v) && n >= 0.0 { 0.0 } else { 2.0 * EPS });
        }
    }
    let l = n * (b.log2() + s as f64);
    let (v, k) = power_of_two(l);
    (v, k, (4.0 * EPS * (l.abs() + n.abs() + 1.0)).min(0.05))
}

fn power(b: Val, x: Val, frac: Option<(i64, i64)>) -> Result<Val, No> {
    if let Some((p, 1)) = frac {
        if p == 0 {
            return Ok(Val::new(1.0, 0.0, 0.0));
        }
        return raise(b, Val::new(p as f64, 0.0, 0.0));
    }
    if b.v < 0.0 && b.v.abs() > b.e {
        if x.v.fract() == 0.0 && x.e == 0.0 && x.d == 0.0 {
            return raise(b, x);
        }
        // A root with an odd number: (-8)^(1/3) = -2.
        return match frac {
            Some((p, q)) if q % 2 != 0 => {
                let r = raise(Val { v: -b.v, d: -b.d, ..b }, x)?;
                Ok(if p % 2 != 0 { Val { v: -r.v, d: -r.d, ..r } } else { r })
            }
            _ => Err("a negative number to a power that is not whole is not a real number"),
        };
    }
    raise(b, x)
}

fn raise(b: Val, x: Val) -> Result<Val, No> {
    let x = x.scaled(0);
    let b = if b.size() < LOW { b.centred() } else { b };
    let zero = b.v.abs() <= b.e;
    if zero && x.v <= x.e {
        return Err(if x.v.abs() <= x.e { "0^0 has no value" } else { "it divides by zero" });
    }
    if x.v == 1.0 && x.e == 0.0 && x.d == 0.0 {
        return Ok(b);
    }
    if x.v == 0.0 && x.e == 0.0 && b.v > 0.0 {
        // e^0 is exactly 1.
        return Ok(Val::new(1.0, 0.0, if x.d == 0.0 { 0.0 } else { (b.v.ln() + b.s as f64 * std::f64::consts::LN_2) * x.d }));
    }
    let is_whole = x.v.fract() == 0.0 && x.e == 0.0;
    if zero && !is_whole {
        let slope = if b.d == 0.0 { 0.0 } else if x.v < 1.0 { f64::INFINITY.copysign(b.d) } else { 0.0 };
        let (e, s, _) = power_of(2.0 * b.e, b.s, x.v);
        return Ok(Val { v: 0.0, e, d: slope, s });
    }
    let sign = if b.v < 0.0 && is_whole && (x.v % 2.0).abs() == 1.0 { -1.0 } else { 1.0 };
    let log = b.v.abs().ln() + b.s as f64 * std::f64::consts::LN_2;
    // Where the sign of b is not certain, the power is somewhere between 0 and the largest one.
    let most = b.v.abs() + if zero { b.e } else { 0.0 };
    let (v, s, rounding) = power_of(most, b.s, x.v);
    let (v, e) = if zero {
        (sign * v * (b.v.abs() / most.max(TINY)).powf(x.v), v * (1.0 + rounding))
    } else {
        let by_exponent = if x.e == 0.0 { 0.0 } else { (v * log).abs() * x.e };
        let e = (x.v * (v / b.v)).abs() * b.e + by_exponent + rounding * v;
        // e^(-1e20) is above 0, however uncertain the exponent is.
        (sign * v, if s < 0 { e.min(0.05 * v) } else { e })
    };
    let inner = if b.d == 0.0 || b.v == 0.0 { 0.0 } else { x.v * (v / b.v) * b.d };
    // In another order, the parts are not too large.
    let inner = if inner.is_finite() { inner } else { v * b.d / b.v * x.v };
    let outer = if x.d == 0.0 || v == 0.0 { 0.0 } else { v * log * x.d };
    // Only the sign of an extremely steep slope matters.
    let d = if inner.is_infinite() { f64::MAX.copysign(inner) } else { inner + outer };
    Ok(Val { v, e, d, s }.tidy())
}

/// Exact at multiples of 90 degrees.
fn sin_cos_degrees(u: f64) -> (f64, f64) {
    let r = u % 360.0;
    let quarter = (r / 90.0).round();
    let (s, c) = ((r - 90.0 * quarter) * (PI / 180.0)).sin_cos();
    match (quarter as i64).rem_euclid(4) {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

/// A function of a number that is too close to 0 for an f64, if that matters.
fn call_low(f: F, a: Val, set: &Setting) -> Option<Val> {
    let a = a.centred();
    let times = |k: f64| Val { v: a.v * k, e: a.e * k + 2.0 * EPS * a.v.abs() * k, d: a.d * k, s: a.s }.tidy();
    let unit = if set.degrees { PI / 180.0 } else { 1.0 };
    let known = a.v > a.e;
    // Roots need a power of two that can be divided.
    let split = |n: i64| {
        let rest = a.s.rem_euclid(n);
        let part = Val { s: 0, ..a }.scaled(-rest);
        (part.v, part.e, part.d, (a.s - rest) / n)
    };
    Some(match f {
        F::Sin | F::Tan => times(unit),
        F::Asin | F::Atan => times(1.0 / unit),
        F::Sinh | F::Tanh | F::Asinh | F::Atanh => times(1.0),
        F::Abs => Val { v: a.v.abs(), d: if a.v == 0.0 { 0.0 } else { a.d * a.v.signum() }, ..a },
        F::Sqrt if known => {
            let (v, e, d, s) = split(2);
            let r = v.sqrt();
            Val { v: r, e: e / r + 2.0 * EPS * r, d: d / (2.0 * r), s }.tidy()
        }
        F::Cbrt if known || -a.v > a.e => {
            let (v, e, d, s) = split(3);
            let r = v.cbrt();
            Val { v: r, e: e / (r * r) + 2.0 * EPS * r.abs(), d: d / (3.0 * r * r), s }.tidy()
        }
        F::Ln | F::Log10 | F::Log2 if known => {
            let base = match f {
                F::Ln => 1.0,
                F::Log10 => std::f64::consts::LN_10,
                _ => std::f64::consts::LN_2,
            };
            let v = (a.v.ln() + a.s as f64 * std::f64::consts::LN_2) / base;
            Val::new(v, a.e / (a.v - a.e) / base + 4.0 * EPS * v.abs(), (a.d / a.v / base).clamp(f64::MIN, f64::MAX))
        }
        _ => return None,
    })
}

fn call(f: F, a: Val, set: &Setting) -> Result<Val, No> {
    if a.s != 0 || (a.v != 0.0 && a.v.abs() < LOW) {
        if let Some(out) = call_low(f, a, set) {
            set.spend(3);
            return Ok(out);
        }
    }
    let a = Val { v: a.number(), ..a.scaled(0) };
    let (u, e) = (a.v, a.e);
    // These come closer and closer to 0.
    let far = match f {
        F::Exp if u < -600.0 => Some((1.0, u, 1.0)),
        F::Sech if u.abs() > 600.0 => Some((2.0, -u.abs(), -u.signum())),
        F::Csch if u.abs() > 600.0 => Some((2.0 * u.signum(), -u.abs(), -u.signum())),
        _ => None,
    };
    if let Some((times, u, slope)) = far {
        set.spend(3);
        let (v, s) = power_of_two(u / std::f64::consts::LN_2);
        let v = times * v;
        return Ok(Val { v, e: v.abs() * (e + 4.0 * EPS * u.abs()).min(0.05), d: slope * v * a.d, s }.tidy());
    }
    // Large angles take much longer.
    set.spend(if f.takes_angle() && u.abs() > 1e5 { 40 } else { 3 });
    const RANGE: No = "sqrt, ln or another function gets a number outside its range";
    const POLE: No = "a function has a pole";
    let pole = |v: f64, near: f64| if v.abs() <= near { Err(POLE) } else { Ok(1.0 / v) };
    let unit = if set.degrees { PI / 180.0 } else { 1.0 };
    let angle = f.takes_angle();
    let (sin, cos) = if !angle { (0.0, 0.0) } else if set.degrees { sin_cos_degrees(u) } else { u.sin_cos() };
    // sin(pi) is 1e-16 because of the rounding of pi.
    let turn = if set.degrees { e * unit } else { e + if u == 0.0 { 0.0 } else { EPS } };
    let clamp = |low: f64, high: f64| if u < low - e || u > high + e { Err(RANGE) } else { Ok(u.clamp(low, high)) };
    let edge = |square: f64| 1.0 / square.max(0.0).sqrt().max(1e-8);
    // The value and the slope.
    let (v, slope) = match f {
        F::Sin => (sin, cos),
        F::Cos => (cos, -sin),
        F::Tan => {
            let s = pole(cos, turn)?;
            (sin * s, s * s)
        }
        F::Sec => {
            let s = pole(cos, turn)?;
            (s, s * s * sin)
        }
        F::Csc => {
            let s = pole(sin, turn)?;
            (s, -s * s * cos)
        }
        F::Cot => {
            let s = pole(sin, turn)?;
            (cos * s, -s * s)
        }
        F::Asin => {
            let u = clamp(-1.0, 1.0)?;
            (u.asin(), edge((1.0 - u) * (1.0 + u)))
        }
        F::Acos => {
            let u = clamp(-1.0, 1.0)?;
            (u.acos(), -edge((1.0 - u) * (1.0 + u)))
        }
        F::Atan => (u.atan(), 1.0 / (1.0 + u * u)),
        // From 0 to pi, as in OpenStax. atan2 keeps the digits for large u.
        F::Acot => (1f64.atan2(u), -1.0 / (1.0 + u * u)),
        F::Asec | F::Acsc => {
            if u.abs() < 1.0 - e {
                return Err(RANGE);
            }
            let w = (1.0 / u).clamp(-1.0, 1.0);
            let s = edge(u * u - 1.0) / u.abs();
            if f == F::Asec { (w.acos(), s) } else { (w.asin(), -s) }
        }
        F::Sinh => (u.sinh(), u.cosh()),
        F::Cosh => (u.cosh(), u.sinh()),
        F::Tanh => {
            let t = u.tanh();
            (t, (1.0 - t) * (1.0 + t))
        }
        F::Sech => (1.0 / u.cosh(), -u.tanh() / u.cosh()),
        F::Csch => {
            let s = pole(u.sinh(), e)?;
            (s, -s / u.tanh())
        }
        F::Coth => {
            let s = pole(u.tanh(), e)?;
            (s, 1.0 - s * s)
        }
        F::Asinh => (u.asinh(), 1.0 / u.hypot(1.0)),
        F::Acosh => {
            let u = clamp(1.0, f64::INFINITY)?;
            (u.acosh(), edge((u - 1.0) * (u + 1.0)))
        }
        F::Atanh => {
            if u.abs() >= 1.0 - e {
                return Err(RANGE);
            }
            (u.atanh(), 1.0 / ((1.0 - u) * (1.0 + u)))
        }
        F::Asech => {
            if u <= e || u > 1.0 + e {
                return Err(RANGE);
            }
            ((1.0 / u.min(1.0)).acosh(), -edge(1.0 - u * u) / u)
        }
        F::Acsch => (pole(u, e)?.asinh(), -1.0 / (u.abs() * u.hypot(1.0))),
        F::Acoth => {
            if u.abs() <= 1.0 + e {
                return Err(RANGE);
            }
            ((1.0 / u).atanh(), -1.0 / (u * u - 1.0))
        }
        F::Ln | F::Log10 | F::Log2 => {
            if u <= e {
                return Err(RANGE);
            }
            match f {
                F::Ln => (u.ln(), 1.0 / u),
                F::Log10 => (u.log10(), 1.0 / (u * std::f64::consts::LN_10)),
                _ => (u.log2(), 1.0 / (u * std::f64::consts::LN_2)),
            }
        }
        F::Abs => (u.abs(), if u == 0.0 { 0.0 } else { u.signum() }),
        F::Sqrt => {
            if u < -e {
                return Err(RANGE);
            }
            let r = u.max(0.0).sqrt();
            (r, 0.5 / r)
        }
        F::Cbrt => {
            let r = u.cbrt();
            (r, 1.0 / (3.0 * r * r))
        }
        F::Exp => (u.exp(), u.exp()),
    };
    // The slope grows without limit at the edge of these functions.
    let steepest = match f {
        F::Sqrt => (1.0 / v.max(e.sqrt())).min(1e300),
        F::Cbrt => (1.0 / (v * v).max((e * e).cbrt())).min(1e300),
        _ => slope.abs(),
    };
    let scale = if angle { unit } else { 1.0 };
    let by_argument = if e == 0.0 { 0.0 } else { steepest * scale * e };
    let (v, slope, extra) = if set.degrees && f.gives_angle() { (v / unit, slope / unit, 1.0 / unit) } else { (v, slope * scale, 1.0) };
    // e^0, cos(0) and the square roots of square numbers are exact.
    let exact = f == F::Abs || (u == 0.0 && matches!(f, F::Exp | F::Cos | F::Sec | F::Cosh | F::Sech)) || (f == F::Sqrt && whole(u) && whole(v));
    let rounding = if exact { 0.0 } else { 2.0 * EPS * v.abs() };
    Ok(Val::new(v, by_argument * extra + rounding, if a.d == 0.0 { 0.0 } else { slope * a.d }))
}
