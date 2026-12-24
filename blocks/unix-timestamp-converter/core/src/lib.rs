//! unix-timestamp-converter core — bidirectional conversion between Unix
//! (epoch) timestamps and human-readable dates, in many common formats.
//!
//! Pure Rust (`chrono`, alloc-only — no clock, no I/O). Two directions:
//!   * timestamp -> date: read a numeric epoch (in seconds / milliseconds /
//!     microseconds / nanoseconds, auto-detected by magnitude or forced via
//!     `unit`) and render the UTC date, ISO 8601 / RFC 2822 strings, and a full
//!     calendar breakdown.
//!   * date -> timestamp: read a date/time string in almost any common format
//!     (see `read_date`, built on the `parse-datetime` core) and return the Unix
//!     timestamp in seconds, milliseconds, microseconds, and nanoseconds,
//!     keeping fractions of a second. A bare offset-less
//!     wall-clock is interpreted as UTC (flagged via `assumed_utc`).
//!
//! `mode = "auto"` (the default) picks the direction: a numeric token converts
//! timestamp -> date, anything else date -> timestamp.

mod read_date;

use chrono::{DateTime, Datelike, Timelike, Utc};
use serde_json::{json, Value};

/// Longest accepted `value`, in characters. Real dates and timestamps are far
/// shorter; the cap keeps a pasted document out of the parser and the output.
pub const MAX_VALUE_CHARS: usize = 1_000;

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August",
    "September", "October", "November", "December",
];
const WEEKDAYS: [&str; 7] = [
    "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday",
];

/// Which way to convert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Decide from the input: numeric -> timestamp-to-date, else date-to-timestamp.
    Auto,
    /// Unix timestamp -> human-readable date.
    ToDate,
    /// Human-readable date -> Unix timestamp.
    ToTimestamp,
}

impl Direction {
    fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "" | "auto" => Ok(Direction::Auto),
            "to-date" | "to_date" | "todate" | "date" => Ok(Direction::ToDate),
            "to-timestamp" | "to_timestamp" | "totimestamp" | "timestamp" => {
                Ok(Direction::ToTimestamp)
            }
            other => Err(format!(
                "unknown mode '{other}' (use auto, to-date, or to-timestamp)"
            )),
        }
    }
}

/// The unit of a numeric timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// Detect from the integer magnitude.
    Auto,
    Seconds,
    Millis,
    Micros,
    Nanos,
}

impl Unit {
    fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "" | "auto" => Ok(Unit::Auto),
            "s" | "sec" | "secs" | "second" | "seconds" => Ok(Unit::Seconds),
            "ms" | "milli" | "millis" | "millisecond" | "milliseconds" => Ok(Unit::Millis),
            "us" | "µs" | "micro" | "micros" | "microsecond" | "microseconds" => Ok(Unit::Micros),
            "ns" | "nano" | "nanos" | "nanosecond" | "nanoseconds" => Ok(Unit::Nanos),
            other => Err(format!(
                "unknown unit '{other}' (use auto, seconds, milliseconds, microseconds, or nanoseconds)"
            )),
        }
    }
    fn label(self) -> &'static str {
        match self {
            Unit::Auto => "auto",
            Unit::Seconds => "seconds",
            Unit::Millis => "milliseconds",
            Unit::Micros => "microseconds",
            Unit::Nanos => "nanoseconds",
        }
    }
    /// Nanoseconds in one tick of this unit.
    fn nanos_per(self) -> i128 {
        match self {
            Unit::Auto | Unit::Seconds => 1_000_000_000,
            Unit::Millis => 1_000_000,
            Unit::Micros => 1_000,
            Unit::Nanos => 1,
        }
    }
}

/// Auto-detect the unit of an epoch from its integer magnitude. Thresholds are
/// the standard "digit count" heuristic: a present-day epoch is ~1.7e9 s,
/// ~1.7e12 ms, ~1.7e15 µs, ~1.7e18 ns.
fn detect_unit(int_magnitude: i128) -> Unit {
    if int_magnitude < 100_000_000_000 {
        Unit::Seconds // < 1e11
    } else if int_magnitude < 100_000_000_000_000 {
        Unit::Millis // < 1e14
    } else if int_magnitude < 100_000_000_000_000_000 {
        Unit::Micros // < 1e17
    } else {
        Unit::Nanos
    }
}

