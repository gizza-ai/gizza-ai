//! date-add-subtract core — pure compute, shared by the chat skill block and the web page.
//! No wafer/wasm-bindgen deps.
//!
//! Shifts a date (or datetime) forward or backward by a duration expressed in
//! years, months, weeks, days, hours, minutes and seconds, and reports the
//! resulting date with the details people actually want next: the weekday, the
//! long-form date, the ISO week, the day of the year and how many calendar days
//! were crossed.
//!
//! Two counting modes:
//! - **Calendar** (default) — every day counts.
//! - **Business-day** (`skip_weekends` and/or a `holidays` list) — the day steps
//!   land only on working days; weekends and listed holidays are stepped over.
//!   Which days count as the weekend is configurable (`weekend_days`) so
//!   Friday–Saturday and Thursday–Friday weekends are supported too.
//!
//! Order of operations is fixed and documented so results are reproducible:
//! years + months first (as calendar months, with the day-of-month clamped to
//! the target month's length), then the day steps (weeks × 7 + days), then the
//! time components as a plain duration. All math is naive (timezone-free) civil
//! time — inputs are interpreted as-is. The one exception is the Unix timestamp,
//! which honours a UTC offset written on the start datetime.

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Weekday};
use serde::Serialize;

/// Hard cap on the number of working-day steps a single call may take (the
/// business-day walk is day-by-day, so this bounds the work). ≈ 800 years.
pub const MAX_BUSINESS_DAY_STEPS: i64 = 200_000;
/// Hard cap on how many holiday dates may be supplied.
pub const MAX_HOLIDAYS: usize = 1_000;

/// Per-unit magnitude caps. Anything larger is rejected with a clear message
/// rather than silently overflowing the calendar.
const CAP_YEARS: f64 = 10_000.0;
const CAP_MONTHS: f64 = 120_000.0;
const CAP_WEEKS: f64 = 520_000.0;
const CAP_DAYS: f64 = 3_650_000.0;
const CAP_HOURS: f64 = 87_600_000.0;
const CAP_MINUTES: f64 = 1_000_000_000.0;
const CAP_SECONDS: f64 = 1_000_000_000.0;

/// The current moment, supplied by each surface so the core stays deterministic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Now {
    /// Wall-clock time: UTC for the CLI, the device's local time on the page.
    pub local: NaiveDateTime,
    /// Offset of that wall clock from UTC, in seconds.
    pub utc_offset: i32,
}

/// Everything the tool takes, as supplied by a surface (chat/CLI/page). Numeric
/// fields are `Option` so "not supplied" is distinct from an explicit 0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Inputs {
    /// Start date or datetime. Blank (or `today`/`tomorrow`/`yesterday`/`now`)
    /// resolves against the [`Now`] passed to [`shift`].
    pub date: String,
    /// `add` (default) or `subtract`.
    pub operation: String,
    pub years: Option<f64>,
    pub months: Option<f64>,
    pub weeks: Option<f64>,
    pub days: Option<f64>,
    pub hours: Option<f64>,
    pub minutes: Option<f64>,
    pub seconds: Option<f64>,
    /// Count only working days for the day steps.
    pub skip_weekends: Option<bool>,
    /// Which days form the weekend: `sat-sun` (default), `fri-sat`, `thu-fri`,
    /// `sun-only`, `fri-only` or `none`. Skipped when `skip_weekends` is on, and
    /// always what `is_weekend` in the result refers to.
    pub weekend_days: String,
    /// Comma/semicolon/newline-separated dates to treat as non-working days.
    pub holidays: String,
}

/// Structured result of a date shift.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DateShift {
    /// The start date, normalized to `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM:SS`.
    pub input: String,
    /// `add` or `subtract` — the direction that was applied.
    pub operation: String,
    /// Human-readable offset that was applied, e.g. `90 days` or
    /// `1 year, 2 months and 10 business days`. `none` when every unit was 0.
    /// Business-day mode counts a week as 7 business days and reports it so.
    pub applied: String,
    /// True when weekends and/or holidays were stepped over.
    pub business_day_mode: bool,
    /// Which days were treated as non-working, e.g.
    /// `Saturday, Sunday + 2 holiday dates`. `null` in calendar mode.
    pub non_working_days: Option<String>,
    /// The resulting date, normalized (date only when the time is midnight).
    pub result: String,
    /// The resulting date as `YYYY-MM-DD` (always present).
    pub result_date: String,
    /// The resulting wall-clock time as `HH:MM:SS` (always present).
    pub result_time: String,
    /// Long form of the resulting date, e.g. `Thursday, 17 September 2026`.
    pub result_long: String,
    /// Weekday name of the result, e.g. `Thursday`.
    pub weekday: String,
    /// True when the result falls on one of the `weekend_days`.
    pub is_weekend: bool,
    /// Day of the year of the result, 1–366.
    pub day_of_year: u32,
    /// ISO-8601 week of the result, e.g. `2026-W38`.
    pub iso_week: String,
    /// Calendar quarter the result falls in, e.g. `Q3 2026`.
    pub quarter: String,
    /// True when the result's year is a leap year.
    pub is_leap_year: bool,
    /// Number of days in the result's month (28–31).
    pub days_in_result_month: u32,
    /// Signed number of calendar days between the input date and the result
    /// date (negative when the result is earlier).
    pub calendar_days_moved: i64,
    /// Signed number of working days stepped in business-day mode; `null` in
    /// calendar mode.
    pub business_days_moved: Option<i64>,
    /// How many weekend/holiday days were stepped over (0 in calendar mode).
    pub skipped_days: i64,
    /// The result as a Unix timestamp. The wall clock is read at the UTC offset
    /// written on the start datetime, or as UTC when it has none.
    pub result_unix: i64,
    /// Stage-by-stage working, in the order the units are applied: months (years
    /// folded in) → day steps → time components. One entry per stage that moved
    /// the clock, so a result can always be checked by hand.
    pub steps: Vec<String>,
    /// Human-readable one-line answer.
    pub summary: String,
}

/// Parse a flexible date or datetime string into a naive datetime, plus the UTC
/// offset in seconds that was written on it (0 when there was none).
///
/// Accepts (in order):
/// - the relative keywords `today`, `tomorrow`, `yesterday` (at midnight)
/// - `now`: the current time when `clock_units` says that hours, minutes or
///   seconds are being added, otherwise the same as `today`
/// - RFC-3339 with offset/Z (`2026-06-19T08:30:00Z`, `...+02:00`) — the
///   wall-clock value is kept as written, without any fraction of a second
/// - `YYYY-MM-DDTHH:MM[:SS]` / `YYYY-MM-DD HH:MM[:SS]`
/// - any date [`parse_date_only`] takes (midnight), optionally followed by a
///   clock time, see [`parse_clock`]
///
/// The year needs four digits everywhere, see [`check_year`].
fn parse_datetime(s: &str, now: Now, clock_units: bool) -> Result<(NaiveDateTime, i32), String> {
    let t = s.trim();
    if clock_units && t.eq_ignore_ascii_case("now") {
        let local = now.local.with_nanosecond(0).unwrap_or(now.local);
        return Ok((local, now.utc_offset));
    }
    let today = now.local.date();
    let relative = match t.to_ascii_lowercase().as_str() {
        "" | "today" | "now" => Some(Some(today)),
        "tomorrow" => Some(today.succ_opt()),
        "yesterday" => Some(today.pred_opt()),
        _ => None,
    };
    if let Some(day) = relative {
        return day
            .map(|d| (midnight(d), 0))
            .ok_or_else(|| "date is out of range".to_string());
    }

    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(t) {
        let offset = dt.offset().local_minus_utc();
        return Ok((no_leap_second(t, dt.naive_local())?, offset));
    }

    for fmt in [
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M",
        "%Y/%m/%d %H:%M:%S",
        "%Y/%m/%d %H:%M",
    ] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(t, fmt) {
            check_year(t, dt.year())?;
            return Ok((no_leap_second(t, dt)?, 0));
        }
    }

    match split_clock(t) {
        Some((date, clock)) => {
            let day = parse_date_only(date)?;
            let (time, offset) = parse_clock(clock)
                .ok_or_else(|| bare_hour_error(t).unwrap_or_else(|| bad_time(t)))?;
            Ok((day.and_time(time), offset))
        }
        None => match parse_date_only(t) {
            Ok(d) => Ok((midnight(d), 0)),
            Err(e) => Err(bare_hour_error(t).unwrap_or_else(|| {
                if e.ends_with(DATE_FORMS) {
                    format!("{e}; a time can follow, as in 2026-06-19T08:30:00")
                } else {
                    e
                }
            })),
        },
    }
}

/// chrono reads `:60` as a leap second and then loses it in the arithmetic, so
/// the echoed input and the result would disagree.
fn no_leap_second(t: &str, dt: NaiveDateTime) -> Result<NaiveDateTime, String> {
    if dt.nanosecond() >= 1_000_000_000 {
        return Err(bad_time(t));
    }
    Ok(dt)
}

fn bad_time(t: &str) -> String {
    format!(
        "could not read the time in '{t}' — use e.g. 14:30, 14:30:59 or 2:30 PM, with \
         seconds from 00 to 59"
    )
}

