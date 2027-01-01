//! Reads distances, times and paces as swimmers write them. Text that can mean two
//! things is an error that names both, or gives a note saying which one was used.
use crate::{Pool, HOUR, KM, M, MAX_CHARS, MAX_DISTANCE, MILE, MIN_DISTANCE, YARD};

pub struct Distance {
    pub um: u128,
    /// Show it in yards.
    pub yards: bool,
    /// The unit that a pace without one refers to: Some(true) is yards. None for miles.
    pub pace_yards: Option<bool>,
}

pub struct Time {
    pub ms: u128,
    /// For "1:05" without a unit: the reading as hours and minutes.
    pub as_hours: Option<u128>,
    /// Decimals of a second were entered.
    pub fraction: bool,
    pub text: String,
}

/// `ms` milliseconds for `um` micrometres.
pub struct Pace {
    pub ms: u128,
    pub um: u128,
    pub yards: bool,
    pub fraction: bool,
}

const DISTANCE_HELP: &str = "Write a number and a unit (m, yd, km or mi), such as 1500 m, 1650 yd or 2.4 mi, or 64 lengths if you choose the pool.";
const TIME_HELP: &str = "Write minutes:seconds such as 6:40 or 1:05.3, hours:minutes:seconds such as 1:05:00, or units such as 58.5 s or 25 min.";
const PACE_HELP: &str = "Write a time per 100 such as 1:40/100m or 1:30/100yd, or a speed such as 1.2 m/s or 3.5 km/h.";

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

struct Unit {
    um: u128,
    name: &'static str,
    yards: bool,
}

/// A length unit; "length" is one length of the chosen pool.
fn unit(word: &str, pool: Option<Pool>) -> Result<Option<Unit>, String> {
    let (um, name, yards) = match word.to_lowercase().as_str() {
        "km" | "kms" | "k" | "kilometer" | "kilometers" | "kilometre" | "kilometres" => (KM, "km", false),
        "m" | "meter" | "meters" | "metre" | "metres" => (M, "m", false),
        "mi" | "mile" | "miles" => (MILE, "mi", true),
        "yd" | "yds" | "y" | "yard" | "yards" => (YARD, "yd", true),
        "length" | "lengths" => match pool {
            Some(p) => (p.um, "lengths", p.yards),
            None => return Err("Choose the pool to use lengths: 25yd, 25m or 50m.".into()),
        },
        "lap" | "laps" => return Err("A lap can be one length of the pool or two (there and back). Write the number of lengths, such as 64 lengths, or the distance, such as 1600 m.".into()),
        _ => return Ok(None),
    };
    Ok(Some(Unit { um, name, yards }))
}

