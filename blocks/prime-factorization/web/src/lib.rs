//! Browser-facing wasm-bindgen wrapper for /tools/prime-factorization/.
use gizza_ai_prime_factorization_core::{factorize, DEFAULT_DIVISORS};
use wasm_bindgen::prelude::*;

/// `max_divisors` arrives as a number, or as text the page could not read as one; a
/// blank field is "" and means the default. A plain f64 would turn "" into 0.
#[wasm_bindgen]
pub fn run(number: &str, max_divisors: JsValue) -> Result<String, JsValue> {
    // Nothing entered yet: show nothing instead of an error.
    if number.trim().is_empty() {
        return Ok(String::new());
    }
    let max = match (max_divisors.as_f64(), max_divisors.as_string()) {
        (Some(n), _) => n,
        (None, Some(s)) if s.trim().is_empty() => DEFAULT_DIVISORS,
        (None, Some(s)) => s.trim().parse().unwrap_or(f64::NAN),
        (None, None) => DEFAULT_DIVISORS,
    };
    factorize(number, max).map(|f| f.report()).map_err(|e| JsValue::from_str(&e))
}
