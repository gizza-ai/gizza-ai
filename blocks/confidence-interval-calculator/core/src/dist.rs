//! Quantiles of the normal, Student t and beta distributions.

use std::f64::consts::{PI, SQRT_2};

/// ln Γ(x) for x > 0: Lanczos approximation, g = 7, n = 9.
fn ln_gamma(x: f64) -> f64 {
    const C: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        return (PI / (PI * x).sin()).ln() - ln_gamma(1.0 - x);
    }
    let x = x - 1.0;
    let t = x + 7.5;
    let sum = C.iter().enumerate().skip(1).fold(C[0], |s, (i, c)| s + c / (x + i as f64));
    0.5 * (2.0 * PI).ln() + (x + 0.5) * t.ln() - t + sum.ln()
}

/// ln Γ(x) minus Stirling's main terms, for x >= 10.
fn stirling_rest(x: f64) -> f64 {
    let i = 1.0 / (x * x);
    (1.0 / 12.0 - i * (1.0 / 360.0 - i * (1.0 / 1260.0 - i * (1.0 / 1680.0 - i / 1188.0)))) / x
}

/// ln B(a, b). Subtracting log-gammas of large arguments loses digits, so the
/// large terms are cancelled by hand (Didonato & Morris 1992, as in R's lbeta).
fn ln_beta(a: f64, b: f64) -> f64 {
    let (p, q) = (a.min(b), a.max(b));
    let sum = p + q;
    if p >= 10.0 {
        let rest = stirling_rest(p) + stirling_rest(q) - stirling_rest(sum);
        -0.5 * q.ln() + 0.5 * (2.0 * PI).ln() + rest + (p - 0.5) * (p / sum).ln() + q * (-p / sum).ln_1p()
    } else if q >= 10.0 {
        let rest = stirling_rest(q) - stirling_rest(sum);
        ln_gamma(p) + rest + p - p * sum.ln() + (q - 0.5) * (-p / sum).ln_1p()
    } else {
        ln_gamma(p) + ln_gamma(q) - ln_gamma(sum)
    }
}

/// Continued fraction for the incomplete beta function (modified Lentz).
/// It needs on the order of sqrt(max(a, b)) terms, so the limit grows with them.
fn beta_cf(a: f64, b: f64, x: f64) -> f64 {
    const TINY: f64 = 1e-300;
    let guard = |v: f64| if v.abs() < TINY { TINY } else { v };
    let terms = 300 + (10.0 * a.max(b).sqrt()) as usize;
    let mut c = 1.0;
    let mut d = 1.0 / guard(1.0 - (a + b) * x / (a + 1.0));
    let mut h = d;
    for m in 1..=terms {
        let m = m as f64;
        let m2 = 2.0 * m;
        let even = m * (b - m) * x / ((a - 1.0 + m2) * (a + m2));
        d = 1.0 / guard(1.0 + even * d);
        c = guard(1.0 + even / c);
        h *= d * c;
        let odd = -(a + m) * (a + b + m) * x / ((a + m2) * (a + 1.0 + m2));
        d = 1.0 / guard(1.0 + odd * d);
        c = guard(1.0 + odd / c);
        let step = d * c;
        h *= step;
        if (step - 1.0).abs() < 1e-15 {
            break;
        }
    }
    h
}

/// Quantile of the Beta(a, b) distribution: the x with I_x(a, b) = p.
/// Newton's method, falling back to bisection whenever it leaves the bracket
/// or converges too slowly.
pub fn beta_quantile(p: f64, a: f64, b: f64) -> f64 {
    let ln_beta = ln_beta(a, b);
    let kernel = |x: f64| (a * x.ln() + b * (-x).ln_1p() - ln_beta).exp();
    let cdf = |x: f64| {
        if x < (a + 1.0) / (a + b + 2.0) {
            kernel(x) * beta_cf(a, b, x) / a
        } else {
            1.0 - kernel(x) * beta_cf(b, a, 1.0 - x) / b
        }
    };
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    let mut x = a / (a + b);
    let mut last_step = 1.0_f64;
    for _ in 0..200 {
        let diff = cdf(x) - p;
        if diff == 0.0 {
            return x;
        }
        if diff > 0.0 {
            hi = x;
        } else {
            lo = x;
        }
        let density = kernel(x) / (x * (1.0 - x));
        let newton = x - diff / density;
        let next = if newton > lo && newton < hi && (newton - x).abs() < 0.5 * last_step {
            newton
        } else {
            0.5 * (lo + hi)
        };
        last_step = (next - x).abs();
        x = next;
        if last_step <= 2e-16 * x || x <= lo || x >= hi {
            break;
        }
    }
    x
}

/// Complementary error function for x >= 0.
fn erfc(x: f64) -> f64 {
    let front = (-x * x).exp() / PI.sqrt();
    if x < 2.0 {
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
        front / (1..=120).rev().fold(x, |f, k| x + 0.5 * k as f64 / f)
    }
}

/// The z >= 0 with P(Z > z) = tail, for 0 < tail <= 0.5.
pub fn z_critical(tail: f64) -> f64 {
    if tail >= 0.5 {
        return 0.0;
    }
    let (mut lo, mut hi) = (0.0_f64, 40.0_f64);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if 0.5 * erfc(mid / SQRT_2) > tail {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The t >= 0 with P(T > t) = tail, for 0 < tail <= 0.5 and df >= 1.
pub fn t_critical(tail: f64, df: f64) -> f64 {
    if tail >= 0.5 {
        return 0.0;
    }
    if df > 1e4 {
        // Cornish-Fisher expansion around z (Abramowitz & Stegun 26.7.5).
        let z = z_critical(tail);
        let g1 = (z.powi(3) + z) / 4.0;
        let g2 = (5.0 * z.powi(5) + 16.0 * z.powi(3) + 3.0 * z) / 96.0;
        return z + g1 / df + g2 / (df * df);
    }
    // P(|T| > t) = I_x(df/2, 1/2) with x = df / (df + t^2). Solve for whichever
    // of x and 1 - x is not close to 1, so that the subtraction keeps its digits.
    let both = 2.0 * tail;
    if both < 0.3 {
        let x = beta_quantile(both, df / 2.0, 0.5);
        (df * (1.0 - x) / x).sqrt()
    } else {
        let y = beta_quantile(1.0 - both, 0.5, df / 2.0);
        (df * y / (1.0 - y)).sqrt()
    }
}
