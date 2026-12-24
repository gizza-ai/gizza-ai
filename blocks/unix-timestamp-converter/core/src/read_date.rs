//! Reads a date string into an exact instant.
//!
//! The shared `parse-datetime` core does the calendar parsing, but it works in
//! whole seconds and knows no zone after a space. This module takes the parts
//! it cannot carry (fraction, second 60, hour 24, zone, weekday) off the text
//! first, and explains the failure when nothing can be read.

use chrono::{DateTime, Datelike, NaiveDate, NaiveTime};

use crate::{frac_to_nanos, shorten};

const NANOS: i128 = 1_000_000_000;

const MONTHS: [&str; 12] = [
    "january", "february", "march", "april", "may", "june", "july", "august",
    "september", "october", "november", "december",
];

const EXAMPLES: &str = "use a form such as 2023-11-14, 2023-11-14 22:13:20, \
2023-11-14T22:13:20Z, 14 Nov 2023 or November 14, 2023";

/// An instant read from a date string.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Instant {
    /// Nanoseconds since the Unix epoch.
    pub nanos: i128,
    /// The UTC offset written in the text, in seconds.
    pub offset: Option<i32>,
}

pub(crate) fn read(value: &str) -> Result<Instant, String> {
    // Any whitespace counts as a space: browsers put U+202F before AM/PM.
    let text = value.split_whitespace().collect::<Vec<_>>().join(" ");

    // chrono keeps a leap second as extra nanoseconds, so this adds up right.
    if let Ok(dt) = DateTime::parse_from_rfc2822(&text) {
        return Ok(Instant {
            nanos: dt.timestamp() as i128 * NANOS + dt.timestamp_subsec_nanos() as i128,
            offset: Some(dt.offset().local_minus_utc()),
        });
    }
    if !text.is_ascii() {
        return Err(unreadable(value));
    }
    if let Some(hint) = number_hint(&text).or_else(|| relative_hint(&text)) {
        return Err(hint);
    }

    let (weekday, rest) = take_weekday(&text);
    if let Some(named) = weekday {
        if let Ok(dt) = DateTime::parse_from_rfc2822(rest) {
            check_weekday(named, dt.naive_local().date())?;
        }
    }

    let mut date = month_and_year(rest).unwrap_or_else(|| rest.to_string());
    date = expand_basic(&date).unwrap_or(date);
    date = spaces_in_month_name_date(&date).unwrap_or(date);
    date = year_before_clock(&date).unwrap_or(date);
    let (mut date, zone) = take_zone(date);
    let extra_nanos = take_clock_extras(&mut date);

    // The shared parser wraps numbers that overflow; no real field is this long.
    if digit_runs(&date).any(|run| run.len() > 9) {
        return Err(unreadable(value));
    }
    let parsed = gizza_ai_parse_datetime_core::parse(&date)
        .map_err(|_| explain(&date).unwrap_or_else(|| unreadable(value)))?;
    if parsed.kind == "time" {
        return Err(format!(
            "'{}' is a time of day with no date, so it has no Unix timestamp — include a date",
            shorten(value)
        ));
    }
    let (Some(year), Some(month), Some(day)) = (parsed.year, parsed.month, parsed.day) else {
        return Err(unreadable(value));
    };
    if !year_was_written(&date, year) {
        return Err(format!(
            "the year in '{}' is unclear — write it with four digits, e.g. 2023-11-14",
            shorten(value)
        ));
    }
    let day = NaiveDate::from_ymd_opt(year, month, day).ok_or_else(|| unreadable(value))?;
    if let Some(named) = weekday {
        check_weekday(named, day)?;
    }
    let time = NaiveTime::from_hms_opt(
        parsed.hour.unwrap_or(0),
        parsed.minute.unwrap_or(0),
        parsed.second.unwrap_or(0),
    )
    .ok_or_else(|| unreadable(value))?;

    // A clock with an offset is shifted to UTC; one without is taken as UTC.
    let offset = parsed.utc_offset_seconds.or(zone);
    let seconds = day.and_time(time).and_utc().timestamp() - i64::from(offset.unwrap_or(0));
    Ok(Instant {
        nanos: seconds as i128 * NANOS + extra_nanos,
        offset,
    })
}

