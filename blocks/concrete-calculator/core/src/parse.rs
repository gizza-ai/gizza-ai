//! Reads sizes and yields. Text with two plausible readings is an error, or is read the
//! usual way and a note says how.

/// Per field.
pub const MAX_CHARS: usize = 200;
pub const FOOT: f64 = 0.3048;
pub const INCH: f64 = 0.0254;
pub const CUBIC_FOOT: f64 = FOOT * FOOT * FOOT;
/// Metres, for each measurement; an area can be as large as a square of the longest.
pub const MIN_LENGTH: f64 = 0.001;
pub const MAX_LENGTH: f64 = 1000.0;

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// Lower case, single spaces, and one spelling for signs that have several.
fn cleaned(field: &str, text: &str) -> Result<String, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible."));
    }
    let mut s = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            '′' | '’' | '‘' | '´' | '`' => s.push('\''),
            '″' | '“' | '”' => s.push('"'),
            '×' | '*' | '✕' => s.push('x'),
            '\u{2212}' | '\u{2013}' | '\u{2014}' | '\u{2011}' => s.push('-'),
            '⁄' => s.push('/'),
            '²' => s.push('2'),
            '³' => s.push('3'),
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
    Ok(s.replace("''", "\"").replace(" by ", " x "))
}

/// Which readings of "1,500" and "1.500" are usual.
#[derive(Clone, Copy, PartialEq)]
enum Style {
    /// Feet and inches: a comma marks thousands.
    Us,
    /// Metres and litres: 1.500 is 1.5, but 1,500 is unclear.
    Metric,
    /// Millimetres and centimetres: 1.500 is unclear too.
    Small,
}

/// A number without a sign. The error completes `"text" ...`.
fn decimal(text: &str, style: Style, notes: &mut Vec<String>) -> Result<f64, String> {
    let commas = text.matches(',').count();
    let points = text.matches('.').count();
    // Only digits, points and commas get here, so bytes and characters are the same.
    let grouped = |s: &str| {
        let mut parts = s.split(',');
        parts.next().is_some_and(|p| (1..=3).contains(&p.len()) && !p.starts_with('0')) && parts.all(|p| p.len() == 3)
    };
    let (whole, fraction) = text.split_once(['.', ',']).unwrap_or((text, ""));
    let three = fraction.len() == 3 && (1..=3).contains(&whole.len()) && !whole.starts_with('0');
    let unclear = || Err(format!("could be {whole}{fraction} or {whole}.{fraction}. Write {whole}{fraction} for the first, or {whole}.{fraction}0 for the second"));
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

fn is_number(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, '.' | ',')
}

fn take(text: &str, wanted: impl Fn(char) -> bool) -> (&str, &str) {
    text.split_at(text.find(|c| !wanted(c)).unwrap_or(text.len()))
}

/// A number as written, before its unit is known.
struct Written<'a> {
    digits: &'a str,
    /// Of a fraction such as 1/2, or the second part of 10 1/2.
    fraction: f64,
}

impl Written<'_> {
    fn value(&self, style: Style, notes: &mut Vec<String>) -> Result<f64, String> {
        if self.digits.is_empty() {
            return Ok(self.fraction);
        }
        Ok(decimal(self.digits, style, notes)? + self.fraction)
    }
}

/// "4", "1/2", "10 1/2" or "10-1/2" at the start, and the rest.
fn written(text: &str) -> Result<(Written<'_>, &str), String> {
    let proper = |a: &str, b: &str| -> Result<f64, String> {
        let part = |s: &str| s.parse::<u32>().ok().filter(|_| s.len() <= 4 && s.bytes().all(|c| c.is_ascii_digit()));
        match (part(a), part(b)) {
            (_, Some(0)) => Err("divides by 0".into()),
            (Some(a), Some(b)) if a < b => Ok(a as f64 / b as f64),
            (Some(_), Some(_)) => Err(format!("has the fraction {a}/{b}, which is not below 1. If a space is missing, write 1 1/2 instead of 11/2; otherwise write a decimal number")),
            _ => Err("has a fraction that cannot be read. Write it as 1/2 or 0.5".into()),
        }
    };
    if text.starts_with('-') {
        return Err("is negative".into());
    }
    let (first, rest) = take(text, is_number);
    if !first.contains(|c: char| c.is_ascii_digit()) {
        return Err("does not start with a number".into());
    }
    if let Some(r) = rest.trim_start().strip_prefix('/') {
        let (b, rest) = take(r.trim_start(), is_number);
        return Ok((Written { digits: "", fraction: proper(first, b)? }, rest));
    }
    if let Some(r) = rest.strip_prefix([' ', '-']) {
        let is_range = rest.starts_with('-') || r.starts_with('-');
        let (a, r) = take(r.trim_start_matches([' ', '-']), is_number);
        if !a.is_empty() {
            let Some(r) = r.strip_prefix('/') else {
                return Err(if is_range { "is a range. Write one value".into() } else { format!("has two numbers next to each other. Write {} if they are one number, or an x between measurements", [first, a].concat()) });
            };
            if !first.bytes().all(|b| b.is_ascii_digit()) {
                return Err("has a decimal number and a fraction together".into());
            }
            let (b, rest) = take(r, is_number);
            return Ok((Written { digits: first, fraction: proper(a, b)? }, rest));
        }
    }
    Ok((Written { digits: first, fraction: 0.0 }, rest))
}

