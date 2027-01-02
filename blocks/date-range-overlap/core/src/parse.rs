//! Reads the list of ranges. A line is searched for dates; what is left before, between and
//! after them must be a name, a separator or nothing, or the line is refused.

use super::{DateOrder, MAX_CHARS, MAX_NAME_CHARS, MAX_RANGES, MAX_YEAR, MIN_YEAR};
use chrono::{Datelike, NaiveDate};

pub const SECOND: i128 = 1_000_000_000;
pub const DAY: i128 = 86_400 * SECOND;

const MONTHS: [&str; 12] = [
    "january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november",
    "december",
];
const WEEKDAYS: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];

/// A time of day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    /// Nanoseconds after midnight, up to and including 24:00.
    pub ns: i128,
    /// UTC offset in minutes.
    pub offset: Option<i32>,
    /// `9:00` could be morning or evening if other times have am or pm.
    bare_hour: bool,
    /// Hour written with one digit and without am or pm.
    short: bool,
    meridiem: bool,
    /// `-05:00` after `09:00` could also be an end time.
    dash_offset: bool,
}

/// The start or the end of a range as written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// Days since 1970-01-01.
    pub day: i128,
    pub clock: Option<Clock>,
}

#[derive(Debug)]
pub struct Entry {
    /// For error messages: `Range 2 ("…")`.
    pub label: String,
    /// Empty if there was none.
    pub name: String,
    pub start: Moment,
    pub end: Moment,
}

/// The text for an error message, shortened if it is long.
pub fn quote(s: &str) -> String {
    let s = s.trim();
    let mut short: String = s.chars().take(60).collect();
    if short.len() < s.len() {
        short.push('…');
    }
    format!("\"{short}\"")
}

fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\u{FEFF}' | '\u{00AD}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' => {}
            '\n' | '\r' | '\u{2028}' | '\u{2029}' | '\u{85}' => out.push('\n'),
            '\t' => out.push(','),
            '\u{FF01}'..='\u{FF5E}' => out.extend(char::from_u32(c as u32 - 0xFEE0)),
            '\u{2010}' | '\u{2011}' | '\u{2212}' => out.push('-'),
            // A typographic dash between two times is never the sign of a UTC offset.
            '\u{2012}'..='\u{2015}' => out.push_str(" - "),
            '→' | '⇒' | '➔' | '➜' => out.push_str(" to "),
            '“' | '”' | '„' | '«' | '»' => out.push('"'),
            '‘' | '’' => out.push('\''),
            c if c.is_whitespace() || c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// Runs of spaces become one, so that looking ahead stays short.
