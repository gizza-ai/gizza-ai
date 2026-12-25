//! Reads the fields. Text with two plausible readings is an error that says what to
//! write, or is read the usual way with a note.
use crate::{plain, Length, Sex, Units, Weight};

/// Per field.
pub const MAX_CHARS: usize = 100;
const CM_PER_INCH: f64 = 2.54;

/// What a field may be. For lengths the limits are in cm, and a height in inches or feet
/// is never a height in cm, so numbers in the wrong unit are noticed.
#[derive(Debug)]
pub struct Range {
    pub name: &'static str,
    pub min: f64,
    pub max: f64,
}

pub const HEIGHT: Range = Range { name: "height", min: 120.0, max: 230.0 };
pub const NECK: Range = Range { name: "neck", min: 24.0, max: 70.0 };
pub const WAIST: Range = Range { name: "waist", min: 45.0, max: 200.0 };
pub const HIP: Range = Range { name: "hip", min: 60.0, max: 220.0 };
/// In kg.
pub const WEIGHT: Range = Range { name: "weight", min: 30.0, max: 350.0 };
const KG_PER_LB: f64 = 0.453_592_37;

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", s.get(..end).unwrap_or_default()),
        None => s.to_string(),
    }
}

pub fn sex(input: &str) -> Result<Sex, String> {
    match input.trim().to_lowercase().as_str() {
        "male" | "m" | "man" | "men" => Ok(Sex::Male),
        "female" | "f" | "woman" | "women" => Ok(Sex::Female),
        "" => Err("Missing: sex. Use male or female, because the two equations differ.".into()),
        other => Err(format!("sex: \"{}\" is not possible. Use male or female; the method has only these two equations.", shorten(other))),
    }
}

pub fn units(input: &str) -> Result<Units, String> {
    match input.trim().to_lowercase().as_str() {
        "" | "metric" => Ok(Units::Metric),
        "imperial" => Ok(Units::Imperial),
        other => Err(format!("units: \"{}\" is not possible. Use metric (cm and kg) or imperial (inches and lb).", shorten(other))),
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Unit {
    Cm,
    M,
    In,
    Ft,
    Kg,
    Lb,
}

impl Unit {
    fn name(self) -> &'static str {
        ["cm", "m", "in", "ft", "kg", "lb"][self as usize]
    }

    fn long_name(self) -> &'static str {
        ["centimeters", "meters", "inches", "feet", "kilograms", "pounds"][self as usize]
    }

    fn is_length(self) -> bool {
        !matches!(self, Unit::Kg | Unit::Lb)
    }

    fn imperial(self) -> bool {
        matches!(self, Unit::In | Unit::Ft | Unit::Lb)
    }

    /// In cm or kg.
    fn size(self) -> f64 {
        [1.0, 100.0, CM_PER_INCH, 12.0 * CM_PER_INCH, 1.0, KG_PER_LB][self as usize]
    }

    fn parse(word: &str) -> Option<Unit> {
        Some(match word {
            "cm" | "cms" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => Unit::Cm,
            "m" | "meter" | "meters" | "metre" | "metres" => Unit::M,
            "in" | "ins" | "inch" | "inches" => Unit::In,
            "ft" | "foot" | "feet" => Unit::Ft,
            "kg" | "kgs" | "kilo" | "kilos" | "kilogram" | "kilograms" => Unit::Kg,
            "lb" | "lbs" | "pound" | "pounds" => Unit::Lb,
            _ => return None,
        })
    }
}

/// A number with the word after it.
struct Quantity {
    value: f64,
    whole: bool,
    /// Digits as entered, for messages.
    text: String,
    unit: Option<Unit>,
}

/// Digits with at most one decimal point.
fn number(s: &str) -> Option<f64> {
    let valid = s.starts_with(|c: char| c.is_ascii_digit()) && s.chars().all(|c| c.is_ascii_digit() || c == '.');
    s.parse().ok().filter(|_| valid)
}

/// Such as 3/8. Not 151/2, which is 15 1/2 without its space.
fn fraction(s: &str) -> Option<f64> {
    let (a, b) = s.split_once('/')?;
    let part = |s: &str| s.parse::<u8>().ok().filter(|_| s.chars().all(|c| c.is_ascii_digit()));
    let (a, b) = (part(a)?, part(b)?);
    (a > 0 && a < b && b <= 64).then(|| f64::from(a) / f64::from(b))
}

