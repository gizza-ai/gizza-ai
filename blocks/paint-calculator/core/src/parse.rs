//! Reads sizes, lists of sizes, coverage and can sizes. Adapted from the parser of
//! concrete-calculator, which is private there. Text with two plausible readings is an
//! error, or is read the usual way and a note says how.

/// For size, doors and windows, which can be lists.
pub const MAX_LIST_CHARS: usize = 2000;
/// For coverage and can_size.
pub const MAX_CHARS: usize = 200;
pub const MAX_ITEMS: usize = 100;
/// Of the same wall, door or window.
pub const MAX_COUNT: f64 = 100.0;
const FOOT: f64 = 0.3048;
const INCH: f64 = 0.0254;
pub const SQUARE_FOOT: f64 = FOOT * FOOT;
/// Metres, for each measurement; an area can be as large as a square of the longest.
pub const MIN_LENGTH: f64 = 0.01;
pub const MAX_LENGTH: f64 = 1000.0;
/// Litres, by definition: 231 cubic inches, and the UK gallon.
pub const US_GALLON: f64 = 3.785411784;
pub const IMPERIAL_GALLON: f64 = 4.54609;

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// Lower case, single spaces, and one spelling for signs that have several.
fn cleaned(field: &str, text: &str, max: usize) -> Result<String, String> {
    if text.chars().nth(max).is_some() {
        return Err(format!("{field} is too long. At most {max} characters are possible."));
    }
    let mut s = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            '′' | '’' | '‘' | '´' | '`' => s.push('\''),
            '″' | '“' | '”' => s.push('"'),
            '×' | '*' | '✕' => s.push('x'),
            '\u{2212}' | '\u{2013}' | '\u{2014}' | '\u{2011}' => s.push('-'),
            '⁄' => s.push('/'),
            '\n' => s.push(';'),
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
    /// Millimetres, centimetres and square metres: 1.500 is unclear too.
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
        "sqft" | "ft2" | "sf" | "squarefeet" | "squarefoot" | "sqfeet" | "sqfoot" => ("sq ft", SQUARE_FOOT),
        "sqyd" | "yd2" | "squareyards" | "squareyard" => ("sq yd", 9.0 * SQUARE_FOOT),
        "m2" | "sqm" | "squaremeters" | "squaremetres" | "squaremeter" | "squaremetre" | "sqmeters" | "sqmetres" => ("m²", 1.0),
        _ => return None,
    })
}

fn style(unit: &str) -> Style {
    match unit {
        "mm" | "cm" | "m²" => Style::Small,
        "m" | "L" | "ml" => Style::Metric,
        _ => Style::Us,
    }
}

/// Without the noise and zeros at the end.
pub fn short(v: f64) -> String {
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
    /// The first unit, for neighbours without one.
    unit: &'static str,
}

/// The errors complete `"part" ...`.
fn measurement(part: &str, notes: &mut Vec<String>) -> Result<Measurement, String> {
    let (number, rest) = written(part)?;
    if let Some((unit, factor)) = area_unit(rest) {
        let v = number.value(style(unit), notes)?;
        return Ok(Measurement { value: v * factor, shown: format!("{} {unit}", short(v)), is_metric: unit == "m²", is_area: true, unit });
    }
    let next_unit = |rest: &str| -> Result<(&'static str, f64, bool, String), String> {
        let r = rest.trim_start_matches([' ', '-']);
        let (name, after) = take(r, |c| !c.is_ascii_digit() && !matches!(c, ' ' | '-' | ','));
        let name = name.trim_end_matches('.');
        if name.is_empty() {
            return Err("has a number without a unit. Write ft, in, yd, m, cm or mm after each one".into());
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
            // 8.6 ft written for 8 ft 6 in. 8.5 ft is that, and is common.
            let after_point = number.digits.split_once('.').map_or("", |d| d.1);
            if !after_point.starts_with('0') && after_point != "5" && after_point.parse().is_ok_and(|n: u32| (1..=11).contains(&n)) {
                notes.push(format!("{shown} is not {} feet {after_point} inches. For that, write {}'{after_point}\".", v.trunc(), v.trunc()));
            }
        }
        return Ok(Measurement { value: v * factor, shown, is_metric, is_area: false, unit });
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
    Ok(Measurement { value: v * factor + s * small_factor, shown, is_metric, is_area: false, unit })
}

/// One entry of a list: a wall, room, door or window, or several equal ones.
#[derive(Debug)]
pub struct Item {
    pub count: u64,
    /// Of one: `wanted` lengths, or one area. Empty for a bare number.
    pub parts: Vec<Measurement>,
}

/// Entries are separated by a semicolon, a line break, a plus, "and", or a comma that is
/// not inside a number.
fn entries(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let digit = |i: Option<usize>| i.and_then(|i| bytes.get(i)).is_some_and(u8::is_ascii_digit);
    text.match_indices([';', '+', '&', ','])
        .filter(|(i, c)| *c != "," || !(digit(i.checked_sub(1)) && digit(Some(i + 1))))
        .map(|(i, _)| i)
        .chain([text.len()])
        .scan(0, |start, i| Some(&text[std::mem::replace(start, i + 1).min(i)..i]))
        .flat_map(|entry| entry.split(" and "))
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .collect()
}

/// A whole number, if the text is only that.
fn count(text: &str) -> Option<f64> {
    (!text.is_empty() && text.len() <= 9 && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse().ok()).flatten()
}

fn is_bare(part: &str) -> bool {
    written(part).is_ok_and(|(_, rest)| rest.trim().is_empty())
}

/// What a list may hold, and how messages describe that.
pub struct Kind<'a> {
    pub field: &'a str,
    /// Lengths of each entry.
    pub wanted: usize,
    /// Such as "length x width x height, such as 12 ft x 15 ft x 8 ft".
    pub write: &'a str,
    /// Whether a number alone is possible, as a count of standard ones.
    pub allows_count: bool,
}

