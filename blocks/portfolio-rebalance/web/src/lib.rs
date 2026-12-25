//! Browser-facing wasm-bindgen wrapper for /tools/portfolio-rebalance/.
use gizza_ai_portfolio_rebalance_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(text: &str) -> String {
    let mut text = text.to_string();
    for (from, to) in [
        ("With method cash_flow_only, enter the money", "To use only new money or a withdrawal, enter the amount"),
        ("or set method to buy_and_sell", "or choose \"Buy and sell\" in the list"),
        ("holdings and cash_flow use", "The holdings and the money to add or withdraw use"),
        ("or money to add in cash_flow", "or money to add"),
    ] {
        text = text.replace(from, to);
    }
    for (name, label) in [("holdings", "Holdings"), ("targets", "Target allocation"), ("cash_flow", "Money to add or withdraw")] {
        if let Some(rest) = text.strip_prefix(name).filter(|r| r.starts_with([':', ' '])) {
            // "holdings line 2: ..."
            let rest = rest.strip_prefix(" line").map_or(rest.to_string(), |r| format!(", line{r}"));
            text = format!("{label}{rest}");
        }
    }
    text
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(holdings: &str, targets: &str, cash_flow: &str, method: &str, whole_shares: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if holdings.trim().is_empty() || targets.trim().is_empty() && !holdings.contains('%') {
        return Ok(String::new());
    }
    let whole_shares = matches!(whole_shares, "true" | "1" | "on" | "yes");
    let input = Input { holdings, targets, cash_flow, method, whole_shares };
    calculate(&input).map(|r| r.report().to_string()).map_err(|e| JsValue::from_str(&labels(&e)))
}
