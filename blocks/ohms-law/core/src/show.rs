//! Numbers with 6 significant digits, in a unit of convenient size.

/// To 6 significant digits, and never -0.
pub fn round(x: f64) -> f64 {
    format!("{x:.5e}").parse().unwrap_or(x) + 0.0
}

/// 0.25, 3.33333, 1.5e-9: no floating-point noise and no zeros at the end.
fn number(x: f64) -> String {
    let r = round(x);
    if r == 0.0 || (1e-4..1e6).contains(&r.abs()) {
        r.to_string()
    } else {
        format!("{r:e}")
    }
}

const SMALL: [(&str, f64); 4] = [("m", 1e3), ("µ", 1e6), ("n", 1e9), ("p", 1e12)];

/// `plain` is the smallest value that is shown without a prefix.
fn scaled(x: f64, unit: &str, plain: f64, large: &[(&str, f64)]) -> String {
    let x = round(x);
    if x == 0.0 {
        return format!("0 {unit}");
    }
    let (prefix, factor) = if let Some((p, size)) = large.iter().find(|(_, size)| x.abs() >= *size) {
        (*p, 1.0 / size)
    } else if x.abs() >= plain {
        ("", 1.0)
    } else {
        SMALL.into_iter().find(|(_, f)| round(x * f).abs() >= 1.0).unwrap_or(SMALL[3])
    };
    format!("{} {prefix}{unit}", number(x * factor))
}

/// Without MV and MA, which are refused as input.
pub fn volts(x: f64) -> String {
    scaled(x, "V", 0.1, &[("k", 1e3)])
}

pub fn amps(x: f64) -> String {
    scaled(x, "A", 1.0, &[("k", 1e3)])
}

pub fn ohms(x: f64) -> String {
    scaled(x, "Ω", 0.1, &[("G", 1e9), ("M", 1e6), ("k", 1e3)])
}

pub fn watts(x: f64) -> String {
    scaled(x, "W", 1.0, &[("G", 1e9), ("M", 1e6), ("k", 1e3)])
}
