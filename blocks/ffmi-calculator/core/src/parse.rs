//! Reads the fields. The accepted forms are few: a number with its unit, and for a height
//! also feet and inches. Everything else is an error that shows what to write.
use crate::show::{fixed2, trimmed};
use crate::Sex;
use gizza_ai_number_text::{read, shorten};

/// Per field.
pub const MAX_CHARS: usize = 100;
pub const KG_PER_LB: f64 = 0.453_592_37;
pub const CM_PER_INCH: f64 = 2.54;

/// What a field may be, in kg, cm or percent.
#[derive(Debug)]
pub struct Range {
    pub min: f64,
    pub max: f64,
}

impl Range {
    /// The small extra lets 90.55 in and the like not fail on noise.
    fn holds(&self, v: f64) -> bool {
        v >= self.min - 1e-9 && v <= self.max + 1e-9
    }
}

pub const WEIGHT: Range = Range { min: 30.0, max: 350.0 };
pub const HEIGHT: Range = Range { min: 120.0, max: 230.0 };
pub const BODY_FAT: Range = Range { min: 2.0, max: 70.0 };

const WEIGHT_EXAMPLE: &str = "80 kg or 176 lb";
const HEIGHT_EXAMPLE: &str = "180 cm, 1.80 m, 71 in or 5 ft 11 in";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Unit {
    Kg,
    Lb,
    Cm,
    M,
    In,
    Ft,
    Percent,
}

impl Unit {
    fn parse(word: &str) -> Option<Unit> {
        Some(match word {
            "kg" | "kgs" | "kilo" | "kilos" | "kilogram" | "kilograms" => Unit::Kg,
            "lb" | "lbs" | "pound" | "pounds" => Unit::Lb,
            "cm" | "cms" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => Unit::Cm,
            "m" | "meter" | "meters" | "metre" | "metres" => Unit::M,
            "in" | "ins" | "inch" | "inches" | "\"" => Unit::In,
            "ft" | "foot" | "feet" | "'" => Unit::Ft,
            "%" | "percent" | "pct" => Unit::Percent,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        ["kg", "lb", "cm", "m", "in", "ft", "%"][self as usize]
    }

    /// In kg, cm or percent.
    fn size(self) -> f64 {
        [1.0, KG_PER_LB, 1.0, 100.0, CM_PER_INCH, 12.0 * CM_PER_INCH, 1.0][self as usize]
    }
}

/// A number with the unit after it.
#[derive(Debug)]
struct Quantity {
    /// As entered.
    text: String,
    value: f64,
    /// What `80,500` would be with the other meaning of the comma.
    other: Option<f64>,
    unit: Option<Unit>,
}

pub fn sex(input: &str) -> Result<Option<Sex>, String> {
    match input.trim().to_lowercase().as_str() {
        "" | "unspecified" => Ok(None),
        "male" | "m" | "man" => Ok(Some(Sex::Male)),
        "female" | "f" | "woman" => Ok(Some(Sex::Female)),
        _ => Err(format!("sex: \"{}\" is not possible. Use male or female; the formulas for lean mass exist only for these two. You can also leave it out.", shorten(input.trim(), 40))),
    }
}

/// Splits into numbers and units. Anything that is neither is an error.
fn quantities(name: &str, input: &str, example: &str) -> Result<Vec<Quantity>, String> {
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name} is too long: at most {MAX_CHARS} characters. Write only {example}."));
    }
    let shown = shorten(input.trim(), 40);
    // Two single marks are often typed for inches.
    let text: String = input.to_lowercase().replace(['’', '‘', '′'], "'").replace("''", "\"").replace(['”', '“', '″'], "\"");
    let mut found: Vec<Quantity> = Vec::new();
    let mut rest = text.trim_start();
    while let Some(first) = rest.chars().next() {
        let take = |inside: fn(char) -> bool| rest.split_at(rest.find(|c| !inside(c)).unwrap_or(rest.len()));
        if first.is_ascii_digit() || matches!(first, '.' | ',') {
            let (token, after) = take(|c| c.is_ascii_digit() || matches!(c, '.' | ','));
            rest = after.trim_start();
            let number = read(token).map_err(|_| format!("{name}: \"{token}\" in \"{shown}\" is not one number. Write {example}."))?;
            let other = number.alternative.as_deref().and_then(|a| a.parse().ok());
            found.push(Quantity { text: token.into(), value: number.to_f64().map_err(|e| format!("{name}: {e}"))?, other, unit: None });
            continue;
        }
        if matches!(first, '-' | '\u{2212}' | '\u{2010}'..='\u{2015}' | '~' | '±' | '/' | '½' | '¼' | '¾' | '⁄') {
            return Err(match (first, found.is_empty()) {
                ('/' | '½' | '¼' | '¾' | '⁄', _) => format!("{name}: \"{shown}\" has a fraction or two values. Write one value, with a decimal point for a part, such as {}.", if name == "height" { "5 ft 10.5 in" } else { example }),
                ('-' | '\u{2212}' | '\u{2010}'..='\u{2015}', true) => format!("{name}: \"{shown}\" is negative. Write a positive value, such as {example}."),
                _ => format!("{name}: \"{shown}\" could be a range. Write one value without other signs, such as {example}."),
            });
        }
        let (word, after) = if first.is_alphabetic() { take(char::is_alphabetic) } else { rest.split_at(first.len_utf8()) };
        let Some(unit) = Unit::parse(word) else {
            let hint = match word {
                "st" | "stone" | "stones" => " One stone is 14 lb: convert it to lb or kg first.",
                _ => "",
            };
            return Err(format!("{name}: \"{}\" in \"{shown}\" is not understood.{hint} Write only the value, such as {example}.", shorten(word, 20)));
        };
        match found.last_mut() {
            Some(q) if q.unit.is_none() => q.unit = Some(unit),
            _ => return Err(format!("{name}: \"{shown}\" has a unit without its own number. Write one value, such as {example}.")),
        }
        // "lb." and "5 ft. 11 in."
        rest = match after.strip_prefix('.') {
            Some(after) if first.is_alphabetic() && !after.starts_with(|c: char| c.is_ascii_digit()) => after,
            _ => after,
        }
        .trim_start();
    }
    if found.is_empty() {
        return Err(format!("{name}: there is no number in \"{shown}\". Write {example}."));
    }
    Ok(found)
}

