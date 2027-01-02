//! gizza-ai/bakers-percentage: dough recipes to baker's percentages and back. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_bakers_percentage_core as core;
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    recipe: String,
    #[serde(default, deserialize_with = "text")]
    make: String,
    #[serde(default, deserialize_with = "text")]
    starter_hydration: String,
    #[serde(default, deserialize_with = "text")]
    starter_method: String,
}

/// Agents often send 100 instead of "100".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.as_f64().filter(|v| v.fract() == 0.0 && v.abs() < 1e9).map_or(n.to_string(), |v| v.to_string())),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text, such as \"flour 500 g, water 350 g\"")),
    }
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::calculate(&core::Input { recipe: &a.recipe, make: &a.make, starter_hydration: &a.starter_hydration, starter_method: &a.starter_method }).map_err(SkillError::InvalidArgs)
}

const RECIPE: &str = "The ingredients with their amounts, one per line or separated by commas or |: \"flour 1000 g, water 700 g, salt 20 g, starter 200 g\" or \"flour 100%, water 70%, salt 2%\". Use all weights, all percentages of the flour, or a weight for the flour and percentages for the rest. Units: g, kg, oz, lb, %, and ml or l for water only (1 g per ml). 70% is written 70, not 0.7. Cups, spoons and pieces are refused: convert them with cooking-convert first. Flour is needed; several flours together are 100%. Only common complete English names are known, in any case, singular or plural: flours (bread flour, all-purpose flour, whole wheat, rye, 00 flour), water (also warm or cold water), starters (starter, levain, sourdough, poolish, biga) and other ingredients (salt, instant yeast, olive oil, eggs, sesame seeds). Any other name, such as a brand, ice or almond flour, is refused until a mark behind it says how to count it: \"Caputo Blue (flour) 500 g\", \"ice (water) 50 g\", \"old dough (starter) 100 g at 60%\", \"tofu (other) 50 g\". A mark also changes a known name: milk, eggs, butter and oil are not counted in the hydration, but \"milk 200 g (water)\" counts the full weight as water. A starter can have its own hydration behind its amount: \"biga 200 g at 50%\" or \"starter 20% at 100%\". A percentage next to a weight, \"water 350 g (70%)\", must agree apart from rounding, and the weight is used. Numbers without any units are read as grams, or as percentages if the flour is 100, or as parts if it is 1, with a note. 1,500 g is 1500 g with a note; 1.500 g, 1 500 g, ranges, fractions, temperatures, titles, totals and flour for dusting are refused. At most 50 ingredients, 5000 characters, 60 characters per name, 1000% per ingredient and 1000 kg of dough.";
const MAKE: &str = "The wanted size: a dough weight (\"1800 g\"), pieces (\"6 x 250 g\" or \"6 balls of 250 g\"), or a flour weight (\"500 g flour\"). Units g, kg, oz, lb. Empty: a recipe in weights keeps its size, and a recipe in percentages gives only percentages and the hydration. Always write the unit; a bare number from 50 is read as grams of dough with a note, unless the recipe is in oz or lb. With a starter, the flour weight is the flour you add (starter_method on-top) or all flour with that in the starter (included). 1 to 1000 pieces, and 1 g to 1000 kg. Nothing is added for dough that sticks to the bowl or weight lost in baking.";
const STARTER_HYDRATION: &str = "Water in the starter as a percentage of its flour, 30 to 300: \"100\" for equal weights, \"50\" for 50 g water to 100 g flour. Default: 100 for a starter, levain, sourdough or poolish. It must be given for a biga, a sponge, a preferment or a stiff starter, here or in the recipe (\"biga 200 g at 50%\"), and a value in the recipe goes first. Ratios such as 1:1 are refused.";
const STARTER_METHOD: &str = "What the percentages mean if there is a starter. Both ways are in use, and weights differ by some percent, so choose the one of your recipe. on-top (default): 100% is the flour you add, and water % is the water you add. included: 100% is all flour and water % is all water, both with what is in the starter, so 70% is the hydration of the whole dough; the flour and water to add are then lower. The starter % is its full weight in both. The result also shows the other way.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("recipe").required().describe(RECIPE))
        .param(Param::string("make").describe(MAKE))
        .param(Param::string("starter_hydration").describe(STARTER_HYDRATION))
        .param(Param::enumv("starter_method", core::METHODS).default("on-top").describe(STARTER_METHOD))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct BakersPercentage;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/bakers-percentage",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert a bread or pizza dough recipe to baker's percentages, or scale it to a dough weight, dough balls or flour weight",
    skill(
        description = "Convert a bread or pizza dough recipe to baker's percentages (each ingredient as a percentage of the flour weight), or turn percentages or a recipe into ingredient weights for a wanted dough weight, number of dough balls or flour weight. Gives the true hydration with the flour and water in a sourdough starter. Returns text, ingredients (name, counted_as, percent, grams, weight rounded for the scale: 1 g, 0.1 g under 10 g, 0.01 g under 1 g; starter_hydration_percent), dough_grams, dough_percent, pieces, scale_factor, true_hydration_percent (all water divided by all flour), hydration_without_starter_percent, total_flour_grams and total_water_grams (with the starter), starter_method, other_method (the same input with the other way to count a starter; null without one or if it is not possible) and notes. Grams are null if only percentages are given. With starter_method included, the grams of flour and water are what to add next to the starter. Tell the user which starter_method was used, and the notes, which say how unclear input was read, which wet ingredients were not counted, and what was counted if the hydration is outside 30% to 150%. If a name is refused, mark it only if you know what it is. It does not give fermentation times or yeast amounts by temperature, and does not convert cups and spoons; cooking-convert does that.",
        parameters = schema_json()
    ),
)]
impl BakersPercentage {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "bakers-percentage", run) {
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
                "recipe": { "type": "string", "description": RECIPE },
                "make": { "type": "string", "description": MAKE },
                "starter_hydration": { "type": "string", "description": STARTER_HYDRATION },
                "starter_method": { "type": "string", "enum": ["on-top", "included"], "default": "on-top", "description": STARTER_METHOD }
            },
            "required": ["recipe"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "bakers-percentage", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// 1500 / 1.5 = 1000 g of flour.
    #[test]
    fn response_shape() {
        let mut got = call(json!({ "recipe": "flour 100%, water 50%", "make": "6 x 250 g" })).unwrap();
        assert!(got["text"].as_str().unwrap().starts_with("For 6 pieces of 250 g"));
        got.as_object_mut().unwrap().remove("text");
        assert_eq!(
            got,
            json!({
                "ingredients": [
                    { "name": "flour", "counted_as": "flour", "percent": 100.0, "grams": 1000.0, "weight": "1000 g", "starter_hydration_percent": null },
                    { "name": "water", "counted_as": "water", "percent": 50.0, "grams": 500.0, "weight": "500 g", "starter_hydration_percent": null }
                ],
                "dough_grams": 1500.0, "dough_percent": 150.0, "pieces": { "count": 6, "grams_each": 250.0 }, "scale_factor": null,
                "true_hydration_percent": 50.0, "hydration_without_starter_percent": 50.0, "total_flour_grams": 1000.0, "total_water_grams": 500.0,
                "starter_method": null, "other_method": null, "notes": []
            })
        );
        // 70 + 10 water to 100 + 10 flour = 72.73%; included it is 70%.
        let got = call(json!({ "recipe": "flour 100%, water 70%, salt 2%, starter 20%", "starter_hydration": 100 })).unwrap();
        assert_eq!((&got["true_hydration_percent"], &got["dough_grams"], &got["starter_method"]), (&json!(72.73), &Value::Null, &json!("on-top")));
        assert_eq!((&got["other_method"]["starter_method"], &got["other_method"]["true_hydration_percent"]), (&json!("included"), &json!(70.0)));
    }

    #[test]
    fn descriptions_are_true() {
        assert!(RECIPE.contains(&format!("At most {} ingredients, {} characters, {} characters per name, {}% per ingredient and {} kg", core::MAX_ITEMS, core::MAX_RECIPE, core::MAX_NAME, core::MAX_PERCENT, core::MAX_GRAMS / 1000.0)));
        assert!(MAKE.contains(&format!("1 to {} pieces", core::MAX_PIECES)));
        assert!(STARTER_HYDRATION.contains(&format!("{} to {}", core::MIN_HYDRATION, core::MAX_HYDRATION)));
        for args in [
            json!({ "recipe": "flour 1000 g, water 700 g, salt 20 g, starter 200 g" }),
            json!({ "recipe": "flour 100%, water 70%, salt 2%" }),
            json!({ "recipe": "Caputo Blue (flour) 500 g, milk 200 g (water), ice (water) 50 g, old dough (starter) 100 g at 60%, tofu (other) 50 g, biga 200 g at 50%" }),
            json!({ "recipe": "flour 1000 kg" }),
            json!({ "recipe": "bread flour 1 g, all-purpose flour 1 g, whole wheat 1 g, rye 1 g, 00 flour 1 g, warm water 1 g, cold water 1 g, starter 1 g, levain 1 g, sourdough 1 g, poolish 1 g, salt 1 g, instant yeast 1 g, olive oil 1 g, eggs 1 g, sesame seeds 1 g" }),
            json!({ "recipe": "flour 1, water 0.7", "make": 1800, "starter_method": null }),
        ] {
            call(args.clone()).unwrap_or_else(|e| panic!("{args}: {e}"));
        }
    }

    /// The largest inputs that the limits accept.
    #[test]
    fn largest_inputs_are_accepted() {
        let list: Vec<Value> = serde_json::from_str(include_str!("testdata/worst.json")).unwrap();
        for args in list {
            call(args.clone()).unwrap_or_else(|e| panic!("{args}: {e}"));
        }
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({})).unwrap_err().contains("no recipe yet"));
        assert!(call(json!({ "flour": 100 })).unwrap_err().contains("unknown field `flour`"));
        assert!(call(json!({ "recipe": ["flour"] })).unwrap_err().contains("must be text"));
    }
}
