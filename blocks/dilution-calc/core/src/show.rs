//! Numbers with 6 significant digits, in a unit of convenient size.
use crate::parse::{with_unit, Concentration, Kind, MASS};

/// To 6 significant digits.
pub fn round(x: f64) -> f64 {
    format!("{x:.5e}").parse().unwrap_or(x)
}

/// 0.25, 14.6099, 1.5e-9: no floating-point noise and no zeros at the end.
pub fn number(x: f64) -> String {
    let r = round(x);
    if r == 0.0 || (1e-4..1e6).contains(&r.abs()) {
        r.to_string()
    } else {
        format!("{r:e}")
    }
}

/// "250 mM". `whole` is the smallest value that keeps the unit without a prefix.
fn prefixed(x: f64, unit: &str, whole: f64) -> String {
    let x = round(x);
    if x >= whole {
        return format!("{} {unit}", number(x));
    }
    let prefixes = [("m", 1e3), ("µ", 1e6), ("n", 1e9), ("p", 1e12)];
    let (prefix, factor) = prefixes.into_iter().find(|(_, f)| round(x * f) >= 1.0).unwrap_or(prefixes[3]);
    format!("{} {prefix}{unit}", number(x * factor))
}

/// The value is in L.
pub fn volume(liters: f64) -> String {
    prefixed(liters, "L", 1.0)
}

/// A calculated concentration: `factor` times the one that was entered.
pub fn concentration(entered: &Concentration, factor: f64) -> String {
    let value = entered.q.typed() * factor;
    let label = &entered.q.label;
    if entered.kind == Kind::Molar {
        // 0.375 M is more usual than 375 mM.
        return prefixed(entered.q.base() * factor, "M", 0.1);
    }
    // 0.005 mg/mL is 5 µg/mL.
    let mass = label.split_once('/').and_then(|(top, bottom)| MASS.iter().find(|(n, _)| *n == top).map(|(_, e)| (*e, bottom)));
    if let Some((exponent, bottom)) = mass.filter(|_| !(0.1..1e4).contains(&value)) {
        let grams = value * 10f64.powi(exponent);
        for (unit, scale) in [("g", 1.0), ("mg", 1e3), ("µg", 1e6), ("ng", 1e9), ("pg", 1e12)] {
            if round(grams * scale) >= 1.0 {
                return format!("{} {unit}/{bottom}", number(grams * scale));
            }
        }
    }
    with_unit(value, label)
}
