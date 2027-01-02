//! Reads a length, an aspect ratio and a resolution. A short list of forms; the rest is refused.
use gizza_ai_number_text::{plain, read, shorten};

use crate::CM;

const MAX_CHARS: usize = 100;
/// Inches: from a viewfinder to a stadium screen.
const MIN_INCHES: f64 = 0.1;
const MAX_INCHES: f64 = 2000.0;
const MIN_PIXELS: i64 = 16;
const MAX_PIXELS: i64 = 100_000;
/// Stands for the unit "px" while a resolution is split.
const PX: &str = "\u{1}";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Bare,
    Inch,
    Cm,
    Mm,
}

#[derive(Clone, Debug)]
pub struct Length {
    pub inches: f64,
    /// In its own unit.
    pub value: f64,
    /// The number without the unit.
    pub text: String,
    pub unit: Unit,
}

impl Length {
    pub fn shown(&self) -> String {
        let unit = match self.unit {
            Unit::Bare | Unit::Inch => "in",
            Unit::Cm => "cm",
            Unit::Mm => "mm",
        };
        format!("{} {unit}", self.text)
    }
}

/// Width to height.
#[derive(Clone, Debug)]
pub struct Ratio {
    pub a: f64,
    pub b: f64,
    pub label: String,
}

#[derive(Clone, Copy, Debug)]
pub struct Resolution {
    pub width: u32,
    pub height: u32,
}

impl Resolution {
    /// In lowest terms, but 8:5 as people know it.
    pub fn ratio(&self) -> Ratio {
        let (mut x, mut y) = (self.width, self.height);
        while y != 0 {
            (x, y) = (y, x % y);
        }
        let (a, b) = match (self.width / x, self.height / x) {
            (8, 5) => (16, 10),
            (5, 8) => (10, 16),
            other => other,
        };
        Ratio { a: a.into(), b: b.into(), label: format!("{a}:{b}") }
    }
}

/// Takes off harmless wrapping, each kind once: quotes around the value, one mark at the
/// end, the name of the field in front. "about" goes too, with a note. None if nothing is there.
fn clean(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<String>, String> {
    let original = text.trim();
    if original.chars().count() > MAX_CHARS {
        return Err(format!("{field}: the text is longer than {MAX_CHARS} characters. Write one value, for example {}.", example(field)));
    }
    let names: &[&str] = match field {
        "diagonal" | "diagonal_2" => &["diagonal", "screen size", "size"],
        "aspect_ratio" | "aspect_ratio_2" => &["aspect ratio", "aspect_ratio", "ratio"],
        "resolution" | "resolution_2" => &["resolution"],
        "width" => &["width"],
        _ => &["height"],
    };
    let mut s = original;
    let (mut quotes, mut mark, mut name) = (false, false, false);
    loop {
        let before = s;
        if !quotes {
            for (open, close) in [("\"", "\""), ("'", "'"), ("“", "”"), ("„", "“"), ("«", "»"), ("`", "`")] {
                if let Some(inner) = s.strip_prefix(open).and_then(|r| r.strip_suffix(close)) {
                    s = inner.trim();
                    quotes = true;
                    break;
                }
            }
        }
        if !mark {
            if let Some(inner) = s.strip_suffix(['.', ',', '?']) {
                s = inner.trim_end();
                mark = true;
            }
        }
        if !name {
            if let Some((left, right)) = s.split_once(':') {
                if names.contains(&left.trim().to_lowercase().as_str()) {
                    s = right.trim();
                    name = true;
                }
            }
        }
        if s == before {
            break;
        }
    }
    for word in ["about ", "approx. ", "approx ", "~"] {
        if let Some(rest) = s.get(..word.len()).filter(|w| w.eq_ignore_ascii_case(word)).and_then(|_| s.get(word.len()..)) {
            s = rest.trim();
            if !s.is_empty() {
                notes.push(format!("\"{}\" was left out: the result is for exactly {s}.", word.trim()));
            }
            break;
        }
    }
    if s.is_empty() && !original.is_empty() {
        return Err(format!("{field}: there is no value in \"{}\". Write for example {}.", shorten(original, 40), example(field)));
    }
    Ok((!s.is_empty()).then(|| s.to_string()))
}

fn example(field: &str) -> &'static str {
    match field {
        "aspect_ratio" | "aspect_ratio_2" => "16:9",
        "resolution" | "resolution_2" => "2560x1440",
        "width" => "121.8 cm",
        "height" => "68.5 cm",
        _ => "55 in, 55\" or 139 cm",
    }
}

