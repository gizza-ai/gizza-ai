//! gizza-ai/macro-calculator: calories to grams of carbohydrate, protein and fat, and back.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_macro_calculator_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    mode: String,
    #[serde(default, deserialize_with = "text")]
    calories: String,
    #[serde(default, deserialize_with = "text")]
    weight: String,
    #[serde(default, deserialize_with = "text")]
    carbs: String,
    #[serde(default, deserialize_with = "text")]
    protein: String,
    #[serde(default, deserialize_with = "text")]
    fat: String,
    #[serde(default, deserialize_with = "text")]
    alcohol: String,
    #[serde(default, deserialize_with = "text")]
    meals: String,
}

/// A bare number reaches core as text, where it gets the same checks.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => {
            let n = n.to_string();
            Ok(n.strip_suffix(".0").unwrap_or(&n).to_string())
        }
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every argument is one text or number, such as calories=\"2000 kcal\", carbs=\"40%\"")),
    }
}

#[derive(Serialize)]
struct Row {
    grams: f64,
    kcal: f64,
    percent: f64,
    grams_per_meal: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    adult_range_percent: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    in_adult_range: Option<bool>,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    carbohydrate: Row,
    protein: Row,
    fat: Row,
    #[serde(skip_serializing_if = "Option::is_none")]
    alcohol: Option<Row>,
    total_kcal: f64,
    total_kj: f64,
    meals: u32,
    kcal_per_meal: f64,
    calculation: Vec<String>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let input = core::Input {
        mode: &a.mode,
        calories: &a.calories,
        carbs: &a.carbs,
        protein: &a.protein,
        fat: &a.fat,
        alcohol: &a.alcohol,
        weight: &a.weight,
        meals: &a.meals,
    };
    let r = core::calculate(&input).map_err(SkillError::InvalidArgs)?;
    let mut rows = r.macros.into_iter().map(|m| Row {
        grams: m.grams,
        kcal: m.kcal,
        percent: m.percent,
        grams_per_meal: m.grams_per_meal,
        adult_range_percent: m.adult_range.map(|(low, high)| [low, high]),
        in_adult_range: m.in_adult_range,
    });
    let (Some(carbohydrate), Some(protein), Some(fat)) = (rows.next(), rows.next(), rows.next()) else {
        return Err(SkillError::InvalidArgs("carbs, protein and fat are needed".into()));
    };
    Ok(Resp {
        summary: r.summary,
        carbohydrate,
        protein,
        fat,
        alcohol: rows.next(),
        total_kcal: r.total_kcal,
        total_kj: r.total_kj,
        meals: r.meals,
        kcal_per_meal: r.kcal_per_meal,
        calculation: r.calculation,
        notes: r.notes,
    })
}

