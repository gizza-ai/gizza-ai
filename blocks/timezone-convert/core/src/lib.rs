//! gizza-ai/timezone-convert core — convert a naive date/time from one IANA
//! timezone to another, correctly handling daylight-saving-time (DST) rules.
//! Pure-Rust (`chrono` + `jiff-tzdb`), no clock, no I/O.
//!
//! The input wall-clock time (e.g. `2024-03-10 14:30`) is interpreted in the
//! `from` timezone, then re-expressed in the `to` timezone. Because both zones'
//! DST rules come from the bundled IANA tz database, the conversion is correct
//! across spring-forward / fall-back boundaries (e.g. the day the US "springs
//! forward" the offset to UTC changes by an hour, which this accounts for).

use chrono::{DateTime, Datelike, FixedOffset, LocalResult, NaiveDateTime, Timelike, Weekday};
use jiff::{civil, tz, Timestamp};
use serde::Serialize;

/// Most zones accepted in one target list.
const MAX_TARGETS: usize = 1000;

/// Individual target conversion detail.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TargetConversion {
    /// The same instant rendered in this target zone, ISO 8601 with offset.
    pub to: String,
    /// Canonical IANA name of this target zone.
    pub to_zone: String,
    /// UTC offset of this target instant, e.g. `+09:00`.
    pub to_offset: String,
    /// Human-friendly target rendering, e.g. `Mon, 11 Mar 2024 04:30:00`.
    pub to_pretty: String,
    /// English weekday of the target instant (e.g. `Monday`).
    pub to_weekday: String,
    /// Whether the target instant falls in DST (summer time) for its zone.
    pub to_is_dst: bool,
    /// Difference target − source in whole hours. Positive = target is ahead.
    pub offset_diff_hours: f64,
    /// Same difference expressed in minutes (handles 30/45-minute zones).
    pub offset_diff_minutes: i64,
    /// The instant as a Unix timestamp (seconds since the epoch, UTC).
    pub unix: i64,
}

/// Meeting planner hourly target detail.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlannerTargetSlot {
    pub to_zone: String,
    pub to_time: String,
    pub to_hour: u32,
    pub to_status: String, // "Business", "Leisure", "Rest"
}

/// Meeting planner hour slot.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlannerSlot {
    pub hour_index: u32,
    pub from_time: String,
    pub from_hour: u32,
    pub from_status: String, // "Business", "Leisure", "Rest"
    pub targets: Vec<PlannerTargetSlot>,
}

/// The structured result of a timezone conversion.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Converted {
    /// The source instant rendered in the `from` zone, ISO 8601 with offset
    /// (e.g. `2024-03-10T14:30:00-05:00`).
    pub from: String,
    /// The same instant rendered in the `to` zone, ISO 8601 with offset.
    /// In case of multiple targets, matches the first target.
    pub to: String,
    /// Canonical IANA name of the source zone (e.g. `America/New_York`).
    pub from_zone: String,
    /// Canonical IANA name of the target zone.
    /// In case of multiple targets, matches the first target.
    pub to_zone: String,
    /// UTC offset of the source instant, e.g. `-05:00`.
    pub from_offset: String,
    /// UTC offset of the target instant, e.g. `+09:00`.
    /// In case of multiple targets, matches the first target.
    pub to_offset: String,
    /// Human-friendly target rendering, e.g. `Mon, 11 Mar 2024 04:30:00`.
    /// In case of multiple targets, matches the first target.
    pub to_pretty: String,
    /// English weekday of the target instant (e.g. `Monday`).
    /// In case of multiple targets, matches the first target.
    pub to_weekday: String,
    /// Whether the target instant falls in DST (summer time) for its zone.
    /// In case of multiple targets, matches the first target.
    pub to_is_dst: bool,
    /// Difference target − source in whole hours. Positive = target is ahead.
    /// In case of multiple targets, matches the first target.
    pub offset_diff_hours: f64,
    /// Same difference expressed in minutes (handles 30/45-minute zones).
    /// In case of multiple targets, matches the first target.
    pub offset_diff_minutes: i64,
    /// The instant as a Unix timestamp (seconds since the epoch, UTC).
    pub unix: i64,
    /// Details for all targets.
    pub targets: Vec<TargetConversion>,
    /// One row per hour of the source day, in order: 24 rows, except on days when
    /// the source clocks change (23 or 25 where they move by an hour).
    pub meeting_planner: Vec<PlannerSlot>,
}

