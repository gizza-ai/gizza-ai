//! gizza-ai/body-fat-calc: body fat from circumferences by the U.S. Navy method.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_body_fat_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    sex: String,
    #[serde(default, deserialize_with = "text")]
    height: String,
    #[serde(default, deserialize_with = "text")]
    neck: String,
    #[serde(default, deserialize_with = "text")]
    waist: String,
    #[serde(default, deserialize_with = "text")]
    hip: String,
    #[serde(default, deserialize_with = "text")]
    weight: String,
    #[serde(default, deserialize_with = "text")]
    units: String,
}

/// Agents often send 180 instead of "180 cm".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text or a number, such as \"180 cm\" or 180")),
    }
}

#[derive(Serialize)]
struct Centimeters {
    height: f64,
    neck: f64,
    waist: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    hip: Option<f64>,
}

#[derive(Serialize)]
struct Mass {
    fat: f64,
    lean: f64,
    unit: &'static str,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    body_fat_percent: f64,
    likely_range_percent: [f64; 2],
    category: &'static str,
    category_range: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    mass: Option<Mass>,
    equation: &'static str,
    calculation: String,
    other_equation_percent: f64,
    sex: &'static str,
    measurements_cm: Centimeters,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::calculate(&core::Input { sex: &a.sex, height: &a.height, neck: &a.neck, waist: &a.waist, hip: &a.hip, weight: &a.weight, units: &a.units }).map_err(SkillError::InvalidArgs)?;
    let cm = |l: core::Length| (l.cm * 100.0).round() / 100.0;
    Ok(Resp {
        summary: r.summary,
        body_fat_percent: r.percent,
        likely_range_percent: r.likely,
        category: r.category,
        category_range: r.category_range,
        mass: r.masses.zip(r.weight).map(|((fat, lean), w)| Mass { fat, lean, unit: w.unit }),
        equation: r.equation.key(),
        calculation: r.calculation,
        other_equation_percent: r.other_percent,
        sex: r.sex.key(),
        measurements_cm: Centimeters { height: cm(r.height), neck: cm(r.neck), waist: cm(r.waist), hip: r.hip.map(cm) },
        notes: r.notes,
    })
}

