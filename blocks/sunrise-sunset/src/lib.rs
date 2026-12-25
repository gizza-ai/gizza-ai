//! gizza-ai/sunrise-sunset: sunrise, sunset, twilight and day length for a place and a date.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_sunrise_sunset_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    latitude: String,
    #[serde(deserialize_with = "text")]
    longitude: String,
    #[serde(deserialize_with = "text")]
    date: String,
    #[serde(deserialize_with = "text")]
    time_zone: String,
    #[serde(deserialize_with = "count")]
    days: Option<f64>,
}

/// Agents often send coordinates as numbers.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        // Display of f64 has no exponent: 0.00001, not 1e-5.
        Value::Number(n) => Ok(n.as_f64().map_or_else(|| n.to_string(), |n| n.to_string())),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom(
            "latitude, longitude, date and time_zone must each be one text, such as \"51.5074\", \"-0.1278\", \"2026-06-21\" and \"Europe/London\"",
        )),
    }
}

/// Agents sometimes send "7" instead of 7.
fn count<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    let value = Value::deserialize(d)?;
    let number = match &value {
        Value::Null => return Ok(None),
        Value::Number(n) => n.as_f64(),
        Value::String(s) if s.trim().is_empty() => return Ok(None),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    };
    number.map(Some).ok_or_else(|| serde::de::Error::custom("days must be a whole number, such as 7"))
}

fn now_unix() -> Option<i64> {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?;
    i64::try_from(since.as_secs()).ok()
}

fn run(a: Args) -> Result<core::Sun, SkillError> {
    let input = core::Input { latitude: &a.latitude, longitude: &a.longitude, date: &a.date, time_zone: &a.time_zone, days: a.days };
    core::calculate(&input, now_unix()).map_err(SkillError::InvalidArgs)
}

