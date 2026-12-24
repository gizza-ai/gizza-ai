//! gizza-ai/linear-system-solver: exact solution of a system of linear equations.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_linear_system_solver_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    system: String,
    #[serde(default)]
    b: Option<String>,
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

#[derive(Serialize, Default)]
struct Resp {
    solutions: &'static str,
    unknowns: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    solution: Option<Vec<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    solution_exact: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    general_solution: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    free_unknowns: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rounded: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    contradiction: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    determinant: Option<String>,
    rank: usize,
    rank_augmented: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    condition_number: Option<f64>,
    augmented_matrix: Vec<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    steps: Option<Vec<Step>>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::solve(&a.system, a.b.as_deref(), a.digits, a.steps.unwrap_or(false)).map_err(SkillError::InvalidArgs)?;
    let mut out = Resp {
        unknowns: r.unknowns,
        determinant: r.determinant,
        rank: r.rank,
        rank_augmented: r.rank_augmented,
        condition_number: r.condition.and_then(|c| c.parse().ok()).filter(|c: &f64| c.is_finite()),
        augmented_matrix: r.system,
        steps: r.steps.map(|s| s.into_iter().map(|s| Step { operations: s.operations, augmented: s.matrix }).collect()),
        notes: r.notes,
        ..Resp::default()
    };
    match r.answer {
        core::Answer::One { values, rounded, exact } => {
            out.solutions = "one";
            // The texts are plain decimal numbers that fit into an f64.
            let number = |t: &String| t.parse::<f64>().map_err(|e| SkillError::Serialize(format!("{t}: {e}")));
            out.solution = Some(values.iter().map(number).collect::<Result<_, _>>()?);
            out.solution_exact = exact;
            out.rounded = Some(rounded);
        }
        core::Answer::None { reason } => {
            out.solutions = "none";
            out.contradiction = reason;
        }
        core::Answer::Infinite { general, free, rounded } => {
            out.solutions = "infinite";
            out.general_solution = Some(general);
            out.free_unknowns = Some(free);
            out.rounded = Some(rounded);
        }
    }
    Ok(out)
}

