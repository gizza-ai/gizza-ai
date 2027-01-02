//! The lines of a pasted list: bullets, numbering, headings and the lines of a Markdown table.
use std::borrow::Cow;

use crate::words::{beverage, container, is_number_word, is_size_name};

pub const COLUMNS: [&str; 20] = [
    "drink", "drinks", "name", "type", "volume", "size", "amount", "ml", "cl", "count", "quantity", "qty", "number", "of", "abv", "strength", "alcohol", "alc", "vol", "proof",
];

/// At least one of these is in a title such as `My drinks tonight:`.
const TITLES: [&str; 24] = [
    "drink", "drinks", "drank", "drinking", "alcohol", "list", "today", "tonight", "yesterday", "evening", "night", "day", "week", "weekend", "party", "monday", "tuesday", "wednesday", "thursday", "friday",
    "saturday", "sunday", "lunch", "dinner",
];

fn words(line: &str) -> Vec<String> {
    line.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
}

/// `Volume, ABV`: only heading words, at least two, and no numbers.
fn is_column_heading(line: &str) -> bool {
    let words = words(line);
    words.len() > 1 && words.iter().all(|w| COLUMNS.contains(&w.as_str())) && words.iter().any(|w| matches!(w.as_str(), "abv" | "strength" | "volume" | "size" | "proof" | "alcohol"))
}

/// `My drinks tonight:`. Not if it could be a drink with its size on the next line.
fn is_title(line: &str) -> bool {
    let Some(title) = line.strip_suffix(':') else { return false };
    let words = words(title);
    let is_drink = |w: &str| {
        let noun = container(w).or(beverage(w)).is_some() && !matches!(w, "drink" | "drinks");
        noun || is_number_word(w) || is_size_name(w) || matches!(w, "one" | "pint" | "pints")
    };
    !title.contains(|c: char| c.is_numeric() || matches!(c, '%' | ':')) && words.iter().any(|w| TITLES.contains(&w.as_str())) && !words.iter().any(|w| is_drink(w))
}

/// `|---|:-:|` or `-----`.
fn is_rule(line: &str) -> bool {
    line.chars().all(|c| matches!(c, '|' | '-' | ':' | '+' | '=' | ' ' | '\t')) && (line.contains('|') && line.contains('-') || line.contains("---") || line.contains("==="))
}

/// `| Beer | 330 ml | 5% |` as `Beer, 330 ml, 5%`.
pub fn cells(line: &str) -> Cow<'_, str> {
    if !line.contains('|') {
        return Cow::Borrowed(line);
    }
    Cow::Owned(line.split('|').map(str::trim).filter(|c| !c.is_empty()).collect::<Vec<_>>().join(", "))
}

/// The lines with a drink, and the headings above them.
pub fn split(drinks: &str) -> (Vec<&str>, Vec<&str>) {
    let edge = |c: char| c.is_whitespace() || matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}');
    let mut lines: Vec<&str> = drinks
        .split(['\n', '\r', ';'])
        .map(|l| l.trim_matches(edge))
        .map(|l| l.strip_prefix(['•', '*', '-', '–']).filter(|r| r.starts_with(char::is_whitespace)).unwrap_or(l).trim_matches(edge))
        .map(|l| l.strip_suffix(['.', ',', '?', '!']).unwrap_or(l).trim_matches(edge))
        .map(|l| l.strip_prefix(['"', '“', '\'', '`']).and_then(|r| r.strip_suffix(['"', '”', '\'', '`'])).unwrap_or(l).trim_matches(edge))
        .map(|l| l.strip_suffix(['.', ',', '?', '!']).unwrap_or(l).trim_matches(edge))
        .filter(|l| !l.is_empty() && !is_rule(l))
        .collect();
    let mut headings = Vec::new();
    for is_heading in [is_title, is_column_heading] {
        if lines.len() > 1 && is_heading(lines[0]) {
            headings.push(lines.remove(0));
        }
    }
    let without_number = |(i, l): (usize, &&str)| -> Option<usize> {
        let rest = l.strip_prefix(&(i + 1).to_string())?.strip_prefix(['.', ')'])?;
        rest.starts_with(char::is_whitespace).then(|| l.len() - rest.len())
    };
    // Only if all lines are numbered: 1. 2. 3.
    if let Some(starts) = lines.iter().enumerate().map(without_number).collect::<Option<Vec<usize>>>().filter(|s| s.len() > 1) {
        lines = lines.iter().zip(starts).map(|(l, n)| l.get(n..).unwrap_or(l).trim()).collect();
    }
    (lines, headings)
}
