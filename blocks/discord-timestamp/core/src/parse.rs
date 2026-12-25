//! Reading a moment as people and agents write it. Text with two plausible meanings is an
//! error that shows what to write instead, or gets a note that says how it was read.
use crate::zone::{offset_text, read_offset, read_zone, unknown_zone, Zone};
use crate::{check_range, quoted, Style, MAX_CHARS, MAX_UNIX, MAX_YEAR, MIN_UNIX, MIN_YEAR};
use jiff::civil::{Date, Time, Weekday};

pub enum Moment {
    /// Seconds since 1970-01-01 00:00 UTC, and the style if it came from a Discord code.
    Unix(i64, Option<Style>),
    /// Days by the calendar and then seconds, from now.
    FromNow { days: i64, seconds: i64 },
    /// A clock time, in the zone from the text if there is one.
    Clock { date: Date, time: Time, zone: Option<Zone> },
}

/// The calendar day it is now, in the zone from the text or else in the one of the caller. Only
/// known once the whole text is read, because the zone comes last.
type Today<'a> = &'a dyn Fn(Option<&Zone>) -> Date;

const MONTHS: [&str; 12] = [
    "january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december",
];
const WEEKDAYS: [(&str, Weekday); 7] = [
    ("monday", Weekday::Monday),
    ("tuesday", Weekday::Tuesday),
    ("wednesday", Weekday::Wednesday),
    ("thursday", Weekday::Thursday),
    ("friday", Weekday::Friday),
    ("saturday", Weekday::Saturday),
    ("sunday", Weekday::Sunday),
];

fn digits(s: &str) -> (&str, &str) {
    s.split_at(s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len()))
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// At least 3 letters of a name, as in Jan, Sept, Tues.
fn is_name(word: &str, name: &str) -> bool {
    let word = word.trim_end_matches('.');
    word.len() >= 3 && name.starts_with(word)
}

fn month_number(word: &str) -> Option<i64> {
    MONTHS.iter().position(|m| is_name(word, m)).map(|i| i as i64 + 1)
}

fn make_date(year: i64, month: i64, day: i64) -> Result<Date, String> {
    if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
        return Err(format!("the year is {year}. Use a year from {MIN_YEAR} to {MAX_YEAR}."));
    }
    if !(1..=12).contains(&month) {
        return Err(format!("there is no month {month}. Write the date as year-month-day, such as 2027-03-10."));
    }
    let first = jiff::civil::date(year as i16, month as i8, 1);
    if !(1..=i64::from(first.days_in_month())).contains(&day) {
        return Err(format!("{year}-{month:02} has {} days, so there is no day {day}.", first.days_in_month()));
    }
    Ok(jiff::civil::date(year as i16, month as i8, day as i8))
}

/// Digits that are a real date, as in 20270310.
fn compact_date(s: &str) -> Option<Date> {
    let n = |a, b| s.get(a..b)?.parse().ok();
    make_date(n(0, 4)?, n(4, 6)?, n(6, 8)?).ok()
}

