//! Reads the years: one year, a list, or ranges. Everything else is an error that says what
//! to write.

use crate::{FIRST_YEAR, LAST_YEAR, MAX_CHARS, MAX_YEARS};
use std::collections::HashSet;

#[derive(Debug, PartialEq, Default)]
pub struct Years {
    /// In the order of the input, each once.
    pub list: Vec<i64>,
    /// Ranges with the later year first, as written.
    pub reversed: Vec<String>,
    /// Years that were entered more than once.
    pub repeated: Vec<i64>,
}

/// What may stand before a year. Longer ones first.
const LEAD: [&str; 11] = [
    "when is easter in", "when is easter", "date of easter in", "date of easter", "easter sunday", "easter in", "easter", "the year", "years", "year", "in",
];

const MONTHS: [&str; 24] = [
    "january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december", "jan",
    "feb", "mar", "apr", "jun", "jul", "aug", "sep", "sept", "oct", "nov", "dec",
];

/// The input in an error, shortened.
pub fn quote(s: &str) -> String {
    let s = s.trim();
    let short: String = s.chars().take(40).map(|c| if c.is_control() { ' ' } else { c }).collect();
    let more = if s.chars().nth(40).is_some() { "..." } else { "" };
    format!("\"{short}{more}\"")
}

/// Without quotes around it and one mark at the end.
fn clean(s: &str) -> &str {
    let tail = |s: &str| -> usize { s.strip_suffix(['.', ',', '?']).unwrap_or(s).trim_end().len() };
    let mut s = s.trim();
    s = s.get(..tail(s)).unwrap_or(s);
    for (open, close) in [('"', '"'), ('\'', '\''), ('`', '`'), ('“', '”'), ('‘', '’')] {
        if let Some(inner) = s.strip_prefix(open).and_then(|s| s.strip_suffix(close)) {
            s = inner.trim();
            s = s.get(..tail(s)).unwrap_or(s);
            break;
        }
    }
    s
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Lower case, with one kind of space and dash, and without the words of LEAD.
fn normal(s: &str) -> String {
    let words: Vec<&str> = clean(s).split_whitespace().collect();
    let lower: String = words
        .join(" ")
        .to_lowercase()
        .chars()
        .map(|c| if matches!(c, '\u{2010}'..='\u{2015}' | '\u{2212}') { '-' } else { c })
        .collect();
    for lead in LEAD {
        if let Some(rest) = lower.strip_prefix(lead) {
            let rest = rest.trim_start();
            return rest.strip_prefix(':').unwrap_or(rest).trim_start().to_string();
        }
    }
    lower.strip_suffix(" easter").or_else(|| lower.strip_suffix(" easter sunday")).map(str::to_string).unwrap_or(lower)
}

/// One year of an entry; `in_range` if the entry has two.
fn year(text: &str, entry: &str, in_range: bool) -> Result<i64, String> {
    let s = text.trim();
    let s = s.strip_prefix("ad ").or_else(|| s.strip_suffix(" ad")).or_else(|| s.strip_suffix(" ce")).unwrap_or(s).trim();
    let entry = quote(entry);
    let short = s.strip_prefix(['\'', '’']).unwrap_or(s);
    if is_digits(short) && short.len() == 2 {
        return Err(if in_range {
            format!("{entry} has a year with two digits. Write both years of a range with four digits, such as 2025 to 2030. Of a date, enter only the year.")
        } else {
            format!("{entry} has no century. Write the year with four digits, such as 20{short} or 19{short}.")
        });
    }
    if !is_digits(s) {
        return Err(other(s, &entry));
    }
    if s.len() > 4 && !s.starts_with('0') {
        return Err(late(&entry));
    }
    match s.parse::<i64>() {
        Ok(y) if s.len() > 4 && s.starts_with('0') => Err(format!("{entry} starts with a zero. Write the year with four digits, such as {}.", if (1000..10_000).contains(&y) { y } else { 2027 })),
        Ok(y) if s.len() < 3 || s.len() > 4 => Err(format!("{entry}: {y} is not a year with four digits. Write a year such as 2027.")),
        Ok(y) if y < FIRST_YEAR => Err(early(&entry)),
        Ok(y) if y > LAST_YEAR => Err(late(&entry)),
        Ok(y) => Ok(y),
        Err(_) => Err(late(&entry)),
    }
}

fn early(entry: &str) -> String {
    format!("{entry} is before {FIRST_YEAR}. The Gregorian calendar began on 15 October 1582, so {FIRST_YEAR} is the first year with an Easter by its rules. Enter a year from {FIRST_YEAR} to {LAST_YEAR}.")
}

fn late(entry: &str) -> String {
    format!("{entry} is after {LAST_YEAR}, the last year of this calculation. Nobody knows if the calendar rules will still be the same by then. Enter a year from {FIRST_YEAR} to {LAST_YEAR}.")
}

/// Why a text is not a year.
fn other(s: &str, entry: &str) -> String {
    let words: Vec<&str> = s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let has = |list: &[&str]| words.iter().any(|w| list.contains(w));
    let years = "Write years with four digits, such as 2027, 2030 or 2025 to 2030.";
    if words.len() > 1 && words.iter().all(|w| is_digits(w)) {
        if words.iter().all(|w| w.len() == 4) {
            return format!("{entry} has no clear separator between the years. Put a comma between single years (2025, 2026), or write a range as 2025 to 2026.");
        }
        if words.len() == 2 && words[0].len() == 1 && words[1].len() == 3 {
            return thousands(words[0], words[1]);
        }
        return format!("{entry} is not a year. Of a date, enter only the year. {years}");
    }
    if has(&["bc", "bce"]) {
        return early(entry);
    }
    if words.iter().any(|w| MONTHS.contains(w)) {
        return format!("{entry} is not a year. Of a date, enter only the year. {years}");
    }
    if has(&["today", "now", "this", "next", "last", "current", "tomorrow", "yesterday"]) {
        return format!("{entry} is not a year, and this tool has no clock. Write the year itself, such as 2027.");
    }
    if has(&["orthodox", "western", "eastern", "catholic", "protestant", "greek", "russian"]) {
        return format!("{entry}: enter only the year here, such as 2027, and choose the church with the setting church (western, orthodox or both).");
    }
    if has(&["ash", "palm", "good", "friday", "ascension", "pentecost", "whit", "corpus", "clean", "lent", "monday", "sunday", "wednesday", "thursday"]) {
        return format!("{entry}: enter only the year here, such as 2027, and choose the day with the setting day, such as good_friday.");
    }
    if has(&["between"]) {
        return format!("{entry}: write a range as 2025 to 2030.");
    }
    if words.iter().any(|w| w.strip_suffix('s').is_some_and(is_digits)) {
        return format!("{entry} is not a year. Write a decade or a century as a range, such as 2020 to 2029.");
    }
    format!("{entry} is not a year. {years}")
}

fn thousands(a: &str, b: &str) -> String {
    format!("{a} and {b}: if you mean the year {a}{b}, write it without a comma, point or space: {a}{b}.")
}

fn entry(text: &str) -> Result<(i64, i64), String> {
    let s = normal(text);
    let range = s.strip_prefix("from ").unwrap_or(&s);
    // A word such as "october" also has "to" in it: year() refuses what is around it.
    for sep in ["through", "to", "..", "-"] {
        if !range.contains(sep) {
            continue;
        }
        let parts: Vec<&str> = range.split(sep).map(str::trim).collect();
        if let [a, b] = parts[..] {
            if a.is_empty() && is_digits(b) && sep != "-" {
                return Err(format!("{}: the first year is missing. Write both, such as 2025 to 2030.", quote(text)));
            }
            if a.is_empty() && is_digits(b) {
                return Err(format!("{}: a year cannot be negative. Enter a year from {FIRST_YEAR} to {LAST_YEAR}.", quote(text)));
            }
            if !a.is_empty() && !b.is_empty() && !(a.contains('-') || b.contains('-')) && (sep != "to" || a.ends_with(|c: char| c.is_ascii_digit()) || a.ends_with(" ad") || a.ends_with(" ce")) {
                return Ok((year(a, text, true)?, year(b, text, true)?));
            }
        }
        return Err(other(range, &quote(text)));
    }
    let y = year(&s, text, false)?;
    Ok((y, y))
}

pub fn years(input: &str) -> Result<Years, String> {
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The input is longer than {MAX_CHARS} characters. Enter fewer years, or a range such as 2025 to 2030."));
    }
    let whole = clean(input);
    if whole.to_lowercase().contains("between ") {
        return Err(other("between", &quote(whole)));
    }
    let mut out = Years::default();
    let (mut seen, mut again) = (HashSet::new(), HashSet::new());
    let pieces: Vec<&str> = whole
        .split([',', ';', '\n', '\r', '&'])
        .flat_map(|s| {
            // " and " in any capitals, without changing the length of the text.
            let mut parts = vec![];
            let mut start = 0;
            for (i, _) in s.char_indices() {
                if i >= start && s.get(i..i + 5).is_some_and(|w| w.eq_ignore_ascii_case(" and ")) {
                    parts.push(s.get(start..i).unwrap_or(""));
                    start = i + 5;
                }
            }
            parts.push(s.get(start..).unwrap_or(""));
            parts
        })
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if pieces.is_empty() {
        return Err("Enter a year, such as 2027, a list (2025, 2027) or a range (2025 to 2030).".into());
    }
    for pair in pieces.windows(2) {
        if is_digits(pair[0]) && pair[0].len() == 1 && is_digits(pair[1]) && pair[1].len() == 3 {
            return Err(thousands(pair[0], pair[1]));
        }
    }
    for piece in pieces {
        let (a, b) = entry(piece)?;
        if a > b {
            out.reversed.push(quote(piece));
        }
        for y in a.min(b)..=a.max(b) {
            if seen.insert(y) {
                out.list.push(y);
            } else if again.insert(y) {
                out.repeated.push(y);
            }
            if out.list.len() > MAX_YEARS {
                return Err(format!("These are more than {MAX_YEARS} years. Enter at most {MAX_YEARS} at a time, such as 1900 to {}.", 1899 + MAX_YEARS));
            }
        }
    }
    Ok(out)
}
