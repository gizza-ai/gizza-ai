//! excel-serial-date-converter core: spreadsheet serial numbers to calendar
//! dates and back, shared by the chat skill block and the web page. No wafer or
//! wasm-bindgen dependencies, no clock, no time zone.
//!
//! Internally a day is counted from 1899-12-30, which is also how Google Sheets
//! numbers it. Excel's 1900 system agrees from 1900-03-01 on; before that it is
//! one lower, because Excel counts a 1900-02-29 that never existed as day 60.

mod calendar;
mod parse;

use calendar::{day_number, iso, weekday};
use parse::{narrow, quote, Entered};

/// Longest accepted input, in characters.
pub const MAX_CHARS: usize = 100_000;
/// Most values in one input.
pub const MAX_VALUES: usize = 2_000;

const DAY_MS: i64 = 86_400_000;
/// 9999-12-31, counted from 1899-12-30.
const LAST_DAY: i64 = 2_958_465;
/// 1582-10-15, the first day of the Gregorian calendar.
const FIRST_GREGORIAN_DAY: i64 = -115_858;
/// 1904-01-01.
const DAY_1904: i64 = 1_462;
/// Excel's number for 1900-02-29. As a day it is 1900-02-28.
const PHANTOM_DAY: i64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    Excel1900,
    Excel1904,
    GoogleSheets,
}

impl System {
    fn name(self) -> &'static str {
        match self {
            System::Excel1900 => "Excel 1900",
            System::Excel1904 => "Excel 1904",
            System::GoogleSheets => "Google Sheets",
        }
    }

    /// The first and last whole serial number.
    fn range(self) -> (i64, i64) {
        match self {
            System::Excel1900 => (0, LAST_DAY),
            System::Excel1904 => (0, LAST_DAY - DAY_1904),
            System::GoogleSheets => (FIRST_GREGORIAN_DAY, LAST_DAY),
        }
    }

    /// Serial number to day; None if no such day exists.
    fn day(self, serial: i64) -> Option<i64> {
        match self {
            System::Excel1900 if serial == 0 || serial == PHANTOM_DAY => None,
            System::Excel1900 if serial < PHANTOM_DAY => Some(serial + 1),
            System::Excel1904 => Some(serial + DAY_1904),
            _ => Some(serial),
        }
    }

    fn serial(self, day: i64) -> i64 {
        match self {
            System::Excel1900 if day <= PHANTOM_DAY => day - 1,
            System::Excel1904 => day - DAY_1904,
            _ => day,
        }
    }
}

/// How to read a numeric date that does not start with the year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Accept it only if there is a single valid reading.
    Auto,
    MonthFirst,
    DayFirst,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    pub system: System,
    pub order: Order,
}

impl Options {
    /// Blank means the default.
    pub fn new(date_system: &str, date_order: &str) -> Result<Options, String> {
        let system = match date_system.trim() {
            "" | "excel-1900" => System::Excel1900,
            "excel-1904" => System::Excel1904,
            "google-sheets" => System::GoogleSheets,
            other => {
                return Err(format!("date_system must be excel-1900, excel-1904 or google-sheets, not {}.", quote(other)))
            }
        };
        let order = match date_order.trim() {
            "" | "auto" => Order::Auto,
            "mdy" => Order::MonthFirst,
            "dmy" => Order::DayFirst,
            other => return Err(format!("date_order must be auto, mdy or dmy, not {}.", quote(other))),
        };
        Ok(Options { system, order })
    }
}

/// One converted value.
#[derive(Debug, Clone, PartialEq)]
pub struct Conversion {
    /// The value as it was entered.
    pub input: String,
    /// The serial number, to at most 15 significant digits if it was calculated.
    pub serial: f64,
    /// YYYY-MM-DD; None for a time without a date and for Excel's 1900-02-29.
    pub date: Option<String>,
    /// HH:MM:SS or HH:MM:SS.mmm; None at midnight unless a time was entered.
    pub time: Option<String>,
    /// The real weekday, in English.
    pub weekday: Option<&'static str>,
    pub note: Option<String>,
    from_serial: bool,
}

/// Converts every value in `text`. Values are separated by line breaks, tabs or
/// semicolons; plain numbers are serial numbers, everything else is a date.
pub fn convert(text: &str, options: Options) -> Result<Vec<Conversion>, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The input is longer than {MAX_CHARS} characters. Split it into smaller parts."));
    }
    let text: String = text.chars().map(narrow).collect();
    let items: Vec<&str> =
        text.split(['\n', '\r', '\t', ';']).map(parse::trim).filter(|item| !item.is_empty()).collect();
    if items.is_empty() {
        return Err("Enter a serial number such as 45292 or a date such as 2024-01-01.".into());
    }
    if items.len() > MAX_VALUES {
        return Err(format!("There are {} values. Convert at most {MAX_VALUES} at a time.", items.len()));
    }
    let several = items.len() > 1;
    let one = |(i, item): (usize, &&str)| {
        convert_one(item, options).map_err(|e| if several { format!("Value {}: {e}", i + 1) } else { e })
    };
    items.iter().enumerate().map(one).collect()
}

