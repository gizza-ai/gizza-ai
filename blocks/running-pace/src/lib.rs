//! gizza-ai/running-pace: pace, time or distance of a run from the other two.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_running_pace_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    distance: String,
    #[serde(default, deserialize_with = "text")]
    time: String,
    #[serde(default, deserialize_with = "text")]
    pace: String,
    #[serde(default, deserialize_with = "text")]
    splits: String,
}

/// Agents send 10 as well as "10 km"; core then asks for the unit.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde_json::Value;
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        _ => Err(serde::de::Error::custom("distance, time, pace and splits must be text, for example \"10 km\"")),
    }
}

#[derive(Serialize)]
struct Row {
    distance: String,
    time: String,
    seconds: f64,
}

#[derive(Serialize)]
struct Resp {
    solved_for: &'static str,
    pace_per_km: String,
    pace_per_mile: String,
    pace_per_400m: String,
    pace_seconds_per_km: f64,
    pace_seconds_per_mile: f64,
    speed_kmh: f64,
    speed_mph: f64,
    speed_mps: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    time_seconds: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    distance: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    distance_km: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    distance_miles: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    split_every: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    split_time: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    splits: Vec<Row>,
    same_pace_times: Vec<Row>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn rows(rows: Vec<core::Row>) -> Vec<Row> {
    rows.into_iter().map(|r| Row { distance: r.distance, time: r.time, seconds: r.seconds }).collect()
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::calculate(&a.distance, &a.time, &a.pace, &a.splits).map_err(SkillError::InvalidArgs)?;
    let (time, time_seconds) = r.time.unzip();
    let (distance, km, miles) = match r.distance {
        Some(d) => (Some(d.text), Some(d.km), Some(d.miles)),
        None => (None, None, None),
    };
    let (split_every, split_time, splits) = match r.splits {
        Some(s) => (Some(s.every), Some(s.each), rows(s.rows)),
        None => (None, None, Vec::new()),
    };
    Ok(Resp {
        solved_for: r.solved_for,
        pace_per_km: r.pace_per_km,
        pace_per_mile: r.pace_per_mile,
        pace_per_400m: r.pace_per_400m,
        pace_seconds_per_km: r.seconds_per_km,
        pace_seconds_per_mile: r.seconds_per_mile,
        speed_kmh: r.kmh,
        speed_mph: r.mph,
        speed_mps: r.mps,
        time,
        time_seconds,
        distance,
        distance_km: km,
        distance_miles: miles,
        split_every,
        split_time,
        splits,
        same_pace_times: rows(r.races),
        notes: r.notes,
    })
}

const DISTANCE: &str = "The distance, with its unit: \"10 km\", \"5k\", \"800 m\", \"3.1 mi\", \"440 yd\", \"26 miles 385 yards\", or \"marathon\" (42.195 km) or \"half marathon\" (21.0975 km). Leave it out to calculate it from time and pace. A number without a unit is an error, and so is a capital M (\"10M\"), which could be miles or metres; m means metres and mi miles. 26.2 mi, 13.1 mi, 42 km and 21 km are used exactly as entered, with a note that the race is a little longer. A comma can be a decimal or a thousands comma: \"42,195 km\" is 42.195 km and \"1,500 m\" is 1500 m, each with a note; if both are possible, as in \"3,100 miles\", it is an error. Fractions such as 1/2 mile are not accepted. From 50 m to 5000 km, at most 100 characters.";
const TIME: &str = "The time, as hours:minutes:seconds (\"1:45:00\"), minutes:seconds (\"25:30\", \"1:40.91\") or with units (\"1h 45min\", \"90 min\", \"9.58 s\"). Leave it out to calculate it from distance and pace. Best write all three parts. With only two, minutes:seconds is used, unless that is faster than 100 km/h: \"3:45\" for a marathon is 3 h 45 min, with a note. Between 45 and 100 km/h it is an error. Without a distance, \"3:45\" is an error (write 0:03:45 or 3:45:00), and from 10:00 on it is minutes:seconds. A number without a unit is an error. \"1.5 h\" is 1:30:00, but \"1.30 h\" is an error because it could be 1:30 or 1:18. Above 0, at most 2000 hours and 100 characters.";
const PACE: &str = "The pace, as a time per distance (\"5:00/km\", \"8:03 min/mile\", \"1:30/400m\") or as a speed (\"12 km/h\", \"7.5 mph\", \"3.5 m/s\"). Leave it out to calculate it from distance and time. Give only the pace to convert between min/km, min/mile, km/h and mph. A pace without a unit is an error, because it could be per km or per mile, and so is \"/m\" without a number. \"5.5 min/km\" is 5:30, with a note, but \"5.30 min/km\" is an error because it could be 5:30 or 5:18. Ranges are not accepted. The speed must be from 0.5 to 100 km/h, also when it is calculated; a note says so if it is above 45 km/h, faster than any runner. At most 100 characters.";
const SPLITS: &str = "How often to list the elapsed time, at an even pace. auto (default): every 400 m below 3 km, otherwise every km, or every mile if the distance (or, for a named race or without a distance, the pace) is in miles or yards; for over 100 splits every 5, 10 or 50. none: no splits. At most 500 splits; more is an error. The last split is the full distance and can be shorter.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("distance").describe(DISTANCE))
        .param(Param::string("time").describe(TIME))
        .param(Param::string("pace").describe(PACE))
        .param(Param::enumv("splits", core::SPLITS).default("auto").describe(SPLITS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct RunningPace;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/running-pace",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Running pace, time or distance with even splits, and min/km to min/mile",
    skill(
        description = "Calculate the pace, finish time or distance of a run from the other two, with even splits, or convert a pace or speed. Give two of distance, time and pace, or only a pace to convert it between min/km, min/mile, km/h, mph and m/s. All three are accepted if they agree to 0.2%, and are an error otherwise. Returns solved_for (pace, time, distance or conversion), pace_per_km and pace_per_mile (m:ss), pace_per_400m, pace_seconds_per_km and pace_seconds_per_mile (to 0.01 s), speed_kmh, speed_mph, speed_mps, time (m:ss or h:mm:ss), time_seconds, distance, distance_km, distance_miles, split_every, split_time (for one full split), splits (distance and elapsed time), same_pace_times (1 km, 1 mile, 5K, 10K, half marathon and marathon) and notes. Read the notes if there are any: they say how unclear input was read. Paces are shown in whole seconds, and times too, except that the time and splits have up to 2 decimals if they are under 10 minutes or decimals were entered; all calculations use the exact values. same_pace_times assume the same pace throughout. They are not race predictions: nobody holds a 5K pace for a marathon, and hills, heat and fatigue are not considered.",
        parameters = schema_json()
    ),
)]
impl RunningPace {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "running-pace", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored = json!({
            "type": "object",
            "properties": {
                "distance": { "type": "string", "description": DISTANCE },
                "time": { "type": "string", "description": TIME },
                "pace": { "type": "string", "description": PACE },
                "splits": {
                    "type": "string",
                    "enum": ["auto", "none", "200m", "400m", "800m", "1km", "5km", "10km", "1mi", "5mi"],
                    "default": "auto",
                    "description": SPLITS
                }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "running-pace", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    // 50 min for 10 km is 5 min per km and 12 km/h; 5 × 1.609344 = 8.04672 min per mile.
    #[test]
    fn response_shape() {
        let mut r = call(json!({ "distance": "10 km", "time": "50:00", "splits": "5km" })).unwrap();
        let races = r["same_pace_times"].take();
        assert_eq!(races[2], json!({ "distance": "5K", "time": "25:00", "seconds": 1500.0 }));
        assert_eq!(
            r,
            json!({
                "solved_for": "pace", "pace_per_km": "5:00", "pace_per_mile": "8:03", "pace_per_400m": "2:00",
                "pace_seconds_per_km": 300.0, "pace_seconds_per_mile": 482.8,
                "speed_kmh": 12.0, "speed_mph": 7.46, "speed_mps": 3.33,
                "time": "50:00", "time_seconds": 3000.0,
                "distance": "10 km", "distance_km": 10.0, "distance_miles": 6.2137,
                "split_every": "5 km", "split_time": "25:00",
                "splits": [
                    { "distance": "5 km", "time": "25:00", "seconds": 1500.0 },
                    { "distance": "10 km", "time": "50:00", "seconds": 3000.0 }
                ],
                "same_pace_times": null
            })
        );
        let r = call(json!({ "pace": "5:00/km" })).unwrap();
        assert_eq!((&r["solved_for"], &r["pace_per_mile"]), (&json!("conversion"), &json!("8:03")));
        assert!(r.get("time").is_none() && r.get("splits").is_none() && r.get("notes").is_none());
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        for (text, km) in [
            ("10 km", 10.0), ("5k", 5.0), ("800 m", 0.8), ("3.1 mi", 4.989), ("440 yd", 0.4023), ("26 miles 385 yards", 42.195),
            ("marathon", 42.195), ("half marathon", 21.0975), ("42,195 km", 42.195), ("1,500 m", 1.5),
        ] {
            assert!(DISTANCE.contains(text), "{text}");
            assert_eq!(call(json!({ "distance": text, "pace": "5:00/km" })).unwrap()["distance_km"], km, "{text}");
        }
        for text in ["10M", "3,100 miles", "1/2 mile"] {
            assert!(DISTANCE.contains(text) && call(json!({ "distance": text, "pace": "5:00/km" })).is_err(), "{text}");
        }
        for (text, distance, seconds) in [
            ("1:45:00", "20 km", 6300.0), ("25:30", "5 km", 1530.0), ("1:40.91", "800 m", 100.91), ("1h 45min", "20 km", 6300.0),
            ("90 min", "20 km", 5400.0), ("9.58 s", "100 m", 9.58), ("3:45", "marathon", 13500.0), ("1.5 h", "20 km", 5400.0),
        ] {
            assert!(TIME.contains(text), "{text}");
            assert_eq!(call(json!({ "distance": distance, "time": text })).unwrap()["time_seconds"], seconds, "{text}");
        }
        assert!(call(json!({ "time": "3:45", "pace": "5:00/km" })).is_err());
        assert!(call(json!({ "time": "9:59", "pace": "5:00/km" })).is_err());
        assert_eq!(call(json!({ "time": "10:00", "pace": "5:00/km" })).unwrap()["distance_km"], 2.0);
        assert!(call(json!({ "time": "1.30 h", "distance": "20 km" })).is_err());
        for (text, seconds) in [
            ("5:00/km", 300.0), ("8:03 min/mile", 300.12), ("1:30/400m", 225.0), ("12 km/h", 300.0), ("7.5 mph", 298.26), ("3.5 m/s", 285.71), ("5.5 min/km", 330.0),
        ] {
            assert!(PACE.contains(text), "{text}");
            assert_eq!(call(json!({ "pace": text })).unwrap()["pace_seconds_per_km"], seconds, "{text}");
        }
        for text in ["5.30 min/km", "5:00", "5:00/m", "5:00-5:30/km", "0.4 km/h", "101 km/h"] {
            assert!(call(json!({ "pace": text })).is_err(), "{text}");
        }
        assert!(SPLITS.contains(&format!("At most {} splits", core::MAX_SPLITS)));
        for limits in [DISTANCE, TIME, PACE] {
            assert!(limits.contains(&format!("{} characters", core::MAX_CHARS)));
        }
    }

    #[test]
    fn wrong_types_and_names() {
        assert!(call(json!({ "distance": 10, "time": "50:00" })).unwrap_err().contains("Write 10 km or 10 mi"));
        assert_eq!(call(json!({ "distance": "10 km", "time": "50:00", "pace": null, "splits": "" })).unwrap()["pace_per_km"], "5:00");
        assert!(call(json!({ "distance": ["10 km"] })).unwrap_err().contains("must be text"));
        assert!(call(json!({ "distance": "10 km", "duration": "50:00" })).unwrap_err().contains("unknown field `duration`"));
        assert!(call(json!({ "distance": "10 km", "time": "50:00", "splits": "2km" })).unwrap_err().contains("splits must be one of"));
        assert!(call(json!({})).unwrap_err().contains("Enter two of"));
    }
}
