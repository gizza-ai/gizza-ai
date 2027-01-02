//! Browser-facing wasm-bindgen wrapper for /tools/home-affordability/.
use gizza_ai_home_affordability_core::{calculate, missing, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(income: &str, monthly_debts: &str, down_payment: &str, interest_rate: &str, loan_term: &str, property_tax: &str, home_insurance: &str, hoa_fees: &str, pmi_rate: &str, front_end_limit: &str, back_end_limit: &str) -> Result<String, JsValue> {
    // Nothing filled in yet: show nothing.
    if [income, down_payment, interest_rate].iter().all(|t| t.trim().is_empty()) {
        return Ok(String::new());
    }
    let input = Input { income, monthly_debts, down_payment, interest_rate, loan_term, property_tax, home_insurance, hoa_fees, pmi_rate, front_end_limit, back_end_limit };
    // Half filled in is not an error yet.
    if let Some(text) = missing(&input) {
        return Ok(text);
    }
    calculate(&input).map(|r| r.report()).map_err(|e| JsValue::from_str(&e))
}
