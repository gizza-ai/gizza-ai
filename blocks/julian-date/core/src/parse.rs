//! Reads one value: a JD or MJD, a date with or without a time, or "now".

use super::calendar::{iso, weekday, Calendar, Date, FIRST_GREGORIAN_DAY, WEEKDAYS};
use super::{clock, moment, ms_of, range, Mode, NumberType, Options, Order, DAY_MS, JD_UNIT, MIN_PLAIN_JD, MJD_OFFSET};

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November",
    "December",
];

pub enum Entered {
    /// A JD, or an MJD, in units of 1e-8 days.
    Number { mjd: bool, units: i64, notes: Vec<String> },
    /// Milliseconds from JD -0.5, in UT.
    Moment { ms: i64, has_time: bool, notes: Vec<String> },
    Now,
}

/// Full-width characters, as typed with an East Asian keyboard, to ASCII, and
/// typographic minus signs, apostrophes and spaces to plain ones.
pub fn narrow(c: char) -> char {
    match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        '\u{2010}'..='\u{2013}' | '\u{2212}' => '-',
        '\u{2019}' => '\'',
        '\u{A0}' | '\u{202F}' | '\u{2009}' | '\u{3000}' => ' ',
        _ => c,
    }
}

pub fn trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || matches!(c, '\u{FEFF}' | '\u{200B}' | '\u{200E}' | '\u{200F}'))
}

