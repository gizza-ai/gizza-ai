//! Browser-facing wasm-bindgen wrapper for /tools/probability-calc/.
//! The page passes every field as a string, in the order of page/meta.toml, and
//! shows only the fields that the chosen distribution and question use.
use gizza_ai_probability_calc_core::{calculate, Input, Report};
use wasm_bindgen::prelude::*;

/// The names of the fields in use, separated by spaces.
#[wasm_bindgen]
pub fn fields(distribution: &str, find: &str) -> String {
    gizza_ai_probability_calc_core::fields(distribution, find).join(" ")
}

/// None while neither a value nor a probability has been entered.
fn report(mut i: Input) -> Result<Option<Report>, JsValue> {
    let used = gizza_ai_probability_calc_core::fields(i.distribution, i.find);
    // Fields that are hidden may still hold text from an earlier choice.
    for (name, field) in [
        ("x", &mut i.x),
        ("x2", &mut i.x2),
        ("probability", &mut i.probability),
        ("mean", &mut i.mean),
        ("sd", &mut i.sd),
        ("n", &mut i.n),
        ("p", &mut i.p),
        ("df", &mut i.df),
        ("df2", &mut i.df2),
    ] {
        if !used.contains(&name) {
            *field = "";
        }
    }
    if [i.x, i.x2, i.probability].iter().all(|t| t.trim().is_empty()) {
        return Ok(None);
    }
    calculate(&i).map(Some).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(distribution: &str, find: &str, x: &str, x2: &str, probability: &str, mean: &str, sd: &str, n: &str, p: &str, df: &str, df2: &str) -> Result<String, JsValue> {
    let r = report(Input { distribution, find, x, x2, probability, mean, sd, n, p, df, df2 })?;
    Ok(r.map_or(String::new(), |r| r.text()))
}

/// The distribution as SVG, for page/custom.js.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn picture(distribution: &str, find: &str, x: &str, x2: &str, probability: &str, mean: &str, sd: &str, n: &str, p: &str, df: &str, df2: &str) -> Result<String, JsValue> {
    let r = report(Input { distribution, find, x, x2, probability, mean, sd, n, p, df, df2 })?;
    Ok(r.map_or(String::new(), |r| r.svg()))
}
