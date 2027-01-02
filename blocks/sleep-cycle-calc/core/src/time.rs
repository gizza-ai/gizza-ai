//! Reads one time of day. Anything that is not one of these forms is refused:
//! `6:30 AM`, `06:30` or `06:30:45`, `6.30`, `0630` or `630`, `18h30`, `7 PM` or `7`, `noon` and `midnight`.
//! `0630 hrs` and `18:30 h` are the 24-hour form, `6:30 Uhr` is `6:30`, and a time zone may follow.
use crate::{Kind, DAY};

pub fn clock_24(time: i32) -> String {
    format!("{:02}:{:02}", time / 60, time % 60)
}

pub fn clock_12(time: i32) -> String {
    let hour = match time / 60 % 12 {
        0 => 12,
        h => h,
    };
    format!("{hour}:{:02} {}", time % 60, if time < DAY / 2 { "AM" } else { "PM" })
}

/// The results are in the zone of the time that was given, so a zone changes nothing.
const ZONES: [&str; 24] = [
    "utc", "gmt", "est", "edt", "et", "cst", "cdt", "ct", "mst", "mdt", "mt", "pst", "pdt", "pt", "bst", "wet", "west", "cet", "cest", "eet", "eest", "ist", "aest", "aedt",
];

/// Hour and minute as written.
struct Written {
    hour: i32,
    minute: i32,
    second: i32,
    /// The hour can only be meant in 24-hour form: `06:30` with a zero in front, or `0630 hrs`.
    day_form: bool,
    point: bool,
}

/// `6:30 am est` becomes `6:30 am` and `est`.
fn split_zone(text: &str) -> (&str, Option<&'static str>) {
    for zone in ZONES {
        if let Some(rest) = text.strip_suffix(zone).filter(|r| r.ends_with(|c: char| c.is_whitespace() || c.is_ascii_digit())) {
            return (rest.trim_end(), Some(zone));
        }
    }
    (text, None)
}

fn two(text: &str, min: usize) -> Option<i32> {
    ((min..=2).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse().ok()).flatten()
}

fn digits(text: &str) -> Option<Written> {
    let mut second = 0;
    let (hour, minute, point) = if text.contains(':') {
        let mut parts = text.split(':');
        let (h, m) = (parts.next()?, parts.next()?);
        // `06:30:45`, as some programs write it
        if let Some(s) = parts.next() {
            second = two(s, 2).filter(|s| *s < 60)?;
        }
        if parts.next().is_some() {
            return None;
        }
        (h, m, false)
    } else if let Some((h, m)) = text.split_once('.') {
        (h, m, true)
    } else if text.len() > 2 && text.is_ascii() {
        let (h, m) = text.split_at(text.len() - 2);
        if h == "0" {
            return None; // `030`
        }
        (h, m, false)
    } else {
        (text, "00", false)
    };
    Some(Written { hour: two(hour, 1)?, minute: two(minute, 2)?, second, day_form: hour.len() == 2 && hour.starts_with('0'), point })
}

