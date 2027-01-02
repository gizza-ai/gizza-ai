//! Browser-facing wasm-bindgen wrapper for /tools/correlation-calculator/.
//! Arguments in the order of page/meta.toml.
use gizza_ai_correlation_calculator_core::{solve, Input, DEFAULT_CONFIDENCE};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    static PLOT: RefCell<String> = const { RefCell::new(String::new()) };
}

#[wasm_bindgen]
pub fn run(data: &str, x: &str, y: &str, confidence: f64) -> Result<String, JsValue> {
    PLOT.with(|p| p.borrow_mut().clear());
    // Nothing entered yet: show nothing instead of an error.
    if [data, x, y].iter().all(|t| t.trim().is_empty()) {
        return Ok(String::new());
    }
    // An empty field arrives as NaN.
    let confidence = if confidence.is_nan() { DEFAULT_CONFIDENCE } else { confidence };
    let s = solve(&Input { data, x, y, confidence }).map_err(|e| JsValue::from_str(&e))?;
    PLOT.with(|p| *p.borrow_mut() = s.svg);
    Ok(s.report)
}

/// The scatter plot of the last run as SVG, for page/custom.js.
#[wasm_bindgen]
pub fn scatter_plot() -> String {
    PLOT.with(|p| p.borrow().clone())
}
