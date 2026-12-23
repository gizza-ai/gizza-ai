//! julian-date core: calendar dates to astronomical Julian Dates and back, shared
//! by the chat skill block and the web page. No wafer or wasm-bindgen
//! dependencies and no clock: the caller passes the current time for "now".
//!
//! A moment is counted in milliseconds from midnight at the start of
//! -4712-01-01 (Julian calendar), which is JD -0.5. Dividing by a day then gives
//! the Julian Day Number of the calendar date, the JD at its noon.

mod calendar;
mod parse;

use calendar::{iso, weekday, Calendar, Date, FIRST_GREGORIAN_DAY};
use parse::{quote, Entered};

/// Longest accepted input, in characters.
pub const MAX_CHARS: usize = 50_000;
/// Most values in one input.
pub const MAX_VALUES: usize = 500;
/// Plain numbers closer to 0 than this are not taken for a JD.
pub const MIN_PLAIN_JD: i64 = 1_000_000;

pub const NUMBER_TYPES: [&str; 3] = ["auto", "jd", "mjd"];
pub const CALENDARS: [&str; 3] = ["historical", "gregorian", "julian"];
pub const DATE_ORDERS: [&str; 3] = ["auto", "mdy", "dmy"];

const DAY_MS: i64 = 86_400_000;
/// A JD is stored in units of 1e-8 days (0.864 ms), the 8 decimals it is shown with.
const JD_UNIT: i64 = 100_000_000;
/// MJD = JD - 2400000.5
const MJD_OFFSET: i64 = 240_000_050_000_000;
/// -9999-01-01 in the Julian calendar, and 9999-12-31 in the Gregorian.
const FIRST_DAY: i64 = -1_931_076;
const LAST_DAY: i64 = 5_373_484;
/// JD of 1970-01-01 00:00 is 2440587.5.
const UNIX_DAY: i64 = 2_440_588;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberType {
    Auto,
    Jd,
    Mjd,
}

/// Which calendar dates are in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Julian up to 1582-10-04, Gregorian from the next day, 1582-10-15.
    Historical,
    Only(Calendar),
}

impl Mode {
    fn at(self, day: i64) -> Calendar {
        match self {
            Mode::Only(calendar) => calendar,
            Mode::Historical if day < FIRST_GREGORIAN_DAY => Calendar::Julian,
            Mode::Historical => Calendar::Gregorian,
        }
    }
}

/// How to read a numeric date that ends with the year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Accept it only if there is a single valid reading.
    Auto,
    MonthFirst,
    DayFirst,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    pub number: NumberType,
    pub mode: Mode,
    pub order: Order,
}

impl Options {
    /// Blank means the default.
    pub fn new(number_type: &str, calendar: &str, date_order: &str) -> Result<Options, String> {
        let number = match number_type.trim() {
            "" | "auto" => NumberType::Auto,
            "jd" => NumberType::Jd,
            "mjd" => NumberType::Mjd,
            other => return Err(format!("number_type must be auto, jd or mjd, not {}.", quote(other))),
        };
        let mode = match calendar.trim() {
            "" | "historical" => Mode::Historical,
            "gregorian" => Mode::Only(Calendar::Gregorian),
            "julian" => Mode::Only(Calendar::Julian),
            other => return Err(format!("calendar must be historical, gregorian or julian, not {}.", quote(other))),
        };
        let order = match date_order.trim() {
            "" | "auto" => Order::Auto,
            "mdy" => Order::MonthFirst,
            "dmy" => Order::DayFirst,
            other => return Err(format!("date_order must be auto, mdy or dmy, not {}.", quote(other))),
        };
        Ok(Options { number, mode, order })
    }
}

/// One converted value. Dates and times are in UT.
#[derive(Debug, Clone, PartialEq)]
pub struct Conversion {
    /// The value as it was entered.
    pub input: String,
    /// To 8 decimals, like `mjd`.
    pub jd: f64,
    pub mjd: f64,
    /// Julian Day Number of the date: the JD at its noon.
    pub jdn: i64,
    /// YYYY-MM-DD in `calendar`, with a minus sign before year 0.
    pub date: String,
    /// HH:MM:SS or HH:MM:SS.mmm
    pub time: String,
    pub weekday: &'static str,
    pub day_of_year: i64,
    /// gregorian or julian
    pub calendar: &'static str,
    pub gregorian_date: String,
    pub julian_calendar_date: String,
    /// How a doubtful value was read, and special cases.
    pub notes: Vec<String>,
    /// About noon and midnight; true for half of all values.
    pub noon_note: Option<String>,
    source: Source,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    Jd,
    Mjd,
    Date,
    DateAndTime,
}

/// Converts every value in `text`. Values are separated by line breaks, tabs or
/// semicolons. `now_ms` is the Unix time in milliseconds, for the word "now".
pub fn convert(text: &str, options: Options, now_ms: Option<i64>) -> Result<Vec<Conversion>, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The input is longer than {MAX_CHARS} characters. Split it into smaller parts."));
    }
    let text: String = text.chars().map(parse::narrow).collect();
    let items: Vec<&str> =
        text.split(['\n', '\r', '\t', ';']).map(parse::trim).filter(|item| !item.is_empty()).collect();
    if items.is_empty() {
        return Err("Enter a date such as 2000-01-01 12:00 or a Julian Date such as 2451545.".into());
    }
    if items.len() > MAX_VALUES {
        return Err(format!("There are {} values. Convert at most {MAX_VALUES} at a time.", items.len()));
    }
    let several = items.len() > 1;
    let one = |(i, item): (usize, &&str)| {
        convert_one(item, options, now_ms).map_err(|e| if several { format!("Value {}: {e}", i + 1) } else { e })
    };
    items.iter().enumerate().map(one).collect()
}

