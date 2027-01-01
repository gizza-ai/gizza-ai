//! gizza-ai/vo2max-calc: VO2 max from a field test, with a percentile for age and sex.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_vo2max_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    test: String,
    #[serde(default, deserialize_with = "text")]
    distance: String,
    #[serde(default, deserialize_with = "text")]
    time: String,
    #[serde(default, deserialize_with = "text")]
    age: String,
    #[serde(default, deserialize_with = "text")]
    sex: String,
    #[serde(default, deserialize_with = "text")]
    weight: String,
    #[serde(default, deserialize_with = "text")]
    heart_rate: String,
}

/// Agents send 2400 as well as "2400 m"; core then asks for what is missing.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text or a number, such as \"2400 m\" or 45")),
    }
}

#[derive(Serialize)]
struct Percentile {
    text: String,
    from: Option<u8>,
    to: Option<u8>,
    group: String,
    with_typical_error: String,
    table: &'static str,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    vo2max: f64,
    unit: &'static str,
    test: &'static str,
    typical_error: f64,
    likely_range: [f64; 2],
    mets: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    percentile: Option<Percentile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    no_percentile: Option<String>,
    read_as: String,
    formula: &'static str,
    calculation: String,
    source: &'static str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::calculate(&core::Input { test: &a.test, distance: &a.distance, time: &a.time, age: &a.age, sex: &a.sex, weight: &a.weight, heart_rate: &a.heart_rate }).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        summary: r.summary,
        vo2max: r.vo2max,
        unit: "ml/kg/min",
        test: r.test.key(),
        typical_error: core::TYPICAL_ERROR,
        likely_range: r.likely,
        mets: r.mets,
        percentile: r.percentile.map(|p| Percentile { text: p.text, from: p.from, to: p.to, group: p.group, with_typical_error: p.with_error, table: core::TABLE_SOURCE }),
        no_percentile: r.no_percentile,
        read_as: r.read_as,
        formula: r.test.formula(),
        calculation: r.calculation,
        source: r.test.source(),
        notes: r.notes,
    })
}