/// Copied text brings typographic spaces, minus signs and invisible marks.
fn clean(text: &str) -> String {
    let mapped: String = text
        .chars()
        .filter(|c| !matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{feff}' | '\u{2060}'))
        .map(|c| match c {
            '\u{2212}' | '\u{2010}'..='\u{2014}' => '-',
            c if c.is_whitespace() => ' ',
            c => c,
        })
        .collect();
    mapped.trim_matches(|c| matches!(c, ' ' | '`' | '"' | '\'')).to_string()
}

pub fn read(input: &str, today: Today, notes: &mut Vec<String>) -> Result<Moment, String> {
    if input.chars().count() > MAX_CHARS {
        return Err(format!("the date is longer than {MAX_CHARS} characters. Enter one date and time, such as 2027-03-10 14:00."));
    }
    let text = clean(input);
    if text.is_empty() {
        return Err("enter a date and time, such as 2027-03-10 14:00.".to_string());
    }
    if text.contains("<t:") {
        return discord_code(&text);
    }
    if let Some(number) = unix_number(&text, notes) {
        return number;
    }
    let lower = text.to_lowercase();
    if let Some(moment) = from_now(&lower, notes) {
        return moment;
    }
    date_and_time(&lower, today, notes)
}

/// `<t:1618953630:R>`
fn discord_code(text: &str) -> Result<Moment, String> {
    let body = text.strip_prefix("<t:").and_then(|t| t.strip_suffix('>')).filter(|b| !b.contains(['<', '>']));
    let Some(body) = body else {
        return Err("enter only one Discord code, such as <t:1618953630:R>, with no other text.".to_string());
    };
    let (number, style) = body.split_once(':').map_or((body, None), |(n, s)| (n, Some(s)));
    let style = match style {
        None => Some(Style::DEFAULT),
        Some(s) => Some(Style::from_letter(s).ok_or_else(|| {
            format!("{} is not a Discord style. Use one of {}; capitals matter.", quoted(s), Style::letters())
        })?),
    };
    if !is_digits(number.strip_prefix('-').unwrap_or(number)) {
        return Err(format!("{} is not a whole number of seconds. A code looks like <t:1618953630:R>.", quoted(number)));
    }
    let n = number.parse::<i64>().unwrap_or(i64::MAX);
    // 10^12 milliseconds is the year 2001.
    if n.abs() >= 1_000_000_000_000 && (MIN_UNIX..=MAX_UNIX).contains(&(n / 1000)) {
        let suffix = body.split_once(':').map_or(String::new(), |(_, s)| format!(":{s}"));
        return Err(format!(
            "this code has milliseconds, but Discord counts seconds and will not show the right date. The code in seconds is <t:{}{suffix}>.",
            n.div_euclid(1000)
        ));
    }
    Ok(Moment::Unix(check_range(n)?, style))
}

/// Text that is only a number. None if there is anything else in it.
fn unix_number(text: &str, notes: &mut Vec<String>) -> Option<Result<Moment, String>> {
    let lower = text.to_lowercase();
    let labelled = ["unix", "epoch", "@"].iter().find_map(|l| lower.strip_prefix(l)).map(|t| t.trim_start_matches([' ', ':']));
    let body = labelled.unwrap_or(&lower);
    let unsigned = body.strip_prefix('-').unwrap_or(body);
    // 1,618,953,630: groups of three digits.
    let mut groups = unsigned.split([',', ' ', '_', '.', '\'']);
    let first = groups.next().unwrap_or("");
    let rest: Vec<&str> = groups.collect();
    if rest.len() >= 2 && is_digits(first) && first.len() <= 3 && rest.iter().all(|g| g.len() == 3 && is_digits(g)) {
        return Some(Err(format!("write a Unix timestamp without separators: {first}{}.", rest.concat())));
    }
    let (whole, fraction) = unsigned.split_once('.').map_or((unsigned, None), |(w, f)| (w, Some(f)));
    if !is_digits(whole) || fraction.is_some_and(|f| !is_digits(f)) {
        return None;
    }
    let Ok(size) = whole.parse::<i64>() else {
        return Some(Err(format!("the number {} is too large. A Unix timestamp in seconds has 10 digits today.", quoted(text))));
    };
    let n = if body.starts_with('-') { -size } else { size };
    let moment = |unix: i64| check_range(unix).map(|u| Moment::Unix(u, None));
    let has_fraction = fraction.is_some_and(|f| f.bytes().any(|b| b != b'0'));
    // Down, as clocks do: -0.5 s is still in the second that began at -1.
    let floor = |n: i64| if has_fraction && body.starts_with('-') { n - 1 } else { n };
    let dropped = "Discord codes have whole seconds, so the fraction of a second was dropped.";
    if labelled.is_some() {
        if has_fraction {
            notes.push(dropped.to_string());
        }
        return Some(moment(floor(n)));
    }
    // 20270310, 202703101400 and 20270310140000 are also dates.
    if n >= 0 && fraction.is_none() && matches!(whole.len(), 8 | 12 | 14) {
        if let Some(date) = compact_date(whole) {
            let clock = |a: usize| whole.get(a..a + 2);
            let time = match (clock(8), clock(10)) {
                (Some(h), Some(m)) => format!(" {h}:{m}"),
                _ => String::new(),
            };
            return Some(Err(format!(
                "{whole} could be a date or a Unix timestamp. For the date write {date}{time}; for the timestamp write unix {}.",
                if size >= MILLISECONDS { size / 1000 } else { size }
            )));
        }
    }
    if size < 100_000_000 {
        return Some(Err(format!(
            "{} is too short to be sure what it means. Write a date and time such as 2027-03-10 14:00, or for a Unix timestamp in seconds, unix {n}.",
            quoted(text)
        )));
    }
    if size >= MILLISECONDS {
        let seconds = n.div_euclid(1000);
        if !(MIN_UNIX..=MAX_UNIX).contains(&seconds) {
            return Some(Err(format!(
                "{} is too far {} for a Unix timestamp in seconds or milliseconds. If it is in microseconds or nanoseconds, remove the last 6 or 9 digits.",
                quoted(text), direction(n)
            )));
        }
        let sign = if n < 0 { "-" } else { "" };
        notes.push(format!("{sign}{whole} was read as milliseconds, because in seconds it would be far {}. Discord counts seconds: {seconds}.", direction(n)));
        if n.rem_euclid(1000) != 0 || has_fraction {
            notes.push(dropped.to_string());
        }
        return Some(moment(seconds));
    }
    if has_fraction {
        notes.push(dropped.to_string());
    }
    if n > 0 && whole.len() == 10 && compact_date(whole).is_some() && whole.get(8..).is_some_and(|h| h < "24") {
        notes.push(format!("{whole} was read as a Unix timestamp, not as a date with an hour. For a date, write it like 2027-03-10 14:00."));
    }
    Some(moment(floor(n)))
}

fn direction(n: i64) -> &'static str {
    if n < 0 { "in the past" } else { "in the future" }
}

