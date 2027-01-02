//! Tails of the t and normal distributions.

fn ln_gamma(x: f64) -> f64 {
    // Lanczos approximation, g = 7, n = 9
    const C: [f64; 9] = [
        0.999_999_999_999_809_9, 676.520_368_121_885_1, -1_259.139_216_722_402_8, 771.323_428_777_653_1, -176.615_029_162_140_6,
        12.507_343_278_686_905, -0.138_571_095_265_720_12, 9.984_369_578_019_572e-6, 1.505_632_735_149_311_6e-7,
    ];
    let x = x - 1.0;
    let t = x + 7.5;
    let sum = C.iter().enumerate().skip(1).fold(C[0], |s, (i, c)| s + c / (x + i as f64));
    0.5 * (2.0 * std::f64::consts::PI).ln() + (x + 0.5) * t.ln() - t + sum.ln()
}

/// Continued fraction of the incomplete beta function (Lentz).
fn fraction(a: f64, b: f64, x: f64) -> f64 {
    let safe = |v: f64| if v.abs() < 1e-300 { 1e-300 } else { v };
    let mut c = 1.0;
    let mut d = 1.0 / safe(1.0 - (a + b) * x / (a + 1.0));
    let mut h = d;
    for m in 1..20_000 {
        let m = f64::from(m);
        let even = m * (b - m) * x / ((a + 2.0 * m - 1.0) * (a + 2.0 * m));
        d = 1.0 / safe(1.0 + even * d);
        c = safe(1.0 + even / c);
        h *= d * c;
        let odd = -(a + m) * (a + b + m) * x / ((a + 2.0 * m) * (a + 2.0 * m + 1.0));
        d = 1.0 / safe(1.0 + odd * d);
        c = safe(1.0 + odd / c);
        h *= d * c;
        if (d * c - 1.0).abs() < 1e-16 {
            break;
        }
    }
    h
}

/// Two-sided p of a correlation: both tails of Student's t with `df` degrees of freedom.
/// Takes r² and 1 - r², because the second one cannot be recovered from the first near 1.
pub fn p_of_r(r2: f64, rest: f64, df: f64) -> f64 {
    if rest <= 0.0 {
        return 0.0;
    }
    if r2 <= 0.0 {
        return 1.0;
    }
    let (a, b) = (df / 2.0, 0.5);
    // ln(1 - r²) from r² where that is the exact one
    let ln_rest = if r2 < 0.5 { (-r2).ln_1p() } else { rest.ln() };
    let front = (ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * ln_rest + b * r2.ln()).exp();
    let p = if rest < (a + 1.0) / (a + b + 2.0) { front * fraction(a, b, rest) / a } else { 1.0 - front * fraction(b, a, r2) / b };
    p.clamp(0.0, 1.0)
}

/// Both tails of the normal distribution beyond ±z: erfc(z / √2).
pub fn p_of_z(z: f64) -> f64 {
    let x = z.abs() / std::f64::consts::SQRT_2;
    let root_pi = std::f64::consts::PI.sqrt();
    if x < 2.5 {
        // erf as a series without cancellation
        let (mut term, mut sum) = (x, x);
        for n in 1..200 {
            term *= 2.0 * x * x / f64::from(2 * n + 1);
            sum += term;
            if term < sum * 1e-17 {
                break;
            }
        }
        return 1.0 - 2.0 / root_pi * (-x * x).exp() * sum;
    }
    let tail = (1..=120).rev().fold(x, |f, k| x + f64::from(k) / 2.0 / f);
    (-x * x).exp() / root_pi / tail
}

/// The z with this probability between -z and z: 1.96 for 0.95.
pub fn z_for(confidence: f64) -> f64 {
    let (mut low, mut high) = (0.0, 10.0);
    for _ in 0..100 {
        let middle = (low + high) / 2.0;
        if p_of_z(middle) > 1.0 - confidence { low = middle } else { high = middle }
    }
    (low + high) / 2.0
}
