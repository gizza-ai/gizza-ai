//! Reads numbers and lengths. Adapted from blocks/concrete-calculator. Text with two
//! plausible readings is an error, or is read the usual way and a note says how.

/// Per field.
pub const MAX_CHARS: usize = 200;
const FOOT: f64 = 0.3048;
const INCH: f64 = 0.0254;

/// For messages: at most 40 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// Lower case, single spaces, and one spelling for signs that have several.
pub fn cleaned(field: &str, text: &str) -> Result<String, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible."));
    }
    let mut s = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            '′' | '’' | '‘' | '´' | '`' => s.push('\''),
            '″' | '“' | '”' => s.push('"'),
            '\u{2212}' | '\u{2010}'..='\u{2014}' => s.push('-'),
            '⁄' | '∕' => s.push('/'),
            '：' | '∶' => s.push(':'),
            '％' => s.push('%'),
            'º' | '˚' => s.push('°'),
            '½' => s.push_str(" 1/2"),
            '¼' => s.push_str(" 1/4"),
            '¾' => s.push_str(" 3/4"),
            '⅓' => s.push_str(" 1/3"),
            '⅔' => s.push_str(" 2/3"),
            '⅛' => s.push_str(" 1/8"),
            '⅜' => s.push_str(" 3/8"),
            '⅝' => s.push_str(" 5/8"),
            '⅞' => s.push_str(" 7/8"),
            _ => s.push(c),
        }
    }
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    Ok(s.replace("''", "\""))
}

/// Which readings of "1,500" and "1.500" are usual.
#[derive(Clone, Copy, PartialEq)]
pub enum Style {
    /// Feet, inches and miles: a comma marks thousands.
    Us,
    /// Everything else: 1.500 is 1.5, but 1,500 is unclear.
    Plain,
    /// Millimetres, which are often in the thousands: 1.500 is unclear too.
    Small,
}

/// A number without a sign. The error completes `"text" ...`.
pub fn decimal(text: &str, style: Style, notes: &mut Vec<String>) -> Result<f64, String> {
    let commas = text.matches(',').count();
    let points = text.matches('.').count();
    // Only digits, points and commas get here, so bytes and characters are the same.
    let grouped = |s: &str| {
        let mut parts = s.split(',');
        parts.next().is_some_and(|p| (1..=3).contains(&p.len()) && !p.starts_with('0')) && parts.all(|p| p.len() == 3)
    };
    let (whole, fraction) = text.split_once(['.', ',']).unwrap_or((text, ""));
    let three = fraction.len() == 3 && (1..=3).contains(&whole.len()) && !whole.starts_with('0');
    let unclear = || Err(format!("has {text}, which could be {whole}{fraction} or {whole}.{fraction}. Write {whole}{fraction} for the first, or {whole}.{fraction}0 for the second"));
    let plain = match (commas, points) {
        (0, 0) => text.to_string(),
        (0, 1) if three && style == Style::Small => return unclear(),
        (0, 1) => text.to_string(),
        (1, 0) if three => {
            if style != Style::Us {
                return unclear();
            }
            notes.push(format!("{text} was read as {whole}{fraction}, with a thousands comma."));
            format!("{whole}{fraction}")
        }
        (1, 0) if whole.is_empty() || !(1..=2).contains(&fraction.len()) && whole != "0" => {
            return Err("has a comma in an unusual place. Write it with a decimal point, or without separators".into())
        }
        (1, 0) => {
            notes.push(format!("{text} was read as {whole}.{fraction}, with a decimal comma."));
            format!("{whole}.{fraction}")
        }
        (_, 0) if grouped(text) => text.replace(',', ""),
        (_, 1) if text.rsplit_once('.').is_some_and(|(w, f)| !f.contains(',') && grouped(w)) => text.replace(',', ""),
        _ => return Err("has separators in unusual places. Write it without thousands separators".into()),
    };
    plain.parse().map_err(|_| "is not a number".into())
}