fn squeeze(line: &str) -> String {
    line.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

// ---- Looking at characters ----

fn at(c: &[char], i: usize) -> char {
    c.get(i).copied().unwrap_or('\0')
}

/// How many digits start at `i`, and their value (only meaningful up to 9 digits).
fn digits(c: &[char], i: usize) -> (usize, u32) {
    let run = c.get(i..).unwrap_or_default().iter().take(10).map_while(|d| d.to_digit(10));
    run.fold((0, 0), |(n, v), d| (n + 1, if n < 9 { v * 10 + d } else { v }))
}

fn word(c: &[char], i: usize) -> String {
    c.get(i..).unwrap_or_default().iter().take(12).take_while(|c| c.is_alphabetic()).collect::<String>().to_lowercase()
}

fn lookup(names: &[&str], word: &str) -> Option<usize> {
    let word = if word == "sept" { "sep" } else { word };
    names.iter().position(|n| *n == word || (word.len() >= 3 && word.len() <= 5 && n.starts_with(word) && (word.len() == 3 || names.len() == 7)))
}

fn skip_space(c: &[char], i: usize) -> usize {
    i + usize::from(at(c, i) == ' ')
}

fn skip_ordinal(c: &[char], i: usize) -> usize {
    if matches!(word(c, i).as_str(), "st" | "nd" | "rd" | "th") { i + 2 } else { i }
}

fn text(c: &[char], from: usize, to: usize) -> String {
    c.get(from..to.min(c.len())).unwrap_or_default().iter().collect()
}

// ---- Dates ----

type Found<T> = Option<Result<(T, usize), String>>;

fn real_date(q: &str, y: u32, m: u32, d: u32) -> Result<NaiveDate, String> {
    let year = i32::try_from(y).ok().filter(|y| (MIN_YEAR..=MAX_YEAR).contains(y));
    let year = year.ok_or_else(|| format!("{q}: the year must be from {MIN_YEAR} to {MAX_YEAR}."))?;
    if !(1..=12).contains(&m) {
        return Err(format!("{q}: there is no month {m}. Write dates as year-month-day, such as 2026-01-31."));
    }
    NaiveDate::from_ymd_opt(year, m, d).ok_or_else(|| {
        let last = (28..=31).rev().find(|d| NaiveDate::from_ymd_opt(year, m, *d).is_some()).unwrap_or(31);
        format!("{q}: there is no day {d} in that month. {:04}-{m:02} has the days 1 to {last}.", year)
    })
}

/// `2026-01-05`, `2026/1/5`, `2026.01.05`.
fn year_first(c: &[char], i: usize) -> Option<(u32, u32, u32, usize)> {
    let (n, y) = digits(c, i);
    let sep = at(c, i + 4);
    if n != 4 || !matches!(sep, '-' | '/' | '.') {
        return None;
    }
    let (n, m) = digits(c, i + 5);
    let next = i + 5 + n;
    if !(1..=2).contains(&n) || at(c, next) != sep {
        return None;
    }
    let (n, d) = digits(c, next + 1);
    (1..=2).contains(&n).then_some((y, m, d, next + 1 + n))
}

/// A year of four digits at `i` that is not itself the start of a date like `2026-01-05`.
fn final_year(c: &[char], i: usize) -> Option<(u32, usize)> {
    let (n, y) = digits(c, i);
    (n == 4 && year_first(c, i).is_none()).then_some((y, i + 4))
}

fn short_year(q: &str) -> String {
    format!("{q} has a year of two digits, which can be read in several ways. Write dates as year-month-day, such as 2026-01-31.")
}

fn scan_date(c: &[char], i: usize, order: DateOrder, notes: &mut Vec<String>) -> Found<NaiveDate> {
    let weekday = lookup(&WEEKDAYS, &word(c, i));
    if let Some(weekday) = weekday {
        let mut j = i + word(c, i).chars().count();
        if matches!(at(c, j), ',' | '.') {
            j += 1;
        }
        return match scan_plain_date(c, skip_space(c, j), order, notes)? {
            Ok((date, end)) if date.weekday().num_days_from_monday() as usize != weekday => Some(Err(format!(
                "{}: {date} is a {}. Correct the date, or leave out the weekday.",
                quote(&text(c, i, end)),
                date.format("%A"),
            ))),
            found => Some(found),
        };
    }
    scan_plain_date(c, i, order, notes)
}

fn scan_plain_date(c: &[char], i: usize, order: DateOrder, notes: &mut Vec<String>) -> Found<NaiveDate> {
    let finish = |y, m, d, end: usize| {
        let q = quote(&text(c, i, end));
        if at(c, end).is_ascii_digit() {
            return Some(Err(format!("{q} is followed by another digit. Write dates as year-month-day, such as 2026-01-31.")));
        }
        Some(real_date(&q, y, m, d).map(|date| (date, end)))
    };
    if let Some((y, m, d, end)) = year_first(c, i) {
        return finish(y, m, d, end);
    }
    let (n, first) = digits(c, i);
    if n == 0 {
        // "January 5, 2026"
        let name = word(c, i);
        let m = lookup(&MONTHS, &name)? as u32 + 1;
        let mut j = i + name.chars().count();
        if at(c, j) == '.' {
            j += 1;
        }
        if !matches!(at(c, j), ' ' | '-') {
            return None;
        }
        let (n, d) = digits(c, j + 1);
        if !(1..=2).contains(&n) {
            return None;
        }
        let mut j = skip_ordinal(c, j + 1 + n);
        if matches!(at(c, j), ',' | '-') {
            j += 1;
        }
        let (y, end) = final_year(c, skip_space(c, j))?;
        return finish(y, m, d, end);
    }
    if n == 8 {
        // 20260105. Numbers that cannot be meant as a date may be part of a name.
        let (y, m, d) = (first / 10_000, first / 100 % 100, first % 100);
        return if (1900..2200).contains(&y) { finish(y, m, d, i + 8) } else { None };
    }
    if n > 2 {
        return None;
    }
    let j = i + n;
    let sep = at(c, j);
    if matches!(sep, '-' | '/' | '.') && at(c, j + 1).is_ascii_digit() {
        // 05/01/2026
        let (n, second) = digits(c, j + 1);
        let k = j + 1 + n;
        if n > 2 || at(c, k) != sep {
            return None;
        }
        let (n, y) = digits(c, k + 1);
        let end = k + 1 + n;
        let q = quote(&text(c, i, end));
        if n == 2 && !(at(c, end) == sep && at(c, end + 1).is_ascii_digit()) {
            return Some(Err(short_year(&q)));
        }
        if n != 4 {
            return None;
        }
        if year_first(c, k + 1).is_some() {
            return Some(Err(format!("{} can be split into dates in two ways. Put \" to \" between the start and the end.", quote(&text(c, i, end + 6)))));
        }
        let possible = |n: u32| (1..=12).contains(&n);
        let unclear = possible(first) && possible(second) && first != second;
        let (m, d) = match order {
            DateOrder::DayFirst => (second, first),
            DateOrder::MonthFirst => (first, second),
            // Countries that write dates with dots put the day first.
            DateOrder::Auto if sep == '.' => {
                if unclear && !notes.iter().any(|n| n.contains("read day first")) {
                    notes.push(format!("{q} was read day first, as {y:04}-{second:02}-{first:02}, and so were other dates with dots. Set date_order to month_first if that is wrong."));
                }
                (second, first)
            }
            DateOrder::Auto if unclear => {
                return Some(Err(format!("{q} could be {y:04}-{second:02}-{first:02} (day first) or {y:04}-{first:02}-{second:02} (month first). Set date_order to day_first or month_first, or write dates as year-month-day.")));
            }
            DateOrder::Auto if first > 12 => (second, first),
            DateOrder::Auto => (first, second),
        };
        if order != DateOrder::Auto && !possible(m) && possible(d) {
            return Some(Err(format!("{q} does not fit date_order {}, because there is no month {m}. Change date_order, or write dates as year-month-day.", order.name())));
        }
        return finish(y, m, d, end);
    }
    // "5 January 2026", "5-Jan-2026", "5th of January 2026"
    let mut j = skip_ordinal(c, j);
    if matches!(at(c, j), ' ' | '-' | '.' | '/') {
        j += 1;
    }
    j = skip_space(c, j);
    if word(c, j) == "of" {
        j = skip_space(c, j + 2);
    }
    let name = word(c, j);
    let m = lookup(&MONTHS, &name)? as u32 + 1;
    j += name.chars().count();
    let dashed = matches!(at(c, j), '-' | '/');
    if matches!(at(c, j), '-' | '/' | '.' | ',') {
        j += 1;
    }
    j = skip_space(c, j);
    if dashed && digits(c, j).0 == 2 {
        return Some(Err(short_year(&quote(&text(c, i, j + 2)))));
    }
    let (y, end) = final_year(c, j)?;
    finish(y, m, first, end)
}

// ---- Times ----

/// `after_t`: the time follows the T of an ISO date-time, where `0900` is a time too.
fn scan_clock(c: &[char], i: usize, after_t: bool) -> Found<Clock> {
    let (n, mut h) = digits(c, i);
    let (mut m, mut s, mut ns) = (0, 0, 0i128);
    let mut seconds = false;
    let mut j = i + n;
    let bad = |end: usize, why: &str| Some(Err(format!("{}: {why}", quote(&text(c, i, end)))));
    if (1..=2).contains(&n) && at(c, j) == ':' {
        let (n, v) = digits(c, j + 1);
        if n != 2 {
            return bad(j + 1 + n, "minutes need two digits, such as 09:05.");
        }
        m = v;
        j += 3;
        if at(c, j) == ':' {
            let (n, v) = digits(c, j + 1);
            if n != 2 {
                return bad(j + 1 + n, "seconds need two digits, such as 09:05:07.");
            }
            (s, seconds) = (v, true);
            j += 3;
            if at(c, j) == '.' && at(c, j + 1).is_ascii_digit() {
                let (n, v) = digits(c, j + 1);
                if n > 9 {
                    return bad(j + 11, "at most 9 decimals of a second are possible.");
                }
                ns = i128::from(v) * 10i128.pow(9 - n as u32);
                j += 1 + n;
            }
        }
    } else if after_t && matches!(n, 2 | 4 | 6) {
        let all = h;
        (h, m, s) = match n {
            2 => (all, 0, 0),
            4 => (all / 100, all % 100, 0),
            _ => (all / 10_000, all / 100 % 100, all % 100),
        };
        seconds = n == 6;
    } else if !(1..=2).contains(&n) {
        return None;
    }
    let plain = after_t || at(c, i + n) == ':';

    // am and pm
    let k = skip_space(c, j);
    let half = text(c, k, k + 4).to_lowercase();
    let half = ["a.m.", "p.m.", "am", "pm"].into_iter().find(|m| half.starts_with(m) && !at(c, k + m.len()).is_alphanumeric());
    let meridiem = half.is_some();
    if let Some(half) = half {
        if !(1..=12).contains(&h) {
            return bad(k + half.len(), "the hour must be from 1 to 12 with am or pm.");
        }
        h = h % 12 + if half.starts_with('p') { 12 } else { 0 };
        j = k + half.len();
    } else if !plain {
        return None;
    }
    if at(c, j).is_ascii_digit() || (at(c, j) == ':' && at(c, j + 1).is_ascii_digit()) {
        return bad(j + 2, "this is not a time such as 09:30.");
    }
    if s == 60 {
        return bad(j, "leap seconds are not supported. Use :59 or the next minute.");
    }
    if m > 59 || s > 59 || h > 24 || (h == 24 && (m, s, ns) != (0, 0, 0)) {
        return bad(j, "there is no such time. Hours go from 00 to 23 (24:00 is the end of the day), minutes and seconds from 00 to 59.");
    }

    // UTC offset
    let (mut offset, mut dash_offset) = (None, false);
    let k = skip_space(c, j);
    let zone = word(c, k);
    let mut sign_at = k;
    if matches!(zone.as_str(), "z" | "utc" | "gmt") && !at(c, k + zone.len()).is_ascii_digit() {
        offset = Some(0);
        j = k + zone.len();
        sign_at = j;
    }
    let sign = at(c, sign_at);
    if matches!(sign, '+' | '-') && zone != "z" {
        let (n, v) = digits(c, sign_at + 1);
        let (oh, om, end) = match n {
            2 if at(c, sign_at + 3) == ':' && digits(c, sign_at + 4).0 == 2 => (v, digits(c, sign_at + 4).1, sign_at + 6),
            2 => (v, 0, sign_at + 3),
            4 => (v / 100, v % 100, sign_at + 5),
            _ => (99, 0, sign_at + 1 + n),
        };
        // "09:00-2026-01-06" and "09:00-10/01/2026": the dash is a separator. But in
        // "09:00-0500/2026-01-06" it starts an offset.
        let date_follows = sign == '-' && scan_plain_date(c, sign_at + 1, DateOrder::DayFirst, &mut Vec::new()).is_some();
        let longer = at(c, end) == ':' || at(c, end).is_alphanumeric();
        if date_follows || (sign == '-' && (n == 0 || at(c, sign_at + 1) == ' ')) {
            // Not an offset.
        } else if oh == 99 || longer || om > 59 {
            return bad(end, "the UTC offset cannot be read. Write it as +02:00 or -05:00. For an end time, put \" to \" before it.");
        } else if sign == '-' && !after_t && !seconds && n == 2 && at(c, sign_at + 3) != ':' {
            return bad(end, "this could be a UTC offset or an end time. Write the offset as -05:00, or put \" to \" before the end time.");
        } else if oh * 60 + om > if sign == '-' { 12 * 60 } else { 14 * 60 } {
            return bad(end, "UTC offsets go from -12:00 to +14:00. For an end time, put \" to \" before it.");
        } else {
            let minutes = (oh * 60 + om) as i32;
            offset = Some(if sign == '-' { -minutes } else { minutes });
            dash_offset = sign == '-' && !after_t && !seconds;
            j = end;
        }
    }
    let ns = i128::from(h * 3600 + m * 60 + s) * SECOND + ns;
    let bare = !after_t && !meridiem;
    let clock = Clock {
        ns,
        offset,
        bare_hour: bare && (1..=12).contains(&h),
        short: bare && n == 1,
        meridiem,
        dash_offset,
    };
    Some(Ok((clock, j)))
}

/// The time after a date that ends at `i`.
fn scan_time_after(c: &[char], i: usize) -> Found<Clock> {
    if matches!(at(c, i), 'T' | 't') && at(c, i + 1).is_ascii_digit() {
        return scan_clock(c, i + 1, true).or_else(|| Some(Err(format!("{}: the time after T cannot be read. Write it as T09:30.", quote(&text(c, i, i + 8))))));
    }
    let mut j = i + usize::from(at(c, i) == ',');
    j = skip_space(c, j);
    if j == i {
        return None;
    }
    if word(c, j) == "at" {
        j = skip_space(c, j + 2);
    }
    scan_clock(c, j, false)
}

// ---- Lines ----

#[derive(Clone, Copy)]
enum Item {
    Moment(Moment),
    Time(Clock),
}

/// What stands between two dates.
#[derive(PartialEq)]
enum Link {
    /// `to`, a dash, a slash: start and end of one range.
    Strong,
    /// A comma or only a space.
    Weak,
    And,
    Other,
}

fn link(gap: &str) -> Link {
    let edge = |c: char| matches!(c, ' ' | ',' | '|' | '"' | '\'' | ':');
    match gap.trim_matches(edge).to_lowercase().as_str() {
        "" => Link::Weak,
        "to" | "until" | "till" | "til" | "through" | "thru" | "up to" | "-" | "--" | "->" | "-->" | "=>" | "/" | ".." | "..." | "…" | "~" | "end" | "ends" => Link::Strong,
        "and" => Link::And,
        _ => Link::Other,
    }
}

const SEPARATORS: [char; 9] = [' ', ',', '|', ':', '=', '-', '"', '\'', '/'];

fn trim_name(text: &str) -> &str {
    text.trim_start_matches(|c| SEPARATORS.contains(&c) || matches!(c, '*' | '•' | '·' | ')' | ']' | '}' | '.' | '?' | '!'))
        .trim_end_matches(|c| SEPARATORS.contains(&c) || matches!(c, '(' | '[' | '{'))
}

/// The name before the start of a range.
fn leading_name(text: &str) -> String {
    let mut name = trim_name(text);
    while let Some(word) = name.split(' ').next_back() {
        if !matches!(word.to_lowercase().as_str(), "from" | "between" | "start" | "starts" | "starting" | "is" | "does" | "do") {
            break;
        }
        name = trim_name(name.strip_suffix(word).unwrap_or_default());
        if name.is_empty() {
            break;
        }
    }
    // "1." is the number of a list item.
    if name.strip_suffix('.').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
        return String::new();
    }
    name.to_string()
}