fn normalize_datetime_str(s: &str) -> String {
    let mut t = s.trim().to_string();
    t = t.replace('/', "-");
    t = t.replacen('T', " ", 1);
    
    // Handle AM/PM spacing
    let mut upper = t.to_uppercase();
    if let Some(idx) = upper.find("AM") {
        if idx > 0 && upper.as_bytes()[idx - 1].is_ascii_digit() {
            upper.insert(idx, ' ');
        }
    } else if let Some(idx) = upper.find("PM") {
        if idx > 0 && upper.as_bytes()[idx - 1].is_ascii_digit() {
            upper.insert(idx, ' ');
        }
    }
    upper
}

/// Parse a wall-clock date/time string into a `NaiveDateTime`.
///
/// Accepts (whitespace-trimmed):
///   * `2024-03-10T14:30:00`, `2024-03-10 14:30:00`
///   * `2024-03-10T14:30`, `2024-03-10 14:30`
///   * `2024-03-10` (midnight assumed)
///   * Slashes: `2024/03/10 14:30`
///   * AM/PM forms: `2024-03-10 2:30 PM`, `2024-03-10 2:30PM`
///
/// The year must have four digits. chrono's `%Y` also takes one to three, which
/// would read the US date `03/10/24` as 24 October of the year 3.
///
/// A trailing `Z` or numeric offset is rejected — the zone is given by the
/// `from` argument, not the string, to keep the meaning unambiguous.
fn parse_naive(s: &str) -> Result<NaiveDateTime, String> {
    let t = s.trim();
    if t.is_empty() {
        return Err("datetime is empty".into());
    }
    // Reject an embedded offset/zone: the from-zone is authoritative.
    let after_date = t.get(10..).unwrap_or("");
    if t.ends_with('Z')
        || after_date.contains('+')
        // a '-' in the time portion (position >= 11) signals an offset
        || after_date.trim_start().contains('-')
    {
        return Err(format!(
            "datetime {t:?} carries a timezone/offset; give a plain wall-clock \
             time (e.g. 2024-03-10 14:30) and set the 'from' zone instead"
        ));
    }

    let unparsed = || {
        format!(
            "could not parse datetime {t:?}; use ISO form like 2024-03-10 14:30 \
             or 2024-03-10T14:30:00, with the date first and a four-digit year"
        )
    };

    let normalized = normalize_datetime_str(t);
    let year_digits = normalized.bytes().take_while(u8::is_ascii_digit).count();
    if year_digits != 4 {
        return Err(unparsed());
    }
    for fmt in [
        "%Y-%m-%d %I:%M:%S %p",
        "%Y-%m-%d %I:%M %p",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
    ] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(&normalized, fmt) {
            // chrono reads second 60 as a leap second, which a Unix time cannot hold.
            if dt.nanosecond() >= 1_000_000_000 {
                return Err(format!(
                    "could not parse datetime {t:?}; seconds must be 00 to 59"
                ));
            }
            return Ok(dt);
        }
    }
    // Date-only -> midnight.
    if let Ok(d) = chrono::NaiveDate::parse_from_str(&normalized, "%Y-%m-%d") {
        return Ok(d.and_hms_opt(0, 0, 0).expect("midnight is valid"));
    }
    Err(unparsed())
}

/// A zone from the bundled IANA database. Instants are Unix seconds.
struct Zone {
    name: &'static str,
    tz: tz::TimeZone,
}

/// The nearest instant jiff can represent. Its range stops 26 hours before the
/// end of year 9999; no zone changes its clocks in those hours.
fn timestamp(unix: i64) -> Timestamp {
    Timestamp::from_second(unix)
        .unwrap_or(if unix < 0 { Timestamp::MIN } else { Timestamp::MAX })
}

fn with_offset(naive: &NaiveDateTime, offset: tz::Offset) -> DateTime<FixedOffset> {
    let fixed = FixedOffset::east_opt(offset.seconds()).expect("tz offsets are under a day");
    naive.and_local_timezone(fixed).single().expect("a fixed offset has no gaps")
}

