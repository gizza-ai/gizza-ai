//! Browser-facing wasm-bindgen wrapper for /tools/csp-generate/.
use gizza_ai_csp_generate_core::{generate, Input};
use wasm_bindgen::prelude::*;

/// Every field as text ("true" for a checked box), in the order of page/meta.toml.
/// JSON for page/custom.js.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    default_src: &str, preset: &str, script_src: &str, style_src: &str, img_src: &str, font_src: &str, connect_src: &str, frame_src: &str,
    frame_ancestors: &str, form_action: &str, directives: &str, report_url: &str, report_only: &str,
) -> Result<String, JsValue> {
    let input = Input {
        preset,
        default_src,
        script_src,
        style_src,
        img_src,
        font_src,
        connect_src,
        frame_src,
        frame_ancestors,
        form_action,
        directives,
        report_url,
        report_only: matches!(report_only, "true" | "1" | "on" | "yes"),
    };
    let result = generate(&input).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}
