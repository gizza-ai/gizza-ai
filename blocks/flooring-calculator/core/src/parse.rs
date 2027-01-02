//! Reads rooms, tile sizes, box labels, prices and percentages into exact fractions.
//!
//! The accepted forms are few on purpose. A size is `a x b` with units, or one area. Text
//! with two plausible readings is refused, or a note says how it was read.
use gizza_ai_number_text::{plain, read, shorten};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Signed, ToPrimitive, Zero};

pub type Q = BigRational;

/// For room and minus, which are lists.
pub const MAX_LIST_CHARS: usize = 2000;
/// For every other field.
pub const MAX_CHARS: usize = 200;
pub const MAX_ENTRIES: usize = 100;
/// Of one number, so that fractions stay small.
const MAX_DIGITS: usize = 20;

pub fn q(numerator: i64, denominator: i64) -> Q {
    Q::new(numerator.into(), denominator.into())
}

pub fn float(v: &Q) -> f64 {
    v.to_f64().unwrap_or(f64::NAN)
}

/// Metres per foot: 1 in = 25.4 mm exactly.
fn foot() -> Q {
    q(3048, 10_000)
}

pub fn square_foot() -> Q {
    foot() * foot()
}

/// For a number in a message: no noise, no zeros at the end.
pub fn short(v: &Q) -> String {
    plain(float(v), 10)
}

/// What is possible for a value, in metres or square metres.
pub struct Range {
    pub min: Q,
    pub max: Q,
    pub text: &'static str,
}

impl Range {
    fn holds(&self, v: &Q) -> bool {
        *v >= self.min && *v <= self.max
    }
}

/// Lower case, single spaces, and one spelling for signs that have several.
fn cleaned(field: &str, text: &str, max: usize) -> Result<String, String> {
    if text.chars().nth(max).is_some() {
        return Err(format!("{field} is too long. At most {max} characters are possible."));
    }
    let mut s = String::new();
    for c in text.trim().chars().flat_map(char::to_lowercase) {
        let fraction = match c {
            '½' => "1/2",
            '¼' => "1/4",
            '¾' => "3/4",
            '⅓' => "1/3",
            '⅔' => "2/3",
            '⅛' => "1/8",
            '⅜' => "3/8",
            '⅝' => "5/8",
            '⅞' => "7/8",
            _ => "",
        };
        if !fraction.is_empty() {
            s.push(' ');
            s.push_str(fraction);
            continue;
        }
        s.push(match c {
            '′' | '’' | '‘' | '´' | '`' => '\'',
            '″' | '“' | '”' => '"',
            '×' | '*' | '✕' | '✖' => 'x',
            '\u{2212}' | '\u{2013}' | '\u{2014}' | '\u{2010}' | '\u{2011}' => '-',
            '⁄' => '/',
            '²' => '2',
            '\n' => ';',
            c => c,
        });
    }
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    Ok(s.replace("''", "\"").replace(" by ", " x "))
}

/// Plain digits with an optional point, as an exact fraction.
fn exact(plain: &str) -> Result<Q, String> {
    let (whole, fraction) = plain.split_once('.').unwrap_or((plain, ""));
    let digits: BigInt = format!("{whole}{fraction}").parse().map_err(|_| "is not a number".to_string())?;
    Ok(Q::new(digits, BigInt::from(10).pow(fraction.len() as u32)))
}

