//! gizza-ai/derivative-calculator: symbolic derivatives with steps, higher orders and the value
//! at a point. Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_derivative_calculator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    expression: String,
    #[serde(default, deserialize_with = "text")]
    variable: String,
    #[serde(default = "first", deserialize_with = "whole")]
    order: u32,
    #[serde(default, deserialize_with = "point")]
    at: String,
}

fn first() -> u32 {
    1
}

fn single(v: &Value) -> Option<String> {
    match v {
        Value::Null => Some(String::new()),
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    single(&Value::deserialize(d)?).ok_or_else(|| serde::de::Error::custom("expression and variable must be text, such as \"x^3 * sin(x)\" and \"x\""))
}

/// 2, "2" and 2.0; everything else becomes 0, which the core refuses with a clear message.
fn whole<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    let v = Value::deserialize(d)?;
    if v.is_null() {
        return Ok(1);
    }
    let n = v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())).unwrap_or(0.0);
    Ok(if n.fract() == 0.0 && (1.0..=1e6).contains(&n) { n as u32 } else { 0 })
}

/// Agents often send 2 or {"x": 1, "y": 2} instead of text.
fn point<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let v = Value::deserialize(d)?;
    let out = match &v {
        Value::Object(o) => o.iter().map(|(k, v)| single(v).map(|v| format!("{k} = {v}"))).collect::<Option<Vec<_>>>().map(|p| p.join("; ")),
        other => single(other),
    };
    out.ok_or_else(|| serde::de::Error::custom("at must be text, such as \"2\", \"pi/6\" or \"x = 1, y = 2\""))
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::calculate(&core::Input { expression: &a.expression, variable: &a.variable, order: a.order, at: &a.at }).map_err(SkillError::InvalidArgs)
}

