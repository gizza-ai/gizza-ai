//! gizza-ai/linear-programming-solver: exact solution of a linear program.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_linear_programming_solver_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    problem: String,
    #[serde(default)]
    variables: Option<String>,
}

#[derive(Serialize)]
struct Value {
    name: String,
    value: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    exact: Option<String>,
}

#[derive(Serialize)]
struct Check {
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<String>,
    constraint: String,
    left_side: f64,
    slack: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    slack_exact: Option<String>,
    binding: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    shadow_price: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    shadow_price_exact: Option<String>,
}

#[derive(Serialize, Default)]
struct Resp {
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    optimum: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    optimum_exact: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    solution: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unique: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    another_solution: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    conflict: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    feasible_point: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    direction: Option<Vec<Value>>,
    goal: &'static str,
    objective: String,
    /// Checks at an optimum, otherwise texts.
    constraints: serde_json::Value,
    assumed_nonnegative: Vec<String>,
    can_be_negative: Vec<String>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::solve(&a.problem, a.variables.as_deref().unwrap_or("")).map_err(SkillError::InvalidArgs)?;
    let values = |list: Vec<core::Value>| -> Option<Vec<Value>> {
        Some(list.into_iter().map(|v| Value { name: v.name, value: v.amount.number(), exact: v.amount.exact }).collect())
    };
    let mut out = Resp {
        goal: if s.maximize { "maximize" } else { "minimize" },
        objective: s.objective,
        constraints: s.constraints.into(),
        assumed_nonnegative: s.assumed,
        can_be_negative: s.free,
        notes: s.notes,
        ..Resp::default()
    };
    match s.answer {
        core::Answer::Optimal { optimum, solution, other, constraints } => {
            out.status = "optimal";
            out.optimum = Some(optimum.number());
            out.optimum_exact = optimum.exact;
            out.solution = values(solution);
            out.unique = Some(other.is_none());
            out.another_solution = other.and_then(values);
            let check = |c: core::Check| Check {
                label: c.label,
                constraint: c.text,
                left_side: c.left.number(),
                slack: c.slack.number(),
                slack_exact: c.slack.exact,
                binding: c.binding,
                shadow_price: c.shadow_price.as_ref().map(core::Amount::number),
                shadow_price_exact: c.shadow_price.and_then(|p| p.exact),
            };
            let checks: Vec<Check> = constraints.into_iter().map(check).collect();
            out.constraints = serde_json::to_value(checks).map_err(|e| SkillError::Serialize(e.to_string()))?;
        }
        core::Answer::Infeasible { conflict } => {
            out.status = "infeasible";
            out.conflict = Some(conflict);
        }
        core::Answer::Unbounded { start, direction } => {
            out.status = "unbounded";
            out.feasible_point = values(start);
            out.direction = values(direction);
        }
    }
    Ok(out)
}