/// A number of digits, points and commas. `factor` turns it into the unit of `range`.
/// The error completes `"text" ...`.
fn decimal(text: &str, is_us: bool, factor: &Q, range: &Range, notes: &mut Vec<String>) -> Result<Q, String> {
    if text.len() > MAX_DIGITS {
        return Err(format!("has a number of more than {MAX_DIGITS} digits"));
    }
    let number = read(text).map_err(|_| format!("has \"{text}\", which cannot be read as one number. Write it without thousands separators"))?;
    let first = exact(&number.plain)?;
    let comma = text.matches(',').count() == 1 && !text.contains('.');
    let Some(other) = &number.alternative else {
        if comma {
            let (whole, fraction) = text.split_once(',').unwrap_or((text, ""));
            if whole.is_empty() || fraction.is_empty() || fraction.len() > 2 && whole != "0" {
                return Err(format!("has \"{text}\", with a comma in an unusual place. Write it with a decimal point or without separators"));
            }
            notes.push(format!("{text} was read as {}, with a decimal comma.", number.plain));
        }
        return Ok(first);
    };
    // 1,500 and 1.500
    let second = exact(other)?;
    let (possible, other_possible) = (range.holds(&(&first * factor)), range.holds(&(&second * factor)));
    let unclear = || {
        let (a, b) = if first > second { (&number.plain, other) } else { (other, &number.plain) };
        // 1.500 and 1.125 would be unclear again; 1.5 and 1.1250 are not.
        let mut b = b.trim_end_matches('0').trim_end_matches('.').to_string();
        if b.split_once('.').is_some_and(|(_, f)| f.len() == 3) {
            b.push('0');
        }
        Err(format!("has \"{text}\", which could be {a} or {b}. Write one of these"))
    };
    match (comma, is_us) {
        (true, true) if !possible => unclear(),
        (true, true) => {
            notes.push(format!("{text} was read as {}, with a thousands comma.", number.plain));
            Ok(first)
        }
        (false, true) => Ok(first),
        (_, false) if possible && other_possible => unclear(),
        (_, false) if other_possible => {
            notes.push(format!("{text} was read as {}, because {} is not possible here.", plain(float(&second), 12), plain(float(&first), 12)));
            Ok(second)
        }
        (true, false) if possible => {
            notes.push(format!("{text} was read as {}, because {} is not possible here.", plain(float(&first), 12), plain(float(&second), 12)));
            Ok(first)
        }
        _ => Ok(first),
    }
}

/// A number as written, before its unit is known: `12`, `3/4`, `7 1/4` or `7-1/4`.
struct Written<'a> {
    digits: &'a str,
    fraction: Option<Q>,
}

impl Written<'_> {
    fn value(&self, is_us: bool, factor: &Q, range: &Range, notes: &mut Vec<String>) -> Result<Q, String> {
        let whole = if self.digits.is_empty() { Q::zero() } else { decimal(self.digits, is_us, factor, range, notes)? };
        Ok(whole + self.fraction.clone().unwrap_or_else(Q::zero))
    }
}

fn take(text: &str, wanted: impl Fn(char) -> bool) -> (&str, &str) {
    text.split_at(text.find(|c| !wanted(c)).unwrap_or(text.len()))
}

fn is_number(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, '.' | ',')
}

fn fraction(a: &str, b: &str) -> Result<Q, String> {
    let part = |s: &str| s.parse::<i64>().ok().filter(|_| s.len() <= 3);
    match (part(a), part(b)) {
        (Some(a), Some(b)) if 0 < a && a < b && b <= 64 => Ok(q(a, b)),
        _ => Err(format!("has the fraction {}/{}, which cannot be read. Write fractions like 1/2 or 7 1/4, with at most 64 below the line, or decimals like 7.25", shorten(a, 10), shorten(b, 10))),
    }
}

