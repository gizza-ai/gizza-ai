//! Reading dates, times and time zones as people and agents write them. Anything with two
//! plausible meanings is an error that says what to write instead.
use jiff::{civil, tz};

pub const MIN_YEAR: i16 = 1970;
pub const MAX_YEAR: i16 = 2099;
const MAX_CHARS: usize = 100;
const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];

/// One date-time field as written.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Written {
    pub date: Option<civil::Date>,
    pub time: Option<civil::Time>,
    /// Seconds east of UTC, if the text has an offset.
    pub offset: Option<i32>,
    /// `2:30` without am/pm or a leading zero: read as early morning, worth a note.
    pub bare_hour: bool,
}

pub enum Zone {
    Named { name: &'static str, tz: tz::TimeZone },
    /// Seconds east of UTC.
    Fixed(i32),
    /// The same clock time for everyone.
    Floating,
}

/// Leading ASCII digits and the rest.
fn digits(s: &str) -> (&str, &str) {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    s.split_at(end)
}

/// All-digit text of at most 8 characters; an empty one is 0.
fn number(s: &str) -> i32 {
    s.bytes().fold(0, |n, b| n * 10 + i32::from(b - b'0'))
}

pub fn quoted(s: &str) -> String {
    let short: String = s.chars().take(40).collect();
    if short.len() < s.len() { format!("\"{short}…\"") } else { format!("\"{short}\"") }
}

fn make_date(field: &str, year: i32, month: i32, day: i32) -> Result<civil::Date, String> {
    if !(i32::from(MIN_YEAR)..=i32::from(MAX_YEAR)).contains(&year) {
        return Err(format!("{field}: the year is {year}. Use a year from {MIN_YEAR} to {MAX_YEAR}."));
    }
    let Some(name) = usize::try_from(month - 1).ok().and_then(|m| MONTHS.get(m)) else {
        return Err(format!("{field}: there is no month {month}. Write the date as year-month-day, such as 2027-03-10."));
    };
    let first = civil::date(year as i16, month as i8, 1);
    let days = i32::from(first.days_in_month());
    if !(1..=days).contains(&day) {
        return Err(format!("{field}: {name} {year} has {days} days, so there is no day {day}."));
    }
    Ok(civil::date(year as i16, month as i8, day as i8))
}

/// `03/04/2027` and the like: name both readings instead of picking one.
fn year_last(field: &str, text: &str) -> Option<String> {
    let mut parts = text.split(['/', '-', '.']);
    let (a, b, c) = (parts.next()?.trim(), parts.next()?.trim(), parts.next()?.trim());
    let (year, _) = digits(c);
    let short = |s: &str| matches!(s.len(), 1 | 2) && s.bytes().all(|b| b.is_ascii_digit());
    if !short(a) || !short(b) || !matches!(year.len(), 2 | 4) {
        return None;
    }
    let (a, b) = (number(a), number(b));
    if year.len() == 2 {
        return Some(format!("{field}: the date {} has a two-digit year and could be read in several ways. Write it as year-month-day, such as 2027-03-10.", quoted(text)));
    }
    let y = number(year);
    let readings: Vec<String> = [(b, a), (a, b)]
        .iter()
        .filter(|(m, d)| make_date(field, y, *m, *d).is_ok())
        .map(|(m, d)| format!("{y}-{m:02}-{d:02}"))
        .collect();
    Some(match readings.as_slice() {
        [x, z] if x != z => format!("{field}: {} could be {x} or {z}. Write the date in one of these forms.", quoted(text)),
        [x, ..] => format!("{field}: write the date as {x}, with the year first."),
        [] => format!("{field}: {} is not a date. Write it as year-month-day, such as 2027-03-10.", quoted(text)),
    })
}

/// The date at the start of `s`, if there is one, and the rest.
fn leading_date<'a>(field: &str, s: &'a str) -> Result<Option<(civil::Date, &'a str)>, String> {
    let (year, rest) = digits(s);
    if year.len() == 8 {
        let (Some(y), Some(m), Some(d)) = (year.get(..4), year.get(4..6), year.get(6..)) else { return Ok(None) };
        return Ok(Some((make_date(field, number(y), number(m), number(d))?, rest)));
    }
    if matches!(year.len(), 10 | 13) && rest.is_empty() {
        return Err(format!("{field}: {} looks like a Unix timestamp. Write the date and time, such as 2027-03-10 14:00.", quoted(s)));
    }
    let Some(separator) = rest.chars().next().filter(|c| matches!(c, '-' | '/' | '.')) else { return Ok(None) };
    if year.len() != 4 {
        return year_last(field, s).map_or(Ok(None), Err);
    }
    let (month, rest) = digits(&rest[1..]);
    let Some(rest) = rest.strip_prefix(separator) else { return Ok(None) };
    let (day, rest) = digits(rest);
    if !matches!(month.len(), 1 | 2) || !matches!(day.len(), 1 | 2) {
        return Ok(None);
    }
    Ok(Some((make_date(field, number(year), number(month), number(day))?, rest)))
}

