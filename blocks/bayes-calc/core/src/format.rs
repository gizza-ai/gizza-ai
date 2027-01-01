//! Numbers as text. Only shown values are rounded.
use crate::parse::Prob;

fn trim_zeros(s: String) -> String {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

/// Decimals needed for `sig` significant digits of x > 0.
fn decimals(x: f64, sig: i32) -> i32 {
    sig - 1 - x.log10().floor() as i32
}

/// Rounds by the smaller side, so that 99.9777% does not become 100%.
fn percent(v: Prob, sig: i32) -> String {
    if v.p == 0.0 || v.q == 0.0 {
        return if v.p == 0.0 { "0%" } else { "100%" }.into();
    }
    let d = decimals(v.p.min(v.q) * 100.0, sig);
    if d > 14 {
        return if v.p < v.q { format!("{:.2e}%", v.p * 100.0) } else { "more than 99.9999999999%".into() };
    }
    let d = d.max(0) as usize;
    let text = format!("{:.d$}", if v.p < v.q { v.p * 100.0 } else { 100.0 - v.q * 100.0 });
    format!("{}%", trim_zeros(text))
}

pub fn result_percent(v: Prob) -> String {
    percent(v, 4)
}

pub fn input_percent(v: Prob) -> String {
    percent(v, 6)
}

/// "about 1 in 13", for probabilities below a half.
pub fn one_in(v: Prob) -> String {
    let n = 1.0 / v.p;
    if v.p == 0.0 || v.p >= 0.5 || n >= 1e15 {
        String::new()
    } else if n < 9.95 {
        format!(" (about 1 in {})", trim_zeros(format!("{n:.1}")))
    } else {
        // Four digits, like the percentage next to it.
        let unit = 10f64.powi((-decimals(n, 4)).max(0));
        format!(" (about 1 in {})", count((n / unit).round() * unit))
    }
}

/// A whole number with thousands separators.
pub fn count(n: f64) -> String {
    let s = format!("{n:.0}");
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Four significant digits, for ratios and odds.
pub fn ratio(x: f64) -> String {
    if x == 0.0 {
        return "0".into();
    }
    if !(1e-6..1e12).contains(&x) {
        return format!("{x:.3e}");
    }
    trim_zeros(format!("{x:.*}", decimals(x, 4).max(0) as usize))
}

/// Twelve significant digits: enough for any use, and without 0.30000000000000004.
pub fn tidy_float(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    format!("{x:.11e}").parse().unwrap_or(x)
}
