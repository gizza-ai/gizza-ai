//! Browser-facing wasm-bindgen wrapper for /tools/note-frequency-converter/.
use gizza_ai_note_frequency_converter_core::{convert, Options};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(input: &str, a4: &str, middle_c: &str, spelling: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let options = Options {
        a4: match a4.trim() {
            "" => 440.0,
            text => text.parse().map_err(|_| {
                JsValue::from_str("The A4 tuning must be a plain number with a point for decimals and no unit, such as 440 or 442.5.")
            })?,
        },
        middle_c: match middle_c {
            "" | "C4" => 4,
            "C3" => 3,
            "C5" => 5,
            _ => return Err(JsValue::from_str("Middle C must be C3, C4 or C5.")),
        },
        flats: spelling == "flats",
    };
    convert(input, &options)
        .map(|o| o.report(&options))
        // The messages name the parameter; visitors see its label.
        .map_err(|e| JsValue::from_str(&e.replacen("a4 must", "The A4 tuning must", 1).replacen("A4 tuning (a4)", "A4 tuning field", 1)))
}
