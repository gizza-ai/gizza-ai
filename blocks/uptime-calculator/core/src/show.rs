//! Exact fractions as text. What does not fit is rounded down.
use crate::Q;
use gizza_ai_number_text::group;
use num_bigint::BigInt;
use num_traits::{One, Signed, Zero};

fn power(n: usize) -> Q {
    Q::from_integer(BigInt::from(10).pow(n as u32))
}

/// A value of 0 or more, rounded down to this many decimals and without zeros at the end.
/// The second part says whether nothing was lost.
pub fn decimal(value: &Q, decimals: usize) -> (String, bool) {
    let scaled = value * power(decimals);
    let digits = format!("{:0>1$}", scaled.to_integer().to_string(), decimals + 1);
    let (whole, fraction) = digits.split_at(digits.len() - decimals);
    let fraction = fraction.trim_end_matches('0');
    let text = if fraction.is_empty() { whole.to_string() } else { format!("{whole}.{fraction}") };
    (text, scaled.is_integer())
}

/// The decimals that show four significant digits, at most `cap`.
fn four_digits(value: &Q, cap: usize) -> usize {
    let thousand = power(3);
    let mut scaled = value.clone();
    let mut decimals = 0;
    while scaled < thousand && decimals < cap {
        scaled *= power(1);
        decimals += 1;
    }
    decimals
}

/// An availability from 0 to 1 as a percentage: exact up to 12 decimals, otherwise at
/// least 6, and enough to show how far it is from 100.
pub fn percent(up: &Q) -> (String, bool) {
    let value = up * power(2);
    let (text, exact) = decimal(&value, 12);
    if exact {
        return (text, true);
    }
    let down = power(2) - &value;
    decimal(&value, four_digits(&down, 30).max(6))
}

/// How many decimals of a number of seconds are shown.
fn places(s: &Q) -> usize {
    let (most, rounded) = if *s >= Q::one() { (6, 3) } else { (12, four_digits(s, 400)) };
    if decimal(s, most).1 { most } else { rounded }
}

fn tiny(s: &Q) -> bool {
    s.is_positive() && s * power(9) < Q::one()
}

/// Seconds: `2,592`, `0.864`.
pub fn seconds(s: &Q) -> (String, bool) {
    if tiny(s) {
        return ("under 0.000000001".into(), true);
    }
    let (text, exact) = decimal(s, places(s));
    (group(&text), exact)
}

/// The same number of seconds as in the text, for the JSON result.
pub fn number(s: &Q) -> f64 {
    decimal(s, places(s)).0.parse().unwrap_or(0.0)
}

/// `8 h 45 min 57.6 s`.
pub fn span(s: &Q) -> (String, bool) {
    if tiny(s) {
        return ("under 0.000000001 s".into(), true);
    }
    let (text, exact) = decimal(s, places(s));
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let whole: u64 = whole.parse().unwrap_or(0);
    let mut parts = Vec::new();
    for (size, n) in [("d", whole / 86400), ("h", whole / 3600 % 24), ("min", whole / 60 % 60)] {
        if n > 0 {
            parts.push(format!("{n} {size}"));
        }
    }
    let rest = whole % 60;
    if !fraction.is_empty() {
        parts.push(format!("{rest}.{fraction} s"));
    } else if rest > 0 || s.is_zero() || parts.is_empty() {
        parts.push(format!("{rest} s"));
    }
    (parts.join(" "), exact)
}
