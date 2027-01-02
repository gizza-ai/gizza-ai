//! Reads a pasted list of numbers. A list that has two readings is an error, or gets a note.

use crate::{MAX_ABS, MAX_CHARS, MAX_VALUES};

/// What a comma between two digits means.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Comma {
    Auto,
    Separator,
    Thousands,
    Decimal,
}

impl Comma {
    const ALL: [Comma; 3] = [Comma::Separator, Comma::Thousands, Comma::Decimal];

    fn name(self) -> &'static str {
        match self {
            Comma::Auto => "auto",
            Comma::Separator => "separator",
            Comma::Thousands => "thousands",
            Comma::Decimal => "decimal",
        }
    }
}

#[derive(Debug)]
pub struct List {
    pub values: Vec<f64>,
    pub reading: &'static str,
    pub notes: Vec<String>,
}

/// At most 24 characters of the input, for messages.
pub fn short(text: &str) -> String {
    let mut out: String = text.chars().take(24).map(|c| if c.is_control() { ' ' } else { c }).collect();
    if text.chars().nth(24).is_some() {
        out.push('…');
    }
    out
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn unsigned(s: &str) -> &str {
    s.strip_prefix(['-', '+']).unwrap_or(s)
}

/// 12, 1.5, .5, 5. and 1e-5.
fn is_plain(s: &str) -> bool {
    let s = unsigned(s);
    let (number, exponent) = match s.split_once(['e', 'E']) {
        Some((number, exponent)) => (number, Some(exponent)),
        None => (s, None),
    };
    let (whole, part) = number.split_once('.').unwrap_or((number, ""));
    (digits(whole) || digits(part))
        && (whole.is_empty() || digits(whole))
        && (part.is_empty() || digits(part))
        && exponent.is_none_or(|e| digits(unsigned(e)) && e.len() <= 6)
}

/// Groups such as 1,500 or 12,345,678, with at least one mark.
fn is_grouped(s: &str, mark: char) -> bool {
    let mut groups = s.split(mark);
    let first = groups.next().unwrap_or("");
    let mut count = 0;
    digits(first) && first.len() <= 3 && !first.starts_with('0') && groups.all(|g| {
        count += 1;
        digits(g) && g.len() == 3
    }) && count > 0
}

/// The text of the number in the form that Rust reads.
fn read(s: &str, comma: Comma) -> Option<String> {
    let body = unsigned(s);
    match comma {
        Comma::Thousands => {
            let whole = match body.split_once('.') {
                Some((whole, part)) if part.is_empty() || digits(part) => whole,
                Some(_) => "",
                None => body,
            };
            (is_grouped(whole, ',') || is_plain(s)).then(|| s.replace(',', ""))
        }
        Comma::Decimal => {
            let (whole, part) = body.split_once(',').unwrap_or((body, "0"));
            if is_grouped(whole, '.') && digits(part) {
                return Some(s.replace('.', "").replace(',', "."));
            }
            (!body.contains('.') && is_plain(&s.replacen(',', ".", 1))).then(|| s.replacen(',', ".", 1))
        }
        _ => is_plain(s).then(|| s.to_string()),
    }
}

fn valid(chunk: &str, comma: Comma) -> bool {
    match comma {
        Comma::Separator => chunk.split(',').all(is_plain),
        _ => read(chunk, comma).is_some(),
    }
}

fn strip_wrapping(text: &str) -> &str {
    for (open, close) in [("c(", ')'), ("[", ']'), ("(", ')'), ("{", '}')] {
        if let Some(inner) = text.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
            return inner.trim();
        }
    }
    text
}

/// Joins 1'500 and numbers with a narrow space; other quotes and spaces become plain spaces.
fn clean(name: &str, text: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let chars: Vec<char> = text.chars().collect();
    let digit = |i: Option<usize>| i.and_then(|i| chars.get(i)).is_some_and(char::is_ascii_digit);
    // A mark between a digit and a group of exactly three digits.
    let groups = |i: usize| digit(i.checked_sub(1)) && (1..=3).all(|k| digit(Some(i + k))) && !digit(Some(i + 4));
    let mut out = String::with_capacity(text.len());
    let mut joined = false;
    for (i, &c) in chars.iter().enumerate() {
        match c {
            '\u{feff}' | '\u{200b}' | '\u{2060}' | '\r' => {
                // Old line ends are a single \r.
                if c == '\r' && chars.get(i + 1) != Some(&'\n') {
                    out.push('\n');
                }
            }
            '−' | '－' => out.push('-'),
            '–' if !digit(i.checked_sub(1)) && digit(Some(i + 1)) => out.push('-'),
            '\'' | '’' | '\u{202f}' | '\u{2009}' if groups(i) => joined = true,
            '\u{a0}' if groups(i) => {
                let near: String = chars.iter().skip(i.saturating_sub(3)).take(7).map(|&c| if c.is_ascii_digit() { c } else { ' ' }).collect();
                return Err(format!("{name}: \"{}\" has a non-breaking space, so it could be one number with a thousands separator or two numbers. Write 1500 without a space, and a comma and a space between numbers.", near.trim()));
            }
            '\'' | '’' if digit(i.checked_sub(1)) && digit(Some(i + 1)) => {
                let near: String = chars.iter().skip(i.saturating_sub(3)).take(7).collect();
                return Err(format!("{name}: \"{}\" is not clear. Separate the numbers with commas and spaces or with new lines.", short(near.trim())));
            }
            '"' | '\'' | '“' | '”' | '‘' | '’' => out.push(' '),
            '\n' | '\t' => out.push(c),
            c if c.is_whitespace() => out.push(' '),
            c => out.push(c),
        }
    }
    if joined {
        notes.push(format!("{name}: an apostrophe or narrow space before three digits was read as a thousands separator, so 1'500 is 1500."));
    }
    Ok(out)
}