pub fn is_number(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, '.' | ',')
}

fn take(text: &str, wanted: impl Fn(char) -> bool) -> (&str, &str) {
    text.split_at(text.find(|c| !wanted(c)).unwrap_or(text.len()))
}

/// A number as written, before its unit is known.
pub struct Written<'a> {
    pub digits: &'a str,
    /// Of a fraction such as 1/2, or the second part of 10 1/2.
    fraction: f64,
    /// Of that fraction, 0 without one.
    pub denominator: u32,
}

impl Written<'_> {
    pub fn value(&self, style: Style, notes: &mut Vec<String>) -> Result<f64, String> {
        if self.digits.is_empty() {
            return Ok(self.fraction);
        }
        Ok(decimal(self.digits, style, notes)? + self.fraction)
    }
}

/// "4", "1/2", "10 1/2" or "10-1/2" at the start, and the rest.
pub fn written(text: &str) -> Result<(Written<'_>, &str), String> {
    let proper = |a: &str, b: &str| -> Result<(f64, u32), String> {
        let part = |s: &str| s.parse::<u32>().ok().filter(|_| s.len() <= 4 && s.bytes().all(|c| c.is_ascii_digit()));
        match (part(a), part(b)) {
            (_, Some(0)) => Err("divides by 0".into()),
            (Some(a), Some(b)) if a < b => Ok((a as f64 / b as f64, b)),
            (Some(_), Some(_)) => Err(format!("has the fraction {a}/{b}, which is not below 1. If a space is missing, write 1 1/2 instead of 11/2; otherwise write a decimal number")),
            _ => Err("has a fraction that cannot be read. Write it as 1/2 or 0.5".into()),
        }
    };
    if text.starts_with('-') {
        return Err("has a minus sign in an unusual place. Write only one, at the very start".into());
    }
    let (first, rest) = take(text, is_number);
    if !first.contains(|c: char| c.is_ascii_digit()) {
        return Err("does not start with a number".into());
    }
    if let Some(r) = rest.trim_start().strip_prefix('/') {
        let (b, rest) = take(r.trim_start(), is_number);
        let (fraction, denominator) = proper(first, b)?;
        return Ok((Written { digits: "", fraction, denominator }, rest));
    }
    if let Some(r) = rest.strip_prefix([' ', '-']) {
        let is_range = rest.starts_with('-') || r.starts_with('-');
        let (a, r) = take(r.trim_start_matches([' ', '-']), is_number);
        if !a.is_empty() {
            let Some(r) = r.strip_prefix('/') else {
                return Err(if is_range { "is a range. Write one value".into() } else { format!("has two numbers next to each other. Write {} if they are one number", [first, a].concat()) });
            };
            if !first.bytes().all(|b| b.is_ascii_digit()) {
                return Err("has a decimal number and a fraction together".into());
            }
            let (b, rest) = take(r, is_number);
            let (fraction, denominator) = proper(a, b)?;
            return Ok((Written { digits: first, fraction, denominator }, rest));
        }
    }
    Ok((Written { digits: first, fraction: 0.0, denominator: 0 }, rest))
}

/// Name for the result and metres.
pub fn length_unit(unit: &str) -> Option<(&'static str, f64)> {
    Some(match unit {
        "'" | "ft" | "foot" | "feet" => ("ft", FOOT),
        "\"" | "in" | "inch" | "inches" => ("in", INCH),
        "yd" | "yds" | "yard" | "yards" => ("yd", 3.0 * FOOT),
        "mi" | "mile" | "miles" => ("mi", 5280.0 * FOOT),
        "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => ("mm", 0.001),
        "cm" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => ("cm", 0.01),
        "m" | "meter" | "meters" | "metre" | "metres" => ("m", 1.0),
        "km" | "kilometer" | "kilometers" | "kilometre" | "kilometres" => ("km", 1000.0),
        _ => return None,
    })
}