fn is_header(line: &str) -> Result<bool, String> {
    let line = line.to_lowercase();
    if line.chars().any(|c| c.is_ascii_digit()) {
        return Ok(false);
    }
    let find = |words: [&str; 5]| words.iter().filter_map(|w| line.split(|c: char| !c.is_alphabetic()).position(|x| x == *w)).min();
    match (find(["start", "starts", "from", "begin", "begins"]), find(["end", "ends", "to", "until", "finish"])) {
        (Some(s), Some(e)) if e < s => Err("The first line says that the end comes before the start. Put the start of each range first.".into()),
        (Some(_), Some(_)) => Ok(true),
        _ => Ok(false),
    }
}

/// All ranges in the text, in order. Notes say how unclear input was read.
pub fn entries(input: &str, order: DateOrder, notes: &mut Vec<String>) -> Result<Vec<Entry>, String> {
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("ranges is longer than {MAX_CHARS} characters. Enter at most {MAX_RANGES} ranges."));
    }
    let input = clean(input);
    let mut list: Vec<Entry> = Vec::new();
    let mut first = true;
    for line in input.split(['\n', ';']) {
        let line = squeeze(line);
        if !line.chars().any(char::is_alphanumeric) {
            continue;
        }
        if std::mem::take(&mut first) && is_header(&line)? {
            continue;
        }
        read_line(&line, order, &mut list, notes).map_err(|e| format!("Range {} ({}): {e}", list.len() + 1, quote(&line)))?;
        if list.len() > MAX_RANGES {
            return Err(format!("There are more than {MAX_RANGES} ranges. Compare fewer at a time, because the number of pairs grows with the square."));
        }
    }
    check_half_days(&list, notes)?;
    Ok(list)
}