/// The value for an error message, shortened if it is long.
pub fn quote(s: &str) -> String {
    let mut short: String = s.chars().take(40).collect();
    if short.len() < s.len() {
        short.push('…');
    }
    format!("{short:?}")
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

pub fn parse(item: &str, options: Options) -> Result<Entered, String> {
    if item.eq_ignore_ascii_case("now") {
        return Ok(Entered::Now);
    }
    if let Some(number) = number(item, options)? {
        return Ok(number);
    }
    let (head, time) = split_time(item)?;
    let (day, day_fraction_ms, mut notes) = date(item, head, options, time.is_some())?;
    if time.is_some() && day_fraction_ms.is_some() {
        return Err(format!("{} has a day with decimals and a time. Enter only one of them.", quote(item)));
    }
    let Some((time_ms, offset)) = time else {
        let has_time = day_fraction_ms.is_some();
        return Ok(Entered::Moment { ms: day * DAY_MS + day_fraction_ms.unwrap_or(0), has_time, notes });
    };
    let ms = day * DAY_MS + time_ms - offset * 60_000;
    if offset != 0 {
        let (d, t) = moment(ms, options.mode);
        let sign = if offset < 0 { '-' } else { '+' };
        let (h, m) = (offset.abs() / 60, offset.abs() % 60);
        notes.push(format!("Converted from {} at UTC{sign}{h:02}:{m:02} to {} {t} UT.", clock(time_ms), iso(d)));
    }
    Ok(Entered::Moment { ms, has_time: true, notes })
}

// ---- Numbers ----

/// Takes off "JD", "JDN" or "MJD" before or after the number.
fn label(item: &str) -> Option<(bool, &str)> {
    for (name, mjd) in [("MJD", true), ("JDN", false), ("JD", false)] {
        if item.get(..name.len()).is_some_and(|s| s.eq_ignore_ascii_case(name)) {
            let rest = item.get(name.len()..)?;
            return Some((mjd, trim(rest.trim_start_matches([' ', ':', '=']))));
        }
        let start = item.len().checked_sub(name.len()).unwrap_or(item.len());
        if item.get(start..).is_some_and(|s| s.eq_ignore_ascii_case(name)) {
            return Some((mjd, trim(item.get(..start)?)));
        }
    }
    None
}

/// The digits before and after the decimal point of a plain number.
fn plain(s: &str) -> Option<(bool, &str, &str)> {
    let unsigned = s.strip_prefix(['-', '+']).unwrap_or(s);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    let ok = |part: &str| part.is_empty() || all_digits(part);
    (ok(whole) && ok(fraction) && whole.len() + fraction.len() > 0).then_some((s.starts_with('-'), whole, fraction))
}

/// 2,451,545.5 without its separators. It needs two of them: 60,310 could be 60.31.
fn ungroup(s: &str) -> Option<String> {
    let (whole, fraction) = s.split_once('.').map_or((s, None), |(w, f)| (w, Some(f)));
    let separator = whole.chars().find(|c| matches!(c, ',' | ' ' | '\''))?;
    let groups: Vec<&str> = whole.trim_start_matches(['-', '+']).split(separator).collect();
    let (first, rest) = groups.split_first()?;
    let grouped = all_digits(first) && first.len() <= 3 && rest.iter().all(|g| all_digits(g) && g.len() == 3);
    let fraction_ok = fraction.map_or(true, all_digits);
    (grouped && rest.len() >= 2 && fraction_ok).then(|| s.replace(separator, ""))
}

fn number(item: &str, options: Options) -> Result<Option<Entered>, String> {
    let q = quote(item);
    let labelled = label(item);
    let text = labelled.map_or(item, |(_, rest)| rest);
    let ungrouped = ungroup(text);
    let text = ungrouped.as_deref().unwrap_or(text);
    let Some((negative, whole, fraction)) = plain(text) else {
        let unsigned = text.trim_start_matches(['-', '+']);
        if unsigned.contains(['e', 'E']) && unsigned.starts_with(|c: char| c.is_ascii_digit()) && text.parse::<f64>().is_ok() {
            return Err(format!("{q} is in scientific notation, which can hide digits. Write the number in full, such as 2451545."));
        }
        let commas = text.contains([',', '\'']) && unsigned.chars().all(|c| c.is_ascii_digit() || " ,.'".contains(c));
        let groups: Vec<&str> = unsigned.split('.').collect();
        let dots = groups.len() > 2 && groups.iter().skip(1).all(|g| all_digits(g) && g.len() == 3);
        if commas || dots || labelled.is_some() {
            return Err(format!(
                "{q} is not a single plain number. Write a Julian Date with a dot for decimals and without thousands separators, such as 2451545.5. Put several values on separate lines, or separate them with semicolons."
            ));
        }
        return Ok(None);
    };

    let whole = whole.trim_start_matches('0');
    if whole.len() > 7 {
        return Err(too_large(item, whole, negative));
    }
    // Digits after the eighth decimal are rounded away: a double cannot hold many more.
    let digit = |i: usize| fraction.as_bytes().get(i).map_or(0, |b| i64::from(b - b'0'));
    let decimals = (0..8).fold(0, |n, i| n * 10 + digit(i)) + i64::from(digit(8) >= 5);
    let days: i64 = if whole.is_empty() { 0 } else { whole.parse().map_err(|_| too_large(item, whole, negative))? };
    let units = (days * JD_UNIT + decimals) * if negative { -1 } else { 1 };

    let mjd = match (labelled, options.number) {
        (Some((mjd, _)), _) => mjd,
        (None, NumberType::Mjd) => true,
        (None, NumberType::Jd) => false,
        (None, NumberType::Auto) if days < MIN_PLAIN_JD => return Err(small_number(text, units, options.mode)),
        (None, NumberType::Auto) => false,
    };
    let mut notes = Vec::new();
    if ungrouped.is_some() {
        notes.push(format!("Read as the single number {text}."));
    }
    if labelled.is_none() && !negative {
        if mjd && days >= MIN_PLAIN_JD {
            notes.push(format!("Read as an MJD, but the number is large enough to be a full JD. For that, enter JD {text}."));
        }
        // 2024060 is day 60 of 2024 in what logistics and food packing call a Julian date.
        let (year, day) = (days / 1000, days % 1000);
        if !mjd && decimals == 0 && (1900..=2199).contains(&year) && (1..=366).contains(&day) {
            notes.push(format!("Read as an astronomical Julian Date. If you mean day {day} of the year {year}, enter {year}-{day:03}."));
        }
    }
    Ok(Some(Entered::Number { mjd, units, notes }))
}

fn too_large(item: &str, digits: &str, negative: bool) -> String {
    let hint = match digits.len() {
        8 if !negative => compact_date(digits).map(|d| format!(" If it is the date {d}, enter {d}.")).unwrap_or_default(),
        10 | 13 if !negative => " It could be a Unix timestamp, which counts seconds or milliseconds from 1970.".into(),
        _ => String::new(),
    };
    format!("{} is out of range. {}{hint}", quote(item), range())
}

/// "20240131" as 2024-01-31, if that is a date.
fn compact_date(digits: &str) -> Option<String> {
    let n: i64 = digits.parse().ok()?;
    let date = (n / 10_000, n / 100 % 100, n % 100);
    ((1000..=2999).contains(&date.0) && Calendar::Gregorian.has(date)).then(|| iso(date))
}

/// 60310 could be a JD or an MJD. The error shows both readings.
fn small_number(text: &str, units: i64, mode: Mode) -> String {
    let show = |jd: i64| {
        // To the minute, rounded down: this is only to recognise the right one.
        let (d, t) = moment(ms_of(jd), mode);
        let t: String = t.chars().take(5).collect();
        format!("{} {t} UT", iso(d))
    };
    let days = units / JD_UNIT;
    let whole = units % JD_UNIT == 0;
    let hint = if whole && (1000..=2999).contains(&days) {
        format!(" If {days} is a year, enter a full date such as {days}-01-31.")
    } else if whole && (1000..50_000).contains(&days) && (1..=366).contains(&(days % 1000)) {
        format!(" If it is a two-digit year and a day of the year, enter it as 20{:02}-{:03}.", days / 1000, days % 1000)
    } else {
        String::new()
    };
    format!(
        "{} could be a Julian Date ({}) or a Modified Julian Date ({}). Enter JD {text} or MJD {text}, or set the number type (number_type) to jd or mjd.{hint}",
        quote(text),
        show(units),
        show(units + MJD_OFFSET)
    )
}

// ---- Time of day ----

/// The time of day in milliseconds and its UTC offset in minutes.
type Time = (i64, i64);

/// The text before the time, and the time.
fn split_time(item: &str) -> Result<(&str, Option<Time>), String> {
    let q = quote(item);
    let Some(colon) = item.find(':') else { return Ok((item, None)) };
    let head = item.get(..colon).unwrap_or_default().trim_end_matches(|c: char| c.is_ascii_digit());
    let tail = item.strip_prefix(head).unwrap_or(item);
    let date = head.trim_end_matches([' ', ',']);
    if date.is_empty() {
        return Err(format!("{q} has no date before the time. Write the date first, such as 2000-01-01 12:00."));
    }
    let after_t = date.strip_suffix(['T', 't']).filter(|d| d.ends_with(|c: char| c.is_ascii_digit()));
    if date.len() == head.len() && after_t.is_none() {
        return Err(format!(
            "{q} cannot be read. Write a date and time as 2000-01-01 12:00. A UTC offset needs a time before it, as in 2000-01-01 12:00+02:00."
        ));
    }
    let bad = || format!("{q} has a time that cannot be read. Write it as 14:30, 14:30:15 or 2:30 PM, in UT or followed by a UTC offset such as +02:00.");

    let clock_len = tail.find(|c: char| !(c.is_ascii_digit() || c == ':' || c == '.')).unwrap_or(tail.len());
    let (clock, suffix) = tail.split_at(clock_len);
    let parts: Vec<&str> = clock.split(':').collect();
    let (h, m, s) = match parts[..] {
        [h, m] => (h, m, "00"),
        [h, m, s] => (h, m, s),
        _ => return Err(bad()),
    };
    let (s, fraction) = match s.split_once('.') {
        Some((s, f)) if all_digits(f) => (s, f),
        Some(_) => return Err(bad()),
        None => (s, ""),
    };
    if ![h, m, s].iter().all(|p| all_digits(p)) || h.len() > 2 || m.len() != 2 || s.len() != 2 {
        return Err(bad());
    }
    let n = |p: &str| p.parse::<i64>().unwrap_or(99);
    let (mut h, m, s) = (n(h), n(m), n(s));

    let lower = trim(suffix).to_ascii_lowercase();
    let mut zone = lower.as_str();
    for (names, pm) in [(["am", "a.m."], false), (["pm", "p.m."], true)] {
        if let Some(rest) = names.iter().find_map(|name| zone.strip_prefix(name)) {
            if !(1..=12).contains(&h) {
                return Err(format!("{q}: with AM or PM, the hour must be from 1 to 12."));
            }
            h = h % 12 + if pm { 12 } else { 0 };
            zone = rest.trim_start();
            break;
        }
    }
    if s == 60 {
        return Err(format!("{q} is a leap second, which has no Julian Date of its own in UT. Enter 23:59:59 or 00:00:00 of the next day."));
    }
    if h == 24 {
        return Err(format!("{q}: write 24:00 as 00:00 of the next day."));
    }
    if h > 23 || m > 59 || s > 59 {
        return Err(bad());
    }
    let millis = (0..3).fold(0, |n, i| n * 10 + fraction.as_bytes().get(i).map_or(0, |b| i64::from(b - b'0')));
    let offset = offset(zone).ok_or_else(|| {
        format!(
            "{q} has {} after the time, which cannot be read. Leave it out for UT, or write a UTC offset from -14:00 to +14:00, such as -05:00. Time zone names other than UT, UTC, GMT and Z are not accepted.",
            quote(trim(suffix))
        )
    })?;
    Ok((date, Some((((h * 60 + m) * 60 + s) * 1000 + millis, offset))))
}

/// "", "z", "utc", "+02:00", "utc+2", "-0530" in minutes.
fn offset(zone: &str) -> Option<i64> {
    let rest = ["utc", "ut1", "ut", "gmt", "z"].iter().find_map(|name| zone.strip_prefix(name)).unwrap_or(zone);
    if rest.is_empty() {
        return Some(0);
    }
    let sign = match rest.chars().next() {
        Some('+') => 1,
        Some('-') => -1,
        _ => return None,
    };
    let digits = rest.get(1..)?;
    let (h, m) = match digits.split_once(':') {
        Some((h, m)) if m.len() == 2 => (h, m),
        Some(_) => return None,
        None if digits.len() == 4 => (digits.get(..2)?, digits.get(2..)?),
        None => (digits, "00"),
    };
    if !all_digits(h) || !all_digits(m) || h.len() > 2 {
        return None;
    }
    let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
    (m < 60 && h * 60 + m <= 14 * 60).then_some(sign * (h * 60 + m))
}

// ---- Dates ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Era {
    Bc,
    Ad,
}

