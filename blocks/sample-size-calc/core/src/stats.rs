//! Normal and Student t tails, and the power of the two-sample t-test.
use std::f64::consts::{PI, SQRT_2};

/// Up to this many per group the t-test tries whole numbers one by one from a first guess.
/// Above it the guess is refined instead.
const WALK_UP_TO: f64 = 200.0;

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

/// The x in lo..hi where a falling function crosses `level`.
fn crossing(mut lo: f64, mut hi: f64, level: f64, falling: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if hi - lo <= 1e-13 * hi {
            break;
        }
        if falling(mid) > level {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The z >= 0 with P(Z > z) = tail, for 0 < tail <= 0.5.
pub fn z_critical(tail: f64) -> f64 {
    if tail >= 0.5 { 0.0 } else { crossing(0.0, 40.0, tail, normal_tail) }
}

/// P(T > t) for the noncentral t distribution: the normal tail averaged over the sample
/// standard deviation s = e^x, whose density is proportional to exp(df (x - e^(2x) / 2)) dx.
fn t_tail(t: f64, shift: f64, df: f64) -> f64 {
    let width = (45.0 / df).sqrt();
    let (from, to) = (-width - 45.0 / df, width);
    // The normal tail falls within about 1 / shift.
    let steps = (1.2 * (to - from) * shift.abs()).clamp(800.0, 200_000.0) as usize;
    let (mut sum, mut total) = (0.0, 0.0);
    for i in 0..=steps {
        let x = from + (to - from) * i as f64 / steps as f64;
        let grown = x.exp_m1(); // e^x - 1, and e^(2x) - 1 is grown * (grown + 2)
        let weight = (df * (x - grown * (grown + 2.0) / 2.0)).exp();
        if weight > 1e-25 {
            sum += weight * normal_tail(t * (grown + 1.0) - shift);
            total += weight;
        }
    }
    sum / total
}

/// The t with P(T > t) = tail.
fn t_critical(tail: f64, df: f64) -> f64 {
    let mut hi = 2.0;
    while t_tail(hi, 0.0, df) > tail {
        hi *= 2.0;
    }
    crossing(0.0, hi, tail, |t| t_tail(t, 0.0, df))
}

/// What a comparison of two groups has to achieve.
#[derive(Clone, Copy)]
pub struct Target {
    /// The significance level: 0.05 at 95% confidence.
    pub alpha: f64,
    pub power: f64,
    pub two_sided: bool,
}

impl Target {
    fn tail(&self) -> f64 {
        if self.two_sided { self.alpha / 2.0 } else { self.alpha }
    }

    pub fn z_alpha(&self) -> f64 {
        z_critical(self.tail())
    }

    pub fn z_power(&self) -> f64 {
        z_critical(1.0 - self.power)
    }

    fn t_power(&self, t: f64, shift: f64, df: f64) -> f64 {
        let near = t_tail(t, shift, df);
        // The other tail is below 1e-20 for a larger shift.
        if self.two_sided && shift < 10.0 { near + t_tail(t, -shift, df) } else { near }
    }

    /// How far the t statistic must be shifted to reach the power: about z_alpha + z_power.
    fn shift(&self, n: f64) -> f64 {
        let df = 2.0 * n - 2.0;
        let t = t_critical(self.tail(), df);
        let missed = |shift: f64| 1.0 - self.t_power(t, shift, df);
        let (mut lo, mut hi) = (0.0, 8.0);
        while missed(hi) > 1.0 - self.power {
            (lo, hi) = (hi, 2.0 * hi);
        }
        crossing(lo, hi, 1.0 - self.power, missed)
    }

    /// People per group to detect averages `effect` standard deviations apart (t-test).
    pub fn averages_n(&self, effect: f64) -> f64 {
        let (za, zb) = (self.z_alpha(), self.z_power());
        let guess = 2.0 * ((za + zb) / effect).powi(2) + za * za / 4.0;
        if guess > WALK_UP_TO {
            // The shift hardly depends on n here, so one more step changes nothing.
            return (0..2).fold(guess, |n, _| 2.0 * (self.shift(n) / effect).powi(2));
        }
        let enough = |n: f64| {
            let df = 2.0 * n - 2.0;
            self.t_power(t_critical(self.tail(), df), effect * (n / 2.0).sqrt(), df) >= self.power
        };
        let mut n = guess.ceil().max(2.0);
        if enough(n) {
            while n > 2.0 && enough(n - 1.0) {
                n -= 1.0;
            }
        } else {
            while !enough(n) {
                n += 1.0;
            }
        }
        n
    }

    /// The reverse: the smallest detectable difference in standard deviations.
    pub fn averages_effect(&self, n: f64) -> f64 {
        self.shift(n) / (n / 2.0).sqrt()
    }

    /// People per group to detect p against p + d, with d negative for a drop (z-test,
    /// pooled variance under "no difference"; Fleiss 1981, without continuity correction).
    pub fn percentages_n(&self, p: f64, d: f64) -> f64 {
        self.percentages_n_at(self.z_alpha(), self.z_power(), p, d)
    }

    fn percentages_n_at(&self, za: f64, zb: f64, p: f64, d: f64) -> f64 {
        let spread = |p: f64| p * (1.0 - p);
        let root = za * (2.0 * spread(p + d / 2.0)).sqrt() + zb * (spread(p) + spread(p + d).max(0.0)).sqrt();
        (root / d).powi(2)
    }

    /// The reverse: the smallest detectable rise (or drop) from p. None if even a change
    /// to 100% (or 0%) needs more people.
    pub fn percentages_difference(&self, p: f64, n: f64, rise: bool) -> Option<f64> {
        let (za, zb) = (self.z_alpha(), self.z_power());
        let (most, sign) = if rise { (1.0 - p, 1.0) } else { (p, -1.0) };
        let needed = |d: f64| self.percentages_n_at(za, zb, p, sign * d);
        if needed(most) > n { None } else { Some(crossing(0.0, most, n, needed)) }
    }
}