/// Name for the result and metres.
fn length_unit(unit: &str) -> Option<(&'static str, f64)> {
    Some(match unit {
        "'" | "ft" | "foot" | "feet" => ("ft", FOOT),
        "\"" | "in" | "inch" | "inches" => ("in", INCH),
        "yd" | "yds" | "yard" | "yards" => ("yd", 3.0 * FOOT),
        "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => ("mm", 0.001),
        "cm" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => ("cm", 0.01),
        "m" | "meter" | "meters" | "metre" | "metres" => ("m", 1.0),
        _ => return None,
    })
}

fn area_unit(unit: &str) -> Option<(&'static str, f64)> {
    let unit: String = unit.chars().filter(|c| !matches!(c, ' ' | '.' | '^' | '-')).collect();
    Some(match unit.as_str() {
        "sqft" | "ft2" | "sf" | "squarefeet" | "squarefoot" | "sqfeet" => ("sq ft", FOOT * FOOT),
        "sqyd" | "yd2" | "squareyards" | "squareyard" => ("sq yd", 9.0 * FOOT * FOOT),
        "m2" | "sqm" | "squaremeters" | "squaremetres" | "squaremeter" | "squaremetre" => ("m²", 1.0),
        _ => return None,
    })
}

fn style(unit: &str) -> Style {
    match unit {
        "mm" | "cm" => Style::Small,
        "m" | "m²" | "L" | "m³" => Style::Metric,
        _ => Style::Us,
    }
}

