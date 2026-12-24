//! Reads distances, times and paces as people write them. Text that can mean two
//! things is an error that names both, or gives a note saying which one was used.
use crate::{HALF, HOUR, KM, M, MARATHON, MAX_CHARS, MAX_DISTANCE, MILE, MIN_DISTANCE, YARD};

pub struct Distance {
    pub um: u128,
    /// Entered in miles or yards; None for a named race.
    pub miles: Option<bool>,
}

pub struct Time {
    pub ms: u128,
    /// For "3:45" without a unit: the reading as hours and minutes.
    pub as_hours: Option<u128>,
    /// Decimals of a second were entered.
    pub fraction: bool,
    pub text: String,
}

/// `ms` milliseconds for `um` micrometres.
pub struct Pace {
    pub ms: u128,
    pub um: u128,
    pub miles: bool,
    pub fraction: bool,
}

const DISTANCE_HELP: &str = "Write a number and a unit (km, m, mi or yd), such as 10 km, 5k or 3.1 mi, or marathon or half marathon.";
const TIME_HELP: &str = "Write hours:minutes:seconds such as 1:45:00, minutes:seconds such as 25:30, or units such as 1h 45min.";
const PACE_HELP: &str = "Write a time per distance such as 5:00/km, 8:03/mi or 1:30/400m, or a speed such as 12 km/h or 7.5 mph.";

/// Trimmed, with one kind of space, quote and minus.
fn clean(what: &str, s: &str) -> Result<String, String> {
    let s = s.trim();
    if s.chars().count() > MAX_CHARS {
        return Err(format!("The {what} is too long: at most {MAX_CHARS} characters."));
    }
    let s: String = s
        .chars()
        .map(|c| match c {
            c if c.is_whitespace() => ' ',
            '′' | '’' | '‘' => '\'',
            '″' | '”' | '“' => '"',
            '−' | '–' | '—' => '-',
            c => c,
        })
        .collect();
    if s.starts_with('-') {
        return Err(format!("The {what} cannot be negative."));
    }
    Ok(s)
}

fn unreadable(what: &str, s: &str, help: &str) -> String {
    format!("Could not read the {what} \"{s}\". {help}")
}

