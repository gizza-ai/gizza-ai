//! Numbers with 6 significant digits.
use crate::units::{ATM, AVOGADRO, CUBIC_FOOT, MMHG, PSI};

/// To 6 significant digits.
pub fn round(x: f64) -> f64 {
    format!("{x:.5e}").parse().unwrap_or(x)
}

/// 0.25, 14.6099, 1.5e-9: no floating-point noise and no zeros at the end.
pub fn number(x: f64) -> String {
    let r = round(x);
    if r == 0.0 || (1e-4..1e7).contains(&r.abs()) {
        r.to_string()
    } else {
        format!("{r:e}")
    }
}

/// Kelvin to another scale, with the decimals that 6 digits of the kelvin value have:
/// 273.15 K is 0 °C and not 5.7e-14 °C.
fn degrees(kelvin: f64, value: f64) -> String {
    if kelvin >= 1e6 {
        return number(value);
    }
    let decimals = if kelvin < 10.0 { 5 } else { 5 - kelvin.log10().floor() as usize };
    let text = format!("{value:.decimals$}");
    let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { &text };
    if text == "-0" { "0".into() } else { text.into() }
}

/// "101.325 kPa" and the same in other units.
pub fn pressure(kpa: f64) -> (String, Vec<String>) {
    let others = [(1.0 / ATM, "atm"), (0.01, "bar"), (1.0 / MMHG, "mmHg"), (1.0 / PSI, "psi"), (1000.0, "Pa")];
    (format!("{} kPa", number(kpa)), others.iter().map(|(f, u)| format!("{} {u}", number(kpa * f))).collect())
}

pub fn volume(liters: f64) -> (String, Vec<String>) {
    let others = [(1000.0, "mL"), (0.001, "m³"), (1.0 / CUBIC_FOOT, "ft³")];
    (format!("{} L", number(liters)), others.iter().map(|(f, u)| format!("{} {u}", number(liters * f))).collect())
}

pub fn temperature(kelvin: f64) -> (String, Vec<String>) {
    let celsius = degrees(kelvin, kelvin - 273.15);
    let fahrenheit = degrees(kelvin, kelvin * 1.8 - 459.67);
    (format!("{} K", number(kelvin)), vec![format!("{celsius} °C"), format!("{fahrenheit} °F")])
}

pub fn amount(moles: f64, grams: Option<f64>) -> (String, Vec<String>) {
    let mut others: Vec<String> = grams.map(|g| format!("{} g", number(g))).into_iter().collect();
    others.push(format!("{} molecules", molecules(moles)));
    (format!("{} mol", number(moles)), others)
}

/// In text, because this number is far outside the range of whole JSON numbers.
pub fn molecules(moles: f64) -> String {
    number(moles * AVOGADRO)
}