fn convert_one(item: &str, options: Options) -> Result<Conversion, String> {
    match parse::parse(item, options)? {
        Entered::Serial { negative, whole, fraction } => from_serial(item, negative, &whole, &fraction, options.system),
        Entered::Moment { date, ms } => from_date(item, date, ms, options.system),
    }
}

fn from_serial(item: &str, negative: bool, whole: &str, fraction: &str, system: System) -> Result<Conversion, String> {
    let q = quote(item);
    let digits = whole.trim_start_matches('0');
    let fraction = fraction.trim_end_matches('0');
    let negative = negative && !(digits.is_empty() && fraction.is_empty());
    let (first, last) = system.range();
    if negative && first == 0 {
        return Err(format!(
            "{q} is negative, and Excel has no dates for negative numbers. Only Google Sheets does: if the number is from there, set the date system (date_system) to google-sheets."
        ));
    }
    let too_large = || {
        let hint = match digits.len() {
            8 if !negative => parse::compact_date(digits)
                .map(|d| format!(" If it is the date {d}, enter {d}."))
                .unwrap_or_default(),
            10 | 13 if !negative => " It could be a Unix timestamp, which counts seconds or milliseconds from 1970 and is not a serial number.".into(),
            _ => String::new(),
        };
        format!("{q} is outside the range of serial numbers in the {} date system, {first} to {last}.{hint}", system.name())
    };
    // Longer numbers are out of range, and might not fit an i64.
    if digits.len() > 7 {
        return Err(too_large());
    }
    let days: i64 = if digits.is_empty() { 0 } else { digits.parse().map_err(|_| too_large())? };
    if negative && !fraction.is_empty() {
        return Err(format!(
            "{q} is a negative number with a time, which programs read in different ways. Enter a whole number to get the date."
        ));
    }
    let part: f64 = format!("0.{fraction}0").parse().unwrap_or(0.0);
    let total = if negative { -days * DAY_MS } else { days * DAY_MS + (part * DAY_MS as f64).round() as i64 };
    if !(first..=last).contains(&total.div_euclid(DAY_MS)) {
        return Err(too_large());
    }
    let serial = format!("{}{days}.{fraction}0", if negative { "-" } else { "" }).parse().unwrap_or(0.0);
    let mut notes = Vec::new();
    if fraction.is_empty() && (1900..=2100).contains(&days) && !negative {
        notes.push(format!("{days} was read as a serial number, not as a year. For a date in {days}, enter it in full, such as {days}-01-31."));
    }
    // 45.292 is 45292 in much of Europe.
    let dotted = item.trim_start_matches('+').split_once('.');
    if dotted.is_some_and(|(a, b)| a.len() <= 3 && !a.is_empty() && !a.starts_with('0') && b.len() == 3) {
        notes.push(format!("The dot was read as a decimal point. If it separates thousands, enter {}.", item.replace('.', "")));
    }
    let shape = Shape { from_serial: true, time_only: system == System::Excel1900 && total < DAY_MS, show_time: false };
    Ok(finish(item, serial, total, shape, notes, system))
}

fn from_date(item: &str, date: Option<parse::Date>, ms: Option<i64>, system: System) -> Result<Conversion, String> {
    let q = quote(item);
    let days = match date {
        None => 0,
        Some((1900, 2, 29)) if system == System::Excel1900 => PHANTOM_DAY,
        Some((y, m, d)) => {
            let day = day_number(y, m, d);
            // The first real day: Excel's 0 is not one.
            let first = if system == System::Excel1900 { 1 } else { system.range().0 };
            if system.serial(day) < first {
                let start = system.day(first).map(iso).unwrap_or_default();
                let hint = match system {
                    System::GoogleSheets => "Spreadsheet programs disagree about the calendar before that day.",
                    _ => "Excel stores earlier dates as text. Google Sheets has negative serial numbers for them: set the date system (date_system) to google-sheets.",
                };
                return Err(format!("{q} is before {start}, the first date in the {} date system. {hint}", system.name()));
            }
            system.serial(day)
        }
    };
    if days < 0 && ms.unwrap_or(0) != 0 {
        return Err(format!(
            "{q} has a time and is before 1899-12-30. Programs number such times in different ways. Enter the date without a time."
        ));
    }
    let total = days * DAY_MS + ms.unwrap_or(0);
    let shape = Shape { from_serial: false, time_only: date.is_none(), show_time: ms.is_some() };
    Ok(finish(item, round_15(total), total, shape, Vec::new(), system))
}

