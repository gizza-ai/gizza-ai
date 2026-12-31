//! date-diff core — pure compute, shared by the chat skill block and the web page.
//! No wafer/wasm-bindgen deps.
//!
//! Computes the duration between two dates/datetimes, broken down into a calendar
//! breakdown (years, months, days, hours, minutes, seconds) and as a flat total in
//! each unit (total weeks, days, hours, minutes, seconds). When both inputs carry a
//! UTC offset they are compared as real instants; otherwise the math is in naive
//! (timezone-free) civil time and the inputs are interpreted as-is. The breakdown
//! handles variable month lengths and leap years correctly by stepping the
//! calendar, not by dividing seconds.

use chrono::{
    DateTime, Datelike, Duration, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, Timelike,
};
use serde::Serialize;

/// Structured result of a date difference.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DateDiff {
    /// The earlier endpoint, normalized to `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM:SS`
    /// (plus any fraction). When both inputs had a UTC offset, both endpoints are
    /// written as datetimes with the start's offset.
    pub from: String,
    /// The later endpoint, normalized.
    pub to: String,
    /// True when the user supplied `start` after `end` (we still report a
    /// positive magnitude, but flag the direction).
    pub negative: bool,
    /// Calendar breakdown: largest-unit-first, each component is the remainder
    /// after the larger units are removed. `seconds` and the totals are whole
    /// units, rounded down; `summary` keeps a fraction of a second.
    pub years: i64,
    pub months: i64,
    pub days: i64,
    pub hours: i64,
    pub minutes: i64,
    pub seconds: i64,
    /// Flat totals — the whole span expressed in a single unit.
    pub total_weeks: i64,
    pub total_days: i64,
    pub total_hours: i64,
    pub total_minutes: i64,
    pub total_seconds: i64,
    /// Human-readable one-line summary of the calendar breakdown.
    pub summary: String,
}

/// A parsed input: its wall-clock value, and its UTC offset if it had one.
struct Input {
    local: NaiveDateTime,
    offset: Option<FixedOffset>,
}

/// Parse a flexible date or datetime string.
///
/// Accepts (in order):
/// - RFC-3339 with offset/Z (`2024-01-02T03:04:05Z`, `...+02:00`); the seconds
///   and the colon in the offset may be left out
/// - `YYYY-MM-DDTHH:MM:SS` / `YYYY-MM-DD HH:MM:SS`, with optional fraction
/// - `YYYY-MM-DDTHH:MM` / `YYYY-MM-DD HH:MM`
/// - `YYYY-MM-DD`, `YYYY/MM/DD`, `MM/DD/YYYY`, `DD.MM.YYYY` (midnight)
///
/// The year needs four digits everywhere, see [`check_year_digits`].
fn parse_input(s: &str) -> Result<Input, String> {
    let t = s.trim();
    if t.is_empty() {
        return Err("empty date".into());
    }
    let input = parse_formats(t).ok_or_else(|| parse_error(t))?;
    check_year_digits(t)?;
    // chrono stores second 60 as an overflowing fraction of second 59.
    if input.local.nanosecond() >= 1_000_000_000 {
        return Err(format!(
            "'{t}' is a leap second (:60), which this tool does not count — use :59, or 00 of the next minute"
        ));
    }
    Ok(input)
}

fn parse_formats(t: &str) -> Option<Input> {
    let with_offset = |dt: DateTime<FixedOffset>| Input {
        local: dt.naive_local(),
        offset: Some(*dt.offset()),
    };
    let without_offset = |local| Input {
        local,
        offset: None,
    };

    if let Ok(dt) = DateTime::parse_from_rfc3339(t) {
        return Some(with_offset(dt));
    }
    // `%#z` takes Z, +02:00, +0200 and +02.
    for fmt in [
        "%Y-%m-%dT%H:%M:%S%.f%#z",
        "%Y-%m-%d %H:%M:%S%.f%#z",
        "%Y-%m-%dT%H:%M%#z",
        "%Y-%m-%d %H:%M%#z",
    ] {
        if let Ok(dt) = DateTime::parse_from_str(t, fmt) {
            return Some(with_offset(dt));
        }
    }

    // Datetime forms with 'T' or space separator.
    for fmt in [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M",
        "%Y/%m/%d %H:%M:%S%.f",
        "%Y/%m/%d %H:%M",
    ] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(t, fmt) {
            return Some(without_offset(dt));
        }
    }

    // Date-only forms → midnight.
    ["%Y-%m-%d", "%Y/%m/%d", "%m/%d/%Y", "%d.%m.%Y"]
        .iter()
        .find_map(|fmt| NaiveDate::parse_from_str(t, fmt).ok())
        .map(|d| without_offset(d.and_time(NaiveTime::MIN)))
}