/// Split a date followed by an hour without minutes, such as `2026-06-19 8pm`,
/// into the date, the hour and `AM`, `PM` or nothing.
fn split_bare_hour(t: &str) -> Option<(&str, &str, &'static str)> {
    // Lowercasing ASCII keeps every byte position.
    let lower = t.to_ascii_lowercase();
    let (body, half) = if let Some(b) = lower.strip_suffix("am") {
        (b.trim_end(), "AM")
    } else if let Some(b) = lower.strip_suffix("pm") {
        (b.trim_end(), "PM")
    } else {
        (lower.as_str(), "")
    };
    let start = body.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let before = &t[..start];
    let date = before
        .strip_suffix(['T', 't'])
        .filter(|d| d.ends_with(|c: char| c.is_ascii_digit()))
        .or_else(|| {
            before
                .ends_with(char::is_whitespace)
                .then(|| before.trim_end())
        })?;
    let hour = &t[start..body.len()];
    ((1..=2).contains(&hour.len()) && !date.is_empty() && !date.contains(':'))
        .then_some((date, hour, half))
}

/// The error for a time without minutes, spelling out what to write instead.
/// `None` when `t` does not end in one.
fn bare_hour_error(t: &str) -> Option<String> {
    let (date, hour, half) = split_bare_hour(t)?;
    if let Err(e) = parse_date_only(date) {
        // `8pm` can only be a time, so then the date is what is wrong.
        return (!half.is_empty()).then_some(e);
    }
    let full = format!("{hour}:00 {half}");
    let full = full.trim_end();
    Some(if parse_clock(full).is_some() {
        format!("the time in '{t}' needs minutes — write {full}")
    } else {
        bad_time(t)
    })
}

/// Split `<date>T<time>` or `<date> <time>`. Without a `T` between two digits,
/// the time starts at the first word that has a colon.
fn split_clock(t: &str) -> Option<(&str, &str)> {
    let b = t.as_bytes();
    let digit = |i: usize| b.get(i).is_some_and(u8::is_ascii_digit);
    if let Some(i) =
        (1..b.len()).find(|&i| matches!(b[i], b'T' | b't') && digit(i - 1) && digit(i + 1))
    {
        return Some((&t[..i], &t[i + 1..]));
    }
    let colon = t.find(':')?;
    let (space, c) = t[..colon]
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_whitespace())?;
    Some((t[..space].trim_end(), &t[space + c.len_utf8()..]))
}

/// Parse `H:MM[:SS[.fff]]`, an optional AM/PM and an optional `Z` or `±HH:MM`
/// into the time and the UTC offset in seconds. A fraction is dropped, as it is
/// for RFC-3339 input.
fn parse_clock(s: &str) -> Option<(NaiveTime, i32)> {
    let number = |p: &str, max: u32| -> Option<u32> {
        let ok = (1..=2).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit());
        ok.then(|| p.parse().ok()).flatten().filter(|n| *n <= max)
    };
    let mut s = s.trim().to_ascii_lowercase();
    let mut offset = 0;
    if let Some(rest) = s.strip_suffix('z') {
        s = rest.trim_end().to_string();
    } else if let Some(i) = s.find(['+', '-']) {
        let (h, m) = s[i + 1..].split_once(':')?;
        if h.len() != 2 || m.len() != 2 {
            return None;
        }
        offset = (number(h, 23)? * 3_600 + number(m, 59)? * 60) as i32;
        if s[i..].starts_with('-') {
            offset = -offset;
        }
        s = s[..i].trim_end().to_string();
    }
    let half = [("am", 0), ("pm", 12)]
        .into_iter()
        .find_map(|(suffix, add)| Some((s.strip_suffix(suffix)?.trim_end(), add)));
    let (clock, half) = half.map_or((s.as_str(), None), |(rest, add)| (rest, Some(add)));

    let mut parts = clock.split(':');
    let mut hour = number(parts.next()?, 23)?;
    let minutes = parts.next()?;
    let mut seconds = parts.next();
    if let Some((whole, fraction)) = seconds.and_then(|s| s.split_once('.')) {
        if fraction.is_empty() || !fraction.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        seconds = Some(whole);
    }
    if parts.next().is_some() || minutes.len() != 2 || seconds.is_some_and(|s| s.len() != 2) {
        return None;
    }
    if let Some(add) = half {
        if !(1..=12).contains(&hour) {
            return None;
        }
        hour = hour % 12 + add;
    }
    let time = NaiveTime::from_hms_opt(
        hour,
        number(minutes, 59)?,
        number(seconds.unwrap_or("0"), 59)?,
    )?;
    Some((time, offset))
}

/// Parse the date-only forms (used for the start date and for holiday entries):
/// `YYYY-MM-DD`, `YYYYMMDD`, `YYYY/MM/DD`, `MM/DD/YYYY`, `DD.MM.YYYY` and
/// month-name forms such as `June 19, 2026`, `19 Jun 2026`, `5th March 2025` or
/// `Wednesday, 5 March 2025`.
fn parse_date_only(t: &str) -> Result<NaiveDate, String> {
    if let Some(d) = match_date(t)? {
        return Ok(d);
    }
    if t.len() == 8 && t.bytes().all(|b| b.is_ascii_digit()) {
        let n = |r: std::ops::Range<usize>| t[r].parse::<u32>().unwrap_or(0);
        if let Some(d) = NaiveDate::from_ymd_opt(n(0..4) as i32, n(4..6), n(6..8)) {
            return Ok(d);
        }
    }

    let (weekday, plain) = tidy_date(t);
    if let Some(d) = match_date(&plain)? {
        return match weekday {
            Some(w) if w != d.weekday() => Err(format!(
                "'{t}' does not match the calendar — {} is a {}, not a {}",
                d.format("%-d %B %Y"),
                weekday_name(d.weekday()),
                weekday_name(w)
            )),
            _ => Ok(d),
        };
    }
    Err(format!(
        "could not parse '{t}' as a date — {}",
        date_hint(&plain)
    ))
}

/// Reduce the usual spellings of a written-out date to the ones [`match_date`]
/// knows: no commas, no `st`/`nd`/`rd`/`th`, `Sep` for `Sept`, no full stop
/// after a word. A leading weekday is split off so it can be checked.
fn tidy_date(t: &str) -> (Option<Weekday>, String) {
    let mut weekday = None;
    let mut words: Vec<String> = Vec::new();
    for word in t.replace(',', " ").split_whitespace() {
        let mut word = word.to_ascii_lowercase();
        if word.starts_with(|c: char| c.is_ascii_alphabetic()) {
            word = word.trim_end_matches('.').to_string();
        }
        if words.is_empty() && weekday.is_none() {
            weekday = match word.as_str() {
                "tues" => Some(Weekday::Tue),
                "weds" => Some(Weekday::Wed),
                "thur" | "thurs" => Some(Weekday::Thu),
                other => other.parse().ok(),
            };
            if weekday.is_some() {
                continue;
            }
        }
        if word == "sept" {
            word = "sep".into();
        }
        let day = ["st", "nd", "rd", "th"]
            .iter()
            .find_map(|suffix| word.strip_suffix(suffix))
            .filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        words.push(day.map_or(word.clone(), str::to_string));
    }
    (weekday, words.join(" "))
}

/// The general hint for a date that could not be parsed.
const DATE_FORMS: &str = "use e.g. 2026-06-19, 19 June 2026 or 06/19/2026 (month first)";

/// What to write instead of a date that could not be parsed.
fn date_hint(t: &str) -> String {
    let parts: Vec<&str> = t.split('/').map(str::trim).collect();
    let numeric = |p: &&str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    if parts.len() == 3 && parts.iter().all(numeric) && parts[2].len() == 4 {
        let n = |i: usize| parts[i].parse::<u32>().unwrap_or(0);
        return match NaiveDate::from_ymd_opt(n(2) as i32, n(1), n(0)) {
            Some(d) => format!(
                "slash dates are read as MM/DD/YYYY; for {} use {} or {}",
                d.format("%-d %B %Y"),
                d.format("%d.%m.%Y"),
                d.format("%Y-%m-%d")
            ),
            None => "slash dates are read as MM/DD/YYYY, e.g. 06/19/2026; write a day-first \
                     date as 19.06.2026 or 2026-06-19"
                .to_string(),
        };
    }
    dash_hint(t).unwrap_or_else(|| DATE_FORMS.into())
}

