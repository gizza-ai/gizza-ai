//! Scales the number at the start of every ingredient line. All other lines stay as they are,
//! with the reason.
use crate::number::{handy, lead, show, simple, spaces, starts_number, visible, vulgar};
use serde::Serialize;

pub const MAX_CHARS: usize = 20_000;
pub const MAX_LINES: usize = 200;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Line {
    pub input: String,
    /// The line with the new amount, or the input unchanged.
    pub output: String,
    pub scaled: bool,
    /// Why it was not scaled, or what to know about it.
    pub note: Option<String>,
    /// A part of an egg came out.
    #[serde(skip)]
    pub egg: bool,
}

const SPOONS: [&str; 16] = [
    "cup", "cups", "c", "tbsp", "tbsps", "tbs", "tablespoon", "tablespoons", "t", "tsp", "tsps", "teaspoon", "teaspoons", "el", "tl", "msk",
];
const MEASURES: [&str; 42] = [
    "g", "gr", "gram", "grams", "gramme", "grammes", "kg", "kilo", "kilos", "kilogram", "kilograms", "mg", "ml", "milliliter", "milliliters", "millilitre", "millilitres", "cl",
    "dl", "l", "liter", "liters", "litre", "litres", "oz", "ounce", "ounces", "lb", "lbs", "pound", "pounds", "fl", "fluid", "pt", "pint", "pints", "qt", "quart", "quarts", "gal",
    "gallon", "gallons",
];
const LENGTHS: [&str; 11] = ["in", "inch", "inches", "cm", "cms", "mm", "centimeter", "centimeters", "centimetre", "centimetres", "ft"];
const TIMES: [&str; 14] = ["min", "mins", "minute", "minutes", "h", "hr", "hrs", "hour", "hours", "sec", "secs", "second", "seconds", "days"];
const TEMPERATURES: [&str; 6] = ["f", "degree", "degrees", "fahrenheit", "celsius", "deg"];
const NUMBER_WORDS: [&str; 15] = ["a", "an", "half", "quarter", "another", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
const SECOND_AMOUNT: &str = "it has a second number or amount: write one amount per line, without a range";
const RANGE: &str = "a range: write one amount";

fn measure(word: &str) -> bool {
    MEASURES.contains(&word) || SPOONS.contains(&word)
}

/// The letters at the start, after spaces and a hyphen, and where they end.
fn word(text: &[char]) -> (String, usize) {
    let start = text.iter().take_while(|c| matches!(c, ' ' | '-')).count();
    let found: String = text[start..].iter().take_while(|c| c.is_alphabetic()).collect();
    let end = start + found.chars().count();
    (found.to_lowercase(), end)
}

/// A dash, a checkbox or a dot in front of an ingredient.
fn bullet(text: &[char]) -> usize {
    let start = spaces(text);
    let len = match &text[start..] {
        ['-' | '*', ' ', ..] | ['•' | '·' | '‣' | '◦' | '▢' | '☐' | '□' | '▪', ..] => 1,
        ['[', ' ', ']', ..] => 3,
        _ => 0,
    };
    start + len + spaces(&text[start + len..])
}

/// Why the number in front of `rest` is not a clear amount.
fn refuse(value: f64, rest: &[char]) -> Option<String> {
    let after = &rest[spaces(rest)..];
    let (name, end) = word(rest);
    let attached = rest.first().is_some_and(|c| c.is_alphabetic());
    let reason = match after {
        ['.' | ')', ..] => "the number looks like the number of a list or step: remove it",
        ['"' | '\'', ..] => "a size, not an amount",
        ['°' | 'º' | '℃' | '℉', ..] => "a temperature",
        ['%', ..] => "a percentage",
        ['/' | '_', ..] => "the number is unclear: write for example 1/2 or 0.5",
        ['-' | '~', more @ ..] if starts_number(&more[spaces(more)..]) => RANGE,
        _ if LENGTHS.contains(&name.as_str()) => "a size, not an amount",
        _ if TIMES.contains(&name.as_str()) => "a time",
        _ if TEMPERATURES.contains(&name.as_str()) || (name == "c" && value >= 100.0) => "a temperature",
        _ if attached && name != "x" && !measure(&name) => "the word directly after the number is not a known unit: put a space between them",
        _ if matches!(name.as_str(), "to" | "or" | "till" | "until") && (starts_number(&rest[end + spaces(&rest[end..])..]) || NUMBER_WORDS.contains(&word(&rest[end..]).0.as_str())) => RANGE,
        _ => return second(rest).then(|| SECOND_AMOUNT.to_string()),
    };
    Some(reason.into())
}

/// Is there a second amount in the line? Sizes, percentages, times and numbers in brackets are not.
fn second(rest: &[char]) -> bool {
    let times = {
        let (name, end) = word(rest);
        let gap = spaces(rest);
        match (name.as_str(), rest.get(gap)) {
            ("x", _) => Some(end + spaces(&rest[end..])),
            (_, Some('*')) => Some(gap + 1 + spaces(&rest[gap + 1..])),
            _ => None,
        }
    };
    let (mut i, mut open) = (0, 0usize);
    let mut before = String::new();
    while i < rest.len() {
        let c = rest[i];
        match c {
            '(' | '[' => open += 1,
            ')' | ']' => open = open.saturating_sub(1),
            _ => {}
        }
        if c.is_alphabetic() {
            let (name, end) = word(&rest[i..]);
            i += end;
            // 2 cups and a half, 1 cup minus one tbsp; T55 is a kind of flour.
            if open == 0 && matches!(name.as_str(), "plus" | "minus" | "less" | "and") && NUMBER_WORDS.contains(&word(&rest[i..]).0.as_str()) {
                return true;
            }
            if name != "x" {
                i += rest[i..].iter().take_while(|c| c.is_ascii_digit()).count();
            }
            before = name;
            continue;
        }
        if matches!(c, '+' | '&') && open == 0 && NUMBER_WORDS.contains(&word(&rest[i + 1..]).0.as_str()) {
            return true;
        }
        if !starts_number(&rest[i..]) {
            i += 1;
            continue;
        }
        let run = rest[i..].iter().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '/') || vulgar(**c).is_some()).count();
        let len = lead(&rest[i..]).and_then(Result::ok).map_or(run, |l| l.len).max(1);
        let end = i + len;
        let name = word(&rest[end..]).0;
        let name = name.as_str();
        let sign = rest[end + spaces(&rest[end..])..].first();
        let kind = matches!(before.as_str(), "type" | "tipo" | "typ" | "no" | "number") || rest[i..end].iter().all(|c| *c == '0');
        let harmless = if times == Some(i) {
            measure(name)
        } else {
            open > 0 || kind || matches!(sign, Some('%' | '"' | '°')) || LENGTHS.contains(&name) || TIMES.contains(&name)
        };
        if !harmless {
            return true;
        }
        i = end;
    }
    false
}

