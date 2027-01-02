//! Calendar dates, the coupon dates of a bond, and the day counts of Excel's bond functions.
use crate::number::{shorten, trimmed};

pub const FIRST_YEAR: i32 = 1900;
pub const LAST_YEAR: i32 = 2300;
pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: i32,
    pub month: i32,
    pub day: i32,
}

impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

pub fn days_in_month(year: i32, month: i32) -> i32 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 31,
    }
}

impl Date {
    pub fn is_month_end(self) -> bool {
        self.day == days_in_month(self.year, self.month)
    }

    fn is_end_of_february(self) -> bool {
        self.month == 2 && self.is_month_end()
    }

    /// Days since a fixed day.
    fn number(self) -> i32 {
        let (y, m) = if self.month > 2 { (self.year, self.month - 3) } else { (self.year - 1, self.month + 9) };
        365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (153 * m + 2) / 5 + self.day
    }

    pub fn days_until(self, later: Date) -> i32 {
        later.number() - self.number()
    }

    /// The same day in another month, or the last day if that month is shorter.
    pub fn add_months(self, months: i32) -> Date {
        let total = self.year * 12 + self.month - 1 + months;
        let (year, month) = (total.div_euclid(12), total.rem_euclid(12) + 1);
        Date { year, month, day: self.day.min(days_in_month(year, month)) }
    }

