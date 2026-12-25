//! Time zones as people write them: IANA names and UTC offsets. Abbreviations have several
//! meanings, so they are errors that name the places to choose from.
use crate::quoted;
use jiff::tz::{Offset, TimeZone};
use jiff::Timestamp;

pub struct Zone {
    /// `America/New_York`, `UTC` or `UTC+05:30`.
    pub name: String,
    pub tz: TimeZone,
}

impl Zone {
    pub fn fixed(seconds: i32) -> Zone {
        let name = if seconds == 0 { "UTC".to_string() } else { format!("UTC{}", offset_text(seconds)) };
        // read_offset() allows -12:00 to +14:00, far inside the range of jiff.
        let tz = Offset::from_seconds(seconds).map_or(TimeZone::UTC, TimeZone::fixed);
        Zone { name, tz }
    }
}

/// `+05:30`, or with seconds for local times from before standard time, `-04:56:02`.
pub fn offset_text(seconds: i32) -> String {
    let (sign, n) = (if seconds < 0 { '-' } else { '+' }, seconds.abs());
    let text = format!("{sign}{:02}:{:02}", n / 3600, n / 60 % 60);
    if n % 60 == 0 { text } else { format!("{text}:{:02}", n % 60) }
}

/// `±h`, `±hh`, `±hhmm` or `±hh:mm`, in seconds. None if it does not look like an offset.
pub fn read_offset(s: &str) -> Option<Result<i32, String>> {
    let (sign, body) = match (s.strip_prefix('+'), s.strip_prefix('-')) {
        (Some(body), _) => (1, body),
        (_, Some(body)) => (-1, body),
        _ => return None,
    };
    let all_digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    let (h, m) = match body.split_once(':') {
        Some((h, m)) if matches!(h.len(), 1 | 2) && m.len() == 2 => (h, m),
        Some(_) => return None,
        None if body.len() == 4 => (body.get(..2)?, body.get(2..)?),
        None if matches!(body.len(), 1 | 2) => (body, "00"),
        None => return None,
    };
    if !all_digits(h) || !all_digits(m) {
        return None;
    }
    let (h, m): (i32, i32) = (h.parse().ok()?, m.parse().ok()?);
    let seconds = sign * (h * 3600 + m * 60);
    if m > 59 || !(-12 * 3600..=14 * 3600).contains(&seconds) {
        return Some(Err(format!(
            "{} is not a UTC offset in use; they go from -12:00 to +14:00. For a start and an end time, make one code for each.",
            quoted(s)
        )));
    }
    Some(Ok(seconds))
}

/// IANA has entries for some of these, but with a fixed offset or old rules that are not what
/// people mean.
fn abbreviation(name: &str) -> Option<&'static str> {
    Some(match name.to_ascii_uppercase().as_str() {
        "EST" | "EDT" | "EST5EDT" | "ET" => "America/New_York (summer time included), or -05:00 for EST and -04:00 for EDT",
        "CST" | "CDT" | "CST6CDT" | "CT" => "America/Chicago, Asia/Shanghai or America/Havana, or an offset such as -06:00",
        "MST" | "MDT" | "MST7MDT" | "MT" => "America/Denver, or America/Phoenix for Arizona, or an offset such as -07:00",
        "PST" | "PDT" | "PST8PDT" | "PT" => "America/Los_Angeles (summer time included), or -08:00 for PST and -07:00 for PDT",
        "AST" | "ADT" => "America/Halifax or Asia/Riyadh, or an offset such as -04:00",
        "HST" => "Pacific/Honolulu, or -10:00",
        "CET" | "CEST" | "MET" | "MEZ" | "MESZ" => "Europe/Berlin or Europe/Paris, or +01:00 for CET and +02:00 for CEST",
        "EET" | "EEST" => "Europe/Helsinki or Europe/Athens, or +02:00 for EET and +03:00 for EEST",
        "WET" | "WEST" => "Europe/Lisbon, or +00:00 for WET and +01:00 for WEST",
        "BST" => "Europe/London or Asia/Dhaka, or +01:00 for British Summer Time",
        "IST" => "Asia/Kolkata, Europe/Dublin or Asia/Jerusalem, or an offset such as +05:30",
        "AEST" | "AEDT" => "Australia/Sydney or Australia/Brisbane, or +10:00 for AEST and +11:00 for AEDT",
        "JST" => "Asia/Tokyo, or +09:00",
        "SGT" => "Asia/Singapore, or +08:00",
        "MSK" => "Europe/Moscow, or +03:00",
        _ => return None,
    })
}

/// A zone name or offset. None if the text is not recognised as one at all.
pub fn read_zone(text: &str) -> Option<Result<Zone, String>> {
    let upper = text.to_ascii_uppercase();
    if matches!(upper.as_str(), "Z" | "UTC" | "GMT" | "ETC/UTC" | "ETC/GMT") {
        return Some(Ok(Zone::fixed(0)));
    }
    let rest = upper.strip_prefix("UTC").or_else(|| upper.strip_prefix("GMT")).unwrap_or(&upper);
    if let Some(offset) = read_offset(rest.trim_start()) {
        return Some(offset.map(Zone::fixed));
    }
    if let Some(places) = abbreviation(text) {
        return Some(Err(format!("the time zone abbreviation {} has several meanings or no summer time. Write {places}.", quoted(text))));
    }
    let (name, data) = jiff_tzdb::get(&text.replace(' ', "_")).filter(|(name, _)| *name != "Factory")?;
    let tz = TimeZone::tzif(name, data);
    Some(tz.map(|tz| Zone { name: name.to_string(), tz }).map_err(|e| e.to_string()))
}

/// `Etc/GMT+5` is UTC-5: some computers report such a name as their time zone.
pub fn reversed_sign(zone: &Zone, unix: i64) -> Option<String> {
    zone.name.strip_prefix("Etc/GMT").filter(|n| n.starts_with(['+', '-']))?;
    let offset = Timestamp::from_second(unix).map(|t| zone.tz.to_offset(t).seconds()).ok()?;
    Some(format!("{} is UTC{}: these names have the opposite sign.", zone.name, offset_text(offset)))
}

/// The error for text that must be a zone and is not: "Berlin" names Europe/Berlin.
pub fn unknown_zone(text: &str) -> String {
    let name = text.replace(' ', "_");
    let city = name.rsplit('/').next().unwrap_or("");
    let matches: Vec<&str> = jiff_tzdb::available()
        .filter(|n| !city.is_empty() && n.rsplit('/').next().is_some_and(|c| c.eq_ignore_ascii_case(city)))
        .take(3)
        .collect();
    let hint = match matches.is_empty() {
        true => "Use an IANA name such as America/New_York, Europe/London or Asia/Tokyo, or an offset such as UTC+2.".to_string(),
        false => format!("Did you mean {}?", matches.join(" or ")),
    };
    format!("{} is not a time zone name. {hint}", quoted(text))
}