fn scale_line(raw: &str, factor: f64) -> Line {
    let original: Vec<char> = visible(raw).trim_end().chars().collect();
    let text: Vec<char> = original.iter().map(|c| simple(*c)).collect();
    let same = |reason: &str| Line { input: raw.trim().into(), output: raw.trim_end().into(), scaled: false, note: Some(reason.into()), egg: false };
    let start = bullet(&text);
    let found = match lead(&text[start..]) {
        Some(Ok(found)) => found,
        Some(Err(reason)) => return same(&reason),
        None if text[start..].first() == Some(&'-') && starts_number(&text[start + 1..]) => return same("it starts with a minus sign"),
        None if text.iter().any(|c| c.is_ascii_digit() || vulgar(*c).is_some()) => return same("the number is not at the start of the line"),
        None => return same("no number at the start"),
    };
    let end = start + found.len;
    let rest = &text[end..];
    if let Some(reason) = refuse(found.value, rest) {
        return same(&reason);
    }
    let value = found.value * factor;
    let shown = amount(value);
    let (name, after) = word(rest);
    let mut output: String = original[..start].iter().collect();
    output.push_str(&shown);
    let mut from = end;
    if SPOONS.contains(&name.as_str()) {
        if let Some(text) = spoon_text(value, &shown) {
            from = end + after + usize::from(rest.get(after) == Some(&'.'));
            output.extend(&original[end..from]);
            output.push_str(&text);
        }
    }
    output.extend(&original[from..]);
    let mut notes = Vec::new();
    if found.comma {
        let written: String = original[start..end].iter().collect();
        notes.push(format!("{written} was read as {}", show(found.value, 12)));
    }
    if brackets_have_number(rest) {
        notes.push("the number in brackets is unchanged".into());
    }
    let words = rest.split(|c| !c.is_alphabetic()).map(|w| w.iter().collect::<String>().to_lowercase());
    let egg = !measure(&name) && shown.contains('.') && words.into_iter().any(|w| matches!(w.as_str(), "egg" | "eggs" | "yolk" | "yolks"));
    Line { input: raw.trim().into(), output, scaled: true, note: (!notes.is_empty()).then(|| notes.join("; ")), egg }
}

fn brackets_have_number(rest: &[char]) -> bool {
    let inside = rest.iter().skip_while(|c| !matches!(c, '(' | '[')).take_while(|c| !matches!(c, ')' | ']'));
    inside.clone().any(|c| c.is_ascii_digit() || vulgar(*c).is_some())
}

/// Three digits, and whole numbers from 100.
fn amount(value: f64) -> String {
    let digits = if value < 100.0 { 3 } else { value.log10().floor() as usize + 1 };
    show(value, digits)
}

/// ` (about 2 1/8)` for cups and spoons, if that is within 5%.
fn spoon_text(value: f64, shown: &str) -> Option<String> {
    let (text, near) = handy(value)?;
    let off = (near / value - 1.0).abs();
    if text == shown || off > 0.05 {
        return None;
    }
    Some(if off < 1e-9 { format!(" ({text})") } else { format!(" (about {text})") })
}

/// None for an empty line, which stays empty.
pub fn scale(text: &str, factor: f64) -> Result<Vec<Option<Line>>, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("Amounts: the list is longer than {MAX_CHARS} characters. Paste only the ingredients."));
    }
    let lines: Vec<&str> = text.trim_matches(['\n', '\r']).lines().collect();
    if lines.len() > MAX_LINES {
        return Err(format!("Amounts: the list has more than {MAX_LINES} lines. Paste only the ingredients, or split the list."));
    }
    Ok(lines.iter().map(|l| (!visible(l).trim().is_empty()).then(|| scale_line(l, factor))).collect())
}