fn unreadable(value: &str) -> String {
    format!("could not read '{}' as a date — {EXAMPLES}", shorten(value))
}

// ---- rewriting the text ----

/// Month number of a full or three-letter English name (also `Sept`, `Nov.`).
fn month_number(word: &str) -> Option<u32> {
    let w = word.trim_end_matches('.').to_ascii_lowercase();
    let i = MONTHS
        .iter()
        .position(|m| w == *m || w == m[..3] || (w == "sept" && *m == "september"))?;
    Some(i as u32 + 1)
}

/// Splits off a leading weekday name, returned as days from Monday.
fn take_weekday(s: &str) -> (Option<usize>, &str) {
    let end = s
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(s.len());
    let word = s[..end].to_ascii_lowercase();
    let found = crate::WEEKDAYS.iter().position(|d| {
        let d = d.to_ascii_lowercase();
        word == d
            || word == d[..3]
            || matches!(
                (word.as_str(), d.as_str()),
                ("tues", "tuesday") | ("thur" | "thurs", "thursday")
            )
    });
    match found {
        Some(_) => (found, s[end..].trim_start_matches(['.', ',', ' '])),
        None => (None, s),
    }
}

fn check_weekday(named: usize, date: NaiveDate) -> Result<(), String> {
    let actual = date.weekday().num_days_from_monday() as usize;
    if actual == named {
        return Ok(());
    }
    Err(format!(
        "{} is a {}, not a {} — correct the weekday or leave it out",
        date.format("%Y-%m-%d"),
        crate::WEEKDAYS[actual],
        crate::WEEKDAYS[named]
    ))
}

/// `November 2023` means the first of that month.
fn month_and_year(s: &str) -> Option<String> {
    let (month, year) = s.split_once(' ')?;
    month_number(month.trim_end_matches(','))?;
    is_digits(year, 4).then(|| format!("{} 1 {year}", month.trim_end_matches(',')))
}

/// ISO 8601 basic format, `20231114` or `20231114T221320Z`, to the extended one.
fn expand_basic(s: &str) -> Option<String> {
    let date = s.get(..8).filter(|d| is_digits(d, 8))?;
    let date = format!("{}-{}-{}", &date[..4], &date[4..6], &date[6..]);
    let rest = &s[8..];
    if rest.is_empty() {
        return Some(date);
    }
    let time = rest.strip_prefix(['T', 't'])?;
    let digits = time.bytes().take_while(u8::is_ascii_digit).count();
    let clock = match digits {
        4 => format!("{}:{}", &time[..2], &time[2..4]),
        6 => format!("{}:{}:{}", &time[..2], &time[2..4], &time[4..6]),
        _ => return None,
    };
    Some(format!("{date}T{clock}{}", &time[digits..]))
}

/// `14-Nov-2023` to `14 Nov 2023`.
fn spaces_in_month_name_date(s: &str) -> Option<String> {
    let first = s.split(' ').next()?;
    let mut parts = first.split('-');
    let (day, month, year) = (parts.next()?, parts.next()?, parts.next()?);
    month_number(month)?;
    if parts.next().is_some() || !all_digits(day) || !all_digits(year) {
        return None;
    }
    Some(format!("{day} {month} {year}{}", &s[first.len()..]))
}

/// `Nov 14 22:13:20 UTC 2023` (Unix `date`, asctime) to `Nov 14 2023 22:13:20 UTC`.
fn year_before_clock(s: &str) -> Option<String> {
    let words: Vec<&str> = s.split(' ').collect();
    let [month, day, clock @ .., year] = words.as_slice() else {
        return None;
    };
    month_number(month)?;
    if !clock.first()?.contains(':') || !is_digits(year, 4) {
        return None;
    }
    Some(format!("{month} {day} {year} {}", clock.join(" ")))
}

