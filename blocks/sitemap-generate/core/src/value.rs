//! The optional values of a sitemap entry: lastmod, changefreq and priority.

use crate::shown;

pub const FREQUENCIES: [&str; 7] = ["always", "hourly", "daily", "weekly", "monthly", "yearly", "never"];

pub(crate) const TWO_ADDRESSES: &str = "two addresses on one line. Enter one address per line, or put it in double quotes if it is only one";

#[derive(Debug, PartialEq, Clone)]
pub(crate) enum Value {
    Lastmod(String),
    Changefreq(&'static str),
    Priority(String),
}

/// A value is recognized by its form; "lastmod=", "changefreq=" and "priority=" may name it.
pub(crate) fn value(token: &str) -> Result<Value, String> {
    if let Some((key, rest)) = token.split_once('=') {
        match key.to_ascii_lowercase().as_str() {
            "lastmod" => return lastmod(rest).map(Value::Lastmod),
            "changefreq" => return changefreq(rest).map(Value::Changefreq),
            "priority" => return priority(rest).map(Value::Priority),
            _ => {}
        }
    }
    let lower = token.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Err(TWO_ADDRESSES.into());
    }
    if matches!(lower.as_str(), "today" | "now" | "yesterday") {
        return lastmod(token).map(Value::Lastmod);
    }
    if is_word_for_a_value(&lower) {
        return changefreq(token).map(Value::Changefreq);
    }
    if is_date_like(token) {
        return lastmod(token).map(Value::Lastmod);
    }
    if token.strip_prefix(['-', '+']).unwrap_or(token).starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return priority(token).map(Value::Priority);
    }
    Err(format!(
        "{} is not a date such as 2026-01-31, a changefreq such as weekly or a priority such as 0.8. If it belongs to the address, write spaces as %20 or put the whole address in double quotes",
        shown(token)
    ))
}

/// Could this text after a comma be meant as a value, right or wrong?
pub(crate) fn looks_like_value(token: &str) -> bool {
    let lower = token.to_ascii_lowercase();
    let number = token.strip_prefix(['-', '+']).unwrap_or(token);
    let decimal = number.split_once('.').is_some_and(|(whole, part)| whole.len() <= 1 && !part.is_empty() && (whole.to_owned() + part).bytes().all(|b| b.is_ascii_digit()));
    value(token).is_ok() || is_word_for_a_value(&lower) || is_date_like(token) || decimal || ["lastmod=", "changefreq=", "priority="].iter().any(|k| lower.starts_with(k))
}

fn is_word_for_a_value(lower: &str) -> bool {
    FREQUENCIES.contains(&lower)
        || matches!(lower, "none" | "null" | "n/a" | "today" | "now" | "yesterday" | "annually" | "annual" | "biweekly" | "fortnightly" | "quarterly" | "day" | "week" | "month" | "year" | "hour")
}

/// Digits, then - / : or a second dot, and nothing that a date and time cannot have.
fn is_date_like(token: &str) -> bool {
    let allowed = |c: char| c.is_ascii_digit() || matches!(c, '-' | '/' | '.' | ':' | '+' | 'T' | 't' | 'Z' | 'z');
    let digits = token.bytes().take_while(u8::is_ascii_digit).count();
    let long_number = digits == token.len() && matches!(digits, 4 | 8);
    let separated = token.contains(['-', '/', ':']) || token.matches('.').count() == 2;
    digits > 0 && token.chars().all(allowed) && (long_number || separated)
}

pub(crate) fn changefreq(text: &str) -> Result<&'static str, String> {
    let text = text.trim();
    FREQUENCIES
        .into_iter()
        .find(|f| f.eq_ignore_ascii_case(text))
        .ok_or_else(|| format!("{} is not a changefreq. Use always, hourly, daily, weekly, monthly, yearly or never, or leave it out", shown(text)))
}

