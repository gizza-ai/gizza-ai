//! Browser-facing wasm-bindgen wrapper for /tools/root-finder/.
use gizza_ai_root_finder_core::{solve, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(equation: &str, from: &str, to: &str, method: &str, start: &str, tolerance: &str, angle: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if equation.trim().is_empty() {
        return Ok(String::new());
    }
    let tolerance = match tolerance.trim() {
        "" => None,
        // 0 is refused by the core, with the message for the tolerance.
        t => Some(t.parse().unwrap_or(0.0)),
    };
    solve(&Input { equation, from, to, method, start, tolerance, angle }).map(|a| a.report()).map_err(|e| JsValue::from_str(&e))
}