/// The number at the start, and the rest without spaces in front.
fn written(text: &str) -> Result<(Written<'_>, &str), String> {
    if text.starts_with('-') {
        return Err("is negative".into());
    }
    let (first, rest) = take(text, is_number);
    if !first.bytes().any(|b| b.is_ascii_digit()) {
        return Err("does not start with a number".into());
    }
    if let Some(below) = rest.strip_prefix('/') {
        let (b, rest) = take(below, |c| c.is_ascii_digit());
        if b.is_empty() {
            // A price: 45/box
            return Ok((Written { digits: first, fraction: None }, rest_of(text, first)));
        }
        return Ok((Written { digits: "", fraction: Some(fraction(first, b)?) }, rest.trim_start()));
    }
    if let Some(second) = rest.strip_prefix([' ', '-']) {
        let (a, after) = take(second.trim_start_matches([' ', '-']), is_number);
        if !a.is_empty() {
            let Some(below) = after.strip_prefix('/').filter(|_| first.bytes().all(|b| b.is_ascii_digit())) else {
                return Err(if rest.trim_start().starts_with('-') { "has a range or a minus between two numbers. Write one value".into() } else { format!("has the two numbers {} and {} next to each other. Write one number without spaces, or an x between two sides", shorten(first, 20), shorten(a, 20)) });
            };
            let (b, rest) = take(below, |c| c.is_ascii_digit());
            return Ok((Written { digits: first, fraction: Some(fraction(a, b)?) }, rest.trim_start()));
        }
    }
    Ok((Written { digits: first, fraction: None }, rest.trim_start()))
}

fn rest_of<'a>(text: &'a str, start: &str) -> &'a str {
    text.get(start.len()..).unwrap_or("").trim_start()
}

/// Its name, metres, and whether it is a US unit.
fn length_unit(unit: &str) -> Option<(&'static str, Q, bool)> {
    Some(match unit {
        "'" | "ft" | "foot" | "feet" => ("ft", foot(), true),
        "\"" | "in" | "inch" | "inches" => ("in", foot() / q(12, 1), true),
        "yd" | "yds" | "yard" | "yards" => ("yd", foot() * q(3, 1), true),
        "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => ("mm", q(1, 1000), false),
        "cm" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => ("cm", q(1, 100), false),
        "m" | "meter" | "meters" | "metre" | "metres" => ("m", q(1, 1), false),
        _ => return None,
    })
}

/// Its name, square metres, and whether it is a US unit.
pub fn area_unit(unit: &str) -> Option<(&'static str, Q, bool)> {
    let unit = unit.replace("sq.", "sq").replace("^2", "2");
    Some(match unit.trim_end_matches('.').trim_end() {
        "sq ft" | "sqft" | "ft2" | "sf" | "square feet" | "square foot" | "square ft" | "sq feet" | "sq foot" => ("sq ft", square_foot(), true),
        "sq yd" | "sqyd" | "yd2" | "square yards" | "square yard" | "sq yards" | "sq yard" => ("sq yd", square_foot() * q(9, 1), true),
        "m2" | "sqm" | "sq m" | "square meters" | "square metres" | "square meter" | "square metre" | "sq meters" | "sq metres" => ("m²", q(1, 1), false),
        _ => return None,
    })
}

/// One side in metres.
struct Side {
    value: Q,
    shown: String,
    unit: &'static str,
    is_us: bool,
    /// 12 ft 6 in
    is_compound: bool,
}

