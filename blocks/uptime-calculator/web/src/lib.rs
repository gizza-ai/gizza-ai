//! Browser-facing wasm-bindgen wrapper for /tools/uptime-calculator/.
use wasm_bindgen::prelude::*;

fn page(value: &str, mode: &str, period: &str, month_days: &str, year_days: &str) -> Result<String, String> {
    // Not filled in yet: show nothing instead of an error.
    if value.trim().is_empty() {
        return Ok(String::new());
    }
    gizza_ai_uptime_calculator_core::calculate(mode, value, period, month_days, year_days).map(|a| a.report())
}

/// The messages name parameters and modes; visitors see labels.
fn labels(error: String) -> String {
    let mut error = error;
    for (name, label) in [("value: ", ""), ("period: ", "Period: "), ("month_days: ", "Days in a month: "), ("year_days: ", "Days in a year: ")] {
        if let Some(rest) = error.strip_prefix(name) {
            error = format!("{label}{rest}");
            break;
        }
    }
    // Only in our own advice, which ends the message; the input is quoted before it.
    for (mode, label) in [
        ("hoose the mode series or parallel", "hoose \"Services in series\" or \"Services in parallel\""),
        ("hoose the mode downtime-to-availability", "hoose \"Availability from a downtime\""),
        ("hoose the mode availability-to-downtime", "hoose \"Allowed downtime from an availability\""),
    ] {
        error = error.replace(mode, label);
    }
    error
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(value: &str, mode: &str, period: &str, month_days: &str, year_days: &str) -> Result<String, JsValue> {
    page(value, mode, period, month_days, year_days).map_err(|e| JsValue::from_str(&labels(e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        assert_eq!(page(" ", "series", "", "", ""), Ok(String::new()));
        assert!(page("99.9%", "", "", "", "").unwrap().starts_with("99.9% availability allows 43 min 12 s"));
        assert!(labels(page("4h", "", "", "", "").unwrap_err()).ends_with("Choose \"Availability from a downtime\"."));
        assert!(labels(page("99.9%", "", "", "27", "").unwrap_err()).starts_with("Days in a month: \"27\""));
    }
}