fn quantities(field: &Range, input: &str, notes: &mut Vec<String>) -> Result<Vec<Quantity>, String> {
    let name = field.name;
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name} is too long: at most {MAX_CHARS} characters."));
    }
    let shown = shorten(input.trim());
    let example = if name == "weight" { "80 kg or 176 lb" } else if name == "height" { "180 cm, 1.80 m or 5 ft 11 in" } else { "38 cm or 15 1/2 in" };
    let unclear = || format!("{name}: \"{shown}\" is not clear. Write one measurement, such as {example}.");

    let mut text = String::new();
    let mut chars = input.trim().chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' | '’' | '′' if chars.peek() == Some(&c) => {
                chars.next();
                text.push_str(" in ");
            }
            '"' | '”' | '“' | '″' => text.push_str(" in "),
            '\'' | '’' | '‘' | '′' => text.push_str(" ft "),
            '½' => text.push_str(" 1/2"),
            '¼' => text.push_str(" 1/4"),
            '¾' => text.push_str(" 3/4"),
            '⅛' => text.push_str(" 1/8"),
            '⅜' => text.push_str(" 3/8"),
            '⅝' => text.push_str(" 5/8"),
            '⅞' => text.push_str(" 7/8"),
            '⁄' => text.push('/'),
            _ => text.extend(c.to_lowercase()),
        }
    }

    let mut found: Vec<Quantity> = Vec::new();
    let mut rest = text.trim_start();
    while let Some(first) = rest.chars().next() {
        let in_number = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '/');
        let end = |inside: &dyn Fn(char) -> bool| rest.find(|c| !inside(c)).unwrap_or(rest.len());
        if first.is_ascii_digit() {
            let (token, after) = rest.split_at(end(&in_number));
            rest = after.trim_start();
            // "5 ft 11, " and "180." end with a mark that is not a decimal one.
            let token = token.trim_end_matches(['.', ',']);
            if token.contains('/') {
                let part = fraction(token).ok_or_else(|| format!("{name}: \"{shown}\" has an unclear fraction. Write 15 1/2 in, with a space, or 15.5 in."))?;
                match found.last_mut() {
                    Some(q) if q.unit.is_none() && q.whole => {
                        q.value += part;
                        q.whole = false;
                        q.text = format!("{} {token}", q.text);
                    }
                    Some(q) if q.unit.is_none() => return Err(unclear()),
                    _ => found.push(Quantity { value: part, whole: false, text: token.into(), unit: None }),
                }
                continue;
            }
            let value = if token.contains(',') {
                let value = number(&token.replacen(',', ".", 1)).filter(|_| !token.contains('.')).ok_or_else(unclear)?;
                notes.push(format!("{name}: {token} was read as {}, with a decimal comma.", plain(value)));
                value
            } else {
                number(token).ok_or_else(unclear)?
            };
            found.push(Quantity { value, whole: value.fract() == 0.0, text: token.into(), unit: None });
        } else if first.is_alphabetic() {
            let (word, after) = rest.split_at(end(&|c: char| c.is_alphabetic()));
            // "in." and "5 ft, 11 in".
            rest = after.strip_prefix(['.', ',']).unwrap_or(after).trim_start();
            let length = name != "weight";
            let hint = match word {
                "st" | "stone" | "stones" if !length => "Write the weight in lb (1 stone is 14 lb) or kg",
                _ if length => "Use cm, m, in, or feet and inches such as 5 ft 11 in",
                _ => "Use kg or lb",
            };
            let unit = Unit::parse(word).filter(|u| u.is_length() == length).ok_or_else(|| format!("{name}: \"{}\" is not a unit for this field. {hint}.", shorten(word)))?;
            match found.last_mut() {
                Some(q) if q.unit.is_none() => q.unit = Some(unit),
                _ => return Err(unclear()),
            }
        } else if matches!(first, '-' | '\u{2212}' | '\u{2010}'..='\u{2015}') {
            return Err(match found.is_empty() {
                true => format!("{name}: \"{shown}\" is negative. Enter a positive measurement, such as {example}."),
                false => format!("{name}: \"{shown}\" could be a range or a fraction. Write one number, such as 15 1/2 in or 15.5 in; for several measurements use their average."),
            });
        } else {
            return Err(unclear());
        }
    }
    if found.is_empty() {
        return Err(unclear());
    }
    Ok(found)
}

/// The value in cm or kg, or an error with the unit that was probably meant.
fn check_range(field: &Range, q: &Quantity, unit: Unit) -> Result<(), String> {
    let fits = |v: f64| v >= field.min - 1e-9 && v <= field.max + 1e-9;
    if fits(q.value * unit.size()) {
        return Ok(());
    }
    let name = field.name;
    let candidates: &[Unit] = match name {
        "weight" => &[Unit::Kg, Unit::Lb],
        "height" => &[Unit::Cm, Unit::In, Unit::M, Unit::Ft],
        _ => &[Unit::Cm, Unit::In],
    };
    let hint = if name == "height" && !q.whole && (4.0..8.0).contains(&q.value) && unit != Unit::M {
        feet_and_inches(q)
    } else if let Some(other) = candidates.iter().find(|u| **u != unit && fits(q.value * u.size())) {
        format!("If it is in {}, write {} {}.", other.long_name(), q.text, other.name())
    } else {
        "Check the number and its unit.".into()
    };
    let (metric, imperial) = if unit.is_length() { (Unit::Cm, Unit::In) } else { (Unit::Kg, Unit::Lb) };
    let (low, high) = (field.min / imperial.size(), field.max / imperial.size());
    Err(format!("{name}: {} {} is outside the possible {} to {} {} ({low:.1} to {high:.1} {}). {hint}", q.text, unit.name(), field.min, field.max, metric.name(), imperial.name()))
}