/// The errors complete `"part" ...`.
fn side(part: &str, range: &Range, notes: &mut Vec<String>) -> Result<Side, String> {
    let (number, rest) = written(part)?;
    let (name, rest) = take(rest, |c| !c.is_ascii_digit() && !matches!(c, ' ' | '-' | '.' | ','));
    let rest = rest.strip_prefix('.').unwrap_or(rest);
    let (unit, factor, is_us) = length_unit(name).ok_or_else(|| {
        let name = if name.is_empty() { rest } else { name };
        format!("has \"{}\" where a unit should be. Use ft, in, yd, m, cm or mm, and write only numbers and units", shorten(name, 30))
    })?;
    let v = number.value(is_us, &factor, range, notes)?;
    let mut rest = rest.trim_start();
    // Architects write 12'-6".
    if unit == "ft" {
        rest = rest.strip_prefix('-').map_or(rest, str::trim_start);
    }
    if rest.is_empty() {
        if part.ends_with('-') {
            return Err("ends with a minus".into());
        }
        let mut shown = format!("{} {unit}", short(&v));
        let after_point = number.digits.split_once('.').map_or("", |d| d.1);
        // 8.6 ft written for 8 ft 6 in. 8.5 ft is that, and is common.
        if unit == "ft" && after_point != "5" && !after_point.starts_with('0') && after_point.parse().is_ok_and(|n: u32| (1..=11).contains(&n)) {
            let inches = v.fract() * q(12, 1);
            shown += &format!(" ({} ft {} in)", v.trunc(), short(&inches));
            notes.push(format!("{shown} is not {} ft {after_point} in. For that, write {} ft {after_point} in.", v.trunc(), v.trunc()));
        }
        return Ok(Side { value: v * factor, shown, unit, is_us, is_compound: false });
    }
    let apart = "has measurements that do not belong together. Write 12 ft 6 in for feet and inches, an x between the two sides, and areas to leave out in minus";
    if !rest.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return Err(format!("has \"{}\" after the unit. Write only numbers and units, with an x between the two sides", shorten(rest, 30)));
    }
    let (small, after) = written(rest)?;
    let after = after.strip_suffix('.').unwrap_or(after);
    // 12' 6 is common, 12 ft 6 is not.
    let implied = after.is_empty() && name == "'";
    let (small_unit, small_factor, small_us) = length_unit(if implied { "in" } else { after }).ok_or(apart)?;
    if !matches!((unit, small_unit), ("ft", "in") | ("yd", "ft") | ("m", "cm")) {
        return Err(apart.into());
    }
    let limit = Range { min: Q::zero(), max: factor.clone(), text: "" };
    let s = small.value(small_us, &small_factor, &limit, notes)?;
    let extra = &s * &small_factor;
    if !v.is_integer() || extra >= factor {
        return Err(format!("is unclear: with two units, the {unit} must be a whole number and the {small_unit} less than 1 {unit}"));
    }
    let shown = format!("{} {unit} {} {small_unit}", short(&v), short(&s));
    if implied {
        notes.push(format!("{part} was read as {shown}."));
    }
    Ok(Side { value: v * factor + extra, shown, unit, is_us, is_compound: true })
}

/// One rectangle or area, in square metres.
pub struct Area {
    pub value: Q,
    pub shown: String,
    pub is_us: bool,
}

/// What a size may be, and how messages describe that.
pub struct Kind {
    pub field: &'static str,
    pub side: Range,
    /// None if an area is not possible.
    pub area: Option<Range>,
    /// Completes "Enter ...".
    pub write: &'static str,
    /// What to do with a third measurement.
    pub third: &'static str,
    /// What to do with one length.
    pub one: &'static str,
    /// For two numbers without a unit.
    pub units: &'static str,
}

fn is_bare(part: &str) -> bool {
    written(part).is_ok_and(|(_, rest)| rest.is_empty())
}

fn in_range(v: &Q, range: &Range) -> Result<(), String> {
    if range.holds(v) { Ok(()) } else { Err(format!("is out of range: {}. Check the unit", range.text)) }
}

fn area(text: &str, range: &Range, notes: &mut Vec<String>) -> Result<Option<Area>, String> {
    let Ok((number, rest)) = written(text) else { return Ok(None) };
    let Some((unit, factor, is_us)) = area_unit(rest) else { return Ok(None) };
    let v = number.value(is_us, &factor, range, notes)?;
    let shown = format!("{} {unit}", short(&v));
    let value = v * factor;
    in_range(&value, range)?;
    Ok(Some(Area { value, shown, is_us }))
}