/// Splits a zone written after a space (`UTC`, `EST`, `+0200`) off a clock time.
fn take_zone(s: String) -> (String, Option<i32>) {
    if let Some((rest, last)) = s.rsplit_once(' ') {
        if rest.contains(':') {
            if let Some(offset) = zone_offset(last) {
                return (rest.to_string(), Some(offset));
            }
        }
    }
    (s, None)
}

/// Seconds east of UTC, for the zone names RFC 2822 defines and `±hh[[:]mm]`.
fn zone_offset(zone: &str) -> Option<i32> {
    let hours = match zone.to_ascii_uppercase().as_str() {
        "Z" | "UTC" | "UT" | "GMT" => 0,
        "EDT" => -4,
        "EST" | "CDT" => -5,
        "CST" | "MDT" => -6,
        "MST" | "PDT" => -7,
        "PST" => -8,
        _ => {
            let sign = match zone.as_bytes().first()? {
                b'+' => 1,
                b'-' => -1,
                _ => return None,
            };
            let digits = zone[1..].replacen(':', "", 1);
            let colon_ok = !zone.contains(':') || zone.as_bytes().get(3) == Some(&b':');
            if !colon_ok || !(is_digits(&digits, 4) || is_digits(&zone[1..], 2)) {
                return None;
            }
            let h: i32 = digits[..2].parse().ok()?;
            let m: i32 = digits.get(2..4).map_or(Some(0), |m| m.parse().ok())?;
            return (h < 24 && m < 60).then_some(sign * (h * 3600 + m * 60));
        }
    };
    Some(hours * 3600)
}

/// Position of the first `hh:mm` in the text.
fn clock_start(s: &str) -> Option<usize> {
    let colon = s.find(':')?;
    let digits = s.as_bytes()[..colon]
        .iter()
        .rev()
        .take_while(|b| b.is_ascii_digit())
        .count();
    (digits == 1 || digits == 2).then_some(colon - digits)
}

/// Takes what the shared parser cannot carry out of the clock time and returns
/// it in nanoseconds: the fraction of a second, second 60 and hour 24.
fn take_clock_extras(s: &mut String) -> i128 {
    let Some(start) = clock_start(s) else {
        return 0;
    };
    let mut extra = 0;
    let len = s[start..]
        .find(|c: char| !c.is_ascii_digit() && c != ':')
        .unwrap_or(s.len() - start);
    let end = start + len;
    let clock = s[start..end].to_string();
    let fields: Vec<&str> = clock.split(':').collect();

    if fields.len() == 3 && is_digits(fields[2], 2) {
        let fraction = s[end..].strip_prefix(['.', ',']).unwrap_or("");
        let digits = fraction.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 {
            extra += frac_to_nanos(&fraction[..digits], NANOS);
            s.replace_range(end..end + 1 + digits, "");
        }
        // POSIX time counts 23:59:60 as the following second.
        if fields[2] == "60" {
            s.replace_range(end - 2..end, "59");
            extra += NANOS;
        }
    }
    // ISO 8601 writes the end of a day as 24:00:00.
    let after = s[end..].trim_start().to_ascii_lowercase();
    if extra == 0
        && matches!(clock.as_str(), "24:00" | "24:00:00")
        && !after.starts_with(['a', 'p'])
    {
        s.replace_range(start..start + 2, "00");
        extra = 86_400 * NANOS;
    }
    extra
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_digits(s: &str, len: usize) -> bool {
    s.len() == len && all_digits(s)
}

fn digit_runs(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|run| !run.is_empty())
}

/// Does the text really contain this year, in full or as its last two digits?
/// The shared parser reads `03-04-23` as the year 3 and `1/2/-5` as 1995.
fn year_was_written(s: &str, year: i32) -> bool {
    digit_runs(s).any(|run| {
        let n: i64 = run.parse().unwrap_or(-1);
        if run.len() > 2 {
            n == i64::from(year.abs())
        } else {
            (1970..2070).contains(&year) && n == i64::from(year % 100)
        }
    })
}

// ---- explaining failures ----

