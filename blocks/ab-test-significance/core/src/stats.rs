//! Normal and chi-square tails, Fisher's exact test, and intervals for two rates.
//! Counts are whole numbers up to 10^12, so products of two of them are exact in i128.
use std::f64::consts::{PI, SQRT_2};

/// Fisher's exact test is used when an expected cell is below this.
pub const MIN_EXPECTED: f64 = 5.0;

/// P(Z > x).
pub fn normal_tail(x: f64) -> f64 {
    if x.abs() > 40.0 {
        return if x > 0.0 { 0.0 } else { 1.0 };
    }
    if x < 0.0 {
        return 1.0 - normal_tail(-x);
    }
    let x = x / SQRT_2;
    let front = (-x * x).exp() / PI.sqrt();
    let erfc = if x < 2.0 {
        // erf(x) = 2x/sqrt(pi) e^(-x^2) * sum (2x^2)^k / (1*3*...*(2k+1))
        let (mut term, mut sum, mut k) = (1.0, 1.0, 1.0);
        while term > sum * 1e-17 {
            term *= 2.0 * x * x / (2.0 * k + 1.0);
            sum += term;
            k += 1.0;
        }
        1.0 - 2.0 * x * front * sum
    } else {
        // Laplace continued fraction, evaluated from the tail.
        front / (1..=80).rev().fold(x, |f, k| x + 0.5 * k as f64 / f)
    };
    0.5 * erfc
}