/// The two sides, shortest first, or None for an area.
fn rectangle(entry: &str, kind: &Kind, notes: &mut Vec<String>) -> Result<(Area, Option<[Q; 2]>), String> {
    let parts: Vec<&str> = entry.split('x').map(str::trim).collect();
    let has_area = |p: &str| written(p).is_ok_and(|(_, rest)| area_unit(rest).is_some());
    if let [one] = parts[..] {
        if has_area(one) {
            let Some(range) = &kind.area else { return Err("is an area, but both sides are needed".into()) };
            if let Some(area) = area(one, range, notes)? {
                return Ok((area, None));
            }
        }
        if is_bare(one) {
            return Err(format!("has no unit and is one number. {}", kind.one));
        }
        // A spelling mistake gets its own message.
        side(one, &kind.side, &mut Vec::new())?;
        return Err(format!("is only one length. {}", kind.one));
    }
    if parts.contains(&"") {
        return Err("has an x without a measurement next to it".into());
    }
    let [a, b] = parts[..] else {
        return Err(format!("has {} measurements, but 2 are needed. {}", parts.len(), kind.third));
    };
    if has_area(a) || has_area(b) {
        return Err("has an area next to an x. Write two lengths, or one area alone".into());
    }
    let sides = match (is_bare(a), is_bare(b)) {
        (true, true) => return Err(format!("has no unit. {}", kind.units)),
        (false, false) => [side(a, &kind.side, notes)?, side(b, &kind.side, notes)?],
        (first, _) => {
            let (bare, other) = if first { (a, b) } else { (b, a) };
            let other = side(other, &kind.side, notes)?;
            let same = side(&format!("{bare} {}", other.unit), &kind.side, notes)?;
            // 12 x 24 in is the usual way to write it.
            if !first || other.is_compound {
                notes.push(format!("In \"{}\", {bare} was read as {} too.", shorten(entry, 40), other.unit));
            }
            // 4 m x 350
            let (small, large) = if same.value < other.value { (&same.value, &other.value) } else { (&other.value, &same.value) };
            if *large > small * q(30, 1) {
                return Err(format!("has a unit for only one number, and the two are very different. Write a unit after {bare} too"));
            }
            if first { [same, other] } else { [other, same] }
        }
    };
    for s in &sides {
        in_range(&s.value, &kind.side)?;
    }
    let [a, b] = sides;
    let area = Area { value: &a.value * &b.value, shown: format!("{} × {}", a.shown, b.shown), is_us: a.is_us || b.is_us };
    if let Some(range) = &kind.area {
        in_range(&area.value, range)?;
    }
    Ok((area, Some(if a.value <= b.value { [a.value, b.value] } else { [b.value, a.value] })))
}

/// Entries are separated by a semicolon, a line break, a plus, "and", or a comma that is
/// not inside a number.
fn entries(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let digit = |i: Option<usize>| i.and_then(|i| bytes.get(i)).is_some_and(u8::is_ascii_digit);
    let mut start = 0;
    let mut out = Vec::new();
    let cuts = text.match_indices([';', '+', ',']).filter(|(i, c)| *c != "," || !(digit(i.checked_sub(1)) && digit(Some(i + 1)))).map(|(i, _)| i);
    for end in cuts.chain([text.len()]) {
        out.extend(text[start..end].split(" and ").map(str::trim).filter(|e| !e.is_empty()));
        start = end + 1;
    }
    out
}

fn is_none(text: &str) -> bool {
    matches!(text, "" | "none" | "no" | "0")
}

/// Rectangles and areas. Empty if there is nothing.
pub fn list(text: &str, kind: &Kind, notes: &mut Vec<String>) -> Result<Vec<Area>, String> {
    let text = cleaned(kind.field, text, MAX_LIST_CHARS)?;
    if is_none(&text) {
        return Ok(Vec::new());
    }
    let entries = entries(&text);
    if entries.len() > MAX_ENTRIES {
        return Err(format!("{} has {} entries. At most {MAX_ENTRIES} are possible. Enter a total area instead.", kind.field, entries.len()));
    }
    if entries.is_empty() {
        return Err(format!("{}: there is no size. Enter {}.", kind.field, kind.write));
    }
    entries.into_iter().map(|e| rectangle(e, kind, notes).map(|r| r.0).map_err(|m| fail(kind.field, e, &m, kind.write))).collect()
}

