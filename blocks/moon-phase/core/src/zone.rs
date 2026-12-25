//! The time zone: a fixed UTC offset, or a place in the IANA database with its clock changes.

use super::parse::{clean, quote};
use jiff::civil::{Date, DateTime};
use jiff::tz::{AmbiguousOffset, Offset, TimeZone};
use jiff::Timestamp;

pub struct Zone {
    pub name: String,
    tz: TimeZone,
}

/// The clock at an instant.
pub fn civil_at(unix: i64, offset: i32) -> DateTime {
    let offset = Offset::from_seconds(offset).unwrap_or(Offset::UTC);
    // Years 1600 to 2609, far within jiff's range.
    offset.to_datetime(Timestamp::from_second(unix).unwrap_or(Timestamp::UNIX_EPOCH))
}

/// "-05:00". Offsets from before standard time can have seconds.
pub fn offset_text(seconds: i32) -> String {
    let (sign, s) = (if seconds < 0 { '-' } else { '+' }, seconds.abs());
    let text = format!("{sign}{:02}:{:02}", s / 3600, s / 60 % 60);
    if s % 60 == 0 { text } else { format!("{text}:{:02}", s % 60) }
}

/// "+02:00", "-0530" or "+2" in seconds.
pub fn parse_offset(text: &str) -> Option<i64> {
    let sign = match text.chars().next()? {
        '+' => 1,
        '-' => -1,
        _ => return None,
    };
    let digits = text.get(1..)?.trim_start();
    let (h, m) = match digits.split_once(':') {
        Some((h, m)) if m.len() == 2 => (h, m),
        Some(_) => return None,
        None if digits.len() == 4 => (digits.get(..2)?, digits.get(2..)?),
        None => (digits, "00"),
    };
    if !(1..=2).contains(&h.len()) || !format!("{h}{m}").bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
    (m < 60 && h * 60 + m <= 14 * 60).then_some(sign * (h * 60 + m) * 60)
}

/// "UTC", "Z", "GMT+2", "-05:00" in seconds.
pub fn parse_utc(text: &str) -> Option<i64> {
    let upper = text.to_ascii_uppercase();
    let rest = ["UTC", "GMT", "UT", "Z"].iter().find_map(|name| upper.strip_prefix(name)).unwrap_or(&upper).trim();
    if rest.is_empty() { Some(0) } else { parse_offset(rest) }
}

impl Zone {
    pub fn fixed(seconds: i64) -> Zone {
        let seconds = seconds as i32;
        let name = if seconds == 0 { "UTC".into() } else { format!("UTC{}", offset_text(seconds)) };
        Zone { name, tz: TimeZone::fixed(Offset::from_seconds(seconds).unwrap_or(Offset::UTC)) }
    }

    pub fn parse(text: &str, notes: &mut Vec<String>) -> Result<Zone, String> {
        let text = clean(text, "time zone")?;
        if let Some(seconds) = parse_utc(&text) {
            return Ok(Zone::fixed(seconds));
        }
        let q = quote(&text);
        let name = text.replace(' ', "_");
        // Short names without a slash, such as EST, are mostly abbreviations; Japan and EST5EDT are not.
        let full = name.contains('/') || name.len() > 4 && !name.eq_ignore_ascii_case("Factory") || ["Cuba", "Eire", "Iran"].iter().any(|n| name.eq_ignore_ascii_case(n));
        if full {
            if let Some((name, tz)) = jiff_tzdb::get(&name).and_then(|(n, data)| Some((n, TimeZone::tzif(n, data).ok()?))) {
                if name.starts_with("Etc/GMT") && name.contains(['+', '-']) {
                    let zone = Zone { name: name.into(), tz };
                    let (_, offset) = zone.at(0);
                    notes.push(format!("In the names Etc/GMT+N the sign is reversed: {name} is UTC{}.", offset_text(offset)));
                    return Ok(zone);
                }
                return Ok(Zone { name: name.into(), tz });
            }
        }
        let how = "Write a UTC offset with its sign, from -14:00 to +14:00, such as -05:00, or a place with its clock changes, such as America/New_York.";
        // "Paris", "New York"
        let city = name.rsplit('/').next().unwrap_or(&name);
        let places: Vec<&str> = jiff_tzdb::available()
            .filter(|n| n.rsplit_once('/').is_some_and(|(_, last)| last.eq_ignore_ascii_case(city)))
            .take(3)
            .collect();
        if !places.is_empty() {
            return Err(format!("The time zone {q} is not a full name. Did you mean {}?", places.join(" or ")));
        }
        if text.chars().all(|c| c.is_ascii_alphabetic()) && (2..=4).contains(&text.len()) {
            return Err(format!("The time zone {q} is an abbreviation, and those can mean several zones or hide daylight-saving time. {how}"));
        }
        let unsigned = text.starts_with(|c: char| c.is_ascii_digit());
        let sign = if unsigned { " The sign is missing." } else { "" };
        Err(format!("The time zone {q} is not known.{sign} {how}"))
    }

    /// The clock at an instant, and its UTC offset in seconds.
    pub fn at(&self, unix: i64) -> (DateTime, i32) {
        let t = Timestamp::from_second(unix).unwrap_or(Timestamp::UNIX_EPOCH);
        let offset = self.tz.to_offset(t);
        (offset.to_datetime(t), offset.seconds())
    }

    /// The instant at which the clock shows `local`.
    pub fn unix(&self, local: DateTime, notes: &mut Vec<String>) -> Result<i64, String> {
        let shown = local.strftime("%Y-%m-%d %H:%M");
        let offset = match self.tz.to_ambiguous_timestamp(local).offset() {
            AmbiguousOffset::Unambiguous { offset } => offset,
            AmbiguousOffset::Fold { before, after } => {
                notes.push(format!(
                    "{shown} came twice in {} because the clocks went back. This is the first one, at UTC{}; for the other, write UTC{} as the time zone.",
                    self.name,
                    offset_text(before.seconds()),
                    offset_text(after.seconds())
                ));
                before
            }
            AmbiguousOffset::Gap { .. } => {
                return Err(format!(
                    "{shown} did not exist in {}, because the clocks went forward over it. Enter an earlier or later time.",
                    self.name
                ));
            }
        };
        Ok(super::local_unix(local) - i64::from(offset.seconds()))
    }

    /// If the clocks changed over this time, just before or after the change.
    fn nearest(&self, local: DateTime) -> i64 {
        let offset = match self.tz.to_ambiguous_timestamp(local).offset() {
            AmbiguousOffset::Unambiguous { offset } => offset,
            AmbiguousOffset::Fold { before, .. } | AmbiguousOffset::Gap { before, .. } => before,
        };
        super::local_unix(local) - i64::from(offset.seconds())
    }

    /// The first moment of a date.
    pub fn start_of(&self, date: Date) -> Result<i64, String> {
        let start = self.nearest(date.at(0, 0, 0, 0));
        if self.at(start).0.date() != date {
            return Err(format!("{date} did not exist in {}: the clocks there skipped it. Enter the date before or after.", self.name));
        }
        Ok(start)
    }

    pub fn noon(&self, date: Date) -> i64 {
        self.nearest(date.at(12, 0, 0, 0))
    }
}
