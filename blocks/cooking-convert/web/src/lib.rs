//! Browser-facing wasm-bindgen wrapper for /tools/cooking-convert/.
use gizza_ai_cooking_convert_core::{convert, Options};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(input: &str, to: &str, measures: &str, grams_per_cup: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let own = match grams_per_cup.trim() {
        "" => None,
        text => Some(text.parse().unwrap_or(f64::NAN)), // refused by core with the range
    };
    // The messages name the parameter; visitors see its label.
    let label = |text: String| {
        text.replace("set grams_per_cup to", "fill in \"Your own weight per cup\" with")
            .replace("grams_per_cup", "\"Your own weight per cup\"")
    };
    Options::from_text(to, measures, own)
        .and_then(|options| convert(input, &options))
        .map(|output| label(output.report()))
        .map_err(|e| JsValue::from_str(&label(e)))
}
