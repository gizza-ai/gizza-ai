//! Formulas that repeat themselves, such as sin(x)^2 + cos(3x): one period stands for all.
use crate::ast::{Ast, F};
use crate::eval::Func;

/// 2 pi as a sum of two numbers.
const TURN: (f64, f64) = (std::f64::consts::TAU, 2.449_293_598_294_706_4e-16);

pub struct Period {
    /// Length as a sum of two numbers.
    pub length: (f64, f64),
    /// The second half is the first one with the other sign, so that the integral is 0.
    pub cancels: bool,
    /// Waves of the fastest part in one period.
    pub waves: f64,
    /// The length has no rounding error that counts.
    pub exact: bool,
}

/// a * b as a sum of two numbers (Dekker).
fn product(a: f64, b: f64) -> (f64, f64) {
    let split = |a: f64| {
        let c = 134_217_729.0 * a;
        let high = c - (c - a);
        (high, a - high)
    };
    let p = a * b;
    let ((a1, a2), (b1, b2)) = (split(a), split(b));
    (p, ((a1 * b1 - p) + a1 * b2 + a2 * b1) + a2 * b2)
}

impl Period {
    /// How often it fits into the distance from a to b, and what is left.
    pub fn fit(&self, a: f64, b: f64) -> (f64, f64) {
        let d = b - a;
        // What the subtraction lost (Knuth)
        let back = d - b;
        let lost = (b - (d - back)) - (a + back);
        let n = (d / self.length.0).floor();
        let (p, e) = product(n, self.length.0);
        let rest = ((d - p) - e) + (lost - n * self.length.1);
        if rest < 0.0 { (n - 1.0, rest + self.length.0) } else if rest >= self.length.0 { (n + 1.0, rest - self.length.0) } else { (n, rest) }
    }
}

/// The factor of x in 2x + 1.
fn slope(a: &Ast) -> Option<f64> {
    fn linear(a: &Ast) -> bool {
        match a {
            a if !a.has_x() => true,
            Ast::X => true,
            Ast::Neg(a) => linear(a),
            Ast::Add(a, b) | Ast::Sub(a, b) => linear(a) && linear(b),
            Ast::Mul(a, b) => linear(a) && linear(b) && !(a.has_x() && b.has_x()),
            Ast::Div(a, b) => linear(a) && !b.has_x(),
            _ => false,
        }
    }
    let d = if linear(a) { Func::new(a).at(0.0).d.abs() } else { 0.0 };
    (d.is_finite() && d > 0.0).then_some(d)
}

/// The factors of x in all angles. False if x is used in another way, too.
fn angles(a: &Ast, out: &mut Vec<f64>) -> bool {
    match a {
        a if !a.has_x() => true,
        Ast::X => false,
        Ast::Call(f, a) if f.turns() && slope(a).is_some() => {
            out.extend(slope(a));
            true
        }
        a => a.parts().iter().all(|p| angles(p, out)),
    }
}

/// p/q with a small q, if r is one but for rounding.
fn ratio(r: f64) -> Option<(u64, u64)> {
    let (mut p, mut q) = ((1.0, 0.0), (0.0, 1.0));
    let mut x = r;
    loop {
        let w = x.floor();
        (p, q) = ((w * p.0 + p.1, p.0), (w * q.0 + q.1, q.0));
        if p.0 > 1e7 || q.0 > 1e5 {
            return None;
        }
        if (p.0 / q.0 - r).abs() <= 4.0 * f64::EPSILON * r {
            return Some((p.0 as u64, q.0 as u64));
        }
        x = 1.0 / (x - w);
    }
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// Does f keep (true) or change (false) its sign half a period on? None if neither.
fn keeps(a: &Ast, base: f64) -> Option<bool> {
    let same = |a: &Ast| keeps(a, base);
    match a {
        a if !a.has_x() => Some(true),
        Ast::Neg(a) => same(a),
        Ast::Add(a, b) | Ast::Sub(a, b) => same(a).filter(|s| Some(*s) == same(b)),
        Ast::Mul(a, b) | Ast::Div(a, b) => Some(same(a)? == same(b)?),
        Ast::Pow(a, b) => match (same(a)?, b.fraction()) {
            (true, _) => same(b).filter(|s| *s),
            (false, Some((p, q))) if q % 2 != 0 => Some(p % 2 == 0),
            _ => None,
        },
        Ast::Call(f, a) => {
            if let Some(k) = slope(a).filter(|_| f.turns()) {
                return Some(matches!(f, F::Tan | F::Cot) || (k / base).round() % 2.0 == 0.0);
            }
            match (same(a)?, f) {
                (true, _) | (false, F::Abs | F::Cos | F::Sec | F::Cosh | F::Sech) => Some(true),
                (false, F::Cbrt | F::Sin | F::Tan | F::Csc | F::Cot | F::Asin | F::Atan | F::Sinh | F::Tanh | F::Csch | F::Coth | F::Asinh | F::Atanh) => Some(false),
                _ => None,
            }
        }
        Ast::Log(_, a) => same(a).filter(|s| *s),
        _ => None,
    }
}

pub fn period(a: &Ast) -> Option<Period> {
    let mut k = Vec::new();
    if !angles(a, &mut k) || k.is_empty() {
        return None;
    }
    let first = k[0];
    let r: Vec<(u64, u64)> = k.iter().map(|k| ratio(k / first)).collect::<Option<_>>()?;
    let mut below = 1;
    for (_, q) in &r {
        below = below / gcd(below, *q) * q;
        if below > 1_000_000 {
            return None;
        }
    }
    let common = r.iter().fold(0, |g, (p, q)| gcd(g, p * (below / q)));
    let base = first / below as f64 * common as f64;
    let waves = k.iter().fold(0.0, |m: f64, k| m.max(*k)) / base;
    let whole = |x: f64| x.fract() == 0.0 && x < 9e15;
    let high = TURN.0 / base;
    let (p, e) = product(high, base);
    let low = ((TURN.0 - p) - e + TURN.1) / base;
    (high.is_finite() && high > 0.0).then(|| Period { length: (high, low), cancels: keeps(a, base) == Some(false), waves, exact: k.iter().all(|k| whole(*k)) && whole(base) })
}
