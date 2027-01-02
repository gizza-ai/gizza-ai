//! Reads one value with its unit. Only the forms listed in the errors are accepted.

use gizza_ai_number_text::{read as read_number, shorten};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Signed, ToPrimitive, Zero};

/// Values are calculated as exact fractions, so a small difference is never noise.
pub type Exact = BigRational;

pub fn float(x: &Exact) -> f64 {
    x.to_f64().unwrap_or(f64::NAN)
}

/// Per field.
pub const MAX_CHARS: usize = 100;
/// In SI units. Keeps every intermediate result far inside the range of f64.
pub const LARGEST: f64 = 1e20;
pub const SMALLEST: f64 = 1e-20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quantity {
    Displacement,
    Initial,
    Final,
    Acceleration,
    Time,
}

use Quantity::*;

/// A value in SI units is the number × `times` ÷ `per`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Unit {
    pub name: &'static str,
    times: i64,
    per: i64,
    words: &'static [&'static str],
}

const fn unit(name: &'static str, times: i64, per: i64, words: &'static [&'static str]) -> Unit {
    Unit { name, times, per, words }
}

const LENGTH: &[Unit] = &[
    unit("m", 1, 1, &["m", "metre", "metres", "meter", "meters"]),
    unit("km", 1000, 1, &["km", "kilometre", "kilometres", "kilometer", "kilometers"]),
    unit("cm", 1, 100, &["cm", "centimetre", "centimetres", "centimeter", "centimeters"]),
    unit("mm", 1, 1000, &["mm", "millimetre", "millimetres", "millimeter", "millimeters"]),
    unit("ft", 3048, 10_000, &["ft", "foot", "feet"]),
    unit("mi", 1_609_344, 1000, &["mi", "mile", "miles"]),
    unit("yd", 9144, 10_000, &["yd", "yds", "yard", "yards"]),
    unit("in", 254, 10_000, &["in", "inch", "inches"]),
];

const VELOCITY: &[Unit] = &[
    unit("m/s", 1, 1, &["m/s", "mps", "m/sec", "ms-1", "m s-1", "m.s-1", "metres per second", "meters per second"]),
    unit("km/h", 1000, 3600, &["km/h", "kmh", "kph", "kmph", "km/hr", "kilometres per hour", "kilometers per hour"]),
    unit("mph", 1_609_344, 3_600_000, &["mph", "mi/h", "mi/hr", "miles per hour"]),
    unit("ft/s", 3048, 10_000, &["ft/s", "fps", "ft/sec", "feet per second"]),
    unit("km/s", 1000, 1, &["km/s", "km/sec", "kilometres per second", "kilometers per second"]),
    unit("cm/s", 1, 100, &["cm/s", "cm/sec"]),
    unit("kn", 1852, 3600, &["kn", "kt", "kts", "knot", "knots"]),
];

const ACCELERATION: &[Unit] = &[
    unit("m/s²", 1, 1, &["m/s2", "m/s/s", "m/sec2", "m/s**2", "ms-2", "m s-2", "m.s-2", "metres per second squared", "meters per second squared"]),
    unit("ft/s²", 3048, 10_000, &["ft/s2", "ft/s/s", "ft/sec2", "feet per second squared"]),
    unit("g", 980_665, 100_000, &["g"]),
    unit("cm/s²", 1, 100, &["cm/s2", "cm/s/s"]),
    unit("km/h/s", 1000, 3600, &["km/h/s"]),
    unit("mph/s", 1_609_344, 3_600_000, &["mph/s", "mi/h/s"]),
];

const TIME: &[Unit] = &[
    unit("s", 1, 1, &["s", "sec", "secs", "second", "seconds"]),
    unit("min", 60, 1, &["min", "mins", "minute", "minutes"]),
    unit("h", 3600, 1, &["h", "hr", "hrs", "hour", "hours"]),
    unit("ms", 1, 1000, &["ms", "millisecond", "milliseconds"]),
];

impl Unit {
    fn to_si(self, value: Exact) -> Exact {
        value * Exact::new(self.times.into(), self.per.into())
    }

    pub fn from_si(self, value: f64) -> f64 {
        value * self.per as f64 / self.times as f64
    }
}

impl Quantity {
    pub const ALL: [Quantity; 5] = [Displacement, Initial, Final, Acceleration, Time];

    pub fn name(self) -> &'static str {
        match self {
            Displacement => "displacement",
            Initial => "initial velocity",
            Final => "final velocity",
            Acceleration => "acceleration",
            Time => "time",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Displacement => "s",
            Initial => "u",
            Final => "v",
            Acceleration => "a",
            Time => "t",
        }
    }

    /// Names that may stand in front of the value with `:` or `=`.
    fn labels(self) -> &'static [&'static str] {
        match self {
            Displacement => &["displacement", "distance", "s", "d", "δx"],
            Initial => &["initial velocity", "initial speed", "u", "v0", "v₀", "vi"],
            Final => &["final velocity", "final speed", "v", "vf"],
            Acceleration => &["acceleration", "a"],
            Time => &["time", "t"],
        }
    }

    pub fn units(self) -> &'static [Unit] {
        match self {
            Displacement => LENGTH,
            Initial | Final => VELOCITY,
            Acceleration => ACCELERATION,
            Time => TIME,
        }
    }

    pub fn si(self) -> Unit {
        self.units()[0]
    }

    pub fn unit_named(self, name: &str) -> Option<Unit> {
        self.units().iter().copied().find(|u| u.name == name)
    }

    fn forms(self) -> String {
        let names: Vec<&str> = self.units().iter().map(|u| u.name).collect();
        let (last, first) = names.split_last().unwrap_or((&"", &[]));
        let example = match self {
            Displacement => "75 m",
            Initial | Final => "-20 m/s",
            Acceleration => "-9.81 m/s²",
            Time => "4.5 s",
        };
        format!("Write one number with a unit, such as \"{example}\", with a point for decimals and no other marks or spaces in the number. Units: {} or {last}.", first.join(", "))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Value {
    pub si: Exact,
    /// None if the number had no unit.
    pub unit: Option<Unit>,
}

/// Small letters, single spaces, `/` without spaces, plain digits for powers.
fn unit_text(text: &str) -> String {
    let mut t = String::new();
    for c in text.chars() {
        match c {
            '²' => t.push('2'),
            '¹' => t.push('1'),
            '⁻' | '−' | '–' => t.push('-'),
            '⋅' | '·' => t.push(' '),
            c => t.extend(c.to_lowercase()),
        }
    }
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    t.replace(" /", "/").replace("/ ", "/").replace(" ^", "^").replace("^ ", "^").replace("^2", "2").replace("^-", "-")
}

/// Single letters that mean something else as a capital.
fn find_unit(quantity: Quantity, written: &str) -> Option<Unit> {
    let text = unit_text(written);
    if ["M", "MM", "Mm", "mM", "MS", "Ms", "mS"].contains(&written.trim()) {
        return None;
    }
    quantity.units().iter().copied().find(|u| u.words.contains(&text.as_str()))
}

/// Without a pair of quotes around it, one mark at the end and the name of the field in front.
/// A single quote mark stays: after a number it means feet or inches.
fn tidy(text: &str, quantity: Quantity) -> &str {
    let hidden = |c: char| matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}');
    let t = text.trim_matches(|c: char| c.is_whitespace() || hidden(c));
    let pairs = [('"', '"'), ('\'', '\''), ('“', '”'), ('‘', '’'), ('`', '`')];
    let t = pairs.iter().find_map(|(open, close)| t.strip_prefix(*open)?.strip_suffix(*close)).unwrap_or(t);
    let t = t.strip_suffix(['.', ',', '?']).unwrap_or(t).trim();
    match t.split_once([':', '=']) {
        Some((label, rest)) if quantity.labels().contains(&label.trim().to_lowercase().as_str()) => rest.trim(),
        _ => t,
    }
}

