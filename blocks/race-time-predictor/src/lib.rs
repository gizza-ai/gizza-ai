//! gizza-ai/race-time-predictor: race times at other distances from one race. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_race_time_predictor_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    distance: String,
    #[serde(deserialize_with = "text")]
    time: String,
    #[serde(default, deserialize_with = "text")]
    target: String,
    #[serde(default, deserialize_with = "text")]
    exponent: String,
}

/// Agents send 50 as well as "50:00"; core then says how it was read or what is missing.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde_json::Value;
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        _ => Err(serde::de::Error::custom("distance, time and target must be text, such as \"10 km\" and \"50:00\", and exponent a number")),
    }
}

#[derive(Serialize)]
struct Method {
    time: String,
    seconds: u64,
    pace_per_km: String,
    pace_per_mile: String,
}

#[derive(Serialize)]
struct Range {
    fastest: String,
    slowest: String,
    fastest_seconds: u64,
    slowest_seconds: u64,
}

#[derive(Serialize)]
struct Prediction {
    distance: String,
    distance_km: f64,
    riegel: Method,
    daniels_gilbert: Method,
    likely_range: Range,
}

#[derive(Serialize)]
struct Race {
    distance: String,
    distance_km: f64,
    time: String,
    seconds: f64,
    time_read_as: String,
    pace_per_km: String,
    pace_per_mile: String,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    race: Race,
    vdot: f64,
    exponent: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<Prediction>,
    predictions: Vec<Prediction>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

/// Kilometres to 0.1 m.
fn km(metres: f64) -> f64 {
    (metres * 10.0).round() / 10_000.0
}

fn prediction(p: core::Prediction) -> Prediction {
    let method = |r: core::Run| Method { time: r.time, seconds: r.seconds, pace_per_km: r.per_km, pace_per_mile: r.per_mile };
    Prediction {
        distance: p.distance,
        distance_km: km(p.metres),
        riegel: method(p.riegel),
        daniels_gilbert: method(p.daniels),
        likely_range: Range { fastest: p.fastest.time, slowest: p.slowest.time, fastest_seconds: p.fastest.seconds, slowest_seconds: p.slowest.seconds },
    }
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::exponent(&a.exponent).and_then(|k| core::predict(&a.distance, &a.time, &a.target, k)).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        summary: r.summary,
        race: Race { distance: r.distance, distance_km: km(r.metres), time: r.time, seconds: r.seconds, time_read_as: r.time_read_as, pace_per_km: r.per_km, pace_per_mile: r.per_mile },
        vdot: r.vdot,
        exponent: r.exponent,
        target: r.target.map(prediction),
        predictions: r.predictions.into_iter().map(prediction).collect(),
        notes: r.notes,
    })
}