fn convert_one(item: &str, options: Options, now_ms: Option<i64>) -> Result<Conversion, String> {
    let (jd, ms, source, mut notes) = match parse::parse(item, options)? {
        Entered::Number { mjd, units, notes } => {
            let jd = if mjd { units + MJD_OFFSET } else { units };
            (jd, ms_of(jd), if mjd { Source::Mjd } else { Source::Jd }, notes)
        }
        Entered::Moment { ms, has_time, notes } => {
            (jd_of(ms), ms, if has_time { Source::DateAndTime } else { Source::Date }, notes)
        }
        Entered::Now => {
            let now = now_ms.ok_or("The current time is not available here. Enter a date and time.")?;
            let ms = UNIX_DAY * DAY_MS + now.div_euclid(1000) * 1000;
            let note = "This is the current time in UT, from the clock of the device that ran the conversion.";
            (jd_of(ms), ms, Source::DateAndTime, vec![note.to_string()])
        }
    };
    let day = ms.div_euclid(DAY_MS);
    if !(FIRST_DAY..=LAST_DAY).contains(&day) {
        return Err(format!("{} is out of range. {}", quote(item), range()));
    }
    let clock_ms = ms.rem_euclid(DAY_MS);
    let calendar = options.mode.at(day);
    let date = calendar.date(day);
    let new_year = (date.0, 1, 1);
    // In 1582 the count goes on from 4 to 15 October, so it starts in the Julian calendar.
    let first = match options.mode {
        Mode::Historical if date.0 <= 1582 => Calendar::Julian,
        _ => calendar,
    };
    if date.0 <= 0 {
        notes.push(format!("Year {} is {} BC, because this numbering has a year 0, which is 1 BC.", date.0, 1 - date.0));
    }
    // A JD copied with few decimals misses the second it stands for.
    if clock_ms % 1000 != 0 && matches!(source, Source::Jd | Source::Mjd) {
        let (d, t) = moment((ms + 500).div_euclid(1000) * 1000, options.mode);
        notes.push(format!("To the nearest second, this is {} {t} UT.", iso(d)));
    }
    let noon_note = match source {
        Source::Date => Some(format!("No time was entered, so this is for 00:00 UT, the start of the day. At noon, the JD is {day}.")),
        _ if clock_ms < DAY_MS / 2 => {
            Some(format!("Julian Days start at noon. Before noon on this date, day {} is still in progress.", day - 1))
        }
        _ => None,
    };
    Ok(Conversion {
        input: item.to_string(),
        jd: jd as f64 / JD_UNIT as f64,
        mjd: (jd - MJD_OFFSET) as f64 / JD_UNIT as f64,
        jdn: day,
        date: iso(date),
        time: clock(clock_ms),
        weekday: weekday(day),
        day_of_year: day - first.day(new_year) + 1,
        calendar: calendar.name(),
        gregorian_date: iso(Calendar::Gregorian.date(day)),
        julian_calendar_date: iso(Calendar::Julian.date(day)),
        notes,
        noon_note,
        source,
    })
}

fn range() -> String {
    format!(
        "The range is JD {FIRST_DAY}.5 (-9999-01-01 in the Julian calendar) to just before JD {LAST_DAY}.5 (the end of 9999-12-31)."
    )
}

/// Milliseconds to JD, rounded to 8 decimals.
fn jd_of(ms: i64) -> i64 {
    // JD_UNIT / DAY_MS is 1000 / 864.
    (ms * 1000 + 432).div_euclid(864) - JD_UNIT / 2
}

fn ms_of(jd: i64) -> i64 {
    ((jd + JD_UNIT / 2) * 864 + 500).div_euclid(1000)
}

fn moment(ms: i64, mode: Mode) -> (Date, String) {
    let day = ms.div_euclid(DAY_MS);
    (mode.at(day).date(day), clock(ms.rem_euclid(DAY_MS)))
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
pub fn report(results: &[Conversion]) -> String {
    let moment = |c: &Conversion| {
        let calendar = if c.calendar == "julian" { " (Julian calendar)" } else { "" };
        format!("{} {} UT{calendar}", c.date, c.time)
    };
    let [c] = results else {
        let mut lines = Vec::new();
        for c in results {
            lines.push(match c.source {
                Source::Jd => format!("JD {} = {}", c.jd, moment(c)),
                Source::Mjd => format!("MJD {} = {}", c.mjd, moment(c)),
                _ => format!("{} = JD {}", moment(c), c.jd),
            });
            lines.extend(c.notes.iter().map(|note| format!("  Note: {note}")));
        }
        if results.iter().any(|c| c.source == Source::Date) {
            lines.extend([String::new(), "Dates without a time are for 00:00 UT, the start of the day.".into()]);
        }
        return lines.join("\n");
    };
    // The answer comes first, on a line of its own, so that it is easy to copy.
    let from_date = matches!(c.source, Source::Date | Source::DateAndTime);
    let mut lines = if from_date {
        vec![c.jd.to_string(), String::new(), format!("Date read as: {}", moment(c))]
    } else {
        vec![moment(c), String::new(), format!("Julian Date (JD): {}", c.jd)]
    };
    lines.push(format!("Modified Julian Date (MJD): {}", c.mjd));
    lines.push(format!("Julian Day Number of this date (JD at noon): {}", c.jdn));
    lines.push(format!("Weekday: {}", c.weekday));
    lines.push(format!("Day of the year: {}", c.day_of_year));
    lines.push(format!("Gregorian calendar: {}", c.gregorian_date));
    lines.push(format!("Julian calendar: {}", c.julian_calendar_date));
    lines.extend(c.notes.iter().chain(&c.noon_note).map(|note| format!("Note: {note}")));
    lines.join("\n")
}

#[cfg(test)]
mod tests;
