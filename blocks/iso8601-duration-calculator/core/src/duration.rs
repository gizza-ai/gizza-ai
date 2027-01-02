//! A duration, its ISO 8601 form, and the length of calendar months.
use crate::amount::{float, grouped, show, Fixed, DAY, ONE};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unit {
    Year,
    Month,
    Week,
    Day,
    Hour,
    Minute,
    Second,
}

impl Unit {
    pub fn name(self) -> &'static str {
        match self {
            Unit::Year => "year",
            Unit::Month => "month",
            Unit::Week => "week",
            Unit::Day => "day",
            Unit::Hour => "hour",
            Unit::Minute => "minute",
            Unit::Second => "second",
        }
    }

    pub fn is_calendar(self) -> bool {
        self <= Unit::Month
    }

    /// Months for years and months, seconds for the others.
    fn size(self) -> Fixed {
        match self {
            Unit::Year => 12,
            Unit::Month | Unit::Second => 1,
            Unit::Week => 7 * DAY,
            Unit::Day => DAY,
            Unit::Hour => 3600,
            Unit::Minute => 60,
        }
    }
}

/// The parts as they were written, largest first. All are zero or more.
#[derive(Clone, Debug, Default)]
pub struct Written {
    pub negative: bool,
    pub parts: Vec<(Unit, Fixed)>,
}

impl Written {
    pub fn has(&self, unit: Unit) -> bool {
        self.parts.iter().any(|(u, _)| *u == unit)
    }

    pub fn words(&self) -> String {
        words(self.negative && self.parts.iter().any(|p| p.1 != 0), &self.parts)
    }

    pub fn span(&self) -> Span {
        let sum = |calendar: bool| -> Fixed {
            let sum: Fixed = self.parts.iter().filter(|(u, _)| u.is_calendar() == calendar).map(|(u, v)| v * u.size()).sum();
            if self.negative { -sum } else { sum }
        };
        Span {
            months: sum(true),
            seconds: sum(false),
            weeks: self.parts.iter().all(|(u, _)| *u == Unit::Week),
        }
    }
}

fn words(negative: bool, parts: &[(Unit, Fixed)]) -> String {
    let list: Vec<String> = parts.iter().map(|(u, v)| format!("{} {}{}", grouped(*v), u.name(), if *v == ONE { "" } else { "s" })).collect();
    format!("{}{}", if negative { "minus " } else { "" }, list.join(", "))
}

/// The parts, for JSON. A part that is not there is left out.
#[derive(Debug, Default, Serialize)]
pub struct Parts {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub years: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub months: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weeks: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hours: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minutes: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f64>,
}

impl From<&Written> for Parts {
    fn from(w: &Written) -> Self {
        let get = |unit: Unit| w.parts.iter().find(|(u, _)| *u == unit).map(|(_, v)| float(*v));
        Parts {
            years: get(Unit::Year),
            months: get(Unit::Month),
            weeks: get(Unit::Week),
            days: get(Unit::Day),
            hours: get(Unit::Hour),
            minutes: get(Unit::Minute),
            seconds: get(Unit::Second),
        }
    }
}

/// What a duration amounts to: months and seconds, which cannot be converted into each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub months: Fixed,
    pub seconds: Fixed,
    /// Written in weeks only.
    pub weeks: bool,
}

impl Span {
    /// Carried over: 12 months to a year, 24 hours to a day, 60 minutes and 60 seconds.
    /// `None` if one ISO 8601 duration cannot say it.
    pub fn carried(&self) -> Option<Written> {
        let (months, seconds) = (self.months, self.seconds);
        if months.signum() * seconds.signum() < 0 || (months % ONE != 0 && seconds != 0) {
            return None;
        }
        let negative = months < 0 || seconds < 0;
        let (months, seconds) = (months.abs(), seconds.abs());
        let mut parts = Vec::new();
        let mut add = |unit: Unit, value: Fixed| {
            if value != 0 {
                parts.push((unit, value));
            }
        };
        let week = 7 * DAY * ONE;
        if self.weeks && months == 0 && seconds != 0 && seconds % week == 0 {
            add(Unit::Week, seconds / week * ONE);
        } else {
            let year = 12 * ONE;
            add(Unit::Year, months / year * ONE);
            add(Unit::Month, months % year);
            add(Unit::Day, seconds / (DAY * ONE) * ONE);
            add(Unit::Hour, seconds / (3600 * ONE) % 24 * ONE);
            add(Unit::Minute, seconds / (60 * ONE) % 60 * ONE);
            add(Unit::Second, seconds % (60 * ONE));
        }
        if parts.is_empty() {
            parts.push((Unit::Second, 0));
        }
        Some(Written { negative, parts })
    }