/// `s` as quoted in an error message, cut when it is long.
fn shorten(s: &str) -> String {
    const LIMIT: usize = 80;
    let s = s.trim();
    match s.char_indices().nth(LIMIT) {
        Some((cut, _)) => format!("{}…", &s[..cut]),
        None => s.to_string(),
    }
}

/// Is `s` a plain numeric token (optional sign, digits, optional single dot)?
fn is_numeric_token(s: &str) -> bool {
    let t = s.trim();
    let body = t.strip_prefix(['+', '-']).unwrap_or(t);
    if body.is_empty() {
        return false;
    }
    let mut seen_dot = false;
    let mut seen_digit = false;
    for c in body.chars() {
        match c {
            '.' if !seen_dot => seen_dot = true,
            '.' => return false,
            c if c.is_ascii_digit() => seen_digit = true,
            _ => return false,
        }
    }
    seen_digit
}

/// Convert a numeric timestamp token (with `unit`) to total nanoseconds since
/// the epoch, returning the resolved unit.
fn token_to_nanos(value: &str, unit: Unit) -> Result<(i128, Unit), String> {
    let t = value.trim();
    let neg = t.starts_with('-');
    let body = t.trim_start_matches(['+', '-']);
    let (int_part, frac_part) = body.split_once('.').unwrap_or((body, ""));

    let int_mag: i128 = if int_part.is_empty() {
        0
    } else {
        int_part
            .parse::<i128>()
            .map_err(|_| format!("timestamp '{}' is out of range", shorten(value)))?
    };
    let resolved = match unit {
        Unit::Auto => detect_unit(int_mag),
        u => u,
    };
    let nanos_per = resolved.nanos_per();

    let mut total = int_mag
        .checked_mul(nanos_per)
        .ok_or_else(|| "timestamp out of range".to_string())?;
    if !frac_part.is_empty() {
        if !frac_part.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("invalid timestamp '{}'", shorten(value)));
        }
        total = total
            .checked_add(frac_to_nanos(frac_part, nanos_per))
            .ok_or_else(|| "timestamp out of range".to_string())?;
    }
    Ok((if neg { -total } else { total }, resolved))
}

/// `0.<frac>` of one tick (= `nanos_per` ns), rounded to the nearest nanosecond.
fn frac_to_nanos(frac: &str, nanos_per: i128) -> i128 {
    // Cap digits so 10^len stays well within i128.
    let digits: String = frac.chars().take(18).collect();
    let num: i128 = digits.parse().unwrap_or(0);
    let denom: i128 = 10i128.pow(digits.len() as u32);
    (num * nanos_per + denom / 2) / denom
}

/// Build a UTC datetime from total nanoseconds since the epoch.
fn datetime_from_nanos(total_nanos: i128) -> Result<DateTime<Utc>, String> {
    let secs = total_nanos.div_euclid(1_000_000_000);
    let nanos = total_nanos.rem_euclid(1_000_000_000) as u32;
    let secs_i64: i64 = secs
        .try_into()
        .map_err(|_| "timestamp is out of the representable date range".to_string())?;
    DateTime::from_timestamp(secs_i64, nanos)
        .ok_or_else(|| "timestamp is out of the representable date range".to_string())
}

/// Serialize a timestamp value as a JSON number when it fits serde_json's numeric
/// range, otherwise as a decimal string. This keeps normal epochs ergonomic while
/// still supporting forced-unit far-future/far-past dates without panicking.
fn i128_json(n: i128) -> Value {
    match i64::try_from(n) {
        Ok(v) => json!(v),
        Err(_) => json!(n.to_string()),
    }
}

/// The timestamp expressed in every unit (floored to whole units of each).
fn timestamps_value(total_nanos: i128) -> Value {
    json!({
        "seconds": i128_json(total_nanos.div_euclid(1_000_000_000)),
        "milliseconds": i128_json(total_nanos.div_euclid(1_000_000)),
        "microseconds": i128_json(total_nanos.div_euclid(1_000)),
        "nanoseconds": i128_json(total_nanos),
    })
}

/// The calendar breakdown of a UTC datetime.
fn breakdown_value(dt: &DateTime<Utc>) -> Value {
    let month = dt.month();
    let weekday = dt.weekday().num_days_from_monday() as usize;
    json!({
        "year": dt.year(),
        "month": month,
        "month_name": MONTHS[(month - 1) as usize],
        "day": dt.day(),
        "weekday": WEEKDAYS[weekday],
        "day_of_year": dt.ordinal(),
        "iso_week": dt.iso_week().week(),
        "hour": dt.hour(),
        "minute": dt.minute(),
        "second": dt.second(),
        "nanosecond": dt.nanosecond(),
    })
}

