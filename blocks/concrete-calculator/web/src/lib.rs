//! Browser-facing wasm-bindgen wrapper for /tools/concrete-calculator/.
use gizza_ai_concrete_calculator_core::{calculate, number, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(text: &str) -> String {
    let mut text = text
        .replace("change shape to slab, footing or column", "choose Slab, Footing or Rectangular column in the list")
        .replace("change shape to round_column or round_slab", "choose Round column or Round slab in the list");
    for (name, label) in [("size", "Size"), ("quantity", "How many"), ("waste_percent", "Extra for waste"), ("bag_yield", "Yield per bag")] {
        for end in [": ", " is ", " has ", " must "] {
            if let Some(rest) = text.strip_prefix(&format!("{name}{end}")) {
                text = format!("{label}{end}{rest}");
            }
        }
    }
    text
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(shape: &str, size: &str, quantity: &str, waste_percent: &str, bag_size: &str, bag_yield: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if size.trim().is_empty() {
        return Ok(String::new());
    }
    let input = Input { shape, size, quantity: number(quantity), waste_percent: number(waste_percent), bag_size, bag_yield };
    calculate(&input).map(|r| r.report().to_string()).map_err(|e| JsValue::from_str(&labels(&e)))
}