const SYSTEM: &str = "The system, up to 30 equations and 30 unknowns, in one of three forms. (1) Equations, one per line or separated by semicolons: \"2x + 3y = 8; x - y = 1\". Name each unknown with one letter and an optional index: x, y, x1, x_2; xy is an error. Unknowns can be on both sides; + - * / and round brackets work. Coefficients go before the unknown: 2x or 2*x. 1/2x means (1/2)x, and x2 is an unknown of its own, not x squared. A number in brackets is a factor: (2)x is 2x. Equations can be numbered as 1) or 1. but not as (1), which is an error if a space follows it. (2) An augmented matrix, with a bar before the right-hand side: \"2 3 | 8; 1 -1 | 1\". Without a bar, the last column is taken as b only if there is one more column than rows. (3) The coefficient matrix A, with b in its own parameter: \"2 3; 1 -1\" or [[2, 3], [1, -1]]. The unknowns are then x1, x2 and so on, and rows go on lines or between semicolons, entries between spaces, commas or tabs. Numbers are real, such as -6, 0.25, 1/3 or 2e-5, and are used exactly as typed, so 0.333 is not 1/3. Write decimals with a point and no thousands separators; write the mixed number 1 1/2 as 3/2. NumPy, MATLAB and LaTeX (cases, aligned, bmatrix, array) notation also work. Not supported: powers, products of unknowns, inequalities, complex numbers, functions such as sqrt(2), constants such as π. At most 20000 characters; each number at most 30 significant digits and, unless 0, from 1e-50 to below 1e50 in size. Large systems whose numbers have very many different denominators or powers of ten are rejected, and so are equations with very long products.";
const B: &str = "The right-hand side b, only if system is just the coefficient matrix A: one number per row of A, such as \"8; 1\" or [8, 1]. Separate the numbers with spaces, commas, semicolons or line breaks. A comma always separates, so 1,500 is two numbers. Only one right-hand side. At most 20000 characters. Leave it out, or write none, for equations and for an augmented matrix.";
const DIGITS: &str = "Significant digits for the decimal values, 2 to 15 (default 10). Whole numbers up to 15 digits are not rounded, and solution_exact is never rounded.";
const STEPS: &str = "Also return the Gauss-Jordan elimination of [A | b] step by step (default false). Only up to 5 equations and 5 unknowns; for larger systems a note says that the steps are left out.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("system").required().describe(SYSTEM))
        .param(Param::string("b").describe(B))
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
struct LinearSystemSolver;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/linear-system-solver",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Solve a system of linear equations exactly, from equations or from A and b",
    skill(
        description = "Solve a system of linear equations Ax = b with real numbers, up to 30 equations and 30 unknowns, typed as equations or as a matrix. The number of equations can differ from the number of unknowns. The calculation uses exact fractions, so it is certain whether there is one solution, none or infinitely many. Returns solutions (\"one\", \"none\" or \"infinite\"), unknowns (their names; the order of all lists), rank (of A), rank_augmented (of [A | b]), augmented_matrix (how the input was read, b in the last column; check it) and notes (readings of ambiguous input, warnings). For one solution: solution (numbers, rounded to digits), rounded (false if they are all exact) and solution_exact (fractions such as \"11/5\"; left out with a note if one is longer than 40 characters). For infinitely many: general_solution (such as \"x = 3 - 2 × z\") and free_unknowns, which can be any number. For none, a normal result and not an error: contradiction, such as \"equation 1 - equation 2 gives 0 = -1\"; no least-squares approximation is made. With as many equations as unknowns also determinant and, for one solution, condition_number (1-norm, 3 significant digits; a high value means that small errors in the numbers change the solution a lot).",
        parameters = schema_json()
    ),
)]
impl LinearSystemSolver {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "linear-system-solver", run) {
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
                "system": { "type": "string", "description": SYSTEM },
                "b": { "type": "string", "description": B },
                "digits": { "type": "integer", "minimum": 2, "maximum": 15, "default": 10, "description": DIGITS },
                "steps": { "type": "boolean", "default": false, "description": STEPS }
            },
            "required": ["system"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the ones core enforces.
    #[test]
    fn descriptions_state_the_real_limits() {
        assert!(SYSTEM.contains(&format!("up to {0} equations and {0} unknowns", core::MAX_SIZE)));
        assert!(SYSTEM.contains(&format!("At most {} characters; each number at most {} significant digits", core::MAX_CHARS, core::MAX_DIGITS)));
        assert!(SYSTEM.contains(&format!("from 1e-{e} to below 1e{e} in size", e = core::MAX_EXPONENT)));
        assert!(B.contains(&format!("At most {} characters", core::MAX_CHARS)));
        assert!(DIGITS.contains(&format!("{} to {} (default {})", core::MIN_OUT_DIGITS, core::MAX_OUT_DIGITS, core::DEFAULT_OUT_DIGITS)));
        assert!(STEPS.contains(&format!("Only up to {0} equations and {0} unknowns;", core::MAX_STEPS_SIZE)));
        assert_eq!(core::MAX_EXACT_CHARS, 40);
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "linear-system-solver", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        let one = json!({
            "solutions": "one",
            "unknowns": ["x", "y"],
            "solution": [2.2, 1.2],
            "solution_exact": ["11/5", "6/5"],
            "rounded": false,
            "determinant": "-5",
            "rank": 2,
            "rank_augmented": 2,
            "condition_number": 4.0,
            "augmented_matrix": [["2", "3", "8"], ["1", "-1", "1"]],
            "notes": []
        });
        assert_eq!(call(json!({ "system": "2x + 3y = 8; x - y = 1" })).unwrap(), one);
        let mut matrix = one.clone();
        matrix["unknowns"] = json!(["x1", "x2"]);
        assert_eq!(call(json!({ "system": "2 3; 1 -1", "b": "8; 1" })).unwrap(), matrix);
        assert_eq!(call(json!({ "system": "2 3 | 8; 1 -1 | 1", "b": null })).unwrap(), matrix);
        assert_eq!(
            call(json!({ "system": "x + y = 1; x + y = 2", "steps": true, "digits": null })).unwrap(),
            json!({
                "solutions": "none",
                "unknowns": ["x", "y"],
                "contradiction": "equation 1 - equation 2 gives 0 = -1",
                "determinant": "0",
                "rank": 1,
                "rank_augmented": 2,
                "augmented_matrix": [["1", "1", "1"], ["1", "1", "2"]],
                "steps": [{ "operations": ["R2 = R2 - R1"], "augmented": [["1", "1", "1"], ["0", "0", "1"]] }],
                "notes": []
            })
        );
        assert_eq!(
            call(json!({ "system": "x + 2z = 3" })).unwrap(),
            json!({
                "solutions": "infinite",
                "unknowns": ["x", "z"],
                "general_solution": ["x = 3 - 2 × z"],
                "free_unknowns": ["z"],
                "rounded": false,
                "rank": 1,
                "rank_augmented": 1,
                "augmented_matrix": [["1", "2", "3"]],
                "notes": []
            })
        );
        assert!(call(json!({ "system": "1 2; 3 4" })).unwrap_err().contains("b is missing"));
        assert!(call(json!({ "system": "x = 1", "digits": 16 })).unwrap_err().contains("from 2 to 15"));
        assert!(call(json!({ "system": "x = 1", "a": 1 })).unwrap_err().contains("unknown field `a`"));
    }
}
