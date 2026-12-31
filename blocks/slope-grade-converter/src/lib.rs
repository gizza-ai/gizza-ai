//! gizza-ai/slope-grade-converter: slope between percent, degrees, ratio, rise per 12 and
//! per mille. Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_slope_grade_converter_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    slope: String,
    #[serde(deserialize_with = "text")]
    ratio_order: String,
    #[serde(deserialize_with = "text")]
    grade_basis: String,
    #[serde(deserialize_with = "text")]
    rise: String,
    #[serde(deserialize_with = "text")]
    run: String,
    #[serde(deserialize_with = "text")]
    slope_length: String,
}

/// A bare number is kept, so that core can say that its unit is missing.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every value must be text, such as \"5%\" or \"8 ft 6 in\"")),
    }
}

fn run(a: Args) -> Result<core::Conversion, SkillError> {
    core::calculate(&core::Input {
        slope: &a.slope,
        ratio_order: &a.ratio_order,
        grade_basis: &a.grade_basis,
        rise: &a.rise,
        run: &a.run,
        slope_length: &a.slope_length,
    })
    .map_err(SkillError::InvalidArgs)
}

const SLOPE: &str = "The slope with its unit: \"5%\", \"5 deg\" (or 4°45'49\"), \"50‰\" (per mille), a ratio \"1:20\" or \"1 in 20\" (rise to run), a labelled ratio \"2H:1V\", a roof pitch \"4/12\", or a length per length \"1/4 in per ft\", \"250 ft/mi\". A minus sign at the start means downhill. 100% is 45 degrees. A number without a unit, such as 5 or 0.05, is an error, and so are \"1,500%\", \"4-12\", \"1 in 20 ft\", \"1/4 pitch\" and \"5 grad\", which can mean two things. \"2,5%\" is read as 2.5 with a note. From 0.0001% (1:1000000) to 1000000% (89.994 degrees), or 0; 90 degrees is vertical and has no grade. At most 200 characters. Leave it out to calculate the slope from two of rise, run and slope_length.";
const RATIO_ORDER: &str = "Which part of an unlabelled ratio with a colon or \"to\" comes first. rise_to_run (default): 1:20 is 1 up for 20 along, 5%, as for ramps. run_to_rise: horizontal to vertical, as in earthworks, so 2:1 is 2 along for 1 up, 50%. With H and V in the ratio (2H:1V) this is not used. \"1 in 20\", \"1/4 in per ft\" and percent always have the rise first; 4/12 with run_to_rise is an error. A ratio steeper than 45 degrees gets a note with the other reading.";
const GRADE_BASIS: &str = "What the percentage, per mille or ratio in slope is a part of. run (default): rise over horizontal run (tangent), the usual meaning, 100% is 45 degrees. slope_length: rise over the distance along the slope (sine), as when the road distance was measured; it must be below 100%, and 100% would be vertical. Not used for degrees or if slope is left out. The result always gives both percentages.";
const RISE: &str = "Optional. Vertical height, such as \"30 in\", \"8'6\\\"\", \"8 ft 6 in\", \"10 1/2 in\" or \"-2 m\" (down). Units: ft or ', in or \", yd, mi, mm, cm, m, km. Without a unit only if no other length has one; then all are in the same unit. \"1,500 ft\" is read as 1500 with a note; \"1,500 m\", \"1,500 mm\" and \"1.500 mm\" are errors. From 0.001 mm to 1000 km (0.000001 to 1000000 without a unit), or 0; at most 200 characters.";
const RUN: &str = "Optional. Horizontal length, not the distance along the slope. Written like rise, but above 0. With slope and one length, the other two lengths are calculated.";
const SLOPE_LENGTH: &str = "Optional. Distance along the slope, such as a ramp surface, a rafter or a road. Written like rise, but above 0. It must be longer than the rise. If more values are given than needed, they must agree to within 1%.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("slope").describe(SLOPE))
        .param(Param::enumv("ratio_order", core::RATIO_ORDERS).default("rise_to_run").describe(RATIO_ORDER))
        .param(Param::enumv("grade_basis", core::GRADE_BASES).default("run").describe(GRADE_BASIS))
        .param(Param::string("rise").describe(RISE))
        .param(Param::string("run").describe(RUN))
        .param(Param::string("slope_length").describe(SLOPE_LENGTH))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct SlopeGradeConverter;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/slope-grade-converter",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert a slope between percent grade, degrees, ratio, roof pitch and per mille",
    skill(
        description = "Convert a slope between percent grade, degrees, ratio (1:20 or 2H:1V), roof pitch (rise over 12) and per mille, or calculate it from two of rise, run and slope length. With a slope and one length, it calculates the other two lengths, such as the run of a ramp for its rise or the length of a rafter. Enter slope, or two lengths, or slope and one length. Returns summary, read_as (how the input was read), direction (up, down or flat), grade_percent (rise over run), degrees, degrees_minutes_seconds, run_per_rise (the n of 1:n, null if flat), ratio_rise_to_run, ratio_horizontal_to_vertical, rise_per_12, per_mille, percent_of_slope_length (rise over slope length), slope_length_per_run, rise, run and slope_length in length_unit (null if no length was given; length_unit is null if the lengths had no unit) and notes: read them, they say how unclear input was read. It does not check building codes.",
        parameters = schema_json()
    ),
)]
impl SlopeGradeConverter {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "slope-grade-converter", run) {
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
                "slope": { "type": "string", "description": SLOPE },
                "ratio_order": { "type": "string", "enum": ["rise_to_run", "run_to_rise"], "default": "rise_to_run", "description": RATIO_ORDER },
                "grade_basis": { "type": "string", "enum": ["run", "slope_length"], "default": "run", "description": GRADE_BASIS },
                "rise": { "type": "string", "description": RISE },
                "run": { "type": "string", "description": RUN },
                "slope_length": { "type": "string", "description": SLOPE_LENGTH }
            },
            "additionalProperties": false
        });
        let mut derived: Value = serde_json::from_str(&schema_json()).unwrap();
        // Nothing is required; an empty list says the same.
        if derived["required"] == json!([]) {
            derived.as_object_mut().unwrap().remove("required");
        }
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "slope-grade-converter", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// 2010 ADA Standards 405.2: 1:12 is 8.33%. 1728.org/gradient.htm: 1 in 20 is 5% and 2.8624 degrees.
    #[test]
    fn response() {
        let r = call(json!({ "slope": "1:12", "rise": "30 in" })).unwrap();
        assert!((r["grade_percent"].as_f64().unwrap() - 8.33).abs() < 0.005);
        assert_eq!((&r["run"], &r["length_unit"], &r["ratio_rise_to_run"]), (&json!(360.0), &json!("in"), &json!("1:12")));
        let r = call(json!({ "slope": "5%", "run": null })).unwrap();
        assert!((r["degrees"].as_f64().unwrap() - 2.8624).abs() < 0.0001);
        assert_eq!((&r["run_per_rise"], &r["ratio_horizontal_to_vertical"], &r["rise"], &r["length_unit"]), (&json!(20.0), &json!("20:1"), &json!(null), &json!(null)));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MIN_SLOPE, core::MAX_SLOPE, core::MIN_LENGTH, core::MAX_LENGTH), (200, 1e-6, 1e4, 1e-6, 1e6));
        for (slope, percent) in [("5%", 5.0), ("5 deg", 8.74887), ("4°45'49\"", 8.3333), ("50‰", 5.0), ("1:20", 5.0), ("1 in 20", 5.0), ("2H:1V", 50.0), ("4/12", 33.3333), ("1/4 in per ft", 2.08333), ("250 ft/mi", 4.73485), ("2,5%", 2.5), ("100%", 100.0), ("0%", 0.0)] {
            let r = call(json!({ "slope": slope })).unwrap();
            assert!((r["grade_percent"].as_f64().unwrap() - percent).abs() < 1e-4, "{slope}: {r}");
        }
        for slope in [json!(5), json!(0.05), json!("1,500%"), json!("4-12"), json!("1 in 20 ft"), json!("1/4 pitch"), json!("5 grad"), json!("90 deg")] {
            assert!(call(json!({ "slope": slope })).is_err(), "{slope}");
        }
        assert_eq!(call(json!({ "slope": "2:1", "ratio_order": "run_to_rise" })).unwrap()["grade_percent"], 50.0);
        assert!(call(json!({ "slope": "4/12", "ratio_order": "run_to_rise" })).is_err());
        assert!(call(json!({ "slope": "100%", "grade_basis": "slope_length" })).is_err());
        for (rise, is_possible) in [("30 in", true), ("8'6\"", true), ("8 ft 6 in", true), ("10 1/2 in", true), ("-2 m", true), ("1,500 ft", true), ("1,500 m", false), ("1,500 mm", false), ("1.500 mm", false), ("3", false)] {
            assert_eq!(call(json!({ "rise": rise, "run": "1 km" })).is_ok(), is_possible, "{rise}");
        }
        assert_eq!(call(json!({ "rise": 3, "slope_length": 5 })).unwrap()["run"], 4.0);
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "Nothing to convert"),
            (json!({ "slope": 5 }), "\"5\" has no unit"),
            (json!({ "slope": ["5%"] }), "must be text"),
            (json!({ "slope": "5%", "ratio_order": "h:v" }), "Use one of: rise_to_run, run_to_rise"),
            (json!({ "grade": "5%" }), "unknown field `grade`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