fn item(entry: &str, kind: &Kind, notes: &mut Vec<String>) -> Result<Item, String> {
    let mut parts: Vec<&str> = entry.split('x').map(str::trim).collect();
    if parts.contains(&"") {
        return Err("has an x without a measurement next to it".into());
    }
    if let ([one], true) = (&parts[..], kind.allows_count) {
        if is_bare(one) {
            let n = count(one).ok_or("is not a whole number")?;
            if n > MAX_COUNT {
                return Err(format!("is more than {MAX_COUNT}. A number alone is how many there are; for an area write {one} sq ft or {one} m2"));
            }
            return Ok(Item { count: n as u64, parts: Vec::new() });
        }
    }
    // "2 x 3 ft x 4 ft" and "2 x 30 sq ft": the number of equal ones comes first.
    let mut number = 1.0;
    let has_area = |p: &str| written(p).is_ok_and(|(_, rest)| area_unit(rest).is_some());
    // "10 x 12 x 8 ft" for walls stays an error, because it could be a room.
    let is_clear = kind.allows_count || kind.wanted == 3 || !parts[1..].iter().any(|p| is_bare(p));
    if parts.len() > 1 && is_bare(parts[0]) && (parts.len() == kind.wanted + 1 && is_clear || parts.len() == 2 && has_area(parts[1])) {
        number = count(parts[0]).filter(|n| (1.0..=MAX_COUNT).contains(n)).ok_or_else(|| format!("starts with {}, which is not a possible number of equal ones. It must be a whole number from 1 to {MAX_COUNT}", shorten(parts[0])))?;
        parts.remove(0);
    }
    // "12 x 15 x 8 ft" can only mean feet for all three. With no unit, or with two, it is unclear.
    let bare: Vec<bool> = parts.iter().map(|p| is_bare(p)).collect();
    let mut units = Vec::new();
    for (p, _) in parts.iter().zip(&bare).filter(|(_, bare)| !**bare) {
        units.push(measurement(p, &mut Vec::new())?.unit);
    }
    units.dedup();
    let mut read = Vec::new();
    for (p, bare) in parts.iter().zip(&bare) {
        read.push(match (bare, &units[..]) {
            (false, _) => measurement(p, notes)?,
            (true, [unit]) if length_unit(unit).is_some() => measurement(&format!("{p} {unit}"), notes)?,
            (true, []) => return Err("has no unit, so it could be feet, inches or meters. Write the unit after each number".into()),
            (true, _) => return Err(format!("has no unit after {}. Write one after each number", shorten(p))),
        });
    }
    if let ([unit], true) = (&units[..], bare.contains(&true)) {
        notes.push(format!("In \"{}\", the numbers without a unit were read as {unit} too.", shorten(entry)));
    }
    for m in &read {
        let (min, max, limit) = if m.is_area {
            (MIN_LENGTH * MIN_LENGTH, MAX_LENGTH * MAX_LENGTH, "an area must be above 0 and at most 1,000,000 m² (10,763,910 sq ft)")
        } else {
            (MIN_LENGTH, MAX_LENGTH, "each measurement must be from 1 cm (0.4 in) to 1,000 m (3,280 ft)")
        };
        if !(min * (1.0 - 1e-9)..=max * (1.0 + 1e-9)).contains(&m.value) {
            return Err(format!("is out of range: {limit}"));
        }
    }
    Ok(Item { count: number as u64, parts: read })
}

/// Reads a list. The caller checks the number and kind of the measurements.
pub fn list(text: &str, kind: &Kind, notes: &mut Vec<String>) -> Result<Vec<(String, Item)>, String> {
    let text = cleaned(kind.field, text, MAX_LIST_CHARS)?;
    let entries = entries(&text);
    if entries.len() > MAX_ITEMS {
        return Err(format!("{} has {} entries. At most {MAX_ITEMS} are possible.", kind.field, entries.len()));
    }
    entries
        .into_iter()
        .map(|entry| {
            let shown = shorten(entry);
            item(entry, kind, notes).map(|i| (shown.clone(), i)).map_err(|e| format!("{}: \"{shown}\" {e}. Enter {}.", kind.field, kind.write))
        })
        .collect()
}