/// chrono's `%Y` also takes `24` and reads it as the year 24 AD. Before the
/// first colon, only a year written in full has four digits in a row.
fn check_year_digits(t: &str) -> Result<(), String> {
    let date = t.split(':').next().unwrap_or(t);
    if date
        .split(|c: char| !c.is_ascii_digit())
        .any(|run| run.len() >= 4)
    {
        return Ok(());
    }
    Err(format!(
        "could not parse '{t}' as a date — the year needs four digits, e.g. 2024-01-31"
    ))
}

/// The error for text in none of the accepted formats, naming the mistake when
/// it is a common one.
fn parse_error(t: &str) -> String {
    let failed = format!("could not parse '{t}' as a date");
    if let Ok(d) = NaiveDate::parse_from_str(t, "%d/%m/%Y") {
        if let Err(e) = check_year_digits(t) {
            return e;
        }
        return format!(
            "{failed} — dates with slashes are month/day/year; for day first write {} or {}",
            d.format("%d.%m.%Y"),
            d.format("%Y-%m-%d")
        );
    }
    if t.len() == 8 && t.bytes().all(|b| b.is_ascii_digit()) {
        if let Ok(d) = NaiveDate::parse_from_str(t, "%Y%m%d") {
            return format!("{failed} — it needs separators: {}", d.format("%Y-%m-%d"));
        }
    }
    format!("{failed} — use e.g. 2024-01-31 or 2024-01-31T08:30:00")
}

/// Step `dt` forward by whole calendar months without overflowing day-of-month
/// (clamps the day to the target month's length, like most date libraries).
fn add_months(dt: NaiveDateTime, months: i64) -> NaiveDateTime {
    let mut y = dt.year() as i64;
    let mut m = dt.month() as i64 - 1 + months; // 0-based month
    y += m.div_euclid(12);
    m = m.rem_euclid(12);
    let month = (m + 1) as u32;
    let year = y as i32;
    let last = last_day_of_month(year, month);
    let day = dt.day().min(last);
    NaiveDate::from_ymd_opt(year, month, day)
        .unwrap()
        .and_time(dt.time())
}

fn last_day_of_month(year: i32, month: u32) -> u32 {
    (28..=31)
        .rev()
        .find(|&day| NaiveDate::from_ymd_opt(year, month, day).is_some())
        .unwrap()
}

/// Compute the difference between two date/datetime strings.
pub fn diff(start: &str, end: &str) -> Result<DateDiff, String> {
    let (start, end) = (parse_input(start)?, parse_input(end)?);
    let (a, mut b) = (start.local, end.local);
    // Two offsets make both inputs real instants: express the end on the
    // start's clock so equal instants compare equal whatever their offsets.
    let mut shown_offset: Option<FixedOffset> = None;
    if let (Some(oa), Some(ob)) = (start.offset, end.offset) {
        let shift = Duration::seconds((oa.local_minus_utc() - ob.local_minus_utc()).into());
        b = b.checked_add_signed(shift).ok_or("date out of range")?;
        shown_offset = Some(oa);
    }
    let label = |dt: NaiveDateTime| match shown_offset {
        Some(off) => format!("{}{off}", dt.format("%Y-%m-%dT%H:%M:%S%.f")),
        None => fmt_dt(dt),
    };

    let negative = a > b;
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };

    // Calendar breakdown: peel off years+months by stepping forward and checking
    // we don't overshoot — this respects variable month lengths.
    let mut months_total: i64 =
        (hi.year() as i64 - lo.year() as i64) * 12 + (hi.month() as i64 - lo.month() as i64);
    if add_months(lo, months_total) > hi {
        months_total -= 1;
    }
    let anchor = add_months(lo, months_total);
    let years = months_total / 12;
    let months = months_total % 12;

    // Remaining sub-month span as a plain duration.
    let rem = hi - anchor;
    let total_secs_rem = rem.num_seconds();
    let days = total_secs_rem / 86_400;
    let after_days = total_secs_rem % 86_400;
    let hours = after_days / 3_600;
    let minutes = (after_days % 3_600) / 60;
    let seconds = after_days % 60;
    let nanos = rem.subsec_nanos();

    // Flat totals over the whole span.
    let whole = hi - lo;
    let total_seconds = whole.num_seconds();
    let total_minutes = total_seconds / 60;
    let total_hours = total_seconds / 3_600;
    let total_days = total_seconds / 86_400;
    let total_weeks = total_days / 7;

    let summary = build_summary(years, months, days, hours, minutes, seconds, nanos, negative);

    Ok(DateDiff {
        from: label(lo),
        to: label(hi),
        negative,
        years,
        months,
        days,
        hours,
        minutes,
        seconds,
        total_weeks,
        total_days,
        total_hours,
        total_minutes,
        total_seconds,
        summary,
    })
}

