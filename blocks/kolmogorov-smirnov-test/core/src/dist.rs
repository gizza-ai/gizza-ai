//! Null distributions of D. All sums have only positive terms, so small p-values keep their
//! relative precision.

/// Where the curve of sample 1 has to differ from the other one.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    Both,
    /// Sample 1 above: D+.
    Above,
    /// Sample 1 below: D-.
    Below,
}

/// Exact P(D >= h / (m n)) for two samples of m and n values, if every order of the pooled
/// values is equally likely.
///
/// An order is a path from (0, 0) to (m, n). `share[j]` is the share of the paths to (i, j)
/// that have been at a place with a difference of at least h. `ends[k]` says whether the
/// curves can be compared after k pooled values, which is not so within a group of ties.
pub fn two_sample(m: usize, n: usize, h: i64, side: Side, ends: Option<&[bool]>) -> f64 {
    if h <= 0 {
        return 1.0;
    }
    let (mi, ni) = (m as i64, n as i64);
    let parts: Vec<f64> = (0..=m + n).map(|k| if k == 0 { 0.0 } else { 1.0 / k as f64 }).collect();
    let steps: Vec<f64> = (0..=n).map(|j| j as f64).collect();
    let mut share = vec![0.0f64; n + 1];
    for i in 0..=m {
        let row = i as f64;
        let at = i as i64 * ni;
        // The difference is at least h exactly if j < lo or j >= hi: it is (at - j m) / (m n).
        let lo = if side == Side::Below { 0 } else { ((at - h).div_euclid(mi) + 1).clamp(0, ni + 1) as usize };
        let hi = if side == Side::Above { n + 1 } else { (at + h + mi - 1).div_euclid(mi).clamp(0, ni + 1) as usize };
        let hi = hi.max(lo);
        let mut left = 0.0;
        // All places from `from` to `to`, where `far` is true outside lo..hi.
        let mut walk = |from: usize, to: usize, far: bool| {
            let places = share[from..to].iter_mut().zip(&steps[from..to]).zip(&parts[i + from..i + to]);
            for (k, ((place, j), part)) in places.enumerate() {
                let counts = far && ends.is_none_or(|ends| ends[i + from + k]);
                left = if counts { 1.0 } else { (row * *place + j * left) * part };
                *place = left;
            }
        };
        // Without ties, only the last place before lo matters.
        walk(if ends.is_some() { 0 } else { lo.saturating_sub(1) }, lo, true);
        walk(lo, hi, false);
        // Without ties, places from hi on stay 1 once they are.
        if ends.is_some() || i == 0 {
            walk(hi, n + 1, true);
        }
    }
    share[n].min(1.0)
}

/// The smallest p-value that is possible without ties.
pub fn smallest_two_sample(m: usize, n: usize, side: Side) -> f64 {
    let ways = (1..=m.min(n)).fold(1.0, |ways, k| ways * (m.max(n) + k) as f64 / k as f64);
    (if side == Side::Both { 2.0 } else { 1.0 }) / ways
}

/// ln(k!) for k = 0..=n.
fn ln_factorials(n: usize) -> Vec<f64> {
    let mut all = vec![0.0; n + 1];
    for k in 1..=n {
        all[k] = if k < 20 { all[k - 1] + (k as f64).ln() } else { libm::lgamma(k as f64 + 1.0) };
    }
    all
}

/// Exact P(D+ >= d) for one sample of n values: the formula of Birnbaum and Tingey (1951).
pub fn one_sided(n: usize, d: f64) -> f64 {
    if d <= 0.0 {
        return 1.0;
    }
    if d >= 1.0 {
        return 0.0;
    }
    let size = n as f64;
    let ln_fact = ln_factorials(n);
    let mut sum = 0.0;
    for j in 0..=n {
        let at = d + j as f64 / size;
        let rest = 1.0 - at;
        if rest <= 0.0 {
            break;
        }
        let ln = ln_fact[n] - ln_fact[j] - ln_fact[n - j] + (j as f64 - 1.0) * at.ln() + (n - j) as f64 * rest.ln();
        sum += ln.exp();
    }
    (d * sum).min(1.0)
}

/// n! / (n^n e^-n).
fn stirling(n: usize) -> f64 {
    let x = n as f64;
    if n < 20 {
        return (1..=n).fold(1.0, |p, k| p * k as f64 / x) * x.exp();
    }
    let correction = 1.0 / (12.0 * x) - 1.0 / (360.0 * x.powi(3)) + 1.0 / (1260.0 * x.powi(5)) - 1.0 / (1680.0 * x.powi(7));
    (2.0 * std::f64::consts::PI * x).sqrt() * correction.exp()
}