struct Number {
    digits: String,
    negative: bool,
    /// What stands before it: '-', '/', '.' or a space.
    separator: char,
    /// Only a dot stands between it and the number before it.
    after_point: bool,
}

impl Number {
    fn len(&self) -> usize {
        self.digits.len()
    }
    /// Large enough to fail every check if it does not fit.
    fn value(&self) -> i64 {
        self.digits.parse::<i64>().unwrap_or(i64::MAX).min(1_000_000)
    }
    /// It cannot be a day or a two-digit year.
    fn is_year(&self) -> bool {
        self.negative || self.len() >= 3
    }
}

/// The parts of a date.
#[derive(Default)]
struct Parts {
    numbers: Vec<Number>,
    /// A month name, and how many numbers come before it.
    month: Option<(i64, usize)>,
    weekday: Option<&'static str>,
    /// The era, and which number of a date with a month name is its year.
    era: Option<(Era, usize)>,
}

fn unreadable(item: &str) -> String {
    format!(
        "{} cannot be read as one Julian Date or one calendar date. Write a date as 2000-01-31, 31 Jan 2000 or 44 BC March 15, with an optional time such as 12:00, and a Julian Date as 2451545.5. Put several values on separate lines, or separate them with semicolons.",
        quote(item)
    )
}

fn incomplete(item: &str) -> String {
    format!(
        "{} is not a full date. Enter the day, the month and a year of four digits, such as 2024-01-31. Write early years as 0033 or 33 AD.",
        quote(item)
    )
}

