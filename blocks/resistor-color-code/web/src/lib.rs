//! Browser-facing wasm-bindgen wrapper for /tools/resistor-color-code/.
//! The page passes every field as a string, in the order of page/meta.toml.
use gizza_ai_resistor_color_code_core::{run as calculate, Input, Role, COLORS};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(bands: &str, value: &str, band_count: &str, tolerance: &str, tempco: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if bands.trim().is_empty() && value.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(&Input {
        bands: bands.into(),
        value: value.into(),
        band_count: band_count.into(),
        tolerance: tolerance.into(),
        tempco: tempco.into(),
    })
    .map(|r| r.text())
    .map_err(|e| JsValue::from_str(&e))
}

/// The picture for a list of band colors.
#[wasm_bindgen]
pub fn picture(bands: &str) -> Result<String, JsValue> {
    calculate(&Input { bands: bands.into(), ..Default::default() }).map(|r| r.svg()).map_err(|e| JsValue::from_str(&e))
}

/// What page/custom.js needs for its color picker: one line per band, holding the
/// job of the band and then every possible color as name|shade|meaning, all
/// separated by tabs.
#[wasm_bindgen]
pub fn choices(bands: usize) -> String {
    let line = |role: &Role| {
        let colors = COLORS.iter().filter_map(|c| Some(format!("\t{}|{}|{}", c.name, c.css, role.meaning(c)?)));
        role.name().to_string() + &colors.collect::<String>()
    };
    Role::layout(bands).iter().map(line).collect::<Vec<_>>().join("\n")
}
