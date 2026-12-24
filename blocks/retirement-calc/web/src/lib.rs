//! Browser-facing wasm-bindgen wrapper for /tools/retirement-calc/.
use gizza_ai_retirement_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    current_age: &str,
    retirement_age: &str,
    current_savings: &str,
    contribution: &str,
    contribution_frequency: &str,
    contribution_growth: &str,
    annual_return: &str,
    inflation: &str,
    withdrawal_rate: &str,
    desired_income: &str,
    retirement_return: &str,
    plan_to_age: &str,
    compounding: &str,
    schedule: &str,
) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    let blank = |s: &str| s.trim().is_empty();
    if blank(current_age) || blank(retirement_age) || (blank(current_savings) && blank(contribution) && blank(desired_income)) {
        return Ok(String::new());
    }
    let input = Input {
        current_age,
        retirement_age,
        current_savings,
        contribution,
        contribution_frequency,
        contribution_growth,
        annual_return,
        inflation,
        withdrawal_rate,
        desired_income,
        retirement_return,
        plan_to_age,
        compounding,
        schedule,
    };
    calculate(&input).map(|r| r.report().to_string()).map_err(|e| JsValue::from_str(&e))
}
