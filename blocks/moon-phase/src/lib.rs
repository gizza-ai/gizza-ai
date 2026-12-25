//! gizza-ai/moon-phase: the Moon's phase on a date and the next phases. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_moon_phase_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    date: String,
    #[serde(deserialize_with = "text")]
    time: String,
    #[serde(deserialize_with = "text")]
    time_zone: String,
    #[serde(deserialize_with = "text")]
    list: String,
    #[serde(deserialize_with = "count")]
    count: Option<f64>,
}

fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        // 20260103; core explains any other number.
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("date, time, time_zone and list must be text, such as \"2026-01-03\"")),
    }
}

/// Agents sometimes send "12" instead of 12.
fn count<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    let value = Value::deserialize(d)?;
    let number = match &value {
        Value::Null => return Ok(None),
        Value::Number(n) => n.as_f64(),
        Value::String(s) if s.trim().is_empty() => return Ok(None),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    };
    number.map(Some).ok_or_else(|| serde::de::Error::custom("count must be a whole number, such as 12"))
}

fn now_unix() -> Option<i64> {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?;
    i64::try_from(since.as_secs()).ok()
}

fn run(a: Args) -> Result<core::Moon, SkillError> {
    let input = core::Input { date: &a.date, time: &a.time, time_zone: &a.time_zone, list: &a.list, count: a.count };
    core::calculate(&input, now_unix()).map_err(SkillError::InvalidArgs)
}

