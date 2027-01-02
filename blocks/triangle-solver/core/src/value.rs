//! One side or angle as people write it: `5 cm`, `√3/2`, `60°30'`, `2pi/3`, `1.05 rad`.
use gizza_ai_number_text as number_text;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    None,
    Degrees,
    Radians,
    /// Written with pi. The amount is already in degrees, so that pi/2 is exactly 90.
    Pi,
    Length(&'static str),
}

#[derive(Debug, PartialEq)]
pub struct Value {
    pub amount: f64,
    pub unit: Unit,
    /// It was a calculation such as `√3/2`, so the result should show what it gave.
    pub calculated: bool,
    pub note: Option<String>,
}

const LENGTHS: [(&str, &[&str]); 11] = [
    ("nm", &["nm", "nanometers", "nanometres"]),
    ("µm", &["µm", "μm", "um", "micrometers", "micrometres"]),
    ("mm", &["mm", "millimeter", "millimeters", "millimetre", "millimetres"]),
    ("cm", &["cm", "centimeter", "centimeters", "centimetre", "centimetres"]),
    ("dm", &["dm", "decimeter", "decimeters", "decimetre", "decimetres"]),
    ("m", &["m", "meter", "meters", "metre", "metres"]),
    ("km", &["km", "kilometer", "kilometers", "kilometre", "kilometres"]),
    ("in", &["in", "inch", "inches"]),
    ("ft", &["ft", "foot", "feet"]),
    ("yd", &["yd", "yds", "yard", "yards"]),
    ("mi", &["mi", "mile", "miles"]),
];

/// The unit, or what to write instead.
fn unit(word: &str) -> Result<Unit, String> {
    let lower = word.to_lowercase();
    let lower = lower.as_str();
    match lower {
        "" | "unit" | "units" => return Ok(Unit::None),
        "deg" | "degs" | "degree" | "degrees" => return Ok(Unit::Degrees),
        "rad" | "rads" | "radian" | "radians" => return Ok(Unit::Radians),
        "gon" | "gons" | "grad" | "grads" | "gradian" | "gradians" => return Err(format!("\"{word}\" is not read. 100 gon is 90°: multiply by 0.9 and write degrees")),
        _ => {}
    }
    for (symbol, words) in LENGTHS {
        // M, Mm and MM could be mega or a shouted millimeter.
        let capitals = word != lower && ["m", "mm", "nm", "µm", "um"].contains(&lower);
        if words.contains(&lower) && !capitals {
            return Ok(Unit::Length(symbol));
        }
    }
    Err(format!("\"{}\" is not a unit that is known here. Use mm, cm, m, km, in, ft, yd or mi for a side, ° or rad for an angle, or only the number", number_text::shorten(word, 20)))
}

struct Amount {
    value: f64,
    pi: bool,
    calculated: bool,
    note: Option<String>,
}

fn number(text: &str, angle: bool) -> Result<Amount, String> {
    let text = text.trim();
    let n = number_text::read(text)?;
    let mut amount = Amount { value: n.to_f64()?, pi: false, calculated: false, note: None };
    if angle {
        // 60,125 as an angle can only be 60.125; 60.125 needs no remark.
        if let (Some(other), true) = (&n.alternative, text.contains(',')) {
            amount.value = other.parse().map_err(|_| format!("\"{text}\" could not be read as a number"))?;
            amount.note = Some(format!("\"{text}\" was read as {other}, with a decimal comma, because an angle is less than 180°."));
        }
    } else if let Some(note) = n.note {
        amount.note = Some(note);
    } else if text.contains(|c: char| c.is_whitespace()) && text.chars().filter(char::is_ascii_digit).count() > 3 {
        amount.note = Some(format!("\"{text}\" was read as the one number {}.", n.plain));
    }
    Ok(amount)
}

/// `5`, `pi`, `2 pi`, `√3`, `5*sqrt(2)`
fn product(text: &str, angle: bool) -> Result<Amount, String> {
    let text = text.trim();
    let factor = |before: &str| -> Result<Amount, String> {
        let before = before.trim().trim_end_matches(['*', '×', '·']).trim_end();
        match before {
            "" | "+" => Ok(Amount { value: 1.0, pi: false, calculated: true, note: None }),
            "-" | "−" => Ok(Amount { value: -1.0, pi: false, calculated: true, note: None }),
            _ => number(before, angle),
        }
    };
    if let Some((before, after)) = text.split_once("sqrt") {
        let after = after.trim();
        let inner = match after.strip_prefix('(') {
            Some(rest) => rest.strip_suffix(')').ok_or_else(|| format!("\"{text}\" could not be read. Write for example 2*sqrt(3) or sqrt(3)/2"))?,
            None => after,
        };
        // A decimal comma is as good as a point here, and there is no angle inside.
        let inner = fraction(inner, false)?;
        if inner.pi || inner.value < 0.0 {
            return Err(format!("\"{text}\" has no square root that can be used"));
        }
        let first = factor(before)?;
        return Ok(Amount { value: first.value * inner.value.sqrt(), pi: false, calculated: true, note: first.note.or(inner.note) });
    }
    if let Some((before, after)) = text.split_once("pi") {
        if !after.trim().is_empty() {
            return Err(format!("\"{text}\" could not be read. Write for example 2pi/3"));
        }
        let first = factor(before)?;
        return Ok(Amount { pi: true, calculated: true, ..first });
    }
    number(text, angle)
}