const PROBLEM: &str = "The linear program as text: max or min with the objective, then the constraints, separated by semicolons or new lines: \"max 3x + 5y; x + 2y <= 14; 3x - y >= 0; x - y <= 2\". \"subject to\" or \"s.t.\" also works as a separator. At most 20 variables and 30 constraints (not counting x >= 0) and 20000 characters. Constraints use <=, >= or =, can have variables on both sides, and can be double, such as 0 <= x <= 5. < is read as <= and > as >=, with a note. Variables are >= 0 unless the problem says otherwise: add \"x free\" or \"x, y free\" for variables that can be negative. A negative lower limit such as x >= -5 also replaces x >= 0 for that variable. Names are letters with optional digits at the end, such as x, x1, x_2 or tables; letters after digits are an error, and so is xy if x and y are also variables. Write several words as oak_tables. Coefficients go before the variable: 2x, 2 x and 2*x are the same, x2 is a variable of its own, and 1/2x means (1/2)x. + - * / and round brackets work. Constraints can have labels, such as \"labor: 2x + y <= 10\". Write decimals with a point and no thousands separators; 1,500 is an error. A comma followed by a space also separates constraints, and \"x, y >= 0\" means both. Numbers have at most 20 significant digits and, unless 0, a size from 1e-30 to below 1e30. Not supported: whole-number (integer) or yes/no variables, powers, products of variables, absolute values, \"not equal\". Large problems with long numbers can be rejected because they take too long to solve exactly.";
const VARIABLES: &str = "What holds for variables whose sign the problem does not state: nonnegative (default, usual in textbooks) means >= 0; free means that they can be negative, as in some solvers. Limits in the problem, such as x >= 0, always hold.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("problem").required().describe(PROBLEM))
        .param(Param::enumv("variables", ["nonnegative", "free"]).default("nonnegative").describe(VARIABLES))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct LinearProgrammingSolver;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/linear-programming-solver",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Solve a linear program exactly: maximize or minimize under linear constraints",
    skill(
        description = "Solve a linear program: maximize or minimize a linear objective under <=, >= and = constraints, up to 20 variables and 30 constraints. Uses the two-phase simplex method with exact fractions, so nothing is rounded on the way. Variables are >= 0 unless the problem says otherwise, and can be fractions; integer programming is not supported, and rounding the solution does not always give the best whole-number solution. Returns status (\"optimal\", \"infeasible\" or \"unbounded\"; the last two are normal results, not errors), goal, objective and constraints as they were read (check them), assumed_nonnegative (variables taken as >= 0 without being told), can_be_negative and notes. If optimal: optimum and solution (numbers rounded to 10 significant digits, with exact fractions such as \"11/5\", left out if longer than 40 characters), unique, another_solution if there are several, and for each constraint left_side, slack (distance between the two sides), binding (slack is 0) and shadow_price (change of the optimum per unit added to the right-hand side, for small changes; left out with a note if it might not be unique). If infeasible: conflict, constraints that cannot all hold together. If unbounded: feasible_point and direction, a change that can be repeated without limit and always improves the objective.",
        parameters = schema_json()
    ),
)]
impl LinearProgrammingSolver {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "linear-programming-solver", run) {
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
                "problem": { "type": "string", "description": PROBLEM },
                "variables": { "type": "string", "enum": ["nonnegative", "free"], "default": "nonnegative", "description": VARIABLES }
            },
            "required": ["problem"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the ones core enforces.
    #[test]
    fn descriptions_state_the_real_limits() {
        assert!(PROBLEM.contains(&format!("At most {} variables and {} constraints (not counting x >= 0) and {} characters", core::MAX_VARIABLES, core::MAX_CONSTRAINTS, core::MAX_CHARS)));
        assert!(PROBLEM.contains(&format!("at most {} significant digits and, unless 0, a size from 1e-{e} to below 1e{e}", core::MAX_DIGITS, e = core::MAX_EXPONENT)));
        assert_eq!((core::OUT_DIGITS, core::MAX_EXACT_CHARS), (10, 40));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "linear-programming-solver", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // Optimum and prices: scipy.optimize.linprog (HiGHS), SciPy 1.18.1.
        assert_eq!(
            call(json!({ "problem": "max 3x + 5y; labor: x + 2y <= 14; 3x - y >= 0; x - y <= 2" })).unwrap(),
            json!({
                "status": "optimal",
                "optimum": 38.0,
                "optimum_exact": "38",
                "solution": [{ "name": "x", "value": 6.0, "exact": "6" }, { "name": "y", "value": 4.0, "exact": "4" }],
                "unique": true,
                "goal": "maximize",
                "objective": "3x + 5y",
                "constraints": [
                    { "label": "labor", "constraint": "x + 2y <= 14", "left_side": 14.0, "slack": 0.0, "slack_exact": "0", "binding": true, "shadow_price": 2.666666667, "shadow_price_exact": "8/3" },
                    { "constraint": "3x - y >= 0", "left_side": 14.0, "slack": 14.0, "slack_exact": "14", "binding": false, "shadow_price": 0.0, "shadow_price_exact": "0" },
                    { "constraint": "x - y <= 2", "left_side": 2.0, "slack": 0.0, "slack_exact": "0", "binding": true, "shadow_price": 0.3333333333, "shadow_price_exact": "1/3" }
                ],
                "assumed_nonnegative": ["x", "y"],
                "can_be_negative": [],
                "notes": []
            })
        );
        assert_eq!(
            call(json!({ "problem": "min x; x <= 1; x >= 2", "variables": null })).unwrap(),
            json!({
                "status": "infeasible",
                "conflict": ["x <= 1", "x >= 2"],
                "goal": "minimize",
                "objective": "x",
                "constraints": ["x <= 1", "x >= 2"],
                "assumed_nonnegative": ["x"],
                "can_be_negative": [],
                "notes": []
            })
        );
        let unbounded = call(json!({ "problem": "min x; x <= 1", "variables": "free" })).unwrap();
        assert_eq!(unbounded["status"], "unbounded");
        assert_eq!(unbounded["direction"], json!([{ "name": "x", "value": -1.0, "exact": "-1" }]));
        assert_eq!(unbounded["can_be_negative"], json!(["x"]));
        let several = call(json!({ "problem": "max x + y; x + y <= 4" })).unwrap();
        assert_eq!(several["unique"], false);
        assert!(several["another_solution"].is_array());
        assert!(call(json!({ "problem": "max x; x <= 1", "variables": "any" })).unwrap_err().contains("nonnegative or free"));
        assert!(call(json!({ "problem": "max x; x <= 1", "b": 1 })).unwrap_err().contains("unknown field `b`"));
    }
}