fn rfc2822_safe(dt: &DateTime<Utc>) -> Option<String> {
    // chrono's RFC 2822 formatter is intentionally limited to common
    // four-digit years; forced timestamp units can produce otherwise
    // representable chrono dates outside that formatting range.
    (0..=9999).contains(&dt.year()).then(|| dt.to_rfc2822())
}

fn timestamp_to_date(value: &str, unit: Unit) -> Result<Value, String> {
    if !is_numeric_token(value) {
        return Err(read_date::number_hint(value).unwrap_or_else(|| {
            format!(
                "'{}' is not a numeric Unix timestamp; set mode to to-timestamp to convert a date string",
                shorten(value)
            )
        }));
    }
    let (nanos, resolved) = token_to_nanos(value, unit)?;
    let dt = datetime_from_nanos(nanos)?;
    Ok(json!({
        "direction": "timestamp-to-date",
        "input": value.trim(),
        "detected_unit": resolved.label(),
        "timestamp": timestamps_value(nanos),
        "utc": dt.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
        "iso8601": dt.to_rfc3339(),
        "rfc2822": rfc2822_safe(&dt),
        "date": dt.format("%Y-%m-%d").to_string(),
        "time": dt.format("%H:%M:%S").to_string(),
        "components": breakdown_value(&dt),
    }))
}

fn date_to_timestamp(value: &str) -> Result<Value, String> {
    let read_date::Instant { nanos, offset } = read_date::read(value)?;
    let dt = datetime_from_nanos(nanos)?;
    Ok(json!({
        "direction": "date-to-timestamp",
        "input": value.trim(),
        "assumed_utc": offset.is_none(),
        "utc_offset_seconds": offset.unwrap_or(0),
        "timestamp": timestamps_value(nanos),
        "utc": dt.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
        "iso8601": dt.to_rfc3339(),
        "rfc2822": rfc2822_safe(&dt),
        "components": breakdown_value(&dt),
    }))
}

