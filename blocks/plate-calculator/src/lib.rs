//! gizza-ai/plate-calculator: plates on each side of a barbell. Thin wrapper: the chat schema is
//! single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_plate_calculator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    target: String,
    #[serde(default, deserialize_with = "text")]
    loaded: String,
    #[serde(default, deserialize_with = "text")]
    bar: String,
    #[serde(default, deserialize_with = "text")]
    collars: String,
    #[serde(default, deserialize_with = "text")]
    plates: String,
}

/// Agents often send 100 instead of "100".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.as_f64().filter(|v| v.fract() == 0.0 && v.abs() < 1e9).map_or(n.to_string(), |v| v.to_string())),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text, such as \"100 kg\" or \"25, 20, 10 kg\"")),
    }
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::calculate(&core::Input { target: &a.target, loaded: &a.loaded, bar: &a.bar, collars: &a.collars, plates: &a.plates }).map_err(SkillError::InvalidArgs)
}

const TARGET: &str = "The total weight to load, with the bar and collars: one number with kg or lb, such as \"100 kg\" or \"225 lb\". At most 1000 kg or 2200 lb and 3 decimals. Give target or loaded, not both; leave the other out, or write none. Always write the unit if you know it: a bare number takes the unit of the bar, or else of the other fields, or else kg, with a note, and it is an error where it looks like lb on a kg bar (135, 185 or more than 200). \"one plate\" to \"ten plates\" is gym talk for that many 20 kg plates per side on a 20 kg bar, or 45 lb plates on a 45 lb bar: \"two plates\" is 100 kg, or 225 lb if the bar or another field is in lb, with a note. A decimal comma (102,5) is accepted with a note; 1.000, 1 000, ranges and \"100 kg (220 lb)\" are errors. A target below the empty bar is an error.";
const LOADED: &str = "Instead of target: the plates on ONE side of the bar, to get the total. \"25, 20, 2.5 kg\", \"25 + 20 + 2.5 kg\" or \"2x20, 1x10 kg\" (number first, then the size). Do not write the plates of both sides. One unit for the whole list; a list without a unit takes that of the other fields, or else lb if it has a 35, 45, 55 or 100, or else kg, with a note, and is an error if it has a size that does not fit that unit (45 in kg, 20 in lb). At most 15 entries, 500 characters, 100 plates of a size, and 1000 kg or 2200 lb in total. Plates of 0.1 to 100 kg or 0.1 to 220 lb. Unclear: \"2,5\" (write 2.5, or \"2, 5\" for two plates), \"20x2\" (write 2x20), 45/25 and fractions are errors.";
const BAR: &str = "Weight of the empty bar, such as \"20 kg\", \"15 kg\", \"45 lb\" or \"35 lb\"; 0 to 100 kg or 220 lb (0 for a machine). Default: 20 kg, or 45 lb if the other fields are in lb. If the target and the plates have different units, the bar is required. It can have another unit than the target; the plates then have the unit of the bar unless plates says otherwise. A bare number up to 25 is taken as kg and above 25 as lb; if that does not fit the unit of the other fields it is an error.";
const COLLARS: &str = "Weight of ONE collar, such as \"2.5 kg\"; two are counted. Default: none. Competition collars are 2.5 kg each; light spring clips are usually left out. More than 2.5 kg needs \"each\" (\"3 kg each\"), because it may be the weight of the pair. At most 10 kg or 22 lb each.";
const PLATES: &str = "The plates to choose from, for target. Sizes alone mean any number of each: \"25, 20, 10, 5, 2.5 kg\". With the number of PAIRS in front of every size: \"2x20, 1x10, 2x5 kg\" (2x20 is two pairs, four plates). Default: 25, 20, 15, 10, 5, 2.5, 1.25 kg for a bar in kg, or 45, 35, 25, 10, 5, 2.5 lb for a bar in lb, any number of each. Each size once, one unit for the list, at most 15 sizes, 500 characters and 100 pairs of a size; sizes of 0.1 to 100 kg or 0.1 to 220 lb with at most 3 decimals. A list without a unit, \"2,5\", \"20x2\", 45/25 and fractions are treated as in loaded. Leave it empty with loaded.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("target").describe(TARGET))
        .param(Param::string("loaded").describe(LOADED))
        .param(Param::string("bar").describe(BAR))
        .param(Param::string("collars").describe(COLLARS))
        .param(Param::string("plates").describe(PLATES))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct PlateCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/plate-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Find the barbell plates per side for a target weight in kg or lb, or add up a loaded bar",
    skill(
        description = "Work out which plates go on each side of a barbell for a target weight, or add up the plates on a loaded bar. Give target (\"100 kg\") or loaded (\"25, 15 kg\" on one side), and optionally bar, collars and the plates at hand with the number of pairs. Each side gets (target - bar - 2 collars) / 2, with the fewest plates of all combinations, and of equally few the heaviest first. Returns text, target, target_possible (false if it cannot be loaded exactly; null with loaded), load (the answer, or null), nearest_below and nearest_above (only if target_possible is false; nearest_above is null when all plates are used), bar, collar_each, plates_at_hand (pairs null: any number) and notes. load and the nearest weights have each_side (weight and count, heaviest first), each_side_weight, plate_unit, total_kg, total_lb and difference (total minus target, in the unit of the target). Weights that are not exact in a unit are rounded to 2 decimals; 1 lb is 0.45359237 kg. Read the notes: they say how a number without a unit was read. Not covered: training plans and one-rep max.",
        parameters = schema_json()
    ),
)]
impl PlateCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "plate-calculator", run) {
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
                "target": { "type": "string", "description": TARGET },
                "loaded": { "type": "string", "description": LOADED },
                "bar": { "type": "string", "description": BAR },
                "collars": { "type": "string", "description": COLLARS },
                "plates": { "type": "string", "description": PLATES }
            },
            "required": [],
            "additionalProperties": false
        });
        let mut derived: Value = serde_json::from_str(&schema_json()).unwrap();
        derived.as_object_mut().unwrap().entry("required").or_insert(json!([]));
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "plate-calculator", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// (102.5 - 20) / 2 = 41.25 and (100 - 20) / 2 = 40. 100 kg = 220.462 lb, 102.5 kg = 225.974 lb.
    #[test]
    fn response_shape() {
        let mut got = call(json!({ "target": "101 kg", "plates": "2x25, 1x15, 1x1.25 kg" })).unwrap();
        assert!(got["text"].as_str().unwrap().starts_with("101 kg cannot be loaded exactly"));
        got.as_object_mut().unwrap().remove("text");
        assert_eq!(
            got,
            json!({
                "target": { "weight": 101.0, "unit": "kg" },
                "target_possible": false,
                "load": null,
                "nearest_below": { "each_side": [{ "weight": 25.0, "count": 1 }, { "weight": 15.0, "count": 1 }], "each_side_weight": 40.0, "plate_unit": "kg", "total_kg": 100.0, "total_lb": 220.46, "difference": -1.0 },
                "nearest_above": { "each_side": [{ "weight": 25.0, "count": 1 }, { "weight": 15.0, "count": 1 }, { "weight": 1.25, "count": 1 }], "each_side_weight": 41.25, "plate_unit": "kg", "total_kg": 102.5, "total_lb": 225.97, "difference": 1.5 },
                "bar": { "weight": 20.0, "unit": "kg" },
                "collar_each": { "weight": 0.0, "unit": "kg" },
                "plates_at_hand": [{ "weight": 25.0, "unit": "kg", "pairs": 2 }, { "weight": 15.0, "unit": "kg", "pairs": 1 }, { "weight": 1.25, "unit": "kg", "pairs": 1 }],
                "notes": []
            })
        );
        let sum = call(json!({ "loaded": "25, 15 kg" })).unwrap();
        assert_eq!((&sum["target"], &sum["target_possible"], &sum["load"]["total_kg"]), (&Value::Null, &Value::Null, &json!(100.0)));
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(TARGET.contains(&format!("At most {} kg or {} lb", core::MAX_TOTAL_KG, core::MAX_TOTAL_LB)));
        assert!(LOADED.contains(&format!("At most {} entries, {} characters, {} plates", core::MAX_ITEMS, core::MAX_LIST, core::MAX_COUNT)));
        assert!(PLATES.contains(&format!("at most {} sizes, {} characters and {} pairs", core::MAX_ITEMS, core::MAX_LIST, core::MAX_COUNT)));
        let ok = |args: Value, kg: f64| {
            let v = call(args.clone()).unwrap_or_else(|e| panic!("{args}: {e}"));
            assert_eq!(v["load"]["total_kg"], json!(kg), "{args}");
        };
        ok(json!({ "target": "1000 kg" }), 1000.0);
        ok(json!({ "target": "2200 lb" }), 997.9);
        ok(json!({ "target": 100 }), 100.0);
        ok(json!({ "target": 100.0, "bar": 20.0 }), 100.0);
        ok(json!({ "target": 102.5 }), 102.5);
        ok(json!({ "target": "200" }), 200.0);
        ok(json!({ "target": "ten plates" }), 420.0);
        ok(json!({ "target": "two plates", "plates": "45, 25 lb" }), 102.06);
        ok(json!({ "target": "102,5 kg" }), 102.5);
        ok(json!({ "target": "40 kg", "bar": "0" }), 40.0);
        ok(json!({ "target": "106 kg", "collars": "3 kg each" , "plates": "40 kg"}), 106.0);
        ok(json!({ "loaded": "25 + 20 + 2.5 kg" }), 115.0);
        ok(json!({ "loaded": "2x20, 1x10 kg" }), 120.0);
        ok(json!({ "loaded": "100" }), 111.13);
        ok(json!({ "loaded": "100 kg", "bar": "100 kg" }), 300.0);
        ok(json!({ "loaded": "220 lb", "bar": "45 lb" }), 219.99);
        ok(json!({ "loaded": "0.1 kg" }), 20.2);
        for wrong in [
            json!({ "target": "1000.5 kg" }), json!({ "target": "200.5" }), json!({ "target": "1.000 kg" }), json!({ "target": "1 000 lb" }), json!({ "target": "100-110 kg" }), json!({ "target": "100 kg (220 lb)" }),
            json!({ "target": "19 kg" }), json!({ "target": "100 kg", "loaded": "20 kg" }), json!({ "loaded": "2,5" }), json!({ "loaded": "20x2" }), json!({ "loaded": "45/25" }), json!({ "loaded": "2 1/2" }),
            json!({ "loaded": "25, 45", "target": "", "bar": "20 kg" }), json!({ "loaded": "20, 10", "bar": "45 lb" }), json!({ "target": "100 kg", "plates": "45 lb" }), json!({ "target": "100 kg", "collars": "3 kg" }),
            json!({ "target": "100 kg", "collars": "11 kg each" }), json!({ "target": "100 kg", "bar": "26" }), json!({ "target": "100 lb", "bar": "25" }), json!({ "loaded": "20 kg", "plates": "20 kg" }),
        ] {
            assert!(call(wrong.clone()).is_err(), "{wrong}");
        }
    }

    /// The largest inputs: 15 sizes without a common step, at the heaviest targets.
    #[test]
    fn largest_inputs_are_accepted() {
        let list: Vec<Value> = serde_json::from_str(include_str!("testdata/worst.json")).unwrap();
        for args in list {
            call(args.clone()).unwrap_or_else(|e| panic!("{args}: {e}"));
        }
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({})).unwrap_err().contains("Enter a target weight"));
        assert!(call(json!({ "weight": 100 })).unwrap_err().contains("unknown field `weight`"));
        assert!(call(json!({ "target": [100] })).unwrap_err().contains("must be text"));
    }
}
