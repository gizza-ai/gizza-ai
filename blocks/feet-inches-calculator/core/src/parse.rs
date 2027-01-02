//! Reads one length as written from a tape measure, or a plain number.
//!
//! The text is split into parts first and the hyphens are kept as separators, so that the
//! one in `3-1/2` is never a minus.
use crate::show::{self, feet_inches, int, ratio, Rat};
use gizza_ai_number_text as number;
use num_traits::{Signed, Zero};

/// Characters per field.
pub const MAX_CHARS: usize = 100;
/// No number in the input may be larger, also in a fraction.
pub const MAX_NUMBER: i64 = 1_000_000_000;
/// Digits after the point.
pub const MAX_DECIMALS: usize = 12;

const WRITE: &str = "Write for example 5' 3 1/2\", 5 ft 3.5 in, 63 1/2\" or 1615 mm.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Yard,
    Foot,
    Inch,
    Metre,
    Centimetre,
    Millimetre,
}
use Unit::*;

impl Unit {
    pub fn symbol(self) -> &'static str {
        match self {
            Yard => "yd",
            Foot => "ft",
            Inch => "in",
            Metre => "m",
            Centimetre => "cm",
            Millimetre => "mm",
        }
    }

    pub fn is_metric(self) -> bool {
        matches!(self, Metre | Centimetre | Millimetre)
    }

    /// 1 in = 25.4 mm exactly (international yard and pound agreement, 1959).
    pub fn inches(self) -> Rat {
        match self {
            Yard => int(36),
            Foot => int(12),
            Inch => int(1),
            Metre => ratio(5000, 127),
            Centimetre => ratio(50, 127),
            Millimetre => ratio(5, 127),
        }
    }

    fn from_word(word: &str) -> Option<Unit> {
        Some(match word {
            "yd" | "yds" | "yard" | "yards" => Yard,
            "ft" | "foot" | "feet" => Foot,
            "in" | "ins" | "inch" | "inches" => Inch,
            "m" | "meter" | "meters" | "metre" | "metres" => Metre,
            "cm" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => Centimetre,
            "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => Millimetre,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug)]
pub enum Value {
    /// In inches.
    Length(Rat),
    Number(Rat),
}

#[derive(Clone, Debug)]
pub struct Reading {
    pub value: Value,
    /// The parts with their units in words: `5 ft 3 1/2 in`.
    pub read_as: String,
    /// The same in a calculation: `5' 3 1/2"`, `1000 mm` or `5`.
    pub short: String,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug)]
enum Token {
    Num(String),
    /// Numerator, denominator.
    Frac(i64, i64),
    Slash,
    Unit(Unit),
    /// True if there is a space in front of it, as around a minus.
    Dash(bool),
    Comma,
    And,
}

fn vulgar(c: char) -> Option<(i64, i64)> {
    Some(match c {
        '½' => (1, 2),
        '¼' => (1, 4),
        '¾' => (3, 4),
        '⅛' => (1, 8),
        '⅜' => (3, 8),
        '⅝' => (5, 8),
        '⅞' => (7, 8),
        '⅓' => (1, 3),
        '⅔' => (2, 3),
        '⅕' => (1, 5),
        '⅖' => (2, 5),
        '⅗' => (3, 5),
        '⅘' => (4, 5),
        '⅙' => (1, 6),
        '⅚' => (5, 6),
        '⅐' => (1, 7),
        '⅑' => (1, 9),
        '⅒' => (1, 10),
        _ => return None,
    })
}

fn is_foot_mark(c: char) -> bool {
    matches!(c, '\'' | '′' | '’' | '‘' | '‛' | '´' | '`' | 'ʹ' | 'ʼ' | '＇' | '‵')
}

fn is_inch_mark(c: char) -> bool {
    matches!(c, '"' | '″' | '”' | '“' | '‟' | '„' | 'ʺ' | '＂' | '‶' | '˝')
}

fn is_hyphen(c: char) -> bool {
    matches!(c, '-' | '\u{2010}' | '\u{2011}' | '–' | '—' | '\u{fe63}' | '\u{ff0d}')
}

fn is_hidden(c: char) -> bool {
    matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}' | '\u{2066}'..='\u{2069}')
}

const AREA: &str = "is an area or a volume, and this field takes one length. Give the sides as lengths, with multiply.";

fn tokens(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied().unwrap_or(' ');
        let start = i;
        i += 1;
        if c.is_whitespace() {
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && next.is_ascii_digit()) {
            while i < chars.len() && (chars[i].is_ascii_digit() || matches!(chars[i], '.' | ',')) {
                i += 1;
            }
            // 5, 3 or 5,' : the comma is not part of the number.
            while chars[i - 1] == ',' {
                i -= 1;
            }
            out.push(Token::Num(chars[start..i].iter().collect()));
        } else if let Some((n, d)) = vulgar(c) {
            out.push(Token::Frac(n, d));
        } else if matches!(c, '/' | '⁄' | '∕') {
            out.push(Token::Slash);
        } else if is_foot_mark(c) {
            // Two single marks are an inch mark.
            if is_foot_mark(next) {
                i += 1;
                out.push(Token::Unit(Inch));
            } else {
                out.push(Token::Unit(Foot));
            }
        } else if is_inch_mark(c) {
            out.push(Token::Unit(Inch));
        } else if is_hyphen(c) {
            out.push(Token::Dash(start > 0 && chars[start - 1].is_whitespace()));
        } else if c == ',' {
            out.push(Token::Comma);
        } else if c == '&' {
            out.push(Token::And);
        } else if c == '.' && matches!(out.last(), Some(Token::Unit(_))) {
            // ft. and in.
        } else if c.is_alphabetic() {
            while i < chars.len() && chars[i].is_alphabetic() && vulgar(chars[i]).is_none() {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let lower = word.to_lowercase();
            if lower == "and" {
                out.push(Token::And);
            } else if let Some(unit) = Unit::from_word(&lower) {
                // 12 ft2, or 12ft2 for 12 ft 2 in
                let rest: String = chars[i..].iter().collect();
                if matches!(rest.as_str(), "2" | "3" | "²" | "³" | "^2" | "^3") && (!rest.starts_with(['2', '3']) || chars[start.saturating_sub(1)].is_whitespace()) {
                    let inches = if unit == Foot && rest.len() == 1 { format!(" For {rest} inches after the feet, write a space in between: ft {rest} in.") } else { String::new() };
                    return Err(format!("In {field}, \"{word}{rest}\" {AREA}{inches}"));
                }
                if unit.is_metric() && lower.len() <= 2 && word != lower {
                    notes.push(format!("In {field}, \"{word}\" was read as {lower}."));
                }
                out.push(Token::Unit(unit));
            } else if matches!(lower.as_str(), "sq" | "square" | "sqft" | "cu" | "cubic" | "cuft" | "sf" | "cy") {
                return Err(format!("In {field}, \"{word}\" {AREA}"));
            } else if matches!(lower.as_str(), "x" | "by" | "times" | "plus" | "minus") {
                return Err(operator(field, &word));
            } else {
                let word = number::shorten(&word, 20);
                return Err(format!("In {field}, \"{word}\" is not a unit this tool knows. Use ', \", ft, in, yd, mm, cm or m, and no other words. {WRITE}"));
            }
        } else if matches!(c, '+' | '*' | '×' | '·' | '÷' | '=' | '\u{2212}' | ':') {
            return Err(operator(field, &c.to_string()));
        } else if matches!(c, '²' | '³' | '^') {
            return Err(format!("In {field}, \"{c}\" {AREA}"));
        } else if c == ';' {
            return Err(one_length(field));
        } else if c == '%' {
            return Err(format!("In {field}, % cannot be read. Write 50% as 0.5."));
        } else {
            return Err(format!("In {field}, \"{c}\" cannot be read. {WRITE}"));
        }
    }
    Ok(out)
}

fn operator(field: &str, sign: &str) -> String {
    format!("In {field}, \"{sign}\" is a calculation, and each field takes one length. Put the lengths in a, b and c, and choose the operation.")
}

fn one_length(field: &str) -> String {
    format!("{} has more than one length, or its parts are not in order. Give one length per field, with the largest unit first and each unit once. {WRITE}", capital(field))
}

pub fn capital(field: &str) -> String {
    format!("Field {field}")
}

/// A number or a fraction, with the text it is shown as.
#[derive(Clone, Debug)]
struct Part {
    value: Rat,
    text: String,
    fraction: Option<(i64, i64)>,
    point_note: Option<String>,
    comma_note: Option<String>,
}

impl Part {
    fn whole(&self) -> bool {
        self.fraction.is_none() && self.value.is_integer()
    }
}

fn read_number(field: &str, text: &str) -> Result<Part, String> {
    let n = number::read(text).map_err(|e| format!("In {field}: {e}"))?;
    let (whole, decimals) = n.plain.split_once('.').unwrap_or((&n.plain, ""));
    if decimals.len() > MAX_DECIMALS {
        return Err(format!("In {field}, \"{}\" has more than {MAX_DECIMALS} decimals. Round it.", number::shorten(text, 30)));
    }
    let all: num_bigint::BigInt = format!("{whole}{decimals}").parse().map_err(|_| format!("In {field}, \"{text}\" is not a number."))?;
    let value = Rat::new(all, num_bigint::BigInt::from(10).pow(decimals.len() as u32));
    if value > int(MAX_NUMBER) {
        return Err(too_large(field, text));
    }
    let decimals = decimals.trim_end_matches('0');
    let shown = if decimals.is_empty() { whole.to_string() } else { format!("{whole}.{decimals}") };
    let note = n.note.map(|note| format!("In {field}, {note}"));
    let (point_note, comma_note) = if text.contains(',') { (None, note) } else { (note, None) };
    Ok(Part { value, text: shown, fraction: None, point_note, comma_note })
}

fn too_large(field: &str, text: &str) -> String {
    format!("In {field}, \"{}\" is too large. The largest number is 1,000,000,000.", number::shorten(text, 30))
}

fn read_fraction(field: &str, n: &str, d: &str) -> Result<Part, String> {
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if !digits(n) || !digits(d) {
        return Err(format!("In {field}, the fraction {}/{} needs whole numbers, such as 1/2 or 13/16.", number::shorten(n, 20), number::shorten(d, 20)));
    }
    let read = |s: &str| s.parse::<i64>().ok().filter(|v| *v <= MAX_NUMBER).ok_or_else(|| too_large(field, s));
    fraction(field, read(n)?, read(d)?)
}

fn fraction(field: &str, n: i64, d: i64) -> Result<Part, String> {
    if d == 0 {
        return Err(format!("In {field}, the fraction {n}/0 divides by zero. Write for example {n}/16."));
    }
    Ok(Part { value: ratio(n, d), text: format!("{n}/{d}"), fraction: Some((n, d)), point_note: None, comma_note: None })
}

/// Values up to a unit, or up to the end.
struct Group {
    parts: Vec<Part>,
    unit: Option<Unit>,
}

fn groups(field: &str, tokens: Vec<Token>, notes: &mut Vec<String>) -> Result<Vec<Group>, String> {
    let mut out: Vec<Group> = Vec::new();
    let mut parts: Vec<Part> = Vec::new();
    let mut spaced = false;
    // A separator is waiting for the next value.
    let mut waiting = false;
    let unclear = || format!("{} could not be read. {WRITE}", capital(field));
    let mut it = tokens.into_iter().peekable();
    while let Some(token) = it.next() {
        match token {
            Token::Num(n) => {
                if matches!(it.peek(), Some(Token::Slash)) {
                    it.next();
                    let Some(Token::Num(d)) = it.next() else {
                        return Err(format!("In {field}, the fraction {}/ has no number below the line. Write for example 1/2.", number::shorten(&n, 20)));
                    };
                    parts.push(read_fraction(field, &n, &d)?);
                    if matches!(it.peek(), Some(Token::Slash)) {
                        return Err(unclear());
                    }
                } else {
                    parts.push(read_number(field, &n)?);
                }
                waiting = false;
            }
            Token::Frac(n, d) => {
                parts.push(fraction(field, n, d)?);
                waiting = false;
            }
            Token::Slash => return Err(unclear()),
            Token::Unit(unit) => {
                if parts.is_empty() {
                    return Err(format!("In {field}, there is no number before {}. {WRITE}", unit.symbol()));
                }
                // 6-inch
                waiting = false;
                out.push(Group { parts: std::mem::take(&mut parts), unit: Some(unit) });
            }
            Token::Dash(_) | Token::And | Token::Comma => {
                let comma = matches!(token, Token::Comma);
                if waiting || (parts.is_empty() && out.is_empty()) || (comma && !parts.is_empty()) {
                    return Err(unclear());
                }
                if let Token::Dash(space) = token {
                    spaced |= space && !matches!(it.peek(), Some(Token::Unit(_)));
                }
                waiting = true;
            }
        }
    }
    if waiting {
        return Err(format!("{} ends with a separator, so something is missing. {WRITE}", capital(field)));
    }
    if !parts.is_empty() {
        out.push(Group { parts, unit: None });
    }
    if spaced {
        notes.push(format!("In {field}, the hyphen was read as a separator, as on drawings, not as a minus. To subtract, put the second length in the next field and choose subtract."));
    }
    Ok(out)
}

/// `3`, `3.5`, `1/2` or `3 1/2`.
fn mixed(field: &str, parts: &[Part], unit: Option<Unit>, notes: &mut Vec<String>) -> Result<Option<(Rat, String)>, String> {
    let (value, text) = match parts {
        [one] => {
            if let Some((n, d)) = one.fraction {
                glued(field, n, d, notes);
            }
            (one.value.clone(), one.text.clone())
        }
        [whole, part] if part.fraction.is_some() && whole.fraction.is_none() => {
            if !whole.whole() {
                return Err(format!("In {field}, {} {} has decimals and a fraction. Use one of them, such as 3.5 or 3 1/2.", whole.text, part.text));
            }
            if part.value >= int(1) {
                return Err(format!("In {field}, the fraction in {} {} is not less than 1. Check it, and write for example 3 5/8.", whole.text, part.text));
            }
            (&whole.value + &part.value, format!("{} {}", whole.text, part.text))
        }
        _ => return Ok(None),
    };
    if let Some((_, d)) = parts.last().and_then(|p| p.fraction) {
        if unit == Some(Inch) && (3..100).contains(&d) && !(d as u64).is_power_of_two() {
            notes.push(format!("In {field}, {} is not a mark on a tape measure in inches (halves to sixty-fourths). It was used exactly as written.", parts[parts.len() - 1].text));
        }
    }
    Ok(Some((value, text)))
}

/// `31/2"` is often `3 1/2"` that lost its space.
fn glued(field: &str, n: i64, d: i64, notes: &mut Vec<String>) {
    let mut ten = 10;
    while n > d && n / ten > 0 {
        let (front, top) = (n / ten, n % ten);
        if top > 0 && top < d && top * 10 >= ten {
            notes.push(format!("In {field}, {n}/{d} was read as one fraction, {}. If you mean {front} {top}/{d}, write a space in between.", crate::show::mixed_text(&ratio(n, d))));
            return;
        }
        ten *= 10;
    }
}

pub fn read(field: &str, original: &str) -> Result<Reading, String> {
    let text: String = original.chars().filter(|c| !is_hidden(*c)).collect();
    let text = text.trim();
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{} is longer than {MAX_CHARS} characters. Give one length per field. {WRITE}", capital(field)));
    }
    if text.contains(['\n', '\r', '\t', ';']) {
        return Err(one_length(field));
    }
    let (negative, body) = match text.chars().next() {
        Some(c) if is_hyphen(c) || c == '\u{2212}' => (true, text[c.len_utf8()..].trim_start()),
        Some('+') => (false, text[1..].trim_start()),
        _ => (false, text),
    };
    let mut notes = Vec::new();
    let tokens = tokens(field, body, &mut notes)?;
    let groups = groups(field, tokens, &mut notes)?;
    let Some(last) = groups.last() else {
        return Err(format!("{} has no length. {WRITE}", capital(field)));
    };
    let metric = groups.iter().any(|g| g.unit.is_some_and(Unit::is_metric));
    if metric && groups.iter().any(|g| g.unit.is_some_and(|u| !u.is_metric())) {
        return Err(format!("{} mixes feet or inches with metric units. Give the length in one of the two. {WRITE}", capital(field)));
    }
    for part in groups.iter().flat_map(|g| &g.parts) {
        notes.extend(part.comma_note.clone());
        if metric {
            notes.extend(part.point_note.clone());
        }
    }

    // One number without a unit
    if let ([group], None) = (&groups[..], last.unit) {
        if let Some((value, text)) = mixed(field, &group.parts, None, &mut notes)? {
            let sign = if negative && !value.is_zero() { "-" } else { "" };
            let text = format!("{sign}{text}");
            let value = if negative { -value } else { value };
            return Ok(Reading { value: Value::Number(value), read_as: format!("the number {text}, without a unit"), short: text, notes });
        }
    }

    let mut total = Rat::zero();
    let mut shown: Vec<String> = Vec::new();
    let mut before: Option<Unit> = None;
    let mut fractional = false;
    for group in &groups {
        let unit = match (group.unit, before) {
            (Some(unit), _) => unit,
            (None, None | Some(Foot)) => Inch,
            (None, Some(u)) => {
                let after: Vec<&str> = group.parts.iter().map(|p| p.text.as_str()).collect();
                let hint = if u == Inch { " A fraction goes before the inch mark: 3 1/2\"." } else { "" };
                return Err(format!("In {field}, {} after {} has no unit.{hint} {WRITE}", after.join(" "), u.symbol()));
            }
        };
        if before.is_some_and(|b| b.inches() <= unit.inches()) {
            return Err(one_length(field));
        }
        if fractional {
            return Err(format!("In {field}, {} has a fraction or decimals, and a smaller unit follows. Use one of the two: 5.5 ft is 5 ft 6 in.", shown.join(" ")));
        }
        let mut add = |value: &Rat, text: &str, unit: Unit| {
            total += value * unit.inches();
            shown.push(format!("{text} {}", unit.symbol()));
        };
        if let Some((value, text)) = mixed(field, &group.parts, Some(unit), &mut notes)? {
            fractional = !value.is_integer();
            add(&value, &text, unit);
            if group.unit.is_none() {
                let fraction_only = group.parts[0].fraction.is_some();
                let feet = shown.first().cloned().unwrap_or_default();
                let other = if fraction_only { format!(" If you mean a part of a foot, write for example {} {text} ft.", feet.trim_end_matches(" ft")) } else { String::new() };
                notes.push(format!("In {field}, {text} after the feet has no mark and was read as inches.{other}"));
            }
            if group.unit == Some(Foot) {
                decimal_feet(field, &group.parts[0], &mut notes);
            }
            if before == Some(Foot) && unit == Inch && value >= int(12) {
                notes.push(format!("In {field}, {text} in after the feet is a foot or more. It was added as written."));
            }
        } else if unit.is_metric() {
            // 1 500 mm
            let texts: Vec<&str> = group.parts.iter().map(|p| p.text.as_str()).collect();
            let joined = texts.join(" ");
            let plain = group.parts.iter().all(Part::whole).then(|| number::read(&joined).ok()).flatten();
            let Some(n) = plain else {
                return Err(two_numbers(field, &joined, unit));
            };
            let part = read_number(field, &n.plain)?;
            notes.push(format!("In {field}, {joined} was read as one number, {}.", n.plain));
            add(&part.value, &part.text, unit);
        } else {
            // 5 3 1/2 or 5-3-1/2: the first number is the feet.
            let texts: Vec<&str> = group.parts.iter().map(|p| p.text.as_str()).collect();
            let joined = texts.join(" ");
            let (feet, rest) = (&group.parts[0], &group.parts[1..]);
            if unit != Inch || before.is_some() || !feet.whole() {
                return Err(two_numbers(field, &joined, unit));
            }
            let Some((inches, inches_text)) = mixed(field, rest, Some(Inch), &mut notes)? else {
                return Err(two_numbers(field, &joined, unit));
            };
            if inches >= int(12) {
                return Err(format!("In {field}, {joined} could be feet and inches, but {inches_text} is not less than 12. Write the marks, such as 5' 3 1/2\" or 63 1/2\"."));
            }
            add(&feet.value, &feet.text, Foot);
            add(&inches, &inches_text, Inch);
            fractional = !inches.is_integer();
            notes.push(format!("In {field}, {} has no mark and was read as feet: {}.", feet.text, shown.join(" ")));
        }
        before = Some(unit);
    }
    if negative && !total.is_zero() {
        total = -total;
        if shown.len() > 1 {
            notes.push(format!("In {field}, the minus counts for the whole length."));
        }
    }
    let sign = if total.is_negative() { "minus " } else { "" };
    let mut read_as = format!("{sign}{}", shown.join(" "));
    // Very fine fractions are shown as entered, because feet_inches would round them.
    let exact = total.denom() <= &show::FINEST.into();
    let short = if metric || !exact {
        format!("{}{}", if total.is_negative() { "-" } else { "" }, shown.join(" "))
    } else {
        feet_inches(&total)
    };
    // 5.5 ft, 14 in and 2 yd are easier to check with the usual form behind them.
    if !metric && shown.join(" ").replace(" ft", "'").replace(" in", "\"") != short.trim_start_matches('-') {
        read_as += &format!(" {} {}", if exact { "=" } else { "≈" }, feet_inches(&total));
    }
    Ok(Reading { value: Value::Length(total), read_as, short, notes })
}

