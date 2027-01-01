//! Browser-facing wasm-bindgen wrapper for /tools/kolmogorov-smirnov-test/.
use gizza_ai_kolmogorov_smirnov_test_core::{test, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    data: &str,
    compare_to: &str,
    data2: &str,
    mean: &str,
    sd: &str,
    min: &str,
    max: &str,
    rate: &str,
    alternative: &str,
    method: &str,
    alpha: &str,
    comma: &str,
) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if data.trim().is_empty() {
        return Ok(String::new());
    }
    test(&Input { data, compare_to, data2, mean, sd, min, max, rate, alternative, method, alpha, comma }).map(|o| o.report()).map_err(|e| JsValue::from_str(&e))
}