fn find_name(names: &[&'static str], word: &str) -> Option<usize> {
    let word = word.to_ascii_lowercase();
    // "Sept", "Tues" and "Thurs" are common, so any start of the name from 3 letters on will do.
    names.iter().position(|name| word.len() >= 3 && name.to_ascii_lowercase().starts_with(&word))
}

fn split(item: &str, head: &str, has_time: bool) -> Result<Parts, String> {
    let bad = || unreadable(item);
    let mut parts = Parts::default();
    let mut separator = None;
    let mut after_space = true;
    // Since the last number.
    let mut spaces = false;
    let mut chars = head.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let next = chars.peek().map(|(_, c)| *c);
        let before_digit = next.is_some_and(|c| c.is_ascii_digit());
        if c == ' ' || c == ',' {
            after_space = true;
            spaces = true;
        } else if c == '+' && at == 0 && before_digit {
            // +2024-01-31
        } else if c.is_ascii_digit() || (c == '-' && before_digit && after_space && separator.is_none()) {
            let negative = c == '-';
            let mut digits = String::new();
            if !negative {
                digits.push(c);
            }
            while let Some((_, d)) = chars.next_if(|(_, c)| c.is_ascii_digit()) {
                digits.push(d);
            }
            let separator = separator.take().unwrap_or(' ');
            parts.numbers.push(Number { digits, negative, separator, after_point: separator == '.' && !spaces });
            after_space = false;
            spaces = false;
        } else if matches!(c, '-' | '/' | '.') {
            // One separator, after a number or a month.
            if separator.is_some() || parts.numbers.is_empty() && parts.month.is_none() || next.is_none() {
                return Err(bad());
            }
            separator = Some(c);
            after_space = false;
        } else if c.is_alphabetic() {
            let mut word = String::from(c);
            let mut part = 1;
            while let Some((_, w)) = chars.next_if(|(_, c)| c.is_alphabetic() || *c == '.') {
                if w != '.' {
                    word.push(w);
                    part += 1;
                } else if part == 1 && chars.peek().is_some_and(|(_, c)| c.is_alphabetic()) {
                    // B.C.
                    part = 0;
                } else {
                    break;
                }
            }
            let glued = !after_space && separator.is_none();
            separator = None;
            after_space = false;
            word_into(&mut parts, &word, glued, has_time).ok_or_else(bad)?;
        } else {
            return Err(bad());
        }
    }
    if separator.is_some() || parts.numbers.is_empty() {
        return Err(bad());
    }
    Ok(parts)
}

