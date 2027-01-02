//! Reads a length of time: `1 h 30 min`, `90 min`, `1h30`, `1:30`, `1:30:00`, `2 days`.
use crate::amount::{number, split_number, tidy, Note, Reading};
use crate::show::ratio;
use gizza_ai_number_text::shorten;
use num_rational::BigRational;
use num_traits::Zero;

const FORMS: &str = "Write it like \"1 h 30 min\", \"90 min\", \"45 s\", \"2 days\" or \"1:30:00\".";

const HOUR: u64 = 3_600_000;
const MINUTE: u64 = 60_000;
const SECOND: u64 = 1000;

/// In milliseconds.
fn unit(text: &str) -> Option<u64> {
    Some(match text.to_ascii_lowercase().as_str() {
        "w" | "week" | "weeks" => 7 * 24 * HOUR,
        "d" | "day" | "days" => 24 * HOUR,
        "h" | "hr" | "hrs" | "hour" | "hours" => HOUR,
        "m" | "min" | "mins" | "minute" | "minutes" => MINUTE,
        "s" | "sec" | "secs" | "second" | "seconds" => SECOND,
        "ms" | "millisecond" | "milliseconds" => 1,
        _ => return None,
    })
}

/// A part after the first: two digits, below 60.
fn sixtieth(text: &str) -> Option<u64> {
    (text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse().ok())?.filter(|n| *n < 60)
}

/// `1:30`, `1:30:00`, and `1:30 h` or `1:30 min` to say which it is.
fn clock(text: &str) -> Result<Reading, String> {
    let shown = shorten(text, 40);
    let end = text.find(|c: char| !c.is_ascii_digit() && c != ':').unwrap_or(text.len());
    let (digits, suffix) = (&text[..end], text[end..].trim_start());
    let wrong = || format!("\"{shown}\" is not a time like 1:30 (hours and minutes) or 1:30:00. Minutes and seconds have two digits and are below 60. {FORMS}");
    let parts: Vec<&str> = digits.split(':').collect();
    let first = parts[0].parse::<u64>().ok().filter(|n| *n < 10_000_000).ok_or_else(wrong)?;
    let rest: Option<Vec<u64>> = parts[1..].iter().map(|p| sixtieth(p)).collect();
    let scale = if suffix.is_empty() { None } else { Some(unit(suffix).filter(|u| *u == HOUR || *u == MINUTE).ok_or_else(wrong)?) };
    let mut notes = Vec::new();
    let seconds = match (rest.ok_or_else(wrong)?.as_slice(), scale) {
        ([m, s], None | Some(HOUR)) => first * 3600 + m * 60 + s,
        ([s], Some(MINUTE)) => first * 60 + s,
        ([m], Some(_)) => first * 3600 + m * 60,
        ([m], None) => {
            notes.push(Note {
                text: format!("\"{shown}\" was read as hours and minutes ({first} h {m} min). If it is minutes and seconds ({first} min {m} s),"),
                other: Some(ratio(first * 60 + m)),
            });
            first * 3600 + m * 60
        }
        _ => return Err(wrong()),
    };
    if seconds == 0 {
        return Err(format!("\"{shown}\" must be more than zero."));
    }
    Ok(Reading { value: ratio(seconds), iec: false, notes })
}

pub fn time(text: &str) -> Result<Reading, String> {
    let text = tidy(text)?;
    let shown = shorten(&text, 40);
    let reading = if text.contains(':') { clock(&text)? } else { parts(&text, &shown)? };
    if reading.value < BigRational::new(1.into(), 1000.into()) || reading.value > ratio(36_500 * 86_400) {
        return Err(format!("\"{shown}\" is outside the limits. A time can be from 1 ms to 36,500 days."));
    }
    Ok(reading)
}

fn parts(text: &str, shown: &str) -> Result<Reading, String> {
    let mut total = BigRational::zero();
    let mut notes = Vec::new();
    let mut last: Option<u64> = None;
    let mut fraction = false;
    let mut rest = text;
    while !rest.is_empty() {
        if last.is_some() {
            // 1 hour, 30 minutes and 5 seconds
            rest = rest.strip_prefix(',').unwrap_or(rest).trim_start();
            rest = rest.strip_prefix("and ").unwrap_or(rest).trim_start();
        }
        let (front, after) = split_number(rest);
        if front.is_empty() {
            return Err(format!("\"{shown}\" could not be read as a length of time. {FORMS}"));
        }
        if !front.ends_with(|c: char| c.is_ascii_digit()) {
            return Err(format!("\"{shown}\" could not be read as a length of time. {FORMS}"));
        }
        if fraction {
            return Err(format!("\"{shown}\" has decimals before its last part. {FORMS}"));
        }
        let end = after.find(|c: char| !c.is_alphabetic()).unwrap_or(after.len());
        let (name, next) = (&after[..end], after[end..].trim_start());
        if name.is_empty() {
            // 1h30
            let smaller = match last {
                Some(HOUR) => Some((MINUTE, "min")),
                Some(MINUTE) => Some((SECOND, "s")),
                _ => None,
            };
            let count = sixtieth(front).filter(|_| next.is_empty());
            let (Some((size, unit)), Some(count)) = (smaller, count) else {
                let advice = if last.is_none() && next.is_empty() { format!("Write \"{front} min\" or \"{front} h\".") } else { FORMS.to_string() };
                let what = if front == shown { format!("\"{shown}\"") } else { format!("\"{front}\" in \"{shown}\"") };
                return Err(format!("{what} has no unit. {advice}"));
            };
            notes.push(Note::plain(format!("The {front} at the end of \"{shown}\" was read as {count} {unit}.")));
            total += ratio(count * size);
            break;
        }
        let Some(size) = unit(name) else {
            return Err(match name.to_lowercase().as_str() {
                "month" | "months" | "mo" | "year" | "years" | "y" | "yr" | "yrs" => format!("\"{shown}\": months and years differ in length. Write days, such as \"30 days\" or \"365 days\"."),
                _ => format!("\"{}\" in \"{shown}\" is not a unit of time that is known here. {FORMS}", shorten(name, 20)),
            });
        };
        if name == "M" {
            return Err(format!("The M in \"{shown}\" can be minutes or months. Write min for minutes, and days for months."));
        }
        if last.is_some_and(|l| size >= l) {
            return Err(format!("\"{shown}\" is not one length of time: the units must go from large to small, each once. {FORMS}"));
        }
        let (value, plain, more) = number(front, rest)?;
        notes.extend(more);
        let decimals = plain.plain.split_once('.').map_or("", |(_, f)| f);
        fraction = !decimals.is_empty();
        let single = last.is_none() && next.is_empty();
        if single && name == "m" {
            notes.push(Note::plain(format!("The m in \"{shown}\" was read as minutes.")));
        }
        if let Some(m) = sixtieth(decimals).filter(|m| single && size == HOUR && *m > 0) {
            let hours = plain.plain.split('.').next().unwrap_or("0");
            notes.push(Note {
                text: format!("\"{shown}\" was read as decimal hours. If you mean {hours} h {m} min,"),
                other: Some(number_of(hours) * ratio(3600) + ratio(m * 60)),
            });
        }
        total += value * ratio(size);
        last = Some(size);
        rest = next;
    }
    Ok(Reading { value: total / ratio(1000), iec: false, notes })
}

fn number_of(digits: &str) -> BigRational {
    digits.parse::<num_bigint::BigInt>().map(BigRational::from_integer).unwrap_or_else(|_| BigRational::zero())
}
