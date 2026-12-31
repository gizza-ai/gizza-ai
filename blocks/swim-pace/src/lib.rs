//! gizza-ai/swim-pace: swim pace, time or distance from the other two, splits, and
//! critical swim speed. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_swim_pace_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    pace: String,
    #[serde(default, deserialize_with = "text")]
    distance: String,
    #[serde(default, deserialize_with = "text")]
    time: String,
    #[serde(default, deserialize_with = "text")]
    pool: String,
    #[serde(default, deserialize_with = "text")]
    splits: String,
    #[serde(default, deserialize_with = "text")]
    time_400: String,
    #[serde(default, deserialize_with = "text")]
    time_200: String,
}

/// Agents send 400 as well as "400 m"; core then asks for the unit.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde_json::Value;
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        _ => Err(serde::de::Error::custom("every value must be text, for example \"400 m\" or \"6:40\"")),
    }
}

#[derive(Serialize)]
struct Row {
    distance: String,
    time: String,
    seconds: f64,
}

#[derive(Serialize)]
struct Rates {
    pace_per_100m: String,
    pace_per_100yd: String,
    pace_seconds_per_100m: f64,
    pace_seconds_per_100yd: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    time_per_length: Option<String>,
    speed_mps: f64,
    speed_kmh: f64,
    speed_mph: f64,
}

#[derive(Serialize)]
struct Css {
    trial_unit: &'static str,
    #[serde(flatten)]
    rates: Rates,
    pace_400_per_100: String,
    pace_200_per_100: String,
}

