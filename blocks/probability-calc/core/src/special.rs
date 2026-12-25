//! Densities and tail areas, each tail with full relative precision.
//!
//! The densities use Loader's saddle-point form ("Fast and Accurate Computation
//! of Binomial Probabilities", 2000), as R does, because differences of
//! log-gammas lose digits for large arguments. The tails are the regularized
//! incomplete beta and gamma functions: no normal approximation anywhere.

use std::f64::consts::{PI, SQRT_2};

/// ln n! minus Stirling's main terms: ln n! - ln(sqrt(2 pi n) (n/e)^n).
fn stirling_error(n: f64) -> f64 {
    // Step up to where the series is exact to the last digit.
    let (mut n, mut sum) = (n, 0.0);
    while n < 16.0 {
        sum += (n + 0.5) * (1.0 / n).ln_1p() - 1.0;
        n += 1.0;
    }
    let i = 1.0 / (n * n);
    sum + (1.0 / 12.0 - i * (1.0 / 360.0 - i * (1.0 / 1260.0 - i * (1.0 / 1680.0 - i / 1188.0)))) / n
}

/// Deviance part: x ln(x/m) + m - x, without cancellation when x is near m.
/// `d` is x - m, which some callers know more precisely than the subtraction.
fn deviance(x: f64, m: f64, d: f64) -> f64 {
    if d.abs() < 0.1 * (x + m) {
        let v = d / (x + m);
        let mut s = d * v;
        let mut ej = 2.0 * x * v;
        for j in 1..1000 {
            ej *= v * v;
            let next = s + ej / (2 * j + 1) as f64;
            if next == s {
                break;
            }
            s = next;
        }
        return s;
    }
    x * (x / m).ln() - d
}

/// e^-m m^x / Γ(x + 1) for real x >= 0 and m >= 0.
pub fn poisson_density(x: f64, m: f64) -> f64 {
    if m == 0.0 {
        return if x == 0.0 { 1.0 } else { 0.0 };
    }
    if x == 0.0 {
        return (-m).exp();
    }
    (-stirling_error(x) - deviance(x, m, x - m)).exp() / (2.0 * PI * x).sqrt()
}

/// Γ(x+y+1) / (Γ(x+1) Γ(y+1)) p^x q^y for real x, y >= 0, with q = 1 - p:
/// the probability of x successes and y failures.
pub fn binomial_density(x: f64, y: f64, p: f64, q: f64) -> f64 {
    let n = x + y;
    if p == 0.0 {
        return if x == 0.0 { 1.0 } else { 0.0 };
    }
    if q == 0.0 {
        return if y == 0.0 { 1.0 } else { 0.0 };
    }
    // n ln(1 - p), from whichever of p and q is not close to 1.
    let power = |other: f64, own: f64| (n * if other < 0.5 { (-other).ln_1p() } else { own.ln() }).exp();
    if x == 0.0 {
        return power(p, q);
    }
    if y == 0.0 {
        return power(q, p);
    }
    let d = x * q - y * p;
    let e = stirling_error(n) - stirling_error(x) - stirling_error(y) - deviance(x, n * p, d) - deviance(y, n * q, -d);
    e.exp() / (2.0 * PI * x * (y / n)).sqrt()
}

/// Lower and upper regularized incomplete gamma function, P(a, x) and Q(a, x).
pub fn gamma_tails(a: f64, x: f64) -> (f64, f64) {
    if x <= 0.0 {
        return (0.0, 1.0);
    }
    let front = poisson_density(a, x);
    if x < a + 1.0 {
        let (mut term, mut sum, mut n) = (1.0, 1.0, a);
        while term > sum * 1e-17 {
            n += 1.0;
            term *= x / n;
            sum += term;
        }
        let p = (front * sum).min(1.0);
        (p, 1.0 - p)
    } else {
        // Continued fraction (modified Lentz); needs about sqrt(a) terms.
        let mut b = x + 1.0 - a;
        let mut c = f64::INFINITY;
        let mut d = 1.0 / b;
        let mut h = d;
        for i in 1..=(1000 + 20 * a.sqrt() as usize) {
            let i = i as f64;
            let an = -i * (i - a);
            b += 2.0;
            d = 1.0 / guard(an * d + b);
            c = guard(b + an / c);
            let step = d * c;
            h *= step;
            if (step - 1.0).abs() < 1e-16 {
                break;
            }
        }
        let q = (front * a * h).min(1.0);
        (1.0 - q, q)
    }
}

fn guard(v: f64) -> f64 {
    if v.abs() < 1e-300 {
        1e-300
    } else {
        v
    }
}

