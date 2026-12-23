//! gizza-ai/weighted-average: weighted mean of value and weight pairs.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_weighted_average_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    data: String,
    #[serde(default)]
    order: Option<String>,
    #[serde(default)]
    comma: Option<String>,
    #[serde(default, deserialize_with = "count")]
    decimals: Option<f64>,
}

fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match serde_json::Value::deserialize(d)? {
        serde_json::Value::String(s) => Ok(s),
        _ => Err(serde::de::Error::custom(
            "data must be text with one value and one weight per item, for example \"90, 30%; 80, 70%\"",
        )),
    }
}

/// The CLI passes `decimals=2.5` or `=abc` through as text, and agents send "2" as
/// often as 2. Anything that is not a number becomes NaN, so that core gives its own
/// message about the allowed range instead of serde's "invalid type".
fn count<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    use serde_json::Value;
    Ok(match Value::deserialize(d)? {
        Value::Null => None,
        Value::Number(n) => n.as_f64(),
        Value::String(s) if s.trim().is_empty() => None,
        Value::String(s) => Some(s.trim().parse().unwrap_or(f64::NAN)),
        _ => Some(f64::NAN),
    })
}

#[derive(Serialize)]
struct Item {
    #[serde(skip_serializing_if = "String::is_empty")]
    label: String,
    value: String,
    weight: String,
    share_percent: f64,
    contribution: String,
}

#[derive(Serialize)]
struct Resp {
    weighted_average: f64,
    text: String,
    rounded: bool,
    total_weight: String,
    calculation: String,
    simple_average: String,
    count: usize,
    items: Vec<Item>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let options = core::Options::new(
        a.order.as_deref().unwrap_or_default(),
        a.comma.as_deref().unwrap_or_default(),
        a.decimals,
    )
    .map_err(SkillError::InvalidArgs)?;
    let r = core::weighted_average(&a.data, options).map_err(SkillError::InvalidArgs)?;
    // Decimal text with at most a few dozen digits always parses.
    let number = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
    Ok(Resp {
        weighted_average: number(&r.average),
        text: r.text,
        rounded: r.rounded,
        total_weight: r.total_weight,
        calculation: r.calculation,
        simple_average: r.simple_average,
        count: r.count,
        items: r
            .items
            .into_iter()
            .map(|i| Item {
                share_percent: number(&i.share),
                label: i.label,
                value: i.value,
                weight: i.weight,
                contribution: i.contribution,
            })
            .collect(),
        notes: r.notes,
    })
}

