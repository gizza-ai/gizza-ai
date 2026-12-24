//! Browser-facing wasm-bindgen wrapper for /tools/projectile-motion/.
//! The page passes every field as a string, in the order of page/meta.toml.
use gizza_ai_projectile_motion_core::{solve, Input, Solution};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(speed: &str, angle: &str, height: &str, landing_height: &str, distance: &str, gravity: &str, units: &str, table_points: &str) -> Result<String, JsValue> {
    let filled = [speed, angle, distance].iter().filter(|s| !s.trim().is_empty()).count();
    // Not filled in yet: show nothing instead of an error.
    if filled < 2 {
        return Ok(String::new());
    }
    calculate(&Input { speed, angle, height, landing_height, distance, gravity, units, table_points }).map(|s| s.report())
}

/// The path as SVG, for page/custom.js.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn picture(speed: &str, angle: &str, height: &str, landing_height: &str, distance: &str, gravity: &str, units: &str) -> Result<String, JsValue> {
    calculate(&Input { speed, angle, height, landing_height, distance, gravity, units, table_points: "" }).map(|s| s.svg())
}

fn calculate(input: &Input) -> Result<Solution, JsValue> {
    solve(input).map_err(|e| JsValue::from_str(&e))
}