/// Unix numbers from here on are milliseconds. In seconds it is the year 5138, in milliseconds 1973.
const MILLISECONDS: i64 = 100_000_000_000;

/// `now`, `in 2 hours`, `+1h30m`, `3 days ago`. None if the text is not about a length of time.
fn from_now(text: &str, notes: &mut Vec<String>) -> Option<Result<Moment, String>> {
    let text = text.trim_end_matches('.');
    if text == "now" || text == "right now" {
        return Some(Ok(Moment::FromNow { days: 0, seconds: 0 }));
    }
    let text = match text.strip_prefix("now").map(str::trim_start) {
        Some(rest) if rest.starts_with(['+', '-']) => rest,
        _ => text,
    };
    let (sign, body) = if let Some(rest) = text.strip_prefix("in ") {
        (Some(1), rest)
    } else if let Some(rest) = text.strip_prefix('+') {
        (Some(1), rest)
    } else if let Some(rest) = text.strip_prefix('-') {
        (Some(-1), rest)
    } else if let Some(rest) = text.strip_suffix(" ago") {
        (Some(-1), rest)
    } else if let Some(rest) = text.strip_suffix(" from now") {
        (Some(1), rest)
    } else {
        (None, text)
    };
    let (days, seconds) = match duration(body, notes)? {
        Ok(length) => length,
        Err(e) => return Some(Err(e)),
    };
    let Some(sign) = sign else {
        return Some(Err(format!("write \"in {body}\" for a time from now, or \"{body} ago\" for the past.")));
    };
    Some(Ok(Moment::FromNow { days: sign * days, seconds: sign * seconds }))
}

