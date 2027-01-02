//! Browser-facing wasm-bindgen wrapper for /tools/area-under-curve/.
//! The page passes every field as text, in the order of page/meta.toml.
use gizza_ai_area_under_curve_core::{solve, Input};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    static PICTURE: RefCell<String> = const { RefCell::new(String::new()) };
}

#[wasm_bindgen]
pub fn run(function: &str, from: &str, to: &str, breaks: &str, data: &str) -> Result<String, JsValue> {
    PICTURE.with(|p| p.borrow_mut().clear());
    // Nothing entered yet: show nothing instead of an error.
    if [function, from, to, breaks, data].iter().all(|t| t.trim().is_empty()) {
        return Ok(String::new());
    }
    let s = solve(&Input { function, from, to, breaks, data }).map_err(|e| JsValue::from_str(&e))?;
    PICTURE.with(|p| *p.borrow_mut() = s.svg);
    Ok(s.report)
}

/// The plot of the last run as SVG, for page/custom.js.
#[wasm_bindgen]
pub fn picture() -> String {
    PICTURE.with(|p| p.borrow().clone())
}
