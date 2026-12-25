//! Browser-facing wasm-bindgen wrapper for /tools/vlsm-subnet-planner/.
use gizza_ai_vlsm_subnet_planner_core::{plan, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(network: &str, hosts: &str, spare_percent: &str, use_31: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if network.trim().is_empty() || hosts.trim().is_empty() {
        return Ok(String::new());
    }
    let spare = match spare_percent.trim() {
        "" => Ok(0.0),
        text => text.parse().map_err(|_| JsValue::from_str("Spare addresses must be a whole number from 0 to 1000, such as 20 for 20%.")),
    }?;
    let input = Input { network, hosts, spare_percent: spare, use_31: matches!(use_31, "true" | "1" | "on" | "yes") };
    // The messages name parameters; visitors see labels.
    plan(&input).map(|p| p.report()).map_err(|e| JsValue::from_str(&e.replacen("spare_percent", "Spare addresses", 1)))
}