const LATITUDE: &str = "Latitude of the place, -90 to 90, south negative: decimal degrees such as \"51.5074\" or \"-33.8688\", or with a direction or minutes, such as \"33.8688 S\" or \"51°30'27\\\"N\". 51.30 is decimal degrees, not 51°30'. Place names are not looked up: enter the coordinates. At most 100 characters, like every text field here.";
const LONGITUDE: &str = "Longitude of the place, -180 to 180, west negative: such as \"-0.1278\", \"151.2093\", \"0.1278 W\" or \"0°7'40\\\"W\". New York is -74.006, not 74.006. On the command line, write a negative number with its name: longitude=-0.1278, and the same for latitude.";
const DATE: &str = "The date at the place, from 1600-01-01 to 2600-12-31 in the Gregorian calendar, such as \"2026-06-21\", \"20260621\", \"21 June 2026\" or \"Jun 21, 2026\" (English month names), or \"today\", \"tomorrow\" or \"yesterday\" in time_zone. The year needs four digits. 21/6/2026 is accepted, but 3/4/2026 is an error, because it could be March or April. No time of day.";
const TIME_ZONE: &str = "Time zone for all times in the result, normally that of the place: an IANA name such as \"Europe/London\" or \"America/New_York\", which follows daylight-saving time, or a UTC offset with its sign, such as \"-05:00\" or \"+5:30\" (up to 14 hours), which stays the same all year. Default: UTC, with a note. Abbreviations such as EST or IST are errors, because they are ambiguous.";
const DAYS: &str = "How many days to list, starting with date: 1 (default) to 366. With more than 1, the result also has table, with sunrise, sunset and day length for each day; twilight and the rest are for the first date only.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("latitude").required().describe(LATITUDE))
        .param(Param::string("longitude").required().describe(LONGITUDE))
        .param(Param::string("date").required().describe(DATE))
        .param(Param::string("time_zone").describe(TIME_ZONE))
        .param(Param::integer("days").default(1).min(1.0).max(core::MAX_DAYS as f64).describe(DAYS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct SunriseSunset;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/sunrise-sunset",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Get sunrise, sunset, twilight and day length for any coordinates and date",
    skill(
        description = "Calculate sunrise, sunset, day length, solar noon and civil, nautical and astronomical twilight for a latitude, longitude and date. Works offline for any date from 1600 to 2600; no place names, weather or API. Returns sunrise, sunset and solar_noon as local time with UTC offset (2026-06-21T04:43+01:00, to the minute, or null if there is none), day_length (HH:MM) and day_length_minutes, sun_status, the direction of sunrise and sunset in degrees from true north, solar_noon_altitude_degrees (as seen, so with the bending of light by the air), civil_twilight, nautical_twilight and astronomical_twilight (each with dawn, dusk and status), table (if days is more than 1) and notes. sun_status is rises_and_sets, up_all_day (midnight sun, 24:00), down_all_day (polar night, 00:00), or, on a day between those, rises_only or sets_only. Twilight status is normal, all_night (the Sun does not get that far below the horizon, so there is no dawn or dusk), none (it stays further below all day), dawn_only or dusk_only. A day here is the 24 hours around solar noon, so with a late sunset, or a time zone far from the place, a time can be on the date before or after: read the date in each time. Sunrise and sunset are when the upper edge of the Sun touches a flat sea-level horizon in average air (center at -0.833 degrees); twilights are at -6, -12 and -18 degrees. Tables of the US Naval Observatory agree to within a minute, but close to polar day or night, where the Sun moves almost along the horizon, real times can be many minutes off (a note says when). Mountains, buildings and the height of the observer are not included. Not included either: moonrise and golden hour. Read the notes: they say how the input was read.",
        parameters = schema_json()
    ),
)]
impl SunriseSunset {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "sunrise-sunset", run) {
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
                "latitude": { "type": "string", "description": LATITUDE },
                "longitude": { "type": "string", "description": LONGITUDE },
                "date": { "type": "string", "description": DATE },
                "time_zone": { "type": "string", "description": TIME_ZONE },
                "days": { "type": "integer", "default": 1, "minimum": 1, "maximum": 366, "description": DAYS }
            },
            "required": ["latitude", "longitude", "date"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "sunrise-sunset", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// Times: US Naval Observatory for 51.5 N, 0.13 W (its sunset is 21:21; NOAA has 21:22).
    /// Directions and height: NOAA Solar Calculator.
    #[test]
    fn response_shape() {
        let r = call(json!({ "latitude": 51.5, "longitude": -0.13, "date": "2026-06-21", "time_zone": "Europe/London" })).unwrap();
        assert_eq!(
            r,
            json!({
                "date": "2026-06-21", "weekday": "Sunday", "latitude": 51.5, "longitude": -0.13, "time_zone": "Europe/London",
                "sun_status": "rises_and_sets", "sunrise": "2026-06-21T04:43+01:00", "sunset": "2026-06-21T21:22+01:00",
                "day_length": "16:39", "day_length_minutes": 999,
                "solar_noon": "2026-06-21T13:02+01:00", "solar_noon_altitude_degrees": 61.9,
                "sunrise_azimuth_degrees": 49.0, "sunset_azimuth_degrees": 311.0,
                "civil_twilight": { "dawn": "2026-06-21T03:55+01:00", "dusk": "2026-06-21T22:09+01:00", "status": "normal" },
                "nautical_twilight": { "dawn": "2026-06-21T02:41+01:00", "dusk": "2026-06-21T23:24+01:00", "status": "normal" },
                "astronomical_twilight": { "dawn": null, "dusk": null, "status": "all_night" },
                "notes": []
            })
        );
        let r = call(json!({ "latitude": "69.65", "longitude": "18.96", "date": "2026-12-21", "time_zone": "+01:00", "days": 2 })).unwrap();
        assert_eq!((&r["sun_status"], &r["sunrise"], &r["day_length"]), (&json!("down_all_day"), &Value::Null, &json!("00:00")));
        assert_eq!(r["table"][1], json!({ "date": "2026-12-22", "sunrise": null, "sunset": null, "day_length": "00:00", "sun_status": "down_all_day" }));
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        let at = |latitude: &str, longitude: &str, date: &str, zone: &str| {
            call(json!({ "latitude": latitude, "longitude": longitude, "date": date, "time_zone": zone }))
        };
        for (text, value) in [("51.5074", 51.5074), ("-33.8688", -33.8688), ("33.8688 S", -33.8688), ("51°30'27\"N", 51.5075)] {
            assert!(LATITUDE.contains(&text.replace('"', "\\\"")), "{text}");
            assert_eq!(at(text, "0", "2026-06-21", "UTC").unwrap()["latitude"], value);
        }
        for (text, value) in [("-0.1278", -0.1278), ("151.2093", 151.2093), ("0.1278 W", -0.1278), ("0°7'40\"W", -0.127778)] {
            assert!(LONGITUDE.contains(&text.replace('"', "\\\"")), "{text}");
            assert_eq!(at("0", text, "2026-06-21", "UTC").unwrap()["longitude"], value);
        }
        for date in ["2026-06-21", "20260621", "21 June 2026", "Jun 21, 2026"] {
            assert!(DATE.contains(&format!("\"{date}\"")), "{date}");
            assert_eq!(at("0", "0", date, "UTC").unwrap()["date"], "2026-06-21", "{date}");
        }
        for word in ["today", "tomorrow", "yesterday"] {
            assert!(DATE.contains(&format!("\"{word}\"")) && at("0", "0", word, "UTC").is_ok());
        }
        assert!(DATE.contains(&format!("from {}-01-01 to {}-12-31", core::MIN_YEAR, core::MAX_YEAR)));
        assert!(LATITUDE.contains(&format!("At most {} characters", core::MAX_CHARS)));
        for (date, ok) in [("1600-01-01", true), ("2600-12-31", true), ("1599-12-31", false), ("2601-01-01", false), ("21/6/2026", true), ("3/4/2026", false)] {
            assert_eq!(at("0", "0", date, "UTC").is_ok(), ok, "{date}");
        }
        for zone in ["Europe/London", "America/New_York", "-05:00", "+5:30"] {
            assert!(TIME_ZONE.contains(&format!("\"{zone}\"")) && at("0", "0", "2026-06-21", zone).is_ok());
        }
        for zone in ["EST", "IST"] {
            assert!(at("0", "0", "2026-06-21", zone).unwrap_err().contains("abbreviation"));
        }
        assert!(at("London", "0", "2026-06-21", "UTC").unwrap_err().contains("not looked up"));
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        let r = call(json!({ "latitude": 0.00001, "longitude": -1e-5, "date": 20260621, "time_zone": null, "days": "2" })).unwrap();
        assert_eq!((&r["latitude"], &r["longitude"], &r["date"]), (&json!(0.00001), &json!(-0.00001), &json!("2026-06-21")));
        assert_eq!(r["table"].as_array().unwrap().len(), 2);
        assert!(r["notes"][1].as_str().unwrap().contains("UTC"));
        let e = |v| call(v).unwrap_err();
        assert_eq!(call(json!({ "latitude": 0, "longitude": 0, "date": "2026-06-21", "time_zone": -5 })).unwrap()["time_zone"], "UTC-05:00");
        assert!(e(json!({ "latitude": 0, "longitude": 0, "date": "2026-06-21", "time_zone": 5 })).contains("sign is missing"));
        assert!(e(json!({ "latitude": 0, "longitude": 0, "date": 1767441600 })).contains("Unix timestamps"));
        assert!(e(json!({ "latitude": [0, 0], "longitude": 0, "date": "2026-06-21" })).contains("must each be one text"));
        assert!(e(json!({ "latitude": 0, "longitude": 0, "date": "2026-06-21", "days": 367 })).contains("from 1 to 366"));
        assert!(e(json!({ "latitude": 0, "longitude": 0, "date": "2026-06-21", "days": "many" })).contains("whole number"));
        assert!(e(json!({ "lat": 0, "longitude": 0, "date": "2026-06-21" })).contains("unknown field `lat`"));
        assert!(e(json!({})).contains("Enter the latitude"));
    }
}
