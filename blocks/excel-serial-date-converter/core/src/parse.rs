//! Reads one value: a serial number, or a date and/or a time of day.

use super::calendar::days_in_month;
use super::{iso_date, real_weekday, Options, Order, System};

pub const WEEKDAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November",
    "December",
];

/// Year, month, day.
pub type Date = (i64, i64, i64);

pub enum Entered {
    /// The digits before and after the decimal point.
    Serial { negative: bool, whole: String, fraction: String },
    /// A date, a time of day in milliseconds, or both.
    Moment { date: Option<Date>, ms: Option<i64> },
}

/// Full-width characters, as typed with an East Asian keyboard, to ASCII, and
/// typographic minus signs and spaces to plain ones.
pub fn narrow(c: char) -> char {
    match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        '\u{2010}'..='\u{2013}' | '\u{2212}' => '-',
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
    let q = quote(item);
    let unsigned = item.strip_prefix(['-', '+']).unwrap_or(item);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    if (all_digits(whole) || whole.is_empty() && all_digits(fraction)) && (fraction.is_empty() || all_digits(fraction)) {
        return Ok(Entered::Serial {
            negative: item.starts_with('-'),
            whole: whole.into(),
            fraction: fraction.into(),
        });
    }
    if item.chars().all(|c| c.is_ascii_digit() || " ,.'’+-".contains(c)) && item.contains([' ', ',', '\'', '’']) {
        return Err(format!(
            "{q} is not a single plain number. Write a serial number without thousands separators and with a dot for decimals, such as 45292.5. Write a date as 2024-01-31. Put several values on separate lines, or separate them with semicolons."
        ));
    }
    if item.contains(['e', 'E']) && unsigned.starts_with(|c: char| c.is_ascii_digit()) && item.parse::<f64>().is_ok() {
        return Err(format!("{q} is in scientific notation, which can hide digits. Write the number in full, such as 45292."));
    }
    let (head, ms) = split_time(item)?;
    let date = if head.is_empty() { None } else { Some(parse_date(item, head, options)?) };
    Ok(Entered::Moment { date, ms })
}

/// The text before the time of day, and the time in milliseconds.
fn split_time(item: &str) -> Result<(&str, Option<i64>), String> {
    let Some(colon) = item.find(':') else { return Ok((item, None)) };
    let (before, _) = item.split_at(colon);
    let head = before.trim_end_matches(|c: char| c.is_ascii_digit());
    let tail = item.strip_prefix(head).unwrap_or(item);
    let clock_len = tail.find(|c: char| !(c.is_ascii_digit() || c == ':' || c == '.')).unwrap_or(tail.len());
    let (clock, suffix) = tail.split_at(clock_len);

    let bad = || format!("{} has a time that cannot be read. Write it as 14:30, 14:30:00 or 2:30 PM.", quote(item));
    let suffix = suffix.trim().to_ascii_lowercase();
    let afternoon = match suffix.as_str() {
        "" => None,
        "am" | "a.m." => Some(false),
        "pm" | "p.m." => Some(true),
        s if s.starts_with(['z', '+', '-']) || s.starts_with("utc") || s.starts_with("gmt") => {
            return Err(format!(
                "{} has a time zone or UTC offset, but serial numbers have none. Convert the time to the zone that you want in the spreadsheet, then enter it without the offset.",
                quote(item)
            ))
        }
        _ => return Err(bad()),
    };
    let mut parts = clock.split(':');
    let (hour, minute) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let (second, fraction) = match parts.next() {
        Some(s) => s.split_once('.').map_or((s, "0"), |(s, f)| (s, f)),
        None => ("00", "0"),
    };
    let shape = all_digits(hour) && hour.len() <= 2 && [minute, second].iter().all(|p| all_digits(p) && p.len() == 2);
    if !shape || !all_digits(fraction) || parts.next().is_some() {
        return Err(bad());
    }
    let number = |s: &str| s.parse::<i64>().unwrap_or(99);
    let (mut h, m, s) = (number(hour), number(minute), number(second));
    if let Some(afternoon) = afternoon {
        if !(1..=12).contains(&h) {
            return Err(bad());
        }
        h = h % 12 + if afternoon { 12 } else { 0 };
    }
    if h > 23 || m > 59 || s > 59 {
        return Err(format!("{} has a time outside 00:00:00 to 23:59:59.", quote(item)));
    }
    // Digits after the milliseconds are dropped.
    let ms = fraction.chars().chain("00".chars()).take(3).fold(0, |ms, c| ms * 10 + c.to_digit(10).unwrap_or(0) as i64);

    let head = head.trim_end();
    // 2024-01-01T14:30
    let head = match head.strip_suffix(['T', 't']) {
        Some(date) if date.ends_with(|c: char| c.is_ascii_digit()) => date,
        _ => head.trim_end_matches(',').trim_end(),
    };
    if head.is_empty() && !before.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(bad());
    }
    Ok((head, Some(((h * 60 + m) * 60 + s) * 1000 + ms)))
}

fn unreadable(item: &str) -> String {
    format!(
        "{} is not a serial number or a date that can be read. Enter a number such as 45292, or a date with a four-digit year such as 2024-01-31, 31 Jan 2024 or 1/31/2024. Month names must be in English.",
        quote(item)
    )
}

