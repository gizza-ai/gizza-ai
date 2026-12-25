//! Reads the date.

use super::{weekday, MAX_CHARS, MAX_YEAR, MIN_YEAR};
use jiff::civil::{Date, Weekday};

const MONTHS: [&str; 12] = [
    "january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november",
    "december",
];
const DAYS: [(&str, Weekday); 7] = [
    ("monday", Weekday::Monday),
    ("tuesday", Weekday::Tuesday),
    ("wednesday", Weekday::Wednesday),
    ("thursday", Weekday::Thursday),
    ("friday", Weekday::Friday),
    ("saturday", Weekday::Saturday),
    ("sunday", Weekday::Sunday),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Day {
    Date(Date),
    /// Days from today.
    Today(i64),
}

/// The text for an error message, shortened if it is long.
pub fn quote(s: &str) -> String {
    let mut short: String = s.chars().take(40).collect();
    if short.len() < s.len() {
        short.push('…');
    }
    // Escapes control characters, but leaves the " of seconds readable.
    format!("{short:?}").replace("\\\"", "\"")
}

/// Full-width characters, typographic dashes and unusual spaces to plain ones.
fn narrow(c: char) -> char {
    match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        '\u{2010}'..='\u{2013}' | '\u{2212}' => '-',
        c if c.is_whitespace() => ' ',
        _ => c,
    }
}

pub fn clean(text: &str, what: &str) -> Result<String, String> {
    let text = text.trim_matches(|c: char| c.is_whitespace() || matches!(c, '\u{FEFF}' | '\u{200B}'..='\u{200F}'));
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The {what} is longer than {MAX_CHARS} characters. Enter a single {what}."));
    }
    Ok(text.chars().map(narrow).collect())
}

pub fn day(date: &str, notes: &mut Vec<String>) -> Result<Day, String> {
    let date = clean(date, "date")?;
    Ok(match date.to_ascii_lowercase().as_str() {
        "" => return Err("Enter a date such as 2026-06-21, or today.".into()),
        "now" | "today" => Day::Today(0),
        "tomorrow" => Day::Today(1),
        "yesterday" => Day::Today(-1),
        _ if date.contains(':') => {
            return Err(format!("{} has a time of day. Enter only the date, such as 2026-06-21.", quote(&date)));
        }
        _ => Day::Date(read_date(&date, notes)?),
    })
}

enum Word<'a> {
    Number(&'a str),
    Letters(&'a str),
    Separator(char),
}

/// Runs of digits, runs of letters, and single other characters.
fn words(text: &str) -> Vec<Word<'_>> {
    let mut words = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let same = |x: char| (c.is_ascii_digit() && x.is_ascii_digit()) || (c.is_alphabetic() && x.is_alphabetic());
        let len = rest.find(|x| !same(x)).filter(|n| *n > 0);
        let len = len.unwrap_or(if same(c) { rest.len() } else { c.len_utf8() });
        let (word, after) = rest.split_at(len);
        words.push(match c {
            _ if c.is_ascii_digit() => Word::Number(word),
            _ if c.is_alphabetic() => Word::Letters(word),
            _ => Word::Separator(c),
        });
        rest = after;
    }
    words
}

