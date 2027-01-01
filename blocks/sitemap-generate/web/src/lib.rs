//! Browser-facing wasm-bindgen wrapper for /tools/sitemap-generate/.
use gizza_ai_sitemap_generate_core::{generate, Input, MAX_URLS_PER_FILE};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml. JSON for page/custom.js.
#[wasm_bindgen]
pub fn run(url_list: &str, lastmod: &str, changefreq: &str, priority: &str, sitemap_url: &str, max_urls: &str) -> Result<String, JsValue> {
    let max_urls = match max_urls.trim() {
        "" => MAX_URLS_PER_FILE,
        text => text.parse().unwrap_or(0),
    };
    let input = Input { url_list, lastmod, changefreq, priority, sitemap_url, max_urls };
    let sitemap = generate(&input).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&sitemap).map_err(|e| JsValue::from_str(&e.to_string()))
}