#[derive(Serialize)]
struct Resp {
    solved_for: &'static str,
    #[serde(flatten)]
    rates: Rates,
    #[serde(skip_serializing_if = "Option::is_none")]
    time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    time_seconds: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    distance_m: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    distance_yd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pool: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lengths: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    css: Option<Css>,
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

fn rates(r: core::Rates) -> Rates {
    Rates {
        pace_per_100m: r.per_100m,
        pace_per_100yd: r.per_100yd,
        pace_seconds_per_100m: r.seconds_per_100m,
        pace_seconds_per_100yd: r.seconds_per_100yd,
        time_per_length: r.per_length,
        speed_mps: r.mps,
        speed_kmh: r.kmh,
        speed_mph: r.mph,
    }
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::calculate(&core::Input {
        pace: &a.pace,
        distance: &a.distance,
        time: &a.time,
        pool: &a.pool,
        splits: &a.splits,
        time_400: &a.time_400,
        time_200: &a.time_200,
    })
    .map_err(SkillError::InvalidArgs)?;
    let (time, time_seconds) = r.time.unzip();
    let (split_every, split_time, splits) = match r.splits {
        Some(s) => (Some(s.every), Some(s.each), rows(s.rows)),
        None => (None, None, Vec::new()),
    };
    Ok(Resp {
        solved_for: r.solved_for,
        rates: rates(r.rates),
        time,
        time_seconds,
        distance_m: r.distance.as_ref().map(|d| d.metres),
        distance_yd: r.distance.as_ref().map(|d| d.yards),
        pool: r.pool,
        lengths: r.distance.and_then(|d| d.lengths),
        css: r.css.map(|c| Css { trial_unit: c.unit, rates: rates(c.rates), pace_400_per_100: c.pace_400, pace_200_per_100: c.pace_200 }),
        split_every,
        split_time,
        splits,
        same_pace_times: rows(r.same_pace),
        notes: r.notes,
    })
}

const PACE: &str = "The pace, as a time per distance (\"1:40/100m\", \"1:30 per 100 yd\", \"0:25/length\" with a pool) or as a speed (\"1.2 m/s\", \"3.5 km/h\", \"2 mph\"). Leave it out to calculate it from distance and time. Give only the pace to convert between per 100 m, per 100 yd and speed. \"1:40\" without a unit is per 100 of the unit of the pool or the distance, with a note, and an error if there is neither or they differ. Write 1 min 5 s as \"1:05\", not 1.05: \"1.05 min\" is an error because it could be 1:05 or 1:03. Ranges are not accepted. The speed must be from 0.1 to 4 m/s, also when it is calculated; a note says so if it is faster than the best sprinters (about 2.6 m/s). At most 100 characters.";
const DISTANCE: &str = "The distance of one swim, with its unit: \"400 m\", \"1650 yd\", \"3.8 km\", \"2.4 mi\", or \"64 lengths\" if pool is given. Leave it out to calculate it from time and pace. A number without a unit is in the unit of the pool, with a note, and an error without a pool. \"mile\" without a number is an error: write \"1650 yd\" (the mile in a yard pool), \"1500 m\" (the metric mile) or \"1 mi\" (1760 yd). \"laps\" is an error, because a lap can be one length or two. m means metres and mi miles; \"400M\" is read as metres, but below 50 a capital M is an error. \"1,500 m\" is 1500 m, with a note. Sets such as \"10 x 100 m\" are not accepted. From 10 m to 200 km, at most 100 characters.";
const TIME: &str = "The time, as minutes:seconds (\"6:40\", \"1:05.3\"), hours:minutes:seconds (\"1:05:00\") or with units (\"58.5 s\", \"25 min\", \"1h 5min\"). Leave it out to calculate it from distance and pace. \"1:05\" is 1 min 5 s, unless that is faster than 4 m/s and 1 h 5 min is possible, as for 3.8 km: then it is 1 h 5 min, with a note. Without a distance, a two-part time below 10:00 is an error (write 0:01:05 or 1:05:00). A number without a unit is an error, and so are \"1.05\" and \"1.05.32\". Above 0, at most 240 hours and 100 characters.";
const POOL: &str = "The pool: 25yd, 25m, 50m or none (default). With a pool the result also has the time per length and the number of lengths, a note if the distance is not a whole number of lengths, and splits in the unit of the pool. It also sets the unit of the 400 and 200 trials: yards for 25yd, otherwise metres. It does not change the pace: metres and yards are converted by distance only, without a correction for more or fewer turns.";
const SPLITS: &str = "How often to list the elapsed time, at an even pace, in the unit of the pool or else of the distance. auto (default): up to 200 m or yd every length (every 50 without a pool), otherwise every 100, or every 500, 1000 or 5000 if that is over 50 splits. length: every length, only with a pool. 50, 100, 200, 400, 500, 1000: every so many metres or yards. none: no splits. At most 500 splits; more is an error. The last split is the full distance and can be shorter. Needs a distance or a time.";
const TIME_400: &str = "For critical swim speed (CSS): the time of an all-out 400 m, or 400 yd if pool is 25yd, such as \"6:40\". Needs time_200 too. It should be more than twice the 200 time; otherwise the result has a warning that the trials do not fit, and a time at or below the 200 time is an error. A note also says so if it is more than 2.5 times the 200 time. Always minutes:seconds, never hours:minutes. At most 100 characters.";
const TIME_200: &str = "For critical swim speed (CSS): the time of an all-out 200 m, or 200 yd if pool is 25yd, such as \"3:10\", swum after a full recovery from the 400. Needs time_400 too. At most 100 characters.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("pace").describe(PACE))
        .param(Param::string("distance").describe(DISTANCE))
        .param(Param::string("time").describe(TIME))
        .param(Param::enumv("pool", core::POOLS).default("none").describe(POOL))
        .param(Param::enumv("splits", core::SPLITS).default("auto").describe(SPLITS))
        .param(Param::string("time_400").describe(TIME_400))
        .param(Param::string("time_200").describe(TIME_200))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct SwimPace;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/swim-pace",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Swim pace per 100 m and 100 yd, finish time, splits and critical swim speed",
    skill(
        description = "Calculate swim pace per 100 m and per 100 yd, finish time or distance from the other two, with even splits per length or per 100, and critical swim speed (CSS) from a 400 and a 200 time trial. Give two of distance, time and pace, only a pace to convert it, or time_400 and time_200 for CSS: pace per 100 = (T400 - T200) / 2, speed = 200 / (T400 - T200). With the two trials and only a distance or only a time, the CSS pace is used. If distance, time and pace are all given they must agree to 1%. Returns solved_for (pace, time, distance, conversion or css), pace_per_100m and pace_per_100yd (m:ss, to 0.1 s), pace_seconds_per_100m and pace_seconds_per_100yd, time_per_length, speed_mps, speed_kmh, speed_mph, time, time_seconds, distance_m, distance_yd, pool, lengths, css (the same pace and speed fields, trial_unit, and the pace of each trial per 100), split_every, split_time, splits (distance and elapsed time), same_pace_times (common race distances) and notes. If solved_for is css, the pace fields are the CSS pace. Read the notes if there are any: they say how unclear input was read and if the trials do not fit. Times are shown to 0.1 s below 1 hour and in whole seconds above, or to 0.01 s if decimals were entered; all calculations use exact values with 1 yd = 0.9144 m. Metres and yards are converted by distance only: the same effort is usually faster in a shorter pool because of the extra turns, and that is not included. same_pace_times assume an even pace and are not race predictions. CSS is an estimate of threshold pace, not a medical or laboratory measurement.",
        parameters = schema_json()
    ),
)]
impl SwimPace {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "swim-pace", run) {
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
                "pace": { "type": "string", "description": PACE },
                "distance": { "type": "string", "description": DISTANCE },
                "time": { "type": "string", "description": TIME },
                "pool": { "type": "string", "enum": ["none", "25yd", "25m", "50m"], "default": "none", "description": POOL },
                "splits": {
                    "type": "string",
                    "enum": ["auto", "none", "length", "50", "100", "200", "400", "500", "1000"],
                    "default": "auto",
                    "description": SPLITS
                },
                "time_400": { "type": "string", "description": TIME_400 },
                "time_200": { "type": "string", "description": TIME_200 }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "swim-pace", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    // 400 s for 400 m is 100 s per 100 m and 1 m/s; 100 × 0.9144 = 91.44 s per 100 yd.
    // CSS: (400 - 190) / 2 = 105 s per 100 m; 105 × 0.9144 = 96.012; 200 / 210 = 0.952 m/s.
    #[test]
    fn response_shape() {
        let mut r = call(json!({ "distance": "400 m", "time": "6:40", "pool": "50m", "splits": "200", "time_400": "6:40", "time_200": "3:10" })).unwrap();
        let same = r["same_pace_times"].take();
        assert_eq!(same[4], json!({ "distance": "1500 m", "time": "25:00", "seconds": 1500.0 }));
        assert_eq!(
            r,
            json!({
                "solved_for": "pace", "pace_per_100m": "1:40", "pace_per_100yd": "1:31.4",
                "pace_seconds_per_100m": 100.0, "pace_seconds_per_100yd": 91.44, "time_per_length": "0:50",
                "speed_mps": 1.0, "speed_kmh": 3.6, "speed_mph": 2.24,
                "time": "6:40", "time_seconds": 400.0, "distance_m": 400.0, "distance_yd": 437.45,
                "pool": "50 m", "lengths": 8.0,
                "css": {
                    "trial_unit": "m", "pace_per_100m": "1:45", "pace_per_100yd": "1:36",
                    "pace_seconds_per_100m": 105.0, "pace_seconds_per_100yd": 96.01, "time_per_length": "0:52.5",
                    "speed_mps": 0.95, "speed_kmh": 3.43, "speed_mph": 2.13,
                    "pace_400_per_100": "1:40", "pace_200_per_100": "1:35"
                },
                "split_every": "200 m", "split_time": "3:20",
                "splits": [
                    { "distance": "200 m", "time": "3:20", "seconds": 200.0 },
                    { "distance": "400 m", "time": "6:40", "seconds": 400.0 }
                ],
                "same_pace_times": null
            })
        );
        let r = call(json!({ "time_400": "6:40", "time_200": "3:10", "pool": "25m" })).unwrap();
        assert_eq!((&r["solved_for"], &r["pace_per_100m"]), (&json!("css"), &json!("1:45")));
        assert!(r.get("time").is_none() && r.get("splits").is_none() && r.get("notes").is_none());
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        for (text, metres) in [("400 m", 400.0), ("1650 yd", 1508.76), ("3.8 km", 3800.0), ("2.4 mi", 3862.43), ("64 lengths", 1600.0), ("1 mi", 1609.34), ("400M", 400.0), ("1,500 m", 1500.0)] {
            assert!(DISTANCE.contains(text), "{text}");
            assert_eq!(call(json!({ "distance": text, "pace": "1:40/100m", "pool": "25m" })).unwrap()["distance_m"], metres, "{text}");
        }
        for text in ["mile", "64 laps", "49M", "10 x 100 m", "9 m", "201 km"] {
            assert!(call(json!({ "distance": text, "pace": "1:40/100m", "pool": "25m" })).is_err(), "{text}");
        }
        for (text, distance, seconds) in [
            ("6:40", "400 m", 400.0), ("1:05.3", "100 m", 65.3), ("1:05:00", "3.8 km", 3900.0), ("58.5 s", "100 m", 58.5),
            ("25 min", "1500 m", 1500.0), ("1h 5min", "3.8 km", 3900.0), ("1:05", "3.8 km", 3900.0), ("1:05", "100 m", 65.0),
        ] {
            assert!(TIME.contains(text), "{text}");
            assert_eq!(call(json!({ "distance": distance, "time": text })).unwrap()["time_seconds"], seconds, "{text}");
        }
        for text in ["1.05", "1.05.32", "65"] {
            assert!(call(json!({ "distance": "100 m", "time": text })).is_err(), "{text}");
        }
        assert!(call(json!({ "time": "9:59", "pace": "1:40/100m" })).is_err());
        assert_eq!(call(json!({ "time": "10:00", "pace": "1:40/100m" })).unwrap()["distance_m"], 600.0);
        // 90 / 0.9144, 100 × 1000 / 3500 × 3.6 and 100 / 0.89408.
        for (text, seconds) in [("1:40/100m", 100.0), ("1:30 per 100 yd", 98.43), ("0:25/length", 100.0), ("1.2 m/s", 83.33), ("3.5 km/h", 102.86), ("2 mph", 111.85), ("1:40", 100.0)] {
            assert!(PACE.contains(text), "{text}");
            assert_eq!(call(json!({ "pace": text, "pool": "25m" })).unwrap()["pace_seconds_per_100m"], seconds, "{text}");
        }
        for text in ["1.05 min/100m", "1:40-1:45/100m", "0.09 m/s", "4.01 m/s"] {
            assert!(call(json!({ "pace": text })).is_err(), "{text}");
        }
        assert!(SPLITS.contains(&format!("At most {} splits", core::MAX_SPLITS)));
        for limits in [DISTANCE, TIME, PACE, TIME_400, TIME_200] {
            assert!(limits.contains(&format!("{} characters", core::MAX_CHARS)));
        }
    }

    #[test]
    fn wrong_types_and_names() {
        assert!(call(json!({ "distance": 400, "time": "6:40" })).unwrap_err().contains("Write 400 m or 400 yd"));
        assert_eq!(call(json!({ "distance": 400, "time": "6:40", "pool": "25m", "pace": null, "splits": 100 })).unwrap()["pace_per_100m"], "1:40");
        assert!(call(json!({ "distance": ["400 m"] })).unwrap_err().contains("must be text"));
        assert!(call(json!({ "distance": "400 m", "duration": "6:40" })).unwrap_err().contains("unknown field `duration`"));
        assert!(call(json!({ "distance": "400 m", "time": "6:40", "splits": "30" })).unwrap_err().contains("splits must be one of"));
        assert!(call(json!({ "distance": "400 m", "time": "6:40", "pool": "33m" })).unwrap_err().contains("pool must be one of"));
        assert!(call(json!({})).unwrap_err().contains("Enter two of"));
    }
}
