//! Browser-facing wasm-bindgen wrapper for /tools/fuel-mix-calculator/.
use gizza_ai_fuel_mix_calculator_core::{calculate, missing, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters; visitors see labels and choices.
fn labels(error: &str) -> String {
    let text = error
        .replace("amount_is is fuel", "\"The amount is\" is set to fuel")
        .replace("amount_is is oil", "\"The amount is\" is set to oil")
        .replace("amount_is is mix", "\"The amount is\" is set to finished mix")
        .replace("Set amount_is to", "Set \"The amount is\" to")
        .replace("amount_is: ", "\"The amount is\": ");
    for (name, label) in [("ratio", "Ratio"), ("amount", "Amount")] {
        if let Some(rest) = text.strip_prefix(name) {
            return format!("{label}{rest}");
        }
    }
    text
}

fn page(input: &Input) -> Result<String, String> {
    // Not filled in yet: say what is next instead of an error.
    let text = missing(input).and_then(|m| match m {
        Some("amount") => Ok("Now enter an amount, such as 5 L or 1 US gal.".into()),
        Some("ratio") => Ok("Now enter the mix ratio from the engine's manual, such as 50:1.".into()),
        Some(_) => Ok(String::new()),
        None => calculate(input).map(|o| o.report()),
    });
    text.map_err(|e| labels(&e))
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(ratio: &str, amount: &str, amount_is: &str) -> Result<String, JsValue> {
    page(&Input { ratio, amount, amount_is }).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        let p = |ratio, amount, amount_is| page(&Input { ratio, amount, amount_is });
        assert_eq!(p("", "", "fuel"), Ok(String::new()));
        assert!(p("50:1", "", "fuel").unwrap().starts_with("Now enter an amount"));
        assert!(p("", "5 L", "fuel").unwrap().starts_with("Now enter the mix ratio"));
        assert!(p("5", "", "fuel").unwrap_err().starts_with("Ratio: \"5\" has no"));
        assert!(p("50:1", "5", "fuel").unwrap_err().starts_with("Amount: \"5\" has no unit"));
        assert_eq!(p("50:1", "5 L of oil", "fuel").unwrap_err(), "Amount: \"5 L of oil\" says oil, but \"The amount is\" is set to fuel. Set \"The amount is\" to oil, or leave the word out.");
    }
}