/// The z >= 0 with P(Z > z) = tail, for 0 < tail <= 0.5.
pub fn z_critical(tail: f64) -> f64 {
    if tail >= 0.5 {
        return 0.0;
    }
    let (mut lo, mut hi) = (0.0, 40.0);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if normal_tail(mid) > tail {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// P(X > x) for chi-square with df >= 1 degrees of freedom:
/// Q(a + 1, y) = Q(a, y) + y^a e^-y / Gamma(a + 1), with a = df / 2 and y = x / 2.
pub fn chi_square_tail(x: f64, df: usize) -> f64 {
    let y = x / 2.0;
    let (mut a, mut q, mut term) = if df % 2 == 1 {
        (0.5, 2.0 * normal_tail(x.sqrt()), y.sqrt() * (-y).exp() / (PI.sqrt() / 2.0))
    } else {
        (1.0, (-y).exp(), y * (-y).exp())
    };
    while a < df as f64 / 2.0 {
        q += term;
        a += 1.0;
        term *= y / a;
    }
    q.min(1.0)
}

/// Visitors and conversions of one group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Counts {
    pub n: u64,
    pub c: u64,
}

impl Counts {
    pub fn rate(self) -> f64 {
        self.c as f64 / self.n as f64
    }

    fn missed(self) -> f64 {
        (self.n - self.c) as f64 / self.n as f64
    }

    pub fn is_extreme(self) -> bool {
        self.c == 0 || self.c == self.n
    }
}

/// Rate b minus rate a, without cancellation.
pub fn difference(a: Counts, b: Counts) -> f64 {
    cross(a, b) as f64 / (a.n as f64 * b.n as f64)
}

fn cross(a: Counts, b: Counts) -> i128 {
    b.c as i128 * a.n as i128 - a.c as i128 * b.n as i128
}

/// Rate b divided by rate a, minus 1. None if rate a is 0.
pub fn lift(a: Counts, b: Counts) -> Option<f64> {
    (a.c > 0).then(|| cross(a, b) as f64 / (a.c as f64 * b.n as f64))
}

/// The smallest of the four counts that would be expected without a difference.
pub fn smallest_expected(a: Counts, b: Counts) -> f64 {
    let (total, hits) = (a.n + b.n, a.c + b.c);
    a.n.min(b.n) as f64 * hits.min(total - hits) as f64 / total as f64
}

/// z with the pooled standard error. Only if the smallest expected count is above 0.
pub fn pooled_z(a: Counts, b: Counts) -> f64 {
    let (total, hits) = ((a.n + b.n) as f64, (a.c + b.c) as f64);
    let misses = (a.n + b.n - a.c - b.c) as f64;
    cross(a, b) as f64 * (total / (hits * misses)).sqrt() / (a.n as f64 * b.n as f64).sqrt()
}

/// Two-sided p (all tables that are at most as likely as this one) and the p for
/// "b is higher". The sum starts at the most likely table and is normalized at the end, which
/// avoids log-gamma: for 10^12 visitors that has only a few correct digits left.
pub fn fisher(a: Counts, b: Counts) -> (f64, f64) {
    let (total, hits) = (a.n + b.n, a.c + b.c);
    let low = hits.saturating_sub(a.n);
    let high = hits.min(b.n);
    // P(k + 1) / P(k), where k is the number of conversions in b.
    let ratio = |k: u64| {
        let other = a.n + k + 1 - hits; // misses in a for k + 1
        (hits - k) as f64 / (k + 1) as f64 * ((b.n - k) as f64 / other as f64)
    };
    let mode = ((hits as u128 + 1) * (b.n as u128 + 1) / (total as u128 + 2)) as u64;
    let mode = mode.clamp(low, high);
    // (k, P(k) / P(mode)). The variance is below the smallest expected count, so the terms
    // fall to 0 within a few hundred steps, however long the range is.
    let mut terms = vec![(mode, 1.0)];
    let (mut k, mut p) = (mode, 1.0);
    while k < high && p > 0.0 {
        p *= ratio(k);
        k += 1;
        terms.push((k, p));
    }
    (k, p) = (mode, 1.0);
    while k > low && p > 0.0 {
        k -= 1;
        p /= ratio(k);
        terms.push((k, p));
    }
    // Smallest first, to lose nothing.
    terms.sort_by(|x, y| x.1.total_cmp(&y.1));
    let observed = terms.iter().find(|t| t.0 == b.c).map_or(0.0, |t| t.1);
    let sum = |keep: &dyn Fn(&(u64, f64)) -> bool| terms.iter().filter(|t| keep(t)).map(|t| t.1).sum::<f64>();
    let all = sum(&|_| true);
    // The same margin for rounding as in R.
    let two_sided = sum(&|t| t.1 <= observed * (1.0 + 1e-7)) / all;
    let higher = sum(&|t| t.0 >= b.c) / all;
    (two_sided.min(1.0), higher.min(1.0))
}

/// The unpooled (Wald) interval of the difference.
pub fn wald(a: Counts, b: Counts, z: f64) -> (f64, f64) {
    let spread = |g: Counts| g.rate() * g.missed() / g.n as f64;
    let half = z * (spread(a) + spread(b)).sqrt();
    let d = difference(a, b);
    ((d - half).max(-1.0), (d + half).min(1.0))
}

/// Wilson's interval of one rate.
fn wilson(g: Counts, z: f64) -> (f64, f64) {
    let (n, p, z2) = (g.n as f64, g.rate(), z * z);
    let middle = p + z2 / (2.0 * n);
    let half = z * (p * g.missed() / n + z2 / (4.0 * n * n)).sqrt();
    let scale = 1.0 + z2 / n;
    let low = if g.c == 0 { 0.0 } else { (middle - half) / scale };
    let high = if g.c == g.n { 1.0 } else { (middle + half) / scale };
    (low, high)
}

/// Newcombe's interval of the difference (1998, method 10), for small counts and for
/// rates of 0% or 100%, where the Wald interval is too narrow or has no width.
pub fn newcombe(a: Counts, b: Counts, z: f64) -> (f64, f64) {
    let ((la, ua), (lb, ub)) = (wilson(a, z), wilson(b, z));
    let d = difference(a, b);
    (d - (b.rate() - lb).hypot(ua - a.rate()), d + (ub - b.rate()).hypot(a.rate() - la))
}

/// The interval of the lift, from the logarithm of the ratio of the rates (Katz 1978).
/// None if it cannot be calculated: no conversions in a group, or only conversions in both.
pub fn lift_interval(a: Counts, b: Counts, z: f64) -> Option<(f64, f64)> {
    let l = lift(a, b).filter(|_| b.c > 0 && !(a.c == a.n && b.c == b.n))?;
    let spread = |g: Counts| g.missed() / g.c as f64;
    let half = z * (spread(a) + spread(b)).sqrt();
    // ratio * e^half - 1, without losing digits of a small lift
    let bound = |h: f64| l * h.exp() + h.exp_m1();
    Some((bound(-half), bound(half)))
}

/// Holm's correction, in the given order.
pub fn holm(p: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..p.len()).collect();
    order.sort_by(|&i, &j| p[i].total_cmp(&p[j]));
    let mut adjusted = vec![0.0; p.len()];
    let mut largest = 0.0_f64;
    for (rank, &i) in order.iter().enumerate() {
        largest = largest.max(((p.len() - rank) as f64 * p[i]).min(1.0));
        adjusted[i] = largest;
    }
    adjusted
}

/// Chi-square of the visitors against the planned shares, and its p.
pub fn split(visitors: &[u64], weights: &[f64]) -> (f64, f64, f64) {
    let total = visitors.iter().sum::<u64>() as f64;
    let all: f64 = weights.iter().sum();
    let expected: Vec<f64> = weights.iter().map(|w| total * w / all).collect();
    let chi = visitors.iter().zip(&expected).map(|(&n, e)| (n as f64 - e).powi(2) / e).sum();
    (chi, chi_square_tail(chi, visitors.len() - 1), expected.iter().copied().fold(f64::INFINITY, f64::min))
}
