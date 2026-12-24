//! Numbers as text: no floating-point noise and never -0.

/// Rounded to `digits` significant digits.
pub fn round(x: f64, digits: usize) -> f64 {
    format!("{x:.*e}", digits.saturating_sub(1)).parse().unwrap_or(x) + 0.0
}

/// Rounded to 3 decimals, as pH values are shown.
pub fn round3(x: f64) -> f64 {
    let r: f64 = format!("{x:.3}").parse().unwrap_or(x);
    r + 0.0
}

pub fn ph(x: f64) -> String {
    format!("{:.3}", round3(x))
}

fn raised(n: i32) -> String {
    let digits = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    n.to_string().chars().map(|c| c.to_digit(10).map_or('⁻', |d| digits[d as usize])).collect()
}

/// 0.0125, 25, 1.333 × 10⁻³.
pub fn number(x: f64, digits: usize) -> String {
    let r = round(x, digits);
    if r == 0.0 || (0.01..1e4).contains(&r.abs()) {
        return r.to_string();
    }
    let e = format!("{r:e}");
    match e.split_once('e') {
        Some((m, exp)) => format!("{m} × 10{}", raised(exp.parse().unwrap_or(0))),
        None => e,
    }
}

/// A calculated concentration.
pub fn molar(x: f64) -> String {
    format!("{} M", number(x, 4))
}
