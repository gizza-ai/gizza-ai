//! gizza-ai/polynomial-roots: all real and complex roots of a polynomial. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_polynomial_roots_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    polynomial: String,
    #[serde(default)]
    order: Option<String>,
    #[serde(default)]
    digits: Option<f64>,
}

#[derive(Serialize)]
struct Root {
    value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    exact: Option<String>,
    re: f64,
    im: f64,
    multiplicity: usize,
    rounded: bool,
}

#[derive(Serialize)]
struct Resp {
    polynomial: String,
    degree: usize,
    real_roots: usize,
    complex_roots: usize,
    roots: Vec<Root>,
    #[serde(skip_serializing_if = "Option::is_none")]
    factored: Option<String>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::solve(&a.polynomial, a.order.as_deref().unwrap_or(""), a.digits).map_err(SkillError::InvalidArgs)?;
    let root = |r: core::Root| Root {
        value: r.value,
        exact: r.exact,
        re: r.re,
        im: r.im,
        multiplicity: r.multiplicity,
        rounded: !r.is_exact,
    };
    Ok(Resp {
        polynomial: s.polynomial,
        degree: s.degree,
        real_roots: s.real_count,
        complex_roots: s.complex_count,
        roots: s.roots.into_iter().map(root).collect(),
        factored: s.factored,
        notes: s.notes,
    })
}

const POLYNOMIAL: &str = "The coefficients from the highest power down to the constant, with 0 for every missing power: \"1, 0, -2, 5\" means x^3 - 2x + 5. Separate them with commas, spaces or semicolons. Each is a real number such as -6, 0.25, 1/3 or 2e-5; decimals need a point, and thousands separators are rejected. Or an expression in one variable, which is multiplied out: \"x^3 - 6x^2 = 6 - 11x\" or \"(x-1)^2(x+3)\". Coefficients are used exactly as written, so a rounded value such as 0.333 is not 1/3. Not supported: complex coefficients, the letters e, i and j as variables, names such as pi or sqrt, and division by the variable. Expressions with very many products are rejected. At most 5000 characters and degree 100; each number at most 50 significant digits and between 1e-150 and 1e150 in size.";
const ORDER: &str = "Order of a coefficient list: highest-first (default) starts with the highest power, lowest-first starts with the constant. Ignored for an expression.";
const DIGITS: &str = "Significant digits for roots that have to be rounded, 3 to 50 (default 10). Every digit shown is correct. The fields re and im hold about 17 digits at most; value holds all of them.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("polynomial").required().describe(POLYNOMIAL))
        .param(Param::enumv("order", ["highest-first", "lowest-first"]).default("highest-first").describe(ORDER))
        .param(
            Param::integer("digits")
                .default(core::DEFAULT_DIGITS)
                .min(f64::from(core::MIN_ROOT_DIGITS))
                .max(f64::from(core::MAX_ROOT_DIGITS))
                .describe(DIGITS),
        )
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct PolynomialRoots;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/polynomial-roots",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Find all real and complex roots of a polynomial, with multiplicity",
    skill(
        description = "Find all real and complex roots of a polynomial with real coefficients, up to degree 100, from a coefficient list or an expression. Also solves polynomial equations such as x^2 = 2x + 1. Returns polynomial (how the input was read; check it), degree, roots (real ones in ascending order, then conjugate pairs) and, if there is more than one factor, factored. Each root has value as text such as \"-0.5 + 0.8660254038i\", re, im, multiplicity, rounded (false if value is exact) and, where it is a fraction or comes from a quadratic factor, exact, such as (-1 + i√3)/2. real_roots and complex_roots count with multiplicity; complex_roots counts only the roots that are not real. Multiplicities are exact, not guessed from nearby values. The factored form splits off all linear and quadratic factors with rational coefficients; a remaining factor of degree 6 or more might split further. No radicals for other cubic or higher roots. Work is limited: high degrees with large coefficients can take several seconds, a note says if the search for exact forms stopped early, and roots that are extremely close together can give an error instead of a wrong answer.",
        parameters = schema_json()
    ),
)]
impl PolynomialRoots {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "polynomial-roots", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored = json!({
            "type": "object",
            "properties": {
                "polynomial": { "type": "string", "description": POLYNOMIAL },
                "order": { "type": "string", "enum": ["highest-first", "lowest-first"], "default": "highest-first", "description": ORDER },
                "digits": { "type": "integer", "minimum": 3, "maximum": 50, "default": 10, "description": DIGITS }
            },
            "required": ["polynomial"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the ones core enforces.
    #[test]
    fn descriptions_state_the_real_limits() {
        assert!(POLYNOMIAL.contains(&format!("At most {} characters and degree {};", core::MAX_CHARS, core::MAX_DEGREE)));
        assert!(POLYNOMIAL.contains(&format!("at most {} significant digits and between 1e-{e} and 1e{e}", core::MAX_DIGITS, e = core::MAX_EXPONENT)));
        assert!(DIGITS.contains(&format!("{} to {} (default {})", core::MIN_ROOT_DIGITS, core::MAX_ROOT_DIGITS, core::DEFAULT_DIGITS)));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "polynomial-roots", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "polynomial": "2, -5, 2" })).unwrap(),
            json!({
                "polynomial": "2x^2 - 5x + 2",
                "degree": 2,
                "real_roots": 2,
                "complex_roots": 0,
                "roots": [
                    { "value": "0.5", "exact": "1/2", "re": 0.5, "im": 0.0, "multiplicity": 1, "rounded": false },
                    { "value": "2", "re": 2.0, "im": 0.0, "multiplicity": 1, "rounded": false }
                ],
                "factored": "(2x - 1)(x - 2)",
                "notes": []
            })
        );
        assert!(call(json!({ "polynomial": "1, 0, 1", "digits": 2 })).unwrap_err().contains("from 3 to 50"));
        assert!(call(json!({ "polynomial": "1, 0, 1", "degree": 2 })).unwrap_err().contains("unknown field `degree`"));
        assert!(call(json!({ "polynomial": "1, 0, 1", "order": null, "digits": null })).is_ok());
    }
}