/// Days and seconds. None if the text is not a list of numbers with units.
fn duration(text: &str, notes: &mut Vec<String>) -> Option<Result<(i64, i64), String>> {
    let (mut days, mut seconds, mut parts, mut short_m) = (0, 0, 0, false);
    let mut rest = text.trim();
    while !rest.is_empty() {
        if parts > 0 {
            rest = rest.trim_start_matches([',', ' ']);
            rest = rest.strip_prefix("and ").unwrap_or(rest).trim_start();
        }
        let (number, after) = match rest.split_once(' ') {
            Some(("a" | "an" | "one", after)) => ("1", after),
            _ => digits(rest),
        };
        if number.is_empty() {
            return None;
        }
        let decimal = after.starts_with(['.', ',']) && after.get(1..).is_some_and(|a| a.starts_with(|c: char| c.is_ascii_digit()));
        let after = if decimal { digits(after.get(1..)?).1 } else { after }.trim_start();
        let (unit, next) = after.split_at(after.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(after.len()));
        let (to_days, to_seconds) = match unit {
            "s" | "sec" | "secs" | "second" | "seconds" => (0, 1),
            "m" | "min" | "mins" | "minute" | "minutes" => (0, 60),
            "h" | "hr" | "hrs" | "hour" | "hours" => (0, 3600),
            "d" | "day" | "days" => (1, 0),
            "w" | "wk" | "wks" | "week" | "weeks" => (7, 0),
            "mo" | "month" | "months" | "y" | "yr" | "yrs" | "year" | "years" => {
                return Some(Err("months and years have no fixed length. Use days or weeks, or write the date, such as 2027-03-10 14:00.".to_string()));
            }
            _ => return None,
        };
        if decimal {
            return Some(Err("use whole numbers for a length of time, such as 1h 30m instead of 1.5 hours.".to_string()));
        }
        let Some(n) = number.parse::<i64>().ok().filter(|n| *n <= 1_000_000_000_000) else {
            return Some(Err(format!("{} is too large a number.", quoted(number))));
        };
        days += n * to_days;
        seconds += n * to_seconds;
        short_m |= unit == "m";
        parts += 1;
        rest = next.trim_start();
    }
    if parts == 0 {
        return None;
    }
    if short_m {
        notes.push("\"m\" was read as minutes, not months.".to_string());
    }
    Some(Ok((days, seconds)))
}

struct Found {
    start: usize,
    end: usize,
    time: Time,
    /// With am or pm, or noon.
    half: bool,
    seconds: bool,
}