const EXPRESSION: &str = "The function to differentiate, such as \"x^3 * sin(x)\", \"(2x+1)/(x^2+3)\", \"e^(-x^2/2)\" or \"f(x) = x^x\"; only the function, without d/dx. At most 500 characters, 40 nested brackets, and 30 digits in a number. Write * between letters: \"xy\", \"x2\", \"ex\" and \"xsin(x)\" are errors, because they have more than one meaning; 2x, 2(x+1), x(x+1) and (x+1)(x-1) are products. e is 2.71828... and pi is 3.14159...; every other letter is a variable, and x and X are different. Longer names: Greek names such as theta, or an underscore, such as v_max or x_1. Functions: sqrt, cbrt, abs or |x|, exp, ln, log10, log2, log_3 (any base), sin, cos, tan, sec, csc, cot, sinh, cosh, tanh, sech, csch, coth, and the inverse of each, such as asin or arcsin and asinh. \"log(x)\" is an error, because it could be ln or base 10. sin^2(x) is sin(x)^2; \"sin^-1(x)\" is an error: write asin(x) or 1/sin(x). -x^2 is -(x^2), 2^x^2 is 2^(x^2), and x^2/3 is (x^2)/3; \"x^1/2\", \"e^2x\" and \"1/2x\" are errors, so use brackets. Angles are in radians. Decimals need a point; \"1,500\" is an error. No equations, integrals, factorials, or piecewise functions.";
const VARIABLE: &str = "The variable to differentiate with respect to, such as \"x\"; the other letters are constants. Optional if the expression has only one variable or contains x (then x is used, and a note says so). One variable only: for a mixed derivative, enter the result again with the second variable. A name given here, such as x2, can also be used in the expression.";
const ORDER: &str = "1 for the first derivative, 2 for the second, up to 10. Results can have at most 5000 characters; if a high order is longer, the error says which order still fits.";
const AT: &str = "Optional: the point where to calculate the derivative, such as \"2\", \"pi/6\" or, for several variables, \"x = 1, y = 2\". Values are numbers, also sqrt(2) or 1e-3, with a decimal point; \"1,5\" is an error. Variables without a value stay letters.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("expression").required().describe(EXPRESSION))
        .param(Param::string("variable").describe(VARIABLE))
        .param(Param::integer("order").default(1).min(1.0).max(f64::from(core::MAX_ORDER)).describe(ORDER))
        .param(Param::string("at").describe(AT))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct DerivativeCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/derivative-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Differentiate a function symbolically, with steps, higher orders and the value at a point",
    skill(
        description = "Find the derivative of a function with one or more variables, exactly and simplified, with the rules as steps. Returns derivative (can be entered again), notation (f'(x), f^(4)(x), or ∂f/∂x if there are other variables), read_as (how the expression was understood: check it), variable, order, steps (one line for each rule, each a correct derivative by itself, at most 40; the result of a step is left out if the line is longer than 400 characters), notes (read them: they say how unclear input was read), all_orders for an order above 1, and with at: point, exact, decimal (up to 12 significant digits, fewer if digits cancel), function (the value of the function itself) and problem. problem says why there is no derivative at the point; exact and decimal are then null. Calculations are with real numbers: x^(1/3) is the real cube root also for negative x, the derivative of abs(x) is abs(x)/x, and acot has values from 0 to pi. Simplified forms are not unique, so another program may write the same derivative differently. Not possible: integrals, limits, implicit differentiation, piecewise functions, and unknown functions such as f(g(x)).",
        parameters = schema_json()
    ),
)]
impl DerivativeCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "derivative-calculator", run) {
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
                "expression": { "type": "string", "description": EXPRESSION },
                "variable": { "type": "string", "description": VARIABLE },
                "order": { "type": "integer", "default": 1, "minimum": 1, "maximum": 10, "description": ORDER },
                "at": { "type": "string", "description": AT }
            },
            "required": ["expression"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "derivative-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// OpenStax, Calculus Volume 1, example 3.56: the velocity at pi/6 is -2.
    #[test]
    fn response() {
        let r = call(json!({ "expression": "sin(2t) + cos(3t)", "at": "pi/6" })).unwrap();
        assert_eq!(
            r,
            json!({
                "derivative": "2*cos(2*t) - 3*sin(3*t)",
                "notation": "f'(t)",
                "read_as": "sin(2*t) + cos(3*t)",
                "variable": "t",
                "order": 1,
                "at": { "point": "t = pi/6", "exact": "-2", "decimal": -2.0, "function": 0.866025403784 },
                "steps": r["steps"],
                "notes": ["Angles are in radians."]
            })
        );
        let r = call(json!({ "expression": "ln(x)", "at": "-1" })).unwrap();
        assert_eq!((&r["at"]["exact"], &r["at"]["decimal"], r["at"]["problem"].is_string()), (&Value::Null, &Value::Null, true));
    }

    #[test]
    fn other_json_types() {
        let value = |at: Value| call(json!({ "expression": "x^2*y", "variable": "x", "at": at })).map(|r| r["at"]["exact"].clone());
        assert_eq!(value(json!({ "x": 1, "y": 2 })).unwrap(), "4");
        assert_eq!(value(json!({ "x": "1/2", "y": 0.5 })).unwrap(), "0.5");
        assert_eq!(value(json!(3)).unwrap(), "6*y");
        assert!(value(json!([1, 2])).unwrap_err().contains("at must be text"));
        for (order, expected) in [(json!(2), "6*x"), (json!("2"), "6*x"), (json!(2.0), "6*x"), (json!(null), "3*x^2")] {
            assert_eq!(call(json!({ "expression": "x^3", "variable": null, "order": order })).unwrap()["derivative"], expected);
        }
        for order in [json!(0), json!(-1), json!(11), json!(1.5), json!("two"), json!(1e300)] {
            assert!(call(json!({ "expression": "x^3", "order": order })).unwrap_err().contains("from 1 to 10"), "{order}");
        }
        assert_eq!(call(json!({ "expression": 5 })).unwrap()["derivative"], "0");
        assert!(call(json!({ "expression": "x", "point": "2" })).unwrap_err().contains("unknown field `point`"));
        assert!(call(json!({})).unwrap_err().contains("expression"));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_NESTING, core::MAX_DIGITS, core::MAX_ORDER, core::MAX_RESULT, core::MAX_STEPS), (500, 40, 30, 10, 5000, 40));
        for (e, is_possible) in [
            ("x^3 * sin(x)", true), ("(2x+1)/(x^2+3)", true), ("e^(-x^2/2)", true), ("f(x) = x^x", true), ("2(x+1)", true), ("x(x+1)", true), ("(x+1)(x-1)", true),
            ("theta", true), ("v_max", true), ("x_1", true), ("|x|", true), ("log_3(x)", true), ("arcsin(x)", true), ("asinh(x)", true), ("sin^2(x)", true), ("2^x^2", true), ("x^2/3", true),
            ("xy", false), ("x2", false), ("ex", false), ("xsin(x)", false), ("log(x)", false), ("sin^-1(x)", false), ("x^1/2", false), ("e^2x", false), ("1/2x", false), ("1,500", false), ("x!", false), ("f(g(x))", false),
        ] {
            assert_eq!(call(json!({ "expression": e })).is_ok(), is_possible, "{e}");
        }
        for (at, is_possible) in [("2", true), ("pi/6", true), ("x = 1, y = 2", true), ("sqrt(2)", true), ("1e-3", true), ("1,5", false)] {
            assert_eq!(call(json!({ "expression": "x*y", "variable": "x", "at": at })).is_ok(), is_possible, "{at}");
        }
        for f in core::FUNCTIONS.split([',', ' ']).filter(|f| f.len() > 1 && EXPRESSION.contains(f)).filter(|f| !["such", "as", "and", "or", "with", "base", "the", "inverse", "of", "each", "hyperbolic", "log_b"].contains(f)) {
            assert!(call(json!({ "expression": format!("{f}(x)") })).is_ok(), "{f}");
        }
    }
}