/// The hint for `25-12-2026`, `12-25-2026` and `1-Jan-2025`. Where both orders
/// are real dates it names both rather than picking one.
fn dash_hint(t: &str) -> Option<String> {
    let parts: Vec<&str> = t.split('-').map(str::trim).collect();
    let numeric = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    let &[a, b, c] = parts.as_slice() else {
        return None;
    };
    if numeric(a) && numeric(b) && numeric(c) && c.len() == 4 {
        let n = |p: &str| p.parse::<u32>().unwrap_or(0);
        let mut readings: Vec<NaiveDate> = [(n(b), n(a)), (n(a), n(b))]
            .into_iter()
            .filter_map(|(month, day)| NaiveDate::from_ymd_opt(n(c) as i32, month, day))
            .collect();
        readings.dedup();
        if readings.is_empty() {
            return Some("dash dates are read as YYYY-MM-DD, e.g. 2026-06-19".into());
        }
        let readings: Vec<String> = readings
            .iter()
            .map(|d| d.format("%Y-%m-%d for %-d %B %Y").to_string())
            .collect();
        return Some(format!(
            "dash dates are read as YYYY-MM-DD; write {}",
            readings.join(" or ")
        ));
    }
    let month_name = |p: &str| p.parse::<chrono::Month>().is_ok() || p == "sept";
    if !(month_name(a) || month_name(b)) || !numeric(c) {
        return None;
    }
    let example = match match_date(&tidy_date(&parts.join(" ")).1) {
        Ok(Some(d)) => d,
        _ => NaiveDate::from_ymd_opt(2026, 6, 19)?,
    };
    Some(format!(
        "write a month name with spaces, as in {}, or the date as {}",
        example.format("%-d %B %Y"),
        example.format("%Y-%m-%d")
    ))
}

/// Try the exact date formats. An `Err` means it matched but with a short year.
fn match_date(t: &str) -> Result<Option<NaiveDate>, String> {
    for fmt in [
        "%Y-%m-%d",
        "%Y/%m/%d",
        "%m/%d/%Y",
        "%d.%m.%Y",
        "%B %d, %Y",
        "%B %d %Y",
        "%d %B %Y",
        "%b %d, %Y",
        "%b %d %Y",
        "%d %b %Y",
    ] {
        if let Ok(d) = NaiveDate::parse_from_str(t, fmt) {
            check_year(t, d.year())?;
            return Ok(Some(d));
        }
    }
    Ok(None)
}

/// Refuse a year that was not written with at least four digits. chrono's `%Y`
/// also takes one to three, which reads `12/25/24` as the year 24, `1/2/24` as
/// 24 February of the year 1 and `Dec 2024` as 20 December of the year 24. The
/// year has to be a whole run of digits (or start a `YYYYMMDD`), as `Dec 20240`
/// would otherwise be 20 December 240. A minus is only a sign at the very start,
/// as in ISO 8601; in `15 March-2025` it is a dash.
fn check_year(t: &str, year: i32) -> Result<(), String> {
    let digits = format!("{:04}", year.unsigned_abs());
    let written = t
        .split(|c: char| !c.is_ascii_digit())
        .any(|run| run == digits || (run.len() == 8 && run.starts_with(&digits)));
    if written && (year >= 0 || t.starts_with('-')) {
        return Ok(());
    }
    Err(format!(
        "'{t}' is not a full date with a four-digit year — use e.g. 2026-06-19, \
         06/19/2026 or 19 June 2026"
    ))
}

fn midnight(d: NaiveDate) -> NaiveDateTime {
    d.and_time(NaiveTime::from_hms_opt(0, 0, 0).unwrap())
}

/// Step `dt` by whole calendar months, clamping the day-of-month to the target
/// month's length (Jan 31 + 1 month → Feb 28/29, like every date library).
fn add_months(dt: NaiveDateTime, months: i64) -> Result<NaiveDateTime, String> {
    let total = dt.year() as i64 * 12 + (dt.month() as i64 - 1) + months;
    let year = total.div_euclid(12);
    let month = total.rem_euclid(12) as u32 + 1;
    // chrono's calendar runs to ±262143; stop short of the edge so the
    // subsequent day/time steps can't wrap.
    if year < -262_142 || year > 262_142 {
        return Err("resulting date is out of range".into());
    }
    let year = year as i32;
    let day = dt.day().min(last_day_of_month(year, month)?);
    NaiveDate::from_ymd_opt(year, month, day)
        .map(|d| d.and_time(dt.time()))
        .ok_or_else(|| "resulting date is out of range".to_string())
}

fn last_day_of_month(year: i32, month: u32) -> Result<u32, String> {
    let (ny, nm) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    NaiveDate::from_ymd_opt(ny, nm, 1)
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .ok_or_else(|| "resulting date is out of range".to_string())
}

/// Read one numeric unit: absent → 0, must be a finite whole number within `cap`.
fn whole(label: &str, v: Option<f64>, cap: f64) -> Result<i64, String> {
    let x = v.unwrap_or(0.0);
    if !x.is_finite() {
        return Err(format!("{label} must be a finite number"));
    }
    if x.fract() != 0.0 {
        return Err(format!(
            "{label} must be a whole number of {label} (got {x}) — use a smaller \
             unit instead, e.g. 36 hours rather than 1.5 days"
        ));
    }
    if x.abs() > cap {
        return Err(format!(
            "{label} must be between {} and {} (got {x})",
            -(cap as i64),
            cap as i64
        ));
    }
    Ok(x as i64)
}

/// `add` (default) → +1, `subtract` → -1.
fn direction(operation: &str) -> Result<(&'static str, i64), String> {
    match operation.trim().to_ascii_lowercase().as_str() {
        "" | "add" | "plus" | "+" | "after" | "forward" => Ok(("add", 1)),
        "subtract" | "sub" | "minus" | "-" | "before" | "back" | "ago" => Ok(("subtract", -1)),
        other => Err(format!(
            "operation must be 'add' or 'subtract' (got '{other}')"
        )),
    }
}

/// Split a holiday list on commas, semicolons and newlines (not spaces — so
/// `4 July 2026` stays one entry) and parse each entry.
fn parse_holidays(s: &str) -> Result<Vec<NaiveDate>, String> {
    let mut out: Vec<NaiveDate> = Vec::new();
    for group in s.split([';', '\n', '\r']) {
        let entries: Vec<&str> = group.split(',').map(str::trim).collect();
        for (k, t) in entries.iter().enumerate() {
            if t.is_empty() {
                continue;
            }
            if out.len() >= MAX_HOLIDAYS {
                return Err(format!(
                    "too many holidays — at most {MAX_HOLIDAYS} dates are supported"
                ));
            }
            let d = parse_date_only(t)
                .map_err(|e| format!("holiday list: {}", holiday_error(&entries[k..], e)))?;
            if !out.contains(&d) {
                out.push(d);
            }
        }
    }
    out.sort_unstable();
    Ok(out)
}

/// Explain why the first of these comma-separated entries is not a date. `e` is
/// what [`parse_date_only`] said about it.
fn holiday_error(entries: &[&str], e: String) -> String {
    let t = entries[0];
    // `July 4, 2026` and `Wednesday, March 5, 2025`, cut up by their own commas.
    for n in 2..=3 {
        let whole = entries.get(..n).map(|parts| parts.join(", "));
        if let Some((d, whole)) = whole.and_then(|w| Some((parse_date_only(&w).ok()?, w))) {
            return format!(
                "commas separate entries, so '{whole}' was split up — write {} or {}",
                d.format("%-d %B %Y"),
                d.format("%Y-%m-%d")
            );
        }
    }
    let date = split_clock(t)
        .map(|(date, _)| date)
        .or_else(|| split_bare_hour(t).map(|(date, ..)| date));
    if let Some(d) = date.and_then(|date| parse_date_only(date).ok()) {
        return format!(
            "'{t}' has a time, but holidays are whole days — write {}",
            d.format("%Y-%m-%d")
        );
    }
    if entries.len() > 1 && e.ends_with(DATE_FORMS) {
        return format!("{e}; commas separate entries, so a date cannot contain one");
    }
    e
}

/// Which weekdays form the non-working weekend. Empty = none.
fn parse_weekend_days(s: &str) -> Result<Vec<Weekday>, String> {
    match s.trim().to_ascii_lowercase().replace('_', "-").as_str() {
        "" | "sat-sun" => Ok(vec![Weekday::Sat, Weekday::Sun]),
        "fri-sat" => Ok(vec![Weekday::Fri, Weekday::Sat]),
        "thu-fri" => Ok(vec![Weekday::Thu, Weekday::Fri]),
        "sun-only" => Ok(vec![Weekday::Sun]),
        "fri-only" => Ok(vec![Weekday::Fri]),
        "none" => Ok(Vec::new()),
        other => Err(format!(
            "weekend_days must be one of sat-sun, fri-sat, thu-fri, sun-only, \
             fri-only or none (got '{other}')"
        )),
    }
}

fn weekday_name(w: Weekday) -> &'static str {
    match w {
        Weekday::Mon => "Monday",
        Weekday::Tue => "Tuesday",
        Weekday::Wed => "Wednesday",
        Weekday::Thu => "Thursday",
        Weekday::Fri => "Friday",
        Weekday::Sat => "Saturday",
        Weekday::Sun => "Sunday",
    }
}

/// `+13` / `-4` — steps always carry their direction so the working reads back.
fn signed(n: i64) -> String {
    if n < 0 {
        n.to_string()
    } else {
        format!("+{n}")
    }
}

fn plural(n: i64, unit: &str) -> String {
    format!("{} {unit}{}", n.abs(), if n.abs() == 1 { "" } else { "s" })
}

