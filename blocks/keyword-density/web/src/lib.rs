//! Browser-facing wasm-bindgen wrapper for /tools/keyword-density/.
use gizza_ai_keyword_density_core::{analyze, number, Options};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(text: &str, keyword: &str, min_density: &str, max_density: &str, format: &str, language: &str, max_phrase: &str, min_count: &str, top: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if text.trim().is_empty() {
        return Ok(String::new());
    }
    let d = Options::default();
    let options = || -> Result<Options, String> {
        Ok(Options {
            format,
            language,
            min_density: number("min_density", min_density, d.min_density)?,
            max_density: number("max_density", max_density, d.max_density)?,
            max_phrase: number("max_phrase", max_phrase, d.max_phrase)?,
            min_count: number("min_count", min_count, d.min_count)?,
            top: number("top", top, d.top)?,
        })
    };
    options().and_then(|o| analyze(text, keyword, &o)).map(|a| a.report()).map_err(|e| JsValue::from_str(&e))
}