/// Advice for text that is a number the tool does not take as written.
pub(crate) fn number_hint(s: &str) -> Option<String> {
    let body = s.strip_prefix(['+', '-']).unwrap_or(s);
    if crate::is_numeric_token(s) && expand_basic(s).is_none() {
        return Some(format!(
            "'{}' is a number, not a date — set mode to to-date (or auto) to convert a timestamp",
            shorten(s)
        ));
    }
    for separator in [',', '_', ' ', '\'', '.'] {
        let mut groups = body.split(separator);
        let first = groups.next().unwrap_or("");
        let rest: Vec<&str> = groups.collect();
        if all_digits(first)
            && first.len() <= 3
            && (rest.len() > 1 || (rest.len() == 1 && separator != '.'))
            && rest.iter().all(|g| is_digits(g, 3))
        {
            return Some(format!(
                "'{}' has digit separators — write the timestamp as plain digits: {}",
                shorten(s),
                shorten(&s.replace(separator, ""))
            ));
        }
    }
    if let Some((mantissa, exponent)) = body.split_once(['e', 'E']) {
        let exponent = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        if all_digits(&mantissa.replacen('.', "", 1)) && all_digits(exponent) {
            return Some(format!(
                "'{}' is in scientific notation — write the timestamp as plain digits, e.g. 1700000000",
                shorten(s)
            ));
        }
    }
    None
}

fn relative_hint(s: &str) -> Option<String> {
    let word = s.to_ascii_lowercase();
    matches!(word.as_str(), "now" | "today" | "tomorrow" | "yesterday").then(|| {
        format!("'{word}' is not supported because this tool does not read the clock — {EXAMPLES}")
    })
}

/// Names the part of a recognisable date or time that is out of range.
fn explain(s: &str) -> Option<String> {
    let clock = clock_start(s);
    let date = s[..clock.unwrap_or(s.len())].trim_end_matches([' ', 'T', 't']);
    let (year, month, day) = date_fields(date)?;
    if !(1..=12).contains(&month) {
        return Some(format!(
            "'{date}' is not a real date: there is no month {month}"
        ));
    }
    if NaiveDate::from_ymd_opt(year, month, day).is_none() {
        let last = (28..=31)
            .rev()
            .find(|d| NaiveDate::from_ymd_opt(year, month, *d).is_some())?;
        return Some(format!(
            "'{date}' is not a real date: {} {year} has {last} days",
            crate::MONTHS[month as usize - 1]
        ));
    }
    clock.map(|start| {
        format!(
            "the time '{}' is not valid — use hh:mm or hh:mm:ss, optionally with AM/PM and a zone (Z, +02:00 or EST)",
            shorten(&s[start..])
        )
    })
}

/// Year, month and day as written, in the order the shared parser reads them.
fn date_fields(date: &str) -> Option<(i32, u32, u32)> {
    let number = |s: &str| all_digits(s).then(|| s.parse::<u32>().ok()).flatten();
    let long_year = |s: &str| (s.len() > 2).then(|| number(s)).flatten();
    let spaced = date.replace(',', " ");
    let words: Vec<&str> = spaced.split_whitespace().collect();
    if let [a, b, c] = words[..] {
        let day = |s: &str| number(s.trim_end_matches(|c: char| c.is_ascii_alphabetic()));
        let year = long_year(c)? as i32;
        return match (month_number(a), month_number(b)) {
            (Some(month), _) => Some((year, month, day(b)?)),
            (None, Some(month)) => Some((year, month, day(a)?)),
            _ => None,
        };
    }
    let separator = ['/', '.', '-'].into_iter().find(|c| date.contains(*c))?;
    let fields: Vec<&str> = date.split(separator).collect();
    let [a, b, c] = fields[..] else {
        return None;
    };
    if a.len() == 4 {
        return Some((number(a)? as i32, number(b)?, number(c)?));
    }
    let (first, second, year) = (number(a)?, number(b)?, long_year(c)? as i32);
    Some(if separator == '.' || (first > 12 && second <= 12) {
        (year, second, first)
    } else {
        (year, first, second)
    })
}
