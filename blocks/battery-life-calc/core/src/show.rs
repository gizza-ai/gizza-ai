//! Writes values for people, with 6 significant digits.
use crate::read::YEAR_HOURS;
use gizza_ai_number_text::{fixed, group, plain};

pub const DIGITS: usize = 6;

pub fn sig(value: f64) -> String {
    group(&plain(value, DIGITS))
}

/// The value that the text shows, for the JSON fields.
pub fn round(value: f64) -> f64 {
    plain(value, DIGITS).parse().unwrap_or(value)
}

/// The unit is chosen after rounding, so that 999.9999 mA is 1 A.
fn scaled(value: f64, units: &[(f64, f64, &str)]) -> String {
    let v = round(value);
    let (_, factor, unit) = units.iter().find(|u| v >= u.0).or(units.last()).copied().unwrap_or((0.0, 1.0, ""));
    format!("{} {unit}", sig(v * factor))
}

pub fn current(amps: f64) -> String {
    scaled(amps, &[(1.0, 1.0, "A"), (1e-4, 1e3, "mA"), (0.0, 1e6, "µA")])
}

pub fn power(watts: f64) -> String {
    scaled(watts, &[(1e4, 1e-3, "kW"), (1.0, 1.0, "W"), (1e-4, 1e3, "mW"), (0.0, 1e6, "µW")])
}

pub fn energy(wh: f64) -> String {
    scaled(wh, &[(1e4, 1e-3, "kWh"), (1.0, 1.0, "Wh"), (0.0, 1e3, "mWh")])
}

pub fn charge(ah: f64, milli: bool) -> String {
    if milli { format!("{} mAh", sig(ah * 1e3)) } else { format!("{} Ah", sig(ah)) }
}

/// `2,000 mAh (2 Ah)`, for a result.
pub fn both_charges(ah: f64) -> String {
    let milli = round(ah) < 10.0;
    format!("{} ({})", charge(ah, milli), charge(ah, !milli))
}

/// At most two decimals: `1 day`, `1.67 days`.
fn count(value: f64, unit: &str) -> String {
    let text = fixed(value, 2);
    let text = group(text.trim_end_matches('0').trim_end_matches('.'));
    let s = if text == "1" { "" } else { "s" };
    format!("{text} {unit}{s}")
}

/// `8.5 h (8 h 30 min)`, `11,250 h (468.75 days, 1.28 years)`.
pub fn time(hours: f64) -> String {
    let h = sig(hours);
    let minutes = (hours * 60.0).round();
    let other = if hours * 60.0 < 1.0 {
        format!("{} s", sig(hours * 3600.0))
    } else if minutes < 60.0 {
        format!("{} min", sig(hours * 60.0))
    } else if minutes < 1440.0 {
        let (whole, rest) = ((minutes / 60.0).floor(), minutes % 60.0);
        if rest == 0.0 {
            return format!("{h} h");
        }
        format!("{whole} h {rest} min")
    } else if hours < YEAR_HOURS {
        count(hours / 24.0, "day")
    } else {
        format!("{}, {}", count(hours / 24.0, "day"), count(hours / YEAR_HOURS, "year"))
    };
    format!("{h} h ({other})")
}
