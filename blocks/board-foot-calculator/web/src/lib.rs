//! Browser-facing wasm-bindgen wrapper for /tools/board-foot-calculator/.
use gizza_ai_board_foot_calculator_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels.
fn labels(error: &str) -> String {
    for (name, label) in [("boards", "Boards"), ("price", "Price"), ("waste_percent", "Waste")] {
        if let Some(rest) = error.strip_prefix(name) {
            return format!("{label}{rest}");
        }
    }
    error.to_string()
}

fn page(input: &Input) -> Result<String, String> {
    // Not filled in yet: show nothing instead of an error.
    if input.boards.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(input).map(|o| o.report()).map_err(|e| labels(&e))
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(boards: &str, price: &str, waste_percent: &str) -> Result<String, JsValue> {
    page(&Input { boards, price, waste_percent }).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        let p = |boards, price, waste_percent| page(&Input { boards, price, waste_percent });
        assert_eq!(p("", "4", "10"), Ok(String::new()));
        assert!(p("2x4x8", "", "").unwrap().starts_with("Total: 5.333 board feet"));
        assert!(p("2x4x96", "", "").unwrap_err().starts_with("Boards: \"2x4x96\""));
        assert!(p("2x4x8", "4 5", "").unwrap_err().starts_with("Price: "));
        assert!(p("2x4x8", "", "0.1").unwrap_err().starts_with("Waste: "));
    }
}
