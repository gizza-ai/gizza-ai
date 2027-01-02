//! Browser-facing wasm-bindgen wrapper for /tools/boolean-expression-simplifier/.
use gizza_ai_boolean_expression_simplifier_core::{report, simplify, Options};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(expression: &str, variables: &str, dont_cares: &str, single_letters: &str, notation: &str) -> Result<String, JsValue> {
    let single_letters = matches!(single_letters, "true" | "1" | "on" | "yes");
    simplify(expression, &Options { variables, dont_cares, single_letters, notation })
        .map(|s| report(&s))
        .map_err(|e| JsValue::from_str(&e))
}
