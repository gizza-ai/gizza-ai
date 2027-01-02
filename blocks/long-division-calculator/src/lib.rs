//! gizza-ai/long-division-calculator: long division with every step written out.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_long_division_calculator_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    problem: String,
    #[serde(default)]
    work_decimals: Option<f64>,
}

/// Numbers are text: they can have more digits than a JSON number keeps.
#[derive(Serialize)]
struct Resp {
    summary: String,
    dividend: String,
    divisor: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    quotient: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    remainder: Option<String>,
    decimal: String,
    repeats: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    repeating_digits: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    period_length: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    repeat_starts_at_decimal: Option<usize>,
    fraction: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    mixed_number: Option<String>,
    check: String,
    layout: String,
    steps: Vec<String>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::solve(&a.problem, a.work_decimals.unwrap_or(core::DEFAULT_WORK_DECIMALS as f64)).map_err(SkillError::InvalidArgs)?;
    let (quotient, remainder) = s.whole.unzip();
    Ok(Resp {
        summary: s.summary,
        dividend: s.dividend,
        divisor: s.divisor,
        quotient,
        remainder,
        decimal: s.decimal,
        repeats: s.repeat.is_some(),
        repeat_starts_at_decimal: s.repeat.as_ref().map(|r| r.after + 1),
        period_length: s.repeat.as_ref().and_then(|r| r.length),
        repeating_digits: s.repeat.and_then(|r| r.digits),
        fraction: s.fraction,
        mixed_number: s.mixed,
        check: s.check,
        layout: s.layout,
        steps: s.steps,
        notes: s.notes,
    })
}

const PROBLEM: &str = "Two numbers with one division sign. Dividend first: \"1234 / 5\", \"1234 ÷ 5\", \"1234 : 5\" or \"1234 divided by 5\". Divisor first: \"5)1234\", \"5 | 1234\" or \"5 into 1234\". \"|\", \"into\" and \":\" always get a note that says how they were read; \":\" is a division here, not a time or a ratio. Whole numbers or decimals, also negative (\"-17 / 5\"), of at most 30 digits each, including those after the decimal point. \"1,234\" is read as 1234, \"1.234\" as 1.234 and \"12,5\" as 12.5, each with a note. Refused: spaces inside a number (\"1 234 / 5\"), an unusual comma (\"2000,000\"), fractions (\"1/2 ÷ 3\", use fraction-calculator), units, sentences, more than two numbers, and 0 as the divisor. At most 200 characters.";
const WORK_DECIMALS: &str = "How many decimals the written work (layout and steps) goes on to: a whole number from 0 to 100, default 20. It ends earlier when nothing is left or the digits start to repeat, and a note says so when it stops before that. 0 stops at the remainder, for example for 1234 / 5 at 246 remainder 4. The dividend's own decimals are always used. It does not round or change the decimal result, which always has up to 200 decimals.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("problem").required().describe(PROBLEM))
        .param(Param::integer("work_decimals").default(core::DEFAULT_WORK_DECIMALS as u64).min(0.0).max(core::MAX_WORK_DECIMALS as f64).describe(WORK_DECIMALS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/long-division-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Divide two numbers by long division, with every step, the quotient and remainder, and the decimal with its repeating part.",
    skill(
        description = "Long division of two numbers with the work written out: each divide, multiply, subtract and bring down step, and the usual layout as text (show it in a monospaced block). Also gives the quotient and remainder (only for two whole numbers), the exact decimal result with the repeating part in brackets, the fraction in lowest terms, the mixed number and a check. Example: problem=\"1234 / 5\" gives 246 remainder 4, or 246.8. Example: problem=\"7 / 12\" gives 0.58(3), so 0.58333... Example: problem=\"12.5 / 0.25\" becomes 1250 ÷ 25 = 50. With a negative number the quotient is rounded toward 0: -17 / 5 is -3 remainder -2, and a note gives the other convention, -4 remainder 3. Decimals are cut off after 200, not rounded, and period_length then says how long the repeating part is; it is left out above 1,000,000,000 digits. Show the notes: they say how unclear input such as 1,234 or 12:30 was read. Not for polynomials, other number bases or fractions as input (use fraction-calculator).",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "long-division-calculator", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn call(body: Value) -> Result<Value, String> {
        let args: Args = serde_json::from_value(body).map_err(|e| e.to_string())?;
        run(args).map(|r| serde_json::to_value(r).unwrap()).map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn schema() {
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(schema["additionalProperties"], json!(false));
        assert_eq!(schema["required"], json!(["problem"]));
        let p = schema["properties"].as_object().unwrap();
        assert_eq!(p.len(), 2);
        assert_eq!((&p["work_decimals"]["default"], &p["work_decimals"]["minimum"], &p["work_decimals"]["maximum"]), (&json!(20), &json!(0), &json!(100)));
    }

    // The examples in the descriptions; values from Python's divmod and fractions.Fraction.
    #[test]
    fn described_examples() {
        let r = call(json!({ "problem": "1234 / 5" })).unwrap();
        assert_eq!((&r["quotient"], &r["remainder"], &r["decimal"], &r["repeats"], &r["mixed_number"]), (&json!("246"), &json!("4"), &json!("246.8"), &json!(false), &json!("246 4/5")));
        assert!(r.get("period_length").is_none());
        let r = call(json!({ "problem": "7 / 12", "work_decimals": 0 })).unwrap();
        assert_eq!((&r["decimal"], &r["repeating_digits"], &r["period_length"], &r["repeat_starts_at_decimal"]), (&json!("0.58(3)"), &json!("3"), &json!(1), &json!(3)));
        let r = call(json!({ "problem": "12.5 / 0.25" })).unwrap();
        assert_eq!(r["decimal"], "50");
        assert!(r.get("quotient").is_none() && r.get("remainder").is_none());
        let r = call(json!({ "problem": "-17 / 5" })).unwrap();
        assert_eq!((&r["quotient"], &r["remainder"]), (&json!("-3"), &json!("-2")));
        for problem in ["1234 : 5", "1234 divided by 5", "5)1234", "5 | 1234", "5 into 1234", "1,234 / 5"] {
            assert_eq!(call(json!({ "problem": problem })).unwrap()["quotient"], "246", "{problem}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "There is no division to do"),
            (json!({ "problem": "5 / 0" }), "The divisor is 0"),
            (json!({ "problem": "1 234 / 5" }), "has a space in it"),
            (json!({ "problem": "2000,000 / 5" }), "unusual place"),
            (json!({ "problem": "1/2 ÷ 3" }), "fraction-calculator"),
            (json!({ "problem": "1/3", "work_decimals": 101 }), "from 0 to 100"),
            (json!({ "dividend": "1", "divisor": "3" }), "unknown field `dividend`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
