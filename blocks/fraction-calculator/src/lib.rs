//! gizza-ai/fraction-calculator: exact arithmetic with fractions and mixed numbers. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_fraction_calculator_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    expression: String,
    #[serde(default)]
    digits: Option<f64>,
    #[serde(default)]
    steps: Option<bool>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Resp {
    Value {
        read_as: String,
        fraction: String,
        numerator: String,
        denominator: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        mixed: Option<String>,
        decimal: String,
        decimal_exact: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        repeating: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        steps: Option<Vec<String>>,
        notes: Vec<String>,
    },
    Comparison {
        read_as: String,
        left: String,
        relation: &'static str,
        right: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        is_true: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        steps: Option<Vec<String>>,
        notes: Vec<String>,
    },
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::calculate(&a.expression, a.digits).map_err(SkillError::InvalidArgs)?;
    let steps = a.steps.unwrap_or(true).then_some(s.steps);
    Ok(match s.outcome {
        core::Outcome::Value(v) => Resp::Value {
            read_as: s.read_as,
            fraction: v.fraction,
            numerator: v.numerator,
            denominator: v.denominator,
            mixed: v.mixed,
            decimal: v.decimal,
            decimal_exact: v.decimal_exact,
            repeating: v.repeating,
            steps,
            notes: s.notes,
        },
        core::Outcome::Comparison(c) => Resp::Comparison {
            read_as: s.read_as,
            left: c.left,
            relation: c.relation,
            right: c.right,
            is_true: c.is_true,
            steps,
            notes: s.notes,
        },
    })
}

const EXPRESSION: &str = "One calculation, such as \"1 1/2 + 2/3\", \"(3/4 - 1/8) * 2\" or \"1/2 ÷ 3/4\", one fraction to simplify, such as \"18/24\", or one comparison, such as \"3/4 vs 5/7\" or \"3/4 >= 5/7\". Operators: + - * (also × or x) ÷ (also :) of ^ and parentheses. Write a mixed number with one space: 2 1/2; -2 1/2 is -(2 1/2). A fraction bar / between numbers binds tighter than ÷, so 6 ÷ 2/3 is 6 ÷ (2/3) = 9. Unclear input is rejected with a hint: chains such as 1/2/3 or 1/2 / 3/4 (use ÷ or parentheses), 2/3^2 and 16^1/2 (use parentheses), 2^3^2, multiplication without a sign such as 2(3/4), and 1,500 (write 1500; 1,234,567 is accepted). Decimals need a point and are exact: 0.75, 1e-3, and 0.1(6) for 0.1666... with 6 repeating. Characters such as ½ and ² work. A power that is not whole, such as (4/9)^(1/2), needs an exact result and a base that is not negative. Not supported: percent signs, variables, pi, sqrt, and lists. At most 2000 characters and 50 nested parentheses; numerators and denominators have at most 1000 digits, also in between.";
const DIGITS: &str = "Significant digits of the decimal value if it has to be rounded, 1 to 200 (default 12). Digits before the point are never rounded away. The fraction is always exact. A repeating decimal is also given with its repeating digits in parentheses if at most 100 digits repeat, after at most 100 others.";
const STEPS: &str = "Include the worked steps (default true). At most 100 steps; steps with numbers of more than 40 digits are left out, and a note says so.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("expression").required().describe(EXPRESSION))
        .param(
            Param::integer("digits")
                .default(core::DEFAULT_DIGITS)
                .min(f64::from(core::MIN_DIGITS))
                .max(f64::from(core::MAX_DIGITS))
                .describe(DIGITS),
        )
        .param(Param::boolean("steps").default(true).describe(STEPS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct FractionCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/fraction-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate exactly with fractions and mixed numbers, in lowest terms with steps",
    skill(
        description = "Calculate exactly with fractions, mixed numbers, whole numbers and decimals, simplify a fraction to lowest terms, or compare two values. Returns read_as (the expression with its grouping shown; check it), fraction in lowest terms such as \"13/6\", numerator and denominator as text because they can be long, mixed such as \"2 1/6\" (only if the value is beyond -1 and 1 and not whole), decimal with decimal_exact (false if rounded), repeating such as \"2.1(6)\" (digits in parentheses repeat; only if at most 100 digits repeat, after at most 100 others), steps, and notes on input that could be read in another way. A comparison returns left, relation (<, = or >), right and is_true (whether the typed statement holds; missing for vs) instead of a value.",
        parameters = schema_json()
    ),
)]
impl FractionCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "fraction-calculator", run) {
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
                "expression": { "type": "string", "description": EXPRESSION },
                "digits": { "type": "integer", "minimum": 1, "maximum": 200, "default": 12, "description": DIGITS },
                "steps": { "type": "boolean", "default": true, "description": STEPS }
            },
            "required": ["expression"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the ones core enforces.
    #[test]
    fn descriptions_state_the_real_limits() {
        assert!(EXPRESSION.contains(&format!("At most {} characters and {} nested", core::MAX_CHARS, core::MAX_NESTING)));
        assert!(EXPRESSION.contains(&format!("at most {} digits", core::MAX_NUMBER_DIGITS)));
        assert!(DIGITS.contains(&format!("{} to {} (default {})", core::MIN_DIGITS, core::MAX_DIGITS, core::DEFAULT_DIGITS)));
        assert!(STEPS.contains(&format!("At most {} steps; steps with numbers of more than {} digits", core::MAX_STEPS, core::MAX_STEP_DIGITS)));
        assert_eq!(core::MAX_PERIOD, 100);
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "fraction-calculator", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "expression": "1 1/2 + 2/3", "digits": 5 })).unwrap(),
            json!({
                "read_as": "1 1/2 + 2/3",
                "fraction": "13/6",
                "numerator": "13",
                "denominator": "6",
                "mixed": "2 1/6",
                "decimal": "2.1667",
                "decimal_exact": false,
                "repeating": "2.1(6)",
                "steps": ["1 1/2 = 3/2", "3/2 + 2/3 = 9/6 + 4/6 = 13/6"],
                "notes": []
            })
        );
        assert_eq!(
            call(json!({ "expression": "3/4 < 5/7", "steps": false })).unwrap(),
            json!({ "read_as": "3/4 < 5/7", "left": "3/4", "relation": ">", "right": "5/7", "is_true": false, "notes": [] })
        );
        assert!(call(json!({ "expression": "1/2", "digits": 201 })).unwrap_err().contains("from 1 to 200"));
        assert!(call(json!({ "expression": "1/2", "digit": 2 })).unwrap_err().contains("unknown field `digit`"));
        assert!(call(json!({ "expression": "1/2", "digits": null, "steps": null })).is_ok());
    }
}
