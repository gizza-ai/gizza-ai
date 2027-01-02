//! Browser-facing wasm-bindgen wrapper for /tools/sleep-cycle-calc/.
use gizza_ai_sleep_cycle_calc_core::{calculate, Input};
use wasm_bindgen::prelude::*;

fn page(i: Input) -> Result<String, String> {
    // Not filled in yet: show nothing instead of an error.
    if i.wake_time.trim().is_empty() && i.bedtime.trim().is_empty() {
        return Ok(String::new());
    }
    calculate(&i).map(|a| a.report()).map_err(labels)
}

/// The messages name parameters; visitors see labels.
fn labels(error: String) -> String {
    for (name, label) in [("wake_time: ", "Wake up at: "), ("bedtime: ", "Go to bed at: "), ("cycle_length: ", "Length of a sleep cycle: "), ("fall_asleep: ", "Time to fall asleep: ")] {
        if let Some(rest) = error.strip_prefix(name) {
            return format!("{label}{rest}");
        }
    }
    error.replace("wake_time and bedtime", "\"Wake up at\" and \"Go to bed at\"")
}

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(wake_time: &str, bedtime: &str, cycle_length: &str, fall_asleep: &str) -> Result<String, JsValue> {
    page(Input { wake_time, bedtime, cycle_length, fall_asleep }).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        let empty = Input { cycle_length: "90", fall_asleep: "15", ..Default::default() };
        assert_eq!(page(empty), Ok(String::new()));
        assert!(page(Input { wake_time: "06:30", ..empty }).unwrap().starts_with("To wake up at 06:30 (6:30 AM), be in bed by 21:15"));
        assert!(page(Input { bedtime: "now", ..empty }).unwrap_err().starts_with("Go to bed at: this tool has no clock"));
        assert!(page(Input { bedtime: "23:00", wake_time: "06:30", ..empty }).unwrap_err().starts_with("Both \"Wake up at\" and \"Go to bed at\" are filled in."));
    }
}
