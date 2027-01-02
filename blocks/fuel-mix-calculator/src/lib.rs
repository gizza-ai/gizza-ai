//! gizza-ai/fuel-mix-calculator: the oil and the petrol in a two-stroke mix.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_fuel_mix_calculator_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    ratio: String,
    #[serde(default, deserialize_with = "text")]
    amount: String,
    #[serde(default, deserialize_with = "text")]
    amount_is: String,
}

/// A ratio can arrive as a bare number.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every argument is one text, such as ratio \"50:1\", amount \"5 L\" and amount_is \"fuel\"")),
    }
}

/// One volume in all units.
#[derive(Serialize)]
struct Volume {
    l: f64,
    ml: f64,
    us_gal: f64,
    us_fl_oz: f64,
    imp_gal: f64,
    imp_fl_oz: f64,
}

impl From<core::Volume> for Volume {
    fn from(v: core::Volume) -> Self {
        Volume { l: v.l.value, ml: v.ml.value, us_gal: v.us_gal.value, us_fl_oz: v.us_fl_oz.value, imp_gal: v.imp_gal.value, imp_fl_oz: v.imp_fl_oz.value }
    }
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    ratio: String,
    /// Parts of fuel to 1 part of oil.
    fuel_parts: f64,
    oil: Volume,
    fuel: Volume,
    mix: Volume,
    oil_percent_of_fuel: f64,
    oil_percent_of_mix: f64,
    steps: Vec<String>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let o = core::calculate(&core::Input { ratio: &a.ratio, amount: &a.amount, amount_is: &a.amount_is }).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        summary: o.summary,
        ratio: o.ratio,
        fuel_parts: o.parts.value,
        oil: o.oil.into(),
        fuel: o.fuel.into(),
        mix: o.mix.into(),
        oil_percent_of_fuel: o.oil_percent_of_fuel.value,
        oil_percent_of_mix: o.oil_percent_of_mix.value,
        steps: o.steps,
        notes: o.notes,
    })
}

const RATIO: &str = "Mix ratio, parts of fuel to 1 part of oil: \"50:1\", \"40:1\", \"32:1\", \"25:1\" or \"50 to 1\". It must come from the engine's manual or the user; there is no default. \"1:50\" is read as 50:1, with a note. \"2%\" is read as oil as a share of the fuel, so 50:1, with a note. A whole number alone from 13 to 200 is read as that ratio (50 is 50:1), with a note; any other number alone is an error, because 10 could be 10:1 or 10%. One side must be 1. From 8:1 to 200:1, or 0.5% to 12.5%. One ratio, at most 100 characters.";
const AMOUNT: &str = "The known volume, one number with its unit: \"5 L\", \"100 mL\", \"1 US gal\", \"2.6 US fl oz\", \"1 imp gal\" or \"4 imp fl oz\". Also cc, and UK or imperial for imp. A unit is required. \"gal\" and \"fl oz\" without a country are read as US, with a note that gives the imperial result. \"oz\" is a fluid ounce, not a weight. \"1,500 mL\" is read as 1500 and \"1.500 L\" as 1.5, with a note if the other reading is possible; \"2000,000 L\" and \"3,7854 L\" are errors, so write a decimal point. No fractions (write 0.5 US gal), two amounts (1 gal 16 oz), quarts, pints or weights. \"of petrol\", \"of oil\" or \"of mix\" after it must agree with amount_is. From 1 mL to 10,000 L, at most 100 characters.";
const AMOUNT_IS: &str = "What the amount is. \"fuel\" (default): the petrol without oil, to find the oil to add. \"oil\": the oil, to find how much fuel it is enough for. \"mix\": the finished mix, fuel and oil together, for example to fill a 5 L can exactly.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("ratio").required().describe(RATIO))
        .param(Param::string("amount").required().describe(AMOUNT))
        .param(Param::enumv("amount_is", ["fuel", "oil", "mix"]).default("fuel").describe(AMOUNT_IS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/fuel-mix-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate how much two-stroke oil to add to petrol for a mix ratio such as 50:1 or 40:1.",
    skill(
        description = "Calculate the oil and the petrol (gasoline) in a two-stroke (2-cycle) fuel mix, for a chainsaw, trimmer, outboard or moped. Give the ratio and one volume: the fuel, to get the oil to add; the oil, to get the fuel; or the finished mix, to get both. Every volume comes back in L, mL, US gal, US fl oz, imperial gal and imperial fl oz, rounded to 4 digits. Example: ratio=\"50:1\" amount=\"1 US gal\" gives 2.56 US fl oz (75.71 mL) of oil. Example: ratio=\"50:1\" amount=\"100 mL\" amount_is=\"oil\" gives 5 L of fuel. Example: ratio=\"50:1\" amount=\"5 L\" amount_is=\"mix\" gives 98.04 mL of oil and 4.902 L of fuel, because 50:1 is 50 parts of fuel plus 1 part of oil, so the oil is 1/51 of the mix. Show the notes: they say how 1:50, 2% or a gallon without a country was read. It does not say which ratio an engine needs: that is in the engine's manual. For other dilutions use dilution-calc, for other ratios ratio-calc.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "fuel-mix-calculator", run) {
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
        assert_eq!(schema["required"], json!(["ratio", "amount"]));
        let p = schema["properties"].as_object().unwrap();
        assert_eq!(p.len(), 3);
        assert_eq!(p["amount_is"]["enum"], json!(["fuel", "oil", "mix"]));
        assert_eq!(p["amount_is"]["default"], "fuel");
    }

    // The examples in the descriptions; values by hand: 128 ÷ 50 = 2.56, 5000 ÷ 51 = 98.039.
    #[test]
    fn described_examples() {
        let r = call(json!({ "ratio": "50:1", "amount": "1 US gal" })).unwrap();
        assert_eq!(r["oil"], json!({ "l": 0.07571, "ml": 75.71, "us_gal": 0.02, "us_fl_oz": 2.56, "imp_gal": 0.01665, "imp_fl_oz": 2.665 }));
        assert_eq!((&r["ratio"], &r["fuel_parts"], &r["oil_percent_of_fuel"], &r["oil_percent_of_mix"]), (&json!("50:1"), &json!(50.0), &json!(2.0), &json!(1.961)));
        let r = call(json!({ "ratio": 50, "amount": "100 mL", "amount_is": "oil" })).unwrap();
        assert_eq!(r["fuel"]["l"], 5.0);
        let r = call(json!({ "ratio": "50:1", "amount": "5 L", "amount_is": "mix" })).unwrap();
        assert_eq!((&r["oil"]["ml"], &r["fuel"]["l"], &r["mix"]["l"]), (&json!(98.04), &json!(4.902), &json!(5.0)));
        for amount in ["2.6 US fl oz", "1 imp gal", "4 imp fl oz", "100 cc", "1 UK gal", "0.5 US gal"] {
            assert!(call(json!({ "ratio": "40:1", "amount": amount })).is_ok(), "{amount}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "ratio is missing"),
            (json!({ "ratio": "50:1" }), "amount is missing"),
            (json!({ "ratio": "50:1", "amount": 5 }), "has no unit"),
            (json!({ "ratio": ["50:1"], "amount": "5 L" }), "every argument is one text"),
            (json!({ "ratio": "50:1", "fuel": "5 L" }), "unknown field `fuel`"),
            (json!({ "ratio": "50:1", "amount": "1/2 gal" }), "2.5 US gal"),
            (json!({ "ratio": "4:1", "amount": "5 L" }), "8:1 to 200:1"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
