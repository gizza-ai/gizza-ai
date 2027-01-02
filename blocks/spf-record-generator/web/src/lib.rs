//! Browser-facing wasm-bindgen wrapper for /tools/spf-record-generator/. The result is JSON;
//! page/custom.js puts it on the page.
use gizza_ai_spf_record_generator_core::{generate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    google_workspace: &str,
    microsoft_365: &str,
    includes: &str,
    use_mx: &str,
    use_a: &str,
    ip_addresses: &str,
    hosts: &str,
    domain: &str,
    ending: &str,
    existing_record: &str,
    redirect: &str,
    mode: &str,
) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    let fields = [google_workspace, microsoft_365, includes, use_mx, use_a, ip_addresses, hosts, domain, existing_record, redirect];
    if fields.iter().all(|f| matches!(f.trim(), "" | "false")) && matches!(ending, "" | "auto") && mode != "no_mail" {
        return Ok(String::new());
    }
    let input = Input { domain, use_a, use_mx, ip_addresses, hosts, google_workspace, microsoft_365, includes, redirect, ending, mode, existing_record };
    let output = generate(&input, true).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&output).map_err(|e| JsValue::from_str(&e.to_string()))
}
