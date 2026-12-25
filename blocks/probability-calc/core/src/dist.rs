//! The six distributions: tails, densities, quantiles and moments.

use crate::special::*;

/// Quantiles outside this range are refused instead of overflowing.
pub const MAX_QUANTILE: f64 = 1e150;
/// Up to this many counts are added one by one.
const MAX_TERMS: f64 = 1000.0;

/// A probability with its complement, so that neither loses digits near 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prob {
    pub value: f64,
    pub rest: f64,
}

impl Prob {
    pub fn new(value: f64, rest: f64) -> Self {
        Prob { value: value.clamp(0.0, 1.0), rest: rest.clamp(0.0, 1.0) }
    }
    pub fn not(self) -> Self {
        Prob { value: self.rest, rest: self.value }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dist {
    Normal { mean: f64, sd: f64 },
    Binomial { n: f64, p: Prob },
    Poisson { mean: f64 },
    T { df: f64 },
    ChiSquare { df: f64 },
    F { df1: f64, df2: f64 },
}

impl Dist {
    pub fn discrete(&self) -> bool {
        matches!(self, Dist::Binomial { .. } | Dist::Poisson { .. })
    }

    /// The value the two-tailed probability is measured from.
    pub fn center(&self) -> Option<f64> {
        match *self {
            Dist::Normal { mean, .. } => Some(mean),
            Dist::T { .. } => Some(0.0),
            _ => None,
        }
    }

    /// Smallest and largest possible value.
    pub fn support(&self) -> (f64, f64) {
        match *self {
            Dist::Normal { .. } | Dist::T { .. } => (f64::NEG_INFINITY, f64::INFINITY),
            // With p = 0 or 1 only one count is possible.
            Dist::Binomial { p, .. } if p.value == 0.0 => (0.0, 0.0),
            Dist::Binomial { n, p } if p.rest == 0.0 => (n, n),
            Dist::Binomial { n, .. } => (0.0, n),
            _ => (0.0, f64::INFINITY),
        }
    }

    /// P(X <= x), and P(X > x) as the rest.
    pub fn at_most(&self, x: f64) -> Prob {
        let (lower, upper) = match *self {
            Dist::Normal { mean, sd } => normal_tails((x - mean) / sd),
            Dist::Binomial { n, p } => {
                if x < 0.0 {
                    (0.0, 1.0)
                } else if x >= n {
                    (1.0, 0.0)
                } else {
                    beta_tails(n - x, x + 1.0, p.rest, p.value)
                }
            }
            Dist::Poisson { mean } => {
                if x < 0.0 {
                    (0.0, 1.0)
                } else {
                    let (p, q) = gamma_tails(x + 1.0, mean);
                    (q, p)
                }
            }
            Dist::T { df } => {
                let s = df + x * x;
                let (tail, middle) = beta_tails(df / 2.0, 0.5, df / s, x * x / s);
                let (near, far) = (0.5 + middle / 2.0, tail / 2.0);
                if x < 0.0 {
                    (far, near)
                } else {
                    (near, far)
                }
            }
            Dist::ChiSquare { df } => gamma_tails(df / 2.0, x / 2.0),
            Dist::F { df1, df2 } => {
                let s = df2 + df1 * x;
                if x <= 0.0 {
                    (0.0, 1.0)
                } else {
                    beta_tails(df1 / 2.0, df2 / 2.0, df1 * x / s, df2 / s)
                }
            }
        };
        Prob::new(lower, upper)
    }

    /// P(X < x).
    pub fn less_than(&self, x: f64) -> Prob {
        self.at_most(if self.discrete() { x - 1.0 } else { x })
    }

    /// Height of the curve at x, or P(X = x) for counts.
    pub fn density(&self, x: f64) -> f64 {
        match *self {
            Dist::Normal { mean, sd } => normal_density((x - mean) / sd) / sd,
            Dist::Binomial { n, p } if (0.0..=n).contains(&x) => binomial_density(x, n - x, p.value, p.rest),
            Dist::Poisson { mean } if x >= 0.0 => poisson_density(x, mean),
            Dist::Binomial { .. } | Dist::Poisson { .. } => 0.0,
            Dist::T { df } => t_density(x, df),
            Dist::ChiSquare { df } => chi_square_density(x, df),
            Dist::F { df1, df2 } => f_density(x, df1, df2),
        }
    }

    pub fn exactly(&self, x: f64) -> Prob {
        if !self.discrete() {
            return Prob::new(0.0, 1.0);
        }
        let value = self.density(x);
        let rest = if value > 0.5 { self.less_than(x).value + self.at_most(x).rest } else { 1.0 - value };
        Prob::new(value, rest)
    }

    /// P(a <= X <= b) for a <= b.
    pub fn between(&self, a: f64, b: f64) -> Prob {
        let (below, above) = (self.less_than(a), self.at_most(b).not());
        let rest = below.value + above.value;
        let value = if self.discrete() && b - a < MAX_TERMS {
            let (min, max) = self.support();
            let (mut k, end, mut sum) = (a.max(min), b.min(max), 0.0);
            while k <= end {
                sum += self.density(k);
                k += 1.0;
            }
            sum
        } else {
            // Subtract on the side where the areas are small.
            let (large, small) = if below.value < above.value { (self.at_most(b).value, below.value) } else { (below.rest, above.value) };
            let difference = large - small;
            if self.discrete() || difference > 0.05 * large {
                difference
            } else {
                self.integrate(a, b)
            }
        };
        Prob::new(if value > 0.9 { 1.0 - rest } else { value }, if value > 0.9 { rest } else { 1.0 - value })
    }

    /// Area under the curve over a range so narrow that subtracting two tails
    /// would lose digits: Gauss-Legendre with 10 points.
    fn integrate(&self, a: f64, b: f64) -> f64 {
        const NODES: [(f64, f64); 5] = [
            (0.148_874_338_981_631_21, 0.295_524_224_714_752_87),
            (0.433_395_394_129_247_19, 0.269_266_719_309_996_36),
            (0.679_409_568_299_024_41, 0.219_086_362_515_982_04),
            (0.865_063_366_688_984_51, 0.149_451_349_150_580_59),
            (0.973_906_528_517_171_72, 0.066_671_344_308_688_138),
        ];
        let (mid, half) = (a + (b - a) / 2.0, (b - a) / 2.0);
        half * NODES.iter().map(|(x, w)| w * (self.density(mid - half * x) + self.density(mid + half * x))).sum::<f64>()
    }

    /// P(|X - center| >= |x - center|), for the symmetric distributions.
    pub fn two_tailed(&self, x: f64) -> Option<Prob> {
        let c = self.center()?;
        let one = if x < c { self.at_most(x) } else { self.at_most(x).not() };
        let rest = if one.value > 0.25 { one.rest - one.value } else { 1.0 - 2.0 * one.value };
        Some(Prob::new(2.0 * one.value, rest))
    }

    /// Smallest x with P(X <= x) >= p. None if it is too large or too close to
    /// 0 to be calculated.
    pub fn quantile(&self, p: Prob) -> Option<f64> {
        match *self {
            Dist::Normal { mean, sd } => {
                let z = positive_root(|z| normal_tails(z).1 <= p.value.min(p.rest))?;
                Some(if p.value < p.rest { mean - sd * z } else { mean + sd * z })
            }
            Dist::T { .. } => {
                let tail = p.value.min(p.rest);
                if tail == 0.5 {
                    return Some(0.0);
                }
                let t = positive_root(|t| self.at_most(t).rest <= tail)?;
                Some(if p.value < p.rest { -t } else { t })
            }
            Dist::ChiSquare { .. } | Dist::F { .. } => {
                let x = positive_root(|x| self.reaches(x, p, 0.0))?;
                (x > 1e-150).then_some(x)
            }
            Dist::Binomial { .. } | Dist::Poisson { .. } => {
                // The allowance is for rounding when p is itself one of the
                // cumulative probabilities; R has one too.
                let reached = |k: f64| self.reaches(k, p, 1e-12);
                let (mut lo, mut hi) = (-1.0, 1.0);
                while !reached(hi) {
                    lo = hi;
                    hi *= 2.0;
                }
                while hi - lo > 1.0 {
                    let mid = ((lo + hi) / 2.0).floor();
                    if reached(mid) {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                Some(hi)
            }
        }
    }

    /// Whether P(X <= x) >= p, compared in the smaller tail.
    fn reaches(&self, x: f64, p: Prob, slack: f64) -> bool {
        let c = self.at_most(x);
        if p.value < p.rest {
            c.value >= p.value * (1.0 - slack)
        } else {
            c.rest <= p.rest * (1.0 + slack)
        }
    }

    /// Mean and variance; None where they do not exist.
    pub fn moments(&self) -> (Option<f64>, Option<f64>) {
        match *self {
            Dist::Normal { mean, sd } => (Some(mean), Some(sd * sd)),
            Dist::Binomial { n, p } => (Some(n * p.value), Some(n * p.value * p.rest)),
            Dist::Poisson { mean } => (Some(mean), Some(mean)),
            Dist::T { df } => ((df > 1.0).then_some(0.0), (df > 2.0).then(|| df / (df - 2.0))),
            Dist::ChiSquare { df } => (Some(df), Some(2.0 * df)),
            Dist::F { df1, df2 } => (
                (df2 > 2.0).then(|| df2 / (df2 - 2.0)),
                (df2 > 4.0).then(|| 2.0 * (df2 / (df2 - 2.0)).powi(2) * (df1 + df2 - 2.0) / (df1 * (df2 - 4.0))),
            ),
        }
    }
}

/// Smallest x >= 0 where `reached` turns true, by bisection over the floating
/// point numbers themselves, which takes 63 steps at any scale.
fn positive_root(reached: impl Fn(f64) -> bool) -> Option<f64> {
    if reached(0.0) {
        return Some(0.0);
    }
    if !reached(MAX_QUANTILE) {
        return None;
    }
    let (mut lo, mut hi) = (0, MAX_QUANTILE.to_bits());
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if reached(f64::from_bits(mid)) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Some(f64::from_bits(hi))
}
