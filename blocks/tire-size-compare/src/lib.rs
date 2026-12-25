//! gizza-ai/tire-size-compare: dimensions of two tire sizes and the effect on the
//! speedometer. Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_tire_size_compare_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    original_size: String,
    #[serde(deserialize_with = "text")]
    new_size: String,
    #[serde(deserialize_with = "text")]
    speed: String,
    #[serde(deserialize_with = "text")]
    speed_unit: String,
}

/// Agents often send 60 instead of "60".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.as_f64().map_or_else(|| n.to_string(), |v| v.to_string())),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text, such as \"225/45R17\", or for speed a number")),
    }
}

fn run(a: Args) -> Result<core::Comparison, SkillError> {
    core::compare(&core::Input { original_size: &a.original_size, new_size: &a.new_size, speed: &a.speed, speed_unit: &a.speed_unit }).map_err(SkillError::InvalidArgs)
}

const ORIGINAL_SIZE: &str = "Size the speedometer is set for, normally the factory size: one tire size as on the sidewall. Metric such as \"225/45R17\", \"P225/45ZR17 94W\" or \"LT265/70R17\" (width 50 to 600 mm, profile 15 to 100%, or an overall diameter of 400 to 1600 mm in its place as in 245/680R19); flotation such as \"31x10.50R15\" (diameter 12 to 60 in, width 3 to 30 in; the diameter is nominal, real tires often measure about 0.5 in less); rim 4 to 30 in or 300 to 700 mm. Sizes without a profile, such as 185R14C, 7.50R16LT or 11R22.5, use standard diameters from a table; if the size is not in it, that is an error. Or the overall diameter from a data sheet, 400 to 1600 mm, such as \"803 mm\" or \"31.6 in\" (a rim-like value such as 20 in must be \"diameter 20 in\"); width and sidewall are then unknown. Not supported: letter sizes such as E78-14 and bicycle sizes. A load index and speed rating are only compared, other text after the size is ignored with a note. Sizes are not checked against what is sold. At most 100 characters per field.";
const NEW_SIZE: &str = "Size to compare with the original, in any of the same forms, such as \"235/40R18\". One size only: call the tool again for another one.";
const SPEED: &str = "Speed for the main result, 1 to 500 with at most 2 decimals, such as 60 or \"100 km/h\". Default 60. Used both ways: as speedometer reading (gives true_speed) and as true speed (gives shown_at_that_true_speed). A unit written here is used instead of speed_unit. No thousands separators.";
const SPEED_UNIT: &str = "Unit of speed and of the speed table: mph (default) or km/h.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("original_size").required().describe(ORIGINAL_SIZE))
        .param(Param::string("new_size").required().describe(NEW_SIZE))
        .param(Param::string("speed").default("60").describe(SPEED))
        .param(Param::enumv("speed_unit", core::SPEED_UNITS).default("mph").describe(SPEED_UNIT))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct TireSizeCompare;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/tire-size-compare",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Compare two tire sizes: diameter, circumference, sidewall, revolutions and speedometer error",
    skill(
        description = "Compare two tire sizes: overall diameter, circumference, width, sidewall, revolutions per mile and km, ground clearance and the speedometer error after changing from original_size to new_size. Returns summary, original and new (size, read_as, dimensions in mm and inches), change (new minus original, diameter_percent), speedometer (true_speed at the shown speed, shown_at_that_true_speed, error_percent = (shown - true) / true, reads, distance_per_100_shown for the odometer, table) and notes: read them, they say how unclear input was read. With a larger tire the true speed is higher than the speedometer shows. Calculated from the size alone: tire makers list about 3% more revolutions, for a loaded tire, and real tires differ by some mm. It assumes that the speedometer is exact with the original tires, but most show a little more than the true speed. It does not check whether a tire fits a car or a rim, or is legal; it only warns about a lower load index or speed rating if both sizes include them, and above 3% change in diameter.",
        parameters = schema_json()
    ),
)]
impl TireSizeCompare {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "tire-size-compare", run) {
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
                "original_size": { "type": "string", "description": ORIGINAL_SIZE },
                "new_size": { "type": "string", "description": NEW_SIZE },
                "speed": { "type": "string", "default": "60", "description": SPEED },
                "speed_unit": { "type": "string", "enum": ["mph", "km/h"], "default": "mph", "description": SPEED_UNIT }
            },
            "required": ["original_size", "new_size"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "tire-size-compare", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// ajdesigner.com/tire-size: 24.972 in, 25.402 in, 1.72%, 61.0 mph at an indicated 60.
    #[test]
    fn response() {
        let r = call(json!({ "original_size": "225/45R17", "new_size": "235/40R18" })).unwrap();
        assert_eq!((&r["original"]["diameter_in"], &r["new"]["diameter_in"]), (&json!(24.972), &json!(25.402)));
        assert_eq!((&r["change"]["diameter_percent"], &r["change"]["diameter_mm"]), (&json!(1.72), &json!(10.9)));
        let s = &r["speedometer"];
        assert_eq!((&s["true_speed"], &s["shown_at_that_true_speed"], &s["error_percent"], &s["reads"]), (&json!(61.03), &json!(58.99), &json!(-1.69), &json!("too low")));
        assert_eq!(s["table"][0], json!({ "shown": 20.0, "true_speed": 20.3 }));
        assert!(r.get("exact").is_none());
        let r = call(json!({ "original_size": "803 mm", "new_size": "265/70R17", "speed": 100, "speed_unit": "km/h" })).unwrap();
        assert!(r["original"].get("width_mm").is_none() && r["change"].get("width_mm").is_none());
        assert_eq!(r["speedometer"]["true_speed"], json!(99.98));
    }

    /// What the descriptions promise.
    #[test]
    fn examples_in_descriptions() {
        for size in ["225/45R17", "P225/45ZR17 94W", "LT265/70R17", "245/680R19", "31x10.50R15", "185R14C", "7.50R16LT", "11R22.5", "803 mm", "31.6 in", "diameter 20 in"] {
            call(json!({ "original_size": size, "new_size": "235/40R18", "speed": "100 km/h" })).unwrap_or_else(|e| panic!("{size}: {e}"));
        }
        for size in ["E78-14", "700x25C", "20 in"] {
            assert!(call(json!({ "original_size": size, "new_size": "235/40R18" })).is_err(), "{size}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "original_size is missing"),
            (json!({ "original_size": "225/45R17" }), "new_size is missing"),
            (json!({ "original_size": ["225/45R17"], "new_size": "225/45R17" }), "every parameter must be text"),
            (json!({ "original_size": "225/45R17", "new_size": "225/45R17", "unit": "mm" }), "unknown field `unit`"),
            (json!({ "original_size": "225/45R17", "new_size": "225/45R17", "speed": 0 }), "from 1 to 500"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