const MISSING: [&str; 12] = ["na", "n/a", "#n/a", "nan", "null", "none", "missing", "inf", "-inf", "+inf", "infinity", "-infinity"];

fn not_a_number(name: &str, token: &str) -> String {
    let lower = token.to_lowercase();
    let hint = if MISSING.contains(&lower.as_str()) || token == "-" || token == "." {
        "Remove missing and infinite values from the list."
    } else if token.contains('%') {
        "Write 12% as 12 or as 0.12, the same way everywhere."
    } else if token.matches('.').count() > 1 && read(token, Comma::Decimal).is_some() {
        "If points separate the thousands, set comma to decimal (1.234.567 is 1234567 and 1,5 is 1.5)."
    } else if token.contains(['$', '€', '£', '¥']) {
        "Remove currency signs."
    } else if token.bytes().next().is_some_and(|b| b.is_ascii_alphabetic()) {
        "Remove headings, names and words."
    } else {
        "Enter plain numbers such as 12, -3.5 or 1e-3, separated by spaces, commas, semicolons or new lines, without units."
    };
    format!("{name}: \"{}\" is not a number. {hint}", short(token))
}

fn unclear(name: &str, chunk: &str) -> String {
    let readings: Vec<String> = Comma::ALL
        .iter()
        .filter(|&&c| valid(chunk, c))
        .map(|&c| {
            let reading = match c {
                Comma::Separator => format!("the numbers {}", short(&chunk.replace(',', " and "))),
                _ => read(chunk, c).unwrap_or_default(),
            };
            format!("{reading} (set comma to {})", c.name())
        })
        .collect();
    format!("{name}: \"{}\" could mean {}. Or put a space after each comma that separates numbers, and write other numbers without commas and with a decimal point.", short(chunk), readings.join(" or "))
}