/// 5.11 feet is 5 ft 1.3 in, but people also write it for 5 ft 11 in.
fn feet_and_inches(q: &Quantity) -> String {
    let (feet, decimals) = q.text.split_once(['.', ',']).unwrap_or((&q.text, ""));
    // Rounded first, so that 5.999 feet is 6 ft 0 in and not 5 ft 12 in.
    let total = crate::round(q.value * 12.0, 1);
    let exact = format!("{} ft {} in", (total / 12.0).floor(), crate::round(total % 12.0, 1));
    match decimals.parse::<u8>().ok().filter(|n| *n < 12) {
        Some(n) => format!("Feet with decimals have two readings: write {feet} ft {n} in, or {exact} for {} feet.", plain(q.value)),
        None => format!("Write feet and inches separately: {} feet is {exact}.", plain(q.value)),
    }
}

/// The length, and whether its unit was written.
pub fn length(field: &Range, input: &str, units: Units, notes: &mut Vec<String>) -> Result<(Length, bool), String> {
    let name = field.name;
    let found = quantities(field, input, notes)?;
    let shown = shorten(input.trim());
    let default = if units == Units::Metric { Unit::Cm } else { Unit::In };
    let (q, unit) = match found.as_slice() {
        [q] => {
            if q.unit == Some(Unit::Ft) && !q.whole {
                return Err(format!("{name}: \"{shown}\" is not clear. {}", feet_and_inches(q)));
            }
            (q, q.unit.unwrap_or(default))
        }
        [ft, inch] if ft.unit == Some(Unit::Ft) && matches!(inch.unit, None | Some(Unit::In)) => {
            if !ft.whole || inch.value >= 12.0 {
                return Err(format!("{name}: \"{shown}\" is not clear. Write whole feet and less than 12 inches, such as 5 ft 11 in."));
            }
            let total = ft.value * 12.0 + inch.value;
            let q = Quantity { value: total, whole: false, text: plain(total), unit: Some(Unit::In) };
            check_range(field, &q, Unit::In)?;
            return Ok((from_inches(total), true));
        }
        [_, _] if name == "height" => return Err(format!("{name}: \"{shown}\" has two numbers. Write one height, such as 180 cm, 1.80 m or 5 ft 11 in.")),
        _ => return Err(format!("{name}: \"{shown}\" has more than one number. Write one measurement, such as 38 cm or 15 1/2 in; for several measurements use their average.")),
    };
    check_range(field, q, unit)?;
    let length = match unit {
        Unit::Ft => from_inches(q.value * 12.0),
        Unit::In => from_inches(q.value),
        _ => {
            let cm = q.value * unit.size();
            Length { cm, inches: cm / CM_PER_INCH, imperial: false }
        }
    };
    Ok((length, q.unit.is_some()))
}

fn from_inches(inches: f64) -> Length {
    Length { cm: inches * CM_PER_INCH, inches, imperial: true }
}

/// The weight, and whether its unit was written.
pub fn weight(input: &str, units: Units, notes: &mut Vec<String>) -> Result<(Weight, bool), String> {
    let found = quantities(&WEIGHT, input, notes)?;
    let [q] = found.as_slice() else {
        return Err(format!("weight: \"{}\" has more than one number. Write one weight, such as 80 kg or 176 lb.", shorten(input.trim())));
    };
    let unit = q.unit.unwrap_or(if units == Units::Metric { Unit::Kg } else { Unit::Lb });
    check_range(&WEIGHT, q, unit)?;
    Ok((Weight { value: q.value, unit: if unit.imperial() { "lb" } else { "kg" } }, q.unit.is_some()))
}

/// With "5 ft 11 in" in one field, a plain 60 in another is probably not 60 cm. A height
/// without a unit is fine: its range allows only one.
pub fn check_units(units: Units, fields: &[&Range], lengths: &[(Length, bool)], weight: Option<&(Weight, bool)>) -> Result<(), String> {
    let imperial = units == Units::Imperial;
    let Some((written, _)) = fields.iter().zip(lengths).find(|(_, (l, has_unit))| *has_unit && l.imperial != imperial) else {
        return Ok(());
    };
    let plain_length = fields.iter().zip(lengths).find(|(f, (_, has_unit))| !has_unit && f.name != HEIGHT.name).map(|(f, (l, _))| (f.name, if imperial { l.inches } else { l.cm }, "cm", "in"));
    let plain_weight = weight.filter(|(_, has_unit)| !has_unit).map(|(w, _)| (WEIGHT.name, w.value, "kg", "lb"));
    match plain_length.or(plain_weight) {
        Some((name, value, metric, inch)) => {
            let v = plain(value);
            let (this, that) = if imperial { ("imperial", "metric units") } else { ("metric", "feet or inches") };
            Err(format!("{name}: {v} has no unit, and units is {this}, but {} is in {that}. Write {v} {metric} or {v} {inch}.", written.name))
        }
        None => Ok(()),
    }
}