/// Exact P(D >= d) for one sample of n values.
///
/// The number of values below t is a Poisson process with N(1) = n. D < d means that N stays
/// between n (t - d) and n (t + d). It is enough to look where one of these bounds passes a
/// whole number: N < k at t = k/n - d, and N > k at t = k/n + d.
pub fn two_sided(n: usize, d: f64) -> f64 {
    let size = n as f64;
    if d * size <= 0.5 {
        return 1.0;
    }
    if d >= 1.0 {
        return 0.0;
    }
    // Both sides at once is impossible from 0.5 on, and here at most 1e-10 of the p-value.
    if d >= 0.5 || size * d * d >= 4.0 {
        return (2.0 * one_sided(n, d)).min(1.0);
    }
    // (time, lowest N allowed, highest N allowed)
    let mut looks: Vec<(f64, usize, usize)> = Vec::with_capacity(2 * n + 1);
    for k in 0..=n {
        let (upper, lower) = (k as f64 / size - d, k as f64 / size + d);
        if k > 0 && upper > 0.0 {
            looks.push((upper, 0, k - 1));
        }
        if lower < 1.0 {
            looks.push((lower, k + 1, n));
        }
    }
    looks.push((1.0, n, n));
    looks.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Chances of N, from `first` on.
    let mut chances = vec![1.0];
    let mut first = 0usize;
    let mut time = 0.0;
    for (at, min, max) in looks {
        let mean = size * (at - time);
        time = at;
        let mut steps = vec![(-mean).exp()];
        while let Some(&last) = steps.last() {
            let next = last * mean / steps.len() as f64;
            if next < 1e-19 {
                break;
            }
            steps.push(next);
        }
        let low = first.max(min);
        let high = max.min(first + chances.len() + steps.len() - 2);
        if low > high {
            return 1.0;
        }
        chances = (low..=high)
            .map(|k| {
                let k = k - first;
                let from = k.saturating_sub(steps.len() - 1);
                (from..=k.min(chances.len() - 1)).map(|i| chances[i] * steps[k - i]).sum()
            })
            .collect();
        first = low;
    }
    (1.0 - chances[0] * stirling(n)).clamp(0.0, 1.0)
}

/// Kolmogorov's limit for large samples: P(sqrt(n) D >= x).
pub fn limit_two_sided(x: f64) -> f64 {
    use std::f64::consts::PI;
    if x <= 0.0 {
        return 1.0;
    }
    if x < 1.0 {
        let sum: f64 = (1..=5).map(|k| (-((2 * k - 1) as f64 * PI / x).powi(2) / 8.0).exp()).sum();
        return (1.0 - (2.0 * PI).sqrt() / x * sum).clamp(0.0, 1.0);
    }
    let sum: f64 = (1..=10).map(|k| (if k % 2 == 1 { 2.0 } else { -2.0 }) * (-2.0 * (k as f64 * x).powi(2)).exp()).sum();
    sum.clamp(0.0, 1.0)
}

/// Smirnov's limit for one side: P(sqrt(n) D+ >= x).
pub fn limit_one_sided(x: f64) -> f64 {
    (-2.0 * x * x).exp()
}

/// Large-sample p-value for two samples, as SciPy has it: the exact one-sample distribution at
/// the effective size, or for one side Hodges' formula 5.3 (1958).
pub fn two_sample_large(m: usize, n: usize, d: f64, side: Side) -> f64 {
    let (big, small) = (m.max(n) as f64, m.min(n) as f64);
    let size = big * small / (big + small);
    if side == Side::Both {
        return two_sided(size.round_ties_even() as usize, d);
    }
    let z = size.sqrt() * d;
    (-2.0 * z * z - 2.0 * z * (big + 2.0 * small) / (big * small * (big + small)).sqrt() / 3.0).exp().min(1.0)
}

/// Lilliefors test for a normal distribution with mean and sd from the sample: the formula of
/// Dallal and Wilkinson (1986), and above 0.1 the one for Stephens' modified statistic (1974),
/// as in lillie.test of the R package nortest.
pub fn lilliefors(n: usize, d: f64) -> f64 {
    let size = n as f64;
    let (k, m) = if n <= 100 { (d, size) } else { (d * (size / 100.0).powf(0.49), 100.0) };
    let p = (-7.01256 * k * k * (m + 2.78019) + 2.99587 * k * (m + 2.78019).sqrt() - 0.122119 + 0.974598 / m.sqrt() + 1.67997 / m).exp();
    if p <= 0.1 {
        return p;
    }
    let k = (size.sqrt() - 0.01 + 0.85 / size.sqrt()) * d;
    let poly = |c: [f64; 5]| c.iter().rev().fold(0.0, |sum, c| sum * k + c);
    let p = if k <= 0.302 {
        1.0
    } else if k <= 0.5 {
        poly([2.76773, -19.828315, 80.709644, -138.55152, 81.218052])
    } else if k <= 0.9 {
        poly([-4.901232, 40.662806, -97.490286, 94.029866, -32.355711])
    } else if k <= 1.31 {
        poly([6.198765, -19.558097, 23.186922, -12.234627, 2.423045])
    } else {
        0.0
    };
    p.clamp(0.0, 1.0)
}
