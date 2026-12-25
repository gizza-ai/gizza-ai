//! Browser-facing wasm-bindgen wrapper for /tools/text-to-braille/.
//! The page passes every field as a string, in the order of page/meta.toml.
use gizza_ai_text_to_braille_core::{translate, Braille, Format, Options, MAX_WIDTH, MIN_WIDTH};
use wasm_bindgen::prelude::*;

fn result(text: &str, format: &str, capitals: &str, cells_per_line: &str) -> Result<Braille, String> {
    let width = match cells_per_line.trim() {
        "" => 0,
        number => number.parse().map_err(|_| format!("Cells per line is \"{number}\". Use a whole number from {MIN_WIDTH} to {MAX_WIDTH}, or 0 to keep the lines of the text."))?,
    };
    let capitals = matches!(capitals, "" | "true" | "1" | "on" | "yes");
    translate(text, Options { format: Format::parse(format)?, capitals, width })
}

#[wasm_bindgen]
pub fn run(text: &str, format: &str, capitals: &str, cells_per_line: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if text.trim().is_empty() {
        return Ok(String::new());
    }
    result(text, format, capitals, cells_per_line).map(|b| b.braille).map_err(|e| JsValue::from_str(&e))
}

/// Notes and signs as JSON, for page/custom.js.
#[wasm_bindgen]
pub fn details(text: &str, format: &str, capitals: &str, cells_per_line: &str) -> Result<String, JsValue> {
    let braille = result(text, format, capitals, cells_per_line).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&(braille.notes, braille.signs)).map_err(|e| JsValue::from_str(&e.to_string()))
}