/// 5.5 ft is often written for 5 ft 5 in, and 5.11 ft for 5 ft 11 in.
fn decimal_feet(field: &str, part: &Part, notes: &mut Vec<String>) {
    let Some((feet, decimals)) = part.text.split_once('.') else { return };
    let Some(inches) = decimals.parse::<u32>().ok().filter(|n| *n <= 11 && !decimals.starts_with('0')) else { return };
    let exact = feet_inches(&(&part.value * int(12)));
    notes.push(format!("In {field}, {} ft is a decimal number of feet, {}{exact}. For {feet} feet {inches} inches write {feet}' {inches}\".", part.text, if exact.contains('.') { "about " } else { "" }));
}

fn two_numbers(field: &str, joined: &str, unit: Unit) -> String {
    let place = if unit == Inch { String::new() } else { format!(" before {}", unit.symbol()) };
    format!("In {field}, it is not clear what {}{place} means. Put a unit after each number. {WRITE}", number::shorten(joined, 40))
}

/// Text for a number without a unit where a length is needed.
pub fn needs_unit(field: &str, text: &str) -> String {
    let text = text.trim_start_matches('-');
    format!("{} is {text}, without a unit. Write {text}\" for inches, {text}' for feet, or {text} mm, cm or m.", capital(field))
}
