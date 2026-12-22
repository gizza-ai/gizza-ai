//! Browser-facing wasm-bindgen wrapper for /tools/roman-numeral-converter/.
use gizza_ai_roman_numeral_converter_core::{convert, report, Style};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(input: &str, large_numbers: &str, letter_case: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let run = || {
        let style = Style::new(large_numbers, letter_case)?;
        Ok(report(&convert(input, style)?, style))
    };
    run().map_err(|e: String| JsValue::from_str(&e))
}