/// 0.0 to 1.0. Written with at least one decimal, as in the protocol.
pub(crate) fn priority(text: &str) -> Result<String, String> {
    let text = text.trim();
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let fail = || format!("{} is not a priority. Use a number from 0.0 to 1.0 with a point and at most 4 decimals, such as 0.8", shown(text));
    if !digits(whole) || !digits(part) || (whole.is_empty() && part.is_empty()) || part.len() > 4 {
        return Err(fail());
    }
    let part = part.trim_end_matches('0');
    match (whole, part) {
        ("0" | "", "") => Ok("0.0".into()),
        ("0" | "", part) => Ok(format!("0.{part}")),
        ("1", "") => Ok("1.0".into()),
        _ => Err(fail()),
    }
}

/// W3C Datetime as far as the official schema takes it: a full date, or a date and time with
/// a zone. The schema needs seconds, so ":00" is added to a time without them.
pub(crate) fn lastmod(text: &str) -> Result<String, String> {
    let text = text.trim();
    let name = shown(text);
    let upper = text.to_ascii_uppercase();
    let (date, time) = match upper.split_once('T') {
        Some((date, time)) => (date, Some(time)),
        None => (upper.as_str(), None),
    };
    if date.contains(' ') || (date.contains(':') && time.is_none()) {
        return Err(format!("{name}: join date and time with T and add the time zone, such as 2026-01-31T14:30:00+01:00 or 2026-01-31T13:30:00Z"));
    }
    let parts: Vec<&str> = date.split('-').collect();
    let number = |s: &str, len: usize| if s.len() == len && s.bytes().all(|b| b.is_ascii_digit()) { s.parse::<u32>().ok() } else { None };
    let full = match parts[..] {
        [y, m, d] => number(y, 4).zip(number(m, 2)).zip(number(d, 2)),
        [y] if time.is_none() && number(y, 4).is_some() => return Err(format!("{name} is only a year. The sitemap schema needs a full date, such as {y}-01-31")),
        [y, m] if time.is_none() && number(y, 4).is_some() && number(m, 2).is_some() => return Err(format!("{name} has no day. The sitemap schema needs a full date, such as {y}-{m}-15")),
        _ => None,
    };
    let Some(((y, m), d)) = full else {
        return Err(format!("{name} is not a date in the form year-month-day. Write the day the page last changed, such as 2026-01-31 for 31 January 2026"));
    };
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = match m {
        2 => 28 + u32::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return Err(format!("{name}: there is no month {m}. Write the year, the month and then the day, such as 2026-01-31")),
    };
    if d == 0 || d > days {
        return Err(format!("{name}: this day does not exist"));
    }
    if y < 1900 {
        return Err(format!("{name}: check the year"));
    }
    match time {
        None => Ok(date.to_string()),
        Some(time) => Ok(format!("{date}T{}", clock(time).map_err(|e| format!("{name}: {e}"))?)),
    }
}

fn clock(time: &str) -> Result<String, String> {
    let two = |s: &str, max: u32| s.len() == 2 && s.bytes().all(|b| b.is_ascii_digit()) && s.parse::<u32>().is_ok_and(|n| n <= max);
    let Some(at) = time.find(['Z', '+', '-']) else {
        return Err("a time needs its time zone: add Z for UTC, or an offset such as +01:00".into());
    };
    let (local, zone) = time.split_at(at);
    let zone_ok = zone == "Z"
        || zone.strip_prefix(['+', '-']).and_then(|z| z.split_once(':')).is_some_and(|(h, m)| two(h, 14) && two(m, 59) && (h != "14" || m == "00"));
    if !zone_ok {
        return Err("write the time zone as Z or as an offset from -14:00 to +14:00, such as +01:00".into());
    }
    let mut parts = local.split(':');
    let (h, m, s, more) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or("00"), parts.next());
    let (whole, fraction) = s.split_once('.').map_or((s, None), |(w, f)| (w, Some(f)));
    let fraction_ok = fraction.map_or(true, |f| (1..=9).contains(&f.len()) && f.bytes().all(|b| b.is_ascii_digit()));
    if !two(h, 23) || !two(m, 59) || !two(whole, 59) || !fraction_ok || more.is_some() {
        return Err("write the time as 14:30 or 14:30:00, from 00:00:00 to 23:59:59".into());
    }
    Ok(format!("{h}:{m}:{s}{zone}"))
}
