//! Every rate that brings the net present value to zero.
//!
//! With x = ln(1 + rate) the value is f(x) = Σ c·e^(-t·x). For a day p between two flows of
//! opposite sign, the derivative of e^(p·x)·f(x) has the same zeros as Σ c·(p - t)·e^(-t·x),
//! a sum of the same form with exactly one sign change fewer. Between two neighbouring zeros
//! of that sum e^(p·x)·f(x) only rises or only falls, so f has at most one zero there.
//! Starting from a sum without sign changes, which has no zeros, this finds all of them,
//! each by bracketing.

/// The search covers these rates, as fractions.
pub const LOWEST: f64 = -0.999_999_999;
pub const HIGHEST: f64 = 1e7;

/// 2,000 terms smaller than e^-45 of the largest one do not change the sum.
const NEGLIGIBLE: f64 = -45.0;

struct Sum<'a> {
    /// Years after the first flow, ascending.
    t: &'a [f64],
    /// ln |c|, so that nothing overflows.
    log: &'a [f64],
    negative: &'a [bool],
}

impl Sum<'_> {
    /// The sum divided by the sum of the absolute terms, from -1 to 1.
    fn at(&self, x: f64) -> f64 {
        let mut top = f64::NEG_INFINITY;
        for (t, log) in self.t.iter().zip(self.log) {
            top = top.max(log - t * x);
        }
        let (mut plus, mut minus) = (0.0, 0.0);
        for ((t, log), negative) in self.t.iter().zip(self.log).zip(self.negative) {
            let e = log - t * x - top;
            if e > NEGLIGIBLE {
                *(if *negative { &mut minus } else { &mut plus }) += e.exp();
            }
        }
        (plus - minus) / (plus + minus)
    }

    /// Whether the value `f` at x can be rounding error.
    fn is_noise(&self, x: f64, f: f64) -> bool {
        let size = self.t.iter().zip(self.log).fold(0.0_f64, |s, (t, log)| s.max(log.abs()).max((t * x).abs()));
        f.abs() <= f64::EPSILON * (4.0 + 2.0 * size + (self.t.len() as f64).sqrt())
    }

    /// The zero between a and b, where the values have different signs (Chandrupatla).
    fn zero(&self, (mut a, mut fa): (f64, f64), (mut b, mut fb): (f64, f64), exact: bool) -> f64 {
        let (mut c, mut fc);
        let mut step = 0.5;
        let precision = if exact { 1e-16 } else { 1e-11 };
        for _ in 0..200 {
            let x = a + step * (b - a);
            let fx = self.at(x);
            if (fx > 0.0) == (fa > 0.0) {
                (c, fc) = (a, fa);
            } else {
                (c, fc, b, fb) = (b, fb, a, fa);
            }
            (a, fa) = (x, fx);
            let (best, f_best) = if fa.abs() < fb.abs() { (a, fa) } else { (b, fb) };
            let least = (2.0 * f64::EPSILON * best.abs() + precision) / (b - a).abs();
            if least > 0.5 || f_best == 0.0 {
                return best;
            }
            let xi = (a - b) / (c - b);
            let phi = (fa - fb) / (fc - fb);
            step = if phi * phi < xi && (1.0 - phi) * (1.0 - phi) < 1.0 - xi {
                fa / (fb - fa) * fc / (fb - fc) + (c - a) / (b - a) * fa / (fc - fa) * fb / (fc - fb)
            } else {
                0.5
            };
            step = step.clamp(least, 1.0 - least);
        }
        (a + b) / 2.0
    }

    /// All zeros from low to high, given all zeros of the sum with one sign change fewer.
    fn zeros(&self, low: f64, high: f64, turns: &[f64], exact: bool) -> Vec<f64> {
        let mut found = Vec::new();
        let mut last: Option<(f64, f64)> = None;
        for (i, x) in std::iter::once(&low).chain(turns).chain([&high]).enumerate() {
            let f = self.at(*x);
            let turn = i > 0 && i <= turns.len();
            if f == 0.0 || turn && self.is_noise(*x, f) {
                // The curve touches zero here without crossing it.
                found.push(*x);
                last = None;
                continue;
            }
            if let Some(before) = last {
                if (before.1 > 0.0) != (f > 0.0) {
                    found.push(self.zero(before, (*x, f), exact));
                }
            }
            last = Some((*x, f));
        }
        found
    }
}

pub struct Solutions {
    /// ln(1 + rate), ascending.
    pub logs: Vec<f64>,
    /// At least one more rate lies under LOWEST.
    pub below: bool,
    /// At least one more rate lies above HIGHEST.
    pub above: bool,
}

pub fn sign_changes(c: &[f64]) -> usize {
    c.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count()
}

/// `t` in years, strictly ascending, and `c` without zeros.
pub fn solve(t: &[f64], c: &[f64]) -> Solutions {
    let (low, high) = ((1.0 + LOWEST).ln(), HIGHEST.ln_1p());
    let mut negative: Vec<bool> = c.iter().map(|c| *c < 0.0).collect();
    let mut levels: Vec<Vec<f64>> = vec![c.iter().map(|c| c.abs().ln()).collect()];
    // From each level to the next, the signs from this index on are turned around.
    let mut flips = Vec::new();
    let mut changes: Vec<usize> = (1..c.len()).filter(|i| negative[*i] != negative[i - 1]).collect();
    while !changes.is_empty() {
        let k = changes.remove(changes.len() / 2);
        let p = (t[k - 1] + t[k]) / 2.0;
        let next = levels[levels.len() - 1].iter().zip(t).map(|(log, t)| log + (t - p).abs().ln()).collect();
        levels.push(next);
        negative[k..].iter_mut().for_each(|n| *n = !*n);
        flips.push(k);
    }
    levels.pop();
    // The last two sums give the results; the others only separate them.
    let mut logs = Vec::new();
    while let (Some(log), Some(k)) = (levels.pop(), flips.pop()) {
        negative[k..].iter_mut().for_each(|n| *n = !*n);
        logs = Sum { t, log: &log, negative: &negative }.zeros(low, high, &logs, levels.len() < 2);
    }
    let log: Vec<f64> = c.iter().map(|c| c.abs().ln()).collect();
    let sum = Sum { t, log: &log, negative: &negative };
    // Far below, the last flow decides the sign; far above, the first one does.
    let below = (sum.at(low) < 0.0) != negative[c.len() - 1];
    let above = (sum.at(high) < 0.0) != negative[0];
    Solutions { logs, below, above }
}
