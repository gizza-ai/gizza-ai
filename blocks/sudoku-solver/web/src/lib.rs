//! Browser-facing wasm-bindgen wrapper for /tools/sudoku-solver/.
use gizza_ai_sudoku_solver_core as core;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(puzzle: &str, show: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if puzzle.trim().is_empty() {
        return Ok(String::new());
    }
    core::Show::parse(show).and_then(|s| Ok(core::solve(puzzle)?.text(s))).map_err(|e| JsValue::from_str(&e))
}

/// The 81 cells of the text, 0 for empty, so that page/custom.js can show them
/// in its grid without a parser of its own.
#[wasm_bindgen]
pub fn cells(puzzle: &str) -> Result<String, JsValue> {
    core::cells(puzzle).map_err(|e| JsValue::from_str(&e))
}
