//! Exact decimal amounts: whole numbers of 10^-17.
use gizza_ai_number_text::group;

/// Digits before and after the decimal mark that are read.
pub const MAX_WHOLE: usize = 10;
pub const MAX_DECIMALS: usize = 17;

pub type Fixed = i128;
pub const ONE: Fixed = 10i128.pow(MAX_DECIMALS as u32);
pub const DAY: i128 = 86_400;

/// From `12.5`: digits with at most one point. `None` if it has too many of them.
///
/// The largest sum the tool can make is 500 lines of 10^10 years of 366 days of 86,400 seconds
/// and 10^10 weeks, days and so on, in 10^-17: about 2e37, and `i128` goes to 1.7e38.
pub fn parse(plain: &str) -> Option<Fixed> {
    let (whole, fraction) = plain.split_once('.').unwrap_or((plain, ""));
    let whole = whole.trim_start_matches('0');
    let fraction = fraction.trim_end_matches('0');
    if whole.len() > MAX_WHOLE || fraction.len() > MAX_DECIMALS {
        return None;
    }
    let whole: Fixed = if whole.is_empty() { 0 } else { whole.parse().ok()? };
    let fraction: Fixed = if fraction.is_empty() { 0 } else { format!("{fraction:0<MAX_DECIMALS$}").parse().ok()? };
    Some(whole * ONE + fraction)
}

/// `-1234.5`, exact and without zeros at the end.
pub fn show(value: Fixed) -> String {
    let sign = if value < 0 { "-" } else { "" };
    let (whole, fraction) = (value.unsigned_abs() / ONE.unsigned_abs(), value.unsigned_abs() % ONE.unsigned_abs());
    let fraction = format!("{fraction:0>MAX_DECIMALS$}");
    let fraction = fraction.trim_end_matches('0');
    if fraction.is_empty() { format!("{sign}{whole}") } else { format!("{sign}{whole}.{fraction}") }
}

/// `-1,234.5`
pub fn grouped(value: Fixed) -> String {
    group(&show(value))
}

pub fn float(value: Fixed) -> f64 {
    show(value).parse().unwrap_or(f64::NAN)
}