const TEST: &str = "Which test was done. cooper (default): the distance run in 12 minutes; needs distance; its study had only men aged 17 to 52. run_1_5_mile: the time for a 1.5-mile (2.4 km) run; needs time; too high if much of it was walked, with a note above 18 minutes. rockport: the time for a one-mile (1.609 km) walk as fast as possible, without jogging; needs time, heart_rate, weight, age and sex; results outside 10 to 75 are an error. Other distances, such as a 5 km race, are not supported.";
const DISTANCE: &str = "Only for cooper: the distance covered in 12 minutes, from 1000 to 4800 m, with its unit: \"2400 m\", \"2.4 km\", \"1.5 miles\" or \"2600 yards\". A number from 1000 to 4800 without a unit is read as meters, with a note; smaller ones such as 1.5 are an error, because they could be km or miles. \"2,400 m\" is read as 2400 m, with a note. Not in laps. The other two tests have a fixed length: leave it empty there, a different distance is an error. At most 100 characters, as in every parameter.";
const TIME: &str = "For run_1_5_mile (from 6:00 to 30:00) and rockport (from 8:00 to 30:00): minutes and seconds with a colon, such as \"12:30\", or \"12 min 30 s\" or \"750 s\". \"12.30\" is an error, because it could be 12:30 or 12.3 minutes (12:18); so is \"1230\", which could be 12:30 or 1230 seconds. \"12.5\" is read as 12:30 and \"12\" as 12:00, with a note. Leave it empty for cooper, which is always 12 minutes.";
const AGE: &str = "Age in whole years, from 10 to 100. Required for rockport, whose formula was made with ages 30 to 69 (a note says if it is outside; in college students it gave 16 to 23% too much). For the other two tests it is only used for the percentile, which exists for ages 20 to 89.";
const SEX: &str = "male or female. Required for rockport, whose formula adds 6.315 for men. For the other two tests it is only used for the percentile. unspecified (default) gives no percentile.";
const WEIGHT: &str = "Only for rockport: body weight from 30 to 250 kg, always with its unit, such as \"70 kg\" or \"155 lb\". A number without a unit is an error. Kilograms are converted to the pounds that the formula needs. Not in stone.";
const HEART_RATE: &str = "Only for rockport: heart rate in beats per minute right at the end of the walk, from 60 to 220. Not the resting or average heart rate. If the beats were counted for 15 seconds, multiply by 4. Below 100 there is a note, because it is low for a fast walk. A resting heart rate, or medicine that slows the heart, such as beta blockers, makes the result too high.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::enumv("test", core::Test::KEYS).default("cooper").describe(TEST))
        .param(Param::string("distance").describe(DISTANCE))
        .param(Param::string("time").describe(TIME))
        .param(Param::integer("age").min(core::AGE.min).max(core::AGE.max).describe(AGE))
        .param(Param::enumv("sex", core::Sex::KEYS).default("unspecified").describe(SEX))
        .param(Param::string("weight").describe(WEIGHT))
        .param(Param::integer("heart_rate").min(core::HEART_RATE.min).max(core::HEART_RATE.max).describe(HEART_RATE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Vo2maxCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/vo2max-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Estimate VO2 max from a Cooper 12-minute run, a 1.5-mile run or a Rockport walk, with a fitness percentile",
    skill(
        description = "Estimate VO2 max (aerobic fitness, in ml/kg/min) from the result of a field test: the Cooper 12-minute run (distance), a 1.5-mile run (time) or the Rockport one-mile walk (time, heart rate at the end, weight, age and sex). With age (20 to 89) and sex it also gives the fitness percentile. Returns summary, vo2max, typical_error (about 5 ml/kg/min for each test) and likely_range, mets, percentile (the published percentiles around the result, from the 10th to the 90th, and the span with the typical error) or no_percentile (the reason), read_as, formula, calculation, source and notes, which say how unclear input was read and when the formula is less certain. The percentiles are those of treadmill tests of US adults in the FRIEND registry (Kaminsky et al. 2022); that table has no names such as good or poor. Rockport results outside 10 to 75 are an error. The runs are all-out efforts. It is an estimate, not a lab measurement or medical advice.",
        parameters = schema_json()
    ),
)]
impl Vo2maxCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "vo2max-calc", run) {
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
                "test": { "type": "string", "enum": ["cooper", "run_1_5_mile", "rockport"], "default": "cooper", "description": TEST },
                "distance": { "type": "string", "description": DISTANCE },
                "time": { "type": "string", "description": TIME },
                "age": { "type": "integer", "minimum": 10, "maximum": 100, "description": AGE },
                "sex": { "type": "string", "enum": ["unspecified", "male", "female"], "default": "unspecified", "description": SEX },
                "weight": { "type": "string", "description": WEIGHT },
                "heart_rate": { "type": "integer", "minimum": 60, "maximum": 220, "description": HEART_RATE }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        let minutes = |l: &core::Limits| format!("from {}:00 to {}:00", l.min / 60.0, l.max / 60.0);
        for (text, part) in [
            (DISTANCE, format!("from {} to {} m", core::COOPER_DISTANCE.min, core::COOPER_DISTANCE.max)),
            (DISTANCE, format!("At most {} characters", core::MAX_CHARS)),
            (TIME, minutes(&core::RUN_TIME)),
            (TIME, minutes(&core::WALK_TIME)),
            (AGE, format!("from {} to {}", core::AGE.min, core::AGE.max)),
            (AGE, format!("ages {} to {}", core::WALK_AGES[0], core::WALK_AGES[1])),
            (AGE, format!("ages {} to {}", core::TABLE_AGES[0], core::TABLE_AGES[1])),
            (WEIGHT, format!("from {} to {} kg", core::WEIGHT.min, core::WEIGHT.max)),
            (HEART_RATE, format!("from {} to {}", core::HEART_RATE.min, core::HEART_RATE.max)),
        ] {
            assert!(text.contains(&part), "{part}: {text}");
        }
        assert_eq!((core::TYPICAL_ERROR, core::WALK_RESULTS), (5.0, [10.0, 75.0]));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "vo2max-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Expected: the example of an exercise physiology course (University of Michigan, "Predicting
    /// Aerobic Power Using the 1-Mile Walk Test"), 42.3; table 3 of Kaminsky et al. 2022, women
    /// aged 30 to 39: 42.1 is the 90th percentile, 37.0 the 80th.
    #[test]
    fn response() {
        let r = call(json!({ "test": "rockport", "time": "13:33.6", "heart_rate": 145, "weight": "155.5 lb", "age": 30, "sex": "female" })).unwrap();
        assert_eq!((&r["vo2max"], &r["unit"], &r["test"], &r["likely_range"]), (&json!(42.3), &json!("ml/kg/min"), &json!("rockport"), &json!([37.3, 47.3])));
        assert_eq!((&r["percentile"]["from"], &r["percentile"]["to"], &r["percentile"]["with_typical_error"]), (&json!(90), &json!(null), &json!("80th to above the 90th")));
        assert!(r.get("no_percentile").is_none() && r.get("notes").is_none());
        let r = call(json!({ "distance": 2400, "age": null })).unwrap();
        assert_eq!((&r["vo2max"], &r["test"]), (&json!(42.4), &json!("cooper")));
        assert!(r["no_percentile"].as_str().unwrap().contains("age and sex") && r["notes"][0].as_str().unwrap().contains("2400 m"));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "Missing for the Cooper 12-minute run: distance"),
            (json!({ "test": "run_1_5_mile" }), "time"),
            (json!({ "test": "rockport", "time": "15:00", "heart_rate": 130, "weight": 70, "age": 40, "sex": "male" }), "Write 70 kg or 70 lb"),
            (json!({ "distance": [2400] }), "must be text or a number"),
            (json!({ "distance": "2400 m", "gender": "male" }), "unknown field `gender`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