fn fail(field: &str, text: &str, message: &str, write: &str) -> String {
    format!("{field}: \"{}\" {}. Enter {write}.", shorten(text, 40), message.trim_end_matches('.'))
}

/// The two sides of a tile or plank, shortest first.
pub fn tile(text: &str, kind: &Kind, notes: &mut Vec<String>) -> Result<Option<(Area, [Q; 2])>, String> {
    let text = cleaned(kind.field, text, MAX_CHARS)?;
    if text.is_empty() {
        return Ok(None);
    }
    if entries(&text).len() != 1 || text.contains([';', '+']) {
        return Err(fail(kind.field, &text, "is more than one size. Calculate each tile size on its own, with the area that it covers", kind.write));
    }
    match rectangle(&text, kind, notes).map_err(|m| fail(kind.field, &text, &m, kind.write))? {
        (area, Some(sides)) => Ok(Some((area, sides))),
        _ => Err(fail(kind.field, &text, "is an area", kind.write)),
    }
}

/// What the label of a box says that it covers.
pub fn coverage(text: &str, range: &Range, notes: &mut Vec<String>) -> Result<Option<Area>, String> {
    let (field, write) = ("box_coverage", "the area on the label of a box, such as 22.5 sq ft or 1.44 m2");
    let text = cleaned(field, text, MAX_CHARS)?;
    if text.is_empty() {
        return Ok(None);
    }
    let bare = text.strip_suffix("per box").or_else(|| text.strip_suffix("/box")).or_else(|| text.strip_suffix("/ box")).map_or(text.as_str(), str::trim_end);
    if is_bare(bare) {
        return Err(fail(field, &text, "has no unit, so it could be square feet or square meters", write));
    }
    match area(bare, range, notes).map_err(|m| fail(field, &text, &m, write))? {
        Some(a) => Ok(Some(a)),
        None => Err(fail(field, &text, "is not one number with an area unit", write)),
    }
}

/// A number with nothing around it, for percentages and counts.
fn alone(text: &str) -> Result<Q, String> {
    if text.starts_with('-') {
        return Err("is negative".into());
    }
    if text.contains(' ') {
        return Err("is not one number. Write only the number, without spaces".into());
    }
    let number = read(text).map_err(|_| "is not a number".to_string())?;
    if number.plain.len() > MAX_DIGITS {
        return Err("has too many digits".into());
    }
    if number.alternative.is_some() || text.contains(',') && text.split_once(',').is_some_and(|(_, f)| f.len() > 2) {
        return Err("has a separator that can mean two things. Write it without a separator".into());
    }
    exact(&number.plain)
}

/// None if empty.
pub fn percent(text: &str, max: i64) -> Result<Option<Q>, String> {
    let (field, write) = ("waste_percent", "a number from 0 to 50, such as 10 for 10%");
    let text = cleaned(field, text, MAX_CHARS)?;
    if text.is_empty() {
        return Ok(None);
    }
    let fail = |m: &str| fail(field, &text, m, write);
    let v = alone(text.strip_suffix('%').map_or(text.as_str(), str::trim_end)).map_err(|m| fail(&m))?;
    if v > q(max, 1) {
        return Err(fail("is too much"));
    }
    if v > Q::zero() && v < q(1, 1) {
        return Err(fail(&format!("could be {}% or {}%", short(&v), short(&(&v * q(100, 1))))));
    }
    if v > q(1, 1) && v < q(2, 1) {
        return Err(fail(&format!("could be {}% or a factor, which is {}% extra", short(&v), short(&((&v - q(1, 1)) * q(100, 1))))));
    }
    Ok(Some(v))
}