/// `±hh`, `±hhmm` or `±hh:mm`, in seconds.
fn offset(s: &str) -> Option<Result<i32, String>> {
    let (sign, rest) = match s.chars().next()? {
        '+' => (1, &s[1..]),
        '-' => (-1, &s[1..]),
        _ => return None,
    };
    let (h, rest) = digits(rest);
    let (h, m) = match (h.len(), rest) {
        (1 | 2, "") => (number(h), 0),
        (4, "") => (number(h) / 100, number(h) % 100),
        (1 | 2, _) => {
            let (m, end) = digits(rest.strip_prefix(':')?);
            if m.len() != 2 || !end.is_empty() {
                return None;
            }
            (number(h), number(m))
        }
        _ => return None,
    };
    let seconds = sign * (h * 3600 + m * 60);
    if m > 59 || !(-12 * 3600..=14 * 3600).contains(&seconds) {
        return Some(Err(format!("{} is not a UTC offset in use: they go from -12:00 to +14:00.", quoted(s))));
    }
    Some(Ok(seconds))
}

/// `Z`, `UTC`, `GMT`, `+02:00`, `UTC+2`, `GMT-0530`.
fn fixed_offset(s: &str) -> Option<Result<i32, String>> {
    let upper = s.trim().to_ascii_uppercase();
    if matches!(upper.as_str(), "Z" | "UTC" | "GMT" | "ETC/UTC" | "ETC/GMT") {
        return Some(Ok(0));
    }
    let rest = upper.strip_prefix("UTC").or_else(|| upper.strip_prefix("GMT")).unwrap_or(&upper);
    offset(rest.trim_start())
}

pub fn read(field: &str, text: &str) -> Result<Written, String> {
    let expected = || {
        let example = if field == "end" { "2027-03-10 15:30, or only a time such as 15:30" } else { "2027-03-10 14:00, or 2027-03-10 for an all-day event" };
        format!("{field}: cannot read {}. Write it as {example}.", quoted(text.trim()))
    };
    if text.chars().count() > MAX_CHARS {
        return Err(expected());
    }
    // No-break spaces and the real minus sign come with copied text.
    let clean: String = text.trim().chars().map(|c| match c {
        '\u{a0}' | '\u{202f}' | '\u{2009}' => ' ',
        '\u{2212}' => '-',
        c => c,
    }).collect();
    let (date, rest) = match leading_date(field, &clean)? {
        Some((date, rest)) => (Some(date), rest),
        None => (None, clean.as_str()),
    };
    let mut time_text = rest.trim_start();
    if date.is_some() {
        if time_text.is_empty() {
            return Ok(Written { date, time: None, offset: None, bare_hour: false });
        }
        // Something must separate the date and the time.
        time_text = match rest.strip_prefix(['T', 't', ',']) {
            Some(after) => after.trim_start(),
            None if rest.starts_with(' ') => time_text,
            None => return Err(expected()),
        };
    }

    let (hour, rest) = digits(time_text);
    let (h, m, s, rest, clock_form) = match hour.len() {
        1 | 2 => match rest.strip_prefix(':') {
            Some(after) => {
                let (minute, after) = digits(after);
                if minute.len() != 2 {
                    return Err(expected());
                }
                match after.strip_prefix(':') {
                    Some(after) => {
                        let (second, after) = digits(after);
                        if second.len() != 2 {
                            return Err(expected());
                        }
                        // Fractions of a second cannot be expressed in the links.
                        let after = after.strip_prefix('.').map_or(after, |f| digits(f).1);
                        (number(hour), number(minute), number(second), after, true)
                    }
                    None => (number(hour), number(minute), 0, after, true),
                }
            }
            None => (number(hour), 0, 0, rest, false),
        },
        4 | 6 if date.is_some() => {
            let n = if hour.len() == 4 { number(hour) * 100 } else { number(hour) };
            (n / 10000, n / 100 % 100, n % 100, rest, true)
        }
        _ => return Err(expected()),
    };
    let rest = rest.trim_start();
    let lower = rest.to_ascii_lowercase();
    let half = ["a.m.", "p.m.", "am", "pm"].into_iter().find(|p| {
        lower.strip_prefix(p).is_some_and(|after| !after.starts_with(|c: char| c.is_ascii_alphabetic()))
    });
    // The suffix is ASCII, so its length is also the byte length in `rest`.
    let zone = rest.get(half.map_or(0, str::len)..).unwrap_or("").trim();
    let h = match half {
        Some(half) => {
            if !(1..=12).contains(&h) {
                return Err(format!("{field}: {} mixes a 24-hour time with am or pm. Write 14:00 or 2:00 PM.", quoted(text.trim())));
            }
            h % 12 + if half.starts_with('p') { 12 } else { 0 }
        }
        None if !clock_form && !zone.is_empty() => return Err(expected()),
        None if !clock_form => {
            let afternoon = if (1..=11).contains(&h) { format!(" or {:02}:00", h + 12) } else { String::new() };
            return Err(format!("{field}: the time {h} is not complete. Write {h:02}:00{afternoon}."));
        }
        None => h,
    };
    if h == 24 {
        return Err(format!("{field}: write midnight as 00:00 of the next day instead of 24:00."));
    }
    if h > 23 || m > 59 || s > 59 {
        return Err(format!("{field}: {} is not a time of day. Hours go to 23, minutes and seconds to 59.", quoted(time_text)));
    }
    let offset = if zone.is_empty() {
        None
    } else {
        match fixed_offset(zone) {
            Some(offset) => Some(offset.map_err(|e| format!("{field}: {e}"))?),
            None if zone.starts_with(|c: char| c.is_ascii_alphabetic()) => {
                return Err(format!(
                    "{field}: cannot use {} after the time. Leave it out and set timezone to a name such as America/New_York, because abbreviations have several meanings.",
                    quoted(zone)
                ));
            }
            None => return Err(expected()),
        }
    };
    let bare_hour = half.is_none() && hour.len() == 1 && h > 0;
    Ok(Written { date, time: Some(civil::time(h as i8, m as i8, s as i8, 0)), offset, bare_hour })
}