fn style(unit: &str) -> Style {
    match unit {
        "mm" => Style::Small,
        "cm" | "m" | "km" | "" => Style::Plain,
        _ => Style::Us,
    }
}

/// Without the noise and zeros at the end.
fn short(v: f64) -> String {
    let text = format!("{v:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// In metres, or as written if it has no unit.
#[derive(Debug, Clone, PartialEq)]
pub struct Length {
    pub value: f64,
    pub unit: Option<(&'static str, f64)>,
    pub shown: String,
}

/// A length without a sign, with or without a unit. The errors complete `"text" ...`.
pub fn length(text: &str, notes: &mut Vec<String>) -> Result<Length, String> {
    let (number, rest) = written(text)?;
    if rest.trim().is_empty() {
        let v = number.value(style(""), notes)?;
        return Ok(Length { value: v, unit: None, shown: short(v) });
    }
    let next_unit = |rest: &str| -> Result<(&'static str, f64, bool, String), String> {
        let r = rest.trim_start_matches([' ', '-']);
        let (name, after) = take(r, |c| !c.is_ascii_digit() && !matches!(c, ' ' | '-' | ','));
        let name = name.trim_end_matches('.');
        let (unit, factor) = length_unit(name).ok_or_else(|| format!("has \"{}\" where a unit of length should be. Use ft, in, yd, mi, m, cm, mm or km", shorten(if name.is_empty() { r } else { name })))?;
        Ok((unit, factor, name == "'", after.trim_start_matches([' ', '-']).to_string()))
    };
    let (unit, factor, is_quote, rest) = next_unit(rest)?;
    let v = number.value(style(unit), notes)?;
    if rest.is_empty() {
        let mut shown = format!("{} {unit}", short(v));
        // 6.5 ft is not 6 ft 5 in.
        let inches = (v.fract() * 1200.0).round() / 100.0;
        if unit == "ft" && inches > 0.0 && inches < 12.0 && v > 1.0 {
            shown += &format!(" ({} ft {} in)", v.trunc(), short(inches));
        }
        return Ok(Length { value: v * factor, unit: Some((unit, factor)), shown });
    }
    if !rest.starts_with(is_number) {
        return Err(format!("has \"{}\" after the unit. Write only one length, such as 8 ft 6 in", shorten(&rest)));
    }
    let (small, rest) = written(&rest)?;
    let (small_unit, small_factor, rest) = if rest.is_empty() && is_quote {
        // A thousands apostrophe, as in 1'000.
        if small.digits.len() == 3 && !small.digits.contains(['.', ',']) {
            return Err("could be a number with a thousands apostrophe or feet and inches. Write it without the apostrophe, or as 8 ft 6 in".into());
        }
        ("in", INCH, String::new())
    } else {
        let (u, f, _, rest) = next_unit(rest).map_err(|_| "has a second number without a clear unit. Write it like 8 ft 6 in".to_string())?;
        (u, f, rest)
    };
    if !rest.is_empty() || !matches!((unit, small_unit), ("ft", "in") | ("yd", "ft") | ("mi", "ft") | ("km", "m") | ("m", "cm" | "mm") | ("cm", "mm")) {
        return Err("has several lengths that do not belong together. Write one length, such as 8 ft 6 in".into());
    }
    let s = small.value(style(small_unit), notes)?;
    if v.fract() != 0.0 || s * small_factor > factor * (1.0 - 1e-9) {
        return Err(format!("is unclear: with two units, the {unit} must be a whole number and the {small_unit} less than 1 {unit}"));
    }
    let shown = format!("{} {unit} {} {small_unit}", short(v), short(s));
    if is_quote && !text.contains(['"', 'i']) {
        notes.push(format!("{text} was read as {shown}."));
    }
    Ok(Length { value: v * factor + s * small_factor, unit: Some((unit, factor)), shown })
}