pub fn list(name: &str, text: &str, comma: Comma) -> Result<List, String> {
    if text.len() > MAX_CHARS && text.chars().count() > MAX_CHARS {
        return Err(format!("{name} is too long: at most {MAX_CHARS} characters and {MAX_VALUES} numbers."));
    }
    let mut notes = Vec::new();
    let text = clean(name, text, &mut notes)?;
    let mut lines: Vec<&str> = strip_wrapping(text.trim()).lines().filter(|l| !l.trim().is_empty()).collect();
    if let [first, _, ..] = lines[..] {
        let heading = first.trim().trim_matches(',');
        let missing = MISSING.contains(&heading.to_lowercase().as_str());
        if heading.chars().any(char::is_alphabetic) && !heading.chars().any(char::is_numeric) && !missing {
            notes.push(format!("{name}: the first line, \"{}\", was skipped as a heading.", short(heading)));
            lines.remove(0);
        }
    }

    // Pieces without separators around them; a comma can still be inside.
    let mut chunks: Vec<&str> = Vec::new();
    let mut line_ends: Vec<usize> = Vec::new();
    for line in &lines {
        let marks: String = line.chars().filter(|c| *c != ' ').map(|c| if matches!(c, ';' | '\t') { ',' } else { c }).collect();
        if marks.contains(",,") || marks.starts_with(',') {
            return Err(format!("{name}: there is an empty value in \"{}\". Remove the extra separator, or the whole row if a value is missing.", short(line.trim())));
        }
        chunks.extend(line.split([' ', '\t', ';']).map(|piece| piece.trim_matches(',')).filter(|piece| !piece.is_empty()));
        line_ends.push(chunks.len());
    }

    let with_comma: Vec<&str> = chunks.iter().copied().filter(|c| c.contains(',')).collect();
    let meaning = if comma != Comma::Auto {
        if let Some(bad) = chunks.iter().find(|c| !valid(c, comma)) {
            // Name the part that is wrong, not a long list around it.
            let part = bad.split(',').find(|p| !is_plain(p));
            return Err(match part {
                Some(part) if comma == Comma::Separator || part.chars().any(|c| !c.is_ascii_digit() && !"+-.eE".contains(c)) => not_a_number(name, part),
                _ => format!("{name}: \"{}\" does not fit comma = {}. {}", short(bad), comma.name(), match comma {
                    Comma::Thousands => "There, a comma comes before each group of three digits: 1,500 or 12,345.6.",
                    _ => "There, 1,5 is 1.5 and 1.234,5 is 1234.5; a point is only allowed before a group of three digits. Separate the numbers with spaces or semicolons.",
                }),
            });
        }
        comma
    } else if with_comma.is_empty() {
        Comma::Separator
    } else {
        if let Some(part) = chunks.iter().flat_map(|chunk| chunk.split(',')).find(|part| !is_plain(part)) {
            return Err(not_a_number(name, part));
        }
        // Every thousands separator and decimal comma could also separate two numbers, so only
        // a comma that cannot be one of those decides.
        let unclear_chunk = with_comma.iter().find(|c| valid(c, Comma::Thousands) || valid(c, Comma::Decimal));
        // One chunk with at least three numbers is a list: one number is not a sample.
        let one_list = chunks.len() == 1 && chunks[0].matches(',').count() >= 2;
        if let Some(chunk) = unclear_chunk {
            if !one_list && with_comma.iter().all(|c| valid(c, Comma::Thousands) || valid(c, Comma::Decimal)) {
                return Err(unclear(name, chunk));
            }
            notes.push(format!("{name}: the commas were read as separators between numbers, so {} is {}.", short(chunk), short(&chunk.replace(',', " and "))));
        }
        Comma::Separator
    };

    let mut values = Vec::new();
    let mut per_line: Vec<usize> = Vec::new();
    let mut counted = 0;
    for (i, chunk) in chunks.iter().enumerate() {
        let parts: Vec<&str> = if meaning == Comma::Separator { chunk.split(',').collect() } else { vec![chunk] };
        for part in parts {
            let number = read(part, meaning).ok_or_else(|| not_a_number(name, part))?;
            let value: f64 = number.parse().map_err(|_| not_a_number(name, part))?;
            let zero = !number.split(['e', 'E']).next().unwrap_or("").bytes().any(|b| (b'1'..=b'9').contains(&b));
            if value.abs() > MAX_ABS || (!zero && value.abs() < 1.0 / MAX_ABS) {
                return Err(format!("{name}: {} is out of range. Numbers can be from 1e-100 to 1e100, negative or 0.", short(part)));
            }
            // -0 would sort before 0.
            values.push(value + 0.0);
            if values.len() > MAX_VALUES {
                return Err(format!("{name} has more than {MAX_VALUES} numbers, which is the limit. Use a random part of the data."));
            }
        }
        if line_ends.get(per_line.len()) == Some(&(i + 1)) {
            per_line.push(values.len() - counted);
            counted = values.len();
        }
    }
    if values.is_empty() {
        return Err(format!("{name} has no numbers."));
    }

    let all = |test: fn(&str) -> bool| chunks.iter().all(|c| test(unsigned(c)));
    if meaning == Comma::Separator && all(|c| is_grouped(c, '.')) {
        notes.push(format!("{name}: a point was read as the decimal mark, so {} is {}. If it separates the thousands, set comma to decimal.", short(chunks[0]), values[0]));
    }
    let spaced = |line: &&str| line.contains(' ') && is_grouped(&unsigned(line.trim()).replace(' ', "\u{1}"), '\u{1}');
    if lines.len() >= 2 && lines.iter().all(spaced) {
        notes.push(format!("{name}: a space separates numbers, so \"{}\" was read as {} numbers. If the spaces separate the thousands, remove them.", short(lines[0].trim()), per_line[0]));
    } else if per_line.len() >= 2 && per_line[0] >= 2 && per_line.iter().all(|&k| k == per_line[0]) {
        notes.push(format!("{name}: every line has {} numbers, and all were read as one sample. If these are columns of different samples, paste one column per sample.", per_line[0]));
    }
    let reading = match meaning {
        Comma::Thousands => "a comma separates the thousands and a point is the decimal mark",
        Comma::Decimal => "a comma is the decimal mark",
        _ => "a point is the decimal mark",
    };
    Ok(List { values, reading, notes })
}

/// A single number for a parameter. Empty means not given.
pub fn parameter(name: &str, text: &str) -> Result<Option<f64>, String> {
    let text = text.trim().replace('−', "-");
    if text.is_empty() {
        return Ok(None);
    }
    let value = if is_plain(&text) { text.parse::<f64>().ok() } else { None };
    match value {
        Some(v) if v.abs() <= MAX_ABS && (v == 0.0 || v.abs() >= 1.0 / MAX_ABS) => Ok(Some(v + 0.0)),
        Some(_) => Err(format!("{name} is out of range: it can be from 1e-100 to 1e100, negative or 0.")),
        None if text.contains(',') => Err(format!("{name}: \"{}\" is not clear. Use a decimal point and no thousands separator, such as 1.5 or 1500.", short(&text))),
        None => Err(format!("{name} must be a single number such as 1.5, not \"{}\".", short(&text))),
    }
}