/// The time in minutes after midnight.
pub fn read(kind: Kind, text: &str, notes: &mut Vec<String>) -> Result<i32, String> {
    let name = if kind == Kind::Wake { "wake_time" } else { "bedtime" };
    // `6 : 30` is `6:30`
    let lower = text.to_lowercase().split(':').map(str::trim).collect::<Vec<_>>().join(":");
    let (lower, zone) = split_zone(&lower);
    if let Some(zone) = zone {
        notes.push(format!("The time zone {} was not used: the results are in the same time zone as the time you gave.", zone.to_uppercase()));
    }
    match lower {
        "noon" | "12 noon" => return Ok(DAY / 2),
        "midnight" | "12 midnight" => return Ok(0),
        "now" => return Err(format!("{name}: this tool has no clock, so it cannot read \"now\". Write the current time with AM or PM, such as 11:10 PM.")),
        _ => {}
    }
    let unread = || format!("{name}: \"{text}\" is not one time of day. Write it like 6:30 AM, 18:30 or 1830, without other words.");
    let split = lower.find(|c: char| !(c.is_ascii_digit() || c == ':' || c == '.')).unwrap_or(lower.len());
    let (number, rest) = (&lower[..split], lower[split..].trim());

    let (written, half) = if matches!(rest, "h" | "hr" | "hrs" | "hour" | "hours") && (number.contains(':') || number.len() == 4) {
        // `0630 hrs`, `1830h` and `18:30 h` are only written in the 24-hour form.
        (Written { day_form: true, ..digits(number).filter(|w| !w.point).ok_or_else(unread)? }, None)
    } else if let Some(minutes) = rest.strip_prefix('h') {
        // `18h30`, `18 h 30` and `18h`
        let minute = match minutes.trim_start() {
            "" => 0,
            m => two(m, 2).ok_or_else(unread)?,
        };
        (Written { hour: two(number, 1).ok_or_else(unread)?, minute, second: 0, day_form: number.starts_with('0'), point: false }, None)
    } else {
        let half: String = rest.chars().filter(|c| *c != '.' && !c.is_whitespace()).collect();
        let half = match half.as_str() {
            "" if rest.is_empty() => None,
            "uhr" if rest == "uhr" => None,
            "am" => Some(0),
            "pm" => Some(12),
            _ => return Err(unread()),
        };
        (digits(number).ok_or_else(unread)?, half)
    };
    let Written { hour, minute, second, day_form, point } = written;
    if minute > 59 {
        return Err(format!("{name}: \"{text}\" has {minute} minutes. Minutes go from 00 to 59, as in 6:30 AM or 18:30."));
    }
    if second > 0 {
        notes.push(format!("The seconds in \"{text}\" were left out."));
    }
    let show = |t: i32| format!("{} ({})", clock_24(t), clock_12(t));
    if let Some(half) = half {
        return match (hour, half) {
            (1..=11, _) => Ok((hour + half) * 60 + minute),
            (12, _) => Ok(half * 60 + minute),
            // `18:30 PM` and `00:30 AM` say the same thing twice.
            (13..=23, 12) | (0, 0) => {
                let time = hour * 60 + minute;
                notes.push(format!("\"{text}\" has an hour in 24-hour form and {}. It was read as {}.", if half == 0 { "AM" } else { "PM" }, show(time)));
                Ok(time)
            }
            (0 | 13..=23, _) => Err(format!("{name}: \"{text}\" contradicts itself: {} is {}.", clock_24(hour * 60 + minute), clock_12(hour * 60 + minute))),
            _ => Err(format!("{name}: \"{text}\" has the hour {hour}. With AM or PM hours go from 1 to 12, as in 6:30 AM.")),
        };
    }
    if (hour, minute) == (24, 0) && split > 2 {
        return Ok(0);
    }
    if hour > 23 {
        return Err(format!("{name}: \"{text}\" has the hour {hour}. Hours go from 0 to 23, as in 06:30 or 23:00."));
    }

    // Without AM or PM, 1 to 12 o'clock has two readings.
    let time = hour * 60 + minute;
    let other = (time + DAY / 2) % DAY;
    if hour == 12 && !day_form {
        return Err(format!("{name}: \"{text}\" can be at night or in the middle of the day. Write {} for the night or {} for the day.", clock_24(other), clock_12(time)));
    }
    if point {
        notes.push(format!("The point in \"{text}\" was read as the mark between hours and minutes."));
    }
    if !(1..12).contains(&hour) || day_form {
        if kind == Kind::Bed && day_form && (5..=12).contains(&hour) {
            let (part, usual) = if hour == 12 { ("in the middle of the day", "at night") } else { ("in the morning", "in the evening") };
            notes.push(format!("\"{text}\" is {part} in 24-hour form. If you go to bed {usual}, write {} or {}.", clock_24(other), clock_12(other)));
        } else if rest.is_empty() && number.len() <= 2 {
            // `0` or `19` can be a typing slip.
            notes.push(format!("\"{text}\" is only an hour. It was read as {} in 24-hour form.", show(time)));
        }
        return Ok(time);
    }
    let (time, other, why) = match (kind, hour) {
        (Kind::Wake, _) => (time, other, "a time in the morning"),
        (Kind::Bed, 1..=4) => (time, other, "a time in the night"),
        (Kind::Bed, 7..) => (other, time, "a time in the evening"),
        _ => return Err(format!("{name}: \"{text}\" can be in the morning or in the evening. Write {} for the morning or {} for the evening.", clock_12(time), clock_12(other))),
    };
    notes.push(format!("\"{text}\" has no AM or PM. It was read as {why}, {}. If you mean {}, write it with {}.", show(time), clock_12(other), if other < DAY / 2 { "AM" } else { "PM" }));
    Ok(time)
}
