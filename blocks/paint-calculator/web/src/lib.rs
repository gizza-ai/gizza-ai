//! Browser-facing wasm-bindgen wrapper for /tools/paint-calculator/.
use gizza_ai_paint_calculator_core::{calculate, number, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters and values; visitors see labels.
fn labels(text: &str) -> String {
    let mut text = text.to_string();
    for (name, label) in [
        ("set surface to walls", "choose \"Single walls\" at the top"),
        ("set surface to room", "choose \"A whole room\" at the top"),
        ("With surface walls, set ceiling to none", "For single walls, choose \"Walls only\" under Ceiling"),
    ] {
        text = text.replace(name, label);
    }
    for (name, label) in [
        ("size", "Size"),
        ("doors and windows", "Doors and windows"),
        ("doors", "Doors"),
        ("windows", "Windows"),
        ("ceiling", "Ceiling"),
        ("coats", "Coats"),
        ("coverage", "Coverage"),
        ("can_size", "Can size"),
        ("extra_percent", "Extra"),
    ] {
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
#[allow(clippy::too_many_arguments)]
pub fn run(surface: &str, size: &str, doors: &str, windows: &str, ceiling: &str, coats: &str, coverage: &str, can_size: &str, extra_percent: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if size.trim().is_empty() {
        return Ok(String::new());
    }
    let input = Input { surface, size, doors, windows, ceiling, coats: number(coats), coverage, can_size, extra_percent: number(extra_percent) };
    match calculate(&input) {
        Ok(r) => Ok(r.report().lines().map(|l| l.strip_prefix("- ").map_or_else(|| l.to_string(), |n| format!("- {}", labels(n)))).collect::<Vec<_>>().join("\n")),
        Err(e) => Err(JsValue::from_str(&labels(&e))),
    }
}
