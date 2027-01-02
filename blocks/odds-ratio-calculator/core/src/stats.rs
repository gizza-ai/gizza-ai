//! The statistics of one 2x2 table: a, b = events and non-events in group 1; c, d = in group 2.
use std::f64::consts::{PI, SQRT_2};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cells {
    pub a: u64,
    pub b: u64,
    pub c: u64,
    pub d: u64,
}

/// An estimate with its interval. `low` and `high` are missing if the method gives no width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Estimate {
    pub value: f64,
    pub interval: Option<(f64, f64)>,
}

/// Complementary error function with a small relative error, also far out.
fn erfc(x: f64) -> f64 {
    if x < 0.0 {
        return 2.0 - erfc(-x);
    }
    if x < 2.0 {
        let (mut term, mut sum, mut n) = (x, x, 0.0);
        while term.abs() > 1e-18 {
            n += 1.0;
            term *= -x * x / n;
            sum += term / (2.0 * n + 1.0);
        }
        return 1.0 - 2.0 / PI.sqrt() * sum;
    }
    // Continued fraction, from the inside out.
    let inner = (1..=120).rev().fold(x, |f, k| x + k as f64 / 2.0 / f);
    (-x * x).exp() / PI.sqrt() / inner
}

/// p of a chi-square statistic with one degree of freedom.
pub fn chi_square_p(x: f64) -> f64 {
    erfc((x / 2.0).sqrt())
}

