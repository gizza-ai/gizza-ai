//! Browser-facing wasm-bindgen wrapper for /tools/margin-markup-calculator/.
use gizza_ai_margin_markup_calculator_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The fields in the order of page/meta.toml.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(margin: &str, markup: &str, cost: &str, price: &str, profit: &str, tax_rate: &str, price_includes_tax: &str, discount: &str, decimals: &str) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if [cost, price, profit, margin, markup].iter().all(|s| s.trim().is_empty()) {
        return Ok(String::new());
    }
    calculate(&Input {
        cost: cost.into(),
        price: price.into(),
        profit: profit.into(),
        margin: margin.into(),
        markup: markup.into(),
        tax_rate: tax_rate.into(),
        price_includes_tax: price_includes_tax == "true",
        discount: discount.into(),
        decimals,
    })
    .map(|o| o.report())
    .map_err(|e| JsValue::from_str(&e))
}