fn fmt_dt(dt: NaiveDateTime) -> String {
    if dt.hour() == 0 && dt.minute() == 0 && dt.second() == 0 && dt.nanosecond() == 0 {
        dt.format("%Y-%m-%d").to_string()
    } else {
        dt.format("%Y-%m-%dT%H:%M:%S%.f").to_string()
    }
}

fn build_summary(
    years: i64,
    months: i64,
    days: i64,
    hours: i64,
    minutes: i64,
    seconds: i64,
    nanos: i32,
    negative: bool,
) -> String {
    let mut parts: Vec<String> = Vec::new();
    let push = |parts: &mut Vec<String>, n: i64, unit: &str| {
        if n != 0 {
            parts.push(format!("{n} {unit}{}", if n == 1 { "" } else { "s" }));
        }
    };
    push(&mut parts, years, "year");
    push(&mut parts, months, "month");
    push(&mut parts, days, "day");
    push(&mut parts, hours, "hour");
    push(&mut parts, minutes, "minute");
    if nanos == 0 {
        push(&mut parts, seconds, "second");
    } else {
        let exact = format!("{seconds}.{nanos:09}");
        parts.push(format!("{} seconds", exact.trim_end_matches('0')));
    }
    if parts.is_empty() {
        return "0 seconds (same instant)".into();
    }
    let body = if parts.len() == 1 {
        parts[0].clone()
    } else {
        let last = parts.pop().unwrap();
        format!("{} and {}", parts.join(", "), last)
    };
    if negative {
        format!("{body} (end is before start)")
    } else {
        body
    }
}

