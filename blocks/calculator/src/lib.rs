//! gizza-ai/calculator — evaluates math expressions.
//!
//! Thin chat-skill wrapper around `gizza-ai-calculator-core`. The chat schema is
//! derived from `descriptor()` (single source — shared shape across chat + CLI);
//! the handler returns `{ "result": <number> }`. When a reader of that number may
//! show wrong digits, `_for_llm` holds the result as text, which the CLI and MCP
//! print instead (see `run`).
//! No host calls — runs entirely inside the WASM sandbox.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{Input, Param, SkillError, SkillResultExt, ToolDescriptor};
use serde::Deserialize;
use wafer_sdk::*;

#[derive(Deserialize)]
struct Args {
    expr: String,
}

fn run(body: &[u8]) -> Result<Vec<u8>, SkillError> {
    let args: Args = serde_json::from_slice(body).invalid_args("calculator")?;
    let answer =
        gizza_ai_calculator_core::calculate(&args.expr).map_err(SkillError::InvalidArgs)?;
    let mut response = serde_json::json!({ "result": answer.value });
    // The CLI prints `result` through an i64, which stops at 2^63, and serde_json
    // reads some numbers of 16 or more digits one step off: 9007199254740991.0
    // comes back as 9007199254740990.
    let read_back = serde_json::from_str::<f64>(&response["result"].to_string()).ok();
    if answer.exceeds_f64_digits() || read_back != Some(answer.value) {
        response["_for_llm"] = answer.text.into();
    }
    serde_json::to_vec(&response)
        .map_err(|e| SkillError::Serialize(format!("serialize result: {e}")))
}

/// Single-source param descriptor → chat schema (and CLI). See
/// docs/superpowers/specs/2026-06-19-gizza-shared-tool-abstraction-design.md.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None).param(
        Param::string("expr").required().describe(
            "Arithmetic expression to evaluate (e.g. '2+2*3', 'sqrt(16)', '3.14 * 2^2'). Operators: + - * / ^ (power) and % (remainder, not percent: write 50/100*200 for 50% of 200). Multiplication needs a *, as in 2*(3+4). Write 1000, not 1,000. Functions: sqrt, abs, exp, ln (natural logarithm; for base 10 use ln(x)/ln(10)), sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, asinh, acosh, atanh (angles in radians), floor, ceil, round, signum, min, max. Constants: pi, e.",
        ),
    )
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Calculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Evaluate an arithmetic expression.",
    skill(
        description = "Evaluate an arithmetic expression (e.g. '2+2*3'). Returns the numeric result.",
        parameters = schema_json()
    )
)]
impl Calculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run(&body) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(expr: &str) -> String {
        let body = serde_json::json!({ "expr": expr }).to_string();
        String::from_utf8(run(body.as_bytes()).unwrap()).unwrap()
    }

    #[test]
    fn ordinary_results_keep_their_shape() {
        assert_eq!(call("2+2*3"), r#"{"result":8.0}"#);
        assert_eq!(call("0.1+0.2"), r#"{"result":0.3}"#);
        assert_eq!(call("1/3"), r#"{"result":0.333333333333333}"#);
    }

    /// These were 0.0 and 1.0. Expected values: Python `fractions`; sgn(0) = 0.
    #[test]
    fn small_results_and_the_sign_of_zero_are_right() {
        assert_eq!(call("1.38e-23*(273+27)"), r#"{"result":4.14e-21}"#);
        assert_eq!(call("signum(0)"), r#"{"result":0.0}"#);
    }

    /// The CLI printed 9223372036854775807 for the results over 2^63, and
    /// 9007199254740990 for 2^53-1. Expected digits: Python integers.
    #[test]
    fn large_results_carry_their_digits_as_text() {
        for (expr, value, text) in [
            ("10^20", "1e+20", "100000000000000000000"),
            ("-10^20", "-1e+20", "-100000000000000000000"),
            ("20000000000*500000000", "1e+19", "10000000000000000000"),
            ("1e300", "1e+300", "1e+300"),
            ("2^53-1", "9007199254740991.0", "9007199254740991"),
        ] {
            let want = format!(r#"{{"_for_llm":"{text}","result":{value}}}"#);
            assert_eq!(call(expr), want);
        }
    }

    /// Migration safety: the descriptor-derived chat schema must match the
    /// pre-retrofit authored schema, so the LLM sees no drift. (to_schema_json
    /// emits `additionalProperties: false` uniformly, which calculator's
    /// authored schema already had — so this is an exact match.)
    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored: serde_json::Value = serde_json::from_str(
            r#"{
                "type": "object",
                "properties": {
                    "expr": { "type": "string", "description": "Arithmetic expression to evaluate (e.g. '2+2*3', 'sqrt(16)', '3.14 * 2^2'). Operators: + - * / ^ (power) and % (remainder, not percent: write 50/100*200 for 50% of 200). Multiplication needs a *, as in 2*(3+4). Write 1000, not 1,000. Functions: sqrt, abs, exp, ln (natural logarithm; for base 10 use ln(x)/ln(10)), sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, asinh, acosh, atanh (angles in radians), floor, ceil, round, signum, min, max. Constants: pi, e." }
                },
                "required": ["expr"],
                "additionalProperties": false
            }"#,
        )
        .unwrap();
        let derived: serde_json::Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }
}