/// Name and litres.
fn volume_unit(unit: &str) -> Option<(&'static str, f64)> {
    let unit: String = unit.chars().filter(|c| !matches!(c, ' ' | '.' | '-')).collect();
    Some(match unit.as_str() {
        "gal" | "gallon" | "gallons" | "usgal" | "usgallon" | "usgallons" => ("US gal", US_GALLON),
        "impgal" | "imperialgal" | "imperialgallon" | "imperialgallons" | "impgallon" | "impgallons" | "ukgal" | "ukgallon" | "ukgallons" => ("imperial gal", IMPERIAL_GALLON),
        "qt" | "quart" | "quarts" | "usqt" | "usquart" | "usquarts" => ("US qt", US_GALLON / 4.0),
        "l" | "liter" | "liters" | "litre" | "litres" => ("L", 1.0),
        "ml" | "milliliter" | "milliliters" | "millilitre" | "millilitres" => ("ml", 0.001),
        _ => return None,
    })
}

pub struct Coverage {
    /// Square metres per litre.
    pub value: f64,
    pub shown: String,
    pub is_us: bool,
}

pub const MIN_COVERAGE: f64 = 1.0;
pub const MAX_COVERAGE: f64 = 30.0;

/// None if empty.
pub fn coverage(text: &str, notes: &mut Vec<String>) -> Result<Option<Coverage>, String> {
    let text = cleaned("coverage", text, MAX_CHARS)?.replace(" to ", "-");
    if text.is_empty() {
        return Ok(None);
    }
    let fail = |e: String| format!("coverage: \"{}\" {e}. Enter what the paint covers in one coat, as on the can, such as 350 sq ft/gal or 10 m2/L.", shorten(&text));
    let (number, rest) = written(&text).map_err(|e| fail(e.replace("Write one value", "Write one value; the lower one is safer")))?;
    let (area, volume) = rest.split_once('/').or_else(|| rest.split_once(" per ")).unwrap_or((rest, ""));
    let (area, volume) = (area.trim(), volume.trim());
    let (name, area, unit, litres) = if area.is_empty() && volume.is_empty() {
        let v = number.value(Style::Us, notes).map_err(fail)?;
        let read = if (200.0..=600.0).contains(&v) {
            ("sq ft", SQUARE_FOOT, "US gal", US_GALLON)
        } else if (5.0..=20.0).contains(&v) {
            ("m²", 1.0, "L", 1.0)
        } else {
            return Err(fail("has no unit".into()));
        };
        notes.push(format!("The coverage {} was read as {} {} per {}.", shorten(&text), short(v), read.0, read.2));
        read
    } else {
        let (name, area) = area_unit(area).ok_or_else(|| fail("does not start with an area such as 350 sq ft or 10 m2".into()))?;
        if volume.is_empty() {
            return Err(fail("does not say per what amount of paint. Add /gal or /L".into()));
        }
        let (unit, litres) = volume_unit(volume).ok_or_else(|| fail(format!("has \"{}\" where the amount of paint should be. Use gal (US), imperial gal, qt or L", shorten(volume))))?;
        (name, area, unit, litres)
    };
    // 12.500 m2/L is no thousand.
    let v = number.value(if name == "m²" { Style::Metric } else { Style::Us }, &mut Vec::new()).map_err(fail)?;
    if text.contains(',') {
        notes.push(format!("The coverage {} was read as {} {name} per {unit}.", shorten(&text), short(v)));
    }
    let value = v * area / litres;
    if !(MIN_COVERAGE..=MAX_COVERAGE).contains(&value) {
        return Err(fail("is not a possible coverage. It must be from 1 to 30 m2/L (41 to 1,222 sq ft per US gallon). Check the units".into()));
    }
    Ok(Some(Coverage { value, shown: format!("{} {name} per {unit}", short(v)), is_us: matches!(unit, "US gal" | "US qt") }))
}

pub struct Can {
    pub litres: f64,
    pub shown: String,
    pub is_us: bool,
}

/// None if empty or "auto".
pub fn can(text: &str, notes: &mut Vec<String>) -> Result<Option<Can>, String> {
    let text = cleaned("can_size", text, MAX_CHARS)?;
    if text.is_empty() || text == "auto" {
        return Ok(None);
    }
    let fail = |e: String| format!("can_size: \"{}\" {e}. Enter how much paint is in one can, such as 1 gal, 5 gal, 1 qt or 2.5 L.", shorten(&text));
    let (number, rest) = written(&text).map_err(fail)?;
    if rest.trim().is_empty() {
        return Err(fail("has no unit, so it could be gallons or liters".into()));
    }
    let (unit, litres) = volume_unit(rest).ok_or_else(|| fail(format!("has \"{}\" where a unit should be. Use gal (US), imperial gal, qt, L or ml", shorten(rest.trim()))))?;
    let v = number.value(style(unit), notes).map_err(fail)?;
    if !(0.1..=250.0).contains(&(v * litres)) {
        return Err(fail("is not a possible can. It must be from 0.1 L to 250 L (66 US gallons)".into()));
    }
    Ok(Some(Can { litres: v * litres, shown: format!("{} {unit}", short(v)), is_us: matches!(unit, "US gal" | "US qt") }))
}