/// None if the word has no place in a date.
fn word_into(parts: &mut Parts, word: &str, glued: bool, has_time: bool) -> Option<()> {
    let count = parts.numbers.len();
    let lower = word.to_ascii_lowercase();
    let era = match lower.as_str() {
        "bc" | "bce" => Some(Era::Bc),
        "ad" | "ce" => Some(Era::Ad),
        "st" | "nd" | "rd" | "th" if glued && count > 0 => return Some(()),
        "of" | "the" if parts.month.is_none() => return Some(()),
        "t" if has_time && count > 0 => return Some(()),
        "z" | "ut" | "ut1" | "utc" | "gmt" if !has_time && count > 1 => return Some(()),
        _ => None,
    };
    if era.is_some() {
        let twice = parts.era.is_some();
        // "44 BC March 15" and "15 March 44 BC", but "AD 44 March 15" and "15 March AD 44".
        let year = if count == 1 && parts.month.is_some() { 1 } else { count.saturating_sub(1) };
        parts.era = era.map(|era| (era, year));
        return (!twice).then_some(());
    }
    if let Some(month) = find_name(&MONTHS, word).filter(|_| parts.month.is_none()) {
        parts.month = Some((month as i64 + 1, count));
        return Some(());
    }
    if parts.weekday.is_none() {
        parts.weekday = Some(WEEKDAYS[find_name(&WEEKDAYS, word)?]);
        return Some(());
    }
    None
}

