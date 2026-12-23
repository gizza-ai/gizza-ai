//! Browser-facing wasm-bindgen wrapper for /tools/significant-figures-rounder/.
use gizza_ai_significant_figures_rounder_core::{report, round_all, Options};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(input: &str, figures: f64, rounding: &str, notation: &str, comma: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let run = || {
        let options = Options::new(figures, rounding, notation, comma)?;
        Ok(report(&round_all(input, options)?, options))
    };
    run().map_err(|e: String| JsValue::from_str(&e))
}