/// Splits off the longest start made of characters that satisfy `f`.
fn take(s: &str, f: impl Fn(char) -> bool) -> (&str, &str) {
    s.split_at(s.find(|c| !f(c)).unwrap_or(s.len()))
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// A decimal number: all its digits, and how many of them are decimals.
#[derive(Clone, Copy)]
struct Number {
    digits: u128,
    decimals: u32,
}

impl Number {
    fn new(whole: &str, fraction: &str) -> Option<Number> {
        if whole.len() > 9 || fraction.len() > 6 || !(whole.is_empty() || digits(whole)) || !(fraction.is_empty() || digits(fraction)) {
            return None;
        }
        Some(Number { digits: format!("{whole}{fraction}").parse().ok()?, decimals: fraction.len() as u32 })
    }
    fn times(self, unit: u128) -> u128 {
        let scale = 10u128.pow(self.decimals);
        (self.digits * unit + scale / 2) / scale
    }
    fn text(self) -> String {
        (self.digits as f64 / 10f64.powi(self.decimals as i32)).to_string()
    }
}

/// "1,500" and "1.500" have two readings; everything else has one.
struct Reading {
    decimal: Option<Number>,
    thousands: Option<Number>,
}

fn grouped(s: &str, separator: char) -> Option<String> {
    let mut groups = s.split(separator);
    let first = groups.next()?;
    if !digits(first) || first.len() > 3 || first.starts_with('0') || !groups.all(|g| g.len() == 3 && digits(g)) {
        return None;
    }
    Some(s.replace(separator, ""))
}

fn number(s: &str) -> Option<Reading> {
    let one = |n: Option<Number>| n.map(|n| Reading { decimal: Some(n), thousands: None });
    if let Some(i) = s.rfind(' ') {
        // "10 000" or "1 500.5"
        let end = s[i..].find(['.', ',']).map_or(s.len(), |j| i + j);
        let whole = grouped(&s[..end], ' ')?;
        let fraction = s[end..].trim_start_matches(['.', ',']);
        return if end == s.len() || digits(fraction) { one(Number::new(&whole, fraction)) } else { None };
    }
    let points = s.matches(['.', ',']).count();
    let Some(last) = s.rfind(['.', ',']) else { return one(Number::new(s, "")) };
    let (whole, fraction) = (&s[..last], &s[last + 1..]);
    if !digits(fraction) {
        return None;
    }
    let mark = if s[last..].starts_with(',') { ',' } else { '.' };
    if points == 1 {
        let thousands = grouped(s, mark).and_then(|t| Number::new(&t, ""));
        return Some(Reading { decimal: Some(Number::new(whole, fraction)?), thousands });
    }
    if whole.contains(mark) {
        // "1,234,567"
        return Some(Reading { decimal: None, thousands: Some(Number::new(&grouped(s, mark)?, "")?) });
    }
    let other = if mark == ',' { '.' } else { ',' };
    one(Number::new(&grouped(whole, other)?, fraction))
}

/// The number at the start of `s`, which can contain spaces between groups of 3.
fn take_number(s: &str) -> (&str, &str) {
    let is = |c: char| c.is_ascii_digit() || c == '.' || c == ',';
    let (mut n, _) = take(s, is);
    while !n.is_empty() {
        let rest = &s[n.len()..];
        let Some(next) = rest.strip_prefix(' ') else { break };
        let (group, _) = take(next, is);
        let (whole, _) = take(group, |c| c.is_ascii_digit());
        if whole.len() != 3 {
            break;
        }
        n = &s[..n.len() + 1 + group.len()];
    }
    (n, s[n.len()..].trim_start())
}

/// Micrometres, short name, and whether it is an imperial unit.
fn unit(s: &str) -> Option<(u128, &'static str, bool)> {
    Some(match s.to_lowercase().as_str() {
        "km" | "kms" | "k" | "kilometer" | "kilometers" | "kilometre" | "kilometres" => (KM, "km", false),
        "m" | "meter" | "meters" | "metre" | "metres" => (M, "m", false),
        "mi" | "mile" | "miles" => (MILE, "mi", true),
        "yd" | "yds" | "yard" | "yards" => (YARD, "yd", true),
        _ => return None,
    })
}

pub fn distance(input: &str, notes: &mut Vec<String>) -> Result<Distance, String> {
    let s = clean("distance", input)?;
    let name = s.to_lowercase().replace('-', " ");
    match name.as_str() {
        "marathon" | "full marathon" => return Ok(Distance { um: MARATHON, miles: None }),
        "half marathon" | "half" | "halfmarathon" | "1/2 marathon" => return Ok(Distance { um: HALF, miles: None }),
        "mile" => return Ok(Distance { um: MILE, miles: Some(true) }),
        _ => {}
    }
    let bad = || unreadable("distance", &s, DISTANCE_HELP);
    let (mut rest, mut um, mut miles, mut parts, mut smallest) = (s.as_str(), 0u128, false, 0, u128::MAX);
    while !rest.is_empty() {
        let (text, tail) = take_number(rest);
        let (word, tail) = take(tail, char::is_alphabetic);
        let n = number(text).ok_or_else(bad)?;
        if word.is_empty() && tail.is_empty() && parts == 0 {
            return Err(format!("The distance \"{s}\" needs a unit. Write {text} km or {text} mi."));
        }
        if word == "M" {
            return Err(format!("\"{text} M\" could be miles or metres. Write {text} mi or {text} m."));
        }
        let (size, unit_name, imperial) = unit(word).ok_or_else(bad)?;
        // "5 km 200 m": each unit must be smaller than the one before.
        if size >= smallest {
            return Err(bad());
        }
        smallest = size;
        if text.contains(' ') {
            notes.push(format!("\"{text} {word}\" was read as {} {unit_name}.", n.decimal.ok_or_else(bad)?.text()));
        }
        let value = pick(&n, text, word, size, unit_name, notes)?;
        um += value.times(size);
        if parts == 0 {
            miles = imperial;
        }
        parts += 1;
        rest = tail.trim_start();
        if parts == 1 && rest.is_empty() && size == M && (MIN_DISTANCE..=100 * M).contains(&um) {
            notes.push(format!("m was read as metres. Write {} mi for miles.", value.text()));
        }
    }
    if um == 0 {
        return Err("The distance must be above 0.".into());
    }
    if um < MIN_DISTANCE {
        let hint = if smallest == M { " m means metres; write mi for miles." } else { "" };
        return Err(format!("The distance \"{s}\" is below the limit of 50 m.{hint}"));
    }
    if um > MAX_DISTANCE {
        return Err(format!("The distance \"{s}\" is above the limit of 5000 km."));
    }
    for (rounded, unit_name, race, exact) in [
        (26_200 * MILE / 1000, "26.2 mi", "marathon", "42.195 km"),
        (13_100 * MILE / 1000, "13.1 mi", "half marathon", "21.0975 km"),
        (6_200 * MILE / 1000, "6.2 mi", "10k", "10 km"),
        (3_100 * MILE / 1000, "3.1 mi", "5k", "5 km"),
        (42_200 * M, "42.2 km", "marathon", "42.195 km"),
        (42 * KM, "42 km", "marathon", "42.195 km"),
        (21_100 * M, "21.1 km", "half marathon", "21.0975 km"),
        (21 * KM, "21 km", "half marathon", "21.0975 km"),
    ] {
        if um == rounded {
            notes.push(format!("Calculated for exactly {unit_name}, as entered. Write {race} for the race distance of {exact}."));
        }
    }
    Ok(Distance { um, miles: Some(miles) })
}

/// Settles "1,500" and "1.500".
fn pick(n: &Reading, text: &str, word: &str, size: u128, unit_name: &str, notes: &mut Vec<String>) -> Result<Number, String> {
    let (decimal, thousands) = match (n.decimal, n.thousands) {
        (Some(d), Some(t)) => (d, t),
        (Some(one), None) | (None, Some(one)) => return Ok(one),
        (None, None) => return Err(unreadable("number", text, DISTANCE_HELP)),
    };
    let small = size < KM;
    let comma = text.contains(',');
    if !small && !comma {
        return Ok(decimal); // 42.195 km
    }
    let fits = |n: Number| (MIN_DISTANCE..=MAX_DISTANCE).contains(&n.times(size));
    // Nobody writes thousandths of a metre with a comma: 1,500 m is 1500 m.
    let used = match (fits(decimal) && !(small && comma), fits(thousands)) {
        (true, true) => {
            let (a, b) = (decimal.text(), thousands.text());
            return Err(format!("\"{text} {word}\" could be {a} {unit_name} or {b} {unit_name}. Write {a} {unit_name} or {b} {unit_name}."));
        }
        (true, false) => decimal,
        _ => thousands,
    };
    notes.push(format!("\"{text} {word}\" was read as {} {unit_name}.", used.text()));
    Ok(used)
}

const HOURS: [&str; 5] = ["h", "hr", "hrs", "hour", "hours"];
const MINUTES: [&str; 6] = ["min", "mins", "minute", "minutes", "m", "'"];
const SECONDS: [&str; 6] = ["s", "sec", "secs", "second", "seconds", "\""];

fn time_unit(word: &str) -> Option<u128> {
    if HOURS.contains(&word) {
        Some(HOUR)
    } else if MINUTES.contains(&word) {
        Some(60_000)
    } else if SECONDS.contains(&word) {
        Some(1000)
    } else {
        None
    }
}

/// "05.25" → 5250 ms.
fn seconds(s: &str) -> Option<(u128, bool)> {
    let (whole, fraction) = s.split_once(['.', ',']).unwrap_or((s, ""));
    if whole.len() != 2 || fraction.len() > 3 || (whole.len() != s.len() && fraction.is_empty()) {
        return None;
    }
    Some((Number::new(whole, fraction)?.times(1000), !fraction.is_empty()))
}

pub fn time(input: &str, notes: &mut Vec<String>) -> Result<Time, String> {
    let s = clean("time", input)?;
    read_time("time", &s, notes)
}

fn read_time(what: &str, s: &str, notes: &mut Vec<String>) -> Result<Time, String> {
    let lower = s.to_lowercase();
    let bad = || unreadable(what, s, if what == "pace" { PACE_HELP } else { TIME_HELP });
    let done = |ms, as_hours, fraction| Ok(Time { ms, as_hours, fraction, text: s.into() });
    if lower.contains(':') {
        let (head, word) = take(&lower, |c| c.is_ascii_digit() || matches!(c, ':' | '.' | ','));
        let word = word.trim();
        let label = if word.is_empty() { None } else { Some(time_unit(word).ok_or_else(bad)?) };
        let parts: Vec<&str> = head.split(':').collect();
        let (first, last) = (parts[0], parts[parts.len() - 1]);
        if !(2..=3).contains(&parts.len()) || !digits(first) || first.len() > 5 || label == Some(1000) {
            return Err(bad());
        }
        if parts[1..].iter().any(|p| take(p, |c| c.is_ascii_digit()).0.len() == 1) {
            return Err(format!("\"{s}\" is not clear: use two digits after each colon, as in 5:03 or 5:30."));
        }
        let first: u128 = first.parse().map_err(|_| bad())?;
        let (end, fraction) = seconds(last).ok_or_else(bad)?;
        let middle = if parts.len() == 3 { seconds(parts[1]).filter(|m| !m.1).ok_or_else(bad)?.0 } else { 0 };
        if end >= 60_000 || middle >= 60_000 {
            return Err(format!("In \"{s}\", the numbers after a colon must be below 60."));
        }
        if parts.len() == 3 {
            return done(first * HOUR + middle * 60 + end, None, fraction);
        }
        let hours = first * HOUR + end * 60;
        return match label {
            Some(HOUR) if fraction => Err(bad()),
            Some(HOUR) => done(hours, None, false),
            Some(_) => done(first * 60_000 + end, None, fraction),
            None => done(first * 60_000 + end, Some(hours).filter(|_| !fraction), fraction),
        };
    }
    let (mut rest, mut ms, mut previous, mut fraction) = (lower.as_str(), 0u128, None, false);
    while !rest.is_empty() {
        let (text, tail) = take(rest, |c| c.is_ascii_digit() || c == '.' || c == ',');
        let tail = tail.trim_start();
        let (mut word, mut tail) = take(tail, char::is_alphabetic);
        if word.is_empty() && tail.starts_with(['\'', '"']) {
            (word, tail) = tail.split_at(1);
        }
        let n = number(text).ok_or_else(bad)?;
        let size = match (word, previous) {
            // "1h30" and "5'30"
            ("", Some(p)) if tail.is_empty() && p > 1000 && text.len() == 2 => p / 60,
            ("", None) if tail.is_empty() && what == "pace" => {
                return Err(format!("The pace \"{s}\" needs a unit. {PACE_HELP}"))
            }
            ("", None) if tail.is_empty() => {
                return Err(format!("The {what} \"{s}\" needs a unit. Write {text} min or {text} s, or use the form 25:30 or 1:45:00."))
            }
            _ => time_unit(word).ok_or_else(bad)?,
        };
        let value = n.decimal.ok_or_else(bad)?;
        if n.thousands.is_some() && text.contains(',') {
            return Err(format!("\"{text}\" could be a decimal or a thousands comma. Write {} or {}.", text.replace(',', "."), text.replace(',', "")));
        }
        let amount = value.times(size);
        if previous.is_some_and(|p| size >= p || amount >= p) {
            return Err(bad());
        }
        if value.decimals > 0 {
            if !tail.trim().is_empty() {
                return Err(bad());
            }
            if size == 1000 {
                fraction = true;
            } else {
                decimal_time(text, word, value, size, amount, notes)?;
            }
        }
        ms += amount;
        previous = Some(size);
        rest = tail.trim_start().trim_start_matches(',').trim_start();
    }
    done(ms, None, fraction)
}

/// "5.30 min" is 5:30 to some and 5:18 to others; "5.5 min" is 5:30.
fn decimal_time(text: &str, word: &str, value: Number, size: u128, amount: u128, notes: &mut Vec<String>) -> Result<(), String> {
    let part = value.digits % 10u128.pow(value.decimals);
    if part == 0 {
        return Ok(());
    }
    let show = |ms: u128| {
        let s = (ms + 500) / 1000;
        if size == HOUR { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
    };
    if value.decimals == 2 && part < 60 {
        let other = value.digits / 100 * size + part * size / 60;
        return Err(format!("\"{text} {word}\" could be {} or {}. Write one of these.", show(other), show(amount)));
    }
    notes.push(format!("\"{text} {word}\" was read as a decimal number, which is {}.", show(amount)));
    Ok(())
}

pub fn pace(input: &str, notes: &mut Vec<String>) -> Result<Pace, String> {
    let s = clean("pace", input)?;
    let lower = s.to_lowercase().replace(" per ", "/");
    let bad = || unreadable("pace", &s, PACE_HELP);
    for (name, size) in [("mph", MILE), ("kph", KM), ("kmh", KM), ("kmph", KM)] {
        if let Some(n) = lower.strip_suffix(name) {
            return speed(n.trim_end(), size, HOUR).ok_or_else(bad);
        }
    }
    let Some((left, right)) = lower.split_once('/').map(|(l, r)| (l.trim(), r.trim())) else {
        // "8 minute mile"
        let word = lower.rsplit(|c: char| !c.is_alphabetic()).next().unwrap_or("");
        let before = lower.strip_suffix(word).unwrap_or("").trim();
        if let Some((size, _, miles)) = unit(word).filter(|u| u.0 >= KM && !before.is_empty()) {
            let t = read_time("pace", before, notes)?;
            return Ok(Pace { ms: t.ms, um: size, miles, fraction: t.fraction });
        }
        read_time("pace", &s, &mut Vec::new())?;
        return Err(format!("The pace \"{s}\" could be per km or per mile. Write {s}/km or {s}/mi."));
    };
    if let Some(per) = time_unit(right).filter(|_| right != "m") {
        let (n, word) = take_number(left);
        if word == "m" && per == HOUR {
            return Err(format!("\"{s}\" could be miles or metres per hour. Write {n} mph or {n} km/h."));
        }
        let (size, _, _) = unit(word).ok_or_else(bad)?;
        return speed(n, size, per).ok_or_else(bad);
    }
    let (n, word) = take_number(right);
    let (size, _, miles) = unit(word).ok_or_else(bad)?;
    let um = if n.is_empty() {
        if word == "m" {
            return Err(format!("In \"{s}\", m could be mile or metre. Write {left}/mi or {left}/km."));
        }
        size
    } else {
        // "/400m", "/1 km"
        if !digits(n) || n.len() > 5 {
            return Err(bad());
        }
        n.parse::<u128>().map_err(|_| bad())? * size
    };
    if left.is_empty() {
        return Err(bad());
    }
    let t = read_time("pace", left, notes)?;
    Ok(Pace { ms: t.ms, um, miles, fraction: t.fraction })
}

fn speed(n: &str, size: u128, per: u128) -> Option<Pace> {
    let r = number(n)?;
    // "12,500 km/h" has no sensible second reading, but is not clear either.
    if r.thousands.is_some() && n.contains(',') {
        return None;
    }
    Some(Pace { ms: per, um: r.decimal?.times(size), miles: size == MILE || size == YARD, fraction: false })
}