const DATE: &str = "One date from 1600-01-01 to 2600-12-31 in the Gregorian calendar, such as \"2026-01-03\", \"20260103\", \"3 January 2026\" or \"Jan 3, 2026\" (English month names), or \"now\", \"today\", \"tomorrow\" or \"yesterday\" in time_zone. The year needs four digits. 13/1/2026 is accepted, but 3/4/2026 is an error, because it could be March or April. A time can follow, also with a UTC offset: \"2026-01-03 22:30\", \"2026-01-03T22:30:00-05:00\". Month names alone, Julian Dates and Unix timestamps are not accepted. At most 100 characters, like every text field here.";
const TIME: &str = "Optional. Time of day on that date in time_zone, such as \"22:30\" or \"10:30 pm\"; without am or pm it is a 24-hour time. Not allowed if date already has a time. Without a time, illumination, age and distance are for 12:00 noon, and the next phases are counted from the start of the date, so a Full Moon at 05:00 that day is still the next one. With a time, they are counted from that time.";
const TIME_ZONE: &str = "Time zone of the date entered and of all dates returned: a UTC offset with its sign, such as \"-05:00\" or \"+5:30\" (up to 14 hours), or an IANA name, such as \"America/New_York\", which also follows daylight-saving time. It matters: the same Full Moon can fall on two dates in two zones. Default: the offset written in date, otherwise UTC, with a note. A fixed offset stays the same all year. Abbreviations such as EST or IST are errors, because they are ambiguous.";
const LIST: &str = "Which phases go in upcoming: all (default: New Moon, First Quarter, Full Moon and Last Quarter in turn), or only new, first_quarter, full or last_quarter. The next New Moon and the next Full Moon are always returned.";
const COUNT: &str = "How many phases go in upcoming, 1 to 100; default 4, one full cycle if list is all. For the phases of a year, enter 1 January and 50; for its Full Moons, list full and 13. The list does not stop at the end of the year.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("date").required().describe(DATE))
        .param(Param::string("time").describe(TIME))
        .param(Param::string("time_zone").describe(TIME_ZONE))
        .param(Param::enumv("list", core::LISTS).default(core::LISTS[0]).describe(LIST))
        .param(Param::integer("count").default(core::DEFAULT_COUNT).min(1.0).max(core::MAX_COUNT as f64).describe(COUNT))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct MoonPhase;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/moon-phase",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Get the moon phase and illumination for any date, and the next new and full moons",
    skill(
        description = "Get the Moon's phase and illumination for a date, and the dates and times of the next New Moon, Full Moon and other phases. Uses the true phases (Meeus, Astronomical Algorithms), not an average 29.53-day cycle. Returns phase, illumination_percent, waxing, the moment they are for (date, time, utc_offset, weekday, time_zone, utc), exact_phase_on_date (the phase that falls on this date, or null), age_days (days since the last New Moon), moon_sun_angle_degrees (0 New Moon, 90 First Quarter, 180 Full Moon, 270 Last Quarter), distance_km (from the Earth's center, to 100 km), last_new_moon, next_new_moon, next_full_moon, upcoming (a list) and notes. Each phase has its date, time, utc_offset and weekday in time_zone, and utc. Set time_zone: the date of a phase depends on it. A date on which one of the four main phases falls is named after it for the whole day; other dates are Waxing Crescent, Waxing Gibbous, Waning Gibbous or Waning Crescent. Phase times agree with the US Naval Observatory to about a minute, so close to midnight another source can give the neighboring date (a note says when); from 2150 on, they can be off by several minutes or more, because the Earth's rotation cannot be predicted. Read the notes: they say how the input was read. Illumination is as seen from the Earth's center and nearly the same everywhere. Not included: moonrise and moonset, eclipses, supermoons, names such as Harvest Moon, and zodiac signs.",
        parameters = schema_json()
    ),
)]
impl MoonPhase {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "moon-phase", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored = json!({
            "type": "object",
            "properties": {
                "date": { "type": "string", "description": DATE },
                "time": { "type": "string", "description": TIME },
                "time_zone": { "type": "string", "description": TIME_ZONE },
                "list": { "type": "string", "enum": ["all", "new", "first_quarter", "full", "last_quarter"], "default": "all", "description": LIST },
                "count": { "type": "integer", "default": 4, "minimum": 1, "maximum": 100, "description": COUNT }
            },
            "required": ["date"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "moon-phase", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// Full Moon 2026-01-03 10:03 and New Moon 2026-01-18 19:52 UT: US Naval Observatory.
    #[test]
    fn response_shape() {
        let r = call(json!({ "date": "2026-01-03", "time_zone": "-05:00", "count": 1 })).unwrap();
        let full = json!({
            "phase": "Full Moon", "date": "2026-01-03", "time": "05:03", "utc_offset": "-05:00",
            "weekday": "Saturday", "utc": "2026-01-03T10:03Z"
        });
        assert_eq!(r["phase"], "Full Moon");
        assert_eq!((&r["exact_phase_on_date"], &r["next_full_moon"], &r["upcoming"]), (&full, &full, &json!([full])));
        assert_eq!(r["next_new_moon"]["utc"], "2026-01-18T19:52Z");
        assert_eq!((&r["waxing"], &r["time"], &r["utc"]), (&json!(false), &json!("12:00"), &json!("2026-01-03T17:00Z")));
        assert_eq!((&r["utc_offset"], &r["time_zone"], &r["weekday"]), (&json!("-05:00"), &json!("UTC-05:00"), &json!("Saturday")));
        let mut keys: Vec<_> = r.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "age_days", "date", "distance_km", "exact_phase_on_date", "illumination_percent", "last_new_moon",
                "moon_sun_angle_degrees", "next_full_moon", "next_new_moon", "notes", "phase", "time", "time_zone",
                "upcoming", "utc", "utc_offset", "waxing", "weekday"
            ]
        );
        assert_eq!(call(json!({ "date": "2026-01-04" })).unwrap()["exact_phase_on_date"], Value::Null);
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        for date in ["2026-01-03", "20260103", "3 January 2026", "Jan 3, 2026", "2026-01-03 22:30", "2026-01-03T22:30:00-05:00"] {
            assert!(DATE.contains(&format!("\"{date}\"")), "{date}");
            assert_eq!(call(json!({ "date": date })).unwrap()["date"], "2026-01-03", "{date}");
        }
        for word in ["now", "today", "tomorrow", "yesterday"] {
            assert!(DATE.contains(&format!("\"{word}\"")) && call(json!({ "date": word })).is_ok());
        }
        assert!(DATE.contains(&format!("from {}-01-01 to {}-12-31", core::MIN_YEAR, core::MAX_YEAR)));
        assert!(DATE.contains(&format!("At most {} characters", core::MAX_CHARS)));
        for (date, ok) in [("1600-01-01", true), ("2600-12-31", true), ("1599-12-31", false), ("2601-01-01", false), ("13/1/2026", true), ("3/4/2026", false)] {
            assert_eq!(call(json!({ "date": date })).is_ok(), ok, "{date}");
        }
        for zone in ["-05:00", "+5:30", "America/New_York"] {
            assert!(TIME_ZONE.contains(&format!("\"{zone}\"")) && call(json!({ "date": "2026-01-03", "time_zone": zone })).is_ok());
        }
        for zone in ["EST", "IST"] {
            assert!(call(json!({ "date": "2026-01-03", "time_zone": zone })).unwrap_err().contains("abbreviation"));
        }
        assert_eq!(call(json!({ "date": "2026-01-03", "time": "10:30 pm" })).unwrap()["time"], "22:30");
        // The advice for a year, checked against 2026: 50 phases and 13 Full Moons (USNO).
        for (list, count) in [("all", 50), ("full", 13)] {
            let r = call(json!({ "date": "2026-01-01", "time_zone": "UTC", "list": list, "count": count })).unwrap();
            assert!(r["upcoming"][count - 1]["date"].as_str().unwrap().starts_with("2026-12"));
        }
        assert_eq!(call(json!({ "date": "2026-01-01" })).unwrap()["upcoming"].as_array().unwrap().len(), 4);
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        assert_eq!(call(json!({ "date": 20260103, "time": null, "count": "2" })).unwrap()["date"], "2026-01-03");
        assert!(call(json!({ "date": 1767441600 })).unwrap_err().contains("Unix timestamps"));
        assert!(call(json!({ "date": ["2026-01-03"] })).unwrap_err().contains("must be text"));
        assert!(call(json!({ "date": "2026-01-03", "count": "many" })).unwrap_err().contains("whole number"));
        assert!(call(json!({ "date": "2026-01-03", "count": 101 })).unwrap_err().contains("from 1 to 100"));
        assert!(call(json!({ "date": "2026-01-03", "timezone": "UTC" })).unwrap_err().contains("unknown field `timezone`"));
        assert!(call(json!({})).unwrap_err().contains("Enter a date"));
    }
}
