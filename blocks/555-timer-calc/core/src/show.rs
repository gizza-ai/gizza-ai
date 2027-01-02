//! Values for people: engineering prefixes and at most six significant digits.
use gizza_ai_number_text::{fixed, group, plain};

/// Digits of a calculated value, in the text and in the JSON fields.
pub const DIGITS: usize = 6;
/// Digits of a value that was entered, so that nothing of it is lost.
pub const ECHO: usize = 12;

/// The same rounding for the JSON fields, without floating-point noise.
pub fn round(value: f64, digits: usize) -> f64 {
    plain(value, digits).parse().unwrap_or(value)
}

/// The largest unit that keeps the number at 1 or more. Units from small to large.
fn scaled(value: f64, digits: usize, units: &[(f64, &str)]) -> String {
    // Round first: 999.9999 Hz is 1 kHz and not 1000 Hz.
    let value = round(value, digits);
    let (size, unit) = units.iter().rev().find(|(size, _)| value >= *size * (1.0 - 1e-12)).unwrap_or(&units[0]);
    format!("{} {unit}", group(&plain(value / size, digits)))
}

pub fn ohms(value: f64, digits: usize) -> String {
    scaled(value, digits, &[(1.0, "Ω"), (1e3, "kΩ"), (1e6, "MΩ")])
}

pub fn farads(value: f64) -> String {
    scaled(value, ECHO, &[(1e-12, "pF"), (1e-9, "nF"), (1e-6, "µF")])
}

/// In two units, because a factor of 1000 between nF and µF is the usual mistake.
pub fn farads_twice(value: f64) -> String {
    let (size, unit) = if value < 1e-9 * (1.0 - 1e-12) {
        (1e-9, "nF")
    } else if value < 1e-6 * (1.0 - 1e-12) {
        (1e-6, "µF")
    } else {
        (1e-9, "nF")
    };
    format!("{} ({} {unit})", farads(value), group(&plain(value / size, ECHO)))
}

pub fn hertz(value: f64) -> String {
    scaled(value, DIGITS, &[(1e-6, "µHz"), (1e-3, "mHz"), (1.0, "Hz"), (1e3, "kHz"), (1e6, "MHz"), (1e9, "GHz")])
}

pub fn seconds(value: f64) -> String {
    let text = scaled(value, DIGITS, &[(1e-12, "ps"), (1e-9, "ns"), (1e-6, "µs"), (1e-3, "ms"), (1.0, "s")]);
    match value {
        v if v >= 86400.0 => format!("{text} ({} days)", group(&plain(v / 86400.0, 4))),
        v if v >= 3600.0 => format!("{text} ({} h)", plain(v / 3600.0, 4)),
        v if v >= 60.0 => format!("{text} ({} min)", plain(v / 60.0, 4)),
        _ => text,
    }
}

pub fn amps(value: f64) -> String {
    scaled(value, 3, &[(1e-6, "µA"), (1e-3, "mA"), (1.0, "A")])
}

/// `limit` is 50 for a duty cycle that is always above 50%.
pub fn percent(value: f64, limit: f64) -> String {
    let rounded = round(value, DIGITS);
    if rounded <= limit {
        format!("just above {}%", plain(limit, 3))
    } else if rounded >= 100.0 {
        "just below 100%".into()
    } else {
        format!("{}%", plain(rounded, DIGITS))
    }
}

/// How far a value is off, such as `+1.25%`.
pub fn change(percent: f64) -> String {
    match percent {
        p if p.abs() < 1e-7 => "exact".into(),
        p if p.abs() < 0.005 => "off by less than 0.01%".into(),
        p => format!("{}{}%", if p > 0.0 { "+" } else { "" }, fixed(p, 2)),
    }
}