/// Position in `names` of a full name or an abbreviation of three or more letters.
fn find_name(names: &[&str], word: &str) -> Option<usize> {
    let word = word.to_ascii_lowercase();
    (word.len() >= 3).then(|| names.iter().position(|n| n.to_ascii_lowercase().starts_with(&word))).flatten()
}

fn parse_date(item: &str, head: &str, options: Options) -> Result<Date, String> {
    let word_end = head.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(head.len());
    let (word, after) = head.split_at(word_end);
    let (weekday, text) = match find_name(&WEEKDAYS, word) {
        Some(i) => (Some(WEEKDAYS[i]), after.trim_start_matches(['.', ',', ' '])),
        None => (None, head),
    };
    let date = if text.contains(|c: char| c.is_alphabetic()) {
        with_month_name(item, text)?
    } else {
        numeric(item, text, options.order)?
    };
    let (y, m, d) = date;
    let phantom = date == (1900, 2, 29);
    if !(1..=12).contains(&m) {
        return Err(format!("{}: there is no month {m}. Without a month name, write the date as year-month-day, such as 2024-01-31.", quote(item)));
    }
    if d < 1 || d > days_in_month(y, m) && !(phantom && options.system == System::Excel1900) {
        let excel = if phantom { " It exists only in Excel's 1900 date system, as serial number 60." } else { "" };
        return Err(format!("{}: {} {y} has only {} days.{excel}", quote(item), MONTHS[m as usize - 1], days_in_month(y, m)));
    }
    // Before March 1900 the weekday may have been copied from Excel, which is off by one there.
    if let Some(entered) = weekday.filter(|_| date >= (1900, 3, 1) || options.system != System::Excel1900) {
        let real = real_weekday(date);
        if entered != real {
            return Err(format!("{}: {} is a {real}, not a {entered}. Correct the date, or leave out the weekday.", quote(item), iso_date(date)));
        }
    }
    Ok(date)
}

fn short_year(item: &str) -> String {
    format!("{} is not a full date. Enter the day, the month and a year with four digits, such as 2024-01-31.", quote(item))
}

/// 31 Jan 2024, January 31st, 2024 or 2024-Jan-31.
fn with_month_name(item: &str, text: &str) -> Result<Date, String> {
    let words: Vec<&str> = text.split([' ', ',', '-', '/', '.']).filter(|w| !w.is_empty()).collect();
    let at = words.iter().position(|w| find_name(&MONTHS, w).is_some()).ok_or_else(|| unreadable(item))?;
    let month = find_name(&MONTHS, words[at]).unwrap_or(0) as i64 + 1;
    let (day, year) = match (at, words.as_slice()) {
        (0, [_, day, year]) | (1, [day, _, year]) if !(day.len() == 4 && all_digits(day)) => (*day, *year),
        (1, [year, _, day]) => (*day, *year),
        (_, [_, _]) => return Err(short_year(item)),
        _ => return Err(unreadable(item)),
    };
    let lower = day.to_ascii_lowercase();
    let day = ["st", "nd", "rd", "th"].iter().find_map(|s| lower.strip_suffix(s)).unwrap_or(&lower);
    if !all_digits(day) || day.len() > 2 || !all_digits(year) {
        return Err(unreadable(item));
    }
    if year.len() != 4 {
        return Err(short_year(item));
    }
    match (year.parse(), day.parse()) {
        (Ok(y), Ok(d)) => Ok((y, month, d)),
        _ => Err(unreadable(item)),
    }
}

fn numeric(item: &str, text: &str, order: Order) -> Result<Date, String> {
    let separator = text.chars().find(|c| !c.is_ascii_digit()).filter(|c| "-/.".contains(*c));
    let parts: Vec<&str> = separator.map(|s| text.split(s).collect()).unwrap_or_default();
    let [a, b, c] = parts[..] else { return Err(unreadable(item)) };
    if !parts.iter().all(|p| all_digits(p) && p.len() <= 4) || b.len() > 2 {
        return Err(unreadable(item));
    }
    let n = |s: &str| s.parse::<i64>().unwrap_or(0);
    match (a.len(), c.len()) {
        (4, 1 | 2) => return Ok((n(a), n(b), n(c))),
        (1 | 2, 4) => {}
        (1 | 2, 1..=3) => return Err(short_year(item)),
        _ => return Err(unreadable(item)),
    }
    let (a, b, year) = (n(a), n(b), n(c));
    let (month_first, day_first) = ((year, a, b), (year, b, a));
    match order {
        Order::MonthFirst => Ok(month_first),
        Order::DayFirst => Ok(day_first),
        Order::Auto if a > 12 => Ok(day_first),
        Order::Auto if b > 12 || a == b => Ok(month_first),
        Order::Auto => Err(format!(
            "{} could be {} or {}. Enter one of those, or set the order (date_order) to mdy for month first or dmy for day first.",
            quote(item),
            iso_date(month_first),
            iso_date(day_first)
        )),
    }
}

/// "20240131" as 2024-01-31, if that is a date.
pub fn compact_date(digits: &str) -> Option<String> {
    let n: i64 = digits.parse().ok()?;
    let (y, m, d) = (n / 10_000, n / 100 % 100, n % 100);
    let valid = (1900..=2199).contains(&y) && (1..=12).contains(&m) && (1..=days_in_month(y, m)).contains(&d);
    valid.then(|| iso_date((y, m, d)))
}