/// Convenience wrapper returning the structured result as pretty JSON — used by
/// the web page (single string output) and CLI.
pub fn diff_json(start: &str, end: &str) -> Result<String, String> {
    let d = diff(start, end)?;
    serde_json::to_string_pretty(&d).map_err(|e| format!("serialize failed: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_years() {
        let d = diff("2020-01-01", "2024-01-01").unwrap();
        assert_eq!(d.years, 4);
        assert_eq!(d.months, 0);
        assert_eq!(d.days, 0);
        // span includes leap days of 2020 and 2024-not-reached → 1461 days.
        assert_eq!(d.total_days, 1461);
    }

    #[test]
    fn years_months_days() {
        let d = diff("2020-01-15", "2022-03-20").unwrap();
        assert_eq!(d.years, 2);
        assert_eq!(d.months, 2);
        assert_eq!(d.days, 5);
        assert!(!d.negative);
    }

    #[test]
    fn month_length_clamping() {
        let d = diff("2021-01-31", "2021-03-31").unwrap();
        assert_eq!(d.years, 0);
        assert_eq!(d.months, 2);
        assert_eq!(d.days, 0);
    }

    #[test]
    fn leap_day_span() {
        let d = diff("2024-02-28", "2024-03-01").unwrap();
        assert_eq!(d.years, 0);
        assert_eq!(d.months, 0);
        assert_eq!(d.days, 2);
        assert_eq!(d.total_days, 2);
    }

    #[test]
    fn time_components() {
        let d = diff("2024-01-01T08:00:00", "2024-01-02T10:30:15").unwrap();
        assert_eq!(d.days, 1);
        assert_eq!(d.hours, 2);
        assert_eq!(d.minutes, 30);
        assert_eq!(d.seconds, 15);
        assert_eq!(d.total_hours, 26);
    }

    #[test]
    fn negative_direction_reported_positive() {
        let d = diff("2024-06-01", "2024-01-01").unwrap();
        assert!(d.negative);
        assert_eq!(d.months, 5);
        assert!(d.summary.contains("before start"));
    }

    #[test]
    fn same_instant() {
        let d = diff("2024-01-01T12:00:00", "2024-01-01T12:00:00").unwrap();
        assert_eq!(d.total_seconds, 0);
        assert_eq!(d.summary, "0 seconds (same instant)");
    }

    #[test]
    fn flat_totals() {
        let d = diff("2024-01-01", "2024-01-08").unwrap();
        assert_eq!(d.total_weeks, 1);
        assert_eq!(d.total_days, 7);
        assert_eq!(d.total_hours, 168);
        assert_eq!(d.total_minutes, 10_080);
        assert_eq!(d.total_seconds, 604_800);
    }

    #[test]
    fn parses_rfc3339_with_offset() {
        let d = diff("2024-01-01T00:00:00+00:00", "2024-01-01T02:00:00+00:00").unwrap();
        assert_eq!(d.hours, 2);
    }

    #[test]
    fn parses_slash_and_us_formats() {
        assert!(diff("2024/01/01", "2024/02/01").is_ok());
        let d = diff("01/01/2024", "02/01/2024").unwrap();
        assert_eq!(d.months, 1);
    }

    #[test]
    fn rejects_garbage() {
        assert!(diff("not-a-date", "2024-01-01").is_err());
        assert!(diff("2024-01-01", "").is_err());
    }

    #[test]
    fn json_output_has_fields() {
        let j = diff_json("2020-01-01", "2024-01-01").unwrap();
        assert!(j.contains("\"years\": 4"));
        assert!(j.contains("\"summary\""));
        assert!(j.contains("\"total_days\": 1461"));
    }

    #[test]
    fn summary_grammar_singular_plural() {
        let d = diff("2024-01-01", "2025-02-02").unwrap();
        assert_eq!(d.summary, "1 year, 1 month and 1 day");
    }

    #[test]
    fn differing_offsets_compare_as_instants() {
        // 12:00-07:00 is 19:00Z and 12:00+02:00 is 10:00Z: 9 hours apart.
        let d = diff("2024-06-01T12:00:00-07:00", "2024-06-01T12:00:00+02:00").unwrap();
        assert_eq!(d.total_seconds, 9 * 3600);
        assert!(d.negative);
        assert_eq!(d.to, "2024-06-01T12:00:00-07:00");
        assert_eq!(d.from, "2024-06-01T03:00:00-07:00");
        // The same instant written two ways.
        let d = diff("2024-06-01T12:00:00Z", "2024-06-01T14:00:00+02:00").unwrap();
        assert_eq!(d.total_seconds, 0);
    }

    #[test]
    fn one_offset_is_still_wall_clock() {
        let d = diff("2024-06-01T12:00:00+02:00", "2024-06-01T13:00:00").unwrap();
        assert_eq!(d.total_seconds, 3600);
        assert_eq!(d.from, "2024-06-01T12:00:00");
    }

    #[test]
    fn year_must_have_four_digits() {
        for bad in [
            "1/2/24", "3/4/24", "12/25/24", "13/4/24", "25/12/99", "1.2.24", "24-01-02", "24/1/2",
            "024-01-02", "+24-01-02", "24-01-02T10:00", "24-01-02 10:00:00.1234", "24/01/02 10:00",
            "24-01-02T10:00Z", "24-01-02T10:00:00+0200",
        ] {
            for r in [diff(bad, "2025-01-02"), diff("2025-01-02", bad)] {
                let e = r.unwrap_err();
                assert!(e.contains("could not parse") && e.contains("four digits"), "{bad}: {e}");
            }
        }
        // Written in full, an early year is what the user asked for.
        assert_eq!(diff("0024-12-25", "2024-12-25").unwrap().years, 2000);
        // Python: date(2025, 1, 2) - date(2024, 1, 2) and date(2024, 3, 4) - date(2024, 1, 2).
        let d = diff("1/2/2024", "1/2/2025").unwrap();
        assert_eq!((d.summary.as_str(), d.total_days), ("1 year", 366));
        let d = diff("1/2/2024", "3/4/2024").unwrap();
        assert_eq!((d.summary.as_str(), d.total_days), ("2 months and 2 days", 62));
    }

    #[test]
    fn eight_days_is_not_split_into_weeks() {
        let d = diff("2024-01-01", "2024-01-09").unwrap();
        assert_eq!((d.summary.as_str(), d.days), ("8 days", 8));
        assert_eq!((d.total_days, d.total_weeks), (8, 1));
    }

    /// Expected spans from Python's `datetime` subtraction.
    #[test]
    fn fractional_seconds_are_kept() {
        let d = diff("2024-01-01T10:00:00.250Z", "2024-01-01T10:00:00.900Z").unwrap();
        assert_eq!(d.summary, "0.65 seconds");
        assert_eq!((d.seconds, d.total_seconds), (0, 0));
        assert_eq!(d.from, "2024-01-01T10:00:00.250+00:00");
        assert_eq!(d.to, "2024-01-01T10:00:00.900+00:00");
        // Borrowing: 1 day, 0:00:59.6 apart.
        let d = diff("2024-01-01 10:00:00.9", "2024-01-02T10:01:00.5").unwrap();
        assert_eq!(d.summary, "1 day and 59.6 seconds");
        assert_eq!((d.seconds, d.total_seconds), (59, 86_459));
        let d = diff("2024/01/01 00:00:00.5", "2024-01-01").unwrap();
        assert_eq!(d.summary, "0.5 seconds (end is before start)");
        assert_eq!((d.from.as_str(), d.to.as_str()), ("2024-01-01", "2024-01-01T00:00:00.500"));
        let d = diff("2024-01-01T10:00:00.000Z", "2024-01-01T10:00:00Z").unwrap();
        assert_eq!(d.summary, "0 seconds (same instant)");
    }

    #[test]
    fn near_miss_formats_say_what_is_wrong() {
        let e = diff("13/04/2024", "2024-05-01").unwrap_err();
        assert!(e.contains("month/day/year"), "{e}");
        assert!(e.contains("13.04.2024") && e.contains("2024-04-13"), "{e}");
        let e = diff("20240101", "2024-05-01").unwrap_err();
        assert!(e.contains("separators") && e.contains("2024-01-01"), "{e}");
        for bad in ["99999999", "30/02/2024", "2024-01-01T10:00 CET"] {
            let e = diff(bad, "2024-05-01").unwrap_err();
            assert!(e.contains("could not parse") && e.contains("use e.g."), "{bad}: {e}");
        }
    }

    /// ISO 8601 also writes offsets as Z, +hhmm and +hh, and allows hh:mm times.
    #[test]
    fn short_offset_forms_are_instants() {
        for (end, hours) in [
            ("2024-01-01T10:00Z", 10),
            ("2024-01-01 10:00Z", 10),
            ("2024-01-01T10:00+02:00", 8),
            ("2024-01-01T10:00:00+0200", 8),
            ("2024-01-01T10:00:00-0530", 15),
            ("2024-01-01 10:00:00+02", 8),
        ] {
            let d = diff("2024-01-01T00:00:00Z", end).unwrap();
            assert_eq!(d.total_hours, hours, "{end}");
        }
    }

    /// 2016-12-31T23:59:60Z was a real leap second (IERS Bulletin C 52).
    #[test]
    fn leap_seconds_are_rejected() {
        for leap in ["2016-12-31T23:59:60Z", "2016-12-31T23:59:60.5Z", "2016-12-31 23:59:60"] {
            let e = diff(leap, "2017-01-01T00:00:00Z").unwrap_err();
            assert!(e.contains("leap second"), "{leap}: {e}");
        }
    }

    #[test]
    fn instants_are_echoed_with_their_offset() {
        let t = "2024-01-01T10:00:00+02:00";
        let d = diff(t, t).unwrap();
        assert_eq!((d.from.as_str(), d.to.as_str()), (t, t));
        let d = diff("2024-01-01T00:00:00Z", "2024-01-02T00:00:00Z").unwrap();
        assert_eq!(d.from, "2024-01-01T00:00:00+00:00");
        assert_eq!(d.to, "2024-01-02T00:00:00+00:00");
        // Without two offsets there is no instant to name.
        assert_eq!(diff("2024-01-01", "2024-01-02T00:00:00Z").unwrap().to, "2024-01-02");
    }

    #[test]
    fn largest_year_does_not_panic() {
        assert_eq!(diff("+262142-12-01", "+262142-12-31").unwrap().days, 30);
        assert!(diff("+262142-12-31T23:00-05:00", "+262142-12-31T23:00-06:00").is_err());
    }
}
