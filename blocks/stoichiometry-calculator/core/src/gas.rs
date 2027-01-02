//! Molar volume of an ideal gas at the chosen temperature and pressure.
use crate::report::number;
use crate::scan;
use gizza_ai_number_text as text;

/// L·atm/(mol·K): the exact 8.31446261815324 J/(mol·K) divided by 101.325.
const R: f64 = 8.314_462_618_153_24 / 101.325;

pub struct Conditions {
    /// "25 °C and 1 atm", as entered
    pub text: String,
    kelvin: f64,
    pub atm: f64,
    pub liters_per_mol: f64,
}

impl Conditions {
    pub fn below_boiling(&self) -> bool {
        self.kelvin < 373.15
    }

    /// 0 °C, and 1 atm or the 1 bar that IUPAC uses since 1982.
    pub fn is_stp(&self) -> bool {
        let is = |a: f64, b: f64| (a - b).abs() < 1e-6;
        is(self.kelvin, 273.15) && (is(self.atm, 1.0) || is(self.atm * 1.01325, 1.0))
    }
}

/// The number and the unit behind it. The number is read as in the amounts, with the
/// same refusals and notes; only here it may have a sign.
fn split(field: &str, input: &str, example: &str, notes: &mut Vec<String>) -> Result<(f64, String), String> {
    let input = input.trim();
    if input.chars().count() > 100 {
        return Err(format!("{field} is longer than 100 characters. Write for example {example}."));
    }
    let unsigned = input.strip_prefix(|c| scan::MINUS.contains(&c) || c == '+').unwrap_or(input);
    let negative = unsigned.len() < input.len() && !input.starts_with('+');
    let chars: Vec<char> = unsigned.trim_start().chars().collect();
    let digit = |i: usize| chars.get(i).is_some_and(|c| c.is_ascii_digit());
    if !(digit(0) || chars.first() == Some(&'.') && digit(1)) {
        return Err(format!("{field} \"{}\" could not be read. Write a number and a unit, for example {example}.", text::shorten(input, 40)));
    }
    let mut read = Vec::new();
    let (value, end) = scan::number(&chars, 0, &mut read).map_err(|e| format!("{field}: {e}"))?;
    notes.extend(read.iter().map(|n| format!("{field}: {n}")));
    let unit: String = chars[end..].iter().collect();
    Ok((if negative { -value } else { value }, unit.trim().into()))
}

pub fn conditions(temperature: &str, pressure: &str, notes: &mut Vec<String>) -> Result<Conditions, String> {
    let (temperature, pressure) = (or(temperature, "0 °C"), or(pressure, "1 atm"));
    let (t, unit) = split("gas_temperature", temperature, "25 °C", notes)?;
    let (kelvin, t_unit) = match unit.as_str() {
        "°C" | "C" | "ºC" | "℃" | "° C" | "deg C" | "degC" | "degrees C" | "Celsius" | "celsius" => (t + 273.15, "°C"),
        "K" | "Kelvin" | "kelvin" => (t, "K"),
        "°F" | "F" | "ºF" | "℉" | "° F" | "deg F" | "degF" | "degrees F" | "Fahrenheit" | "fahrenheit" => ((t - 32.0) / 1.8 + 273.15, "°F"),
        "" => return Err(format!("gas_temperature \"{}\" has no unit. Write {t} °C, {t} K or {t} °F.", text::shorten(temperature, 40))),
        _ => return Err(format!("gas_temperature \"{}\" has an unknown unit. Use °C, K or °F, for example 25 °C.", text::shorten(temperature, 40))),
    };
    if !(kelvin >= 1.0 && kelvin <= 10_000.0) {
        return Err(format!("gas_temperature must be from 1 K (-272.15 °C) to 10000 K; {} {t_unit} is outside that.", number(t)));
    }
    let (p, unit) = split("gas_pressure", pressure, "1 atm", notes)?;
    let lower = unit.to_ascii_lowercase();
    // Capitals do not matter, except where they tell milli from mega.
    if lower == "mpa" && unit != "MPa" || lower == "mbar" && !unit.starts_with('m') {
        return Err(format!("gas_pressure unit \"{unit}\" is unclear: m is milli and M is mega. Write MPa for megapascal, mbar for millibar, or use kPa."));
    }
    let (pascal, p_unit) = match lower.as_str() {
        "atm" | "atmosphere" | "atmospheres" => (101_325.0, "atm"),
        "bar" => (1e5, "bar"),
        "mbar" => (100.0, "mbar"),
        "hpa" => (100.0, "hPa"),
        "kpa" => (1e3, "kPa"),
        "mpa" => (1e6, "MPa"),
        "pa" => (1.0, "Pa"),
        "torr" => (101_325.0 / 760.0, "torr"),
        "mmhg" | "mm hg" => (101_325.0 / 760.0, "mmHg"),
        "psi" | "psia" => (6_894.757_293_168, "psi"),
        "" => return Err(format!("gas_pressure \"{}\" has no unit. Write for example 1 atm, 1 bar, 101.325 kPa or 750 torr.", text::shorten(pressure, 40))),
        _ => return Err(format!("gas_pressure \"{}\" has an unknown unit. Use atm, bar, mbar, hPa, kPa, MPa, Pa, torr, mmHg or psi (absolute, not gauge).", text::shorten(pressure, 40))),
    };
    let atm = p * pascal / 101_325.0;
    if !(atm >= 1e-6 && atm <= 1000.0) {
        return Err(format!("gas_pressure must be from 0.000001 to 1000 atm; {} {p_unit} is outside that.", number(p)));
    }
    Ok(Conditions {
        text: format!("{} {t_unit} and {} {p_unit}", number(t), number(p)),
        kelvin,
        atm,
        liters_per_mol: R * kelvin / atm,
    })
}

fn or<'a>(text: &'a str, default: &'a str) -> &'a str {
    if text.trim().is_empty() { default } else { text }
}
