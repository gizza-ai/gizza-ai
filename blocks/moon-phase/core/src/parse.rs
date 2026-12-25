//! Reads the date and the time of day.

use super::zone::parse_utc;
use super::{weekday, MAX_CHARS, MAX_YEAR, MIN_YEAR};
use jiff::civil::{Date, Time, Weekday};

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
    /// The current date and time.
    Now,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clock {
    pub clock: Time,
    /// A UTC offset written after the time, in seconds.
    pub offset: Option<i64>,
}

pub struct When {
    pub day: Day,
    pub time: Option<Clock>,
    pub notes: Vec<String>,
}

/// The text for an error message, shortened if it is long.
pub fn quote(s: &str) -> String {
    let mut short: String = s.chars().take(40).collect();
    if short.len() < s.len() {
        short.push('…');
    }
    format!("{short:?}")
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

pub fn when(date: &str, time: &str) -> Result<When, String> {
    let (date, time) = (clean(date, "date")?, clean(time, "time")?);
    if date.is_empty() {
        return Err("Enter a date such as 2026-01-03, or today.".into());
    }
    let mut notes = Vec::new();
    let separate = if time.is_empty() { None } else { Some(read_time(&time)?) };
    let (day, inside) = split_time(&date)?;
    if inside.is_some() && separate.is_some() {
        return Err(format!("{} already has a time. Enter the time only once.", quote(&date)));
    }
    let time = inside.or(separate);
    let day = match day.to_ascii_lowercase().as_str() {
        "now" if time.is_some() => {
            return Err("\"now\" already has a time. Leave out the time, or write today instead of now.".into());
        }
        "now" => Day::Now,
        "today" => Day::Today(0),
        "tomorrow" => Day::Today(1),
        "yesterday" => Day::Today(-1),
        _ => Day::Date(read_date(&date, day, &mut notes)?),
    };
    Ok(When { day, time, notes })
}

// ---- Time of day ----

/// The text before the time, and the time.
fn split_time(text: &str) -> Result<(&str, Option<Clock>), String> {
    let lower = text.to_ascii_lowercase();
    let at = if let Some(colon) = text.find(':') {
        colon
    } else if let Some(end) = ["am", "pm", "a.m.", "p.m."].iter().find_map(|m| lower.strip_suffix(m)) {
        // "3 January 2026 10 pm". ASCII lowercase keeps every byte position.
        let end = end.trim_end();
        if !end.ends_with(|c: char| c.is_ascii_digit()) {
            return Ok((text, None));
        }
        end.len()
    } else {
        return Ok((text, None));
    };
    let head = text.get(..at).unwrap_or_default().trim_end_matches(|c: char| c.is_ascii_digit());
    let tail = text.get(head.len()..).unwrap_or_default();
    let date = head.trim_end_matches([' ', ',']);
    let after_t = date.strip_suffix(['T', 't']).filter(|d| d.ends_with(|c: char| c.is_ascii_digit()));
    let date = date.strip_suffix(" at").or(after_t).unwrap_or(date);
    if date.is_empty() {
        return Err(format!("{} has no date before the time. Write 2026-01-03 22:30.", quote(text)));
    }
    if date.len() == head.len() {
        return Err(format!("{} cannot be read. Write a date and time as 2026-01-03 22:30.", quote(text)));
    }
    Ok((date, Some(read_time(tail)?)))
}

fn read_time(text: &str) -> Result<Clock, String> {
    let q = quote(text);
    let bad = || format!("The time {q} cannot be read. Write it as 22:30 or 10:30 pm.");
    let end = text.find(|c: char| !(c.is_ascii_digit() || c == ':')).unwrap_or(text.len());
    let (digits, mut rest) = text.split_at(end);
    // Fractions of a second, as in 2026-01-03T10:00:00.000Z
    if let Some(fraction) = rest.strip_prefix('.').filter(|_| digits.matches(':').count() == 2) {
        rest = fraction.trim_start_matches(|c: char| c.is_ascii_digit());
        if rest.len() == fraction.len() {
            return Err(bad());
        }
    }
    let rest = rest.trim().to_ascii_lowercase();
    let (pm, rest) = [("a.m.", false), ("am", false), ("p.m.", true), ("pm", true)]
        .iter()
        .find_map(|(m, pm)| Some((Some(*pm), rest.strip_prefix(m)?.trim_start())))
        .unwrap_or((None, &rest));
    let parts: Vec<&str> = digits.split(':').collect();
    let (h, m, s) = match parts[..] {
        [h] if pm.is_some() => (h, "00", "00"),
        [h, m] => (h, m, "00"),
        [h, m, s] => (h, m, s),
        _ => return Err(bad()),
    };
    if !(1..=2).contains(&h.len()) || m.len() != 2 || s.len() != 2 {
        return Err(bad());
    }
    let n = |p: &str| p.parse::<i8>().map_err(|_| bad());
    let (mut h, m, s) = (n(h)?, n(m)?, n(s)?);
    if let Some(pm) = pm {
        if !(1..=12).contains(&h) {
            return Err(format!("The time {q} has am or pm, so the hour must be from 1 to 12."));
        }
        h = h % 12 + if pm { 12 } else { 0 };
    }
    if h == 24 {
        return Err(format!("Write the time {q} as 00:00 of the next day."));
    }
    let clock = Time::new(h, m, s, 0).map_err(|_| bad())?;
    let offset = match rest {
        "" => None,
        zone => Some(parse_utc(zone).ok_or_else(|| {
            format!(
                "The time {q} is followed by {}, which is not a UTC offset. Write Z for UTC, an offset such as -05:00, or leave it out and set the time zone (time_zone).",
                quote(zone)
            )
        })?),
    };
    Ok(Clock { clock, offset })
}

// ---- Date ----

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

fn read_date(all: &str, text: &str, notes: &mut Vec<String>) -> Result<Date, String> {
    let q = quote(all);
    let bad = || format!("{q} cannot be read as one date. Write the year, month and day as 2026-01-03, or 3 January 2026 in English, with an optional time such as 22:30.");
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
        format!("{q} has no year with four digits. Write a full date such as 2026-01-03, because {} can be read in several ways.", quote(text))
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
                "{q} is not a full date with a day, a month and a year of four digits. Write it as 2026-01-03. For the phases of a whole month or year, enter its first day and set how many to list (count)."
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
        "{q} is not a full date. Write it as 2026-01-03. Unix timestamps, Julian Dates and years alone are not accepted; for the phases of a whole year, enter 1 January and set how many to list (count)."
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

#[cfg(test)]
mod tests {
    use super::super::zone::{parse_offset, parse_utc};

    #[test]
    fn offsets() {
        assert_eq!(parse_offset("+05:30"), Some(19_800));
        assert_eq!(parse_offset("-0530"), Some(-19_800));
        assert_eq!(parse_utc("gmt-3"), Some(-10_800));
        for bad in ["", "5", "+", "+530", "+5.5", "+15:00", "+05:60", "+é", "é", "+1é1", "+05:é", "--5", "+-5"] {
            assert_eq!(parse_offset(bad), None, "{bad}");
        }
    }
}
