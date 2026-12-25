//! gizza-ai/matrix-multiply: exact product of two matrices, or a power of one. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_matrix_multiply_core as core;
use serde::{Deserialize, Serialize};
use serde_json::Number;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    a: String,
    #[serde(default)]
    b: Option<String>,
    #[serde(default)]
    transpose: Option<String>,
    #[serde(default)]
    power: Option<f64>,
    #[serde(default)]
    digits: Option<f64>,
    #[serde(default)]
    steps: Option<bool>,
}

#[derive(Serialize)]
struct Resp {
    calculation: String,
    rows: usize,
    columns: usize,
    product: Vec<Vec<Number>>,
    rounded: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    product_exact: Option<Vec<Vec<String>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    steps: Option<Vec<String>>,
    notes: Vec<String>,
    a_as_read: Vec<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    b_as_read: Option<Vec<Vec<String>>>,
}

/// The texts are plain decimal numbers that fit into an f64.
fn number(text: &str) -> Result<Number, SkillError> {
    if let Ok(whole) = text.parse::<i64>() {
        return Ok(whole.into());
    }
    text.parse().ok().and_then(Number::from_f64).ok_or_else(|| SkillError::Serialize(format!("{text} is not a number")))
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let transpose = core::Transpose::parse(a.transpose.as_deref().unwrap_or("")).map_err(SkillError::InvalidArgs)?;
    let r = core::multiply(&a.a, a.b.as_deref(), transpose, a.power, a.digits, a.steps.unwrap_or(false)).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        calculation: r.calculation,
        rows: r.rows,
        columns: r.columns,
        product: r.product.iter().map(|row| row.iter().map(|t| number(t)).collect()).collect::<Result<_, _>>()?,
        rounded: r.rounded,
        product_exact: r.exact,
        steps: r.steps,
        notes: r.notes,
        a_as_read: r.a,
        b_as_read: r.b,
    })
}