fn is_minus(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}')
}

/// Digits with points and commas only, so without spaces, fractions, signs and exponents.
fn number(s: &str) -> Option<f64> {
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') {
        return None;
    }
    read(s).ok()?.to_f64().ok()
}

pub fn length(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<Length>, String> {
    let Some(s) = clean(field, text, notes)? else { return Ok(None) };
    let shown = shorten(&s, 40);
    let wrong = || format!("{field}: \"{shown}\" could not be read as one length. Write one number with in, cm or mm, for example {}.", example(field));
    let end = s.rfind(|c: char| c.is_ascii_digit()).ok_or_else(wrong)? + 1;
    let (digits, rest) = s.split_at(end);
    if let Some(positive) = digits.strip_prefix(is_minus) {
        if number(positive.trim()).is_some() {
            return Err(format!("{field}: \"{shown}\" is below zero. Write a length above zero, for example {}.", example(field)));
        }
    }
    let value = number(digits).ok_or_else(wrong)?;
    let rest = rest.trim();
    // "55-inch"
    let unit = rest.strip_prefix(is_minus).map(str::trim).filter(|u| !u.is_empty()).unwrap_or(rest).to_lowercase();
    let unit = match unit.as_str() {
        "" => Unit::Bare,
        "in" | "inch" | "inches" | "\"" | "″" | "”" | "“" | "''" | "’’" | "′′" => Unit::Inch,
        "cm" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => Unit::Cm,
        "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => Unit::Mm,
        "class" | "inch class" | "in class" | "\" class" | "″ class" | "” class" => {
            return Err(format!("{field}: \"{shown}\" is a size class, and the real diagonal is often a little smaller. Write the diagonal from the data sheet, for example 54.6 in."));
        }
        _ => return Err(wrong()),
    };
    let text = plain(value, 12);
    let inches = match unit {
        Unit::Bare | Unit::Inch => value,
        Unit::Cm => value / CM,
        Unit::Mm => value / (10.0 * CM),
    };
    if value == 0.0 {
        return Err(format!("{field}: the length must be above zero, for example {}.", example(field)));
    }
    if unit == Unit::Bare && value >= 100.0 {
        return Err(format!("{field}: {text} has no unit. A number from 100 up can be centimeters, millimeters or inches: write {text} cm, {text} mm or {text} in."));
    }
    let good = |inches: f64| (MIN_INCHES..=MAX_INCHES).contains(&inches);
    if !good(inches) {
        return Err(format!("{field}: \"{shown}\" was read as {text} and is outside the limits, {MIN_INCHES} to {MAX_INCHES} inches (0.254 to 5080 cm). Write the number without thousands separators and with a decimal point, for example {}.", example(field)));
    }
    // 1.500 and 1,500: say so only if the other reading is possible too.
    let number = read(digits)?;
    let other = number.alternative.as_deref().and_then(|a| a.parse::<f64>().ok());
    if let (Some(other), Some(note)) = (other, number.note) {
        if good(other * inches / value) {
            notes.push(note);
        }
    }
    Ok(Some(Length { inches, value, text, unit }))
}

pub fn ratio(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<Ratio>, String> {
    let Some(s) = clean(field, text, notes)? else { return Ok(None) };
    let shown = shorten(&s, 40);
    let wrong = || format!("{field}: \"{shown}\" could not be read as an aspect ratio. Write width and height with a colon, for example 16:9, 16:10, 19.5:9 or 2.39:1.");
    let parts: Vec<&str> = s.split([':', '∶', '：', '/', 'x', 'X', '×']).map(str::trim).collect();
    let (a, b) = match parts[..] {
        [a, b] => (number(a).ok_or_else(wrong)?, number(b).ok_or_else(wrong)?),
        [one] if number(one).is_some() => {
            return Err(format!("{field}: \"{shown}\" is one number, and a ratio has two. Write 16:9 and not 16.9, and 1.85:1 and not 1.85."));
        }
        _ => return Err(wrong()),
    };
    if a == 0.0 || b == 0.0 {
        return Err(format!("{field}: the numbers of \"{shown}\" must be above zero, for example 16:9."));
    }
    if a >= 100.0 && b >= 100.0 {
        let place = field.replace("aspect_ratio", "resolution");
        return Err(format!("{field}: \"{shown}\" looks like a resolution. Put it in {place}, for example 1920x1080, or write the ratio with small numbers, for example 16:9."));
    }
    if a == 1.0 && b.fract() != 0.0 {
        return Err(format!("{field}: \"{shown}\" is written for wide screens too, with the height first. Write {}:1 for a wide screen or 10:{} for an upright one.", plain(b, 12), plain(b * 10.0, 12)));
    }
    if !(0.1..=10.0).contains(&(a / b)) {
        return Err(format!("{field}: in \"{shown}\" one side is more than 10 times the other. Write for example 16:9 or 2.39:1."));
    }
    Ok(Some(Ratio { a, b, label: format!("{}:{}", plain(a, 12), plain(b, 12)) }))
}

/// Names that stand for one resolution on TVs and monitors.
fn named(name: &str) -> Option<(u32, u32, &'static str)> {
    Some(match name {
        "4k" | "uhd" | "4k uhd" | "uhd 4k" | "ultra hd" | "4k ultra hd" => (3840, 2160, "as on TVs and monitors. 4K in cinemas (DCI) is 4096 × 2160: write 4096x2160 for that"),
        "1080p" | "fhd" | "full hd" => (1920, 1080, "the usual size. Write the pixels for another one, such as 2560x1080"),
        "8k" | "8k uhd" | "uhd 8k" => (7680, 4320, "as on TVs. Write the pixels for another one, such as 8192x4320"),
        _ => return None,
    })
}

/// Names that stand for more than one.
fn unclear(name: &str) -> Option<&'static str> {
    Some(match name {
        "2k" => "2560x1440 (monitors) or 2048x1080 (cinema)",
        "1440p" => "2560x1440 or 3440x1440",
        "qhd" | "wqhd" | "quad hd" => "2560x1440 (QHD) or 960x540 (qHD)",
        "720p" | "hd" | "hd ready" => "1280x720 or 1366x768",
        "2160p" => "3840x2160 or 5120x2160",
        "5k" => "5120x2880 or 5120x2160",
        _ => return None,
    })
}

pub fn resolution(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<Resolution>, String> {
    let Some(s) = clean(field, text, notes)? else { return Ok(None) };
    let shown = shorten(&s, 40);
    let lower = s.to_lowercase();
    let name = lower.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some((width, height, why)) = named(&name) {
        notes.push(format!("{shown} was read as {width} × {height}, {why}."));
        return Ok(Some(Resolution { width, height }));
    }
    if let Some(choices) = unclear(&name) {
        return Err(format!("{field}: \"{shown}\" is used for more than one resolution. Write the pixels, for example {choices}."));
    }
    let wrong = || format!("{field}: \"{shown}\" could not be read as a resolution. Write width x height in pixels without separators, for example 2560x1440, or 4K or 1080p.");
    if s.contains(PX) {
        return Err(wrong());
    }
    // The x in "px" does not separate.
    let by = lower.replace(" by ", "x").replace("pixels", PX).replace("px", PX);
    let parts: Vec<&str> = by.split(['x', '×', '*']).map(str::trim).collect();
    let [a, b] = parts[..] else {
        if s.contains([':', '/']) {
            let place = field.replace("resolution", "aspect_ratio");
            return Err(format!("{field}: \"{shown}\" is not a number of pixels. An aspect ratio such as 16:9 goes in {place}. A resolution is written as 2560x1440."));
        }
        return Err(wrong());
    };
    // "1920 x 1080 px" and "1920px x 1080px", so with a unit only if the last one has it.
    let bare = |p: &str| p.strip_suffix(PX).map(|r| r.trim_end().to_string());
    let (a, b) = match (bare(a), bare(b)) {
        (Some(_), None) => return Err(wrong()),
        (x, y) => (x.unwrap_or_else(|| a.to_string()), y.unwrap_or_else(|| b.to_string())),
    };
    let pixels = |p: &str| -> Result<i64, String> {
        if p.contains('.') {
            return Err(wrong());
        }
        number(p).and_then(|_| read(p).ok()?.to_i64().ok()).ok_or_else(wrong)
    };
    let (width, height) = (pixels(&a)?, pixels(&b)?);
    if width.min(height) < MIN_PIXELS || width.max(height) > MAX_PIXELS {
        return Err(format!("{field}: \"{shown}\" is outside the limits, {MIN_PIXELS} to {MAX_PIXELS} pixels per side. Write for example 2560x1440. A ratio such as 16:9 is not a resolution."));
    }
    if width.max(height) > 10 * width.min(height) {
        return Err(format!("{field}: in \"{shown}\" one side is more than 10 times the other. Check the digits; write for example 2560x1440."));
    }
    Ok(Some(Resolution { width: width as u32, height: height as u32 }))
}
