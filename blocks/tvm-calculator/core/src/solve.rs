//! The equation PV (1+i)^N + PMT (1 + i b) ((1+i)^N - 1)/i + FV = 0, solved for each part.
//! b is 1 if payments are at the beginning of a period. i is a fraction per period, above -1.

/// Rates per period that are searched: -99.99% to 1,000,000%.
const LOWEST: f64 = -0.9999;
const HIGHEST: f64 = 1e4;
/// ln(1 + i) for the rates that are only looked at to explain why none was found. Below the
/// first, 1 + i has no digits left.
const FAR: (f64, f64) = (-34.0, 230.0);

/// Three known amounts, of which one may be a placeholder.
#[derive(Clone, Copy)]
pub struct Amounts {
    pub pv: f64,
    pub pmt: f64,
    pub fv: f64,
}

/// (1+i)^N and the future value of payments of 1.
fn grow(i: f64, n: f64, begin: bool) -> (f64, f64) {
    if i == 0.0 {
        return (1.0, n);
    }
    // Each in its own way: a growth of 10^-11 is not 1 plus something.
    let power = n * i.ln_1p();
    (power.exp(), due(i, begin) * power.exp_m1() / i)
}

/// (1+i)^-N and the present value of payments of 1.
fn discount(i: f64, n: f64, begin: bool) -> (f64, f64) {
    if i == 0.0 {
        return (1.0, n);
    }
    let power = -n * i.ln_1p();
    (power.exp(), -due(i, begin) * power.exp_m1() / i)
}

fn due(i: f64, begin: bool) -> f64 {
    if begin { 1.0 + i } else { 1.0 }
}

/// A sum of two terms that should cancel is 0, not 0.0000001.
fn sum(a: f64, b: f64) -> f64 {
    let s = a + b;
    if s.is_finite() && s.abs() <= 1e-13 * a.abs().max(b.abs()) { 0.0 } else { s }
}

pub fn future_value(a: Amounts, i: f64, n: f64, begin: bool) -> f64 {
    let (g, s) = grow(i, n, begin);
    // 0 × infinity is not a number.
    let part = |x: f64, f: f64| if x == 0.0 { 0.0 } else { x * f };
    -sum(part(a.pv, g), part(a.pmt, s))
}

pub fn present_value(a: Amounts, i: f64, n: f64, begin: bool) -> f64 {
    let (v, s) = discount(i, n, begin);
    let part = |x: f64, f: f64| if x == 0.0 { 0.0 } else { x * f };
    -sum(part(a.fv, v), part(a.pmt, s))
}

pub fn payment(a: Amounts, i: f64, n: f64, begin: bool) -> f64 {
    // The form that cannot overflow.
    if i >= 0.0 {
        let (v, s) = discount(i, n, begin);
        -sum(a.pv, a.fv * v) / s
    } else {
        let (g, s) = grow(i, n, begin);
        -sum(a.pv * g, a.fv) / s
    }
}

#[derive(Debug, PartialEq)]
pub enum Periods {
    Found(f64),
    /// The future value is there at the start.
    AtStart,
    /// Payments equal to the interest, and the future value is what there was: every N fits.
    Any,
    /// The equation holds only for a negative N.
    Backwards,
    Never,
}

pub fn periods(a: Amounts, i: f64, begin: bool) -> Periods {
    let change = sum(a.pv, a.fv);
    if i == 0.0 {
        let n = -change / a.pmt;
        return match n {
            _ if a.pmt == 0.0 => if change == 0.0 { Periods::Any } else { Periods::Never },
            _ if n == 0.0 => Periods::AtStart,
            _ if n < 0.0 => Periods::Backwards,
            _ => Periods::Found(n),
        };
    }
    let perpetual = a.pmt * due(i, begin) / i;
    let moving = sum(a.pv, perpetual);
    if moving == 0.0 {
        return if change == 0.0 { Periods::Any } else { Periods::Never };
    }
    if change == 0.0 {
        return Periods::AtStart;
    }
    let growth = -change / moving; // (1+i)^N - 1
    if growth <= -1.0 {
        return Periods::Never;
    }
    let n = growth.ln_1p() / i.ln_1p();
    if n < 0.0 { Periods::Backwards } else { Periods::Found(n) }
}