impl Zone {
    /// The same instant on this zone's clock.
    fn at(&self, dt: &DateTime<FixedOffset>) -> DateTime<FixedOffset> {
        let offset = self.tz.to_offset(timestamp(dt.timestamp()));
        dt.with_timezone(&FixedOffset::east_opt(offset.seconds()).expect("tz offsets are under a day"))
    }

    /// The instant(s) at which this zone's clock shows `naive`.
    fn local(&self, naive: &NaiveDateTime) -> LocalResult<DateTime<FixedOffset>> {
        match self.tz.to_ambiguous_timestamp(civil_datetime(naive)).offset() {
            tz::AmbiguousOffset::Unambiguous { offset } => {
                LocalResult::Single(with_offset(naive, offset))
            }
            tz::AmbiguousOffset::Fold { before, after } => {
                LocalResult::Ambiguous(with_offset(naive, before), with_offset(naive, after))
            }
            tz::AmbiguousOffset::Gap { .. } => LocalResult::None,
        }
    }

    /// Why this zone's clock never shows `naive`: what it jumped from and to.
    fn describe_gap(&self, naive: &NaiveDateTime) -> String {
        let tz::AmbiguousOffset::Gap { before, after } =
            self.tz.to_ambiguous_timestamp(civil_datetime(naive)).offset()
        else {
            return String::new();
        };
        // Read with the later offset, a skipped time lands just before the jump.
        let earlier = timestamp(with_offset(naive, after).timestamp());
        let Some(jump) = self.tz.following(earlier).next() else {
            return String::new();
        };
        let is_dst_start = jump.dst().is_dst() && !self.tz.to_offset_info(earlier).dst().is_dst();
        let clock = |o: tz::Offset| o.to_datetime(jump.timestamp()).strftime("%Y-%m-%d %H:%M:%S");
        format!(
            " — {}, the clocks there went straight from {} to {}",
            if is_dst_start {
                "it falls in a daylight-saving spring-forward gap"
            } else {
                "it was skipped when the zone changed its UTC offset"
            },
            clock(before),
            clock(after),
        )
    }

    /// Whether daylight-saving (summer) time is in force, from the database's own
    /// flag. The bundled data is IANA's "rearguard" form, which marks the summer
    /// side as DST in Ireland and Namibia, where the main form marks the winter.
    fn is_dst(&self, dt: &DateTime<FixedOffset>) -> bool {
        // Morocco's standard time was +01 from 2018-10-28 to 2026-09-20, with +00
        // during Ramadan (IANA main data). Rearguard data calls that +01 DST.
        const MOROCCO_STD_PLUS_ONE: std::ops::Range<i64> = 1_540_692_000..1_789_866_000;
        let unix = dt.timestamp();
        if matches!(self.name, "Africa/Casablanca" | "Africa/El_Aaiun")
            && MOROCCO_STD_PLUS_ONE.contains(&unix)
        {
            return false;
        }
        self.tz.to_offset_info(timestamp(unix)).dst().is_dst()
    }
}

fn civil_datetime(n: &NaiveDateTime) -> civil::DateTime {
    let small = |v: u32| v as i8; // month, day, hour, minute, second: all under 60
    civil::DateTime::new(
        n.year() as i16,
        small(n.month()),
        small(n.day()),
        small(n.hour()),
        small(n.minute()),
        small(n.second()),
        0,
    )
    .expect("a four-digit year is in range")
}

/// Resolve an IANA timezone name (case-sensitive canonical form, e.g.
/// `America/New_York`, `Europe/London`, `UTC`). Returns a helpful error
/// listing a few examples on a miss.
fn parse_zone(name: &str, which: &str) -> Result<Zone, String> {
    let n = name.trim();
    if n.is_empty() {
        return Err(format!("{which} timezone is empty"));
    }
    jiff_tzdb::get(n)
        .filter(|(canonical, _)| *canonical == n)
        .and_then(|(name, data)| Some(Zone { name, tz: tz::TimeZone::tzif(name, data).ok()? }))
        .ok_or_else(|| {
            format!(
                "unknown {which} timezone {n:?}; use an IANA name like \
                 'America/New_York', 'Europe/London', 'Asia/Tokyo', or 'UTC'"
            )
        })
}