/// IANA has entries for some abbreviations, but with a fixed offset or old rules that are not
/// what people mean, and `Etc/GMT+5` is UTC-5.
fn misleading(name: &str) -> Option<&'static str> {
    Some(match name.to_ascii_uppercase().as_str() {
        "EST" | "EDT" | "EST5EDT" | "ET" => "America/New_York",
        "CST" | "CDT" | "CST6CDT" | "CT" => "America/Chicago (or Asia/Shanghai for China)",
        "MST" | "MDT" | "MST7MDT" | "MT" => "America/Denver, or America/Phoenix for Arizona",
        "PST" | "PDT" | "PST8PDT" | "PT" => "America/Los_Angeles",
        "HST" => "Pacific/Honolulu",
        "CET" | "CEST" | "MET" | "MEZ" | "MESZ" => "Europe/Berlin or Europe/Paris",
        "EET" | "EEST" => "Europe/Helsinki or Europe/Athens",
        "WET" | "WEST" => "Europe/Lisbon",
        "BST" => "Europe/London",
        "IST" => "Asia/Kolkata, Europe/Dublin or Asia/Jerusalem",
        "AEST" | "AEDT" => "Australia/Sydney or Australia/Brisbane",
        "JST" => "Asia/Tokyo",
        _ => return None,
    })
}

pub fn zone(text: &str) -> Result<Option<Zone>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if text.eq_ignore_ascii_case("floating") {
        return Ok(Some(Zone::Floating));
    }
    if let Some(offset) = fixed_offset(text) {
        return offset.map(|o| Some(Zone::Fixed(o))).map_err(|e| format!("timezone: {e}"));
    }
    if let Some(place) = misleading(text) {
        return Err(format!("timezone: {} has several meanings or no summer time. Use the name of a place: {place}.", quoted(text)));
    }
    if text.get(..7).is_some_and(|p| p.eq_ignore_ascii_case("Etc/GMT")) {
        return Err(format!("timezone: the sign in {} is the opposite of the usual one. Write the offset, such as UTC+5 or -05:00.", quoted(text)));
    }
    let name = if text.len() <= MAX_CHARS { text.replace(' ', "_") } else { String::new() };
    if let Some((name, data)) = jiff_tzdb::get(&name).filter(|(n, _)| *n != "Factory") {
        let tz = tz::TimeZone::tzif(name, data).map_err(|e| format!("timezone: {e}"))?;
        return Ok(Some(Zone::Named { name, tz }));
    }
    // "New York" or "Berlin": name the zones of that city.
    let city = name.rsplit('/').next().unwrap_or("");
    let matches: Vec<&str> = jiff_tzdb::available()
        .filter(|n| !city.is_empty() && n.rsplit('/').next().is_some_and(|c| c.eq_ignore_ascii_case(city)))
        .take(3)
        .collect();
    let hint = if matches.is_empty() {
        "Use an IANA name such as America/New_York, Europe/London or Asia/Tokyo, or an offset such as UTC+2.".to_string()
    } else {
        format!("Did you mean {}?", matches.join(" or "))
    };
    Err(format!("timezone: {} is not a time zone name. {hint}", quoted(text)))
}
