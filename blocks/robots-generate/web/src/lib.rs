//! Browser-facing wasm-bindgen wrapper for /tools/robots-generate/.
use gizza_ai_robots_generate_core::{generate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text, in the order of page/meta.toml. JSON for page/custom.js.
#[wasm_bindgen]
pub fn run(disallow: &str, allow: &str, sitemaps: &str, user_agent: &str, crawl_delay: &str, block_crawlers: &str, groups: &str) -> Result<String, JsValue> {
    let input = Input { disallow, allow, sitemaps, user_agent, crawl_delay, block_crawlers, groups };
    let robots = generate(&input).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&robots).map_err(|e| JsValue::from_str(&e.to_string()))
}