/// z that leaves (1 - confidence) / 2 in each tail. Confidence in percent, 50 to 99.99.
pub fn z_for(confidence: f64) -> f64 {
    let outside = (100.0 - confidence) / 100.0;
    let (mut low, mut high) = (0.0, 10.0);
    for _ in 0..80 {
        let middle = (low + high) / 2.0;
        if erfc(middle / SQRT_2) > outside {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low + high) / 2.0
}

impl Cells {
    pub fn n1(&self) -> u64 {
        self.a + self.b
    }

    pub fn n2(&self) -> u64 {
        self.c + self.d
    }

    fn floats(&self, add: f64) -> [f64; 4] {
        [self.a, self.b, self.c, self.d].map(|v| v as f64 + add)
    }

    /// Nobody or everybody had the event: nothing to compare.
    pub fn one_outcome(&self) -> bool {
        self.a + self.c == 0 || self.b + self.d == 0
    }

    /// Woolf's logit interval. `add` is 0.5 for the Haldane-Anscombe correction.
    pub fn odds_ratio(&self, add: f64, z: f64) -> Estimate {
        let [a, b, c, d] = self.floats(add);
        let value = (a * d) / (b * c);
        Estimate { value, interval: ratio_interval(value, z * (1.0 / a + 1.0 / b + 1.0 / c + 1.0 / d).sqrt()) }
    }

    /// Katz's log interval.
    pub fn relative_risk(&self, add: f64, z: f64) -> Estimate {
        let [a, b, c, d] = self.floats(add);
        let value = (a * (c + d)) / (c * (a + b));
        // 1/a - 1/n1 without the loss of digits.
        Estimate { value, interval: ratio_interval(value, z * (b / a / (a + b) + d / c / (c + d)).sqrt()) }
    }

    /// a n2 - c n1, exact: its sign is the direction of the difference.
    fn cross(&self) -> i128 {
        i128::from(self.a) * i128::from(self.n2()) - i128::from(self.c) * i128::from(self.n1())
    }

    /// Wald's interval, cut off at -1 and 1.
    pub fn risk_difference(&self, z: f64) -> Estimate {
        let [a, b, c, d] = self.floats(0.0);
        let (n1, n2) = (a + b, c + d);
        let value = self.cross() as f64 / (n1 * n2);
        let half = z * (a * b / n1 / n1 / n1 + c * d / n2 / n2 / n2).sqrt();
        Estimate { value, interval: (half > 0.0).then(|| ((value - half).max(-1.0), (value + half).min(1.0))) }
    }

    /// 1 / |difference|, and the next whole number. None if the risks are equal.
    pub fn number_needed(&self) -> Option<(f64, u64)> {
        let product = u128::from(self.n1()) * u128::from(self.n2());
        let cross = self.cross().unsigned_abs();
        (cross > 0).then(|| (product as f64 / cross as f64, product.div_ceil(cross).try_into().unwrap_or(u64::MAX)))
    }

    /// Pearson's statistic, or with Yates's correction (never more than the deviation, as in
    /// R and SciPy). None if a row or column is empty.
    pub fn chi_square(&self, yates: bool) -> Option<f64> {
        if self.one_outcome() {
            return None;
        }
        let [a, b, c, d] = self.floats(0.0);
        let n = a + b + c + d;
        let deviation = self.cross().unsigned_abs() as f64;
        let deviation = if yates { (deviation - n / 2.0).max(0.0) } else { deviation };
        Some(deviation / (a + b) / (c + d) * deviation / (a + c) / (b + d) * n)
    }

    pub fn smallest_expected(&self) -> f64 {
        let n = (self.n1() + self.n2()) as f64;
        self.n1().min(self.n2()) as f64 * (self.a + self.c).min(self.b + self.d) as f64 / n
    }

    /// Fisher's exact test, two-sided: all tables with the same margins that are not more
    /// likely than this one. Tables within 1e-7 of its probability count as equal, as in R.
    pub fn fisher(&self) -> f64 {
        let (r, b, n, x) = (self.n1(), self.n2(), self.a + self.c, self.a);
        let (lowest, highest) = (n.saturating_sub(b), n.min(r));
        let mode = ((u128::from(r) + 1) * (u128::from(n) + 1) / (u128::from(r) + u128::from(b) + 2)) as u64;
        let mode = mode.clamp(lowest, highest);
        if x == mode {
            return 1.0;
        }
        let ln = |k: u64| ln_hypergeometric(k, r, b, n);
        let here = ln(x);
        let counts = |k: u64| ln(k) <= here + 1e-7;
        let left = x < mode;
        // The first table on the other side that is at most as likely.
        let end = if left { highest } else { lowest };
        let mut total = tail(x, r, b, n, left);
        if counts(end) {
            let (mut near, mut far) = (mode, end);
            while near.abs_diff(far) > 0 {
                let middle = if left { near + (far - near) / 2 } else { near - (near - far) / 2 };
                if counts(middle) {
                    far = middle;
                } else if left {
                    near = middle + 1;
                } else {
                    near = middle - 1;
                }
            }
            total += (ln(far) - here).exp() * tail(far, r, b, n, !left);
        }
        (here.exp() * total).min(1.0)
    }
}

fn ratio_interval(value: f64, half: f64) -> Option<(f64, f64)> {
    (half > 0.0).then(|| (value * (-half).exp(), value * half.exp()))
}

/// Sum of the probabilities from k outwards, divided by the one of k.
fn tail(k: u64, r: u64, b: u64, n: u64, left: bool) -> f64 {
    let (r, b, n, mut k) = (r as f64, b as f64, n as f64, k as f64);
    let (mut term, mut sum) = (1.0, 1.0);
    loop {
        if left {
            term *= k * (b - n + k) / ((r - k + 1.0) * (n - k + 1.0));
            k -= 1.0;
        } else {
            term *= (r - k) * (n - k) / ((k + 1.0) * (b - n + k + 1.0));
            k += 1.0;
        }
        if term <= sum * 1e-18 {
            return sum;
        }
        sum += term;
    }
}

/// ln(n!) minus Stirling's formula.
fn stirling_error(n: f64) -> f64 {
    if n <= 15.0 {
        let ln_factorial = (1..=n as u32).map(f64::from).product::<f64>().ln();
        return ln_factorial - 0.5 * (2.0 * PI * n).ln() - n * n.ln() + n;
    }
    let s = 1.0 / (n * n);
    (1.0 / 12.0 - (1.0 / 360.0 - (1.0 / 1260.0 - (1.0 / 1680.0 - s / 1188.0) * s) * s) * s) / n
}

/// x ln(x / m) + m - x without the loss of digits when x is close to m.
fn deviance(x: f64, m: f64) -> f64 {
    let v = (x - m) / (x + m);
    if v.abs() >= 0.1 {
        return x * (x / m).ln() + m - x;
    }
    let mut sum = (x - m) * v;
    let mut power = 2.0 * x * v;
    for j in 1..60 {
        power *= v * v;
        let next = sum + power / f64::from(2 * j + 1);
        if next == sum {
            break;
        }
        sum = next;
    }
    sum
}

/// ln of the binomial probability, by C. Loader's saddle-point method (2000), which keeps
/// its precision for large n. q = 1 - p.
fn ln_binomial(x: f64, n: f64, p: f64, q: f64) -> f64 {
    if n == 0.0 {
        return 0.0;
    }
    if x == 0.0 || x == n {
        let (this, other) = if x == 0.0 { (q, p) } else { (p, q) };
        return n * if other < 0.5 { (-other).ln_1p() } else { this.ln() };
    }
    stirling_error(n) - stirling_error(x) - stirling_error(n - x) - deviance(x, n * p) - deviance(n - x, n * q)
        + 0.5 * (n / (2.0 * PI * x * (n - x))).ln()
}

/// k of the n events fall in the group of r people, the others in the group of b.
fn ln_hypergeometric(k: u64, r: u64, b: u64, n: u64) -> f64 {
    let all = (r + b) as f64;
    let (p, q) = (n as f64 / all, (r + b - n) as f64 / all);
    ln_binomial(k as f64, r as f64, p, q) + ln_binomial((n - k) as f64, b as f64, p, q) - ln_binomial(n as f64, all, p, q)
}
