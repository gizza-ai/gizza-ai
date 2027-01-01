//! Browser-facing wasm-bindgen wrapper for /tools/ip-in-cidr-checker/.
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(addresses: &str, networks: &str, match_mapped: &str) -> Result<String, JsValue> {
    // Not filled in yet: say what is missing instead of an error.
    match (addresses.trim().is_empty(), networks.trim().is_empty()) {
        (true, true) => return Ok(String::new()),
        (true, false) => return Ok("Now enter the IP addresses to test.".into()),
        (false, true) => return Ok("Now enter the networks to test against.".into()),
        _ => {}
    }
    gizza_ai_ip_in_cidr_checker_core::calculate(addresses, networks, match_mapped.trim() != "false")
        .map(|o| o.report())
        .map_err(|e| JsValue::from_str(&e))
}