/// Times with am or pm next to times without them, and similar.
fn check_half_days(list: &[Entry], notes: &mut Vec<String>) -> Result<(), String> {
    let clocks = || list.iter().flat_map(|e| [(e, e.start.clock), (e, e.end.clock)]).filter_map(|(e, c)| Some((e, c?)));
    if clocks().any(|(_, c)| c.meridiem) {
        if let Some((e, _)) = clocks().find(|(_, c)| c.bare_hour) {
            return Err(format!("{}: one time has no am or pm, but others do. Add am or pm to every time, or write all times with 24 hours, such as 2026-01-05T14:30.", e.label));
        }
    } else if clocks().any(|(_, c)| c.short) && !clocks().any(|(_, c)| c.ns >= 13 * 3600 * SECOND) {
        // 13:00 or later shows that the clock has 24 hours.
        notes.push("Times without am or pm were read with 24 hours, so 2:00 is at night. Write 14:00 or 2:00 pm for the afternoon.".into());
    }
    if let Some((e, _)) = clocks().find(|(_, c)| c.dash_offset) {
        notes.push(format!("{}: a minus sign and time right after a time, such as -05:00, was read as a UTC offset and not as an end time. Put \" to \" before an end time.", e.label));
    }
    Ok(())
}

fn read_line(line: &str, order: DateOrder, list: &mut Vec<Entry>, notes: &mut Vec<String>) -> Result<(), String> {
    let c: Vec<char> = line.chars().collect();
    let mut items: Vec<(usize, usize, Item)> = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if (i > 0 && c[i - 1].is_alphanumeric()) || !c[i].is_alphanumeric() {
            i += 1;
            continue;
        }
        if let Some(found) = scan_date(&c, i, order, notes) {
            let (date, end) = found?;
            let day = i128::from(date.num_days_from_ce() - 719_163);
            let (clock, end) = match scan_time_after(&c, end) {
                Some(time) => time.map(|(clock, end)| (Some(clock), end))?,
                None => (None, end),
            };
            items.push((i, end, Item::Moment(Moment { day, clock })));
            i = end;
        } else if let Some(found) = scan_clock(&c, i, false) {
            let (clock, end) = found?;
            items.push((i, end, Item::Time(clock)));
            i = end;
        } else {
            i += 1;
        }
        // Three dates on a line are already wrong or several ranges; the list has a limit.
        if items.len() > 2 * (MAX_RANGES + 1) {
            return Err(format!("There are more than {MAX_RANGES} ranges."));
        }
    }

    let gap = |from: usize, to: usize| text(&c, from, to);
    match items[..] {
        [] => return Err("no complete date was found. Write a start and an end such as 2026-01-05 to 2026-01-10, each with day, month and year.".into()),
        [(_, _, Item::Time(_)), ..] => return Err("there is a time without a date before it. Write the date first, such as 2026-01-05 09:00, and leave times out of names.".into()),
        [(_, _, Item::Moment(Moment { clock: Some(Clock { dash_offset: true, .. }), .. }))] => {
            return Err("only one date was found, because a minus sign right after a time starts a UTC offset. For a range on one day, put \" to \" before the end time, such as 2026-01-05 09:00 to 12:00.".into());
        }
        [_] if ["present", "now", "today", "ongoing", "current"].iter().any(|w| line.to_lowercase().split(|c: char| !c.is_alphabetic()).any(|x| x == *w)) => {
            return Err("a range needs a start date and an end date. Write the actual date instead of a word such as now or present, or a date far ahead for a range without an end.".into());
        }
        [_] => return Err("only one complete date was found. Write a start and an end, such as 2026-01-05 to 2026-01-10, both with day, month and year. For a single day, write its date twice.".into()),
        _ => {}
    }
    let several = items.len() > 2;
    if items.len() % 2 == 1 {
        return Err(format!("there are {} dates or times. Write one range per line, each with one start and one end. If each of them is a single day, write its date twice.", items.len()));
    }
    let tail_from = items.last().map_or(0, |i| i.1);
    let mut before = gap(0, items[0].0);
    for (n, pair) in items.chunks_exact(2).enumerate() {
        let ((_, start_end, start), (end_start, end_end, end)) = (pair[0], pair[1]);
        let Item::Moment(start) = start else {
            return Err("there is a time without a date before it. Write a date in front of every start time.".into());
        };
        let between = gap(start_end, end_start);
        let after_between = before.trim().to_lowercase().ends_with("between");
        match link(&between) {
            Link::Strong => {}
            Link::Weak if !several => {}
            Link::Weak => return Err("there are more than two dates, and it is not clear which belong together. Write one range per line, or put \" to \" between each start and end.".into()),
            Link::And if after_between => {}
            Link::And => return Err("\"and\" can join two separate days or the two ends of a range. Write \" to \" between the start and the end.".into()),
            Link::Other => return Err(unexpected(&between, start.clock.is_some())),
        }
        let end = match end {
            Item::Moment(m) => m,
            Item::Time(clock) => {
                let Some(begin) = start.clock else {
                    return Err("the end is a time, but the start is a whole date. Write a time at the start too.".into());
                };
                let end = Moment { day: start.day, clock: Some(Clock { offset: clock.offset.or(begin.offset), ..clock }) };
                if clock.ns <= begin.ns {
                    return Err("the end time has no date and is not after the start time. If it is on the next day, write its date too.".into());
                }
                if !notes.iter().any(|n| n.starts_with("An end time without a date")) {
                    notes.push("An end time without a date was read as a time on the day of the start.".into());
                }
                end
            }
        };

        let next = items.get(2 * n + 2).map_or(c.len(), |i| i.0);
        let after = gap(end_end, next);
        let open = before.trim_end().chars().next_back();
        let close = after.trim_start().chars().next();
        if matches!((open, close), (Some('['), Some(')')) | (Some('('), Some(']'))) {
            return Err("brackets such as [ and ) are not used to say whether the end counts. Leave them out, and set end to included or excluded.".into());
        }
        let mut name = leading_name(&before);
        before = String::new();
        if several && end_end != tail_from {
            before = next_name(&after)?;
        } else {
            let tail = after.trim_start_matches(['"', '\'', ')', ']', '}', ' ', '?', '.', '!']);
            let extra = trim_name(tail).trim_end_matches(')');
            // "Do … and … overlap?"
            if !extra.is_empty() && extra.trim_end_matches(['?', '.']).to_lowercase() != "overlap" {
                if !name.is_empty() || several || !tail.starts_with([',', '|', ':', '-', '(']) {
                    return Err(unexpected(&after, end.clock.is_some()));
                }
                name = trim_name(extra.trim_start_matches('(')).to_string();
            }
        }
        if name.chars().nth(MAX_NAME_CHARS).is_some() {
            return Err(format!("the name is longer than {MAX_NAME_CHARS} characters. Write a short name, a comma, the start and the end."));
        }
        if name.split(' ').next_back().is_some_and(|w| matches!(w.to_lowercase().as_str(), "to" | "until" | "till" | "through")) {
            return Err(format!("{} is not a complete date. Write both dates with day, month and year.", quote(&name)));
        }
        list.push(Entry { label: format!("Range {} ({})", list.len() + 1, quote(line)), name, start, end });
    }
    Ok(())
}