/// A comma that became a decimal point is worth a note.
fn note_comma(name: &str, q: &Quantity, notes: &mut Vec<String>) {
    if q.text.contains(',') {
        notes.push(format!("{name}: \"{}\" was read as {}.", q.text, trimmed(q.value)));
    }
}

/// For an impossible value: the one that was probably meant.
fn suggestion(q: &Quantity, range: &Range, unit: Unit, others: &[Unit]) -> String {
    if let Some(v) = q.other.filter(|v| range.holds(v * unit.size())) {
        return format!("If you mean {v} {u}, write {v} {u}.", v = trimmed(v), u = unit.name());
    }
    match others.iter().find(|u| **u != unit && range.holds(q.value * u.size())) {
        Some(u) => format!("If it is in {u}, write {} {u}.", trimmed(q.value), u = u.name()),
        None => "Check the number and its unit.".into(),
    }
}

/// In kg, and whether it was given in lb.
pub fn weight(input: &str, notes: &mut Vec<String>) -> Result<(f64, f64, bool), String> {
    let shown = shorten(input.trim(), 40);
    let found = quantities("weight", input, WEIGHT_EXAMPLE)?;
    let [q] = found.as_slice() else {
        return Err(format!("weight: \"{shown}\" has more than one number. Write one weight, such as {WEIGHT_EXAMPLE}."));
    };
    let unit = match q.unit {
        Some(u @ (Unit::Kg | Unit::Lb)) => u,
        Some(u) => return Err(format!("weight: {} is not a unit of weight here. Write {WEIGHT_EXAMPLE}.", u.name())),
        None => return Err(format!("weight: \"{shown}\" has no unit. Write {v} kg or {v} lb.", v = trimmed(q.value))),
    };
    let kg = q.value * unit.size();
    if !WEIGHT.holds(kg) {
        return Err(format!("weight: {} {} is outside the possible {} to {} kg (67 to 771 lb). {}", trimmed(q.value), unit.name(), WEIGHT.min, WEIGHT.max, suggestion(q, &WEIGHT, unit, &[Unit::Kg, Unit::Lb])));
    }
    note_comma("weight", q, notes);
    Ok((kg, q.value, unit == Unit::Lb))
}

/// 5.11 feet is 5 ft 1.32 in, but people also write it for 5 ft 11 in.
fn decimal_feet(q: &Quantity) -> String {
    // Rounded first, so that 5.9999 feet is not 5 ft 12 in.
    let total = (q.value * 1200.0).round() / 100.0;
    let feet = (total / 12.0).floor();
    let exact = format!("{feet} ft {} in", fixed2(total - feet * 12.0));
    let (whole, decimals) = q.text.split_once(['.', ',']).unwrap_or((&q.text, ""));
    match decimals.parse::<u8>().ok().filter(|n| *n < 12) {
        Some(n) => format!("Write {whole} ft {n} in, or {exact} if you mean {} feet.", trimmed(q.value)),
        None => format!("Write feet and inches separately: {} feet is {exact}.", trimmed(q.value)),
    }
}

