//! gizza-ai/one-rep-max: estimate a one-rep max from a set, with a percentage table.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_one_rep_max_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "weight")]
    weight: Weight,
    #[serde(default, deserialize_with = "text")]
    reps: String,
    #[serde(default, deserialize_with = "text")]
    formula: String,
    #[serde(default, deserialize_with = "text")]
    round_to: String,
    #[serde(default, deserialize_with = "text")]
    percentages: String,
}

#[derive(Default)]
struct Weight {
    text: String,
    is_number: bool,
}

/// Agents often send 100 instead of "100", or "5" instead of 5.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        // Without an exponent or a ".0": 5.0 is 5.
        Value::Number(n) => Ok(n.as_f64().filter(|_| n.is_f64()).map_or_else(|| n.to_string(), |v| v.to_string())),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be a number or text, such as \"100 kg\", 5 or \"65, 75, 85\"")),
    }
}

fn weight<'de, D: Deserializer<'de>>(d: D) -> Result<Weight, D::Error> {
    let value = Value::deserialize(d)?;
    let is_number = value.is_number();
    Ok(Weight { text: text(value).map_err(serde::de::Error::custom)?, is_number })
}

#[derive(Serialize)]
struct Other {
    weight: f64,
    unit: &'static str,
}

#[derive(Serialize)]
struct Estimate {
    formula: &'static str,
    one_rep_max: f64,
}

#[derive(Serialize)]
struct Percentage {
    percent: f64,
    weight: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    rounded_weight: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    about_reps: Option<u32>,
}

#[derive(Serialize)]
struct RepMax {
    reps: u32,
    weight: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    rounded_weight: Option<f64>,
    percent: f64,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    one_rep_max: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    unit: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    one_rep_max_in_other_unit: Option<Other>,
    formula: &'static str,
    calculation: String,
    all_formulas: Vec<Estimate>,
    percentage_table: Vec<Percentage>,
    rep_max_table: Vec<RepMax>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::calculate(&core::Input {
        weight: &a.weight.text,
        weight_is_number: a.weight.is_number,
        reps: &a.reps,
        formula: &a.formula,
        round_to: &a.round_to,
        percentages: &a.percentages,
    })
    .map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        summary: r.summary,
        one_rep_max: r.one_rep_max,
        unit: r.unit.map(core::Unit::name),
        one_rep_max_in_other_unit: r.converted.map(|(weight, unit)| Other { weight, unit: unit.name() }),
        formula: r.formula.key(),
        calculation: r.calculation,
        all_formulas: r.estimates.into_iter().map(|(f, one_rep_max)| Estimate { formula: f.key(), one_rep_max }).collect(),
        percentage_table: r.percentages.into_iter().map(|p| Percentage { percent: p.percent, weight: p.weight, rounded_weight: p.rounded, about_reps: p.reps }).collect(),
        rep_max_table: r.rep_maxes.into_iter().map(|p| RepMax { reps: p.reps.unwrap_or(1), weight: p.weight, rounded_weight: p.rounded, percent: p.percent }).collect(),
        notes: r.notes,
    })
}