/// I_x(a, b) and 1 - I_x(a, b). `y` is 1 - x, passed in because subtracting
/// would lose its digits when x is close to 1.
pub fn beta_tails(a: f64, b: f64, x: f64, y: f64) -> (f64, f64) {
    if x <= 0.0 {
        return (0.0, 1.0);
    }
    if y <= 0.0 {
        return (1.0, 0.0);
    }
    // x^a y^b / B(a, b)
    let front = a * (b / (a + b)) * binomial_density(a, b, x, y);
    if a * y >= b * x {
        let p = (front * beta_fraction(a, b, x, y)).min(1.0);
        (p, 1.0 - p)
    } else {
        let q = (front * beta_fraction(b, a, y, x)).min(1.0);
        (1.0 - q, q)
    }
}

/// Continued fraction for I_x(a, b), for x up to the mean a / (a + b)
/// (Didonato & Morris 1992, equation 9: all its terms are positive).
fn beta_fraction(a: f64, b: f64, x: f64, y: f64) -> f64 {
    let lambda = a * y - b * x;
    // The fraction is 1 / (beta_0 + alpha_1 / (beta_1 + ...)).
    let mut c = f64::INFINITY;
    let mut d = 1.0 / guard(a / (a + 1.0) * (lambda + 1.0));
    let mut h = d;
    for m in 1..=(1000 + 20 * a.max(b).sqrt() as usize) {
        let m = m as f64;
        let s = a + 2.0 * m;
        let k = m * (b - m) / (s - 1.0);
        let alpha = (a + m - 1.0) * (a + b + m - 1.0) / (s - 1.0) * k * x * x;
        let beta = m + k * x + (a + m) / (s + 1.0) * (lambda + 1.0 + m * (1.0 + y));
        d = 1.0 / guard(beta + alpha * d);
        c = guard(beta + alpha / c);
        let step = d * c;
        h *= step;
        if (step - 1.0).abs() < 1e-16 {
            break;
        }
    }
    h
}

/// Φ(z) and 1 - Φ(z).
pub fn normal_tails(z: f64) -> (f64, f64) {
    let u = z.abs() / SQRT_2;
    let front = normal_density(z);
    let (mut near, mut far) = (0.5, 0.5);
    if u < 2.0 {
        // Φ(z) - 1/2 = φ(z) (z + z^3/3 + z^5/(3*5) + ...)
        let (mut term, mut sum, mut k) = (z.abs(), z.abs(), 1.0);
        while term > sum * 1e-17 {
            k += 2.0;
            term *= z * z / k;
            sum += term;
        }
        near += front * sum;
        far -= front * sum;
    } else {
        // Laplace's continued fraction for the tail, from the far end.
        let z = z.abs();
        far = front / (1..=150).rev().fold(z, |f, k| z + k as f64 / f);
        near = 1.0 - far;
    }
    if z < 0.0 {
        (far, near)
    } else {
        (near, far)
    }
}

pub fn normal_density(z: f64) -> f64 {
    // Split z so that the square in the exponent keeps its last digits.
    let z = z.abs();
    if z > 40.0 {
        return 0.0;
    }
    let head = (z * 16.0).trunc() / 16.0;
    let rest = (z - head) * (z + head);
    (-head * head / 2.0).exp() * (-rest / 2.0).exp() / (2.0 * PI).sqrt()
}

pub fn t_density(t: f64, df: f64) -> f64 {
    let r = t * t / df;
    let front = (stirling_error((df + 1.0) / 2.0) - stirling_error(df / 2.0) - deviance(df / 2.0, (df + 1.0) / 2.0, -0.5)).exp();
    let log = r.ln_1p() / 2.0;
    front * (-df * log).exp() / (2.0 * PI).sqrt() * (-log).exp()
}

pub fn chi_square_density(x: f64, df: f64) -> f64 {
    let a = df / 2.0;
    if x < 0.0 {
        0.0
    } else if x == 0.0 {
        at_zero(df)
    } else if a < 1.0 {
        poisson_density(a, x / 2.0) * a / x
    } else {
        poisson_density(a - 1.0, x / 2.0) / 2.0
    }
}

pub fn f_density(x: f64, m: f64, n: f64) -> f64 {
    if x < 0.0 {
        return 0.0;
    }
    if x == 0.0 {
        return if m == 2.0 { 1.0 } else { at_zero(m) };
    }
    let (p, q) = (m * x / (n + m * x), n / (n + m * x));
    if m >= 2.0 {
        m * q / 2.0 * binomial_density((m - 2.0) / 2.0, n / 2.0, p, q)
    } else {
        m * m * (q / p) / (2.0 * (m + n)) * binomial_density(m / 2.0, n / 2.0, p, q)
    }
}

/// Density at 0 of a chi-square variable; for F only the 0 and ∞ apply.
fn at_zero(df: f64) -> f64 {
    if df < 2.0 {
        f64::INFINITY
    } else if df == 2.0 {
        0.5
    } else {
        0.0
    }
}