/// Compute the shifted date. `now` supplies the clock for a blank/relative
/// `date` so the core stays deterministic and each surface brings its own clock.
pub fn shift(inputs: &Inputs, now: Now) -> Result<DateShift, String> {
    let clock_units = [inputs.hours, inputs.minutes, inputs.seconds]
        .into_iter()
        .any(|n| n.is_some_and(|n| n != 0.0));
    let (start, utc_offset) = parse_datetime(&inputs.date, now, clock_units)?;
    let (operation, sign) = direction(&inputs.operation)?;

    let years = whole("years", inputs.years, CAP_YEARS)?;
    let months = whole("months", inputs.months, CAP_MONTHS)?;
    let weeks = whole("weeks", inputs.weeks, CAP_WEEKS)?;
    let days = whole("days", inputs.days, CAP_DAYS)?;
    let hours = whole("hours", inputs.hours, CAP_HOURS)?;
    let minutes = whole("minutes", inputs.minutes, CAP_MINUTES)?;
    let seconds = whole("seconds", inputs.seconds, CAP_SECONDS)?;

    let holidays = parse_holidays(&inputs.holidays)?;
    let weekend = parse_weekend_days(&inputs.weekend_days)?;
    let skip_weekends = inputs.skip_weekends.unwrap_or(false);
    let business_day_mode = skip_weekends || !holidays.is_empty();
    let mut steps: Vec<String> = Vec::new();

    // Step 1 — calendar months (years fold into months).
    let month_steps = sign
        .checked_mul(
            years
                .checked_mul(12)
                .and_then(|y| y.checked_add(months))
                .ok_or_else(|| "resulting date is out of range".to_string())?,
        )
        .ok_or_else(|| "resulting date is out of range".to_string())?;
    let mut cur = add_months(start, month_steps)?;
    if month_steps != 0 {
        steps.push(format!(
            "{} months (years folded in): {} → {}",
            signed(month_steps),
            fmt_dt(start),
            fmt_dt(cur)
        ));
    }
    let after_months = cur;

    // Step 2 — day steps: weeks × 7 + days, walked over working days only in
    // business-day mode.
    let day_steps = weeks
        .checked_mul(7)
        .and_then(|w| w.checked_add(days))
        .ok_or_else(|| "resulting date is out of range".to_string())?;
    // Time components, applied in step 3 but needed for the roll direction.
    let time_secs = sign
        * hours
            .checked_mul(3_600)
            .and_then(|h| minutes.checked_mul(60).map(|m| h + m))
            .and_then(|hm| hm.checked_add(seconds))
            .ok_or_else(|| "resulting date is out of range".to_string())?;
    let mut skipped_days = 0i64;
    let mut business_days_moved = None;
    // Set to `next` or `previous` when the date had to roll to a working day.
    let mut rolled = None;

    if business_day_mode {
        let countable = |d: NaiveDate| {
            !(skip_weekends && weekend.contains(&d.weekday()))
                && holidays.binary_search(&d).is_err()
        };
        let signed_steps = sign * day_steps;
        if signed_steps.abs() > MAX_BUSINESS_DAY_STEPS {
            return Err(format!(
                "business-day mode supports at most {MAX_BUSINESS_DAY_STEPS} working-day \
                 steps per call (got {}) — turn off weekend/holiday skipping for spans \
                 that large",
                signed_steps.abs()
            ));
        }
        let step = if signed_steps >= 0 { 1 } else { -1 };
        let mut remaining = signed_steps.abs();
        while remaining > 0 {
            cur = cur
                .checked_add_signed(Duration::days(step))
                .ok_or_else(|| "resulting date is out of range".to_string())?;
            if countable(cur.date()) {
                remaining -= 1;
            } else {
                skipped_days += 1;
            }
        }
        // With no day steps, the date can still be a non-working day: roll to the
        // nearest working day in the direction of travel, which is that of the
        // first unit that moves the date, or of the operation when none does.
        if !countable(cur.date()) {
            let step = [month_steps, time_secs, sign]
                .into_iter()
                .find(|n| *n != 0)
                .map_or(1, i64::signum);
            rolled = Some(if step < 0 { "previous" } else { "next" });
            while !countable(cur.date()) {
                cur = cur
                    .checked_add_signed(Duration::days(step))
                    .ok_or_else(|| "resulting date is out of range".to_string())?;
                skipped_days += 1;
            }
        }
        business_days_moved = Some(signed_steps);
    } else {
        cur = cur
            .checked_add_signed(Duration::days(sign * day_steps))
            .ok_or_else(|| "resulting date is out of range".to_string())?;
    }

    if let Some(which) = rolled {
        steps.push(format!(
            "rolled to the {which} working day: {} → {}",
            fmt_dt(after_months),
            fmt_dt(cur)
        ));
    } else if cur != after_months {
        steps.push(format!(
            "{} {}: {} → {}",
            signed(sign * day_steps),
            if business_day_mode {
                "working-day steps"
            } else {
                "days"
            },
            fmt_dt(after_months),
            fmt_dt(cur)
        ));
    }
    let after_days = cur;

    // Step 3 — time components as a plain duration.
    let end = cur
        .checked_add_signed(Duration::seconds(time_secs))
        .ok_or_else(|| "resulting date is out of range".to_string())?;
    if time_secs != 0 {
        steps.push(format!(
            "{} seconds of clock time: {} → {}",
            signed(time_secs),
            fmt_dt(after_days),
            fmt_dt(end)
        ));
    }

    // Non-zero units as entered. A business "week" is 7 working days, not the 5
    // people expect, so it is spelled out as days.
    let (weeks, days, day_unit) = if business_day_mode {
        (0, day_steps, "business day")
    } else {
        (weeks, days, "day")
    };
    let units: Vec<(i64, &str)> = [
        (years, "year"),
        (months, "month"),
        (weeks, "week"),
        (days, day_unit),
        (hours, "hour"),
        (minutes, "minute"),
        (seconds, "second"),
    ]
    .into_iter()
    .filter(|(n, _)| *n != 0)
    .collect();
    let applied = if units.is_empty() {
        "none".to_string()
    } else {
        join_units(&units)
    };
    let result_date = end.date();
    let result_long = format!(
        "{} {}",
        result_date.format("%A, %-d %B"),
        prose_year(result_date.year())
    );
    let result_time = end.format("%H:%M:%S").to_string();
    let summary = build_summary(&units, sign, &fmt_dt(start), rolled, &result_long, end);

    // Which days the business-day walk treated as non-working, spelled out so a
    // reader can check the count by hand. `None` in plain calendar mode.
    let non_working_days = business_day_mode.then(|| {
        let mut parts: Vec<String> = Vec::new();
        if skip_weekends && !weekend.is_empty() {
            parts.push(
                weekend
                    .iter()
                    .map(|w| weekday_name(*w))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        if !holidays.is_empty() {
            parts.push(plural(holidays.len() as i64, "holiday date"));
        }
        if parts.is_empty() {
            "none".to_string()
        } else {
            parts.join(" + ")
        }
    });
    let days_in_result_month = last_day_of_month(result_date.year(), result_date.month())?;
    let is_leap_year = last_day_of_month(result_date.year(), 2)? == 29;

    Ok(DateShift {
        input: fmt_dt(start),
        operation: operation.to_string(),
        applied,
        business_day_mode,
        non_working_days,
        result: fmt_dt(end),
        result_date: result_date.format("%Y-%m-%d").to_string(),
        result_time,
        result_long,
        weekday: result_date.format("%A").to_string(),
        is_weekend: weekend.contains(&result_date.weekday()),
        day_of_year: result_date.ordinal(),
        iso_week: result_date.format("%G-W%V").to_string(),
        quarter: format!(
            "Q{} {}",
            (result_date.month() - 1) / 3 + 1,
            prose_year(result_date.year())
        ),
        is_leap_year,
        days_in_result_month,
        calendar_days_moved: (result_date - start.date()).num_days(),
        business_days_moved,
        skipped_days,
        result_unix: end.and_utc().timestamp() - i64::from(utc_offset),
        steps,
        summary,
    })
}

/// The year as people write it. ISO dates put a `+` before years above 9999 and
/// count 1 BC as year 0000 and 2 BC as -0001; neither belongs in a sentence.
fn prose_year(year: i32) -> String {
    if year < 1 {
        format!("{} BC", 1 - year)
    } else {
        format!("{year:04}")
    }
}

fn fmt_dt(dt: NaiveDateTime) -> String {
    if dt.hour() == 0 && dt.minute() == 0 && dt.second() == 0 {
        dt.format("%Y-%m-%d").to_string()
    } else {
        dt.format("%Y-%m-%dT%H:%M:%S").to_string()
    }
}

/// "1 year, 2 months and 10 business days", signs kept.
fn join_units(units: &[(i64, &str)]) -> String {
    let mut parts: Vec<String> = units
        .iter()
        .map(|(n, unit)| format!("{n} {unit}{}", if n.abs() == 1 { "" } else { "s" }))
        .collect();
    let last = parts.pop().unwrap_or_default();
    if parts.is_empty() {
        last
    } else {
        format!("{} and {last}", parts.join(", "))
    }
}

/// One-line answer. `sign` is the operation's direction; a negative unit runs
/// against it, so amounts are worded by where they actually went.
fn build_summary(
    units: &[(i64, &str)],
    sign: i64,
    input: &str,
    rolled: Option<&str>,
    result_long: &str,
    end: NaiveDateTime,
) -> String {
    let clock = if end.hour() == 0 && end.minute() == 0 && end.second() == 0 {
        String::new()
    } else if end.second() == 0 {
        format!(" at {}", end.format("%H:%M"))
    } else {
        format!(" at {}", end.format("%H:%M:%S"))
    };
    if units.is_empty() {
        return match rolled {
            Some(which) => format!(
                "No offset applied — {input} is not a working day; the {which} working day \
                 is {result_long}{clock}"
            ),
            None => format!("No offset applied — {input} is {result_long}{clock}"),
        };
    }
    let going = |dir: i64| -> Vec<(i64, &str)> {
        units
            .iter()
            .filter(|(n, _)| n.signum() * sign == dir)
            .map(|(n, unit)| (n.abs(), *unit))
            .collect()
    };
    let (forward, back) = (going(1), going(-1));
    let shift = if back.is_empty() {
        format!("{} after {input}", join_units(&forward))
    } else if forward.is_empty() {
        format!("{} before {input}", join_units(&back))
    } else {
        format!(
            "{} forward and {} back from {input}",
            join_units(&forward),
            join_units(&back)
        )
    };
    let roll = rolled.map_or(String::new(), |which| {
        format!(", moved to the {which} working day,")
    });
    format!("{shift}{roll} is {result_long}{clock}")
}

/// Convenience wrapper returning the structured result as pretty JSON — used by
/// the web page (single string output) and the CLI/chat surface.
pub fn shift_json(inputs: &Inputs, now: Now) -> Result<String, String> {
    let s = shift(inputs, now)?;
    serde_json::to_string_pretty(&s).map_err(|e| format!("serialize failed: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 14:12:09 UTC, so a test sees it when a time of day leaks into `today`.
    fn today() -> Now {
        let day = NaiveDate::from_ymd_opt(2026, 9, 23).unwrap();
        Now {
            local: day.and_hms_milli_opt(14, 12, 9, 987).unwrap(),
            utc_offset: 0,
        }
    }

    fn inputs(date: &str) -> Inputs {
        Inputs {
            date: date.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn adds_days_across_month_boundaries() {
        let mut i = inputs("2026-06-19");
        i.days = Some(90.0);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "2026-09-17");
        assert_eq!(s.weekday, "Thursday");
        assert_eq!(s.result_long, "Thursday, 17 September 2026");
        assert_eq!(s.calendar_days_moved, 90);
        assert_eq!(s.day_of_year, 260);
        assert_eq!(s.iso_week, "2026-W38");
        assert!(!s.business_day_mode);
        assert_eq!(s.business_days_moved, None);
        assert_eq!(s.applied, "90 days");
        assert_eq!(
            s.summary,
            "90 days after 2026-06-19 is Thursday, 17 September 2026"
        );
    }

    #[test]
    fn subtracts_days() {
        let mut i = inputs("2026-09-17");
        i.operation = "subtract".into();
        i.days = Some(90.0);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "2026-06-19");
        assert_eq!(s.operation, "subtract");
        assert_eq!(s.calendar_days_moved, -90);
        assert!(s
            .summary
            .contains("90 days before 2026-09-17 is Friday, 19 June 2026"));
    }

    #[test]
    fn month_end_is_clamped() {
        let mut i = inputs("2026-01-31");
        i.months = Some(1.0);
        assert_eq!(shift(&i, today()).unwrap().result, "2026-02-28");

        let mut i = inputs("2026-03-31");
        i.operation = "subtract".into();
        i.months = Some(1.0);
        assert_eq!(shift(&i, today()).unwrap().result, "2026-02-28");
    }

    #[test]
    fn leap_day_plus_one_year_clamps_to_feb_28() {
        let mut i = inputs("2024-02-29");
        i.years = Some(1.0);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "2025-02-28");
        assert_eq!(s.applied, "1 year");
    }

    #[test]
    fn leap_year_is_crossed_correctly() {
        let mut i = inputs("2024-02-28");
        i.days = Some(2.0);
        assert_eq!(shift(&i, today()).unwrap().result, "2024-03-01");
    }

    #[test]
    fn mixed_units_apply_months_then_days_then_time() {
        let mut i = inputs("2026-01-31T10:00:00");
        i.years = Some(1.0);
        i.months = Some(1.0);
        i.weeks = Some(2.0);
        i.days = Some(3.0);
        i.hours = Some(5.0);
        i.minutes = Some(30.0);
        let s = shift(&i, today()).unwrap();
        // 2026-01-31 +13 months → 2027-02-28, +17 days → 2027-03-17, +5h30m.
        assert_eq!(s.result, "2027-03-17T15:30:00");
        assert_eq!(s.result_date, "2027-03-17");
        assert_eq!(s.result_time, "15:30:00");
        assert_eq!(
            s.applied,
            "1 year, 1 month, 2 weeks, 3 days, 5 hours and 30 minutes"
        );
        assert!(s.summary.ends_with("at 15:30"));
    }

    #[test]
    fn time_shift_can_roll_the_date() {
        let mut i = inputs("2026-06-19T22:00:00");
        i.hours = Some(5.0);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "2026-06-20T03:00:00");
        assert_eq!(s.calendar_days_moved, 1);
    }

    #[test]
    fn negative_value_reverses_direction() {
        let mut i = inputs("2026-09-17");
        i.days = Some(-90.0);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "2026-06-19");
        assert_eq!(s.applied, "-90 days");
    }

    #[test]
    fn business_days_skip_weekends() {
        let mut i = inputs("2026-06-19"); // Friday
        i.days = Some(1.0);
        i.skip_weekends = Some(true);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "2026-06-22"); // Monday
        assert_eq!(s.weekday, "Monday");
        assert!(s.business_day_mode);
        assert_eq!(s.business_days_moved, Some(1));
        assert_eq!(s.skipped_days, 2);
        assert_eq!(s.calendar_days_moved, 3);
        assert_eq!(s.applied, "1 business day");
    }

    #[test]
    fn business_days_subtract() {
        let mut i = inputs("2026-06-22"); // Monday
        i.operation = "subtract".into();
        i.days = Some(5.0);
        i.skip_weekends = Some(true);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "2026-06-15");
        assert_eq!(s.business_days_moved, Some(-5));
    }

    #[test]
    fn holidays_are_skipped() {
        let mut i = inputs("2026-07-01");
        i.days = Some(3.0);
        i.skip_weekends = Some(true);
        i.holidays = "2026-07-03, 4 July 2026".into();
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "2026-07-07");
        assert!(s.business_day_mode);
    }

    #[test]
    fn holidays_alone_enable_business_mode_without_skipping_weekends() {
        let mut i = inputs("2026-07-02"); // Thursday
        i.days = Some(2.0);
        i.holidays = "2026-07-03".into();
        let s = shift(&i, today()).unwrap();
        // Jul 3 is skipped, so 2 days lands on Jul 5 (a Sunday — weekends count).
        assert_eq!(s.result, "2026-07-05");
        assert!(s.is_weekend);
        assert_eq!(s.skipped_days, 1);
    }

    #[test]
    fn month_shift_rolls_off_a_weekend_in_business_mode() {
        let mut i = inputs("2026-04-30"); // Thursday
        i.months = Some(1.0);
        i.skip_weekends = Some(true);
        let s = shift(&i, today()).unwrap();
        // 2026-05-30 is a Saturday → rolls forward to Monday 2026-06-01.
        assert_eq!(s.result, "2026-06-01");
        assert_eq!(s.weekday, "Monday");
        assert_eq!(s.skipped_days, 2);
        assert_eq!(s.business_days_moved, Some(0));
    }

    #[test]
    fn blank_date_uses_today() {
        let mut i = inputs("");
        i.days = Some(1.0);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.input, "2026-09-23");
        assert_eq!(s.result, "2026-09-24");
    }

    #[test]
    fn relative_keywords_resolve_against_today() {
        let mut i = inputs("tomorrow");
        i.days = Some(0.0);
        assert_eq!(shift(&i, today()).unwrap().result, "2026-09-24");
        let mut i = inputs("YESTERDAY");
        i.weeks = Some(1.0);
        assert_eq!(shift(&i, today()).unwrap().result, "2026-09-29");
    }

    #[test]
    fn zero_offset_reports_no_change() {
        let s = shift(&inputs("2026-06-19"), today()).unwrap();
        assert_eq!(s.applied, "none");
        assert_eq!(s.result, "2026-06-19");
        assert_eq!(s.calendar_days_moved, 0);
        assert_eq!(
            s.summary,
            "No offset applied — 2026-06-19 is Friday, 19 June 2026"
        );
    }

    #[test]
    fn accepts_alternative_date_formats() {
        for (given, want) in [
            ("2026/06/19", "2026-06-19"),
            ("06/19/2026", "2026-06-19"),
            ("19.06.2026", "2026-06-19"),
            ("June 19, 2026", "2026-06-19"),
            ("19 June 2026", "2026-06-19"),
            ("Jun 19 2026", "2026-06-19"),
            ("2026-06-19T08:30:00Z", "2026-06-19T08:30:00"),
            ("2026-06-19 08:30", "2026-06-19T08:30:00"),
        ] {
            let s = shift(&inputs(given), today()).unwrap();
            assert_eq!(s.input, want, "parsing {given}");
        }
    }

    #[test]
    fn unix_timestamp_is_utc_wall_clock() {
        let s = shift(&inputs("1970-01-02T00:00:01"), today()).unwrap();
        assert_eq!(s.result_unix, 86_401);
    }

    #[test]
    fn rejects_unparseable_date() {
        let err = shift(&inputs("not-a-date"), today()).unwrap_err();
        assert!(err.contains("could not parse 'not-a-date'"), "{err}");
    }

    #[test]
    fn rejects_fractional_units() {
        let mut i = inputs("2026-06-19");
        i.months = Some(1.5);
        let err = shift(&i, today()).unwrap_err();
        assert!(err.contains("months must be a whole number"), "{err}");
    }

    #[test]
    fn rejects_unknown_operation() {
        let mut i = inputs("2026-06-19");
        i.operation = "multiply".into();
        let err = shift(&i, today()).unwrap_err();
        assert!(
            err.contains("operation must be 'add' or 'subtract'"),
            "{err}"
        );
    }

    #[test]
    fn rejects_out_of_cap_units() {
        let mut i = inputs("2026-06-19");
        i.years = Some(20_000.0);
        let err = shift(&i, today()).unwrap_err();
        assert!(
            err.contains("years must be between -10000 and 10000"),
            "{err}"
        );
    }

    #[test]
    fn rejects_bad_holiday_entry() {
        let mut i = inputs("2026-06-19");
        i.days = Some(1.0);
        i.holidays = "2026-07-04, nope".into();
        let err = shift(&i, today()).unwrap_err();
        assert!(
            err.contains("holiday list: could not parse 'nope'"),
            "{err}"
        );
    }

    #[test]
    fn rejects_oversized_business_day_walk() {
        let mut i = inputs("2026-06-19");
        i.days = Some(300_000.0);
        i.skip_weekends = Some(true);
        let err = shift(&i, today()).unwrap_err();
        assert!(err.contains("business-day mode supports at most"), "{err}");
    }

    #[test]
    fn accepts_the_documented_year_cap_boundary() {
        let mut i = inputs("2026-06-19");
        i.years = Some(10_000.0);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "+12026-06-19");
    }

    #[test]
    fn years_need_four_digits() {
        // Not expanded to 20xx: the tool has never documented a short year.
        for given in [
            "12/25/24",
            "1/2/24",
            "01/02/24",
            "25.12.24",
            "24-01-15",
            "24/01/15",
            "Dec 25, 24",
            "25 Dec 24",
            "Dec 2024",
            "Dec 20240",
            "15 March-2025",
            "Jan 1-2025",
            "12/25/-2024",
            "25.12.-2024",
            "December 2024",
            "202-01-15",
            "+24-01-15",
            "24-01-15 10:00",
            "24-01-15T10:00:00",
            "1/2/24 10:00",
        ] {
            let err = shift(&inputs(given), today()).unwrap_err();
            assert!(err.contains("four-digit year"), "{given}: {err}");
            assert!(err.contains(given), "{given}: {err}");
        }
        let mut i = inputs("2023-12-29");
        i.days = Some(1.0);
        i.holidays = "2024-01-15; 1/1/24".into();
        let err = shift(&i, today()).unwrap_err();
        assert!(err.contains("holiday list: '1/1/24'"), "{err}");

        // A year written in full is still taken at its word.
        for (given, want) in [
            ("0024-12-25", "0024-12-25"),
            ("12/25/0024", "0024-12-25"),
            ("-0044-03-15", "-0044-03-15"),
            ("+12026-06-19", "+12026-06-19"),
        ] {
            assert_eq!(shift(&inputs(given), today()).unwrap().input, want);
        }
    }

    // Weekdays below are from the review and `cal`: 1 January 2024 was a Monday.
    #[test]
    fn clock_time_is_added_after_the_roll() {
        let mut i = inputs("2024-01-05T22:00"); // Friday
        i.hours = Some(5.0);
        i.skip_weekends = Some(true);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "2024-01-06T03:00:00"); // Saturday, as documented
        assert!(s.is_weekend);
        assert_eq!(s.skipped_days, 0);
    }

    #[test]
    fn business_weeks_are_reported_as_days() {
        let mut i = inputs("2024-01-01");
        i.weeks = Some(1.0);
        i.skip_weekends = Some(true);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "2024-01-10");
        assert_eq!(s.applied, "7 business days");
        assert_eq!(
            s.summary,
            "7 business days after 2024-01-01 is Wednesday, 10 January 2024"
        );
        i.days = Some(-7.0);
        assert_eq!(shift(&i, today()).unwrap().applied, "none");
        i.skip_weekends = None;
        assert_eq!(shift(&i, today()).unwrap().applied, "1 week and -7 days");
    }

    #[test]
    fn is_weekend_follows_weekend_days() {
        // 2024-05-31 is a Friday, 06-01 a Saturday, 06-02 a Sunday.
        for (weekend, fri, sat, sun) in [
            ("", false, true, true),
            ("sat-sun", false, true, true),
            ("fri-sat", true, true, false),
            ("thu-fri", true, false, false),
            ("sun-only", false, false, true),
            ("fri-only", true, false, false),
            ("none", false, false, false),
        ] {
            for (date, want) in [
                ("2024-05-31", fri),
                ("2024-06-01", sat),
                ("2024-06-02", sun),
            ] {
                let mut i = inputs(date);
                i.weekend_days = weekend.into();
                assert_eq!(
                    shift(&i, today()).unwrap().is_weekend,
                    want,
                    "{weekend} {date}"
                );
            }
        }
        let mut i = inputs("2024-06-01");
        i.days = Some(1.0);
        i.skip_weekends = Some(true);
        i.weekend_days = "fri-sat".into();
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "2024-06-02");
        assert!(!s.is_weekend);
    }

    #[test]
    fn unix_timestamp_honours_an_offset() {
        // Expected: `date -ud <instant> +%s` (GNU coreutils).
        for (given, want) in [
            ("2024-01-15T10:00:00+02:00", 1_705_309_200),
            ("2024-01-15T10:00:00-05:30", 1_705_336_200),
            ("2024-01-15T10:00:00Z", 1_705_316_400),
            ("2024-01-15T10:00:00", 1_705_316_400),
        ] {
            let mut i = inputs(given);
            i.hours = Some(1.0);
            let s = shift(&i, today()).unwrap();
            assert_eq!(s.result_unix, want, "{given}");
            assert_eq!(s.input, "2024-01-15T10:00:00");
            assert_eq!(s.result, "2024-01-15T11:00:00");
        }
    }

    #[test]
    fn page_worked_example_matches() {
        // By hand: 8 weekend days, plus 25 December and 1 January (both Fridays);
        // 26 December 2026 is a Saturday.
        let mut i = inputs("2026-12-18");
        i.days = Some(15.0);
        i.skip_weekends = Some(true);
        i.holidays = "2026-12-25, 2026-12-26, 2027-01-01".into();
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result_long, "Tuesday, 12 January 2027");
        assert_eq!((s.calendar_days_moved, s.skipped_days), (25, 10));
    }

    #[test]
    fn summary_says_when_the_date_was_rolled() {
        let mut i = inputs("2024-01-06"); // Saturday
        i.days = Some(0.0);
        i.skip_weekends = Some(true);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "2024-01-08");
        assert_eq!(
            s.summary,
            "No offset applied — 2024-01-06 is not a working day; the next working day is \
             Monday, 8 January 2024"
        );
        assert_eq!(
            s.steps,
            ["rolled to the next working day: 2024-01-06 → 2024-01-08"]
        );
    }

    #[test]
    fn month_shift_rolls_in_the_direction_of_travel() {
        // 2026-05-30 is a Saturday: back from June it rolls to Friday the 29th.
        for (operation, months) in [("subtract", 1.0), ("add", -1.0)] {
            let mut i = inputs("2026-06-30");
            i.operation = operation.into();
            i.months = Some(months);
            i.skip_weekends = Some(true);
            let s = shift(&i, today()).unwrap();
            assert_eq!(s.result, "2026-05-29");
            assert_eq!(s.skipped_days, 1);
            assert_eq!(
                s.summary,
                "1 month before 2026-06-30, moved to the previous working day, is \
                 Friday, 29 May 2026"
            );
        }
    }

    #[test]
    fn summary_words_the_real_direction() {
        let summary = |operation: &str, months: f64, days: f64| {
            let mut i = inputs("2024-01-15");
            i.operation = operation.into();
            i.months = Some(months);
            i.days = Some(days);
            shift(&i, today()).unwrap().summary
        };
        assert_eq!(
            summary("subtract", 0.0, -3.0),
            "3 days after 2024-01-15 is Thursday, 18 January 2024"
        );
        assert_eq!(
            summary("add", 0.0, -3.0),
            "3 days before 2024-01-15 is Friday, 12 January 2024"
        );
        assert_eq!(
            summary("add", 1.0, -3.0),
            "1 month forward and 3 days back from 2024-01-15 is Monday, 12 February 2024"
        );
        assert_eq!(
            summary("subtract", 1.0, -3.0),
            "3 days forward and 1 month back from 2024-01-15 is Monday, 18 December 2023"
        );
    }

    #[test]
    fn five_digit_years_have_a_plus_only_in_iso_fields() {
        let mut i = inputs("9999-12-31");
        i.days = Some(1.0);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "+10000-01-01");
        // The calendar repeats every 400 years, so this is 1 January 2000's weekday.
        assert_eq!(s.result_long, "Saturday, 1 January 10000");
        assert_eq!(shift(&inputs(&s.result), today()).unwrap().result, s.result);
    }

    // 2026-06-20 is a Saturday, 2026-06-19 a Friday (Python `datetime`).
    #[test]
    fn subtract_rolls_back_to_the_previous_working_day() {
        let run = |date: &str, set: fn(&mut Inputs)| {
            let mut i = inputs(date);
            i.operation = "subtract".into();
            i.skip_weekends = Some(true);
            set(&mut i);
            shift(&i, today()).unwrap()
        };
        let s = run("2026-06-20", |_| {});
        assert_eq!(s.result, "2026-06-19");
        assert_eq!((s.calendar_days_moved, s.skipped_days), (-1, 1));
        assert_eq!(
            s.summary,
            "No offset applied — 2026-06-20 is not a working day; the previous working day is \
             Friday, 19 June 2026"
        );
        // The clock time comes off after the roll, as documented.
        let s = run("2026-06-20", |i| i.hours = Some(5.0));
        assert_eq!(s.result, "2026-06-18T19:00:00");
        assert_eq!(
            s.summary,
            "5 hours before 2026-06-20, moved to the previous working day, is Thursday, \
             18 June 2026 at 19:00"
        );
        let s = run("2026-06-20T10:00", |i| i.minutes = Some(30.0));
        assert_eq!(s.result, "2026-06-19T09:30:00");
        let s = run("2026-06-20", |i| {
            i.skip_weekends = None;
            i.holidays = "2026-06-20".into();
        });
        assert_eq!(s.result, "2026-06-19");
        // Week and day amounts that cancel out leave only the operation.
        let s = run("2026-06-20", |i| {
            i.weeks = Some(1.0);
            i.days = Some(-7.0);
        });
        assert_eq!(s.result, "2026-06-19");
    }

    // The page describes this order. 2025-06-15 is a Sunday and 2025-01-04 a
    // Saturday (Python `datetime`): back to Friday first, then the clock hours.
    #[test]
    fn a_clock_offset_starts_from_the_rolled_day() {
        let run = |date: &str, operation: &str, hours: f64, skip: bool| {
            let mut i = inputs(date);
            i.operation = operation.into();
            i.hours = Some(hours);
            i.skip_weekends = Some(skip);
            shift(&i, today()).unwrap().result
        };
        let sunday = "2025-06-15T10:00";
        assert_eq!(run(sunday, "subtract", 11.0, true), "2025-06-12T23:00:00");
        assert_eq!(run(sunday, "subtract", 11.0, false), "2025-06-14T23:00:00");
        assert_eq!(
            run("Sat 4 Jan 2025", "add", -1.0, true),
            "2025-01-02T23:00:00"
        );
    }

    #[test]
    fn a_negative_time_amount_sets_the_roll_direction() {
        let run = |operation: &str, hours: f64| {
            let mut i = inputs("2026-06-20");
            i.operation = operation.into();
            i.hours = Some(hours);
            i.skip_weekends = Some(true);
            shift(&i, today()).unwrap().result
        };
        assert_eq!(run("add", -5.0), "2026-06-18T19:00:00");
        assert_eq!(run("add", 5.0), "2026-06-22T05:00:00");
        assert_eq!(run("subtract", -5.0), "2026-06-22T05:00:00");
    }

    #[test]
    fn slash_date_errors_name_the_month_first_order() {
        for given in ["13/04/2025", "13/04/2025 10:30"] {
            let err = shift(&inputs(given), today()).unwrap_err();
            assert_eq!(
                err,
                "could not parse '13/04/2025' as a date — slash dates are read as MM/DD/YYYY; \
                 for 13 April 2025 use 13.04.2025 or 2025-04-13"
            );
        }
        for given in ["02/30/2025", "31/02/2025", "99/99/2025"] {
            let err = shift(&inputs(given), today()).unwrap_err();
            assert!(err.contains("slash dates are read as MM/DD/YYYY"), "{err}");
        }
        // The two forms the message suggests, and the documented reading.
        for (given, want) in [
            ("13.04.2025", "2025-04-13"),
            ("2025-04-13", "2025-04-13"),
            ("03/04/2025", "2025-03-04"),
        ] {
            assert_eq!(shift(&inputs(given), today()).unwrap().input, want);
        }
    }

    // Every `want` restates the given date; weekdays are from Python `datetime`.
    #[test]
    fn accepts_common_spellings() {
        for (given, want) in [
            ("Sept 5 2025", "2025-09-05"),
            ("Sept. 5, 2025", "2025-09-05"),
            ("5th March 2025", "2025-03-05"),
            ("March 1st, 2025", "2025-03-01"),
            ("22ND Aug 2025", "2025-08-22"),
            ("Wednesday, 5 March 2025", "2025-03-05"),
            ("Weds 5 March 2025", "2025-03-05"),
            ("Wed 2025-03-05", "2025-03-05"),
            ("19 June, 2026", "2026-06-19"),
            ("20250105", "2025-01-05"),
            ("06/19/2026 10:30", "2026-06-19T10:30:00"),
            ("19.06.2026 10:30:15", "2026-06-19T10:30:15"),
            ("19 June 2026 9:05", "2026-06-19T09:05:00"),
            ("2026-06-19T08:30Z", "2026-06-19T08:30:00"),
            ("2026-06-19T08:30+02:00", "2026-06-19T08:30:00"),
            ("2025-01-05 2:30 PM", "2025-01-05T14:30:00"),
            ("2025-01-05 2:30pm", "2025-01-05T14:30:00"),
            ("2025-01-05T12:30 AM", "2025-01-05T00:30:00"),
            ("2025-01-05 12:30 PM", "2025-01-05T12:30:00"),
        ] {
            let s = shift(&inputs(given), today()).unwrap_or_else(|e| panic!("{given}: {e}"));
            assert_eq!(s.input, want, "{given}");
        }
        // The long form the tool prints can be typed back in.
        let long = shift(&inputs("2025-03-05"), today()).unwrap().result_long;
        assert_eq!(long, "Wednesday, 5 March 2025");
        assert_eq!(shift(&inputs(&long), today()).unwrap().result, "2025-03-05");
        // `date -ud 2026-06-19T08:30Z +%s`, and the same with +02:00.
        for (given, want) in [
            ("2026-06-19T08:30Z", 1_781_857_800),
            ("2026-06-19T08:30+02:00", 1_781_850_600),
        ] {
            assert_eq!(shift(&inputs(given), today()).unwrap().result_unix, want);
        }
    }

    #[test]
    fn lenient_spellings_do_not_guess() {
        let err = shift(&inputs("Monday, 5 March 2025"), today()).unwrap_err();
        assert!(
            err.contains("5 March 2025 is a Wednesday, not a Monday"),
            "{err}"
        );
        for given in ["5th March 25", "Sept 5, 25", "12/25/24 10:30"] {
            let err = shift(&inputs(given), today()).unwrap_err();
            assert!(err.contains("four-digit year"), "{given}: {err}");
        }
        for given in [
            "20251305",
            "2025010",
            "202501051",
            "Wednesday",
            "10:30",
            "5 2025",
            "2025-01-05 13:30 PM",
            "2025-01-05 0:30 AM",
            "2025-01-05 24:00",
            "01/05/2025 10:5",
            "2025-01-05 10:30 +2:00",
            "2025-01-05 10:30:15:20",
            "2025-01-05 é:30",
            "2025-01-05T",
            "T10:30",
        ] {
            let err = shift(&inputs(given), today()).unwrap_err();
            assert!(err.contains("could not"), "{given}: {err}");
        }
    }

    #[test]
    fn rejects_leap_seconds_and_drops_fractions() {
        for given in [
            "2025-01-05T14:30:60",
            "2016-12-31T23:59:60Z",
            "2025/01/05 14:30:60",
            "01/05/2025 14:30:60",
        ] {
            let err = shift(&inputs(given), today()).unwrap_err();
            assert!(err.contains("seconds from 00 to 59"), "{given}: {err}");
        }
        for given in ["2025-01-05T14:30:00.123Z", "2025-01-05T14:30:00.123"] {
            let s = shift(&inputs(given), today()).unwrap();
            assert_eq!(s.input, "2025-01-05T14:30:00");
            assert_eq!(s.result, "2025-01-05T14:30:00");
        }
    }

    // The calendar repeats every 400 years (146,097 days, a whole number of
    // weeks), so these are Python's weeks for 2000-12-31, 2024-12-31,
    // 2026-01-01, 2000-01-01 and 2000-01-03.
    #[test]
    fn iso_week_years_have_four_digits() {
        for (given, want) in [
            ("0001-01-01", "0000-W52"),
            ("0025-01-01", "0025-W01"),
            ("2026-01-02", "2026-W01"),
            ("+10000-01-02", "9999-W52"),
            ("+10000-01-04", "+10000-W01"),
        ] {
            let mut i = inputs(given);
            i.operation = "subtract".into();
            i.days = Some(1.0);
            let s = shift(&i, today()).unwrap();
            assert_eq!(s.iso_week, want, "{given}");
        }
    }

    // The schema lists only add and subtract; the page documents these.
    #[test]
    fn documented_operation_aliases() {
        for (names, want) in [
            (["add", "plus", "+", "after", "forward"].as_slice(), "add"),
            (
                &["subtract", "sub", "minus", "-", "before", "back", "ago"],
                "subtract",
            ),
        ] {
            for name in names {
                let mut i = inputs("2026-06-19");
                i.operation = name.to_string();
                assert_eq!(shift(&i, today()).unwrap().operation, want, "{name}");
            }
        }
    }

    // Expected values: GNU date, `date -ud '2026-12-24 14:12:00 UTC 3 hours 30
    // minutes' +'%FT%T %s'` and the like.
    #[test]
    fn now_is_the_current_time_when_a_time_is_added() {
        let day = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
        let at = |utc_offset| Now {
            local: day.and_hms_milli_opt(14, 12, 0, 987).unwrap(),
            utc_offset,
        };
        let run = |date: &str, h: f64, m: f64, utc_offset| {
            let mut i = inputs(date);
            (i.hours, i.minutes) = (Some(h), Some(m));
            shift(&i, at(utc_offset)).unwrap()
        };
        let s = run("now", 3.0, 30.0, 0);
        assert_eq!(s.input, "2026-12-24T14:12:00");
        assert_eq!(s.result, "2026-12-24T17:42:00");
        assert_eq!(s.result_unix, 1_798_134_120);
        assert_eq!(
            s.summary,
            "3 hours and 30 minutes after 2026-12-24T14:12:00 is Thursday, 24 December 2026 at 17:42"
        );
        assert_eq!(run(" NOW ", -15.0, 0.0, 0).result, "2026-12-23T23:12:00");
        assert_eq!(run("now", 1.0, -60.0, 0).result, "2026-12-24T14:12:00");
        // On a device at +13:00 the same wall clock is 13 hours earlier.
        let s = run("now", 3.0, 30.0, 13 * 3_600);
        assert_eq!(s.result, "2026-12-24T17:42:00");
        assert_eq!(s.result_unix, 1_798_134_120 - 46_800);
        let mut i = inputs("now");
        i.seconds = Some(1.0);
        assert_eq!(shift(&i, at(0)).unwrap().result, "2026-12-24T14:12:01");

        // `today` stays midnight, and `now` without a time amount stays a date.
        assert_eq!(run("today", 3.0, 30.0, 0).result, "2026-12-24T03:30:00");
        assert_eq!(run("", 3.0, 30.0, 0).result, "2026-12-24T03:30:00");
        let mut i = inputs("now");
        (i.days, i.hours) = (Some(30.0), Some(0.0));
        let s = shift(&i, at(13 * 3_600)).unwrap();
        assert_eq!(s.result, "2027-01-23");
        assert_eq!(s.result_unix, 1_800_662_400);
    }

    #[test]
    fn holiday_errors_explain_commas_and_times() {
        let run = |holidays: &str| {
            let mut i = inputs("2025-01-03");
            i.days = Some(3.0);
            i.holidays = holidays.into();
            shift(&i, today()).unwrap_err()
        };
        for (given, whole, long, iso) in [
            ("July 4, 2026", "July 4, 2026", "4 July 2026", "2026-07-04"),
            (
                "2026-01-01; July 4, 2026, 2026-12-25",
                "July 4, 2026",
                "4 July 2026",
                "2026-07-04",
            ),
            (
                "Wednesday, March 5, 2025",
                "Wednesday, March 5, 2025",
                "5 March 2025",
                "2025-03-05",
            ),
        ] {
            assert_eq!(
                run(given),
                format!(
                    "holiday list: commas separate entries, so '{whole}' was split up — \
                     write {long} or {iso}"
                )
            );
        }
        for given in ["2025-01-06T10:00", "2025-01-06 10:00", "2025-01-06 8pm"] {
            assert_eq!(
                run(given),
                format!(
                    "holiday list: '{given}' has a time, but holidays are whole days — \
                     write 2025-01-06"
                )
            );
        }
        assert!(!run("nope").contains("T08:30"), "{}", run("nope"));
        assert!(run("nope, 2025-01-06").contains("commas separate entries"));
        assert!(run("25-12-2026").contains("write 2026-12-25 for 25 December 2026"));
        // A comma on another line has nothing to do with it.
        assert!(!run("July 4\n2026").contains("comma"));
    }

    #[test]
    fn dash_dates_and_bare_hours_get_a_specific_hint() {
        for (given, want) in [
            ("25-12-2026", "write 2026-12-25 for 25 December 2026"),
            ("12-25-2026", "write 2026-12-25 for 25 December 2026"),
            ("Fri 25-12-2026", "write 2026-12-25 for 25 December 2026"),
            (
                "1-2-2025",
                "write 2025-02-01 for 1 February 2025 or 2025-01-02 for 2 January 2025",
            ),
            ("5-5-2025", "write 2025-05-05 for 5 May 2025"),
            ("31-02-2025", "read as YYYY-MM-DD, e.g. 2026-06-19"),
            ("25-12-2026 10:00", "write 2026-12-25 for 25 December 2026"),
            (
                "1-Jan-2025",
                "as in 1 January 2025, or the date as 2025-01-01",
            ),
            (
                "Sept-5-2025",
                "as in 5 September 2025, or the date as 2025-09-05",
            ),
            (
                "2025-Jan-01",
                "as in 19 June 2026, or the date as 2026-06-19",
            ),
            ("2026-06-19 8pm", "needs minutes — write 8:00 PM"),
            ("1/2/2025 3pm", "needs minutes — write 3:00 PM"),
            ("19 June 2026 11 AM", "needs minutes — write 11:00 AM"),
            ("2026-06-19T8pm", "needs minutes — write 8:00 PM"),
            ("2026-06-19 20", "needs minutes — write 20:00"),
            ("2026-06-19T20", "needs minutes — write 20:00"),
            ("2026-06-19 13pm", "could not read the time"),
            ("25-12-2026 8pm", "write 2026-12-25 for 25 December 2026"),
            ("nope", "a time can follow, as in 2026-06-19T08:30:00"),
            ("8pm", "could not parse '8pm'"),
            ("é pm", "could not parse"),
            ("June 19 26", "four-digit year"),
        ] {
            let err = shift(&inputs(given), today()).unwrap_err();
            assert!(err.contains(want), "{given}: {err}");
        }
        // Every spelling a hint suggests has to work.
        for (given, want) in [
            ("2026-12-25", "2026-12-25"),
            ("1 January 2025", "2025-01-01"),
            ("2026-06-19 8:00 PM", "2026-06-19T20:00:00"),
            ("1/2/2025 3:00 PM", "2025-01-02T15:00:00"),
            ("2026-06-19 20:00", "2026-06-19T20:00:00"),
        ] {
            assert_eq!(shift(&inputs(given), today()).unwrap().input, want);
        }
    }

    // ISO 8601 numbers 1 BC as year 0000, so -0975 is 976 BC. The calendar
    // repeats every 400 years: 3 January -0975 falls on the weekday of
    // 3 January 2025 - 3000 + 3200 = 2225, a Monday in Python's `datetime`.
    #[test]
    fn years_before_0001_are_named_bc_in_prose() {
        let mut i = inputs("2025-01-03");
        i.operation = "subtract".into();
        i.years = Some(3000.0);
        let s = shift(&i, today()).unwrap();
        assert_eq!(s.result, "-0975-01-03");
        assert_eq!(s.result_long, "Monday, 3 January 976 BC");
        assert_eq!(s.quarter, "Q1 976 BC");
        assert_eq!(
            s.summary,
            "3000 years before 2025-01-03 is Monday, 3 January 976 BC"
        );
        // 0000-01-01 is a Saturday, like 2000-01-01; 0001-01-01 a Monday.
        for (given, long) in [
            ("0000-01-01", "Saturday, 1 January 1 BC"),
            ("0001-01-01", "Monday, 1 January 0001"),
        ] {
            let s = shift(&inputs(given), today()).unwrap();
            assert_eq!((s.result.as_str(), s.result_long.as_str()), (given, long));
        }
    }

    #[test]
    fn json_output_has_fields() {
        let mut i = inputs("2026-06-19");
        i.days = Some(90.0);
        let j = shift_json(&i, today()).unwrap();
        assert!(j.contains("\"result\": \"2026-09-17\""), "{j}");
        assert!(j.contains("\"weekday\": \"Thursday\""), "{j}");
        assert!(j.contains("\"business_days_moved\": null"), "{j}");
        assert!(j.contains("\"summary\""), "{j}");
    }
}