/// None if empty.
pub fn count(text: &str, max: i64) -> Result<Option<i64>, String> {
    let (field, write) = ("pieces_per_box", "how many tiles or planks are in one box, as a whole number such as 8");
    let text = cleaned(field, text, MAX_CHARS)?;
    if text.is_empty() {
        return Ok(None);
    }
    let fail = |m: &str| fail(field, &text, m, write);
    let bare = text.strip_suffix("per box").or_else(|| text.strip_suffix("/box")).map_or(text.as_str(), str::trim_end);
    let bare = PIECE.iter().find_map(|w| bare.strip_suffix(w)).map_or(bare, str::trim_end);
    if area_unit(written(bare).map_or("", |w| w.1)).is_some() {
        return Err(fail("is an area. Use box_coverage for that"));
    }
    let v = alone(bare).map_err(|m| fail(&m))?;
    if !v.is_integer() {
        return Err(fail("is not a whole number"));
    }
    if v < q(1, 1) || v > q(max, 1) {
        return Err(fail(&format!("is not from 1 to {max}")));
    }
    Ok(v.to_i64())
}

/// The longest spelling first, for taking it off the end.
const PIECE: [&str; 9] = ["pieces", "piece", "pcs", "pc", "tiles", "tile", "planks", "plank", "boards"];
const BOX: [&str; 5] = ["box", "carton", "case", "pack", "bx"];
const CURRENCIES: [&str; 13] = ["$", "€", "£", "¥", "₹", "usd", "eur", "gbp", "cad", "aud", "nzd", "chf", "inr"];

#[derive(Debug, PartialEq)]
pub enum Per {
    Box,
    Piece,
    /// Name and square metres of the unit.
    Area(&'static str, Q),
}

pub struct Price {
    pub value: Q,
    /// "$", "USD " or nothing, for in front of an amount.
    pub currency: String,
    pub per: Per,
}

/// None if empty.
pub fn price(text: &str, max: i64, notes: &mut Vec<String>) -> Result<Option<Price>, String> {
    let (field, write) = ("price", "an amount and what it is for, such as 45 per box, 2.10 per piece, 3.49 per sq ft or 30 per m2");
    let text = cleaned(field, text, MAX_CHARS)?;
    if text.is_empty() {
        return Ok(None);
    }
    let fail = |m: &str| fail(field, &text, m, write);
    let symbol = |s: &str| CURRENCIES.iter().find(|c| s.starts_with(**c)).copied();
    let front = symbol(&text);
    let amount = text.strip_prefix(front.unwrap_or("")).unwrap_or(&text).trim_start();
    let (number, rest) = written(amount).map_err(|m| fail(&m))?;
    if number.fraction.is_some() {
        return Err(fail("has a fraction"));
    }
    let back = symbol(rest);
    if front.is_some() && back.is_some() {
        return Err(fail("has two currencies"));
    }
    let rest = rest.strip_prefix(back.unwrap_or("")).unwrap_or(rest).trim_start();
    let per = rest.strip_prefix('/').or_else(|| rest.strip_prefix("per ")).map(str::trim);
    let per = match per {
        None if rest.is_empty() => return Err(fail("does not say what it is for")),
        None => return Err(fail(&format!("has \"{}\" after the amount", shorten(rest, 30)))),
        Some(p) if BOX.contains(&p) => Per::Box,
        Some(p) if PIECE.contains(&p) || p == "board" => Per::Piece,
        Some(p) => match area_unit(p) {
            Some((name, factor, _)) => Per::Area(name, factor),
            None => return Err(fail(&format!("has \"{}\" where box, piece, sq ft or m2 should be", shorten(p, 30)))),
        },
    };
    let range = Range { min: q(1, 1000), max: q(max, 1), text: "" };
    // Not US, so that 1,500 is refused if it could be 1.5.
    let value = decimal(number.digits, false, &q(1, 1), &range, notes).map_err(|m| fail(&m))?;
    if !value.is_positive() || value > range.max {
        return Err(fail(&format!("must be above 0 and at most {max}")));
    }
    let currency = front.or(back).map_or(String::new(), |c| if c.len() == 3 && c.is_ascii() { format!("{} ", c.to_uppercase()) } else { c.to_string() });
    Ok(Some(Price { value, currency, per }))
}
