//! Browser-facing wasm-bindgen wrapper for /tools/chmod-calculator/.
use gizza_ai_chmod_calculator_core::{convert, mode_bits, with_bits, Input};
use wasm_bindgen::prelude::*;

/// The fields in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(mode: &str, change: &str, file_type: &str, umask: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if mode.trim().is_empty() && change.trim().is_empty() {
        return Ok(String::new());
    }
    convert(&Input { mode, change, file_type, umask }).map(|p| p.report()).map_err(|e| JsValue::from_str(&e))
}

/// For the tick boxes: the bits of a mode, or -1 if it cannot be read.
#[wasm_bindgen]
pub fn bits_of(mode: &str, umask: &str) -> i32 {
    mode_bits(mode, umask).map_or(-1, |bits| bits as i32)
}

/// For the tick boxes: the mode with other bits, written the same way.
#[wasm_bindgen]
pub fn mode_with(mode: &str, bits: u32) -> String {
    with_bits(mode, bits)
}