pub fn distance(input: &str, pool: Option<Pool>, notes: &mut Vec<String>) -> Result<Distance, String> {
    let s = clean("distance", input)?;
    if matches!(s.to_lowercase().as_str(), "mile" | "the mile" | "a mile") {
        return Err(format!("\"{s}\" could be 1650 yd (the mile in a yard pool), 1500 m (the metric mile) or a full mile of 1760 yd. Write 1650 yd, 1500 m or 1 mi."));
    }
    let bad = || unreadable("distance", &s, DISTANCE_HELP);
    let (mut rest, mut um, mut first, mut parts, mut smallest) = (s.as_str(), 0u128, None, 0, u128::MAX);
    while !rest.is_empty() {
        let (text, tail) = take_number(rest);
        let (word, tail) = take(tail, char::is_alphabetic);
        let n = number(text).ok_or_else(bad)?;
        if (word.eq_ignore_ascii_case("x") || tail.starts_with(['×', '*'])) && parts == 0 {
            return Err(format!("\"{s}\" looks like a set. Enter the distance of one swim, such as 100 m."));
        }
        let bare = word.is_empty() && tail.is_empty() && parts == 0;
        let u = match (bare, pool) {
            (true, Some(p)) => {
                if p.yards { Unit { um: YARD, name: "yd", yards: true } } else { Unit { um: M, name: "m", yards: false } }
            }
            (true, None) => return Err(format!("The distance \"{s}\" needs a unit. Write {text} m or {text} yd, or choose the pool.")),
            _ => unit(word, pool)?.ok_or_else(bad)?,
        };
        // "1 km 500 m": each unit must be smaller than the one before.
        if u.um >= smallest || (u.name == "lengths" && (parts > 0 || !tail.trim().is_empty())) {
            return Err(bad());
        }
        smallest = u.um;
        let noted = notes.len();
        let value = pick(&n, text, word, &u, notes)?;
        let part = value.times(u.um);
        if word == "M" && part < 50 * M {
            return Err(format!("\"{text} M\" could be miles or metres. Write {text} mi or {text} m."));
        }
        if noted == notes.len() && (bare || word == "M" || text.contains(' ')) {
            notes.push(format!("The distance \"{}\" was read as {} {}.", format!("{text} {word}").trim_end(), value.text(), u.name));
        }
        um += part;
        let name = u.name;
        first.get_or_insert(u);
        parts += 1;
        rest = tail.trim_start();
        if parts == 1 && rest.is_empty() && name == "m" && (MIN_DISTANCE..25 * M).contains(&um) {
            notes.push(format!("m was read as metres. Write {} mi for miles.", value.text()));
        }
    }
    let first = first.ok_or_else(bad)?;
    if um == 0 {
        return Err("The distance must be above 0.".into());
    }
    if um < MIN_DISTANCE {
        let hint = if smallest == M { " m means metres; write mi for miles." } else { "" };
        return Err(format!("The distance \"{s}\" is below the limit of 10 m.{hint}"));
    }
    if um > MAX_DISTANCE {
        return Err(format!("The distance \"{s}\" is above the limit of 200 km."));
    }
    if um == MILE && first.name == "mi" {
        notes.push("1 mi was used as a full mile, 1609.344 m or 1760 yd. The mile in a yard pool is 1650 yd, and the metric mile is 1500 m.".into());
    }
    Ok(Distance { um, yards: first.yards, pace_yards: Some(first.yards).filter(|_| first.name != "mi") })
}