/// The name of the next range on the same line, after a comma, "and" or "vs".
fn next_name(gap: &str) -> Result<String, String> {
    let gap = gap.trim_start_matches(['"', '\'', ')', ']', '}', ' ']);
    let mut rest = gap.trim_start_matches([',', '|', '&', ' ']);
    let mut separated = rest.len() < gap.len() || rest.is_empty();
    if link(gap) == Link::Strong {
        return Err("a dash or \"to\" joins more than two dates. Write one range per line.".into());
    }
    for joint in ["and", "vs.", "vs", "versus", "with", "overlapping with", "overlap with", "overlaps with", "overlap", "overlaps"] {
        let head: String = rest.chars().take(joint.len()).collect();
        if head.to_lowercase() == joint && !rest.chars().nth(joint.len()).is_some_and(char::is_alphanumeric) {
            rest = rest.get(joint.len()..).unwrap_or_default();
            separated = true;
            break;
        }
    }
    if separated { Ok(rest.to_string()) } else { Err(unexpected(gap, false)) }
}

fn unexpected(gap: &str, after_time: bool) -> String {
    let q = quote(gap);
    let lower = gap.to_lowercase();
    if lower.contains("clusive") || lower.contains("incl") || lower.contains("excl") {
        return format!("{q} cannot be read here. Leave it out, and set end to included or excluded for all ranges.");
    }
    if after_time && gap.trim_start().starts_with(char::is_alphabetic) {
        return format!("{q} after a time cannot be read. If it is a time zone, write the UTC offset instead, such as -05:00, because names and abbreviations can have several meanings.");
    }
    format!("{q} cannot be read here. Write an optional name, a comma, the start, \" to \" and the end, with every date as year-month-day.")
}
