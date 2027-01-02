//! Browser-facing wasm-bindgen wrapper for /tools/wavelength-convert/.
use gizza_ai_wavelength_convert_core::{convert, Input, Names};
use wasm_bindgen::prelude::*;

const LABELS: Names = ["Value", "\"Type of wave\"", "Refractive index", "\"The wavelength is measured in\"", "Speed of sound", "Air temperature"];

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(value: &str, wave: &str, refractive_index: &str, wavelength_in: &str, sound_speed: &str, air_temperature: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if value.trim().is_empty() {
        return Ok(String::new());
    }
    let input = Input { value, wave, refractive_index, wavelength_in, sound_speed, air_temperature };
    convert(&input, &LABELS).map(|c| c.report()).map_err(|e| JsValue::from_str(&e))
}