const DATA: &str = "The values and their weights, one item per line or with a semicolon after each item. An item is an optional label, the value and the weight, separated by commas, tabs, | (as in a Markdown table) or spaces: \"Homework, 90, 30%; Exam, 80, 70%\" or \"90 3; 80 4\". Every item needs a weight; none is assumed. Put a space after each comma: \"90, 30\". The value comes first unless order or a header row such as \"Item, Weight, Value\" says otherwise. A header row must name both the value and the weight column; with more than 3 columns it is required. Scores with their maximum (18 of 20) are not divided: enter the percentage as the value. With only spaces between them, the last two numbers of a line are the value and the weight, so \"Exam 1 90 30%\" has the label \"Exam 1\". Two items on one line without a semicolon between them are an error. Put a colon after a label that is only a number: \"1: 90 30\". Weights are relative and need not add up to 100% or 1: the sum is divided by the total weight, and a note says so if percentages do not add up to 100%. Weights can be 0 or negative (short positions), but their total must be above 0. Numbers may have a minus sign, a % sign, a currency sign ($12.50), thousands commas (1,500) or an exponent (1e6). All values need the same unit, and so do all weights: 90% and 0.9 cannot be mixed. Not accepted: letter grades (convert them to points first), fractions and calculations such as 45/50, numbers in brackets, units such as \"3 credits\", rows with totals (a label such as Total or Average), and JSON. A label with a comma needs double quotes. At most 10000 items, 500000 characters, and 30 digits per number.";
const ORDER: &str = "Which number of an item comes first. auto (default): the value, unless a header row says otherwise. auto returns an error if the first numbers look like weights, because they add up to exactly 100 or 1 and the second ones do not, or if plain numbers are followed by amounts of money, as in \"100 $12.50\". value-first: the value, then the weight. weight-first: the weight, then the value, as in \"30% 90\" or a quantity and a price.";
const COMMA: &str = "What a comma directly between two digits means. A comma followed by a space always separates. auto (default): the reading that gives every item a value and a weight. \"90,30\" is two numbers, \"1,500 30\" is 1500 and 30, and \"90,5 30\" is 90.5 and 30; a note says which reading was used. Text that stays unclear, such as \"1,500\" alone, is an error. separator: two numbers. thousands: 1,500 is 1500. decimal: 1,5 is 1.5, and a point then separates thousands (1.500 is 1500).";
const DECIMALS: &str = "Decimals in the averages and contributions, a whole number from 0 to 15. Halves round away from zero. Leave it out for automatic: up to 4 decimals, or more if a small number needs them to show 4 significant digits, without zeros at the end.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("data").required().describe(DATA))
        .param(Param::enumv("order", ["auto", "value-first", "weight-first"]).default("auto").describe(ORDER))
        .param(Param::enumv("comma", ["auto", "separator", "thousands", "decimal"]).default("auto").describe(COMMA))
        .param(Param::integer("decimals").min(0.0).max(core::MAX_DECIMALS as f64).describe(DECIMALS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct WeightedAverage;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/weighted-average",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Weighted average of values and weights, for grades, prices or portfolios",
    skill(
        description = "Compute the weighted average (weighted mean) of value and weight pairs: the sum of value × weight divided by the total weight. For grades with percentage weights, grade points with credit hours, average purchase price by quantity, portfolio return by allocation, or loan rates by balance. Returns weighted_average (a number, in percent if the values have a % sign), text (the same with its unit), rounded (true if digits were dropped), total_weight, calculation, simple_average (with equal weights), count, items (label, value, weight, share_percent of the total weight, and contribution, which is value × share; at most the first 100 items) and notes. Read the notes if there are any: they say how ambiguous commas, points or columns were read, and when percentage weights do not add up to 100%. The arithmetic is exact and only the results are rounded. It does not convert letter grades (use grade-to-gpa-parser) or work out the grade needed on a final exam.",
        parameters = schema_json()
    ),
)]
impl WeightedAverage {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "weighted-average", run) {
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
                "data": { "type": "string", "description": DATA },
                "order": { "type": "string", "enum": ["auto", "value-first", "weight-first"], "default": "auto", "description": ORDER },
                "comma": { "type": "string", "enum": ["auto", "separator", "thousands", "decimal"], "default": "auto", "description": COMMA },
                "decimals": { "type": "integer", "minimum": 0, "maximum": 15, "description": DECIMALS }
            },
            "required": ["data"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "weighted-average", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    fn average(data: &str) -> f64 {
        call(json!({ "data": data })).unwrap_or_else(|e| panic!("{data}: {e}"))["weighted_average"].as_f64().unwrap()
    }

    // Wikipedia, "Weighted arithmetic mean": 20 students with mean 80 and 30 with mean 90 give 86.
    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "data": "Morning, 80, 20\nAfternoon, 90, 30" })).unwrap(),
            json!({
                "weighted_average": 86.0, "text": "86", "rounded": false, "total_weight": "50",
                "calculation": "(80 × 20 + 90 × 30) ÷ 50 = 4300 ÷ 50 = 86", "simple_average": "85", "count": 2,
                "items": [
                    { "label": "Morning", "value": "80", "weight": "20", "share_percent": 40.0, "contribution": "32" },
                    { "label": "Afternoon", "value": "90", "weight": "30", "share_percent": 60.0, "contribution": "54" }
                ]
            })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        for (text, expected) in [
            ("Homework, 90, 30%; Exam, 80, 70%", 83.0),
            ("90 3; 80 4", 84.2857),
            ("90, 30", 90.0),
            ("Exam 1 90 30%", 90.0),
            ("1: 90 30", 90.0),
            ("90,30", 90.0),
            ("1,500 30", 1500.0),
            ("90,5 30", 90.5),
        ] {
            assert!(DATA.contains(text) || COMMA.contains(text), "{text}");
            assert_eq!(average(text), expected, "{text}");
        }
        assert_eq!(average("Item, Weight, Value\nA, 1, 10\nB, 3, 20"), 17.5);
        assert_eq!(average("| Homework | 90 | 30% |\n| Exam | 80 | 70% |"), 83.0);
        assert_eq!(average("1e6 1; $5".split(';').next().unwrap()), 1e6);
        for text in ["45/50 30", "90 3 credits", "Total 90 30", "90% 1; 0.9 1", "(90) 1", "[[90, 30]]", "A 3", "100 $12.50; 50 $10", "1,500", "a, 1, 2, 3", "90", "Homework 90 30% Exam 80 70%", "Name, Score, Max\nQuiz, 18, 20"] {
            assert!(call(json!({ "data": text })).is_err(), "{text}");
        }
        assert!(DATA.contains(&format!("At most {} items, {} characters", core::MAX_ITEMS, core::MAX_CHARS)));
        assert!(DECIMALS.contains(&format!("from 0 to {}", core::MAX_DECIMALS)));
        assert_eq!(core::MAX_LISTED, 100);
    }

    #[test]
    fn options_and_wrong_types() {
        let with = |key: &str, value: Value| {
            let mut args = json!({ "data": "30 90; 70 80.125" });
            args[key] = value;
            args
        };
        // 0.3 × 90 + 0.7 × 80.125 = 83.0875, worked by hand.
        let ordered = |decimals: Value| {
            let mut args = with("order", json!("weight-first"));
            args["decimals"] = decimals;
            call(args)
        };
        for (decimals, text) in [(json!(2), "83.09"), (json!("2"), "83.09"), (json!(0), "83"), (json!(6), "83.087500"), (json!(""), "83.0875"), (Value::Null, "83.0875")] {
            assert_eq!(ordered(decimals.clone()).unwrap()["text"], text, "{decimals}");
        }
        for bad in [json!(-1), json!(16), json!(2.5), json!("abc"), json!(true), json!([2])] {
            let error = ordered(bad.clone()).unwrap_err();
            assert!(error.contains("decimals must be a whole number from 0 to 15"), "{bad}: {error}");
        }
        assert!(call(with("order", json!("first"))).unwrap_err().contains("order must be auto, value-first or weight-first"));
        assert!(call(with("comma", json!("dot"))).unwrap_err().contains("comma must be auto"));
        assert!(call(with("weights", json!("1"))).unwrap_err().contains("unknown field `weights`"));
        assert!(call(json!({ "data": [[90, 30]] })).unwrap_err().contains("data must be text"));
        assert!(call(json!({})).unwrap_err().contains("missing field `data`"));
    }
}