/// What comes in and what goes out is worth, both with the same scale.
///
/// A payment on the same day as PV or FV is added to it first: when they cancel, nothing is left
/// to find a rate for, and the difference would only be noise.
fn sides(a: Amounts, u: f64, n: f64, begin: bool) -> (f64, f64) {
    let i = u.exp_m1();
    let (first, last) = merged(a, begin);
    // One payment less, now at the end of the periods 1 to N - 1.
    let parts = if i >= 0.0 {
        let (v, _) = discount(i, n, false);
        let (_, s) = discount(i, n - 1.0, false);
        [first, a.pmt * s, last * v]
    } else {
        let (g, _) = grow(i, n, false);
        let (_, s) = grow(i, n - 1.0, false);
        [first * g, a.pmt * s * (1.0 + i), last]
    };
    parts.iter().fold((0.0, 0.0), |(plus, minus), p| if *p > 0.0 { (plus + p, minus) } else { (plus, minus - p) })
}

fn merged(a: Amounts, begin: bool) -> (f64, f64) {
    if begin { (sum(a.pv, a.pmt), a.fv) } else { (a.pv, sum(a.fv, a.pmt)) }
}

/// The only payment cancels PV on the same day, and there is nothing else.
pub fn every_rate(a: Amounts, n: f64, begin: bool) -> bool {
    n == 1.0 && merged(a, begin) == (0.0, 0.0)
}

/// Between -1 and 1, with the sign of the equation.
fn balance(a: Amounts, u: f64, n: f64, begin: bool) -> f64 {
    let (plus, minus) = sides(a, u, n, begin);
    if plus + minus == 0.0 { 0.0 } else { (plus - minus) / (plus + minus) }
}

fn bisect(f: impl Fn(f64) -> f64, mut low: f64, mut high: f64) -> f64 {
    let positive = f(low) > 0.0;
    for _ in 0..400 {
        let middle = 0.5 * (low + high);
        if middle <= low || middle >= high {
            break;
        }
        if (f(middle) > 0.0) == positive { low = middle } else { high = middle }
    }
    0.5 * (low + high)
}

/// Every rate per period, the one nearest to 0 first: none, one or two.
///
/// There are at most two changes of sign in the payments, so at most two rates (Descartes).
/// With two changes, the ratio of both sides has one extreme, so a search finds it.
pub fn rates(a: Amounts, n: f64, begin: bool) -> Vec<f64> {
    let found = search(|u| balance(a, u, n, begin), LOWEST.ln_1p(), HIGHEST.ln_1p(), false);
    let mut found: Vec<f64> = found.into_iter().map(|u| if u.abs() < 1e-12 { 0.0 } else { u.exp_m1() }).collect();
    found.sort_by(|x, y| x.abs().total_cmp(&y.abs()));
    found
}

/// Whether a rate below and above the searched ones fits.
pub fn outside(a: Amounts, n: f64, begin: bool) -> (bool, bool) {
    let f = |u: f64| balance(a, u, n, begin);
    // Far away one side is everything and the balance is flat: then go towards the ordinary rates.
    (!search(f, FAR.0, LOWEST.ln_1p(), false).is_empty(), !search(f, HIGHEST.ln_1p(), FAR.1, true).is_empty())
}

/// Every zero between low and high. Where the function is flat, the extreme is on the left or right.
fn search(f: impl Fn(f64) -> f64 + Copy, low: f64, high: f64, flat_left: bool) -> Vec<f64> {
    let (left, right) = (f(low), f(high));
    let mut found = Vec::new();
    if (left > 0.0) != (right > 0.0) {
        found.push(bisect(f, low, high));
    } else {
        let side = if left > 0.0 { 1.0 } else { -1.0 };
        let (mut l, mut h) = (low, high);
        for _ in 0..300 {
            let (p, q) = (l + (h - l) / 3.0, h - (h - l) / 3.0);
            let (x, y) = (side * f(p), side * f(q));
            if x < y || flat_left && x == y { h = q } else { l = p }
        }
        let extreme = 0.5 * (l + h);
        let depth = side * f(extreme);
        if depth < -1e-15 {
            found.push(bisect(f, low, extreme));
            found.push(bisect(f, extreme, high));
        } else if depth <= 1e-15 {
            found.push(extreme);
        }
    }
    found
}