/// The first time of day in the text, as `14:00`, `14:00:30.5`, `2 pm`, `2:30 p.m.` or `noon`.
fn find_time(text: &str, notes: &mut Vec<String>) -> Result<Option<Found>, String> {
    if let Some(start) = text.find("noon").filter(|_| !text.contains("afternoon")) {
        return Ok(Some(Found { start, end: start + 4, time: Time::constant(12, 0, 0, 0), half: true, seconds: false }));
    }
    if text.contains("midnight") {
        return Err("midnight can mean the start or the end of the day. Write 00:00 with the date of the day that starts.".to_string());
    }
    let mut at = 0;
    while let Some(skip) = text.get(at..).and_then(|t| t.find(|c: char| c.is_ascii_digit())) {
        let start = at + skip;
        let (hour, after) = digits(text.get(start..).unwrap_or(""));
        at = start + hour.len();
        let before = text.get(..start).unwrap_or("");
        // The hours of an offset, as in "utc+02:00 14:00" or "gmt-5 8 pm".
        let offset = before.ends_with('+') || before.strip_suffix('-').is_some_and(|b| !b.ends_with(|c: char| c.is_ascii_digit()));
        if hour.len() > 2 || offset {
            // Skip its minutes too, or "+05:30 am" would be a time.
            let minutes = after.strip_prefix(':').map_or(0, |a| 1 + digits(a).0.len());
            at += if offset { minutes } else { 0 };
            continue;
        }
        let two = |s: &'_ str| -> Option<(i64, usize)> {
            let (d, _) = digits(s.strip_prefix(':')?);
            (d.len() == 2).then(|| (d.parse().unwrap_or(99), 3))
        };
        let (mut minute, mut second, mut end, mut fraction) = (None, None, at, "");
        if let Some((m, len)) = two(after) {
            minute = Some(m);
            end += len;
            if let Some((s, len)) = two(text.get(end..).unwrap_or("")) {
                second = Some(s);
                end += len;
                let tail = text.get(end..).unwrap_or("");
                fraction = tail.strip_prefix(['.', ',']).map_or("", |f| digits(f).0);
                end += if fraction.is_empty() { 0 } else { 1 + fraction.len() };
            }
        }
        // 14:5 and 14:00:5
        if let (true, Some(rest)) = (second.is_none(), text.get(end..).and_then(|t| t.strip_prefix(':'))) {
            let (wrong, _) = digits(rest);
            if !wrong.is_empty() {
                let (unit, clock) = if minute.is_none() { ("minutes", hour) } else { ("seconds", text.get(start..end).unwrap_or("")) };
                let example = if wrong.len() == 1 { format!("0{wrong}") } else { "05".to_string() };
                return Err(format!("the {unit} in {} need two digits, as in {clock}:{example}.", quoted(&format!("{clock}:{wrong}"))));
            }
        }
        let tail = text.get(end..).unwrap_or("");
        let spaces = tail.len() - tail.trim_start().len();
        let half = ["a.m.", "p.m.", "am", "pm"].into_iter().find(|h| {
            tail.trim_start().strip_prefix(h).is_some_and(|a| !a.starts_with(|c: char| c.is_alphanumeric()))
        });
        if minute.is_none() && half.is_none() {
            continue;
        }
        end += half.map_or(0, |h| spaces + h.len());
        let written = text.get(start..end).unwrap_or("");
        let h: i64 = hour.parse().unwrap_or(99);
        let (m, s) = (minute.unwrap_or(0), second.unwrap_or(0));
        if h == 24 && half.is_none() {
            return Err("write 24:00 as 00:00 with the date of the next day.".to_string());
        }
        if s == 60 && m < 60 {
            return Err("Unix time has no leap seconds, so there is no second 60. Use :59, or :00 of the next minute.".to_string());
        }
        if h > 23 || m > 59 || s > 59 {
            return Err(format!("{} is not a time of day. Hours go to 23, minutes and seconds to 59.", quoted(written)));
        }
        let h24 = match half {
            Some(_) if !(1..=12).contains(&h) => {
                return Err(format!("{} mixes a 24-hour time with AM or PM. Write 14:00 or 2:00 PM.", quoted(written)));
            }
            Some(half) => h % 12 + if half.starts_with('p') { 12 } else { 0 },
            None => h,
        };
        if half.is_some() && h == 12 {
            let meaning = if h24 == 0 { "the start of the day, just after midnight" } else { "just after noon" };
            notes.push(format!("{} was read as {h24:02}:{m:02}, {meaning}.", written.to_uppercase()));
        }
        if half.is_none() && hour.len() == 1 && h > 0 {
            notes.push(format!("{written} was read as {h24:02}:{m:02} in the morning. For the evening, add PM or write {:02}:{m:02}.", h + 12));
        }
        if fraction.bytes().any(|b| b != b'0') {
            notes.push("Discord codes have whole seconds, so the fraction of a second was dropped.".to_string());
        }
        let time = jiff::civil::time(h24 as i8, m as i8, s as i8, 0);
        return Ok(Some(Found { start, end, time, half: half.is_some(), seconds: second.is_some() }));
    }
    Ok(None)
}

/// 20270310T140000Z, the form of calendar files, as 2027-03-10t14:00:00z.
fn expand_compact(text: &str) -> Option<String> {
    let (date, rest) = text.split_once('t')?;
    let (time, zone) = digits(rest);
    if date.len() != 8 || !is_digits(date) || !matches!(time.len(), 4 | 6) {
        return None;
    }
    let seconds = time.get(4..).filter(|s| !s.is_empty()).map_or(String::new(), |s| format!(":{s}"));
    Some(format!("{}-{}-{}t{}:{}{seconds}{zone}", date.get(..4)?, date.get(4..6)?, date.get(6..)?, time.get(..2)?, time.get(2..4)?))
}

#[derive(Default)]
struct DateParts {
    date: Option<Date>,
    year: Option<i64>,
    month: Option<i64>,
    day: Option<i64>,
    weekday: Option<Weekday>,
}

fn unreadable(word: &str) -> String {
    format!(
        "cannot read {}. Write the date and time like 2027-03-10 14:00, 10 March 2027 2:00 PM or tomorrow 14:00, or a time from now like in 2 hours.",
        quoted(word)
    )
}