/// Settles "1,500" and "1.500".
fn pick(n: &Reading, text: &str, word: &str, u: &Unit, notes: &mut Vec<String>) -> Result<Number, String> {
    let (decimal, thousands) = match (n.decimal, n.thousands) {
        (Some(d), Some(t)) => (d, t),
        (Some(one), None) | (None, Some(one)) => return Ok(one),
        (None, None) => return Err(unreadable("number", text, DISTANCE_HELP)),
    };
    let small = u.um < KM;
    let comma = text.contains(',');
    if !small && !comma {
        return Ok(decimal); // 3.862 km
    }
    let fits = |n: Number| (MIN_DISTANCE..=MAX_DISTANCE).contains(&n.times(u.um));
    // Nobody writes thousandths of a metre with a comma: 1,500 m is 1500 m.
    let used = match (fits(decimal) && !(small && comma), fits(thousands)) {
        (true, true) => {
            let (a, b, name) = (decimal.text(), thousands.text(), u.name);
            return Err(format!("\"{}\" could be {a} {name} or {b} {name}. Write {a} {name} or {b} {name}.", format!("{text} {word}").trim_end()));
        }
        (true, false) => decimal,
        _ => thousands,
    };
    notes.push(format!("The distance \"{}\" was read as {} {}.", format!("{text} {word}").trim_end(), used.text(), u.name));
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

pub fn time(what: &str, input: &str, notes: &mut Vec<String>) -> Result<Time, String> {
    let s = clean(what, input)?;
    read_time(what, &s, notes)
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
            return Err(format!("\"{s}\" is not clear: use two digits after each colon, as in 1:05 or 1:50."));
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
    // Some result lists use points only: 1.05.32.
    if let [a, b, c] = lower.split('.').collect::<Vec<_>>()[..] {
        if [a, b, c].iter().all(|p| digits(p) && p.len() <= 2) {
            return Err(format!("\"{s}\" is not clear. Write {a}:{b}.{c} for minutes, seconds and hundredths, or {a}:{b}:{c} for hours, minutes and seconds."));
        }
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
            // "1h30" and "1'40"
            ("", Some(p)) if tail.is_empty() && p > 1000 && text.len() == 2 => p / 60,
            ("", None) if tail.is_empty() => return Err(no_time_unit(what, s, text, &n)),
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

/// "6.40" is usually 6:40, "58.50" usually seconds, and "400" can be anything.
fn no_time_unit(what: &str, s: &str, text: &str, n: &Reading) -> String {
    let colon = match (text.split_once(['.', ',']), n.decimal) {
        (Some((whole, part)), Some(d)) if d.decimals == 2 && !whole.is_empty() && d.digits % 100 < 60 => {
            format!("{whole}:{part} for {whole} min {} s, or ", d.digits % 100)
        }
        _ => String::new(),
    };
    let min = if text.contains(['.', ',']) { String::new() } else { format!(" or {text} min") };
    format!("The {what} \"{s}\" needs a colon or a unit. Write {colon}{text} s for seconds{min}.")
}

/// "1.05 min" is 1:05 to some and 1:03 to others; "1.5 min" is 1:30.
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

/// `yards` is the unit of the pool or the distance, for a pace without one.
pub fn pace(input: &str, pool: Option<Pool>, yards: Option<bool>, notes: &mut Vec<String>) -> Result<Pace, String> {
    let s = clean("pace", input)?;
    let lower = s.to_lowercase().replace(" per ", "/");
    let bad = || unreadable("pace", &s, PACE_HELP);
    for (name, size) in [("mph", MILE), ("kph", KM), ("kmh", KM), ("kmph", KM)] {
        if let Some(n) = lower.strip_suffix(name) {
            return speed(n.trim_end(), size, HOUR).ok_or_else(bad);
        }
    }
    let (left, right) = lower.split_once('/').map_or((lower.as_str(), "100"), |(l, r)| (l.trim(), r.trim()));
    if let Some(per) = time_unit(right).filter(|_| right != "m") {
        let (n, word) = take_number(left);
        if word == "m" && per == HOUR {
            return Err(format!("\"{s}\" could be miles or metres per hour. Write {n} mph for miles per hour, or use km/h or m/s."));
        }
        let u = unit(word, None)?.ok_or_else(bad)?;
        return speed(n, u.um, per).ok_or_else(bad);
    }
    let (n, word) = take_number(right);
    if left.is_empty() || !(n.is_empty() || (digits(n) && n.len() <= 5)) {
        return Err(bad());
    }
    let count: u128 = if n.is_empty() { 1 } else { n.parse().map_err(|_| bad())? };
    let mut read = Vec::new();
    let t = read_time("pace", left, &mut read)?;
    let u = if word.is_empty() && !n.is_empty() {
        let yards = yards.ok_or_else(|| format!("The pace \"{s}\" could be per {n} m or per {n} yd. Write {left}/{n}m or {left}/{n}yd."))?;
        let name = if yards { "yd" } else { "m" };
        read.push(format!("The pace \"{s}\" was read as {left} per {n} {name}."));
        Unit { um: if yards { YARD } else { M }, name, yards }
    } else {
        unit(word, pool)?.ok_or_else(bad)?
    };
    if n.is_empty() && matches!(u.name, "m" | "yd") {
        return Err(format!("The pace \"{s}\" is a time for 1 {0}. Write {left}/100{0} for a pace per 100 {0}.", u.name));
    }
    notes.append(&mut read);
    Ok(Pace { ms: t.ms, um: count * u.um, yards: u.yards, fraction: t.fraction })
}

fn speed(n: &str, size: u128, per: u128) -> Option<Pace> {
    let r = number(n)?;
    // "1,250 m/s" is not clear.
    if r.thousands.is_some() && n.contains(',') {
        return None;
    }
    Some(Pace { ms: per, um: r.decimal?.times(size), yards: size == MILE || size == YARD, fraction: false })
}
