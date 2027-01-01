//! Reads one value with its unit. What can be meant in two ways is an error.
use crate::formulas::{to_c, to_f};
use gizza_ai_number_text::{plain, read, shorten};

/// Longest text of one field, in characters.
pub const MAX_CHARS: usize = 60;
/// Air temperatures and dew points that are accepted, in °C: -130 to 140 °F.
pub const MIN_C: f64 = -90.0;
pub const MAX_C: f64 = 60.0;
/// Highest wind speed that is accepted, in km/h.
pub const MAX_KMH: f64 = 500.0;
pub const KMH_PER_MPH: f64 = 1.609344;
/// For comparing with a limit after a conversion.
pub const TINY: f64 = 1e-9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    F,
    C,
    K,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Temperature {
    pub f: f64,
    pub c: f64,
    pub scale: Scale,
    pub entered: f64,
}

impl Temperature {
    pub fn text(&self) -> String {
        let n = plain(self.entered, 12);
        match self.scale {
            Scale::F => format!("{n} °F ({} °C)", one(self.c)),
            Scale::C => format!("{n} °C ({} °F)", one(self.f)),
            Scale::K => format!("{n} K ({} °C, {} °F)", one(self.c), one(self.f)),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Wind {
    pub mph: f64,
    pub kmh: f64,
    pub text: String,
}

/// One decimal, as all results are shown.
pub fn one(value: f64) -> String {
    gizza_ai_number_text::fixed(value, 1)
}

#[derive(Clone, Copy, PartialEq)]
enum Unit {
    None,
    Temperature(Scale),
    Percent,
    /// km/h in one of it, and its name
    Speed(f64, &'static str),
}

fn unit(text: &str) -> Option<Unit> {
    let tidy: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '.')
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'º' | '˚' => '°',
            '％' => '%',
            '∕' | '⁄' => '/',
            c => c,
        })
        .collect();
    Some(match tidy.as_str() {
        "" | "°" | "deg" | "degree" | "degrees" => Unit::None,
        "f" | "°f" | "℉" | "degf" | "degreesf" | "degreef" | "fahrenheit" | "°fahrenheit" | "degfahrenheit" | "degreesfahrenheit" | "degreefahrenheit" => Unit::Temperature(Scale::F),
        "c" | "°c" | "℃" | "degc" | "degreesc" | "degreec" | "celsius" | "celcius" | "°celsius" | "degcelsius" | "degreescelsius" | "degreecelsius" | "centigrade" | "degreescentigrade" => Unit::Temperature(Scale::C),
        "k" | "kelvin" | "kelvins" => Unit::Temperature(Scale::K),
        "%" | "%rh" | "rh" | "percent" | "percentrh" | "pct" | "%relativehumidity" | "percentrelativehumidity" => Unit::Percent,
        "mph" | "mi/h" | "mi/hr" | "mile/h" | "miles/h" | "miles/hour" | "mile/hour" | "milesperhour" | "mileperhour" => Unit::Speed(KMH_PER_MPH, "mph"),
        "km/h" | "kmh" | "kph" | "kmph" | "km/hr" | "km/hour" | "kmperhour" | "kilometers/hour" | "kilometres/hour" | "kilometersperhour" | "kilometresperhour" | "kilometerperhour" | "kilometreperhour" => Unit::Speed(1.0, "km/h"),
        "m/s" | "m/sec" | "mps" | "meters/second" | "metres/second" | "meterspersecond" | "metrespersecond" | "meterpersecond" | "metrepersecond" => Unit::Speed(3.6, "m/s"),
        "kn" | "kt" | "kts" | "knot" | "knots" => Unit::Speed(1.852, "knots"),
        "ft/s" | "fps" | "feet/second" | "feetpersecond" => Unit::Speed(1.09728, "ft/s"),
        _ => return None,
    })
}

struct Value {
    number: f64,
    /// The other reading of `1,500` or `1.500`.
    other: Option<f64>,
    unit: Unit,
}

/// The number, then the unit. `example` completes "Write ...".
fn value(field: &str, text: &str, example: &str) -> Result<Value, String> {
    let shown = shorten(text, 40);
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{field}: \"{shown}\" is longer than {MAX_CHARS} characters. Write only the number and its unit, for example {example}."));
    }
    let split = text
        .char_indices()
        .find(|(_, c)| c.is_alphabetic() || matches!(c, '%' | '％' | '°' | '˚' | '℃' | '℉'))
        .map_or(text.len(), |(i, _)| i);
    let (number, rest) = text.split_at(split);
    let number = number.trim();
    let only = |why: &str| format!("{field}: \"{shown}\" {why}. Write one number, then its unit, for example {example}.");
    if number.is_empty() {
        return Err(only("does not start with a number"));
    }
    let inner = number.trim_start_matches(|c: char| !c.is_ascii_digit());
    if inner.contains(['-', '–', '—', '−', '~', '…']) || inner.contains("..") {
        return Err(only("looks like a range or a calculation. Use one value at a time"));
    }
    if rest.chars().any(|c| c.is_numeric()) || number.contains(['/', ';', '\n', '\t', '|']) {
        return Err(only("has more than one number, or a unit that is not known here"));
    }
    let n = read(number).map_err(|_| only("could not be read"))?;
    let parsed = n.to_f64().map_err(|_| only("has a number that is too large or too small"))?;
    let Some(unit) = unit(rest) else {
        let rest = shorten(rest.trim(), 30);
        let compact = rest.replace(' ', "").to_lowercase();
        let hint = match compact.as_str() {
            "m/h" | "mh" => " It can mean miles or metres per hour: write mph for miles per hour, or convert to km/h.",
            "bft" | "beaufort" => " A Beaufort number is a range of speeds: write the speed in mph, km/h, m/s or knots.",
            _ => "",
        };
        return Err(format!("{field}: \"{rest}\" in \"{shown}\" is not a unit that is known here.{hint} Write one number, then its unit, for example {example}."));
    };
    Ok(Value { number: parsed, other: n.alternative.and_then(|a| a.parse().ok()), unit })
}

