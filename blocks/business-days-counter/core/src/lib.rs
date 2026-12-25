//! business-days-counter core: counts the working days between two dates, like NETWORKDAYS and
//! NETWORKDAYS.INTL in spreadsheets, and shows how the number comes about. No wafer or
//! wasm-bindgen dependencies.
//!
//! Every calendar day in the counted range is exactly one of: a weekly day off, a holiday from
//! the list, or a business day. The work does not grow with the length of the range.

mod parse;
#[cfg(test)]
mod tests;

use chrono::{Datelike, NaiveDate};
use parse::Readings;
use serde::Serialize;
use std::fmt::{self, Write};

pub const MAX_HOLIDAYS: usize = 1_000;
pub const MAX_HOLIDAY_CHARS: usize = 50_000;
/// For every other text field.
pub const MAX_CHARS: usize = 100;
/// The first full year of the Gregorian calendar.
pub const MIN_YEAR: i32 = 1583;
pub const MAX_YEAR: i32 = 9999;
pub const WEEKENDS: [&str; 6] = ["sat-sun", "fri-sat", "thu-fri", "sun-only", "fri-only", "none"];
pub const INCLUDE: [&str; 4] = ["both", "start_only", "end_only", "neither"];
/// Dates per holiday list in the text report; the structured result has all of them.
const REPORT_DATES: usize = 30;

pub(crate) const DAY_NAMES: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

#[derive(Debug, Default, Clone, Copy)]
pub struct Input<'a> {
    pub start_date: &'a str,
    pub end_date: &'a str,
    /// One of [`INCLUDE`]; empty is `both`.
    pub include_dates: &'a str,
    /// One of [`WEEKENDS`]; empty is `sat-sun`.
    pub weekend_days: &'a str,
    pub custom_weekend: &'a str,
    pub holidays: &'a str,
}

/// The weekly days off, from Monday.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Weekend([bool; 7]);

impl Weekend {
    fn names(self) -> Vec<&'static str> {
        (0..7).filter(|d| self.0[*d]).map(|d| DAY_NAMES[d]).collect()
    }
    fn has(self, date: NaiveDate) -> bool {
        self.0[date.weekday().num_days_from_monday() as usize]
    }
}

impl fmt::Display for Weekend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = self.names();
        f.write_str(&if names.is_empty() { "none".into() } else { names.join(", ") })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Count {
    /// Negative if the end is before the start. All other numbers are never negative.
    pub business_days: i64,
    pub summary: String,
    pub start_date: String,
    pub start_weekday: String,
    pub end_date: String,
    pub end_weekday: String,
    pub include_dates: &'static str,
    /// Days in the counted range: weekend days, holidays and business days together.
    pub calendar_days: i64,
    pub weekend_days_excluded: i64,
    pub holidays_excluded: i64,
    pub days_off: Vec<&'static str>,
    /// The holidays that were subtracted.
    pub holidays_on_working_days: Vec<String>,
    /// In the range, but a day off anyway.
    pub holidays_on_days_off: Vec<String>,
    pub holidays_outside_range: Vec<String>,
    pub notes: Vec<String>,
}

fn plural(n: i64, one: &str) -> String {
    format!("{n} {one}{}", if n.abs() == 1 { "" } else { "s" })
}

fn long_date(d: NaiveDate) -> String {
    d.format("%A, %-d %B %Y").to_string()
}