const WEIGHT: &str = "The weight lifted, with kg or lb: \"100 kg\", \"225 lb\". The total in one number, with the bar, and with your body weight for pull-ups and dips. From 0.5 to 5000. Without a unit it also works, with a note: the results are then in the same unit, and not converted. Text such as \"1,500\" or \"1.500\" is an error, because it could be 1500 or 1.5; \"102,5\" is read as 102.5, with a note. Errors too: reps or a number of dumbbells in this field (\"100 kg x 5\", \"2 x 30 kg\"), sums, ranges, added weight (\"+20 kg\"), stone, and plates. At most 200 characters, as in every text field.";
const REPS: &str = "Full reps completed in one set with that weight, a whole number from 1 to 30. The set must have been to failure, or close to it: with reps left over the estimate is too low. Best is 2 to 10 reps; above 10 the estimate is unreliable, and a note says so. With 1 rep the weight itself is the max, so use 1 if the one-rep max is already known and only the tables are needed. Not sets × reps, and not a range.";
const FORMULA: &str = "Formula for the one-rep max and both tables, with w = weight and r = reps. epley (default): w × (1 + r/30). brzycki: w × 36/(37 − r), lower than Epley below 10 reps, equal at 10. lombardi: w × r^0.1. mayhew: w ÷ (0.522 + 0.419 e^(−0.055 r)). oconner: w × (1 + 0.025 r). wathen: w ÷ (0.488 + 0.538 e^(−0.075 r)). lander: w ÷ (1.013 − 0.0267123 r). The result always lists the one-rep max of all seven.";
const ROUND_TO: &str = "Optional. Adds a column with the weights of both tables rounded to the nearest multiple of this step, half up, for the plates you have: 2.5 for kg, 5 for lb. A number from 0.1 to 50 in the unit of the weight, and not more than the weight. Leave it out, or use 0, for no rounding.";
const PERCENTAGES: &str = "Optional. Percentages of the one-rep max for the table, such as \"65, 75, 85\": at most 20, each from 10 to 150, separated by commas, spaces, semicolons or slashes. Left out: 100% down to 50% in steps of 5. Use a dot for decimals: \"62.5\", because a comma separates two percentages. Fractions such as 0.65 are an error, and so are ranges such as \"50-100\".";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("weight").required().describe(WEIGHT))
        .param(Param::integer("reps").required().min(1.0).max(f64::from(core::MAX_REPS)).describe(REPS))
        .param(Param::enumv("formula", core::Formula::KEYS).default("epley").describe(FORMULA))
        .param(Param::number("round_to").min(0.0).max(core::MAX_ROUND_TO).describe(ROUND_TO))
        .param(Param::string("percentages").describe(PERCENTAGES))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct OneRepMax;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/one-rep-max",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Estimate your one-rep max from weight and reps (Epley, Brzycki and five more), with a percentage table",
    skill(
        description = "Estimate a one-rep max (1RM), the heaviest weight someone can lift once, from a weight and the reps done with it. Returns summary, one_rep_max in the unit of the input, the same in the other unit (kg or lb), calculation, all_formulas (the 1RM by Epley, Brzycki, Lombardi, Mayhew, O'Conner, Wathen and Lander), percentage_table (weight at each percentage of the 1RM, with about_reps, the reps the formula expects there; missing above 100% and where it would be over 30), rep_max_table (the most weight for 1 to 12 reps) and notes, which say how an unclear input was read. Weights have 1 decimal, or 2 if the 1RM is below 10. It is an estimate for one exercise: for a single person it is often off by 10%, more above 10 reps. It does not use the exercise, sex, body weight or RPE, and it is not advice to try that weight.",
        parameters = schema_json()
    ),
)]
impl OneRepMax {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "one-rep-max", run) {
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
                "weight": { "type": "string", "description": WEIGHT },
                "reps": { "type": "integer", "minimum": 1, "maximum": 30, "description": REPS },
                "formula": { "type": "string", "enum": ["epley", "brzycki", "lombardi", "mayhew", "oconner", "wathen", "lander"], "default": "epley", "description": FORMULA },
                "round_to": { "type": "number", "minimum": 0, "maximum": 50, "description": ROUND_TO },
                "percentages": { "type": "string", "description": PERCENTAGES }
            },
            "required": ["weight", "reps"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(WEIGHT.contains(&format!("From {} to {}.", core::MIN_WEIGHT, core::MAX_WEIGHT)) && WEIGHT.contains(&format!("At most {} characters", core::MAX_CHARS)));
        assert!(REPS.contains(&format!("from 1 to {}.", core::MAX_REPS)) && REPS.contains(&format!("2 to {} reps", core::RELIABLE_REPS)));
        assert!(ROUND_TO.contains(&format!("from {} to {} ", core::MIN_ROUND_TO, core::MAX_ROUND_TO)));
        assert!(PERCENTAGES.contains(&format!("at most {}, each from {} to {}", core::MAX_PERCENTAGES, core::MIN_PERCENT, core::MAX_PERCENT)));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "one-rep-max", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Expected values: ajdesigner.com/one-rep-max, worked example and percentage table.
    #[test]
    fn response() {
        let r = call(json!({ "weight": "100 kg", "reps": 5, "formula": "brzycki", "round_to": 2.5, "percentages": "80, 110" })).unwrap();
        assert_eq!((&r["one_rep_max"], &r["unit"], &r["formula"]), (&json!(112.5), &json!("kg"), &json!("brzycki")));
        assert_eq!(r["one_rep_max_in_other_unit"], json!({ "weight": 248.0, "unit": "lb" }));
        assert_eq!(r["all_formulas"][0], json!({ "formula": "epley", "one_rep_max": 116.7 }));
        assert_eq!(r["percentage_table"], json!([{ "percent": 80.0, "weight": 90.0, "rounded_weight": 90.0, "about_reps": 8 }, { "percent": 110.0, "weight": 123.8, "rounded_weight": 125.0 }]));
        assert_eq!(r["rep_max_table"][4], json!({ "reps": 5, "weight": 100.0, "rounded_weight": 100.0, "percent": 88.9 }));
        assert!(r.get("notes").is_none());
    }

    #[test]
    fn other_json_types() {
        let r = call(json!({ "weight": 100, "reps": "10", "formula": null, "round_to": null, "percentages": 75 })).unwrap();
        assert_eq!((&r["one_rep_max"], r.get("unit"), &r["percentage_table"][0]["weight"]), (&json!(133.3), None, &json!(100.0)));
        assert_eq!(call(json!({ "weight": 1.125, "reps": 1.0 })).unwrap()["one_rep_max"], json!(1.13));
        for (body, message) in [
            (json!({}), "weight is missing"),
            (json!({ "weight": "100 kg" }), "reps is missing"),
            (json!({ "weight": "100 kg", "reps": 5.5 }), "whole number"),
            (json!({ "weight": "100 kg", "reps": 37 }), "too many"),
            (json!({ "weight": "100 kg", "reps": [5] }), "must be a number or text"),
            (json!({ "weight": 100, "reps": 5, "unit": "kg" }), "unknown field `unit`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
