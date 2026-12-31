//! The expression as a reader sees it: written as text, and evaluated with floating-point
//! numbers together with the rounding error.
use crate::ex::{add_all, fun, int, mul_all, neg, pow, make, Ex, Node, Q};
use num_bigint::BigInt;
use num_traits::{One, Signed, Zero};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum F {
    Sin, Cos, Tan, Sec, Csc, Cot,
    Asin, Acos, Atan, Asec, Acsc, Acot,
    Sinh, Cosh, Tanh, Sech, Csch, Coth,
    Asinh, Acosh, Atanh, Asech, Acsch, Acoth,
    Ln, Abs,
    // Only while reading; the algebra writes them as powers and ln.
    Sqrt, Cbrt, Exp, Log10, Log2,
}

const NAMES: [(F, &str); 31] = [
    (F::Sin, "sin"), (F::Cos, "cos"), (F::Tan, "tan"), (F::Sec, "sec"), (F::Csc, "csc"), (F::Cot, "cot"),
    (F::Asin, "asin"), (F::Acos, "acos"), (F::Atan, "atan"), (F::Asec, "asec"), (F::Acsc, "acsc"), (F::Acot, "acot"),
    (F::Sinh, "sinh"), (F::Cosh, "cosh"), (F::Tanh, "tanh"), (F::Sech, "sech"), (F::Csch, "csch"), (F::Coth, "coth"),
    (F::Asinh, "asinh"), (F::Acosh, "acosh"), (F::Atanh, "atanh"), (F::Asech, "asech"), (F::Acsch, "acsch"), (F::Acoth, "acoth"),
    (F::Ln, "ln"), (F::Abs, "abs"), (F::Sqrt, "sqrt"), (F::Cbrt, "cbrt"), (F::Exp, "exp"), (F::Log10, "log10"), (F::Log2, "log2"),
];