    /// `1:12:00:00` for 36 hours. Only without years and months.
    pub fn clock(&self) -> Option<String> {
        if self.months != 0 {
            return None;
        }
        let all = self.seconds.abs();
        let (whole, fraction) = (all / ONE, all % ONE);
        let tail = show(fraction);
        Some(format!(
            "{}{}:{:02}:{:02}:{:02}{}",
            if self.seconds < 0 { "-" } else { "" },
            grouped(whole / DAY * ONE),
            whole / 3600 % 24,
            whole / 60 % 60,
            whole % 60,
            tail.strip_prefix('0').unwrap_or("")
        ))
    }

    /// The shortest and the longest it can be, in days and seconds. Only with whole months.
    pub fn range(&self) -> Option<(Span, Span)> {
        if self.months == 0 || self.months % ONE != 0 {
            return None;
        }
        let (low, high) = days_in((self.months / ONE).unsigned_abs());
        let sign = self.months.signum();
        let with = |days: i128| Span { months: 0, seconds: sign * days * DAY * ONE + self.seconds, weeks: false };
        // With a minus and hours behind it both ends are still the same way round.
        Some((with(low), with(high)))
    }

    /// `28 to 31 days`, `30 to 33 days, plus 3 hours`
    pub fn range_text(&self) -> Option<String> {
        let (low, high) = self.range()?;
        if self.months.signum() * self.seconds.signum() < 0 {
            return None;
        }
        let day = DAY * ONE;
        let days = |s: &Span| grouped(s.seconds.abs() / day * ONE);
        let rest = Span { months: 0, seconds: low.seconds.abs() % day, weeks: false };
        let rest = match rest.carried() {
            Some(w) if rest.seconds != 0 => format!(", plus {}", w.words()),
            _ => String::new(),
        };
        let minus = if low.seconds < 0 { "minus " } else { "" };
        Some(if low == high { format!("{minus}{} days{rest}", days(&low)) } else { format!("{minus}{} to {} days{rest}", days(&low), days(&high)) })
    }
}

pub fn iso(w: &Written) -> String {
    let mut text = String::from(if w.negative && w.parts.iter().any(|p| p.1 != 0) { "-P" } else { "P" });
    let mut time = false;
    for (unit, value) in &w.parts {
        if *unit >= Unit::Hour && !time {
            text.push('T');
            time = true;
        }
        text.push_str(&show(*value));
        text.push(match unit {
            Unit::Year => 'Y',
            Unit::Month | Unit::Minute => 'M',
            Unit::Week => 'W',
            Unit::Day => 'D',
            Unit::Hour => 'H',
            Unit::Second => 'S',
        });
    }
    text
}

/// The Gregorian calendar repeats after 400 years: 4800 months, 146,097 days.
const CYCLE_MONTHS: usize = 4800;
const CYCLE_DAYS: i128 = 146_097;

fn month_length(month: usize) -> i128 {
    let year = month / 12;
    match month % 12 {
        1 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        1 => 28,
        3 | 5 | 8 | 10 => 30,
        _ => 31,
    }
}

/// The fewest and the most days that this many months take, over all start dates.
///
/// A start on the 31st that ends in a shorter month ends on its last day, which is what
/// calendars do; those spans are never outside the others, but they are counted too.
pub fn days_in(months: u128) -> (i128, i128) {
    let cycles = (months / CYCLE_MONTHS as u128) as i128;
    let rest = (months % CYCLE_MONTHS as u128) as usize;
    let length: Vec<i128> = (0..CYCLE_MONTHS).map(month_length).collect();
    let mut days: i128 = length[..rest].iter().sum();
    let (mut low, mut high) = (i128::MAX, 0);
    for start in 0..CYCLE_MONTHS {
        let end = (start + rest) % CYCLE_MONTHS;
        low = low.min(days - (length[start] - length[end]).max(0));
        high = high.max(days);
        days += length[end] - length[start];
    }
    (low + cycles * CYCLE_DAYS, high + cycles * CYCLE_DAYS)
}
