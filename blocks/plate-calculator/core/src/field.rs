//! Fields with one weight: the target, the bar and a collar.
use crate::units::Unit;
use gizza_ai_number_text::{read, shorten};

pub const MAX_FIELD: usize = 60;
pub const MAX_PLATES_WORD: u32 = 10;

/// A weight as it was written, in thousandths.
#[derive(Clone, Copy, Debug)]
pub struct Raw {
    pub milli: i64,
    pub unit: Option<Unit>,
}

pub enum Target {
    Weight(Raw),
    /// "two plates"
    Plates(u32),
}

/// Takes off what is harmless: quotes, the field's own name with a colon, one mark at the end, "about".
pub fn tidy(text: &str, names: &[&str], notes: &mut Vec<String>) -> String {
    let hidden = |c: char| matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let clean: String = text
        .chars()
        .filter(|c| !hidden(*c))
        .map(|c| match c {
            '\u{a0}' | '\u{202f}' | '\u{2009}' | '\u{2007}' => ' ',
            '\u{2212}' | '\u{2013}' => '-',
            c => c,
        })
        .collect();
    let mut rest = unquote(clean.trim());
    if let Some((name, after)) = rest.split_once(':') {
        if names.iter().any(|n| n.eq_ignore_ascii_case(name.trim())) {
            rest = unquote(after.trim());
        }
    }
    for word in ["about ", "around ", "approximately ", "approx. ", "approx ", "ca. ", "~"] {
        if rest.get(..word.len()).is_some_and(|start| start.eq_ignore_ascii_case(word)) {
            rest = rest[word.len()..].trim_start();
            notes.push(format!("\"{}\" was left out: the calculation is for exactly {}.", word.trim(), shorten(rest, 40)));
            break;
        }
    }
    rest.strip_suffix(['.', ',', '?']).unwrap_or(rest).trim_end().to_string()
}

fn unquote(text: &str) -> &str {
    for (open, close) in [('"', '"'), ('\'', '\''), ('“', '”'), ('`', '`')] {
        if let Some(inner) = text.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
            return inner.trim();
        }
    }
    text
}

/// Digits, points and commas to thousandths. `max` is the largest sensible number in this field.
pub fn number(raw: &str, max: f64, notes: &mut Vec<String>) -> Result<i64, String> {
    let cannot = || format!("\"{}\" cannot be read as one number. Write it with a decimal point and without separators, such as 102.5.", shorten(raw, 20));
    if raw.len() > 12 {
        return Err(format!("The number {} is too long. Write at most 3 decimals, such as 102.5.", shorten(raw, 12)));
    }
    if raw.starts_with('0') && raw.bytes().nth(1).is_some_and(|b| b.is_ascii_digit()) {
        return Err(format!("\"{raw}\" begins with a zero, so a decimal point may be missing. Write for example 5 or 0.5."));
    }
    let found = read(raw).map_err(|_| cannot())?;
    let value = found.to_f64()?;
    if let Some(other) = &found.alternative {
        let other_value: f64 = other.parse().unwrap_or(0.0);
        if raw.contains(',') {
            if value > max {
                return Err(format!("\"{raw}\" can mean {} or {other}. Write it without the comma.", found.plain));
            }
            notes.push(format!("\"{raw}\" was read as {}, with the comma for thousands.", found.plain));
        } else if other_value <= max {
            return Err(format!("\"{raw}\" can mean {} or {other}. Write it without a separator for thousands and without zeros at the end.", value));
        }
    } else if let Some((whole, decimals)) = raw.split_once(',').filter(|(w, d)| !w.contains('.') && !d.contains([',', '.'])) {
        if decimals.is_empty() || decimals.len() > if whole == "0" { 3 } else { 2 } {
            return Err(cannot());
        }
        notes.push(format!("\"{raw}\" was read as {value}, with a decimal comma."));
    }
    let (whole, decimals) = found.plain.split_once('.').unwrap_or((&found.plain, ""));
    let decimals = decimals.trim_end_matches('0');
    if decimals.len() > 3 {
        return Err(format!("\"{raw}\" has more than 3 decimals. Round it, for example to 102.5."));
    }
    format!("{whole}{decimals:0<3}").parse().map_err(|_| cannot())
}

const UNITS: &str = "Write kg or lb after the number";