/// Without the noise and zeros at the end.
fn short(v: f64) -> String {
    let text = format!("{v:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// One measurement in metres (or an area in square metres), and how it was read.
#[derive(Debug, PartialEq)]
pub struct Measurement {
    pub value: f64,
    pub shown: String,
    pub is_metric: bool,
    pub is_area: bool,
}

/// The errors complete `"part" ...`.
fn measurement(part: &str, notes: &mut Vec<String>) -> Result<Measurement, String> {
    if ["radius", "diameter", "dia"].iter().any(|w| part.contains(w)) {
        return Err("has a word besides the unit. Write only the number and unit; for a round shape that is the diameter (twice the radius)".into());
    }
    let (number, rest) = written(part)?;
    if let Some((unit, factor)) = area_unit(rest) {
        let v = number.value(style(unit), notes)?;
        return Ok(Measurement { value: v * factor, shown: format!("{} {unit}", short(v)), is_metric: unit == "m²", is_area: true });
    }
    let next_unit = |rest: &str| -> Result<(&'static str, f64, bool, String), String> {
        let r = rest.trim_start_matches([' ', '-']);
        let (name, after) = take(r, |c| !c.is_ascii_digit() && !matches!(c, ' ' | '-' | ','));
        if after.starts_with(',') {
            return Err("has a comma after a unit. Write an x between measurements, and 10 ft 6 in without a comma".into());
        }
        let name = name.trim_end_matches('.');
        if name.is_empty() {
            let n = part.trim();
            return Err(format!("has no unit. Write {n} ft, {n} in, {n} m, {n} cm or {n} mm"));
        }
        let (unit, factor) = length_unit(name).ok_or_else(|| format!("has \"{}\" where a unit should be. Use ft, in, yd, m, cm or mm, and write only numbers and units", shorten(name)))?;
        Ok((unit, factor, name == "'", after.trim_start_matches([' ', '-']).to_string()))
    };
    let (unit, factor, is_quote, rest) = next_unit(rest)?;
    let v = number.value(style(unit), notes)?;
    let is_metric = factor == 1.0 || matches!(unit, "cm" | "mm");
    if rest.is_empty() {
        let mut shown = format!("{} {unit}", short(v));
        // 6.5 ft is not 6 ft 5 in.
        let inches = (v.fract() * 1200.0).round() / 100.0;
        if unit == "ft" && inches > 0.0 && inches < 12.0 && v > 1.0 {
            shown += &format!(" ({} ft {} in)", v.trunc(), short(inches));
        }
        return Ok(Measurement { value: v * factor, shown, is_metric, is_area: false });
    }
    if !rest.starts_with(|c| is_number(c) || c == '/') {
        return Err(format!("has \"{}\" after the unit. Write only numbers and units; the order shows which is which", shorten(&rest)));
    }
    let (small, rest) = written(&rest)?;
    let (small_unit, small_factor, rest) = if rest.is_empty() && is_quote {
        ("in", INCH, String::new())
    } else {
        let (u, f, _, rest) = next_unit(rest).map_err(|_| "has a second number without a clear unit. Write it like 5 ft 6 in, or with an x between measurements".to_string())?;
        (u, f, rest)
    };
    if !rest.is_empty() || !matches!((unit, small_unit), ("ft", "in") | ("yd", "ft") | ("m", "cm" | "mm") | ("cm", "mm")) {
        return Err("has measurements that do not belong together. Write an x between them".into());
    }
    let s = small.value(style(small_unit), notes)?;
    if v.fract() != 0.0 || s * small_factor > factor * (1.0 - 1e-9) {
        return Err(format!("is unclear: with two units, the {unit} must be a whole number and the {small_unit} less than 1 {unit}"));
    }
    let shown = format!("{} {unit} {} {small_unit}", short(v), short(s));
    if is_quote && !part.contains(['"', 'i']) {
        notes.push(format!("{part} was read as {shown}."));
    }
    Ok(Measurement { value: v * factor + s * small_factor, shown, is_metric, is_area: false })
}

/// The measurements in the order written. `order` and `example` are for messages.
pub fn size(text: &str, order: &str, example: &str, notes: &mut Vec<String>) -> Result<Vec<Measurement>, String> {
    let text = cleaned("size", text)?;
    if text.is_empty() {
        return Err(format!("size is missing. Enter {order}, such as {example}."));
    }
    text.split('x')
        .map(|part| {
            let part = part.trim();
            let shown = shorten(part);
            if part.is_empty() {
                return Err(format!("size has an x without a measurement next to it. Enter {order}, such as {example}."));
            }
            let m = measurement(part, notes).map_err(|e| format!("size: \"{shown}\" {e}. Enter {order}, such as {example}."))?;
            let (max, limit) = if m.is_area { (MAX_LENGTH * MAX_LENGTH, "an area must be above 0 and at most 1,000,000 m² (10,763,910 sq ft)") } else { (MAX_LENGTH, "each measurement must be from 1 mm (0.04 in) to 1,000 m (3,280 ft)") };
            let min = if m.is_area { MIN_LENGTH * MIN_LENGTH } else { MIN_LENGTH };
            if !(min * (1.0 - 1e-9)..=max * (1.0 + 1e-9)).contains(&m.value) {
                return Err(format!("size: \"{shown}\" is out of range: {limit}."));
            }
            Ok(m)
        })
        .collect()
}

/// Cubic metres of concrete from one bag, and how that was read.
pub fn bag_yield(text: &str, notes: &mut Vec<String>) -> Result<Option<(f64, String)>, String> {
    let text = cleaned("bag_yield", text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let fail = |e: String| format!("bag_yield: \"{}\" {e}. Enter the concrete that one bag makes, as printed on it, such as 0.6 cu ft or 9 L.", shorten(&text));
    let (number, rest) = written(&text).map_err(fail)?;
    let unit: String = rest.chars().filter(|c| !matches!(c, ' ' | '.' | '^' | '-')).collect();
    let (unit, factor) = match unit.as_str() {
        "" => return Err(fail("has no unit".into())),
        "cuft" | "ft3" | "cf" | "cubicfeet" | "cubicfoot" => ("cu ft", CUBIC_FOOT),
        "cuyd" | "yd3" | "cubicyards" | "cubicyard" => ("cu yd", 27.0 * CUBIC_FOOT),
        "l" | "liter" | "liters" | "litre" | "litres" => ("L", 0.001),
        "m3" | "cum" | "cubicmeters" | "cubicmetres" | "cubicmeter" | "cubicmetre" => ("m³", 1.0),
        _ => return Err(fail("has a unit that is not a volume of concrete. Use cu ft, cu yd, L or m3".into())),
    };
    let v = number.value(style(unit), notes).map_err(fail)?;
    if !(0.001..=0.1).contains(&(v * factor)) {
        return Err(fail("is not a possible yield. It must be from 1 L to 100 L (0.04 to 3.5 cu ft)".into()));
    }
    Ok(Some((v * factor, format!("{} {unit}", short(v)))))
}