const DISTANCE: &str = "Distance of the race you have run, with its unit: \"10 km\", \"5K\", \"1500 m\", \"10 mi\", \"1 mile\", \"half marathon\" (or half, HM; 21.0975 km) or \"marathon\" (42.195 km). From 800 m to 100 km, one distance, at most 60 characters. \"10\" alone is an error (km or miles?), and so is a capital M (\"10M\": miles or metres?); a small m is metres. Race distances in rounded form are read as the race, with a note: 13.1 mi, 21.1 km and 21 km as half marathon, 26.2 mi, 42.2 km and 42 km as marathon, 3.1 mi as 5K, 6.2 mi as 10K, and so on; for exactly 21 km write \"21000 m\". Also without a unit, 13.1, 21.1, 26.2 and 42.2 are the half marathon and marathon, and a number from 800 to 100000 is metres, with a note. \"1,500 m\" is 1500 m and \"42,195 km\" is 42.195 km.";
const TIME: &str = "Finish time of that race, not the pace: \"50:00\", \"1:50:19\", \"4:45.2\", \"1h 50min 19s\" or \"50 min\". At most 60 characters. Two parts are minutes:seconds if that is possible for the distance, otherwise hours:minutes, with a note: \"3:45\" is 3 min 45 s for a mile and 3 h 45 min for a marathon. \"45.30\" is read as 45:30 and \"1.50.19\" as 1:50:19, and \"50\" as 50 minutes (or hours, for \"4\" and a marathon), each with a note. Errors: \"45.5\" and numbers of three or more digits without a unit, \"45.30 min\" (45:30 or 45:18?), anything slower than 3 km/h, and anything faster than VDOT 90, which is above all world records. Use a recent race run at full effort on a flat course.";
const TARGET: &str = "One more distance to predict, such as \"12.5 km\", \"20 mi\" or \"50 km\", in the same forms and with the same limits as distance (800 m to 100 km). It must differ from distance. Leave it empty (default) for the usual distances only: 1500 m, 1 mile, 3K, 5K, 10K, 15K, 10 miles, half marathon and marathon. These are in the result anyway, without the distance of your race.";
const EXPONENT: &str = "Exponent of the Riegel formula, T2 = T1 x (D2/D1)^exponent, from 1 (the same pace at every distance) to 1.25. Default 1.06, Riegel's value. Higher means that you slow down more over longer distances. It changes the Riegel times and the range, not the Daniels-Gilbert times.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("distance").required().describe(DISTANCE))
        .param(Param::string("time").required().describe(TIME))
        .param(Param::string("target").default("").describe(TARGET))
        .param(Param::number("exponent").min(core::MIN_EXPONENT).max(core::MAX_EXPONENT).default(core::EXPONENT).describe(EXPONENT))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct RaceTimePredictor;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/race-time-predictor",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Race times at other distances from one race, with the Riegel formula and the Daniels-Gilbert equations (VDOT)",
    skill(
        description = "Predict running times at other distances, 1500 m to marathon or any distance from 800 m to 100 km, from one race result. Uses two methods: the Riegel formula (1981) and the equations of Daniels and Gilbert (1979), which give the VDOT. Returns summary, race (distance, time, time_read_as, pace), vdot, exponent, target (only if you gave one), predictions (for each distance: riegel and daniels_gilbert, each with time, seconds, pace_per_km and pace_per_mile, and likely_range with fastest and slowest) and notes. Read the notes: they say how unclear input was read and where the methods are weak. The distance of the race itself is not in predictions. Times are in whole seconds. likely_range goes from the faster method to the slower one and is widened with the distance ratio; the width was fitted so that about 8 of 10 recreational runners in a published survey (2,164 runners, 5K to marathon) are inside it, and it is untested for other distances. Report the range, not only one time, above all for a marathon predicted from a shorter race: there both methods are too optimistic for most runners (the typical runner was 4 to 8% slower). Riegel's formula was fitted to times from about 3.5 to 230 minutes, and times here can differ by some seconds from printed VDOT tables. Not considered: age, hills, heat, training.",
        parameters = schema_json()
    ),
)]
impl RaceTimePredictor {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "race-time-predictor", run) {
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
                "target": { "type": "string", "default": "", "description": TARGET },
                "exponent": { "type": "number", "minimum": 1, "maximum": 1.25, "default": 1.06, "description": EXPONENT }
            },
            "required": ["distance", "time"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "race-time-predictor", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    #[test]
    fn response() {
        let r = call(json!({ "distance": "10K", "time": "50:00", "target": null, "exponent": null })).unwrap();
        assert_eq!((&r["vdot"], &r["exponent"], &r["race"]["pace_per_km"], r.get("target")), (&json!(40.01), &json!(1.06), &json!("5:00"), None));
        let half = r["predictions"].as_array().unwrap().iter().find(|p| p["distance"] == "Half marathon").unwrap();
        assert_eq!((&half["distance_km"], &half["riegel"]["time"], &half["riegel"]["seconds"], &half["daniels_gilbert"]["time"]), (&json!(21.0975), &json!("1:50:19"), &json!(6619), &json!("1:50:52")));
        assert_eq!(half["likely_range"], json!({ "fastest": "1:44:48", "slowest": "2:01:23", "fastest_seconds": 6288, "slowest_seconds": 7283 }));
        let r = call(json!({ "distance": "5K", "time": 20, "target": "marathon", "exponent": 1.08 })).unwrap();
        assert_eq!((&r["target"]["distance"], &r["race"]["time_read_as"]), (&json!("Marathon"), &json!("20 min")));
        // 1200 s × 8.439^1.08
        assert_eq!(r["target"]["riegel"]["seconds"], json!(12_011));
    }

    /// The forms and limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MIN_M, core::MAX_M, core::MAX_CHARS, core::MIN_KMH, core::MAX_VDOT), (800.0, 100_000.0, 60, 3.0, 90.0));
        for d in ["10 km", "5K", "10 mi", "half marathon", "half", "HM", "marathon", "13.1 mi", "21.1 km", "21 km", "21000 m", "13.1", "21.1", "42.2", "26.2", "42 km"] {
            assert!(call(json!({ "distance": d, "time": "3:20:00" })).is_ok() || call(json!({ "distance": d, "time": "40:00" })).is_ok(), "{d}");
        }
        for (d, t) in [("half", "1:50:19"), ("mile", "4:45.2"), ("10K", "50 min"), ("half", "1h 50min 19s"), ("10K", "45.30"), ("half", "1.50.19"), ("marathon", "4")] {
            assert!(call(json!({ "distance": d, "time": t })).is_ok(), "{t}");
        }
        for t in ["12.5 km", "20 mi", "50 km", "800 m", "100 km"] {
            assert!(call(json!({ "distance": "10K", "time": "50:00", "target": t })).is_ok(), "{t}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({ "distance": "10K" }), "missing field `time`"),
            (json!({ "distance": 10, "time": "50:00" }), "Write 10 km or 10 mi"),
            (json!({ "distance": "10K", "time": "50:00", "exponent": 1.3 }), "from 1 to 1.25"),
            (json!({ "distance": "10K", "time": ["50:00"] }), "must be text"),
            (json!({ "distance": "10K", "time": "50:00", "age": 40 }), "unknown field `age`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