    /// The coupon date this many months before the maturity date. If the bond matures at the
    /// end of a month, all coupon dates are month ends, as in Excel.
    pub fn coupon_date(self, months_before: i32) -> Date {
        let d = self.add_months(-months_before);
        if self.is_month_end() { Date { day: days_in_month(d.year, d.month), ..d } } else { d }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DayCount {
    Thirty360Us,
    ActualActual,
    Actual360,
    Actual365,
    Thirty360E,
}

pub const DAY_COUNTS: [&str; 5] = ["30_360_us", "actual_actual", "actual_360", "actual_365", "30e_360"];

impl DayCount {
    pub fn parse(text: &str) -> Result<DayCount, String> {
        let key: String = trimmed("day_count", text)?.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        Ok(match key.as_str() {
            "" | "30360us" | "30360" | "us30360" => DayCount::Thirty360Us,
            "actualactual" | "actact" => DayCount::ActualActual,
            "actual360" | "act360" => DayCount::Actual360,
            "actual365" | "act365" => DayCount::Actual365,
            "30e360" | "30360e" | "european30360" => DayCount::Thirty360E,
            _ => return Err(format!("day_count: \"{}\" is not known. Use one of: {}.", shorten(text), DAY_COUNTS.join(", "))),
        })
    }

    pub fn title(self) -> &'static str {
        match self {
            DayCount::Thirty360Us => "30/360 US (Excel basis 0)",
            DayCount::ActualActual => "actual/actual (Excel basis 1)",
            DayCount::Actual360 => "actual/360 (Excel basis 2)",
            DayCount::Actual365 => "actual/365 (Excel basis 3)",
            DayCount::Thirty360E => "30E/360 (Excel basis 4)",
        }
    }

    /// Days from the previous coupon date to the settlement date, as Excel's COUPDAYBS. For 30/360
    /// US that is not the published rule: see `differs_from_sifma`.
    pub fn accrued(self, from: Date, to: Date) -> i32 {
        let thirty = |d1: i32, d2: i32| (to.year - from.year) * 360 + (to.month - from.month) * 30 + d2 - d1;
        match self {
            DayCount::Thirty360Us => {
                let mut d2 = to.day;
                if from.is_end_of_february() && to.is_end_of_february() || d2 == 31 && from.day >= 30 {
                    d2 = 30;
                }
                thirty(if from.is_end_of_february() { 30 } else { from.day.min(30) }, d2)
            }
            DayCount::Thirty360E => thirty(from.day.min(30), to.day.min(30)),
            _ => from.days_until(to),
        }
    }

    /// Excel looks at day 31 before it moves the end of February to day 30, so day 31 stays 31
    /// and one day more accrues than by the published 30/360 US rule (SIFMA). Excel's own results
    /// are in the tests.
    pub fn differs_from_sifma(self, from: Date, to: Date) -> bool {
        self == DayCount::Thirty360Us && from.is_end_of_february() && to.day == 31
    }

    /// Days from the settlement date to the next coupon date, as Excel's COUPDAYSNC. Never
    /// negative. `rest` is the period minus the accrued days.
    pub fn left(self, settlement: Date, next: Date, rest: f64) -> f64 {
        match self {
            DayCount::Thirty360Us => rest,
            _ => f64::from(self.accrued(settlement, next)),
        }
    }

    /// Days in a coupon period, as Excel's COUPDAYS.
    pub fn period(self, previous: Date, next: Date, frequency: f64) -> f64 {
        match self {
            DayCount::ActualActual => f64::from(previous.days_until(next)),
            DayCount::Actual365 => 365.0 / frequency,
            _ => 360.0 / frequency,
        }
    }
}

fn month_number(word: &str) -> Option<i32> {
    let word = word.to_ascii_lowercase();
    if word == "sept" {
        return Some(9);
    }
    let hit = MONTHS.iter().position(|m| word.len() >= 3 && m.to_ascii_lowercase().starts_with(&word))?;
    i32::try_from(hit).ok().map(|m| m + 1)
}

/// Whether the text could be meant as a date at all: three parts, or eight digits.
pub fn looks_like_date(text: &str) -> bool {
    let t = text.trim();
    parts(t).len() >= 3 || t.len() == 8 && t.bytes().all(|b| b.is_ascii_digit())
}

fn parts(text: &str) -> Vec<&str> {
    text.split(|c: char| c.is_whitespace() || matches!(c, '-' | '/' | '.' | ',' | '\u{2010}'..='\u{2014}')).filter(|p| !p.is_empty()).collect()
}

pub fn parse(field: &str, text: &str) -> Result<Date, String> {
    let text = trimmed(field, text)?;
    let shown = shorten(text);
    let invalid = || format!("{field}: \"{shown}\" is not a full date. Write year-month-day, such as 2026-02-15.");
    let number = |s: &str| if s.len() <= 4 && s.bytes().all(|b| b.is_ascii_digit()) { s.parse::<i32>().ok() } else { None };
    if text.contains(':') {
        return Err(format!("{field}: \"{shown}\" has a time. Write only the date, such as 2026-02-15, because the day can depend on the time zone."));
    }
    let eight = text.len() == 8 && text.bytes().all(|b| b.is_ascii_digit());
    if !eight && text.len() == 5 && text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("{field}: \"{shown}\" looks like the day number of a spreadsheet. Write the date itself, such as 2026-02-15."));
    }
    let split: Vec<&str> = match (eight, text.get(..4), text.get(4..6), text.get(6..)) {
        (true, Some(y), Some(m), Some(d)) => vec![y, m, d],
        _ => parts(text),
    };
    let [a, b, c] = split[..] else { return Err(invalid()) };
    let ordinal = |s: &str| {
        let lower = s.to_ascii_lowercase();
        let digits = ["st", "nd", "rd", "th"].iter().find_map(|e| lower.strip_suffix(e)).unwrap_or(&lower).to_string();
        if digits.len() <= 2 { number(&digits) } else { None }
    };
    let (year, month, day) = if let Some(month) = month_number(a) {
        (c, month, ordinal(b).ok_or_else(invalid)?)
    } else if let Some(month) = month_number(b) {
        if number(a).is_some() && a.len() == 4 { (a, month, ordinal(c).ok_or_else(invalid)?) } else { (c, month, ordinal(a).ok_or_else(invalid)?) }
    } else {
        let (Some(x), Some(y), Some(z)) = (number(a), number(b), number(c)) else { return Err(invalid()) };
        if a.len() == 4 {
            (a, y, z)
        } else if c.len() == 4 {
            if x <= 12 && y <= 12 && x != y {
                return Err(format!("{field}: \"{shown}\" could be {c}-{x:02}-{y:02} or {c}-{y:02}-{x:02}. Write the one you mean, with the year first."));
            }
            if x > 12 { (c, y, x) } else { (c, x, y) }
        } else {
            return Err(format!("{field}: write the year of \"{shown}\" with four digits, such as 2026-02-15."));
        }
    };
    if year.len() != 4 {
        return Err(format!("{field}: write the year of \"{shown}\" with four digits, such as 2026-02-15."));
    }
    let year = number(year).ok_or_else(invalid)?;
    if !(1..=12).contains(&month) {
        return Err(format!("{field}: \"{shown}\" has no valid month. Write year-month-day, such as 2026-02-15."));
    }
    if !(FIRST_YEAR..=LAST_YEAR).contains(&year) {
        return Err(format!("{field}: the year of \"{shown}\" must be from {FIRST_YEAR} to {LAST_YEAR}."));
    }
    let last = days_in_month(year, month);
    if !(1..=last).contains(&day) {
        let name = usize::try_from(month - 1).ok().and_then(|m| MONTHS.get(m)).copied().unwrap_or_default();
        return Err(format!("{field}: \"{shown}\" does not exist. {name} {year} has {last} days."));
    }
    Ok(Date { year, month, day })
}