/// Convert `value` according to `mode` (auto|to-date|to-timestamp) and `unit`
/// (auto|seconds|milliseconds|microseconds|nanoseconds — only used for the
/// timestamp->date direction). Returns pretty-printed JSON.
pub fn run(value: &str, mode: &str, unit: &str) -> Result<String, String> {
    let direction = Direction::parse(mode)?;
    let unit = Unit::parse(unit)?;
    let v = value.trim();
    if v.is_empty() {
        return Err("value is required".into());
    }
    let length = v.chars().count();
    if length > MAX_VALUE_CHARS {
        return Err(format!(
            "value is {length} characters long; the limit is {MAX_VALUE_CHARS} — give one date or timestamp"
        ));
    }
    let effective = match direction {
        Direction::Auto => {
            if is_numeric_token(v) {
                Direction::ToDate
            } else {
                Direction::ToTimestamp
            }
        }
        d => d,
    };
    let out = match effective {
        Direction::ToDate => timestamp_to_date(v, unit)?,
        Direction::ToTimestamp => date_to_timestamp(v)?,
        Direction::Auto => unreachable!(),
    };
    serde_json::to_string_pretty(&out).map_err(|e| format!("serialize failed: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(value: &str, mode: &str, unit: &str) -> Value {
        serde_json::from_str(&run(value, mode, unit).unwrap()).unwrap()
    }

    #[test]
    fn seconds_to_date_known_vector() {
        // 1700000000 = Tue, 14 Nov 2023 22:13:20 UTC.
        let v = j("1700000000", "auto", "auto");
        assert_eq!(v["direction"], "timestamp-to-date");
        assert_eq!(v["detected_unit"], "seconds");
        assert_eq!(v["timestamp"]["seconds"], 1700000000i64);
        assert_eq!(v["timestamp"]["milliseconds"], 1700000000000i64);
        assert_eq!(v["utc"], "2023-11-14 22:13:20 UTC");
        assert_eq!(v["iso8601"], "2023-11-14T22:13:20+00:00");
        assert_eq!(v["components"]["year"], 2023);
        assert_eq!(v["components"]["month"], 11);
        assert_eq!(v["components"]["month_name"], "November");
        assert_eq!(v["components"]["day"], 14);
        assert_eq!(v["components"]["weekday"], "Tuesday");
        assert_eq!(v["components"]["hour"], 22);
        assert_eq!(v["components"]["minute"], 13);
        assert_eq!(v["components"]["second"], 20);
    }

    #[test]
    fn epoch_zero_is_thursday_1970() {
        let v = j("0", "to-date", "seconds");
        assert_eq!(v["utc"], "1970-01-01 00:00:00 UTC");
        assert_eq!(v["components"]["weekday"], "Thursday");
        assert_eq!(v["components"]["year"], 1970);
        assert_eq!(v["components"]["day_of_year"], 1);
    }

    #[test]
    fn milliseconds_auto_detected() {
        let v = j("1700000000000", "auto", "auto");
        assert_eq!(v["detected_unit"], "milliseconds");
        assert_eq!(v["timestamp"]["seconds"], 1700000000i64);
        assert_eq!(v["components"]["year"], 2023);
    }

    #[test]
    fn microseconds_and_nanoseconds_auto_detected() {
        assert_eq!(j("1700000000000000", "auto", "auto")["detected_unit"], "microseconds");
        assert_eq!(j("1700000000000000000", "auto", "auto")["detected_unit"], "nanoseconds");
    }

    #[test]
    fn unit_override_changes_interpretation() {
        // Forcing seconds on a 13-digit value lands far in the future, not 2023.
        let v = j("1700000000000", "to-date", "seconds");
        assert_eq!(v["detected_unit"], "seconds");
        assert_ne!(v["components"]["year"], 2023);
    }

    #[test]
    fn fractional_seconds_keep_nanos() {
        let v = j("1700000000.5", "to-date", "seconds");
        assert_eq!(v["timestamp"]["nanoseconds"], 1700000000500000000i64);
        assert_eq!(v["components"]["second"], 20);
        assert_eq!(v["components"]["nanosecond"], 500000000);
    }

    #[test]
    fn negative_timestamp_before_epoch() {
        // -1 second = 1969-12-31 23:59:59 UTC.
        let v = j("-1", "to-date", "seconds");
        assert_eq!(v["utc"], "1969-12-31 23:59:59 UTC");
        assert_eq!(v["components"]["year"], 1969);
    }

    #[test]
    fn date_to_timestamp_assumes_utc() {
        let v = j("2023-11-14 22:13:20", "to-timestamp", "auto");
        assert_eq!(v["direction"], "date-to-timestamp");
        assert_eq!(v["assumed_utc"], true);
        assert_eq!(v["utc_offset_seconds"], 0);
        assert_eq!(v["timestamp"]["seconds"], 1700000000i64);
    }

    #[test]
    fn date_to_timestamp_honors_offset() {
        // 00:13:20 +02:00 is the same instant as 22:13:20 UTC the day before.
        let v = j("2023-11-15T00:13:20+02:00", "to-timestamp", "auto");
        assert_eq!(v["assumed_utc"], false);
        assert_eq!(v["utc_offset_seconds"], 7200);
        assert_eq!(v["timestamp"]["seconds"], 1700000000i64);
    }

    #[test]
    fn auto_mode_routes_text_to_date_parsing() {
        let v = j("January 1, 1970", "auto", "auto");
        assert_eq!(v["direction"], "date-to-timestamp");
        assert_eq!(v["timestamp"]["seconds"], 0i64);
    }

    #[test]
    fn date_only_assumes_midnight() {
        let v = j("2023-11-14", "to-timestamp", "auto");
        assert_eq!(v["utc"], "2023-11-14 00:00:00 UTC");
    }

    #[test]
    fn errors_are_reported() {
        assert!(run("", "auto", "auto").is_err());
        assert!(run("not a date at all", "to-timestamp", "auto").is_err());
        assert!(run("12:30", "to-timestamp", "auto").is_err()); // time-only
        assert!(run("1700000000", "bogus-mode", "auto").is_err());
        assert!(run("1700000000", "to-date", "fortnights").is_err());
        assert!(run("hello", "to-date", "auto").is_err()); // non-numeric for to-date
    }

    // Expected values below come from Python's `datetime`, `calendar.timegm` or
    // GNU `date -u -d`, not from this tool.

    fn nanos(value: &str) -> Value {
        j(value, "auto", "auto")["timestamp"]["nanoseconds"].clone()
    }

    fn seconds(value: &str) -> Value {
        j(value, "auto", "auto")["timestamp"]["seconds"].clone()
    }

    fn error(value: &str, mode: &str) -> String {
        run(value, mode, "auto").unwrap_err()
    }

    #[test]
    fn date_keeps_fraction_of_a_second() {
        let v = j("2023-11-14T22:13:20.123Z", "auto", "auto");
        assert_eq!(v["timestamp"]["seconds"], 1700000000i64);
        assert_eq!(v["timestamp"]["milliseconds"], 1700000000123i64);
        assert_eq!(v["timestamp"]["nanoseconds"], 1700000000123000000i64);
        assert_eq!(v["components"]["nanosecond"], 123000000);
        assert_eq!(v["iso8601"], "2023-11-14T22:13:20.123+00:00");
        assert_eq!(nanos("2023-11-14T22:13:20.999999+02:00"), 1699992800999999000i64);
        assert_eq!(nanos("2023-11-14 22:13:20.5"), 1700000000500000000i64);
        assert_eq!(nanos("2023-11-14T22:13:20,5Z"), 1700000000500000000i64);
        assert_eq!(nanos("Nov 14, 2023 10:13:20.5 PM"), 1700000000500000000i64);
        assert_eq!(nanos("1969-12-31T23:59:59.25Z"), -750000000i64);
    }

    #[test]
    fn both_directions_agree_on_fractions() {
        for digits in ["123456789", "000000001", "9999999999", "1234567895"] {
            assert_eq!(
                nanos(&format!("2023-11-14T22:13:20.{digits}Z")),
                nanos(&format!("1700000000.{digits}")),
                "{digits}"
            );
        }
    }

    #[test]
    fn second_60_is_the_next_second() {
        for value in [
            "2016-12-31T23:59:60Z",
            "2016-12-31 23:59:60",
            "2016-12-31T18:59:60-05:00",
            "Sat, 31 Dec 2016 23:59:60 +0000",
            "20161231T235960Z",
        ] {
            assert_eq!(seconds(value), 1483228800i64, "{value}");
        }
        assert_eq!(j("2016-12-31T23:59:60Z", "auto", "auto")["utc"], "2017-01-01 00:00:00 UTC");
        assert!(run("2016-12-31T23:59:61Z", "auto", "auto").is_err());
    }

    #[test]
    fn own_output_reads_back() {
        for epoch in ["1700000000", "0", "-1", "-62135596800", "253402300799"] {
            let v = j(epoch, "to-date", "seconds");
            for field in ["utc", "iso8601", "rfc2822"] {
                let text = v[field].as_str().unwrap();
                assert_eq!(seconds(text).to_string(), epoch, "{text}");
            }
        }
    }

    #[test]
    fn zone_after_a_space() {
        for (value, expected) in [
            ("2023-11-14 22:13:20 UTC", 1700000000i64),
            ("2023-11-14 22:13:20 GMT", 1700000000),
            ("2023-11-14 22:13:20 Z", 1700000000),
            ("2023-11-14 22:13:20 EST", 1700018000),
            ("2023-11-14 10:13:20 PM EST", 1700018000),
            ("2023-11-14 22:13:20 +0200", 1699992800),
            ("2023-11-14 22:13:20 +02:00", 1699992800),
            ("2023-11-14 22:13:20 +02", 1699992800),
        ] {
            let v = j(value, "auto", "auto");
            assert_eq!(v["timestamp"]["seconds"], expected, "{value}");
            assert_eq!(v["assumed_utc"], false, "{value}");
        }
        // Names RFC 2822 does not define are ambiguous, so they are refused.
        assert!(run("2023-11-14 22:13:20 IST", "auto", "auto").is_err());
        assert!(run("2023-11-14 22:13:20 +2500", "auto", "auto").is_err());
    }

    #[test]
    fn common_formats() {
        for (value, expected) in [
            ("Tuesday, November 14, 2023", 1699920000i64),
            ("Tue Nov 14 22:13:20 UTC 2023", 1700000000),
            ("Tue Nov 14 10:13:20 PM UTC 2023", 1700000000),
            ("Tue Nov 14 22:13:20 2023", 1700000000),
            ("14-Nov-2023", 1699920000),
            ("14-Nov-2023 22:13:20", 1700000000),
            ("20231114T221320Z", 1700000000),
            ("20231114T2213Z", 1699999980),
            ("20231114T221320+0200", 1699992800),
            ("2023-11-14T24:00:00", 1700006400),
            ("2023-11-14 24:00", 1700006400),
            ("November 2023", 1698796800),
            // Browsers put a narrow no-break space before AM/PM.
            ("11/14/2023 10:13:20\u{202f}PM", 1700000000),
        ] {
            assert_eq!(seconds(value), expected, "{value}");
        }
        assert!(run("2023-11-14T24:00:01", "auto", "auto").is_err());
        assert!(run("2023-11-14 24:00 PM", "auto", "auto").is_err());
    }

    #[test]
    fn documented_day_and_month_order() {
        let date = |v: &str| j(v, "auto", "auto")["utc"].as_str().unwrap()[..10].to_string();
        assert_eq!(date("03/04/2023"), "2023-03-04");
        assert_eq!(date("03-04-2023"), "2023-03-04");
        assert_eq!(date("03.04.2023"), "2023-04-03");
        assert_eq!(date("14/11/2023"), "2023-11-14");
        assert_eq!(date("1/2/69"), "2069-01-02");
        assert_eq!(date("1/2/70"), "1970-01-02");
        // The page has to state the rule, since the output cannot show it.
        let page = include_str!("../../page/content.md");
        assert!(page.contains("month first") && page.contains("day first"));
        assert!(page.contains("00–69") && page.contains("70–99"));
    }

    #[test]
    fn unclear_years_are_refused() {
        // These were read as the years 3, 23, 1995 and 2023.
        for value in ["03-04-23", "23-11-14", "1/2/-5", "1/2/4294969319"] {
            assert!(run(value, "auto", "auto").is_err(), "{value}");
        }
        assert_eq!(j("0023-11-14", "auto", "auto")["components"]["year"], 23);
    }

    #[test]
    fn errors_say_what_to_do() {
        for (value, mode, expected) in [
            ("1,700,000,000", "auto", "plain digits: 1700000000"),
            ("1,700,000,000", "to-date", "plain digits: 1700000000"),
            ("1e9", "auto", "scientific notation"),
            ("now", "auto", "does not read the clock"),
            ("2023-02-29", "auto", "February 2023 has 28 days"),
            ("2023-02-29T10:00:00Z", "auto", "February 2023 has 28 days"),
            ("Feb 30, 2024", "auto", "February 2024 has 29 days"),
            ("31/04/2023", "auto", "April 2023 has 30 days"),
            ("2023-13-01", "auto", "there is no month 13"),
            ("2023-11-14 25:00", "auto", "the time '25:00' is not valid"),
            ("Mon, 14 Nov 2023 22:13:20 +0000", "auto", "is a Tuesday, not a Monday"),
            ("Mon, 14 Nov 2023 22:13:20 +0000 (UTC)", "auto", "is a Tuesday, not a Monday"),
            ("1700000000", "to-timestamp", "set mode to to-date"),
            ("1700000000.5", "to-timestamp", "set mode to to-date"),
            ("not a date", "auto", "use a form such as 2023-11-14"),
        ] {
            let message = error(value, mode);
            assert!(message.contains(expected), "{value}: {message}");
        }
    }

    #[test]
    fn digit_only_dates_and_far_seconds_have_a_way_through() {
        // Auto keeps its documented reading of plain digits...
        assert_eq!(j("20231114", "auto", "auto")["utc"], "1970-08-23 03:45:14 UTC");
        assert_eq!(j("253402300799", "auto", "auto")["detected_unit"], "milliseconds");
        // ...and the settings the page points to give the other one.
        let v = j("20231114", "to-timestamp", "auto");
        assert_eq!(v["timestamp"]["seconds"], 1699920000i64);
        let v = j("253402300799", "auto", "seconds");
        assert_eq!(v["utc"], "9999-12-31 23:59:59 UTC");
    }

    #[test]
    fn long_input_is_refused_briefly() {
        let nines = |n: usize| format!("1.{}", "9".repeat(n - 2));
        assert!(run(&nines(MAX_VALUE_CHARS), "auto", "auto").is_ok());
        let message = error(&nines(MAX_VALUE_CHARS + 1), "auto");
        assert!(message.contains("1001 characters") && message.contains("limit is 1000"));
        for mode in ["auto", "to-date", "to-timestamp"] {
            assert!(error(&"x".repeat(100_000), mode).len() < 400);
            assert!(error(&"é".repeat(MAX_VALUE_CHARS), mode).len() < 400);
            assert!(error(&"9".repeat(MAX_VALUE_CHARS), mode).len() < 400);
        }
    }

    #[test]
    fn odd_text_never_panics() {
        for value in [
            "2023-11-14 22:13:20+1é1",
            "+262142-12-31T23:59:59-05:00",
            "-262143-01-01T00:00:00+05:00",
            "20231114é", "T:", ":", "24:", "::60.5", "Nov : 2023", "+", "Mon", "- - -",
        ] {
            let _ = run(value, "to-timestamp", "auto");
        }
    }
}
