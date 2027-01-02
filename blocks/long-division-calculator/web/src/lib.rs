//! Browser-facing wasm-bindgen wrapper for /tools/long-division-calculator/.
use gizza_ai_long_division_calculator_core::{solve, DEFAULT_WORK_DECIMALS};
use wasm_bindgen::prelude::*;

/// The texts name the parameter; visitors see its label.
fn page(problem: &str, work_decimals: f64) -> Result<String, String> {
    if problem.trim().is_empty() {
        return Ok(String::new());
    }
    // An empty field is the default.
    let decimals = if work_decimals.is_nan() { DEFAULT_WORK_DECIMALS as f64 } else { work_decimals };
    let label = |s: String| s.replace("work_decimals", "\"Decimals in the written work\"");
    solve(problem, decimals).map(|s| label(s.report())).map_err(label)
}

/// The fields in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(problem: &str, work_decimals: f64) -> Result<String, JsValue> {
    page(problem, work_decimals).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(page(" ", 20.0), Ok(String::new()));
        assert!(page("1/97", f64::NAN).unwrap().contains("set \"Decimals in the written work\" to 96."));
        assert!(page("1/97", 200.0).unwrap_err().starts_with("\"Decimals in the written work\": 200 is not possible."));
    }
}
