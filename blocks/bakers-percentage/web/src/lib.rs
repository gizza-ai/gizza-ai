//! Browser-facing wasm-bindgen wrapper for /tools/bakers-percentage/.
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(recipe: &str, make: &str, starter_hydration: &str, starter_method: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if recipe.trim().is_empty() {
        return Ok(String::new());
    }
    let input = gizza_ai_bakers_percentage_core::Input { recipe, make, starter_hydration, starter_method };
    gizza_ai_bakers_percentage_core::calculate(&input).map(|o| o.text).map_err(|e| JsValue::from_str(&e))
}
