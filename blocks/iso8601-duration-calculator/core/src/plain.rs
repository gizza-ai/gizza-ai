//! Reading `1h 30m`, `90 min`, `1:30:00`, `5400` and `1 day, 2:03:04`.
use crate::amount::{parse, Fixed, MAX_DECIMALS, ONE};
use crate::duration::{Unit, Written};
use crate::iso::{one, too_long};
use gizza_ai_number_text::{read as read_number, shorten};

const FORMS: &str = "Write for example PT1H30M, 1h 30m, 90 min, 1:30:00 or a number of seconds, one duration per line";

/// The unit, and how many of these words go in one of it (1000 for milliseconds).
fn unit(word: &str) -> Option<(Unit, i128)> {
    if word == "ms" {
        return Some((Unit::Second, 1000));
    }
    let unit = match word.to_ascii_lowercase().as_str() {
        "y" | "yr" | "yrs" | "year" | "years" => Unit::Year,
        "mo" | "mos" | "month" | "months" => Unit::Month,
        "w" | "wk" | "wks" | "week" | "weeks" => Unit::Week,
        "d" | "day" | "days" => Unit::Day,
        "h" | "hr" | "hrs" | "hour" | "hours" => Unit::Hour,
        "m" | "min" | "mins" | "minute" | "minutes" => Unit::Minute,
        "s" | "sec" | "secs" | "second" | "seconds" => Unit::Second,
        "millisecond" | "milliseconds" => return Some((Unit::Second, 1000)),
        _ => return None,
    };
    Some((unit, 1))
}

fn number(text: &str, notes: &mut Vec<String>) -> Result<Fixed, String> {
    let shown = shorten(text, 40);
    let bad = || format!("\"{shown}\" could not be read as a number. Write it like 1500 or 1.5.");
    if !text.ends_with(|c: char| c.is_ascii_digit()) {
        return Err(bad());
    }
    let n = read_number(text).map_err(|_| bad())?;
    // 2000,000 is two thousand or two million.
    if let Some((whole, decimals)) = text.split_once(',') {
        let as_decimal = !decimals.contains([',', '.']) && n.plain.contains('.');
        if as_decimal && decimals.len() > 2 && !whole.trim_start_matches('0').is_empty() {
            return Err(format!("The comma in \"{shown}\" can be a decimal mark or a thousands separator. Write 1500 without separators, or 1.5 with a point."));
        }
    }
    let value = parse(&n.plain).ok_or_else(|| too_long(text))?;
    notes.extend(n.note);
    Ok(value)
}

fn is_number(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, '.' | ',' | '\'' | '\u{2019}')
}

/// Takes the longest start of `text` for which `part` holds.
fn take(text: &str, part: impl Fn(char) -> bool) -> (&str, &str) {
    let end = text.find(|c| !part(c)).unwrap_or(text.len());
    text.split_at(end)
}

/// Without a sign.
pub fn read(text: &str, negative: bool, notes: &mut Vec<String>) -> Result<Written, String> {
    let shown = shorten(text, 60);
    if text.contains(':') {
        return clock(text, negative, &shown, notes);
    }
    if text.chars().all(is_number) {
        let value = number(text, notes)?;
        let sign = if negative && value != 0 { "-" } else { "" };
        let minutes = one(Unit::Minute, value);
        notes.push(format!("\"{shown}\" has no unit and was read as seconds. If it is minutes, write {sign}{minutes}."));
        return Ok(Written { negative, parts: vec![(Unit::Second, value)] });
    }
    let items = items(text, &shown)?;
    let mut parts: Vec<(Unit, Fixed)> = Vec::new();
    for (i, (digits, word)) in items.iter().enumerate() {
        let (mut unit, scale) = self::unit(word).ok_or_else(|| {
            let hint = if *word == "MS" || *word == "Ms" { " For milliseconds write ms." } else { "" };
            format!("\"{}\" in \"{shown}\" is not a unit that is known here.{hint} Use y, mo, w, d, h, min, s or ms, or the whole words. {FORMS}.", shorten(word, 30))
        })?;
        if word.eq_ignore_ascii_case("m") {
            unit = letter_m(&items, i, &shown, notes)?;
        }
        if let Some((last, before)) = parts.last() {
            if *last == unit && scale == 1000 && before % ONE == 0 && self::unit(items[i - 1].1) == Some((Unit::Second, 1)) {
                // 1 s 500 ms
            } else if *last >= unit {
                let what = if *last == unit { "the same unit twice" } else { "a larger unit behind a smaller one" };
                return Err(format!("\"{shown}\" has {what}. If these are separate durations, write one per line. Otherwise write the largest unit first, as in 1h 30m."));
            }
            if last.is_calendar() && before % ONE != 0 {
                return Err(format!("\"{shown}\" has a fraction of a year or month with something behind it. Only the last part can have one there, because months have no fixed length. Write for example 1 year 6 months 3 days."));
            }
        }
        let value = number(digits, notes)?;
        if value % scale != 0 {
            return Err(format!("\"{}\" is too exact: at most {MAX_DECIMALS} decimals of a second can be read.", shorten(digits, 40)));
        }
        let decimals = digits.split_once(['.', ',']).map_or("", |(_, d)| d);
        if unit == Unit::Hour && i + 1 == items.len() && decimals.len() == 2 && decimals.ends_with('0') && (b'1'..=b'5').contains(&decimals.as_bytes()[0]) {
            let whole = digits.split(['.', ',']).next().unwrap_or("");
            notes.push(format!("\"{digits} {word}\" was read as a decimal number of hours, so .{decimals} is {} minutes. For {whole} h and {decimals} min write {whole}h {decimals}m.", crate::amount::show(value % ONE * 60)));
        }
        match parts.last_mut().filter(|(last, _)| *last == unit) {
            Some(seconds) => seconds.1 += value / scale,
            None => parts.push((unit, value / scale)),
        }
    }
    if negative && parts.len() > 1 {
        notes.push("The minus counts for the whole duration, not only for its first part.".into());
    }
    Ok(Written { negative, parts })
}