/// Excel shows at most 15 significant digits. Integers keep the last one exact.
fn round_15(total_ms: i64) -> f64 {
    let (days, ms) = (total_ms.div_euclid(DAY_MS), total_ms.rem_euclid(DAY_MS));
    if ms == 0 {
        return days as f64;
    }
    // Dates with a time are never negative.
    let places = if days == 0 { 15 } else { 15 - days.to_string().len() };
    let day = DAY_MS as i128;
    let fraction = (ms as i128 * 10_i128.pow(places as u32) + day / 2) / day;
    format!("{days}.{fraction:0places$}").parse().unwrap_or(total_ms as f64 / DAY_MS as f64)
}

struct Shape {
    /// A serial number was entered.
    from_serial: bool,
    /// There is a time of day but no date.
    time_only: bool,
    /// Show the time even at midnight.
    show_time: bool,
}

/// `total` is the serial number in milliseconds.
fn finish(item: &str, serial: f64, total: i64, shape: Shape, mut notes: Vec<String>, system: System) -> Conversion {
    let Shape { from_serial, time_only, show_time } = shape;
    let (days, ms) = (total.div_euclid(DAY_MS), total.rem_euclid(DAY_MS));
    let day = if time_only { None } else { system.day(days) };
    let time = (ms != 0 || show_time || time_only).then(|| clock(ms));

    if from_serial && days == 0 {
        notes.push(match system {
            System::Excel1900 => "Numbers below 1 are a time of day without a date. Excel shows the date part as 0 January 1900, which is not a real day.".into(),
            _ => "Numbers below 1 are usually a time of day without a date.".to_string(),
        });
    }
    if system == System::Excel1900 {
        if days == PHANTOM_DAY {
            notes.push("Excel shows 60 as 1900-02-29, a day that never existed, because 1900 was not a leap year. 59 is 1900-02-28 and 61 is 1900-03-01.".into());
        } else if let Some(day) = day.filter(|day| *day <= PHANTOM_DAY) {
            notes.push(format!(
                "Before 1900-03-01, Excel shows the wrong weekday ({} here) because it counts a 1900-02-29 that never existed. In Google Sheets, the serial number of this date is {day}.",
                weekday(day - 1)
            ));
        }
    }
    // Serial numbers copied with few decimals miss the second they stand for.
    if from_serial && ms % 1000 != 0 && days != PHANTOM_DAY {
        let rounded = (total + 500).div_euclid(1000) * 1000;
        let (d, t) = (rounded.div_euclid(DAY_MS), clock(rounded.rem_euclid(DAY_MS)));
        if d == days || (d <= system.range().1 && system.day(d).is_some()) {
            let date = if time_only && d == days { None } else { system.day(d) };
            let date = date.map(|d| iso(d) + " ").unwrap_or_default();
            notes.push(format!("To the nearest second, this is {date}{t}."));
        }
    }
    Conversion {
        input: item.to_string(),
        serial,
        date: day.map(iso),
        time,
        weekday: day.map(weekday),
        note: (!notes.is_empty()).then(|| notes.join(" ")),
        from_serial,
    }
}

fn clock(ms: i64) -> String {
    let s = ms / 1000;
    let text = format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60);
    match ms % 1000 {
        0 => text,
        rest => format!("{text}.{rest:03}"),
    }
}

/// The result as text for the page.
pub fn report(results: &[Conversion], options: Options) -> String {
    let moment = |c: &Conversion| match (&c.date, &c.time) {
        (Some(d), Some(t)) => format!("{d} {t}"),
        (Some(d), None) => d.clone(),
        (None, Some(t)) if c.serial < 1.0 => t.clone(),
        _ => "not a real date".into(),
    };
    let [c] = results else {
        let lines = results.iter().map(|c| {
            let line = match c.from_serial {
                true => format!("{} = {}", c.serial, moment(c)),
                false if c.date.is_none() => format!("{} = {}", c.input, c.serial),
                false => format!("{} = {}", moment(c), c.serial),
            };
            match &c.note {
                Some(note) => format!("{line}\n  Note: {note}"),
                None => line,
            }
        });
        return lines.collect::<Vec<_>>().join("\n");
    };
    // The answer comes first, on a line of its own, so that it is easy to copy.
    let mut lines = vec![if c.from_serial { moment(c) } else { c.serial.to_string() }, String::new()];
    if !c.from_serial {
        lines.push(format!("Read as: {}", if c.date.is_none() { c.input.clone() } else { moment(c) }));
    }
    if let Some(weekday) = c.weekday {
        lines.push(format!("Weekday: {weekday}"));
    }
    lines.push(format!("Date system: {}", options.system.name()));
    if let Some(note) = &c.note {
        lines.push(format!("Note: {note}"));
    }
    lines.join("\n")
}

/// Used by the parser to check an entered weekday.
fn real_weekday((y, m, d): parse::Date) -> &'static str {
    weekday(day_number(y, m, d))
}

fn iso_date((y, m, d): parse::Date) -> String {
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests;