const A: &str = "The left matrix A, up to 50 × 50: \"1 2; 3 4\", one row per line, or a nested list such as [[1, 2], [3, 4]] (never ambiguous). Separate entries in a row with spaces, commas or tabs. A column vector is \"5; 6\", a row vector is \"5 6\". Entries are real numbers such as -6, 0.25, 1/3 or 2e-5 and are used exactly as typed, so 0.333 is not 1/3. Write decimals with a point and no thousands separators: a comma always separates entries, so \"1,500; 2,300\" is a 2 × 2 matrix. A space separates too: write the mixed number 1 1/2 as 3/2, and 1-2 as -1. LaTeX (bmatrix, pmatrix, matrix, array) and np.array(...) also work. Not supported: complex numbers, symbols, functions such as sqrt(2). At most 20000 characters; each number at most 30 significant digits and, unless 0, from 1e-50 to below 1e50 in size.";
const B: &str = "The right matrix B, in the same forms and with the same limits as a. It needs as many rows as A has columns (after transpose). For a power of A, pass an empty string. To multiply every entry by one number, use a matrix with that number on the diagonal and zeros elsewhere.";
const TRANSPOSE: &str = "Swap rows and columns before multiplying: \"none\" (default) gives A × B, \"a\" gives Aᵀ × B, \"b\" gives A × Bᵀ, \"both\" gives Aᵀ × Bᵀ. For AᵀA, pass the same matrix as a and b with \"a\". With an empty b, only \"none\" and \"a\" are allowed.";
const POWER: &str = "With an empty b: multiply the square matrix A by itself, so 2 gives A × A and 3 gives A × A × A. A whole number from 0 to 1000; 0 gives the identity matrix, and 1 gives A unchanged (use it with transpose \"a\" to only transpose A, which need not be square). Leave it out if b is a matrix; only 1 is accepted together with b. This is not the power of each entry. High powers of large matrices or of entries with many digits are rejected if they take too long, and so are results with entries beyond 1e300 or below 1e-300 in size.";
const DIGITS: &str = "Significant digits for the decimal entries of the product, 2 to 15 (default 10). Whole numbers up to 15 digits are not rounded, and product_exact is never rounded.";
const STEPS: &str = "Also return the sum behind each entry, such as \"Row 1, column 1: 1 × 5 + 2 × 7 = 19\" (default false). Only if A, B and the product have at most 5 rows and 5 columns, and for a power only if it is 2; otherwise a note says that the steps are left out.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("a").required().describe(A))
        .param(Param::string("b").required().describe(B))
        .param(Param::enumv("transpose", core::TRANSPOSE).default("none").describe(TRANSPOSE))
        .param(Param::integer("power").min(0.0).max(f64::from(core::MAX_POWER)).describe(POWER))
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
struct MatrixMultiply;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/matrix-multiply",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Multiply two matrices exactly, or raise a square matrix to a power",
    skill(
        description = "Compute the matrix product A × B (rows times columns, not entry by entry) of two matrices of real numbers, up to 50 × 50, or a power of a square matrix, optionally with A or B transposed. The order matters: A × B and B × A usually differ. The calculation uses exact fractions. Returns calculation (the sizes, such as \"A (2 × 3) × B (3 × 2) = 2 × 2 matrix\"), rows, columns, product (numbers, rounded to digits), rounded (false if they are all exact), product_exact (fractions such as \"-7/10\", or long whole numbers in full; left out with a note if an entry is longer than 60 characters), notes, and a_as_read and b_as_read (the matrices as typed, before transposing; check them). A note appears if entries such as 1,500 could also be one number. If the sizes do not fit, the error names both and says what would fit. Results with entries beyond 1e300 or below 1e-300 in size are an error.",
        parameters = schema_json()
    ),
)]
impl MatrixMultiply {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "matrix-multiply", run) {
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
                "a": { "type": "string", "description": A },
                "b": { "type": "string", "description": B },
                "transpose": { "type": "string", "enum": ["none", "a", "b", "both"], "default": "none", "description": TRANSPOSE },
                "power": { "type": "integer", "minimum": 0, "maximum": 1000, "description": POWER },
                "digits": { "type": "integer", "minimum": 2, "maximum": 15, "default": 10, "description": DIGITS },
                "steps": { "type": "boolean", "default": false, "description": STEPS }
            },
            "required": ["a", "b"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the ones core enforces.
    #[test]
    fn descriptions_state_the_real_limits() {
        assert!(A.contains(&format!("up to {0} × {0}:", core::MAX_SIZE)));
        assert!(A.contains(&format!("At most {} characters; each number at most {} significant digits", core::MAX_CHARS, core::MAX_DIGITS)));
        assert!(A.contains(&format!("from 1e-{e} to below 1e{e} in size", e = core::MAX_EXPONENT)));
        assert!(POWER.contains(&format!("from 0 to {};", core::MAX_POWER)));
        assert!(POWER.contains(&format!("beyond 1e{e} or below 1e-{e}", e = core::MAX_OUT_EXPONENT)));
        assert!(DIGITS.contains(&format!("{} to {} (default {})", core::MIN_OUT_DIGITS, core::MAX_OUT_DIGITS, core::DEFAULT_OUT_DIGITS)));
        assert!(STEPS.contains(&format!("at most {0} rows and {0} columns", core::MAX_STEPS_SIZE)));
        assert_eq!(core::MAX_EXACT_CHARS, 60);
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "matrix-multiply", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "a": "1 2; 3 4", "b": "[[5, 1/3], [7, 8]]", "steps": true, "digits": 3 })).unwrap(),
            json!({
                "calculation": "A (2 × 2) × B (2 × 2) = 2 × 2 matrix",
                "rows": 2,
                "columns": 2,
                "product": [[19, 16.3], [43, 33]],
                "rounded": true,
                "product_exact": [["19", "49/3"], ["43", "33"]],
                "steps": [
                    "Row 1, column 1: 1 × 5 + 2 × 7 = 19",
                    "Row 1, column 2: 1 × (1/3) + 2 × 8 = 49/3",
                    "Row 2, column 1: 3 × 5 + 4 × 7 = 43",
                    "Row 2, column 2: 3 × (1/3) + 4 × 8 = 33"
                ],
                "notes": [],
                "a_as_read": [["1", "2"], ["3", "4"]],
                "b_as_read": [["5", "1/3"], ["7", "8"]]
            })
        );
        assert_eq!(
            call(json!({ "a": "0.5 1; 0 1", "power": 2, "b": "", "transpose": "a" })).unwrap(),
            json!({
                "calculation": "(Aᵀ)^2 = 2 × 2 matrix",
                "rows": 2,
                "columns": 2,
                "product": [[0.25, 0], [1.5, 1]],
                "rounded": false,
                "product_exact": [["1/4", "0"], ["3/2", "1"]],
                "notes": [],
                "a_as_read": [["0.5", "1"], ["0", "1"]]
            })
        );
        assert!(call(json!({ "a": "1 2 3; 4 5 6", "b": "1 2; 3 4" })).unwrap_err().contains("A is 2 × 3 and B is 2 × 2"));
        assert!(call(json!({ "a": "1", "b": "1", "digits": 16 })).unwrap_err().contains("from 2 to 15"));
        assert!(call(json!({ "a": "1", "b": "1", "transpose": "c" })).unwrap_err().contains("none, a, b, both"));
        assert!(call(json!({ "a": "1", "b": "1", "size": 1 })).unwrap_err().contains("unknown field `size`"));
    }

    /// Large and small values stay valid JSON numbers.
    #[test]
    fn extreme_values() {
        let r = call(json!({ "a": "9e49 0; 0 1e-50", "b": "9e49 0; 0 -1e-50" })).unwrap();
        assert_eq!(r["product"], json!([[8.1e99, 0], [0, -1e-100]]));
        assert_eq!(call(json!({ "a": "2", "power": 60 })).unwrap()["product"], json!([[1.152921505e18]]));
    }
}