impl F {
    pub fn name(self) -> &'static str {
        NAMES.iter().find(|n| n.0 == self).map_or("", |n| n.1)
    }

    pub fn find(name: &str) -> Option<F> {
        if let Some((f, _)) = NAMES.iter().find(|n| n.1 == name) {
            return Some(*f);
        }
        // arcsin, arsinh, arcsinh, cosec, arccosec
        if name == "cosec" {
            return Some(F::Csc);
        }
        let rest = name.strip_prefix("arc").or_else(|| name.strip_prefix("ar").filter(|r| r.ends_with('h')))?;
        let rest = if rest == "cosec" { "csc" } else { rest };
        NAMES[6..24].iter().find(|n| n.1.strip_prefix('a') == Some(rest) && n.1 != "abs").map(|n| n.0)
    }

    pub fn takes_angle(self) -> bool {
        matches!(self, F::Sin | F::Cos | F::Tan | F::Sec | F::Csc | F::Cot)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ast {
    /// With true, written as a decimal if that is exact.
    Num(Q, bool),
    Pi,
    E,
    Var(Rc<str>),
    Neg(Box<Ast>),
    /// True: subtracted.
    Sum(Vec<(bool, Ast)>),
    /// True: divided by.
    Prod(Vec<(bool, Ast)>),
    Pow(Box<Ast>, Box<Ast>),
    Call(F, Box<Ast>),
}

/// Why there is no value.
#[derive(Clone, Debug, PartialEq)]
pub enum NoValue {
    /// Not a real number, with the reason.
    Undefined(String),
    /// Outside the range of floating-point numbers.
    Range,
}

const EPS: f64 = f64::EPSILON;

fn undefined<T>(why: String) -> Result<T, NoValue> {
    Err(NoValue::Undefined(why))
}

/// A decimal without rounding, if there is one that is not too long.
pub fn decimal(q: &Q) -> Option<String> {
    let mut rest = q.denom();
    let (mut twos, mut fives) = (0usize, 0usize);
    while (&rest % 2u32).is_zero() && twos < 400 {
        rest /= 2u32;
        twos += 1;
    }
    while (&rest % 5u32).is_zero() && fives < 400 {
        rest /= 5u32;
        fives += 1;
    }
    if !rest.is_one() {
        return None;
    }
    let mut places = twos.max(fives);
    let scaled = q * Q::from_integer(num_traits::pow(BigInt::from(10), places));
    let mut digits = scaled.numer().abs().to_string();
    let sign = if q.is_negative() { "-" } else { "" };
    let mut zeros = 0;
    if places == 0 {
        let short = digits.trim_end_matches('0').len();
        zeros = digits.len() - short;
    }
    let significant = digits.len() - zeros;
    if significant > 20 {
        return None;
    }
    // 6.626*10^(-34)
    let exponent = digits.len() as i64 - 1 - places as i64;
    if !q.is_zero() && !(-6..15).contains(&exponent) {
        digits.truncate(significant);
        let (first, more) = digits.split_at(1);
        let more = more.trim_end_matches('0');
        let point = if more.is_empty() { "" } else { "." };
        if sign.is_empty() && first == "1" && more.is_empty() {
            return Some(if exponent < 0 { format!("10^({exponent})") } else { format!("10^{exponent}") });
        }
        return Some(format!("{sign}{first}{point}{more}*10^{}", if exponent < 0 { format!("({exponent})") } else { exponent.to_string() }));
    }
    if places == 0 {
        return Some(format!("{sign}{digits}"));
    }
    if digits.len() <= places {
        digits = "0".repeat(places + 1 - digits.len()) + &digits;
    }
    let cut = digits.len() - places;
    let (whole, part) = digits.split_at(cut);
    places = part.len();
    debug_assert!(places > 0);
    Some(format!("{sign}{whole}.{part}"))
}

fn number(q: &Q, as_decimal: bool) -> String {
    if as_decimal {
        if let Some(t) = decimal(q) {
            return t;
        }
    }
    q.to_string()
}

const SUM: u8 = 1;
const PRODUCT: u8 = 2;
const POWER: u8 = 3;
const ATOM: u8 = 4;

impl Ast {
    pub fn int(n: i64) -> Ast {
        Ast::Num(int(n), false)
    }

    fn level(&self) -> u8 {
        match self {
            Ast::Num(q, d) => {
                let t = number(q, *d);
                if t.starts_with('-') { SUM } else if t.contains(['/', '*']) { PRODUCT } else if t.contains('^') { POWER } else { ATOM }
            }
            Ast::Neg(_) | Ast::Sum(_) => SUM,
            // -2*x
            Ast::Prod(fs) if matches!(fs.first(), Some((false, Ast::Neg(_)))) => SUM,
            Ast::Prod(_) => PRODUCT,
            Ast::Pow(..) => POWER,
            Ast::Pi | Ast::E | Ast::Var(_) | Ast::Call(..) => ATOM,
        }
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    /// In brackets if it binds less than `level`.
    fn inside(&self, level: u8, out: &mut String) {
        if self.level() < level {
            out.push('(');
            self.write(out);
            out.push(')');
        } else {
            self.write(out);
        }
    }

    fn write(&self, out: &mut String) {
        match self {
            Ast::Num(q, d) => out.push_str(&number(q, *d)),
            Ast::Pi => out.push_str("pi"),
            Ast::E => out.push('e'),
            Ast::Var(v) => out.push_str(v),
            Ast::Neg(a) => {
                out.push('-');
                a.inside(PRODUCT, out);
            }
            Ast::Sum(ts) => {
                for (i, (minus, t)) in ts.iter().enumerate() {
                    out.push_str(match (i, minus) {
                        (0, false) => "",
                        (0, true) => "-",
                        (_, false) => " + ",
                        _ => " - ",
                    });
                    t.inside(if i == 0 && !minus { SUM } else { PRODUCT }, out);
                }
            }
            Ast::Prod(fs) => {
                for (i, (under, f)) in fs.iter().enumerate() {
                    if i == 0 && *under {
                        out.push('1');
                    }
                    if i > 0 || *under {
                        out.push(if *under { '/' } else { '*' });
                    }
                    let first = i == 0 && !under && matches!(f, Ast::Neg(_));
                    f.inside(if first { SUM } else if *under { POWER } else { PRODUCT }, out);
                }
            }
            Ast::Pow(b, x) => {
                b.inside(ATOM, out);
                out.push('^');
                x.inside(ATOM, out);
            }
            Ast::Call(f, u) => {
                out.push_str(f.name());
                out.push('(');
                u.write(out);
                out.push(')');
            }
        }
    }

    /// How long it looks.
    pub fn score(&self) -> usize {
        match self {
            Ast::Num(q, _) => 1 + (q.numer().bits() + q.denom().bits()) as usize / 7,
            Ast::Pi | Ast::E | Ast::Var(_) => 1,
            Ast::Neg(a) => 1 + a.score(),
            Ast::Sum(ts) => ts.iter().map(|(_, t)| 1 + t.score()).sum::<usize>(),
            Ast::Prod(fs) => fs.iter().map(|(under, f)| 1 + f.score() + usize::from(*under)).sum::<usize>() - 1,
            Ast::Pow(b, x) => b.score() + x.score(),
            Ast::Call(_, u) => 1 + u.score(),
        }
    }

    pub fn visit(&self, f: &mut dyn FnMut(&Ast)) {
        f(self);
        match self {
            Ast::Num(..) | Ast::Pi | Ast::E | Ast::Var(_) => {}
            Ast::Neg(a) | Ast::Call(_, a) => a.visit(f),
            Ast::Sum(ts) | Ast::Prod(ts) => ts.iter().for_each(|(_, t)| t.visit(f)),
            Ast::Pow(a, b) => {
                a.visit(f);
                b.visit(f);
            }
        }
    }

    pub fn has_var(&self, name: &str) -> bool {
        let mut found = false;
        self.visit(&mut |a| found |= matches!(a, Ast::Var(v) if &**v == name));
        found
    }

    pub fn calls(&self, test: impl Fn(F) -> bool) -> bool {
        let mut found = false;
        self.visit(&mut |a| found |= matches!(a, Ast::Call(f, _) if test(*f)));
        found
    }

    pub fn to_ex(&self) -> Ex {
        match self {
            Ast::Num(q, _) => Ex::num(q.clone()),
            Ast::Pi => make(Node::Pi),
            Ast::E => make(Node::E),
            Ast::Var(v) => make(Node::Var(v.clone())),
            Ast::Neg(a) => neg(&a.to_ex()),
            Ast::Sum(ts) => add_all(ts.iter().map(|(minus, t)| (int(if *minus { -1 } else { 1 }), t.to_ex())).collect()),
            Ast::Prod(fs) => mul_all(fs.iter().map(|(under, f)| if *under { pow(&f.to_ex(), &Ex::int(-1)) } else { f.to_ex() }).collect()),
            Ast::Pow(b, x) => pow(&b.to_ex(), &x.to_ex()),
            Ast::Call(f, u) => fun(*f, &u.to_ex()),
        }
    }

    /// The exact number, if there are only numbers and + - * / in it.
    fn rational(&self) -> Option<Q> {
        match self {
            Ast::Num(q, _) => Some(q.clone()),
            Ast::Neg(a) => a.rational().map(|q| -q),
            Ast::Sum(ts) => ts.iter().try_fold(Q::zero(), |s, (minus, t)| t.rational().map(|q| if *minus { s - q } else { s + q })),
            Ast::Prod(fs) => fs.iter().try_fold(Q::one(), |p, (under, f)| {
                let q = f.rational()?;
                if !*under { Some(p * q) } else if q.is_zero() { None } else { Some(p / q) }
            }),
            _ => None,
        }
    }

    /// The value and a limit for its rounding error.
    pub fn value(&self, at: &dyn Fn(&str) -> Option<(f64, f64)>) -> Result<(f64, f64), NoValue> {
        let (v, error) = match self {
            Ast::Num(q, _) => {
                let v = q.to_f64().unwrap_or(f64::INFINITY);
                if v == 0.0 && !q.is_zero() {
                    return Err(NoValue::Range);
                }
                let exact = q.is_integer() && v.abs() < 9e15;
                (v, if exact { 0.0 } else { v.abs() * EPS })
            }
            Ast::Pi => (std::f64::consts::PI, std::f64::consts::PI * EPS),
            Ast::E => (std::f64::consts::E, std::f64::consts::E * EPS),
            Ast::Var(v) => at(v).ok_or_else(|| NoValue::Undefined(format!("{v} has no value")))?,
            Ast::Neg(a) => {
                let (v, e) = a.value(at)?;
                (-v, e)
            }
            Ast::Sum(ts) => {
                let (mut sum, mut error) = (0.0, 0.0);
                for (minus, t) in ts {
                    let (v, e) = t.value(at)?;
                    sum += if *minus { -v } else { v };
                    error += e + EPS * f64::abs(sum);
                }
                (sum, error)
            }
            Ast::Prod(fs) => {
                let (mut p, mut error) = (1.0f64, 0.0);
                for (under, f) in fs {
                    let (v, e) = f.value(at)?;
                    if *under {
                        if v.abs() <= e || v == 0.0 {
                            return undefined("it divides by zero".into());
                        }
                        error = (error + p.abs() * e / v.abs()) / v.abs();
                        p /= v;
                    } else {
                        error = error * (v.abs() + e) + p.abs() * e;
                        p *= v;
                    }
                    error += EPS * p.abs();
                }
                (p, error)
            }
            Ast::Pow(b, x) => power(b.value(at)?, x.value(at)?, x.rational())?,
            Ast::Call(f, u) => call(*f, u.value(at)?)?,
        };
        if !v.is_finite() || !error.is_finite() {
            return Err(NoValue::Range);
        }
        Ok((v, error))
    }
}

fn show(v: f64) -> String {
    crate::point::rounded(v, 6)
}

fn power((b, eb): (f64, f64), (x, ex): (f64, f64), exact: Option<Q>) -> Result<(f64, f64), NoValue> {
    let zero = b.abs() <= eb;
    if zero && x <= ex {
        return undefined(if x.abs() <= ex { "0^0 has no value".into() } else { "it divides by zero".into() });
    }
    let whole = x.fract() == 0.0 && ex == 0.0;
    if b < 0.0 && !zero && !whole {
        // A root with an odd number: (-8)^(1/3) = -2.
        return match exact {
            Some(q) if q.odd_bottom() => {
                let (v, e) = power((-b, eb), (x, ex), None)?;
                Ok((if !q.even_top() { -v } else { v }, e))
            }
            _ => undefined(format!("a negative number ({}) to the power {} is not a real number", show(b), show(x))),
        };
    }
    if zero && !whole {
        return Ok((0.0, eb.powf(x)));
    }
    let v = b.powf(x);
    if v == 0.0 && !zero {
        return Err(NoValue::Range);
    }
    let by_base = if b == 0.0 { eb.powf(x) } else { (x * v / b).abs() * eb };
    let by_exponent = if ex == 0.0 { 0.0 } else { (v * b.abs().ln()).abs() * ex };
    // powf itself is good to about an ulp, but the exponent of e has been rounded.
    Ok((v, by_base + by_exponent + 2.0 * EPS * v.abs()))
}

fn call(f: F, (u, e): (f64, f64)) -> Result<(f64, f64), NoValue> {
    let outside = |range: &str| undefined(format!("{}({}) is not a real number, because the number in {} must be {range}", f.name(), show(u), f.name()));
    let pole = |v: f64, near: f64| if v.abs() <= near { undefined(format!("{} has no value at {}", f.name(), show(u))) } else { Ok(1.0 / v) };
    // sin(pi) is 1e-16 because of the rounding of pi.
    let turn = e + EPS * u.abs();
    let (sin, cos) = u.sin_cos();
    let clamp = |low: f64, high: f64| if u < low - e || u > high + e { None } else { Some(u.clamp(low, high)) };
    let (v, slope) = match f {
        F::Sin => (sin, cos),
        F::Cos => (cos, sin),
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
            (s, s * s * cos)
        }
        F::Cot => {
            let s = pole(sin, turn)?;
            (cos * s, s * s)
        }
        F::Asin | F::Acos => match clamp(-1.0, 1.0) {
            Some(u) => (if f == F::Asin { u.asin() } else { u.acos() }, 1.0 / ((1.0 - u) * (1.0 + u)).sqrt().max(1e-8)),
            None => return outside("from -1 to 1"),
        },
        F::Atan => (u.atan(), 1.0 / (1.0 + u * u)),
        // From 0 to pi, as in OpenStax.
        F::Acot => (std::f64::consts::FRAC_PI_2 - u.atan(), 1.0 / (1.0 + u * u)),
        F::Asec | F::Acsc => {
            if u.abs() < 1.0 - e {
                return outside("1 or more, or -1 or less");
            }
            let w = (1.0 / u).clamp(-1.0, 1.0);
            (if f == F::Asec { w.acos() } else { w.asin() }, 1.0 / (u.abs() * (u * u - 1.0).max(0.0).sqrt().max(1e-8)))
        }
        F::Sinh => (u.sinh(), u.cosh()),
        F::Cosh => (u.cosh(), u.sinh()),
        F::Tanh => (u.tanh(), 1.0),
        F::Sech => (1.0 / u.cosh(), 1.0 / u.cosh()),
        F::Csch => {
            let s = pole(u.sinh(), e)?;
            (s, s * s * u.cosh())
        }
        F::Coth => {
            let s = pole(u.tanh(), e)?;
            (s, s * s)
        }
        F::Asinh => (u.asinh(), 1.0 / u.hypot(1.0)),
        F::Acosh => match clamp(1.0, f64::INFINITY) {
            Some(u) => (u.acosh(), 1.0 / ((u - 1.0) * (u + 1.0)).sqrt().max(1e-8)),
            None => return outside("1 or more"),
        },
        F::Atanh => {
            if u.abs() >= 1.0 - e {
                return outside("between -1 and 1");
            }
            (u.atanh(), 1.0 / ((1.0 - u) * (1.0 + u)))
        }
        F::Asech => {
            if u <= e || u > 1.0 + e {
                return outside("above 0 and at most 1");
            }
            ((1.0 / u.min(1.0)).acosh(), 1.0 / (u * (1.0 - u * u).max(0.0).sqrt().max(1e-8)))
        }
        F::Acsch => (pole(u, e)?.asinh(), 1.0 / (u.abs() * u.hypot(1.0))),
        F::Acoth => {
            if u.abs() <= 1.0 + e {
                return outside("above 1 or below -1");
            }
            ((1.0 / u).atanh(), 1.0 / (u * u - 1.0))
        }
        F::Ln | F::Log10 | F::Log2 => {
            if u <= e {
                return outside("above 0");
            }
            match f {
                F::Ln => (u.ln(), 1.0 / u),
                F::Log10 => (u.log10(), 0.5 / u),
                _ => (u.log2(), 1.5 / u),
            }
        }
        F::Abs => (u.abs(), 1.0),
        F::Sqrt => {
            if u < -e {
                return outside("0 or more");
            }
            let r = u.max(0.0).sqrt();
            (r, 0.5 / r.max(e.sqrt()).max(1e-300))
        }
        F::Cbrt => {
            let r = u.cbrt();
            (r, 1.0 / (3.0 * r * r).max(e.powf(2.0 / 3.0)).max(1e-300))
        }
        F::Exp => {
            if u < -700.0 {
                return Err(NoValue::Range);
            }
            (u.exp(), u.exp())
        }
    };
    let error = slope.abs() * e + 2.0 * EPS * v.abs();
    Ok((v, if f.takes_angle() { error + EPS * EPS } else { error }))
}
