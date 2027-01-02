//! Browser-facing wasm-bindgen wrapper for /tools/color-mixer/.
use gizza_ai_color_mixer_core::{mix, steps_field, text, Mixed};
use wasm_bindgen::prelude::*;

fn from_fields(colors: &str, space: &str, steps: &str) -> Result<Mixed, String> {
    mix(colors, space, steps_field(steps)?)
}

#[wasm_bindgen]
pub fn run(colors: &str, space: &str, steps: &str) -> Result<String, JsValue> {
    from_fields(colors, space, steps).map(|m| text(&m)).map_err(|e| JsValue::from_str(&e))
}

/// What the page draws for the same fields: one row per line, tab-separated. First the mix
/// (`mix`, hex), then `color` (hex, CSS text, share as typed) and `step` (hex, percent) rows.
/// Empty if the fields give an error.
#[wasm_bindgen]
pub fn swatches(colors: &str, space: &str, steps: &str) -> String {
    let Ok(m) = from_fields(colors, space, steps) else { return String::new() };
    let mut rows = vec![format!("mix\t{}", m.hex)];
    rows.extend(m.colors.iter().map(|c| format!("color\t{}\t{}\t{}", c.hex, c.color, c.share)));
    rows.extend(m.steps.iter().map(|s| format!("step\t{}\t{}", s.hex, s.percent)));
    rows.join("\n")
}