/// `2027-3-10`, `10/3/2027`: None if it is not three numbers.
fn numeric_date(token: &str, notes: &mut Vec<String>) -> Option<Result<Date, String>> {
    let separator = token.chars().find(|c| matches!(c, '-' | '/' | '.'))?;
    let parts: Vec<&str> = token.split(separator).collect();
    let [a, b, c] = parts.as_slice() else { return None };
    if ![a, b, c].iter().all(|p| is_digits(p) && p.len() <= 4) {
        return None;
    }
    let n = |s: &str| s.parse::<i64>().unwrap_or(0);
    if a.len() == 4 && b.len() <= 2 && c.len() <= 2 {
        return Some(make_date(n(a), n(b), n(c)));
    }
    if a.len() > 2 || b.len() > 2 {
        return None;
    }
    if c.len() != 4 {
        return Some(Err(format!("the date {} needs a year with four digits. Write it as year-month-day, such as 2027-03-10.", quoted(token))));
    }
    Some(match (make_date(n(c), n(a), n(b)), make_date(n(c), n(b), n(a))) {
        (Ok(x), Ok(y)) if x != y => Err(format!("{} could be {x} (month first) or {y} (day first). Write the date in one of these forms.", quoted(token))),
        (Ok(date), Ok(_)) => Ok(date),
        (Ok(date), Err(_)) | (Err(_), Ok(date)) => {
            notes.push(format!("{token} was read as {date}, the only possible order."));
            Ok(date)
        }
        (Err(e), Err(_)) if !(MIN_YEAR..=MAX_YEAR).contains(&n(c)) => Err(e),
        _ => Err(format!("{} is not a date in either order. Write it as year-month-day, such as 2027-03-10.", quoted(token))),
    })
}

enum EndTime {
    No,
    Possible,
    /// With the offset that it would otherwise be.
    Likely(i32),
}

/// Whether the text after a time, such as -11:00, could be the end of a range and not a UTC offset.
fn end_time(start: &Found, text: &str) -> EndTime {
    let Some(Ok(offset)) = read_offset(text) else { return EndTime::No };
    // Only computers write the seconds and then an offset.
    if start.seconds || !text.starts_with('-') {
        return EndTime::No;
    }
    let (from, to) = (i32::from(start.time.hour()) * 3600 + i32::from(start.time.minute()) * 60, -offset);
    // 9:00-5:00 and 2pm-4: offsets have two digits for the hour, and the end can be in the afternoon.
    let one_digit = matches!(text.trim_start_matches('-').split(':').next(), Some(h) if h.len() == 1);
    if to > from || one_digit && (start.half || from < 13 * 3600) {
        EndTime::Likely(offset)
    } else if start.half && to + 12 * 3600 > from && to < 12 * 3600 && from >= 12 * 3600 {
        // 2:00 pm-04:00
        EndTime::Possible
    } else {
        EndTime::No
    }
}

/// `15:00`, `-4pm` or `2027-03-11t15:00`, and not an offset or a part of a time.
fn has_time(token: &str) -> bool {
    let token = token.trim_start_matches('-');
    if token.starts_with(['+', ':']) || token.starts_with("utc") || token.starts_with("gmt") {
        return false;
    }
    let hour = |t: &str| t.ends_with(|c: char| c.is_ascii_digit());
    let colon = token.split_once(':').is_some_and(|(h, m)| hour(h) && digits(m).0.len() == 2);
    colon || ["am", "pm", "a.m.", "p.m."].iter().any(|half| token.strip_suffix(half).is_some_and(hour))
}