fn read_date(text: &str, notes: &mut Vec<String>) -> Result<Date, String> {
    let q = quote(text);
    let bad = || format!("{q} cannot be read as one date. Write the year, month and day as 2026-06-21, or 21 June 2026 in English.");
    let mut numbers: Vec<&str> = Vec::new();
    let mut separators: Vec<char> = Vec::new();
    let mut month = None;
    let mut day_name = None;
    let mut glued = false;
    for word in words(text) {
        let was_number = std::mem::replace(&mut glued, matches!(word, Word::Number(_)));
        match word {
            Word::Number(n) => numbers.push(n),
            Word::Separator(c) if matches!(c, ' ' | ',' | '-' | '/' | '.') && !(numbers.is_empty() && month.is_none() && day_name.is_none()) => {
                separators.push(c)
            }
            Word::Separator(_) => return Err(bad()),
            Word::Letters(w) => {
                let w = w.to_ascii_lowercase();
                // From 3 letters on: Jan, Sept, Thurs
                let is = |name: &str| w.len() >= 3 && name.starts_with(&w);
                if matches!(w.as_str(), "st" | "nd" | "rd" | "th") && was_number || w == "of" && !numbers.is_empty() {
                } else if let Some(i) = MONTHS.iter().position(|m| is(m)).filter(|_| month.is_none()) {
                    month = Some(i + 1);
                } else if let Some((_, day)) = DAYS.iter().find(|(name, _)| is(name)).filter(|_| day_name.is_none()) {
                    day_name = Some(*day);
                } else {
                    return Err(bad());
                }
            }
        }
    }

    let four_digits = |n: &&str| n.len() == 4;
    let no_year = || {
        format!("{q} has no year with four digits. Write a full date such as 2026-06-21, because {} can be read in several ways.", quote(text))
    };
    let (y, m, d) = match (month, &numbers[..]) {
        (Some(month), [a, b]) => {
            let (year, day) = match (four_digits(a), four_digits(b)) {
                (true, false) => (a, b),
                (false, true) => (b, a),
                _ => return Err(no_year()),
            };
            (number(year), month as i64, number(day))
        }
        (Some(_), [n]) if !four_digits(n) => return Err(no_year()),
        (Some(_), [_]) | (None, [_, _]) => {
            return Err(format!(
                "{q} is not a full date with a day, a month and a year of four digits. Write it as 2026-06-21. For a whole month or year, enter its first day and set the number of days (days)."
            ));
        }
        (None, [one]) if separators.is_empty() && day_name.is_none() => return single_number(&q, one, notes),
        (None, [a, b, c]) => {
            let mut marks = separators.iter().filter(|c| matches!(c, '-' | '/' | '.'));
            let (Some(first), Some(second), None) = (marks.next(), marks.next(), marks.next()) else { return Err(bad()) };
            if first != second {
                return Err(bad());
            }
            match (four_digits(a), four_digits(c)) {
                (true, false) => (number(a), number(b), number(c)),
                (false, true) => day_and_month(&q, number(c), number(a), number(b))?,
                _ => return Err(no_year()),
            }
        }
        _ => return Err(bad()),
    };
    let date = date(&q, y, m, d)?;
    match day_name {
        Some(name) if name != date.weekday() => Err(format!(
            "{q}: {date} is a {}, not a {}. Correct the date, or leave out the weekday.",
            weekday(date.weekday()),
            weekday(name)
        )),
        _ => Ok(date),
    }
}

/// Too large for any date if it does not fit.
fn number(digits: &str) -> i64 {
    digits.parse().unwrap_or(i64::MAX)
}

/// 20260103 is a date in ISO 8601. Other numbers could be many things.
fn single_number(q: &str, digits: &str, notes: &mut Vec<String>) -> Result<Date, String> {
    let n = number(digits);
    let (y, m, d) = (n / 10_000, n / 100 % 100, n % 100);
    let year_fits = (i64::from(MIN_YEAR)..=i64::from(MAX_YEAR)).contains(&y);
    if digits.len() == 8 && year_fits && (1..=12).contains(&m) {
        let date = date(q, y, m, d)?;
        notes.push(format!("{q} is read as year, month and day: {date}."));
        return Ok(date);
    }
    Err(format!(
        "{q} is not a full date. Write it as 2026-06-21. Unix timestamps, Julian Dates and years alone are not accepted. For a whole year, enter 1 January and set the number of days (days)."
    ))
}

/// 03/04/2026 is 4 March in the US and 3 April elsewhere.
fn day_and_month(q: &str, year: i64, a: i64, b: i64) -> Result<(i64, i64, i64), String> {
    match (a > 12, b > 12) {
        (false, false) if a != b && a > 0 && b > 0 => Err(format!(
            "{q} could be {year:04}-{a:02}-{b:02} (month first) or {year:04}-{b:02}-{a:02} (day first). Enter one of those."
        )),
        (true, _) => Ok((year, b, a)),
        _ => Ok((year, a, b)),
    }
}

fn date(q: &str, y: i64, m: i64, d: i64) -> Result<Date, String> {
    let year = i16::try_from(y).ok().filter(|y| (MIN_YEAR..=MAX_YEAR).contains(y)).ok_or_else(|| {
        format!("{q}: the year must be from {MIN_YEAR} to {MAX_YEAR}, not {y}.")
    })?;
    let month = i8::try_from(m).ok().filter(|m| (1..=12).contains(m)).ok_or_else(|| {
        format!("{q}: there is no month {m}. Write the date as year-month-day, such as 2026-01-31.")
    })?;
    let first = Date::constant(year, month, 1);
    let last = first.days_in_month();
    let day = i8::try_from(d).ok().filter(|d| (1..=last).contains(d)).ok_or_else(|| {
        format!("{q}: {} {year} has the days 1 to {last}, not {d}.", first.strftime("%B"))
    })?;
    Ok(Date::constant(year, month, day))
}