/// `today` is the current date where the user is, if known.
pub fn calculate(input: &Input, today: Option<NaiveDate>) -> Result<Count, String> {
    let mut seen = Readings::default();
    let mut notes = Vec::new();
    let start = parse::end_point(input.start_date, "start_date", today, &mut seen)?;
    let end = parse::end_point(input.end_date, "end_date", today, &mut seen)?;
    let include = match input.include_dates.trim() {
        "" => INCLUDE[0],
        name => INCLUDE.into_iter().find(|i| i.eq_ignore_ascii_case(name)).ok_or_else(|| {
            format!("include_dates must be both, start_only, end_only or neither, not {}.", parse::quote(name))
        })?,
    };
    let weekend = parse::weekend(input.weekend_days, input.custom_weekend, &mut notes)?;
    let mut holidays = parse::holidays(input.holidays, &mut seen)?;
    let listed = holidays.len();
    holidays.sort_unstable();
    holidays.dedup();

    // The counted range is first..first + calendar_days.
    let (low, high) = (start.min(end), start.max(end));
    let count_start = matches!(include, "both" | "start_only");
    let count_end = matches!(include, "both" | "end_only");
    let (count_low, count_high) = if start <= end { (count_start, count_end) } else { (count_end, count_start) };
    let first = i64::from(low.num_days_from_ce()) + i64::from(!count_low);
    let last = i64::from(high.num_days_from_ce()) - i64::from(!count_high);
    let calendar_days = (last - first + 1).max(0);

    // Whole weeks have each day off once; at most six days are left over. Day 1 is a Monday.
    let off_per_week = weekend.0.iter().filter(|off| **off).count() as i64;
    let left_over = (first..first + calendar_days % 7).filter(|day| weekend.0[(day - 1).rem_euclid(7) as usize]);
    let weekend_days_excluded = calendar_days / 7 * off_per_week + left_over.count() as i64;

    let (inside, outside): (Vec<_>, Vec<_>) =
        holidays.into_iter().partition(|h| (first..first + calendar_days).contains(&i64::from(h.num_days_from_ce())));
    let (on_days_off, on_working_days): (Vec<_>, Vec<_>) = inside.into_iter().partition(|h| weekend.has(*h));
    let holidays_excluded = on_working_days.len() as i64;
    let size = calendar_days - weekend_days_excluded - holidays_excluded;
    let business_days = if end < start { -size } else { size };

    if let Some((text, date)) = seen.dots {
        notes.push(format!("Dates with dots are read as day.month.year: {text} is {date}."));
    }
    seen.relative.dedup();
    for (word, date) in seen.relative {
        notes.push(format!("{word} is {date}."));
    }
    if seen.time {
        notes.push("Times of day are ignored. Whole days are counted, on the dates as written, without converting time zones.".into());
    }
    if business_days < 0 {
        notes.push("The end date is before the start date, so the count is negative, as in NETWORKDAYS.".into());
    }
    if start == end && include != "both" {
        notes.push("The start and end date are the same day, and one of them is not counted, so nothing is left to count.".into());
    }
    if listed == 0 {
        notes.push("No holidays were entered, so public holidays count as business days.".into());
    }
    if !on_days_off.is_empty() {
        notes.push(format!(
            "{} on a weekly day off anyway and not subtracted again. If another day is off instead, add its date to the list.",
            match on_days_off.len() {
                1 => "1 holiday is".to_string(),
                n => format!("{n} holidays are"),
            }
        ));
    }
    if !outside.is_empty() {
        notes.push(format!(
            "{} outside the counted dates and {} no effect. Check the year if you did not expect this.",
            match outside.len() {
                1 => "1 holiday is".to_string(),
                n => format!("{n} holidays are"),
            },
            if outside.len() == 1 { "has" } else { "have" }
        ));
    }
    let distinct = on_days_off.len() + on_working_days.len() + outside.len();
    if listed > distinct {
        notes.push(format!("Holidays listed more than once are used once ({} left out).", listed - distinct));
    }

    let counted = match include {
        "both" => "counting both dates",
        "start_only" => "counting the start date but not the end date",
        "end_only" => "counting the end date but not the start date",
        _ => "counting neither of these dates",
    };
    let iso = |dates: Vec<NaiveDate>| dates.iter().map(NaiveDate::to_string).collect::<Vec<_>>();
    Ok(Count {
        business_days,
        summary: format!("{} from {} to {}, {counted}.", plural(business_days, "business day"), long_date(start), long_date(end)),
        start_date: start.to_string(),
        start_weekday: start.format("%A").to_string(),
        end_date: end.to_string(),
        end_weekday: end.format("%A").to_string(),
        include_dates: include,
        calendar_days,
        weekend_days_excluded,
        holidays_excluded,
        days_off: weekend.names(),
        holidays_on_working_days: iso(on_working_days),
        holidays_on_days_off: iso(on_days_off),
        holidays_outside_range: iso(outside),
        notes,
    })
}

impl Count {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let off = if self.days_off.is_empty() { "none".to_string() } else { self.days_off.join(", ") };
        // The summary, with the number on a line of its own.
        let days = plural(self.business_days, "business day");
        let rest = self.summary.strip_prefix(&days).unwrap_or(&self.summary).trim_start();
        let mut out = format!("{days}\n{rest}\n\n");
        let _ = writeln!(out, "Calendar days: {}", self.calendar_days);
        let _ = writeln!(out, "Weekend days ({off}): {}", -self.weekend_days_excluded);
        let _ = writeln!(out, "Holidays: {}", -self.holidays_excluded);
        let _ = writeln!(out, "Business days: {}", self.business_days.abs());
        out.push('\n');
        for (label, dates) in [
            ("Holidays subtracted", &self.holidays_on_working_days),
            ("Holidays on a day off", &self.holidays_on_days_off),
            ("Holidays outside the counted dates", &self.holidays_outside_range),
        ] {
            if dates.is_empty() {
                continue;
            }
            let shown: Vec<&str> = dates.iter().take(REPORT_DATES).map(String::as_str).collect();
            let _ = write!(out, "{label}: {}", shown.join(", "));
            if dates.len() > REPORT_DATES {
                let _ = write!(out, " and {} more", dates.len() - REPORT_DATES);
            }
            out.push('\n');
        }
        if !out.ends_with("\n\n") && !self.notes.is_empty() {
            out.push('\n');
        }
        for note in &self.notes {
            let _ = writeln!(out, "Note: {note}");
        }
        out.truncate(out.trim_end().len());
        out
    }
}
