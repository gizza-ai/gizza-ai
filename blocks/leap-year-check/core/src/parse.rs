//! Reads years, dates and ranges of years. Whatever could mean two things is an error that
//! says how to write it, or gets a note.

use crate::{name, MAX_ITEMS, MAX_YEAR};

/// What a year was written as, for the notes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    /// 2024, 0024 or 800.
    Plain,
    /// With BC, AD, BCE or CE.
    Era,
    /// 0 or with a sign: astronomical numbering.
    Signed,
    /// A date, or a month with a year.
    Date { leap_day: bool },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Year {
    /// Astronomical numbering: 0 is 1 BC.
    pub value: i64,
    pub form: Form,
}

#[derive(Clone, PartialEq, Debug)]
pub enum What {
    One(Year),
    /// As written, so the first can be the later one.
    Range(Year, Year),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Item {
    pub input: String,
    pub what: What,
}

const MONTHS: [(&str, &str, u32); 12] = [
    ("jan", "january", 31),
    ("feb", "february", 29),
    ("mar", "march", 31),
    ("apr", "april", 30),
    ("may", "may", 31),
    ("jun", "june", 30),
    ("jul", "july", 31),
    ("aug", "august", 31),
    ("sep", "september", 30),
    ("oct", "october", 31),
    ("nov", "november", 30),
    ("dec", "december", 31),
];

/// The input in an error, shortened.
fn quote(s: &str) -> String {
    let s = s.trim();
    let short: String = s.chars().take(40).map(|c| if c.is_control() { ' ' } else { c }).collect();
    if s.chars().nth(40).is_some() {
        return format!("\"{short}...\"");
    }
    format!("\"{short}\"")
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn month(word: &str) -> Option<(u32, u32)> {
    let word = word.strip_suffix('.').unwrap_or(word);
    let i = MONTHS.iter().position(|(short, long, _)| word == *short || word == *long || (word == "sept" && *short == "sep"))?;
    Some((i as u32 + 1, MONTHS[i].2))
}

fn two_digits(s: &str, digits: &str) -> String {
    let n: u32 = digits.parse().unwrap_or(0);
    let early = if n == 0 { String::new() } else { format!(", or AD {n} for the year {n}") };
    format!("{}: the century is missing. Write the year with four digits, such as {} or {}{early}.", quote(s), 1900 + n, 2000 + n)
}

pub fn items(text: &str) -> Result<Vec<Item>, String> {
    // Typographic spaces and the minus sign, as copied from web pages.
    let text: String = text
        .chars()
        .filter(|c| !matches!(c, '\u{feff}' | '\u{200b}'))
        .map(|c| match c {
            '\u{a0}' | '\u{2007}' | '\u{2009}' | '\u{202f}' => ' ',
            '\u{2212}' => '-',
            c => c,
        })
        .collect();
    let mut list = Vec::new();
    for line in text.split(['\n', '\r', '\t', ';']) {
        check_thousands(line)?;
        let mut parts = line.split(',').peekable();
        while let Some(part) = parts.next() {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            // "February 29, 2024" has a comma inside.
            let joined = match parts.peek() {
                Some(next) if ends_with_month_day(part) => format!("{part}, {}", next.trim()),
                _ => String::new(),
            };
            if joined.is_empty() {
                read_part(part, &mut list)?;
            } else {
                parts.next();
                read_part(&joined, &mut list)?;
            }
            if list.len() > MAX_ITEMS {
                return Err(format!("There are more than {MAX_ITEMS} entries. Split the list, or enter a range such as 1900 to 2100."));
            }
        }
    }
    if list.is_empty() {
        return Err("Enter a year such as 2024, a list such as 1900, 2000, 2100, or a range such as 2000 to 2050.".into());
    }
    Ok(list)
}

/// 1,900 could be the year 1900 or a list.
fn check_thousands(line: &str) -> Result<(), String> {
    let parts: Vec<&str> = line.split(',').collect();
    for pair in parts.windows(2) {
        let before = pair[0].len() - pair[0].trim_end_matches(|c: char| c.is_ascii_digit()).len();
        let after = pair[1].len() - pair[1].trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if (1..=3).contains(&before) && after == 3 {
            // Both are ASCII digits, so these indexes are on character boundaries.
            let a = pair[0].get(pair[0].len() - before..).unwrap_or("");
            let b = pair[1].get(..3).unwrap_or("");
            return Err(format!("\"{a},{b}\" could be the year {a}{b} or the two entries {a} and {b}. Write {a}{b} without a comma, or put a space after the comma for a list."));
        }
    }
    Ok(())
}

fn ends_with_month_day(part: &str) -> bool {
    let lower = part.to_ascii_lowercase();
    let mut words = lower.split_whitespace().rev();
    let (Some(last), Some(before)) = (words.next(), words.next()) else { return false };
    let day = |w: &str| (1..=2).contains(&ordinal(w).len()) && is_digits(ordinal(w));
    (day(last) && month(before).is_some()) || (month(last).is_some() && day(before))
}

/// The digits of 1st, 2nd, 29th.
fn ordinal(word: &str) -> &str {
    ["st", "nd", "rd", "th"].iter().find_map(|s| word.strip_suffix(s)).unwrap_or(word)
}

fn push(list: &mut Vec<Item>, input: &str, what: What) {
    list.push(Item { input: input.trim().to_string(), what });
}

/// One part between commas: a year, a range, or years joined by "and" or spaces.
fn read_part(part: &str, list: &mut Vec<Item>) -> Result<(), String> {
    let lower = part.to_ascii_lowercase();
    let mut s = lower.trim().trim_end_matches(['?', '!']).trim_end();
    for word in ["and ", "or ", "& "] {
        s = s.strip_prefix(word).unwrap_or(s).trim_start();
    }
    // "Is 2024 a leap year?"
    for word in ["is ", "was ", "are ", "were ", "the ", "years ", "year "] {
        s = s.strip_prefix(word).unwrap_or(s).trim_start();
    }
    for words in [" a leap year", " leap years"] {
        s = s.strip_suffix(words).unwrap_or(s).trim_end();
    }
    if let Some(rest) = s.strip_prefix("- ").or_else(|| s.strip_prefix("* ")).or_else(|| s.strip_prefix("• ")) {
        return Err(format!("{}: remove the mark at the start, or write the minus sign of a year before 0 without a space. The rest is {}.", quote(part), quote(rest)));
    }
    if let Some(rest) = s.strip_prefix("between ") {
        let Some((a, b)) = rest.split_once(" and ") else {
            return Err(format!("{}: write a range as 2000 to 2050.", quote(part)));
        };
        push(list, part, range(part, a, b)?);
        return Ok(());
    }
    for word in [" and ", " or ", " & "] {
        if s.contains(word) {
            for piece in s.split(word) {
                read_part(piece, list)?;
                if list.len() > MAX_ITEMS {
                    return Ok(()); // The caller reports it.
                }
            }
            return Ok(());
        }
    }
    let s = s.strip_prefix("from ").unwrap_or(s).trim();
    for sep in [" to ", " through ", " thru ", " until ", " till ", "...", "..", "–", "—", " - "] {
        if let Some((a, b)) = s.split_once(sep) {
            push(list, part, range(part, a, b)?);
            return Ok(());
        }
    }
    if let Some(found) = date(s) {
        push(list, part, What::One(found.map_err(|e| with_input(e, s, part))?));
        return Ok(());
    }
    if let Some((a, b)) = hyphen(s) {
        if is_digits(a) && is_digits(b) {
            hyphen_digits(a, b)?;
        }
        if a.starts_with(['-', '+']) && !b.starts_with(['-', '+']) {
            return Err(format!("{}: write a range with years before 1 as \"{a} to {b}\" or \"{a} to -{b}\".", quote(part)));
        }
        if s.strip_prefix(a).is_some_and(|rest| rest.starts_with(' ') && rest.trim_start().strip_prefix('-').is_some_and(|r| !r.starts_with(' '))) {
            return Err(format!("{}: write {a} to {b} for a range, or {a}, -{b} for two years.", quote(part)));
        }
        push(list, part, range(part, a, b)?);
        return Ok(());
    }
    // 2020 2024 2028, as from a row of a table.
    let words: Vec<&str> = s.split_whitespace().collect();
    if words.len() > 1 && words.iter().all(|w| is_digits(w)) {
        if words.iter().any(|w| !(4..=5).contains(&w.len())) {
            return Err(format!("{} could be one number or several years. Write a year without spaces, such as 1900, and put commas between years.", quote(part)));
        }
        for word in words {
            push(list, word, What::One(year(word, false)?));
        }
        return Ok(());
    }
    push(list, part, What::One(year(s, false).map_err(|e| with_input(e, s, part))?));
    Ok(())
}

/// Shows the input as it was written, not in lower case.
fn with_input(e: String, lower: &str, input: &str) -> String {
    match e.strip_prefix(&quote(lower)) {
        Some(rest) => format!("{}{rest}", quote(input)),
        None => e,
    }
}

/// At the first hyphen that is not a sign.
fn hyphen(s: &str) -> Option<(&str, &str)> {
    let (i, _) = s.char_indices().skip(1).find(|(_, c)| *c == '-')?;
    Some((s.get(..i)?.trim(), s.get(i + 1..)?.trim()))
}

fn hyphen_digits(a: &str, b: &str) -> Result<(), String> {
    let s = format!("{a}-{b}");
    let n: u32 = b.parse().unwrap_or(0);
    if a.len() != 4 || b.len() > 3 {
        return Ok(());
    }
    if b.len() < 3 {
        let first: u32 = a.parse().unwrap_or(0);
        let last = first - first % 100 + n + if n <= first % 100 { 100 } else { 0 };
        let month = if (1..=12).contains(&n) { format!(" If it is a month, write only the year, {a}.") } else { String::new() };
        return Err(format!("{}: write both years of a range with four digits, such as {a} to {last}.{month}", quote(&s)));
    }
    if (1..=366).contains(&n) {
        return Err(format!("{} could be day {n} of {a} or a range of years. Write {a} for the year, or {a} to {} for a range.", quote(&s), name(n.into())));
    }
    Ok(())
}

fn range(input: &str, a: &str, b: &str) -> Result<What, String> {
    let (a, b) = (a.trim(), b.trim());
    if a.is_empty() || b.is_empty() {
        return Err(format!("{}: a range needs two years, such as 2000 to 2050.", quote(input)));
    }
    let signed = |s: &str| s == "0" || s.starts_with(['-', '+']);
    let short = signed(a) || signed(b);
    let read = |s: &str| date(s).unwrap_or_else(|| year(s, short));
    let (first, last) = (read(a)?, read(b)?);
    for (one, other, text) in [(first, last, b), (last, first, a)] {
        // "3000 to 2000 BC": 3000 BC or AD 3000?
        if one.form == Form::Era && one.value < 1 && other.form == Form::Plain {
            return Err(format!("{}: {text} could be BC or AD. Write BC or AD after both years.", quote(input)));
        }
    }
    Ok(What::Range(first, last))
}

/// A year without a month. With `short`, 1 or 2 digits are allowed, because the other end of
/// the range shows that the numbering is astronomical.
fn year(s: &str, short: bool) -> Result<Year, String> {
    let q = quote(s);
    for (era, bc) in [("b.c.e.", true), ("bce", true), ("b.c.", true), ("bc", true), ("c.e.", false), ("ce", false), ("a.d.", false), ("ad", false)] {
        let Some(number) = s.strip_suffix(era).or_else(|| s.strip_prefix(era)) else { continue };
        let number = number.trim();
        if number.strip_prefix('-').is_some_and(is_digits) {
            return Err(format!("{q}: use a minus sign or BC, not both. -43 is the same year as 44 BC."));
        }
        if !is_digits(number) {
            break;
        }
        let n = bounded(s, number)?;
        if n == 0 {
            return Err(format!("{q}: there is no year 0 with BC or AD. The year before AD 1 is 1 BC."));
        }
        return Ok(Year { value: if bc { 1 - n } else { n }, form: Form::Era });
    }
    if let Some(number) = s.strip_prefix(['-', '+']).filter(|n| is_digits(n)) {
        let n = bounded(s, number)?;
        return Ok(Year { value: if s.starts_with('-') { -n } else { n }, form: Form::Signed });
    }
    if is_digits(s) {
        let n = bounded(s, s)?;
        if n == 0 && (s.len() == 1 || s.len() == 4) {
            return Ok(Year { value: 0, form: Form::Signed });
        }
        if s.len() < 3 && !short {
            return Err(two_digits(s, s));
        }
        if s.len() == 3 && s.starts_with('0') {
            return Err(format!("{q}: write the year with four digits, such as 0{s} or 2{s}."));
        }
        return Ok(Year { value: n, form: Form::Plain });
    }
    Err(explain(s))
}

fn bounded(s: &str, number: &str) -> Result<i64, String> {
    let n: i64 = number.parse().unwrap_or(i64::MAX);
    if n > MAX_YEAR {
        return Err(format!("{}: years can have at most 5 digits, up to {MAX_YEAR}. Write a date as 2024-02-29.", quote(s)));
    }
    Ok(n)
}

/// Why this text is not a year.
fn explain(s: &str) -> String {
    let q = quote(s);
    if let Some(n) = s.strip_prefix(['\'', '’', '‘']).filter(|n| is_digits(n) && n.len() == 2) {
        return two_digits(s, n);
    }
    if s.contains("century") || s.strip_suffix("'s").or_else(|| s.strip_suffix("’s")).or_else(|| s.strip_suffix('s')).is_some_and(is_digits) {
        return format!("{q}: write a decade or a century as a range, such as 1900 to 1909 or 1901 to 2000.");
    }
    let mut words = s.split_whitespace();
    if let (Some(n), Some(era)) = (words.next(), words.next()) {
        if is_digits(n) && matches!(era.replace('.', "").as_str(), "ah" | "am" | "be" | "sh" | "he" | "auc") {
            return format!("{q}: only the Gregorian and the Julian calendar are supported. Convert the year first.");
        }
    }
    if let Some((a, b)) = s.split_once('/') {
        if is_digits(a) && is_digits(b) && a.len() == 4 {
            return if b.len() == 4 {
                format!("{q}: write {a}, {b} for two years, or {a} to {b} for a range.")
            } else {
                format!("{q} could be a month or two years. Write only the year, {a}, or write both years with four digits.")
            };
        }
    }
    if let Some((a, b)) = s.split_once('.') {
        if is_digits(a) && is_digits(b) {
            return format!("{q}: write the year as a whole number without a point, such as 2024.");
        }
    }
    format!("{q} is not a year. Write a year such as 2024, 44 BC or -43, a range such as 2000 to 2050, or a date such as 2024-02-29.")
}

/// None if this does not look like a date.
fn date(s: &str) -> Option<Result<Year, String>> {
    let q = quote(s);
    let bad = |why: &str| Some(Err(format!("{q} is not a date: {why}. Write the year, or a date such as 2024-02-29.")));
    let found = |year: &str, leap_day: bool| {
        // Four digits always fit.
        Some(Ok(Year { value: year.parse().unwrap_or(0), form: Form::Date { leap_day } }))
    };
    // 2024-02-29T12:00:00Z
    let day = match s.split_once(['t', ' ']) {
        Some((d, time)) if is_time(time.trim()) => d,
        _ => s,
    };
    if is_digits(s) && s.len() == 8 {
        let (y, m, d) = (s.get(..4)?, s.get(4..6)?.parse().ok()?, s.get(6..)?.parse().ok()?);
        return if real(m, d) { found(y, (m, d) == (2, 29)) } else { bad("with 8 digits, it must be year, month and day") };
    }
    for sep in ['-', '/', '.'] {
        let parts: Vec<&str> = day.split(sep).collect();
        if !parts.iter().all(|p| is_digits(p)) {
            continue;
        }
        let n = |i: usize| parts.get(i).filter(|p| p.len() <= 2).and_then(|p| p.parse::<u32>().ok()).unwrap_or(0);
        let long = |i: usize| parts.get(i).is_some_and(|p| p.len() == 4);
        match parts.len() {
            // 02/2024
            2 if sep != '-' && long(1) && !long(0) => {
                return if (1..=12).contains(&n(0)) { found(parts[1], false) } else { bad("the month must be 1 to 12") };
            }
            3 if long(0) => {
                return if real(n(1), n(2)) { found(parts[0], (n(1), n(2)) == (2, 29)) } else { bad("after the year comes a month from 1 to 12 and a day that exists") };
            }
            3 if long(2) => {
                let (a, b) = (n(0), n(1));
                return if real(a, b) || real(b, a) { found(parts[2], (a, b) == (2, 29) || (a, b) == (29, 2)) } else { bad("there is no such day and month") };
            }
            3 if parts.iter().all(|p| p.len() <= 2) => {
                return Some(Err(format!("{q}: the year has only two digits. Write it with four digits, such as 2024-02-29.")));
            }
            _ => {}
        }
    }
    named_date(s, &q)
}

/// 29 Feb 2024, February 29, 2024, 29-Feb-2024, Feb 2024.
fn named_date(s: &str, q: &str) -> Option<Result<Year, String>> {
    let words: Vec<&str> = s.split([' ', ',', '-', '/']).filter(|w| !w.is_empty()).collect();
    if !(2..=3).contains(&words.len()) {
        return None;
    }
    let (m, last_day) = words.iter().find_map(|w| month(w))?;
    let rest: Vec<&str> = words.iter().filter(|w| month(w).is_none()).map(|w| ordinal(w)).collect();
    if rest.len() + 1 != words.len() || !rest.iter().all(|w| is_digits(w)) {
        return None;
    }
    let Some(year) = rest.iter().find(|w| w.len() == 4) else {
        return Some(Err(format!("{q}: the year with four digits is missing. Write a date such as 29 February 2024.")));
    };
    let day = match rest.iter().find(|w| w.len() <= 2) {
        Some(d) => d.parse().unwrap_or(0),
        None if rest.len() == 1 => 1,
        None => return None,
    };
    if !(1..=last_day).contains(&day) {
        return Some(Err(format!("{q} is not a date: this month has no day {day}.")));
    }
    Some(Ok(Year { value: year.parse().unwrap_or(0), form: Form::Date { leap_day: (m, day) == (2, 29) && rest.len() == 2 } }))
}

/// Could be a day of some year, so February has 29.
fn real(m: u32, d: u32) -> bool {
    m >= 1 && MONTHS.get(m as usize - 1).is_some_and(|month| (1..=month.2).contains(&d))
}

fn is_time(s: &str) -> bool {
    let hour = s.split(':').next().unwrap_or("");
    s.contains(':')
        && is_digits(hour)
        && hour.parse::<u32>().is_ok_and(|h| h <= 24)
        && s.strip_suffix('z').unwrap_or(s).bytes().all(|b| b.is_ascii_digit() || matches!(b, b':' | b'.' | b'+' | b'-'))
}