/// Where the digits end, with at most one exponent: `9.81`, `.5`, `1.5e3`.
fn number_end(t: &str) -> usize {
    let digits = |t: &str| t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len());
    let mut end = digits(t);
    if let Some(decimals) = t[end..].strip_prefix('.') {
        end += 1 + digits(decimals);
    }
    let Some(power) = t[end..].strip_prefix(['e', 'E']) else { return end };
    let size = power.strip_prefix(['+', '-']).unwrap_or(power);
    if end == 0 || digits(size) == 0 { end } else { t.len() - size.len() + digits(size) }
}

/// From plain digits such as `-1234.5`.
fn exact(plain: &str) -> Option<Exact> {
    let (whole, decimals) = plain.split_once('.').unwrap_or((plain, ""));
    let digits: BigInt = format!("{whole}{decimals}").parse().ok()?;
    Some(Exact::new(digits, BigInt::from(10).pow(decimals.len() as u32)))
}

/// None if the field says that the value is not known.
pub fn value(text: &str, quantity: Quantity, notes: &mut Vec<String>) -> Result<Option<Value>, String> {
    let name = quantity.name();
    if text.chars().count() > MAX_CHARS {
        return Err(format!("The {name} is longer than {MAX_CHARS} characters. {}", quantity.forms()));
    }
    let shown = shorten(text.trim(), 40);
    let mut t = tidy(text, quantity);
    if ["", "none", "unknown", "solve"].contains(&t.to_lowercase().as_str()) {
        return Ok(None);
    }
    for about in ["about ", "approx. ", "approx ", "~", "≈"] {
        if t.get(..about.len()).is_some_and(|start| start.eq_ignore_ascii_case(about)) {
            t = t[about.len()..].trim_start();
            notes.push(format!("The {name} \"{shown}\" was used as an exact value."));
            break;
        }
    }
    let unread = |why: &str| format!("The {name} \"{shown}\" could not be read: {why} {}", quantity.forms());
    let body = t.strip_prefix(['+', '-', '−', '–', '‐', '‑']).unwrap_or(t).trim_start();
    let (number, rest) = t.split_at(t.len() - body.len() + number_end(body));
    let (mut number, rest) = (number.trim().to_string(), rest.trim());
    if number_end(body) == 0 {
        // "g" and "-g" are 1 g and -1 g.
        if quantity != Acceleration || !rest.eq_ignore_ascii_case("g") {
            return Err(unread("it has to start with a number."));
        }
        number.push('1');
    }
    let unit = find_unit(quantity, rest);
    if unit.is_none() && !rest.is_empty() {
        return Err(unread(&format!("after the number comes \"{}\", which is not one of the units.", shorten(rest, 20))));
    }
    let number = read_number(&number).ok().and_then(|n| exact(&n.plain)).ok_or_else(|| unread("the number is not complete or too long."))?;
    let size = float(&number.abs());
    if quantity == Acceleration && unit.is_none() && [32.0, 32.17, 32.174, 32.2].contains(&size) {
        return Err(format!("The acceleration \"{shown}\" has no unit, and it looks like gravity in ft/s². Write the unit too, such as \"9.81 m/s²\" or \"32.2 ft/s²\"."));
    }
    if unit.is_some_and(|u| u.name == "g") && (9.7..9.9).contains(&size) {
        return Err(format!("The acceleration \"{shown}\" means that many times gravity. Normal gravity is \"9.81 m/s²\" or \"1 g\"."));
    }
    let si = unit.unwrap_or(quantity.si()).to_si(number);
    let size = float(&si.abs());
    if !si.is_zero() && !(SMALLEST..=LARGEST).contains(&size) {
        return Err(format!("The {name} \"{shown}\" is outside the limits: 0, or from 1e-20 to 1e20 {}, positive or negative.", quantity.si().name));
    }
    if quantity == Time && si.is_negative() {
        return Err(format!("The time \"{shown}\" is negative. Time counts from the start, so enter 0 or more."));
    }
    Ok(Some(Value { si, unit }))
}