/// The Julian Day Number of the date, the part of the day in milliseconds if the
/// day has decimals, and notes.
fn date(item: &str, head: &str, options: Options, has_time: bool) -> Result<(i64, Option<i64>, Vec<String>), String> {
    let q = quote(item);
    let mut parts = split(item, head, has_time)?;
    let mut notes = Vec::new();

    // Astronomers write 1957 October 4.81. In 4.10.1957 the dots separate.
    let decimals = match (parts.month, &parts.numbers[..]) {
        (Some(_), [a, b, c]) => b.after_point.then_some(1).or(c.after_point.then_some(2)).filter(|i| {
            // Not across the month name.
            parts.month.is_some_and(|(_, before)| before != *i) && !(a.negative && *i == 1)
        }),
        (None, [_, b, c, d]) if d.after_point && b.separator != '.' && c.separator != '.' => Some(3),
        _ => None,
    };
    let mut part = None;
    if let Some(i) = decimals {
        let digits = parts.numbers.remove(i).digits;
        // Digits after the fifteenth are far below a millisecond.
        let digits: String = digits.chars().take(15).collect();
        let fraction: f64 = format!("0.{digits}").parse().unwrap_or(0.0);
        part = Some((i, (fraction * DAY_MS as f64).round() as i64));
        if let Some((_, before)) = parts.month.as_mut().filter(|(_, before)| *before > i) {
            *before -= 1;
        }
        if let Some((_, year)) = parts.era.as_mut().filter(|(_, year)| *year >= i) {
            *year -= 1;
        }
    }

    if let (None, None, [year, day]) = (parts.month, parts.era, &parts.numbers[..]) {
        // ISO 8601: 2024-060
        if (year.len() == 4) && day.len() == 3 && day.separator == '-' && !day.negative {
            let year = signed_year(item, year, None)?;
            let (n, date) = ordinal(item, year, day.value(), options.mode)?;
            check_weekday(item, &parts, n, date)?;
            notes.push(format!("Read as day {} of the year {year}, which is {}.", day.value(), iso(date)));
            notes.extend(calendar_note(date, n, options.mode));
            return Ok((n, None, notes));
        }
    }

    let (year_at, month, day_at) = arrange(item, &parts, options.order)?;
    let day = &parts.numbers[day_at];
    if part.is_some_and(|(i, _)| i != day_at + 1) || day.negative {
        return Err(unreadable(item));
    }
    let year = signed_year(item, &parts.numbers[year_at], parts.era.map(|(era, _)| era))?;
    let date = (year, month, day.value());
    let n = resolve(item, date, options.mode)?;
    check_weekday(item, &parts, n, date)?;
    notes.extend(calendar_note(date, n, options.mode));
    if parts.numbers.iter().any(|n| n.negative) && year == 0 {
        return Err(format!("{q}: write year 0 without a minus sign, or as 1 BC."));
    }
    Ok((n, part.map(|(_, ms)| ms), notes))
}

fn calendar_note(date: Date, n: i64, mode: Mode) -> Option<String> {
    if mode != Mode::Historical || n >= FIRST_GREGORIAN_DAY {
        return None;
    }
    let gregorian = if Calendar::Gregorian.has(date) {
        format!(" If you mean {} in the Gregorian calendar, set the calendar to gregorian.", iso(date))
    } else {
        String::new()
    };
    Some(format!("Read as a date in the Julian calendar, which was used before 1582-10-15.{gregorian}"))
}

fn check_weekday(item: &str, parts: &Parts, n: i64, date: Date) -> Result<(), String> {
    match parts.weekday {
        Some(entered) if entered != weekday(n) => Err(format!(
            "{}: {} is a {}, not a {entered}. Correct the date, or leave out the weekday.",
            quote(item),
            iso(date),
            weekday(n)
        )),
        _ => Ok(()),
    }
}

/// The index of the year, the month, and the index of the day.
fn arrange(item: &str, parts: &Parts, order: Order) -> Result<(usize, i64, usize), String> {
    let numbers = &parts.numbers[..];
    let era = parts.era.is_some();
    // Two JDs, perhaps.
    if parts.month.is_none() && !era && numbers.len() == 2 && numbers.iter().all(|n| n.len() > 4) {
        return Err(unreadable(item));
    }
    if let Some((month, before)) = parts.month {
        let [a, b] = numbers else {
            return Err(if numbers.len() < 2 { incomplete(item) } else { unreadable(item) });
        };
        let era_year = parts.era.map(|(_, year)| year);
        let with_year = |year: usize| if year == 0 { (0, month, 1) } else { (1, month, 0) };
        return match (era_year, before) {
            (Some(year), _) => Ok(with_year(year)),
            // January 31, 2024
            (None, 0) if b.is_year() => Ok((1, month, 0)),
            (None, 1) if a.is_year() => Ok((0, month, 1)),
            (None, 1) if b.is_year() => Ok((1, month, 0)),
            (None, 2) => Err(unreadable(item)),
            _ => Err(incomplete(item)),
        };
    }
    let [a, b, c] = numbers else {
        return Err(if numbers.len() < 3 { incomplete(item) } else { unreadable(item) });
    };
    if b.separator != c.separator || b.len() > 2 || b.negative || c.negative {
        return Err(unreadable(item));
    }
    let is_year = |n: &Number| n.is_year() || (era && n.value() > 31);
    if is_year(a) {
        return if c.len() <= 2 { Ok((0, b.value(), 2)) } else { Err(unreadable(item)) };
    }
    if !is_year(c) {
        return Err(if era {
            format!("It is not clear which number in {} is the year. Write the month as a name, such as 10 March 15 BC.", quote(item))
        } else {
            incomplete(item)
        });
    }
    if b.separator == ' ' {
        return Err(unreadable(item));
    }
    let (month_first, day_first) = ((2, a.value(), 1), (2, b.value(), 0));
    match order {
        Order::MonthFirst => Ok(month_first),
        Order::DayFirst => Ok(day_first),
        Order::Auto if a.value() > 12 => Ok(day_first),
        Order::Auto if b.value() > 12 || a.value() == b.value() => Ok(month_first),
        Order::Auto => {
            let year = signed_year(item, c, parts.era.map(|(era, _)| era))?;
            Err(format!(
                "{} could be {} or {}. Enter one of those, or set the order (date_order) to mdy for month first or dmy for day first.",
                quote(item),
                iso((year, a.value(), b.value())),
                iso((year, b.value(), a.value()))
            ))
        }
    }
}