/// `100 kg`, `225lb`, `102.5`. `name` is the field and `example` a correct value for messages.
fn weight(text: &str, name: &str, example: &str, max: f64, notes: &mut Vec<String>) -> Result<Raw, String> {
    let shown = shorten(text, 40);
    if text.starts_with('-') {
        return Err(format!("{name}: \"{shown}\" is negative. Write a weight such as {example}."));
    }
    let end = text.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).unwrap_or(text.len());
    let (digits, rest) = (text[..end].trim_end_matches('.'), text[end..].trim());
    if digits.is_empty() {
        return Err(format!("{name}: \"{shown}\" is not a weight. Write one number and its unit, such as {example}."));
    }
    let unit = match rest {
        "" => None,
        word => match Unit::read(word.strip_suffix('.').unwrap_or(word)) {
            Some(u) => Some(u),
            None if word.contains(|c: char| c.is_ascii_digit()) => {
                return Err(format!("{name}: \"{shown}\" has more than one number. Write one weight, without spaces in the number, such as {example}."));
            }
            None => return Err(format!("{name}: \"{}\" after the number is not understood. {UNITS} and nothing else, such as {example}.", shorten(word, 30))),
        },
    };
    let milli = number(digits, max, notes).map_err(|e| format!("{name}: {e}"))?;
    Ok(Raw { milli, unit })
}

/// "two plates", "2 plates a side"
fn plates_word(text: &str) -> Option<Result<u32, String>> {
    let lower = text.to_lowercase();
    let mut words: Vec<&str> = lower.split_whitespace().collect();
    if let [.., "per" | "a" | "each", "side"] = words[..] {
        words.truncate(words.len() - 2);
    }
    let [count, "plate" | "plates"] = words[..] else { return None };
    const NAMES: [&str; MAX_PLATES_WORD as usize] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
    let n = NAMES.iter().position(|w| *w == count).map(|i| i as u32 + 1).or_else(|| count.parse().ok().filter(|_| count.bytes().all(|b| b.is_ascii_digit())));
    Some(match n {
        Some(n @ 1..=MAX_PLATES_WORD) => Ok(n),
        _ => Err(format!("Target: \"{}\" is not clear. Write one plate to ten plates, or the weight, such as 225 lb.", shorten(text, 40))),
    })
}

pub fn target(text: &str, notes: &mut Vec<String>) -> Result<Target, String> {
    if let Some(n) = plates_word(text) {
        return n.map(Target::Plates);
    }
    if text.to_lowercase().ends_with("side") {
        return Err("Target: write the total weight with the bar, such as 100 kg, not the weight of one side. To add up the plates on one side, use loaded instead of target.".into());
    }
    if text.contains('+') {
        return Err("Target: write one total weight, such as 100 kg. To add up the plates on one side, use loaded instead of target.".into());
    }
    weight(text, "Target", "100 kg or 225 lb", 2200.0, notes).map(Target::Weight)
}

pub fn bar(text: &str, notes: &mut Vec<String>) -> Result<Raw, String> {
    let lower = text.to_ascii_lowercase();
    let text = lower.strip_suffix("bar").map_or(text, |t| text[..t.len()].trim_end());
    if !text.contains(|c: char| c.is_ascii_digit()) {
        return Err(format!("Bar: \"{}\" is not a weight. Write it in numbers: a men's Olympic bar is 20 kg, a women's 15 kg, a standard US gym bar 45 lb.", shorten(text, 40)));
    }
    weight(text, "Bar", "20 kg or 45 lb", 220.0, notes)
}

/// The weight of one collar, and whether that was written ("each" or "2 x").
pub fn collar(text: &str, notes: &mut Vec<String>) -> Result<(Raw, bool), String> {
    let mut rest = text.to_lowercase();
    if matches!(rest.as_str(), "none" | "no") {
        return Ok((Raw { milli: 0, unit: None }, true));
    }
    let mut each = false;
    if let Some(t) = rest.strip_suffix("each") {
        rest = t.trim_end().to_string();
        each = true;
    }
    let pair = ["2x", "2 x", "2×", "2 ×", "2*", "2 *"].iter().find_map(|p| rest.strip_prefix(p)).map(|t| t.trim_start().to_string());
    if let Some(t) = pair {
        rest = t;
        each = true;
    }
    if rest.ends_with("pair") || rest.ends_with("total") || rest.ends_with("both") || rest.ends_with("together") {
        return Err("Collars: write the weight of one collar. If two collars weigh 5 kg together, write 2.5 kg.".into());
    }
    weight(&rest, "Collars", "2.5 kg", 22.0, notes).map(|r| (r, each))
}