/// A product, or one divided by another.
fn fraction(text: &str, angle: bool) -> Result<Amount, String> {
    let mut depth = 0;
    let mut slash = None;
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            '/' | '÷' | '⁄' if depth == 0 => {
                if slash.is_some() {
                    return Err(format!("\"{}\" has two divisions. Write it with one", number_text::shorten(text, 40)));
                }
                slash = Some((i, i + c.len_utf8()));
            }
            _ => {}
        }
    }
    let Some((end, start)) = slash else { return product(text, angle) };
    // 5 1/2 is five and a half or 51 ÷ 2
    if text[..end].split_whitespace().filter(|w| w.starts_with(|c: char| c.is_ascii_digit())).count() > 1 && !text[..end].contains("sqrt") {
        return Err(format!("\"{}\" can mean two things. Write a mixed number with decimals, such as 5.5 for 5 1/2", number_text::shorten(text, 40)));
    }
    let top = product(&text[..end], angle)?;
    let bottom = product(&text[start..], angle)?;
    if bottom.pi {
        return Err(format!("\"{}\" can mean two things. Write pi in front of the slash, such as 2pi/3", number_text::shorten(text, 40)));
    }
    if bottom.value == 0.0 {
        return Err(format!("\"{}\" divides by zero", number_text::shorten(text, 40)));
    }
    Ok(Amount { value: top.value / bottom.value, pi: top.pi, calculated: true, note: top.note.or(bottom.note) })
}

/// `60°`, `60°30'`, `60° 30' 15"`
fn degrees(text: &str, before: &str, after: &str) -> Result<Value, String> {
    let whole = fraction(before, true)?;
    if whole.pi {
        return Err(format!("\"{text}\" has both pi and a degree sign. Write pi/3 for radians or 60° for degrees"));
    }
    let after: String = after.replace("''", "\"").replace(['′', '’', 'ʹ'], "'").replace(['″', '”', 'ʺ'], "\"");
    let mut rest = after.trim();
    if rest.is_empty() {
        return Ok(Value { amount: whole.value, unit: Unit::Degrees, calculated: whole.calculated, note: whole.note });
    }
    let bad = || format!("\"{text}\" could not be read as one angle. Write for example 60.5° or 60°30'15\"");
    let (mut amount, mut parts) = (whole.value, 0);
    for (mark, size) in [('\'', 60.0), ('"', 3600.0)] {
        if let Some((n, r)) = rest.split_once(mark) {
            let n = number(n, true).map_err(|_| bad())?.value;
            if !(0.0..60.0).contains(&n) {
                return Err(format!("\"{text}\" has minutes or seconds that are not from 0 up to 60"));
            }
            amount += n / size;
            rest = r.trim();
            parts += 1;
        }
    }
    if !rest.is_empty() || parts == 0 || whole.value.fract() != 0.0 || whole.value < 0.0 {
        return Err(bad());
    }
    Ok(Value { amount, unit: Unit::Degrees, calculated: true, note: whole.note })
}

pub fn read(text: &str, angle: bool) -> Result<Value, String> {
    let text = text.trim();
    if let Some((before, after)) = text.split_once(['°', 'º', '˚']) {
        return degrees(text, before, after);
    }
    if text.contains(['\'', '"', '′', '″', '”']) {
        // 1'500 is a number, 5' is feet or minutes.
        if text.ends_with(['\'', '"', '′', '″', '”']) {
            return Err(format!("\"{text}\" can be feet and inches or minutes of an angle. Write for example 5.5 ft, 66 in or 0°30'"));
        }
    }
    let tail = text.char_indices().rev().take_while(|(_, c)| c.is_alphabetic() || *c == '.').last().map_or(text.len(), |(i, _)| i);
    let (mut body, mut word) = text.split_at(tail);
    word = word.trim_matches('.');
    // The name of pi is not a unit, and a closing point is not a part of it.
    if word.ends_with(['π', 'Π']) || word.eq_ignore_ascii_case("pi") {
        (body, word) = (text, "");
    }
    let unit = unit(word)?;
    let body = body.replace(['π', 'Π'], "pi").replace('√', "sqrt").to_ascii_lowercase();
    if body.trim().is_empty() {
        return Err(format!("\"{text}\" has no number"));
    }
    let a = fraction(&body, angle)?;
    if a.pi {
        return match unit {
            Unit::None | Unit::Radians => Ok(Value { amount: a.value * 180.0, unit: Unit::Pi, calculated: true, note: a.note }),
            Unit::Degrees => Err(format!("\"{text}\" has both pi and degrees. Write pi/3 for radians or 60° for degrees")),
            _ => Err(format!("\"{text}\": pi is only read in an angle")),
        };
    }
    Ok(Value { amount: a.value, unit, calculated: a.calculated, note: a.note })
}
