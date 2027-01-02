//! Numbers and values as text.

use crate::read::{Quantity, Unit};
use gizza_ai_number_text::plain;

fn digits(value: f64, significant: usize) -> String {
    let size = value.abs();
    if size == 0.0 {
        return "0".into();
    }
    if !(1e-4..1e9).contains(&size) {
        let rounded: f64 = plain(value, significant).parse().unwrap_or(value);
        return format!("{rounded:e}");
    }
    // Never a zero in the place of a known digit before the point: 1234567, not 1234570.
    let whole = size.log10().floor() as i32 + 1;
    plain(value, significant.max(whole.max(0) as usize))
}

/// 6 significant digits, and whole numbers in full: `44.145`, `1234567`, `3.37e-9`.
pub fn number(value: f64) -> String {
    digits(clean(value), 6)
}

/// For limits in errors, which are often very near to the value that was entered.
pub fn precise(value: f64) -> String {
    digits(value, 13)
}

/// 12 significant digits: without the noise of the computer.
pub fn clean(value: f64) -> f64 {
    plain(value, 12).parse().unwrap_or(value)
}

/// `27.7778 m/s (100 km/h)`. The second unit is left out if it is the SI unit.
pub fn with_unit(quantity: Quantity, si: f64, second: Option<Unit>) -> String {
    let base = quantity.si();
    let text = format!("{} {}", number(si), base.name);
    match second {
        Some(u) if u != base && si != 0.0 => format!("{text} ({} {})", number(u.from_si(si)), u.name),
        _ => text,
    }
}
