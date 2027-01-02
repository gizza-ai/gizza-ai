//! Browser-facing wasm-bindgen wrapper for /tools/bowling-score-calculator/.
use gizza_ai_bowling_score_calculator_core::score;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(games: &str) -> Result<String, JsValue> {
    if games.trim().is_empty() {
        return Ok(String::new());
    }
    score(games).map(|sheet| sheet.report()).map_err(|e| JsValue::from_str(&e))
}