/// The astronomical year: 1 BC is 0, 2 BC is -1.
fn signed_year(item: &str, year: &Number, era: Option<Era>) -> Result<i64, String> {
    let q = quote(item);
    let value = year.value();
    if era.is_some() && year.negative {
        return Err(format!("{q} has a minus sign and an era. Use one of them: 44 BC is the year -43."));
    }
    if era.is_some() && value == 0 {
        return Err(format!("{q}: there is no year 0 BC or AD. 1 BC is followed by AD 1. Without BC or AD, 0000 is 1 BC."));
    }
    let value = match era {
        Some(Era::Bc) => 1 - value,
        _ if year.negative => -value,
        _ => value,
    };
    if value.abs() > 9999 {
        return Err(format!("{q}: the year must be from -9999 (10000 BC) to 9999."));
    }
    Ok(value)
}

fn resolve(item: &str, date: Date, mode: Mode) -> Result<i64, String> {
    let (y, m, _) = date;
    let q = quote(item);
    if !(1..=12).contains(&m) {
        return Err(format!("{q}: there is no month {m}. Without a month name, write the date as year-month-day, such as 2024-01-31."));
    }
    let calendar = match mode {
        Mode::Only(calendar) => calendar,
        Mode::Historical if date >= (1582, 10, 15) => Calendar::Gregorian,
        Mode::Historical if date >= (1582, 10, 5) && Calendar::Gregorian.has(date) => {
            return Err(format!(
                "{q}: 1582-10-05 to 1582-10-14 were left out when the Gregorian calendar began; 1582-10-04 was followed by 1582-10-15. If this is a Julian calendar date ({} in the Gregorian calendar), set the calendar to julian. Otherwise set it to gregorian.",
                iso(Calendar::Gregorian.date(Calendar::Julian.day(date)))
            ));
        }
        Mode::Historical => Calendar::Julian,
    };
    if !calendar.has(date) {
        let hint = if calendar == Calendar::Gregorian && Calendar::Julian.has(date) {
            " It exists in the Julian calendar: for that, set the calendar to julian."
        } else {
            ""
        };
        return Err(format!(
            "{q}: {} {y} has only {} days in the {} calendar.{hint}",
            MONTHS[m as usize - 1],
            calendar.days_in_month(y, m),
            if calendar == Calendar::Julian { "Julian" } else { "Gregorian" }
        ));
    }
    Ok(calendar.day(date))
}

fn ordinal(item: &str, year: i64, day: i64, mode: Mode) -> Result<(i64, Date), String> {
    let calendar = match mode {
        Mode::Only(calendar) => calendar,
        Mode::Historical if year > 1582 => Calendar::Gregorian,
        Mode::Historical => Calendar::Julian,
    };
    let first = calendar.day((year, 1, 1));
    let n = first + day - 1;
    let last = match mode {
        Mode::Historical if year == 1582 => Calendar::Gregorian.day((year, 12, 31)),
        _ => calendar.day((year, 12, 31)),
    };
    if day < 1 || n > last {
        return Err(format!("{} looks like a year and a day of the year, but {year} has days 1 to {}.", quote(item), last - first + 1));
    }
    Ok((n, mode.at(n).date(n)))
}