/// Number and unit, separated by nothing, a space, a comma or "and".
fn items<'a>(text: &'a str, shown: &str) -> Result<Vec<(&'a str, &'a str)>, String> {
    let unread = || format!("\"{shown}\" could not be read as a duration. {FORMS}.");
    let mut items = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (digits, tail) = take(rest, is_number);
        let (word, after) = take(tail.trim_start(), char::is_alphabetic);
        if digits.is_empty() {
            return Err(unread());
        }
        if word.is_empty() {
            let next = tail.trim_start();
            if next.is_empty() || next.starts_with(is_number) {
                return Err(format!("In \"{shown}\" the number {} has no unit behind it. Write for example 1h 30m, or 1500 without a space.", shorten(digits.trim_end_matches(','), 30)));
            }
            return Err(unread());
        }
        items.push((digits, word));
        let after = after.trim_start();
        let after = match after.strip_prefix(',') {
            Some(more) if !more.trim_start().is_empty() => more.trim_start(),
            Some(_) => return Err(unread()),
            None => after,
        };
        rest = match after.get(..3).filter(|w| w.eq_ignore_ascii_case("and")) {
            Some(_) => after.get(3..).filter(|r| r.starts_with(char::is_whitespace)).ok_or_else(unread)?.trim_start(),
            None => after,
        };
        if rest.is_empty() && !after.is_empty() {
            return Err(unread());
        }
    }
    Ok(items)
}

/// A single m is minutes if the parts around it leave no other reading.
fn letter_m(items: &[(&str, &str)], i: usize, shown: &str, notes: &mut Vec<String>) -> Result<Unit, String> {
    let (digits, word) = items[i];
    let before = i.checked_sub(1).and_then(|b| unit(items[b].1)).map(|u| u.0);
    let after = items.get(i + 1).and_then(|a| unit(a.1)).map(|u| u.0);
    match (before, after) {
        (Some(Unit::Week | Unit::Day | Unit::Hour), _) | (None, Some(Unit::Second)) => Ok(Unit::Minute),
        (None, None) if word == "m" => {
            notes.push(format!("\"{digits}{word}\" was read as minutes. For months write {digits} mo or P{digits}M."));
            Ok(Unit::Minute)
        }
        _ => Err(format!("The {word} in \"{shown}\" can be minutes or months. Write min or mo instead, as in {digits} min or {digits} mo.")),
    }
}

/// `1:30:00`, `1:12:00:00` and `1 day, 12:00:00`.
fn clock(text: &str, negative: bool, shown: &str, notes: &mut Vec<String>) -> Result<Written, String> {
    let wrong = || format!("\"{shown}\" could not be read as a time. Write hours:minutes:seconds like 1:30:00, or days in front like 1:12:30:00. Minutes and seconds have two digits, up to 59.");
    let (days, time) = match text.rsplit_once(char::is_whitespace) {
        None => (None, text),
        Some((front, time)) => {
            let front = front.trim_end();
            let front = front.strip_suffix(',').unwrap_or(front);
            let (digits, word) = take(front, |c| c.is_ascii_digit());
            if digits.is_empty() || unit(word.trim_start()) != Some((Unit::Day, 1)) {
                return Err(wrong());
            }
            (Some(digits), time)
        }
    };
    let fields: Vec<&str> = time.split(':').collect();
    let two = |t: &str| t.len() == 2 && t.bytes().all(|b| b.is_ascii_digit()) && t < "60";
    let count = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    let (days, hours, minutes, seconds) = match (days, fields.as_slice()) {
        (None, [a, b]) if count(a) && two(b) => {
            let (a, b) = (shorten(a, 12), b);
            return Err(format!("\"{shown}\" can be hours and minutes or minutes and seconds. Write {a}:{b}:00 for {a} h {b} min, or {a}m {b}s for {a} min {b} s."));
        }
        (days, [h, m, s]) => (days, *h, *m, *s),
        (None, [d, h, m, s]) => {
            notes.push(format!("\"{shown}\" was read as days:hours:minutes:seconds."));
            (Some(*d), *h, *m, *s)
        }
        _ => return Err(wrong()),
    };
    let (whole, fraction) = seconds.split_once(['.', ',']).map_or((seconds, None), |(w, f)| (w, Some(f)));
    if !count(hours) || !two(minutes) || !two(whole) || !fraction.is_none_or(count) || !days.is_none_or(count) {
        return Err(wrong());
    }
    if days.is_some() && (hours.len() > 2 || hours.parse::<u32>().map_or(true, |h| h > 23)) {
        return Err(format!("\"{shown}\" has days and more than 23 hours. Write the hours without days, like 36:00:00, or fewer hours."));
    }
    // Python writes minus one hour as "-1 day, 23:00:00".
    if days.is_some() && negative && text.contains(char::is_whitespace) {
        return Err(format!("\"-{shown}\" can be minus the whole, or minus the days plus the time, as Python writes it. Write it with one sign for all, as in -P1DT2H or -26:00:00."));
    }
    let read = |t: &str| parse(&t.replace(',', ".")).ok_or_else(|| too_long(t));
    let mut parts = Vec::new();
    if let Some(days) = days {
        parts.push((Unit::Day, read(days)?));
    }
    parts.extend([(Unit::Hour, read(hours)?), (Unit::Minute, read(minutes)?), (Unit::Second, read(seconds)?)]);
    Ok(Written { negative, parts })
}
