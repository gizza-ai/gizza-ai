//! gizza-ai/cooking-convert: recipe measures from volume to weight and back. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_cooking_convert_core as core;
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    input: String,
    #[serde(default)]
    to: Option<String>,
    #[serde(default)]
    measures: Option<String>,
    #[serde(default)]
    grams_per_cup: Option<f64>,
}

fn run(a: Args) -> Result<core::Output, SkillError> {
    let options = core::Options::from_text(
        a.to.as_deref().unwrap_or_default(),
        a.measures.as_deref().unwrap_or_default(),
        a.grams_per_cup,
    );
    options.and_then(|o| core::convert(&a.input, &o)).map_err(SkillError::InvalidArgs)
}

const INPUT: &str = "One amount per line with its unit and ingredient: \"2 1/4 cups all-purpose flour\". Also read: 1½, 1.5, \"1 cup plus 2 tbsp\", \"200 g sugar\", and \"to oz\" at the end of a line for its own target unit. Units: g, kg, mg, oz (always weight), lb, ml, cl, dl, l, cup, tbsp, tsp, fl oz, pint, quart, gallon, stick (butter or margarine only). A unit can have its own size: \"metric cup\", \"UK pint\". The chart has about 210 ingredients in English: flours, starches, oats, sugars, syrups, chocolate chips, cocoa powder, baking powder, baking soda, table salt, butter, oils, milk, cream, yogurt, common cheeses, raw egg, nuts, seeds, dried fruit, berries, juices, vinegars, sauces, rice, grains, beans, chopped vegetables, ground spices. Say the form where it matters: chopped walnuts, long-grain white rice (raw), shredded cheddar, sifted powdered sugar. Unknown or vague names (rice, cream, kosher salt) are refused with similar names, not guessed. Refused as unclear: 1,500 (write 1500), 11/2 (write 1 1/2), ranges such as 1-2 cups, heaped spoons, and pieces such as 2 eggs. Amounts must be above 0 and at most 1000000. At most 200 amounts and 10000 characters. Does not scale recipes.";
const TO: &str = "Unit of the results. auto (default): grams for a volume, and cups, tbsp or tsp for a weight. oz is weight, fl-oz is volume. fl-oz needs measures us or uk.";
const MEASURES: &str = "Size of cups and spoons in the input and the results. us (default): cup 236.6 ml, tbsp 14.8 ml, tsp 4.9 ml, fl oz 29.6 ml. metric: cup 250 ml, tbsp 15 ml, tsp 5 ml. australia: cup 250 ml, tbsp 20 ml, tsp 5 ml. uk: cup 284.1 ml (half an imperial pint), tbsp 15 ml, tsp 5 ml, fl oz 28.4 ml, pint 568 ml; for newer UK recipes with 250 ml cups choose metric. With metric and australia, write US or UK before fl oz, pint, quart and gallon.";
const GRAMS_PER_CUP: &str = "Optional: your own weight in grams of one level cup (of the size in measures), 1 to 1000, for example from the package or the recipe. Used instead of the chart, so any ingredient name works, but all lines must have the same ingredient. Sources differ: all-purpose flour is 125 g per US cup in the chart used here (USDA) and 120 g at King Arthur Baking.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("input").required().describe(INPUT))
        .param(Param::enumv("to", core::TARGETS).default("auto").describe(TO))
        .param(Param::enumv("measures", core::SYSTEMS).default("us").describe(MEASURES))
        .param(
            Param::number("grams_per_cup")
                .min(core::MIN_CUP_GRAMS)
                .max(core::MAX_CUP_GRAMS)
                .describe(GRAMS_PER_CUP),
        )
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct CookingConvert;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/cooking-convert",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert recipe amounts between cups, spoons, ml, grams and ounces with the weight of each ingredient",
    skill(
        description = "Convert recipe measures between volume and weight by ingredient: cups, tablespoons, teaspoons, fl oz and ml to grams or ounces, and back. Weights come from one source, USDA SR Legacy (April 2018), for about 210 ingredients; a level cup can differ by 10% or more with how it is filled. Returns summary, measures (the cup and spoon sizes used), results and notes. Each result has input, ingredient (name in the chart), value with unit, text (rounded for the kitchen), spoons (the same in cup and spoon sizes, for results in cups, tbsp or tsp), grams, milliliters, grams_per_us_cup, grams_per_ml and source (the USDA food and its weight). A line that cannot be converted has error with the reason and null values; the other lines are still converted. notes say how unclear input was read, such as flour as all-purpose flour. It does not scale recipes; recipe-extract does that for a recipe on a web page. For units without an ingredient, unit-converter has more of them.",
        parameters = schema_json()
    ),
)]
impl CookingConvert {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "cooking-convert", run) {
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
                "input": { "type": "string", "description": INPUT },
                "to": {
                    "type": "string",
                    "enum": ["auto", "g", "kg", "oz", "lb", "ml", "l", "cup", "tbsp", "tsp", "fl-oz"],
                    "default": "auto",
                    "description": TO
                },
                "measures": {
                    "type": "string", "enum": ["us", "metric", "australia", "uk"], "default": "us", "description": MEASURES
                },
                "grams_per_cup": { "type": "number", "minimum": 1, "maximum": 1000, "description": GRAMS_PER_CUP }
            },
            "required": ["input"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "cooking-convert", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// 125 g per cup: USDA SR Legacy, food 168894.
    #[test]
    fn response() {
        assert_eq!(call(json!({ "input": "2 1/4 cups all-purpose flour" })).unwrap(), json!({
            "summary": "2 1/4 cups all-purpose flour = 281 g",
            "measures": "US (cup 236.6 ml, tablespoon 14.8 ml, teaspoon 4.9 ml, fl oz 29.6 ml)",
            "results": [{
                "input": "2 1/4 cups all-purpose flour", "ingredient": "all-purpose flour",
                "value": 281.25, "unit": "g", "text": "281 g", "spoons": null,
                "grams": 281.25, "milliliters": 532.3235, "grams_per_us_cup": 125.0, "grams_per_ml": 0.5283,
                "source": "USDA SR Legacy, food 168894: Wheat flour, white, all-purpose, enriched, bleached, 1 cup = 125 g",
                "error": null
            }],
            "notes": []
        }));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_LINES, core::MAX_AMOUNT), (10_000, 200, 1_000_000.0));
        let value = |body: Value| call(body).unwrap()["results"][0]["value"].as_f64().unwrap();
        for unit in ["g", "kg", "mg", "oz", "lb", "ml", "cl", "dl", "l", "cup", "tbsp", "tsp", "fl oz", "pint", "quart", "gallon", "stick"] {
            assert!(value(json!({ "input": format!("1 {unit} butter") })) > 0.0, "{unit}");
        }
        for name in [
            "bread flour", "cornstarch", "rolled oats", "granulated sugar", "maple syrup", "semisweet chocolate chips",
            "cocoa powder", "baking powder", "baking soda", "table salt", "butter", "olive oil", "whole milk",
            "heavy cream", "yogurt", "shredded cheddar", "egg", "chopped walnuts", "sesame seeds", "raisins",
            "blueberries", "lemon juice", "cider vinegar", "soy sauce", "long-grain white rice (raw)", "quinoa (dry)",
            "cooked black beans", "chopped onion", "ground cinnamon", "sifted powdered sugar",
        ] {
            assert!(value(json!({ "input": format!("1 cup {name}") })) > 0.0, "{name}");
        }
        for bad in ["1 cup rice", "1 cup cream", "1 cup kosher salt", "1,500 g sugar", "11/2 cups sugar", "1-2 cups sugar", "1 heaped tsp sugar", "2 eggs"] {
            assert!(call(json!({ "input": bad })).is_err(), "{bad}");
        }
        // Every target and every system, 1 US cup of water (237 g) or 1 cup of each size.
        for (to, expected) in [
            ("auto", 237.0), ("g", 237.0), ("kg", 0.237), ("oz", 8.3599), ("lb", 0.522496), ("ml", 236.5882),
            ("l", 0.236588), ("cup", 1.0), ("tbsp", 16.0), ("tsp", 48.0), ("fl-oz", 8.0),
        ] {
            let v = value(json!({ "input": "1 cup water", "to": to }));
            assert!((v - expected).abs() < 1e-4, "{to}: {v}");
        }
        for (measures, cup, tbsp, tsp) in
            [("us", 236.5882, 14.7868, 4.9289), ("metric", 250.0, 15.0, 5.0), ("australia", 250.0, 20.0, 5.0), ("uk", 284.1306, 15.0, 5.0)]
        {
            for (unit, ml) in [("cup", cup), ("tbsp", tbsp), ("tsp", tsp)] {
                let v = value(json!({ "input": format!("1 {unit}"), "to": "ml", "measures": measures }));
                assert!((v - ml).abs() < 1e-4, "{measures} {unit}: {v}");
            }
        }
        assert!(call(json!({ "input": "1 cup milk", "to": "fl-oz", "measures": "metric" })).is_err());
        assert_eq!(value(json!({ "input": "2 cups caster sugar", "grams_per_cup": 190 })), 380.0);
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "The input is empty"),
            (json!({ "input": "1 cup flour", "to": "cups" }), "to must be one of: auto, g, kg"),
            (json!({ "input": "1 cup flour", "measures": "UK" }), "measures must be one of: us, metric, australia, uk"),
            (json!({ "input": "1 cup flour", "grams_per_cup": 0 }), "grams_per_cup must be from 1 to 1000"),
            (json!({ "input": "1 cup flour", "scale": 2 }), "unknown field `scale`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
