//! Browser-facing wasm-bindgen wrapper for /tools/primer-melting-temp/.
use gizza_ai_primer_melting_temp_core::{calculate, Conditions};
use wasm_bindgen::prelude::*;

const LABELS: [(&str, &str); 4] = [
    ("primer_nanomolar", "Primer concentration"),
    ("sodium_millimolar", "Na+ and K+"),
    ("magnesium_millimolar", "Mg2+"),
    ("dntp_millimolar", "dNTPs"),
];

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
pub fn run(sequence: &str, primer: &str, sodium: &str, magnesium: &str, dntp: &str) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if sequence.trim().is_empty() {
        return Ok(String::new());
    }
    let number = |label: &str, text: &str, default: f64| match text.trim() {
        "" => Ok(default),
        t => t.parse().map_err(|_| JsValue::from_str(&format!("{label} must be a plain number without a unit, with a point for decimals, such as 50 or 1.5."))),
    };
    let d = Conditions::default();
    let conditions = Conditions {
        primer: number(LABELS[0].1, primer, d.primer)?,
        sodium: number(LABELS[1].1, sodium, d.sodium)?,
        magnesium: number(LABELS[2].1, magnesium, d.magnesium)?,
        dntp: number(LABELS[3].1, dntp, d.dntp)?,
    };
    calculate(sequence, conditions).map(|o| o.report()).map_err(|mut e| {
        // The messages name the parameter; visitors see its label.
        for (name, label) in LABELS {
            e = e.replace(name, label);
        }
        JsValue::from_str(&e)
    })
}