/// For a number outside the limits that is fine with its comma or point read the other way.
fn separator_hint(other: Option<f64>, good: impl Fn(f64) -> bool) -> String {
    match other.filter(|v| good(*v)) {
        Some(v) => format!(" If the number is {}, write it like that, with a point.", plain(v, 12)),
        None => String::new(),
    }
}

fn wrong_field(field: &str, text: &str, unit: Unit) -> String {
    let (what, place) = match unit {
        Unit::Temperature(_) => ("a temperature", "temperature or dew_point"),
        Unit::Percent => ("a relative humidity", "humidity"),
        _ => ("a speed", "wind"),
    };
    format!("{field}: \"{}\" is {what}. Put it in {place}.", shorten(text, 40))
}

fn convert(v: f64, scale: Scale) -> Temperature {
    let (f, c) = match scale {
        Scale::F => (v, to_c(v)),
        Scale::C => (to_f(v), v),
        Scale::K => (to_f(v - 273.15), v - 273.15),
    };
    Temperature { f, c, scale, entered: v }
}

/// An air temperature or a dew point. There is no default unit.
pub fn temperature(field: &str, text: &str) -> Result<Temperature, String> {
    let v = value(field, text, if field == "dew_point" { "15 °C or 59 °F" } else { "32 °C or 90 °F" })?;
    let n = plain(v.number, 12);
    let good = |t: &Temperature| t.c >= MIN_C - TINY && t.c <= MAX_C + TINY;
    match v.unit {
        Unit::None => {
            let fits = |scale| good(&convert(v.number, scale));
            let advice = match (fits(Scale::C), fits(Scale::F)) {
                (true, true) => format!("Write {n} °C for Celsius or {n} °F for Fahrenheit."),
                (false, true) => format!("Write {n} °F if it is Fahrenheit."),
                _ if fits(Scale::K) => format!("Write {n} K if it is in kelvins."),
                _ => "It is also outside the limits of this tool, -130 to 140 °F (-90 to 60 °C).".into(),
            };
            return Err(format!("{field}: {n} has no unit. {advice}"));
        }
        Unit::Temperature(scale) => {
            let t = convert(v.number, scale);
            if good(&t) {
                return Ok(t);
            }
            let hint = separator_hint(v.other, |o| good(&convert(o, scale)));
            Err(format!("{field}: \"{}\" is outside the limits of this tool, -130 to 140 °F (-90 to 60 °C).{hint}", shorten(text, 40)))
        }
        other => Err(wrong_field(field, text, other)),
    }
}

/// Relative humidity in percent.
pub fn humidity(text: &str) -> Result<f64, String> {
    let v = value("humidity", text, "70%")?;
    let n = plain(v.number, 12);
    if !matches!(v.unit, Unit::None | Unit::Percent) {
        let mut message = wrong_field("humidity", text, v.unit);
        if matches!(v.unit, Unit::Temperature(_)) {
            message = format!("humidity: \"{}\" is a temperature. If it is the dew point, put it in dew_point and leave humidity empty.", shorten(text, 40));
        }
        return Err(message);
    }
    let good = |v: f64| (0.0..=100.0).contains(&v);
    if !good(v.number) {
        let hint = separator_hint(v.other, good);
        return Err(format!("humidity: {n} is not a relative humidity. It must be from 0 to 100 percent.{hint}"));
    }
    if v.unit == Unit::None && v.number > 0.0 && v.number <= 1.0 {
        return Err(format!("humidity: {n} can mean {n}% or {}%. Write it with the percent sign.", plain(v.number * 100.0, 12)));
    }
    Ok(v.number)
}

/// Wind speed. Only 0 needs no unit.
pub fn wind(text: &str) -> Result<Wind, String> {
    let v = value("wind", text, "15 mph or 25 km/h")?;
    let n = plain(v.number, 12);
    let (factor, name) = match v.unit {
        Unit::Speed(factor, name) => (factor, name),
        Unit::None if v.number == 0.0 => (1.0, "km/h"),
        Unit::None => {
            return Err(format!("wind: {n} has no unit. Write {n} mph, {n} km/h, {n} m/s or {n} knots."));
        }
        other => return Err(wrong_field("wind", text, other)),
    };
    if v.number < 0.0 {
        return Err(format!("wind: {n} is negative. Write the speed without a sign; the direction does not matter."));
    }
    let good = |v: f64| v * factor <= MAX_KMH + TINY;
    if !good(v.number) {
        let hint = separator_hint(v.other, good);
        return Err(format!("wind: \"{}\" is above the limit of this tool, 500 km/h (310 mph).{hint}", shorten(text, 40)));
    }
    let kmh = v.number * factor;
    let mph = if name == "mph" { v.number } else { kmh / KMH_PER_MPH };
    let text = match name {
        "mph" => format!("{n} mph ({} km/h)", one(kmh)),
        "km/h" => format!("{n} km/h ({} mph)", one(mph)),
        _ => format!("{n} {name} ({} mph, {} km/h)", one(mph), one(kmh)),
    };
    Ok(Wind { mph, kmh, text })
}