/// `±HH:MM`. Offsets from before standard time have seconds; round them to the
/// minute, as chrono's `%:z` does in the ISO strings.
fn offset_string(seconds: i32) -> String {
    let sign = if seconds < 0 { '-' } else { '+' };
    let abs = seconds.abs() + 30;
    format!("{sign}{:02}:{:02}", abs / 3600, (abs % 3600) / 60)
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

fn hour_status(hour: u32) -> &'static str {
    if hour >= 22 || hour < 6 {
        "Rest"
    } else if hour >= 9 && hour < 17 {
        "Business"
    } else {
        "Leisure"
    }
}

/// Convert `datetime` (a wall-clock time in `from`) into target timezones `to` (comma-separated list).
///
/// DST rules come from the bundled IANA database. When a local time is *ambiguous* (the fall-back
/// hour that occurs twice) the earlier occurrence is used; when it is *skipped*
/// (the spring-forward gap that never happens) an error is returned saying what
/// the clocks did instead, since no valid instant exists.
pub fn convert(datetime: &str, from: &str, to: &str) -> Result<Converted, String> {
    let naive = parse_naive(datetime)?;
    let from_tz = parse_zone(from, "source")?;

    let from_dt = match from_tz.local(&naive) {
        LocalResult::Single(dt) => dt,
        // Ambiguous (fall-back): pick the earlier offset, the common convention.
        LocalResult::Ambiguous(earlier, _later) => earlier,
        LocalResult::None => {
            return Err(format!(
                "{} does not exist in {}{}",
                naive.format("%Y-%m-%d %H:%M:%S"),
                from_tz.name,
                from_tz.describe_gap(&naive),
            ));
        }
    };

    let target_zones_raw: Vec<&str> = to.split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();

    if target_zones_raw.is_empty() {
        return Err("target timezone is empty".into());
    }
    // Every zone also adds a cell to each planner row, so a very long list runs
    // out of memory. The limit leaves room for every zone name there is.
    if target_zones_raw.len() > MAX_TARGETS {
        return Err(format!(
            "too many target timezones: {} (the limit is {MAX_TARGETS})",
            target_zones_raw.len()
        ));
    }

    let mut targets = Vec::new();
    let mut resolved_targets = Vec::new();

    let from_off = from_dt.offset().local_minus_utc();

    for tz_name in &target_zones_raw {
        let to_tz = parse_zone(tz_name, "target")?;
        let to_dt = to_tz.at(&from_dt);
        let to_off = to_dt.offset().local_minus_utc();
        let diff_secs = (to_off - from_off) as i64;
        let to_is_dst = to_tz.is_dst(&to_dt);

        targets.push(TargetConversion {
            to: to_dt.format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
            to_zone: to_tz.name.to_string(),
            to_offset: offset_string(to_off),
            to_pretty: to_dt.format("%a, %d %b %Y %H:%M:%S").to_string(),
            to_weekday: weekday_name(to_dt.weekday()).to_string(),
            to_is_dst,
            offset_diff_hours: diff_secs as f64 / 3600.0,
            offset_diff_minutes: diff_secs / 60,
            unix: to_dt.timestamp(),
        });
        resolved_targets.push(to_tz);
    }

    // Meeting planner: every full hour the source clock shows on that date. An
    // hour the clocks skip has no row and an hour they repeat has two.
    let date = from_dt.date_naive();
    let mut slots = Vec::with_capacity(25);
    for hour in 0..24 {
        match from_tz.local(&date.and_hms_opt(hour, 0, 0).expect("valid hour")) {
            LocalResult::Single(dt) => slots.push(dt),
            LocalResult::Ambiguous(first, second) => slots.extend([first, second]),
            LocalResult::None => {}
        }
    }
    slots.sort();

    let mut meeting_planner = Vec::with_capacity(slots.len());
    for (h, slot_dt) in slots.iter().enumerate() {
        let from_hour = slot_dt.hour();
        let from_status = hour_status(from_hour).to_string();

        let mut planner_targets = Vec::new();
        for to_tz in &resolved_targets {
            let target_slot_dt = to_tz.at(slot_dt);
            let to_hour = target_slot_dt.hour();
            let to_status = hour_status(to_hour).to_string();
            planner_targets.push(PlannerTargetSlot {
                to_zone: to_tz.name.to_string(),
                to_time: target_slot_dt.format("%H:%M").to_string(),
                to_hour,
                to_status,
            });
        }

        meeting_planner.push(PlannerSlot {
            hour_index: h as u32,
            from_time: slot_dt.format("%H:%M").to_string(),
            from_hour,
            from_status,
            targets: planner_targets,
        });
    }

    let first = &targets[0];

    Ok(Converted {
        from: from_dt.format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
        to: first.to.clone(),
        from_zone: from_tz.name.to_string(),
        to_zone: first.to_zone.clone(),
        from_offset: offset_string(from_off),
        to_offset: first.to_offset.clone(),
        to_pretty: first.to_pretty.clone(),
        to_weekday: first.to_weekday.clone(),
        to_is_dst: first.to_is_dst,
        offset_diff_hours: first.offset_diff_hours,
        offset_diff_minutes: first.offset_diff_minutes,
        unix: first.unix,
        targets,
        meeting_planner,
    })
}

