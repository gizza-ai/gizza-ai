//! gizza-ai/eigenvalue-calculator: eigenvalues and eigenvectors of a square matrix.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_eigenvalue_calculator_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    matrix: String,
    #[serde(default)]
    eigenvectors: Option<String>,
    #[serde(default)]
    digits: Option<f64>,
}

#[derive(Serialize)]
struct Eigenvalue {
    value: String,
    re: f64,
    im: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    exact: Option<String>,
    rounded: bool,
    algebraic_multiplicity: usize,
    geometric_multiplicity: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    eigenvectors: Option<Vec<Vec<String>>>,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    all_real: bool,
    size: usize,
    matrix: Vec<Vec<String>>,
    eigenvalues: Vec<Eigenvalue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    eigenvector_scale: Option<String>,
    diagonalizable: String,
    symmetric: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    characteristic_polynomial: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    factored: Option<String>,
    trace: String,
    determinant: String,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::eigen(&a.matrix, a.eigenvectors.as_deref().unwrap_or(""), a.digits).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        summary: r.summary(),
        all_real: r.complex_count == 0,
        diagonalizable: r.diagonalizable_text(),
        size: r.size,
        matrix: r.matrix,
        eigenvalues: r
            .eigenvalues
            .into_iter()
            .map(|e| Eigenvalue {
                value: e.value,
                re: e.re,
                im: e.im,
                exact: e.exact,
                rounded: !e.is_exact,
                algebraic_multiplicity: e.multiplicity,
                geometric_multiplicity: e.geometric,
                eigenvectors: e.vectors,
            })
            .collect(),
        eigenvector_scale: r.vector_scale,
        symmetric: r.symmetric,
        characteristic_polynomial: r.polynomial,
        factored: r.factored,
        trace: r.trace,
        determinant: r.determinant,
        notes: r.notes,
    })
}

