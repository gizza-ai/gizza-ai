//! gizza-ai/matrix-inverse: exact inverse of a square matrix, or proof that it is
//! singular. Thin wrapper: the chat schema is single-sourced from descriptor(); the
//! logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_matrix_inverse_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    matrix: String,
    #[serde(default)]
    digits: Option<f64>,
    #[serde(default)]
    steps: Option<bool>,
}

#[derive(Serialize)]
struct Step {
    operations: Vec<String>,
    augmented: Vec<Vec<String>>,
}

#[derive(Serialize)]
struct Resp {
    invertible: bool,
    size: usize,
    matrix: Vec<Vec<String>>,
    determinant: String,
    rank: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    inverse: Option<Vec<Vec<f64>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rounded: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inverse_exact: Option<Vec<Vec<String>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    condition_number: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    singular_because: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    steps: Option<Vec<Step>>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::invert(&a.matrix, a.digits, a.steps.unwrap_or(false)).map_err(SkillError::InvalidArgs)?;
    // The texts are plain decimal numbers that fit into an f64.
    let number = |t: &String| t.parse::<f64>().map_err(|e| SkillError::Serialize(format!("{t}: {e}")));
    let inverse = match &r.inverse {
        Some(rows) => Some(rows.iter().map(|row| row.iter().map(number).collect::<Result<Vec<f64>, _>>()).collect::<Result<Vec<_>, _>>()?),
        None => None,
    };
    Ok(Resp {
        invertible: inverse.is_some(),
        size: r.size,
        matrix: r.matrix,
        determinant: r.determinant,
        rank: r.rank,
        rounded: inverse.as_ref().map(|_| r.rounded),
        inverse,
        inverse_exact: r.exact,
        condition_number: r.condition.and_then(|c| c.parse().ok()).filter(|c: &f64| c.is_finite()),
        singular_because: r.dependency,
        steps: r.steps.map(|s| s.into_iter().map(|s| Step { operations: s.operations, augmented: s.matrix }).collect()),
        notes: r.notes,
    })
}

const MATRIX: &str = "The square matrix, up to 30 × 30: \"4 7; 2 6\", one row per line, or a nested list such as [[4, 7], [2, 6]]. Separate entries in a row with spaces, commas or tabs. Entries are real numbers such as -6, 0.25, 1/3 or 2e-5 and are used exactly as typed, so 0.333 is not 1/3. Write decimals with a point and no thousands separators: a comma always separates entries, so \"1,500; 2,300\" is a 2 × 2 matrix. A space separates too: write the mixed number 1 1/2 as 3/2, and 1-2 as -1. LaTeX (bmatrix, pmatrix, matrix) and np.array(...) also work. Not supported: complex numbers, symbols, functions such as sqrt(2). At most 20000 characters; each number at most 30 significant digits and, unless 0, from 1e-50 to below 1e50 in size. Large matrices whose entries have very many different denominators are rejected.";
const DIGITS: &str = "Significant digits for the decimal entries of the inverse, 2 to 15 (default 10). Whole numbers up to 15 digits are not rounded, and inverse_exact is never rounded.";
const STEPS: &str = "Also return the Gauss-Jordan elimination of [A | I] step by step (default false). Only up to 5 × 5; for larger matrices a note says that the steps are left out.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("matrix").required().describe(MATRIX))
        .param(
            Param::integer("digits")
                .default(core::DEFAULT_OUT_DIGITS)
                .min(f64::from(core::MIN_OUT_DIGITS))
                .max(f64::from(core::MAX_OUT_DIGITS))
                .describe(DIGITS),
        )
        .param(Param::boolean("steps").default(false).describe(STEPS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct MatrixInverse;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/matrix-inverse",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Invert a square matrix exactly, or show that it is singular",
    skill(
        description = "Compute the inverse of a square matrix of real numbers, up to 30 × 30, or report that it is singular. The calculation uses exact fractions, so invertible is certain and not a guess from a small determinant. Returns invertible, size, matrix (how the input was read; check it), determinant (exact, or rounded with a note if it is longer than 40 characters) and rank. If invertible: inverse (numbers, rounded to digits), rounded (false if they are all exact), inverse_exact (fractions such as \"-7/10\"; left out with a note if an entry is longer than 40 characters) and condition_number (1-norm, 3 significant digits; a high value means that small errors in the entries change the inverse a lot). A singular matrix is a normal result, not an error: invertible is false and singular_because names the reason, such as \"row 3 = -row 1 + 2 × row 2\". With steps, each step has operations and the augmented matrix after them. A matrix that is not square is an error. No pseudoinverse and no inverse modulo a number.",
        parameters = schema_json()
    ),
)]
impl MatrixInverse {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "matrix-inverse", run) {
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
                "digits": { "type": "integer", "minimum": 2, "maximum": 15, "default": 10, "description": DIGITS },
                "steps": { "type": "boolean", "default": false, "description": STEPS }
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
        assert!(STEPS.contains(&format!("Only up to {0} × {0};", core::MAX_STEPS_SIZE)));
        assert_eq!(core::MAX_EXACT_CHARS, 40);
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "matrix-inverse", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "matrix": "4 7; 2 6" })).unwrap(),
            json!({
                "invertible": true,
                "size": 2,
                "matrix": [["4", "7"], ["2", "6"]],
                "determinant": "10",
                "rank": 2,
                "inverse": [[0.6, -0.7], [-0.2, 0.4]],
                "rounded": false,
                "inverse_exact": [["3/5", "-7/10"], ["-1/5", "2/5"]],
                "condition_number": 14.3,
                "notes": []
            })
        );
        assert_eq!(
            call(json!({ "matrix": "1 2; 2 4", "steps": true, "digits": null })).unwrap(),
            json!({
                "invertible": false,
                "size": 2,
                "matrix": [["1", "2"], ["2", "4"]],
                "determinant": "0",
                "rank": 1,
                "singular_because": "row 2 = 2 × row 1",
                "steps": [
                    { "operations": ["R2 = R2 - 2 × R1"], "augmented": [["1", "2", "1", "0"], ["0", "0", "-2", "1"]] },
                    { "operations": ["Column 2 has only zeros from row 2 down, so the left side cannot become the identity matrix"], "augmented": [["1", "2", "1", "0"], ["0", "0", "-2", "1"]] }
                ],
                "notes": []
            })
        );
        assert!(call(json!({ "matrix": "1 2", "digits": 2 })).unwrap_err().contains("only one row"));
        assert!(call(json!({ "matrix": "1", "digits": 16 })).unwrap_err().contains("from 2 to 15"));
        assert!(call(json!({ "matrix": "1", "size": 1 })).unwrap_err().contains("unknown field `size`"));
    }
}