/// Render `convert(...)` as a pretty JSON string (the web/page surface).
pub fn render(datetime: &str, from: &str, to: &str) -> Result<String, String> {
    let c = convert(datetime, from, to)?;
    serde_json::to_string_pretty(&c).map_err(|e| format!("serialize failed: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ny_to_tokyo_standard_time() {
        // 10 Jan 2024 14:30 EST (UTC-5) -> 11 Jan 2024 04:30 JST (UTC+9). 14h ahead.
        let c = convert("2024-01-10 14:30", "America/New_York", "Asia/Tokyo").unwrap();
        assert_eq!(c.from, "2024-01-10T14:30:00-05:00");
        assert_eq!(c.to, "2024-01-11T04:30:00+09:00");
        assert_eq!(c.to_zone, "Asia/Tokyo");
        assert_eq!(c.from_offset, "-05:00");
        assert_eq!(c.to_offset, "+09:00");
        assert_eq!(c.offset_diff_hours, 14.0);
        assert_eq!(c.offset_diff_minutes, 14 * 60);
        assert_eq!(c.to_weekday, "Thursday");
        assert!(!c.to_is_dst); // Tokyo has no DST
    }

    #[test]
    fn ny_summer_is_edt_dst() {
        // 10 Jul 2024: New York is on EDT (UTC-4), in DST.
        let c = convert("2024-07-10 09:00", "America/New_York", "UTC").unwrap();
        assert_eq!(c.from_offset, "-04:00");
        assert_eq!(c.to, "2024-07-10T13:00:00+00:00");
        // UTC is the *target*; to_is_dst reflects UTC (never DST).
        assert!(!c.to_is_dst);
        // But converting INTO New York summer flags DST:
        let c2 = convert("2024-07-10 13:00", "UTC", "America/New_York").unwrap();
        assert_eq!(c2.to_offset, "-04:00");
        assert!(c2.to_is_dst);
    }

    #[test]
    fn half_hour_zone_india() {
        // India Standard Time is UTC+5:30, no DST.
        let c = convert("2024-06-01 00:00", "UTC", "Asia/Kolkata").unwrap();
        assert_eq!(c.to, "2024-06-01T05:30:00+05:30");
        assert_eq!(c.to_offset, "+05:30");
        assert_eq!(c.offset_diff_minutes, 330);
        assert_eq!(c.offset_diff_hours, 5.5);
        assert!(!c.to_is_dst);
    }

    #[test]
    fn spring_forward_gap_is_rejected() {
        // 10 Mar 2024 02:30 does not exist in New York (clocks jump 2:00->3:00).
        let err = convert("2024-03-10 02:30", "America/New_York", "UTC").unwrap_err();
        assert!(err.contains("does not exist"), "got: {err}");
    }

    #[test]
    fn date_only_assumes_midnight() {
        let c = convert("2024-01-01", "UTC", "UTC").unwrap();
        assert_eq!(c.to, "2024-01-01T00:00:00+00:00");
    }

    #[test]
    fn rejects_input_with_embedded_offset() {
        let err = convert("2024-01-10T14:30:00Z", "UTC", "UTC").unwrap_err();
        assert!(err.contains("carries a timezone"), "got: {err}");
        let err2 = convert("2024-01-10T14:30:00+02:00", "UTC", "UTC").unwrap_err();
        assert!(err2.contains("carries a timezone"), "got: {err2}");
    }

    #[test]
    fn rejects_unknown_zone() {
        let err = convert("2024-01-10 14:30", "Mars/Olympus", "UTC").unwrap_err();
        assert!(err.contains("unknown source timezone"), "got: {err}");
        let err2 = convert("2024-01-10 14:30", "UTC", "Narnia").unwrap_err();
        assert!(err2.contains("unknown target timezone"), "got: {err2}");
    }

    #[test]
    fn rejects_garbage_datetime() {
        let err = convert("not a date", "UTC", "UTC").unwrap_err();
        assert!(err.contains("could not parse"), "got: {err}");
    }

    #[test]
    fn same_zone_is_identity() {
        let c = convert("2024-06-15 12:00:00", "Europe/London", "Europe/London").unwrap();
        assert_eq!(c.offset_diff_minutes, 0);
        assert_eq!(c.from, c.to);
    }

    #[test]
    fn render_emits_json() {
        let j = render("2024-01-10 14:30", "America/New_York", "Asia/Tokyo").unwrap();
        assert!(j.contains("\"to\""));
        assert!(j.contains("2024-01-11T04:30:00+09:00"));
    }

    #[test]
    fn lenient_parsing_am_pm_and_slashes() {
        let c1 = convert("2024/03/10 2:30 PM", "America/New_York", "UTC").unwrap();
        assert_eq!(c1.from, "2024-03-10T14:30:00-04:00");

        let c2 = convert("2024/03/10 2:30PM", "America/New_York", "UTC").unwrap();
        assert_eq!(c2.from, "2024-03-10T14:30:00-04:00");

        let c3 = convert("2024-03-10 02:30:00 pm", "America/New_York", "UTC").unwrap();
        assert_eq!(c3.from, "2024-03-10T14:30:00-04:00");
    }

    #[test]
    fn target_list_is_capped() {
        let list = |n: usize| vec!["Asia/Tokyo"; n].join(",");
        assert_eq!(convert("2024-01-10 14:30", "UTC", &list(1000)).unwrap().targets.len(), 1000);
        assert_eq!(
            convert("2024-01-10 14:30", "UTC", &list(1001)).err().unwrap(),
            "too many target timezones: 1001 (the limit is 1000)"
        );
    }

    #[test]
    fn multi_target_conversion() {
        let c = convert("2024-01-10 14:30", "America/New_York", "Asia/Tokyo, Europe/London").unwrap();
        assert_eq!(c.targets.len(), 2);
        assert_eq!(c.targets[0].to_zone, "Asia/Tokyo");
        assert_eq!(c.targets[1].to_zone, "Europe/London");

        // Top level corresponds to first target (Tokyo)
        assert_eq!(c.to_zone, "Asia/Tokyo");
        assert_eq!(c.to_offset, "+09:00");

        // Check meeting planner
        assert_eq!(c.meeting_planner.len(), 24);
        assert_eq!(c.meeting_planner[0].hour_index, 0);
        assert_eq!(c.meeting_planner[0].targets.len(), 2);
    }

    // Expected values below come from IANA tzdata 2026f compiled with `zic` and read
    // with `zdump -v` / Python `zoneinfo`, not from this crate.

    #[test]
    fn british_columbia_stays_on_minus_seven() {
        // zdump: "Sun Nov 1 09:00:00 2026 UT = 02:00:00 2026 MST isdst=0 gmtoff=-25200", the last transition.
        for zone in ["America/Vancouver", "Canada/Pacific"] {
            let c = convert("2026-12-24 09:00", zone, "UTC,America/Los_Angeles").unwrap();
            assert_eq!(c.from, "2026-12-24T09:00:00-07:00");
            assert_eq!(c.targets[0].to, "2026-12-24T16:00:00+00:00");
            assert_eq!(c.targets[1].to, "2026-12-24T08:00:00-08:00");
            let summer = convert("2027-07-01 12:00", "UTC", zone).unwrap();
            assert_eq!(summer.to, "2027-07-01T05:00:00-07:00");
            assert!(!summer.to_is_dst);
        }
    }

    #[test]
    fn other_2026_rule_changes() {
        for (zone, to) in [
            ("America/Edmonton", "2026-12-24T06:00:00-06:00"),
            ("America/Winnipeg", "2026-12-24T07:00:00-05:00"),
            ("America/Inuvik", "2026-12-24T06:00:00-06:00"),
            ("America/Havana", "2026-12-24T08:00:00-04:00"),
            ("Africa/Casablanca", "2026-12-24T12:00:00+00:00"),
        ] {
            assert_eq!(convert("2026-12-24 12:00", "UTC", zone).unwrap().to, to);
        }
    }

    #[test]
    fn page_names_the_bundled_database_release() {
        let page = include_str!("../../page/content.md");
        assert!(page.contains(jiff_tzdb::VERSION), "update the release in page/content.md");
    }

    #[test]
    fn dst_rules_do_not_run_out() {
        // US rule (15 USC 260a): second Sunday of March to first Sunday of November.
        let c = convert("2150-07-01 12:00", "UTC", "America/New_York").unwrap();
        assert_eq!(c.to, "2150-07-01T08:00:00-04:00");
        assert!(c.to_is_dst);
        // The last hours of year 9999 are outside jiff's instant range.
        let c = convert("9999-12-31 23:00", "America/New_York", "Asia/Tokyo").unwrap();
        assert_eq!(c.from, "9999-12-31T23:00:00-05:00");
        assert_eq!(c.to, "+10000-01-01T13:00:00+09:00");
    }

    #[test]
    fn year_needs_four_digits() {
        // ISO 8601 calendar dates have a four-digit year.
        for bad in [
            "10-03-24 14:30", "24-03-10 14:30", "03/10/24 2:30 PM", "3/10/24", "024-03-10",
            "10/03/2024", "02024-03-10", "+2024-03-10",
        ] {
            let err = convert(bad, "UTC", "Asia/Tokyo").unwrap_err();
            assert!(err.contains("could not parse datetime"), "{bad}: {err}");
            assert!(err.contains("four-digit year"), "{bad}: {err}");
        }
        assert_eq!(convert("2024-3-1 9:05", "UTC", "UTC").unwrap().to, "2024-03-01T09:05:00+00:00");
    }

    #[test]
    fn time_without_a_date_says_a_date_is_needed() {
        for bad in ["2:30 PM", "2:30PM", "14:30"] {
            let err = convert(bad, "UTC", "Asia/Tokyo").unwrap_err();
            assert!(err.contains("with the date first"), "{bad}: {err}");
        }
    }

    #[test]
    fn offsets_with_seconds_agree_with_the_iso_string() {
        // tzdata: Zone Asia/Tokyo 9:18:59 LMT until 1887, which rounds to +09:19.
        let c = convert("1880-01-01 00:00", "UTC", "Asia/Tokyo").unwrap();
        assert_eq!(c.to, "1880-01-01T09:18:59+09:19");
        assert_eq!(c.to_offset, "+09:19");
    }

    #[test]
    fn dst_flag_follows_the_database() {
        // Python zoneinfo `.dst()` != 0.
        for (utc, zone, dst) in [
            ("2016-12-15 12:00", "Europe/Istanbul", false),
            ("2022-12-01 12:00", "Asia/Amman", false),
            ("2022-12-01 12:00", "Asia/Damascus", false),
            ("2023-06-01 12:00", "America/Nuuk", false),
            ("2022-12-01 12:00", "America/Chihuahua", false),
            ("2022-12-01 12:00", "America/Ojinaga", false),
            ("2024-12-01 12:00", "America/Asuncion", false),
            ("2024-01-20 12:00", "Asia/Almaty", false),
            ("2024-07-01 12:00", "America/Scoresbysund", true),
            ("2019-12-01 12:00", "Pacific/Fiji", true),
            ("2019-11-01 12:00", "Pacific/Norfolk", true),
            ("2024-07-01 12:00", "Africa/Casablanca", false),
            ("2030-07-01 12:00", "Africa/Casablanca", false),
            ("2024-07-01 12:00", "Europe/London", true),
            ("2024-01-01 12:00", "Australia/Sydney", true),
            ("2024-07-01 12:00", "Australia/Sydney", false),
        ] {
            assert_eq!(convert(utc, "UTC", zone).unwrap().to_is_dst, dst, "{zone} {utc}");
        }
        // Not zoneinfo's answer: it encodes these as DST in winter (or in Ramadan)
        // with a negative shift. We report summer time as DST; see tzdata's `europe`.
        for (utc, zone, dst) in [
            ("2024-07-01 12:00", "Europe/Dublin", true),
            ("2024-01-01 12:00", "Europe/Dublin", false),
            ("2024-03-20 12:00", "Africa/Casablanca", false),
        ] {
            assert_eq!(convert(utc, "UTC", zone).unwrap().to_is_dst, dst, "{zone} {utc}");
        }
    }

    #[test]
    fn repeated_hour_is_read_as_the_first() {
        // zoneinfo: fold=0 is 05:30 UTC (EDT), fold=1 is 06:30 UTC (EST).
        let c = convert("2024-11-03 01:30", "America/New_York", "UTC").unwrap();
        assert_eq!(c.from, "2024-11-03T01:30:00-04:00");
        assert_eq!(c.to, "2024-11-03T05:30:00+00:00");
    }

    #[test]
    fn planner_covers_the_local_day_when_clocks_change() {
        let rows = |date: &str, zone: &str| -> Vec<(String, String)> {
            let planner = convert(date, zone, "UTC").unwrap().meeting_planner;
            for (i, slot) in planner.iter().enumerate() {
                assert_eq!(slot.hour_index as usize, i);
            }
            planner.into_iter().map(|s| (s.from_time, s.targets[0].to_time.clone())).collect()
        };
        let row = |a: &str, b: &str| (a.to_string(), b.to_string());

        // 23 hours: 02:00 does not exist.
        let spring = rows("2024-03-10 14:30", "America/New_York");
        assert_eq!(spring.len(), 23);
        assert_eq!(spring[1..3], [row("01:00", "06:00"), row("03:00", "07:00")]);
        assert_eq!(spring[22], row("23:00", "03:00"));

        // 25 hours: 01:00 happens at 05:00 and at 06:00 UTC.
        let autumn = rows("2024-11-03 12:00", "America/New_York");
        assert_eq!(autumn.len(), 25);
        assert_eq!(autumn[1..3], [row("01:00", "05:00"), row("01:00", "06:00")]);
        assert_eq!(autumn[24], row("23:00", "04:00"));

        // Havana's clocks skip midnight itself, so the day starts at 01:00.
        let havana = rows("2024-03-10 12:00", "America/Havana");
        assert_eq!((havana.len(), &havana[0]), (23, &row("01:00", "05:00")));

        let normal = rows("2024-06-01 12:00", "America/New_York");
        assert_eq!((normal.len(), &normal[0], &normal[23]), (24, &row("00:00", "04:00"), &row("23:00", "03:00")));
    }

    #[test]
    fn leap_second_is_rejected() {
        // Python: datetime(2024, 3, 10, 14, 30, 60) -> "second must be in 0..59".
        for bad in ["2024-03-10 14:30:60", "2024-03-10 2:30:60 PM", "2016-12-31 23:59:60"] {
            let err = convert(bad, "UTC", "UTC").unwrap_err();
            assert!(err.contains("seconds must be 00 to 59"), "{bad}: {err}");
        }
        assert_eq!(convert("2024-03-10 14:30:59", "UTC", "UTC").unwrap().unix, 1_710_081_059);
    }

    #[test]
    fn gap_error_says_what_the_clocks_did() {
        // zdump: Apia went from 2011-12-29 23:59:59 -10 to 2011-12-31 00:00:00 +14.
        let err = convert("2011-12-30 12:00", "Pacific/Apia", "UTC").unwrap_err();
        assert!(err.contains("does not exist in Pacific/Apia"), "got: {err}");
        assert!(err.contains("from 2011-12-30 00:00:00 to 2011-12-31 00:00:00"), "got: {err}");
        assert!(!err.contains("daylight") && !err.contains("that hour"), "got: {err}");

        let err = convert("2024-03-10 02:30", "America/New_York", "UTC").unwrap_err();
        assert!(err.contains("daylight-saving spring-forward gap"), "got: {err}");
        assert!(err.contains("from 2024-03-10 02:00:00 to 2024-03-10 03:00:00"), "got: {err}");
    }
}
