//! Browser-facing wasm-bindgen wrapper for /tools/time-duration-calculator/.
use gizza_ai_time_duration_calculator_core::{calculate, Format, Mode};
use wasm_bindgen::prelude::*;

fn page(expression: &str, mode: &str, colon_format: &str) -> Result<String, String> {
    // Not filled in yet: show nothing instead of an error.
    if expression.trim().is_empty() {
        return Ok(String::new());
    }
    let report = calculate(expression, Mode::read(mode)?, Format::read(colon_format)?).map(|a| a.report());
    report.map(|r| labels(&r)).map_err(|e| labels(&e))
}

/// The messages name parameters; visitors see labels.
fn labels(text: &str) -> String {
    let text = text.strip_prefix("expression: ").map_or(text.to_string(), |rest| {
        let mut c = rest.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    });
    text.replace(" (colon_format)", "")
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(expression: &str, mode: &str, colon_format: &str) -> Result<String, JsValue> {
    page(expression, mode, colon_format).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        assert_eq!(page(" ", "auto", "h:mm"), Ok(String::new()));
        let r = page("1:30 + 2:45", "auto", "h:mm").unwrap();
        assert!(r.starts_with("Result: 4:15:00") && r.contains("set the colon format to mm:ss") && !r.contains("colon_format"));
        assert!(page("7:45\n8:3O", "auto", "h:mm").unwrap_err().starts_with("Line 2: "));
    }
}