fn date_and_time(text: &str, today: Today, notes: &mut Vec<String>) -> Result<Moment, String> {
    let expanded = expand_compact(text);
    let mut text = expanded.as_deref().unwrap_or(text);
    // "gmt+0100 (central european standard time)", as JavaScript prints dates.
    if let Some((before, _)) = text.strip_suffix(')').and_then(|t| t.split_once(" (")).filter(|(b, _)| b.contains("gmt")) {
        text = before;
    }
    let found = find_time(text, notes)?;
    let (mut before, after) = match &found {
        Some(f) => (text.get(..f.start).unwrap_or(""), text.get(f.end..).unwrap_or("")),
        None => (text, ""),
    };
    let iso = before.strip_suffix('t').filter(|b| b.ends_with(|c: char| c.is_ascii_digit()));
    before = iso.unwrap_or(before);
    let end = after.split([' ', ',']).find(|t| !t.is_empty()).unwrap_or("");
    if let Some(f) = found.as_ref().filter(|_| iso.is_none()) {
        let start = text.get(f.start..f.end).unwrap_or("");
        match end_time(f, end) {
            EndTime::Likely(offset) => {
                return Err(format!(
                    "{} could be a start and an end, or a time with a UTC offset. For a start and an end, make one code for each. For the offset write {start} UTC{} after the date.",
                    quoted(&format!("{start}{end}")), offset_text(offset)
                ));
            }
            EndTime::Possible => notes.push(format!("{end} was read as a UTC offset, not as an end time.")),
            EndTime::No => {}
        }
    }

    let mut parts = DateParts::default();
    let mut zone: Option<Zone> = None;
    let joined = format!("{before} {after}").replace(',', " ");
    let mut tokens: Vec<&str> = Vec::new();
    for token in joined.split_whitespace() {
        // 10-mar-2027
        if token.contains('-') && token.split('-').any(|p| month_number(p).is_some()) {
            tokens.extend(token.split('-'));
        } else {
            tokens.push(token);
        }
    }
    // "tomorrow" is a date only when the zone is known, which can come after it.
    let mut relative: Option<(&str, i64)> = None;
    let twice = || "there is more than one date. Enter one moment at a time.".to_string();
    let mut i = 0;
    while let Some(&token) = tokens.get(i) {
        i += 1;
        let number = token.strip_suffix("st").or(token.strip_suffix("nd")).or(token.strip_suffix("rd")).or(token.strip_suffix("th"));
        let number = number.unwrap_or(token);
        if matches!(token, "at" | "on" | "the" | "of") {
            continue;
        }
        let shift = match token {
            "today" | "tonight" => Some(0),
            "tomorrow" => Some(1),
            "yesterday" => Some(-1),
            _ => None,
        };
        if token == "tonight" && found.is_none() {
            return Err("tonight needs a time. Write it like tonight 8pm or tonight 20:00.".to_string());
        }
        if token == "tonight" && found.as_ref().is_some_and(|f| f.time.hour() < 12) {
            return Err("that time tonight could be in the evening or after midnight. Write today or tomorrow, and PM or a 24-hour time.".to_string());
        }
        if let Some(days) = shift {
            if relative.replace((token, days)).is_some() {
                return Err(twice());
            }
        } else if let Some(month) = month_number(token) {
            if parts.month.replace(month).is_some() {
                return Err(twice());
            }
        } else if let Some((_, weekday)) = WEEKDAYS.iter().find(|(name, _)| is_name(token, name)) {
            if parts.weekday.replace(*weekday).is_some() {
                return Err(twice());
            }
        } else if is_digits(number) && number.len() <= 2 {
            if parts.day.replace(number.parse().unwrap_or(0)).is_some() {
                return Err("the date needs a year with four digits, and only one day. Write it like 10 March 2027 or 2027-03-10.".to_string());
            }
        } else if is_digits(token) && token.len() == 4 {
            if parts.year.replace(token.parse().unwrap_or(0)).is_some() {
                return Err(format!("cannot tell which number is the year. If {} is a time, write it with a colon, such as 14:00.", quoted(token)));
            }
        } else if let Some(date) = numeric_date(token, notes) {
            if parts.date.replace(date?).is_some() {
                return Err(twice());
            }
        } else if token.len() == 8 && compact_date(token).is_some() {
            if parts.date.replace(compact_date(token).ok_or_else(twice)?).is_some() {
                return Err(twice());
            }
        } else if matches!(token, "next" | "this" | "last" | "coming") {
            // Dealt with below if a day of the week follows.
            if !tokens.get(i).is_some_and(|t| WEEKDAYS.iter().any(|(name, _)| is_name(t, name))) {
                return Err(unreadable(token));
            }
        } else {
            let mut name = token.to_string();
            // "utc +2"
            if matches!(token, "utc" | "gmt") {
                if let Some(next) = tokens.get(i).filter(|t| read_offset(t).is_some()) {
                    name.push_str(next);
                    i += 1;
                }
            }
            let Some(read) = read_zone(&name) else {
                let offset = name.trim_start_matches("utc").trim_start_matches("gmt").strip_prefix(['+', '-']);
                // 14:00 - 15:00, 14:00 to 15:00
                let range = matches!(token, "-" | "to" | "until" | "till") && tokens.get(i).is_some_and(|t| has_time(t));
                return Err(if found.is_some() && (range || has_time(token)) {
                    "there is more than one time. Enter one moment at a time: a start and an end each need their own code.".to_string()
                } else if offset.is_some_and(|o| o.starts_with(|c: char| c.is_ascii_digit())) {
                    format!("{} is not a UTC offset. Write it like +05:30 or UTC-5.", quoted(&name))
                } else if token.contains('/') && token.starts_with(|c: char| c.is_alphabetic()) {
                    unknown_zone(token)
                } else {
                    unreadable(token)
                });
            };
            if zone.replace(read?).is_some() {
                return Err("there is more than one time zone. Keep only one.".to_string());
            }
        }
    }

    let today_there = today(zone.as_ref());
    if let Some((word, days)) = relative {
        let date = today_there.checked_add(jiff::Span::new().days(days)).map_err(|e| e.to_string())?;
        if parts.date.replace(date).is_some() {
            return Err(twice());
        }
        if let Some(z) = zone.as_ref().filter(|_| today_there != today(None)) {
            notes.push(format!("In {} it is {today_there} now, so \"{word}\" was read as {date}.", z.name));
        }
    }

    let date = match parts {
        DateParts { date: Some(date), day: Some(h @ 0..=23), month: None, year: None, .. } if found.is_none() => {
            let evening = if (1..=11).contains(&h) { format!(" or {:02}:00", h + 12) } else { String::new() };
            return Err(format!("the time {h} is not complete. Write {date} {h:02}:00{evening}."));
        }
        DateParts { date: Some(_), year: Some(_), .. } | DateParts { date: Some(_), month: Some(_), .. } | DateParts { date: Some(_), day: Some(_), .. } => {
            return Err(unreadable(text));
        }
        DateParts { date: Some(date), .. } => date,
        DateParts { year: Some(y), month: Some(m), day: Some(d), .. } => make_date(y, m, d)?,
        DateParts { year: None, month: Some(_), day: Some(_), .. } => {
            return Err(format!("the date {} has no year. Add it, such as 10 March 2027.", quoted(text)));
        }
        DateParts { year: Some(_), month: Some(_), day: None, .. } => {
            return Err(format!("the date {} has no day of the month. Add it, such as 10 March 2027.", quoted(text)));
        }
        DateParts { year: None, month: None, day: None, weekday: Some(day), .. } => {
            let next = today_there.nth_weekday(1, day).map_err(|e| e.to_string())?;
            let later = next.checked_add(jiff::Span::new().days(7)).map_err(|e| e.to_string())?;
            return Err(format!("{} could be {next} or {later}. Write the date.", quoted(text)));
        }
        DateParts { year: None, month: None, day: None, .. } if found.is_some() => {
            return Err(format!("there is a time but no date. Write today, tomorrow or a date before it, such as {today_there} 14:00."));
        }
        _ => return Err(unreadable(text)),
    };
    make_date(i64::from(date.year()), i64::from(date.month()), i64::from(date.day()))?;
    if let Some(weekday) = parts.weekday.filter(|w| *w != date.weekday()) {
        return Err(format!("{date} is a {:?}, not a {weekday:?}. Correct the date or the day of the week.", date.weekday()));
    }
    if zone.is_some() && found.is_none() {
        return Err(format!("there is a time zone but no time of day. Add the time, such as {date} 14:00."));
    }
    let time = found.map_or_else(
        || {
            notes.push("No time of day was given, so 00:00 at the start of the day was used.".to_string());
            Time::midnight()
        },
        |f| f.time,
    );
    Ok(Moment::Clock { date, time, zone })
}
