//! gizza-ai/baking-pan-convert: scales a recipe to another pan. Thin wrapper: the chat schema is
//! single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_baking_pan_convert_core as core;
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    from: String,
    to: String,
    #[serde(default)]
    amounts: Option<String>,
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::calculate(&core::Input { from: &a.from, to: &a.to, amounts: a.amounts.as_deref().unwrap_or("") }).map_err(SkillError::InvalidArgs)
}

const FROM: &str = "The pan in the recipe: shape, size and unit, such as \"9x13 in\", \"9 in round\", \"8 in square\", \"23 cm round\" or \"two 9 in rounds\". A round pan is given by its diameter. Two sides without a shape are a rectangle or square. Number of pans of this size: one to twelve as a word in front, or 1 to 4 in digits. Depth, optional: \"9 in round, 2 in deep\" or \"9x13x2 in\". Units: in, cm, mm. Always write the unit: a size without one is read as inches with a note, and is an error from 20 up or if the other pan is in cm or mm. Side or diameter 1 to 40 in (2.54 to 101.6 cm), depth 0.5 to 6 in (1.27 to 15.24 cm), at most 100 characters. \"9x2 in round\" is read as 9 across and 2 deep, \"2 x 9 in round\" as two pans, both with a note. Errors: \"9 in\" without a shape, brackets, two sizes, an area, and bundt, loaf, muffin, pie, tart and oval pans. Use the size inside the rim.";
const TO: &str = "Your own pan, written in the same way as from, such as \"8x8 in\", \"two 8 in rounds\" or \"20 cm square, 5 cm deep\". It can have another unit than from if both units are written. If both pans have a depth, the recipe is scaled by volume, otherwise by area.";
const AMOUNTS: &str = "Optional: the ingredient list to scale, one ingredient per line with the amount first, such as \"1 1/2 cups flour\". Only a number at the start of a line is scaled: 2, 0.75, 1/2, 1 1/2, ½ or 1½; also after a dash, bullet or checkbox. These lines come back unchanged with the reason: no number at the start, a range (1-2 cups), two amounts in one line (1 lb 4 oz), a size, time or temperature, and 1,500 (write 1500). Numbers in brackets are not changed. Amounts up to 1000000. At most 200 lines and 20000 characters.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("from").required().describe(FROM))
        .param(Param::string("to").required().describe(TO))
        .param(Param::string("amounts").describe(AMOUNTS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct BakingPanConvert;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/baking-pan-convert",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert a recipe to another baking pan size or shape, and scale the ingredient amounts",
    skill(
        description = "Convert a recipe from one baking pan to another: round, square or rectangular, in inches or cm, one or several pans, with an optional depth and an optional ingredient list to scale. The factor is the area of your pans divided by the area of the recipe pans, which keeps the batter as deep as before; if both pans have a depth it is the volume instead. Returns text, factor (5 digits), factor_by (area or volume), factor_fraction (nearest whole, half, third, quarter or eighth; null if there is none), use_as_is (true within 5% of 1: the recipe needs no change), area_factor, volume_factor (or null), recipe_pan and your_pan (count, shape, size and depth of one pan; area_sq_in, area_sq_cm, volume_cu_in and volume_ml of all pans together), amounts (input, output, scaled and note for each line that is not empty) and notes. Scaled amounts have 3 digits, or are whole from 100; eggs come out as fractions such as 2.17 and are not rounded. Read the notes: they say how unclear input was read. It does not calculate baking times, and does not cover bundt, loaf or muffin pans. To convert cups to grams use cooking-convert.",
        parameters = schema_json()
    ),
)]
impl BakingPanConvert {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "baking-pan-convert", run) {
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
                "from": { "type": "string", "description": FROM },
                "to": { "type": "string", "description": TO },
                "amounts": { "type": "string", "description": AMOUNTS }
            },
            "required": ["from", "to"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "baking-pan-convert", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// 9 x 13 x 2 = 234 cu in, 8 x 8 x 2 = 128 cu in, 128 / 234 = 0.547008…
    #[test]
    fn response_shape() {
        let mut got = call(json!({ "from": "9x13x2 in", "to": "8x8x2 in", "amounts": "4 cups flour\n\nsalt" })).unwrap();
        let o = got.as_object_mut().unwrap();
        assert!(o.remove("text").unwrap().as_str().unwrap().starts_with("Multiply by 0.54701\nAbout 1/2"));
        assert_eq!(o.remove("notes").unwrap().as_array().unwrap().len(), 3);
        assert_eq!(
            got,
            json!({
                "factor": 0.54701, "factor_by": "volume", "factor_fraction": "1/2", "use_as_is": false, "area_factor": 0.54701, "volume_factor": 0.54701,
                "recipe_pan": { "count": 1, "shape": "rectangular", "size": "9 × 13 in", "depth": "2 in", "area_sq_in": 117.0, "area_sq_cm": 754.84, "volume_cu_in": 234.0, "volume_ml": 3835.0 },
                "your_pan": { "count": 1, "shape": "square", "size": "8 × 8 in", "depth": "2 in", "area_sq_in": 64.0, "area_sq_cm": 412.9, "volume_cu_in": 128.0, "volume_ml": 2098.0 },
                "amounts": [
                    { "input": "4 cups flour", "output": "2.19 cups (about 2 1/4) flour", "scaled": true, "note": null },
                    { "input": "salt", "output": "salt", "scaled": false, "note": "no number at the start" }
                ]
            })
        );
    }

    /// The limits in the descriptions are those of core, and the examples in them work.
    #[test]
    fn descriptions_are_true() {
        assert!(FROM.contains(&format!("diameter {} to {} in", core::MIN_SIDE_IN, core::MAX_SIDE_IN)));
        assert!(FROM.contains(&format!("depth {} to {} in", core::MIN_DEPTH_IN, core::MAX_DEPTH_IN)));
        assert!(FROM.contains(&format!("at most {} characters", core::MAX_PAN_CHARS)) && core::MAX_COUNT == 12);
        assert!(AMOUNTS.contains(&format!("At most {} lines and {} characters", core::MAX_LINES, core::MAX_AMOUNTS_CHARS)));
        for text in ["9x13 in", "9 in round", "8 in square", "two 9 in rounds", "9 in round, 2 in deep", "9x13x2 in", "9x2 in round", "2 x 9 in round", "8x8 in", "two 8 in rounds", "19x13"] {
            call(json!({ "from": text, "to": "9 in round" })).unwrap_or_else(|e| panic!("{text}: {e}"));
        }
        call(json!({ "from": "23 cm round", "to": "20 cm square, 5 cm deep", "amounts": null })).unwrap();
        for text in ["9 in", "20x30", "9 in round (23 cm)", "9 in round 8 in round", "64 sq in", "9x5 in loaf", "5 9 in rounds"] {
            assert!(call(json!({ "from": text, "to": "9 in round" })).is_err(), "{text}");
        }
        assert!(call(json!({ "from": "9x13", "to": "23 cm round" })).is_err());
    }

    /// The largest inputs are accepted.
    #[test]
    fn largest_inputs() {
        let list: Vec<Value> = serde_json::from_str(include_str!("testdata/worst.json")).unwrap();
        for args in list {
            let o = call(args).unwrap();
            assert!(o["amounts"].as_array().unwrap().iter().any(|l| l["scaled"] == json!(true)));
        }
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({ "from": "9x13 in" })).unwrap_err().contains("missing field `to`"));
        assert!(call(json!({ "from": "9x13 in", "to": "8x8 in", "depth": 2 })).unwrap_err().contains("unknown field `depth`"));
    }
}
