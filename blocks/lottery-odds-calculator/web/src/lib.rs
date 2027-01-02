//! Browser-facing wasm-bindgen wrapper for /tools/lottery-odds-calculator/.
use gizza_ai_lottery_odds_calculator_core::{calculate, filled, Problem};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(main: &str, bonus: &str, extra: &str, paying: &str) -> Result<String, JsValue> {
    if [main, bonus, extra, paying].iter().all(|s| !filled(s)) {
        return Ok(String::new());
    }
    match calculate(main, bonus, extra, paying) {
        Ok(odds) => Ok(odds.report()),
        // The fields are still being filled in: say what comes next, but not as an error.
        Err(Problem::Missing(m)) => Ok(m),
        Err(Problem::Invalid(m)) => Err(JsValue::from_str(&m)),
    }
}