const MATRIX: &str = "The square matrix, up to 20 × 20: \"4 1; 6 3\", one row per line, or a nested list such as [[4, 1], [6, 3]]. Separate entries in a row with spaces, commas or tabs. Entries are real numbers such as -6, 0.25, 1/3 or 2e-5 and are used exactly as typed, so 0.333 is not 1/3. Write decimals with a point and no thousands separators: a comma always separates entries, so \"1,500; 2,300\" is a 2 × 2 matrix. A space separates too: write the mixed number 1 1/2 as 3/2, and 1-2 as -1. LaTeX (bmatrix, pmatrix, matrix) and np.array(...) also work. Enter A itself, not A - λI. Not supported: complex entries, symbols, functions such as sqrt(2). At most 20000 characters; each number at most 30 significant digits and, unless 0, from 1e-50 to below 1e50 in size. Large matrices with long numbers are rejected: with whole numbers or the same number of decimals everywhere, 20 × 20 works up to about 22 digits per entry. Entries that differ a lot in size or have many different denominators count as longer.";
const EIGENVECTORS: &str = "How to scale the eigenvectors. simple (default): whole numbers without a common divisor and with a positive first nonzero entry if the eigenvalue is a whole number or fraction, otherwise, or if those numbers have more than 15 digits, the last nonzero entry is 1. unit: length 1 with a positive first nonzero entry, so it can differ from numpy.linalg.eig by a sign or a complex factor; eigenvectors of the same eigenvalue are at right angles to each other. none: only eigenvalues.";
const DIGITS: &str = "Significant digits for decimals, 2 to 15 (default 10). Whole numbers up to 25 digits are not rounded, and exact is never rounded.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("matrix").required().describe(MATRIX))
        .param(Param::enumv("eigenvectors", core::VECTORS).default(core::VECTORS[0]).describe(EIGENVECTORS))
        .param(
            Param::integer("digits")
                .default(core::DEFAULT_OUT_DIGITS)
                .min(f64::from(core::MIN_OUT_DIGITS))
                .max(f64::from(core::MAX_OUT_DIGITS))
                .describe(DIGITS),
        )
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct EigenvalueCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/eigenvalue-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Find the eigenvalues and eigenvectors of a square matrix, real or complex",
    skill(
        description = "Compute all eigenvalues and, unless switched off, the eigenvectors of a square matrix of real numbers up to 20 × 20. The calculation uses exact fractions, so repeated, zero, real and complex eigenvalues are certain and not affected by rounding. Returns summary (how many are real or complex), all_real, size, matrix (how the input was read; check it) and eigenvalues: real ones in ascending order, then conjugate pairs. Each has value (such as \"-0.5 + 0.8660254038i\"), re and im as numbers, exact (such as \"(-1 + i√3)/2\"; only for whole numbers, fractions and roots of quadratic factors, and only if it differs from value and has at most 60 characters), rounded, algebraic_multiplicity (each repeated eigenvalue is listed once), geometric_multiplicity (number of independent eigenvectors) and eigenvectors: a list of independent right eigenvectors v with A v = λ v, entries as text such as \"-0.5\" or \"1 - 2i\". A defective matrix has fewer independent eigenvectors than rows; diagonalizable then says so. An eigenvector is only fixed up to a factor; eigenvector_scale names the scale used. Also returns symmetric, characteristic_polynomial det(λI - A) and factored (left out if longer than 1000 characters), trace, determinant and notes. A matrix that is not square is an error. No left or generalized eigenvectors, no Jordan form.",
        parameters = schema_json()
    ),
)]
impl EigenvalueCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "eigenvalue-calculator", run) {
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
                "matrix": { "type": "string", "description": MATRIX },
                "eigenvectors": { "type": "string", "enum": ["simple", "unit", "none"], "default": "simple", "description": EIGENVECTORS },
                "digits": { "type": "integer", "minimum": 2, "maximum": 15, "default": 10, "description": DIGITS }
            },
            "required": ["matrix"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the ones core enforces.
    #[test]
    fn descriptions_state_the_real_limits() {
        assert!(MATRIX.contains(&format!("up to {0} × {0}:", core::MAX_SIZE)));
        assert!(MATRIX.contains(&format!("At most {} characters; each number at most {} significant digits", core::MAX_CHARS, core::MAX_DIGITS)));
        assert!(MATRIX.contains(&format!("from 1e-{e} to below 1e{e} in size", e = core::MAX_EXPONENT)));
        assert!(DIGITS.contains(&format!("{} to {} (default {})", core::MIN_OUT_DIGITS, core::MAX_OUT_DIGITS, core::DEFAULT_OUT_DIGITS)));
        assert_eq!(core::MAX_POLYNOMIAL_CHARS, 1000);
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "eigenvalue-calculator", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "matrix": "0 -1; 1 0" })).unwrap(),
            json!({
                "summary": "Both eigenvalues are complex: a conjugate pair.",
                "all_real": false,
                "size": 2,
                "matrix": [["0", "-1"], ["1", "0"]],
                "eigenvalues": [
                    { "value": "i", "re": 0.0, "im": 1.0, "rounded": false, "algebraic_multiplicity": 1, "geometric_multiplicity": 1, "eigenvectors": [["i", "1"]] },
                    { "value": "-i", "re": 0.0, "im": -1.0, "rounded": false, "algebraic_multiplicity": 1, "geometric_multiplicity": 1, "eigenvectors": [["-i", "1"]] }
                ],
                "eigenvector_scale": "the last nonzero entry is 1.",
                "diagonalizable": "yes with complex numbers, no with real numbers only",
                "symmetric": false,
                "characteristic_polynomial": "λ^2 + 1",
                "trace": "0",
                "determinant": "1",
                "notes": []
            })
        );
        let r = call(json!({ "matrix": "1 1; 1 0", "eigenvectors": "none", "digits": 4 })).unwrap();
        assert_eq!(r["eigenvalues"][1], json!({ "value": "1.618", "re": 1.618, "im": 0.0, "exact": "(1 + √5)/2", "rounded": true, "algebraic_multiplicity": 1, "geometric_multiplicity": 1 }));
        assert!(r.get("eigenvector_scale").is_none());
        assert!(call(json!({ "matrix": "1 2" })).unwrap_err().contains("only one row"));
        assert!(call(json!({ "matrix": "1", "digits": 16 })).unwrap_err().contains("from 2 to 15"));
        assert!(call(json!({ "matrix": "1", "eigenvectors": "left" })).unwrap_err().contains("simple, unit or none"));
        assert!(call(json!({ "matrix": "1", "size": 1 })).unwrap_err().contains("unknown field `size`"));
    }
}