const MODE: &str = "What to calculate. percentages (the default): calories and a percentage for carbs, protein and fat give the grams of each. body-weight: calories, weight, protein per kg or lb of body weight and fat as a percentage; carbohydrate gets the calories that are left. grams: the grams of each give the calories and the percentages. An argument that the mode does not use must be left out.";
const CALORIES: &str = "The calories for a day, for the modes percentages and body-weight: \"2000\", \"2,000 kcal\" or \"8400 kJ\" (1 kcal = 4.184 kJ). Without a unit it is kcal, and \"cal\" is read as kcal. From 100 to 20000 kcal. This tool does not choose the calorie target. Leave it out in mode grams.";
const WEIGHT: &str = "Body weight with its unit, only for mode body-weight: \"80 kg\" or \"176 lb\". A number without a unit is an error. From 25 to 400 kg.";
const CARBS: &str = "Carbohydrate. Mode percentages: the share of the calories, such as \"40%\" or 40. Mode grams: such as \"200 g\" or 200, at most 3000 g. Mode body-weight: leave it out, it is the result. A ratio such as 40/30/30 is an error, because its order is not fixed: give each part its own argument. The three percentages must add up to 100; a sum from 99 to 101 is used as written, with a note. A number of 1 or less needs the percent sign (\"1%\"), because 0.4 could mean 40%.";
const PROTEIN: &str = "Protein. Mode percentages: the share of the calories, such as \"30%\" or 30. Mode body-weight: grams per kg or lb of body weight with the unit, such as \"2 g/kg\" or \"0.9 g/lb\" (0.1 to 10 g/kg); a number without a unit is an error, and so is protein that, with the fat, needs more than the calories. Mode grams: such as \"150 g\" or 150, at most 3000 g.";
const FAT: &str = "Fat. Modes percentages and body-weight: the share of the calories, such as \"25%\" or 25; a number of 1 or less needs the percent sign. Mode grams: such as \"70 g\" or 70, at most 3000 g.";
const ALCOHOL: &str = "Grams of pure alcohol, optional and only for mode grams: \"14 g\" or 14 (7 kcal per gram), at most 3000 g. Not a number of drinks.";
const MEALS: &str = "Number of equal meals for the amounts per meal: a whole number from 1 to 12. The default is 3.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::enumv("mode", core::MODES).default(core::MODES[0]).describe(MODE))
        .param(Param::string("calories").describe(CALORIES))
        .param(Param::string("weight").describe(WEIGHT))
        .param(Param::string("carbs").describe(CARBS))
        .param(Param::string("protein").describe(PROTEIN))
        .param(Param::string("fat").describe(FAT))
        .param(Param::string("alcohol").describe(ALCOHOL))
        .param(Param::integer("meals").default(3).min(1.0).max(f64::from(core::MAX_MEALS)).describe(MEALS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/macro-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Turn calories into grams of carbohydrate, protein and fat by percentages or body weight, or grams into calories.",
    skill(
        description = "Calculate macros: split a daily calorie target into grams of carbohydrate, protein and fat, per day and per meal, or turn grams into calories and percentages. Example: calories=\"2000\", carbs=\"40%\", protein=\"30%\", fat=\"30%\" gives 200 g, 150 g and 66.67 g. Example: mode=\"body-weight\", calories=\"2500\", weight=\"80 kg\", protein=\"2 g/kg\", fat=\"25%\" gives 160 g protein, 69.44 g fat and 308.75 g carbohydrate. Example: mode=\"grams\", carbs=\"200 g\", protein=\"150 g\", fat=\"70 g\" gives 2030 kcal and 39.41%, 29.56% and 31.03%. It uses 4 kcal per gram of protein and carbohydrate, 9 for fat and 7 for alcohol. Percentages are labelled because the order of a ratio such as 40/30/30 is not fixed: ask which is which if the user did not say. Amounts are rounded to 2 decimals. Each numeric field takes one value of at most 60 characters with at most 4 decimals. Show the notes: they say how an unclear input was read and whether a share is outside the range for adults (carbohydrate 45 to 65%, protein 10 to 35%, fat 20 to 35%). It does not choose the calorie target (tdee-calculator does) or a diet, and it is not for children, pregnancy or illness.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "macro-calculator", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn call(body: Value) -> Result<Value, String> {
        let args: Args = serde_json::from_value(body).map_err(|e| e.to_string())?;
        run(args).map(|r| serde_json::to_value(r).unwrap()).map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn schema() {
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(schema["additionalProperties"], json!(false));
        assert_eq!(schema["properties"]["mode"]["enum"], json!(core::MODES));
        assert_eq!(schema["properties"]["mode"]["default"], json!("percentages"));
        assert_eq!(schema["properties"]["meals"]["default"], json!(3));
        assert_eq!(schema["properties"]["meals"]["maximum"], json!(12));
        for p in schema["properties"].as_object().unwrap().values() {
            assert!(p["description"].as_str().is_some_and(|d| !d.is_empty()));
        }
    }

    // The examples in the description; the values come from the order for this tool
    #[test]
    fn results() {
        let r = call(json!({ "calories": 2000, "carbs": 40, "protein": 30.0, "fat": "30%" })).unwrap();
        assert_eq!((&r["carbohydrate"]["grams"], &r["protein"]["grams"], &r["fat"]["grams"]), (&json!(200.0), &json!(150.0), &json!(66.67)));
        assert_eq!(r["fat"], json!({ "grams": 66.67, "kcal": 600.0, "percent": 30.0, "grams_per_meal": 22.22, "adult_range_percent": [20.0, 35.0], "in_adult_range": true }));
        assert!(r.get("alcohol").is_none());
        let r = call(json!({ "mode": "body-weight", "calories": "2500", "weight": "80 kg", "protein": "2 g/kg", "fat": "25%", "carbs": null, "meals": 5 })).unwrap();
        assert_eq!((&r["carbohydrate"]["grams"], &r["protein"]["grams_per_meal"], &r["fat"]["grams"]), (&json!(308.75), &json!(32.0), &json!(69.44)));
        let r = call(json!({ "mode": "grams", "carbs": 200, "protein": 150, "fat": 70, "alcohol": 14 })).unwrap();
        assert_eq!((&r["total_kcal"], &r["alcohol"]["kcal"]), (&json!(2128.0), &json!(98.0)));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({ "calories": [2000] }), "every argument is one text"),
            (json!({ "calories": 2000, "carbohydrates": 40 }), "unknown field `carbohydrates`"),
            (json!({ "calories": 2000, "carbs": 0.4, "protein": 0.3, "fat": 0.3 }), "0.4% or 40%"),
            (json!({ "calories": 2000, "carbs": 50, "protein": 30, "fat": 30 }), "110%"),
            (json!({ "calories": 2000, "carbs": 40, "protein": 30, "fat": 30, "meals": 2.5 }), "whole number from 1 to 12"),
            (json!({ "mode": "body-weight", "calories": 2000, "weight": 80, "protein": "2 g/kg", "fat": 25 }), "has no unit"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }

    /// The largest inputs must be accepted, with the right answer: a list of "slowest inputs"
    /// once held a refused one. Expected values: Python `fractions.Fraction`, 4/4/9/7 kcal per
    /// gram, 4.184 kJ per kcal and 0.45359237 kg per lb (which cancels out here).
    #[test]
    fn largest_inputs_are_accepted() {
        let inputs: Vec<Value> = serde_json::from_str(include_str!("testdata/worst.json")).unwrap();
        // Carbohydrate, protein and fat in grams, then in percent; total kcal; kcal per meal
        let expected = [
            [1666.66, 1666.66, 740.74, 33.33, 33.33, 33.33, 20000.0, 1666.67],
            [905.35, 3994.65, 44.45, 18.11, 79.89, 2.0, 20000.0, 1818.18],
            // 0.0009 of 44,999.9994 kcal is 2.00000003e-6%; an amount that is not zero keeps 2 digits.
            [3000.0, 3000.0, 0.0001, 26.67, 26.67, 2e-6, 45000.0, 6428.57],
            [1666.66, 1666.66, 740.74, 33.33, 33.33, 33.33, 20000.0, 1818.18],
        ];
        assert_eq!(inputs.len(), expected.len());
        for (input, expected) in inputs.into_iter().zip(expected) {
            check(input, expected);
        }
        // Padding around a value does not count towards the 60 characters.
        let (spaces, invisible) = (" ".repeat(22_000), "\u{200b}".repeat(3_500));
        let padded = json!({ "calories": format!("{spaces}2000 kcal"), "carbs": format!("{invisible}40%"), "protein": format!("30%{spaces}"), "fat": format!("{invisible}30% ") });
        check(padded, [200.0, 150.0, 66.67, 40.0, 30.0, 30.0, 2000.0, 666.67]);
    }

    fn check(input: Value, expected: [f64; 8]) {
        let shown: String = input.to_string().chars().take(200).collect();
        let r = call(input).unwrap_or_else(|e| panic!("refused: {shown}: {e}"));
        let of = |field: &str| ["carbohydrate", "protein", "fat"].map(|m| r[m][field].as_f64().unwrap());
        let ([a, b, c], [d, e, f]) = (of("grams"), of("percent"));
        let got = [a, b, c, d, e, f, r["total_kcal"].as_f64().unwrap(), r["kcal_per_meal"].as_f64().unwrap()];
        assert_eq!(got, expected, "{shown}");
    }

    #[test]
    fn sixty_characters_is_the_limit() {
        let with = |calories: String| call(json!({ "calories": calories, "carbs": 40, "protein": 30, "fat": 30 }));
        // 2000 followed by zeros as decimals: 60 characters are read, 61 are not.
        let r = with(format!("2000.{}", "0".repeat(55))).unwrap();
        assert_eq!(r["carbohydrate"]["grams"], json!(200.0));
        for calories in [format!("2000.{}", "0".repeat(56)), "9".repeat(90_000)] {
            assert!(with(calories).unwrap_err().contains("longer than 60 characters"));
        }
        assert!(with("9".repeat(60)).unwrap_err().contains("outside the limits"));
    }
}
