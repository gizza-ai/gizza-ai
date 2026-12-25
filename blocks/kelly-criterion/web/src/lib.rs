//! Browser-facing wasm-bindgen wrapper for /tools/kelly-criterion/.
use gizza_ai_kelly_criterion_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(text: &str) -> String {
    let mut text = text.to_string();
    for (format, label) in [("price", "Contract price"), ("decimal", "Decimal"), ("auto", "Recognize automatically")] {
        text = text.replace(&format!("set odds_format to {format}"), &format!("choose \"{label}\" in the list"));
    }
    text = text.replace("Set odds_format to gain_loss for that, or to auto", "Choose \"Recognize automatically\" in the list");
    for (name, label) in [("win_probability", "Your chance of winning"), ("odds", "Odds"), ("bankroll", "Bankroll"), ("kelly_fraction", "Part of full Kelly")] {
        // An error starts with the name, and so does a note in the list.
        for end in [": ", " is "] {
            if let Some(rest) = text.strip_prefix(&format!("{name}{end}")) {
                text = format!("{label}{end}{rest}");
            }
        }
        text = text.replace(&format!("\n- {name}: "), &format!("\n- {label}: "));
    }
    text
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(
    win_probability: &str,
    odds: &str,
    odds_format: &str,
    bankroll: &str,
    kelly_fraction: &str,
) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if win_probability.trim().is_empty() || odds.trim().is_empty() {
        return Ok(String::new());
    }
    let input = Input { win_probability, odds, odds_format, bankroll, kelly_fraction };
    calculate(&input).map(|r| labels(r.report())).map_err(|e| JsValue::from_str(&labels(&e)))
}
