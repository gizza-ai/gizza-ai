//! Results with 6 significant digits, entered values as entered.
use crate::parse::Unit;
use crate::{after, SMALLEST};

/// To 6 significant digits.
pub fn round(x: f64) -> f64 {
    format!("{x:.5e}").parse().unwrap_or(x)
}

fn plain(x: f64, limit: f64) -> String {
    if x == 0.0 || (1e-4..limit).contains(&x) {
        x.to_string()
    } else {
        format!("{x:e}")
    }
}

/// 0.25, 14.6099, 1.5e-9: no floating-point noise and no zeros at the end.
pub fn number(x: f64) -> String {
    plain(round(x), 1e6)
}

/// Up to 12 digits, for values that were typed.
pub fn entered(x: f64) -> String {
    plain(format!("{x:.11e}").parse().unwrap_or(x), 1e12)
}

/// "25%", "5 mg"
pub fn with_unit(value: f64, label: &str) -> String {
    let space = if label.is_empty() || label == "%" { "" } else { " " };
    format!("{}{space}{label}", entered(value))
}

pub fn percent(p: f64) -> String {
    format!("{}%", number(p))
}

/// Percent that is 100 only if nothing is missing.
pub fn near_whole(p: f64, whole: bool) -> String {
    if !whole && round(p) >= 100.0 {
        "just under 100%".into()
    } else {
        percent(p)
    }
}

/// What remains after x half-lives.
pub fn share(x: f64) -> String {
    let p = after(100.0, x);
    if p < SMALLEST {
        format!("less than {SMALLEST:e}%")
    } else {
        near_whole(p, x == 0.0)
    }
}

/// "1 day", "2.5 days", or the number alone.
pub fn time(value: f64, unit: Option<&Unit>) -> String {
    let n = number(value);
    match unit {
        Some(u) => format!("{n} {}", if n == "1" { u.singular } else { u.plural }),
        None => n,
    }
}

/// Adds a unit of a better size: "0.0005 years (4.38291 h)".
pub fn time_with_usual(value: f64, unit: Option<&Unit>) -> String {
    let text = time(value, unit);
    let Some(u) = unit.filter(|_| value > 0.0 && !(0.1..1000.0).contains(&value)) else { return text };
    let seconds = value * u.seconds;
    // Many years stay years.
    let keep = u.plural.ends_with("years") && value >= 1000.0;
    match Unit::usual(seconds).filter(|better| better.plural != u.plural && !keep) {
        Some(better) => format!("{text} ({})", time(seconds / better.seconds, Some(better))),
        None => text,
    }
}