/// In cm, and the height as read.
pub fn height(input: &str, notes: &mut Vec<String>) -> Result<(f64, String), String> {
    let shown = shorten(input.trim(), 40);
    let found = quantities("height", input, HEIGHT_EXAMPLE)?;
    let outside = |what: &str, hint: String| format!("height: {what} is outside the possible {} to {} cm (4 ft 0 in to 7 ft 6 in). {hint}", HEIGHT.min, HEIGHT.max);
    let check = "Check the number and its unit.";
    match found.as_slice() {
        [q] => {
            let unit = match q.unit {
                Some(Unit::Ft) if q.value.fract() != 0.0 => return Err(format!("height: \"{shown}\" has two readings. {}", decimal_feet(q))),
                Some(u @ (Unit::Cm | Unit::M | Unit::In | Unit::Ft)) => u,
                Some(u) => return Err(format!("height: {} is not a unit of height. Write {HEIGHT_EXAMPLE}.", u.name())),
                None if q.text.contains(['.', ',']) && (4.0..8.0).contains(&q.value) => return Err(format!("height: \"{shown}\" has no unit. {}", decimal_feet(q))),
                None => {
                    let units = [Unit::Cm, Unit::M, Unit::In, Unit::Ft];
                    let hint = match units.iter().find(|u| HEIGHT.holds(q.value * u.size())) {
                        Some(u) => format!("If it is in {u}, write {} {u}.", trimmed(q.value), u = u.name()),
                        None => format!("Write {HEIGHT_EXAMPLE}."),
                    };
                    return Err(format!("height: \"{shown}\" has no unit. {hint}"));
                }
            };
            let cm = q.value * unit.size();
            let what = format!("{} {}", trimmed(q.value), unit.name());
            if !HEIGHT.holds(cm) {
                return Err(outside(&what, suggestion(q, &HEIGHT, unit, &[Unit::Cm, Unit::In, Unit::M])));
            }
            note_comma("height", q, notes);
            Ok((cm, what))
        }
        [feet, inches] if feet.unit == Some(Unit::Ft) && matches!(inches.unit, None | Some(Unit::In)) => {
            if feet.value.fract() != 0.0 || inches.value >= 12.0 {
                return Err(format!("height: \"{shown}\" is not clear. Write whole feet and less than 12 inches, such as 5 ft 11 in."));
            }
            let cm = feet.value * Unit::Ft.size() + inches.value * CM_PER_INCH;
            let what = format!("{} ft {} in", trimmed(feet.value), trimmed(inches.value));
            if !HEIGHT.holds(cm) {
                return Err(outside(&what, check.into()));
            }
            note_comma("height", inches, notes);
            Ok((cm, what))
        }
        // 1m80 and 1 m 80 cm
        [m, cm] if m.unit == Some(Unit::M) && matches!(cm.unit, None | Some(Unit::Cm)) && m.value.fract() == 0.0 && cm.text.len() == 2 && cm.text.bytes().all(|b| b.is_ascii_digit()) => {
            let total = m.value * 100.0 + cm.value;
            if !HEIGHT.holds(total) {
                return Err(outside(&format!("{} m {} cm", trimmed(m.value), trimmed(cm.value)), check.into()));
            }
            Ok((total, format!("{} cm", trimmed(total))))
        }
        _ => Err(format!("height: \"{shown}\" has more than one number. Write one height, such as {HEIGHT_EXAMPLE}.")),
    }
}

/// In percent.
pub fn body_fat(input: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let shown = shorten(input.trim(), 40);
    let found = quantities("body_fat", input, "15%")?;
    let [q] = found.as_slice() else {
        return Err(format!("body_fat: \"{shown}\" has more than one number. Write one percentage, such as 15%."));
    };
    if let Some(u) = q.unit.filter(|u| *u != Unit::Percent) {
        return Err(format!("body_fat: \"{shown}\" is in {}. Write the percentage of the body weight, such as 15%.", u.name()));
    }
    if !BODY_FAT.holds(q.value) {
        let percent = q.value * 100.0;
        let hint = if q.value < 1.0 && BODY_FAT.holds(percent) { format!("If you mean {p}%, write {p}%.", p = trimmed(percent)) } else { suggestion(q, &BODY_FAT, Unit::Percent, &[]) };
        return Err(format!("body_fat: {}% is outside the possible {} to {}%. {hint}", trimmed(q.value), BODY_FAT.min, BODY_FAT.max));
    }
    note_comma("body_fat", q, notes);
    Ok(q.value)
}
