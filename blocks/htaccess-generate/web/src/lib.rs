//! Browser-facing wasm-bindgen wrapper for /tools/htaccess-generate/.
use gizza_ai_htaccess_generate_core::{generate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text ("true" for a checked box), in the order of page/meta.toml.
/// JSON for page/custom.js.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    force_https: &str, behind_proxy: &str, host: &str, domain: &str, redirects: &str, redirect_code: &str, error_pages: &str, spa_fallback: &str,
    cache_media: &str, cache_code: &str, compress: &str, block_ips: &str, allow_ips: &str, auth_file: &str, auth_name: &str, hide_listings: &str,
) -> Result<String, JsValue> {
    let on = |v: &str| matches!(v, "true" | "1" | "on" | "yes");
    let input = Input {
        force_https: on(force_https),
        behind_proxy: on(behind_proxy),
        host,
        domain,
        redirects,
        redirect_code,
        error_pages,
        spa_fallback,
        cache_media,
        cache_code,
        compress: on(compress),
        block_ips,
        allow_ips,
        auth_file,
        auth_name,
        hide_listings: on(hide_listings),
    };
    let result = generate(&input).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}