const SEX: &str = "male or female. The method has one equation for each, and the one for women also needs the hip. The equations were made with adults.";
const HEIGHT: &str = "Height without shoes, from 120 to 230 cm. With a unit: \"180 cm\", \"1.80 m\", \"71 in\" or \"5 ft 11 in\" (also 5'11\"). A plain number is in cm, or in inches with units=imperial. Feet with decimals such as \"5.11 ft\" are an error, because it could mean 5 ft 11 in. In every measurement \"38,5\" is read as 38.5, with a note, and ranges are an error. At most 100 characters.";
const NECK: &str = "Neck circumference just below the larynx (Adam's apple), from 24 to 70 cm, such as \"38 cm\", \"15.5 in\" or \"15 1/2 in\". A plain number is in cm, or in inches with units=imperial. A plain neck, waist, hip or weight is an error if another length has a unit of the other system.";
const WAIST: &str = "Waist circumference on bare skin after a normal breath out, from 45 to 200 cm, such as \"90 cm\" or \"35.5 in\". Men: at the navel. Women: at the narrowest point. Not the trouser size. Must be larger than the neck.";
const HIP: &str = "Required for women, not used for men. Hip circumference at the widest point of the buttocks, from 60 to 220 cm, such as \"98 cm\" or \"38.5 in\". Must be larger than the neck.";
const WEIGHT: &str = "Optional, only to split the body weight into fat and lean mass; it does not change the percentage. From 30 to 350 kg, such as \"80 kg\" or \"176 lb\". A plain number is in kg, or in lb with units=imperial. Not in stone.";
const UNITS: &str = "What numbers without a unit are: metric (default) for cm and kg, imperial for inches and lb. A unit written with a number always counts more than this.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::enumv("sex", core::Sex::KEYS).required().describe(SEX))
        .param(Param::string("height").required().describe(HEIGHT))
        .param(Param::string("neck").required().describe(NECK))
        .param(Param::string("waist").required().describe(WAIST))
        .param(Param::string("hip").describe(HIP))
        .param(Param::string("weight").describe(WEIGHT))
        .param(Param::enumv("units", core::Units::KEYS).default("metric").describe(UNITS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct BodyFatCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/body-fat-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Estimate body-fat percentage from height, neck, waist and hip with the U.S. Navy circumference method",
    skill(
        description = "Estimate the body-fat percentage of an adult with the U.S. Navy circumference method (Hodgdon and Beckett 1984), from sex, height, neck and waist, and for women also the hip. Returns summary, body_fat_percent, likely_range_percent (one standard error down and up: 3.5 points for men, 3.7 for women), category (range on the chart of the American Council on Exercise, for the percentage rounded to a whole number), mass (fat and lean, if a weight is given), equation, calculation, other_equation_percent, measurements_cm and notes, which say how unclear input was read. The method is published as one equation for centimeters and one for inches. If all lengths are in inches or feet, the one for inches is used, otherwise the one for centimeters; other_equation_percent is the result of the other one, usually within 1 point, more for very low or high results. A result below 2% or above 70% is an error. It is an estimate, not a measurement or medical advice, not valid in pregnancy, less certain for very lean, very muscular or very heavy people, and not an official military test.",
        parameters = schema_json()
    ),
)]
impl BodyFatCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "body-fat-calc", run) {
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
                "sex": { "type": "string", "enum": ["male", "female"], "description": SEX },
                "height": { "type": "string", "description": HEIGHT },
                "neck": { "type": "string", "description": NECK },
                "waist": { "type": "string", "description": WAIST },
                "hip": { "type": "string", "description": HIP },
                "weight": { "type": "string", "description": WEIGHT },
                "units": { "type": "string", "enum": ["metric", "imperial"], "default": "metric", "description": UNITS }
            },
            "required": ["sex", "height", "neck", "waist"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        for (text, range, unit) in [(HEIGHT, core::HEIGHT, "cm"), (NECK, core::NECK, "cm"), (WAIST, core::WAIST, "cm"), (HIP, core::HIP, "cm"), (WEIGHT, core::WEIGHT, "kg")] {
            assert!(text.to_lowercase().contains(&format!("from {} to {} {unit}", range.min, range.max)), "{text}");
        }
        assert!(HEIGHT.contains(&format!("At most {} characters", core::MAX_CHARS)));
        assert_eq!((core::MIN_PERCENT, core::MAX_PERCENT), (2.0, 70.0));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "body-fat-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Expected percentages: the JavaScript of guyru.github.io, run with Node (19.812 and
    /// 24.856), and the equation for inches in Python 3 (19.9 and 25.1).
    #[test]
    fn response() {
        let r = call(json!({ "sex": "male", "height": 180, "neck": 38, "waist": 90.0, "weight": "80 kg" })).unwrap();
        assert_eq!((&r["body_fat_percent"], &r["other_equation_percent"], &r["equation"]), (&json!(19.8), &json!(19.9), &json!("centimeters")));
        assert_eq!((&r["likely_range_percent"], &r["category"], &r["category_range"]), (&json!([16.3, 23.3]), &json!("average"), &json!("18 to 24%")));
        assert_eq!(r["mass"], json!({ "fat": 15.8, "lean": 64.2, "unit": "kg" }));
        assert_eq!(r["measurements_cm"], json!({ "height": 180.0, "neck": 38.0, "waist": 90.0 }));
        assert!(r.get("notes").is_none());
        let r = call(json!({ "sex": "female", "height": "165 cm", "neck": "32 cm", "waist": "70 cm", "hip": "95 cm", "weight": null })).unwrap();
        assert_eq!((&r["body_fat_percent"], &r["other_equation_percent"], r.get("mass")), (&json!(24.9), &json!(25.1), None));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "Missing: sex"),
            (json!({ "sex": "female", "height": 165, "neck": 32, "waist": 70 }), "Missing: hip"),
            (json!({ "sex": "male", "height": 70, "neck": 15, "waist": 34 }), "write 70 in"),
            (json!({ "sex": "male", "height": [180], "neck": 38, "waist": 90 }), "must be text or a number"),
            (json!({ "sex": "male", "height": 180, "neck": 38, "waist": 90, "age": 30 }), "unknown field `age`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
