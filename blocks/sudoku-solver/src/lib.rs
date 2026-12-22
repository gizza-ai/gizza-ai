//! gizza-ai/sudoku-solver: solves a 9x9 Sudoku. Thin wrapper: the chat schema
//! is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_sudoku_solver_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "grid")]
    puzzle: String,
    #[serde(default)]
    show: String,
}

/// Agents sometimes send the grid as nested arrays instead of text. The parser
/// reads their JSON form.
fn grid<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match serde_json::Value::deserialize(d)? {
        serde_json::Value::Null => Ok(String::new()),
        serde_json::Value::String(s) => Ok(s),
        list @ serde_json::Value::Array(_) => Ok(list.to_string()),
        _ => Err(serde::de::Error::custom("puzzle must be text, for example \"53..7....6..195...\" with 81 cells")),
    }
}

#[derive(Serialize)]
struct Hint {
    row: usize,
    column: usize,
    digit: u8,
    steps: Vec<String>,
}

#[derive(Serialize)]
struct Resp {
    status: &'static str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    solution: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    grid: Option<String>,
    solution_count: usize,
    solution_count_is_minimum: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    example_solutions: Vec<String>,
    clues: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    hardest_technique: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hint: Option<Hint>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    steps: Vec<String>,
}

fn solve(a: Args) -> Result<Resp, SkillError> {
    let show = core::Show::parse(&a.show).map_err(SkillError::InvalidArgs)?;
    let report = core::solve(&a.puzzle).map_err(SkillError::InvalidArgs)?;
    let hint = if show == core::Show::Hint { report.hint() } else { None };
    let mut resp = Resp {
        status: "unique",
        message: report.message(),
        solution: None,
        grid: None,
        solution_count: 1,
        solution_count_is_minimum: false,
        example_solutions: Vec::new(),
        clues: report.clues(),
        hardest_technique: report.hardest(),
        steps: if show == core::Show::Steps { report.steps() } else { Vec::new() },
        hint: None,
    };
    match &report.outcome {
        core::Outcome::Many { count, at_least, examples } => {
            resp.status = "multiple";
            resp.solution_count = *count;
            resp.solution_count_is_minimum = *at_least;
            resp.example_solutions = examples.iter().map(core::one_line).collect();
        }
        core::Outcome::One { solution, .. } => match hint {
            Some(h) => {
                resp.message = "This puzzle has exactly one solution. The hint gives the next digit.".into();
                resp.hint = Some(Hint { row: h.row, column: h.column, digit: h.digit, steps: h.steps });
            }
            None => {
                resp.solution = Some(core::one_line(solution));
                resp.grid = Some(core::boxed(solution));
            }
        },
    }
    Ok(resp)
}

const PUZZLE: &str = "The 9x9 grid, row by row from the top left: 81 cells on one line, or 9 rows of 9. Use 1-9 for clues and 0 or . for each empty cell (_ * ? x and - also work), e.g. \"53..7.... 6..195... .98....6. 8...6...3 4..8.3..1 7...2...6 .6....28. ...419..5 ....8..79\". Spaces, commas, bars and border lines between cells are ignored. Rows copied from a spreadsheet (tab, comma or semicolon between fields) may leave empty cells blank. A grid with the wrong number of cells is rejected, never padded. Digits already filled in by a player can be included; they are treated as clues. One classic 9x9 puzzle per call, at most 10000 characters: no other sizes, and no variants with extra rules such as diagonals or cages.";
const SHOW: &str = "solution (default) returns the completed grid. steps returns it with every step explained, from singles up to X-Wing; if those techniques are not enough, the last step says how many cells were found by search. hint returns only the next digit and why it goes there, without the solution.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("puzzle").required().describe(PUZZLE))
        .param(Param::enumv("show", ["solution", "steps", "hint"]).default("solution").describe(SHOW))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct SudokuSolver;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/sudoku-solver",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Solve a 9x9 Sudoku, check that the solution is unique, and get hints or explained steps",
    skill(
        description = "Solve a classic 9x9 Sudoku and check whether the solution is the only one. Can also explain every step, or give only the next digit as a hint. Returns status \"unique\" with solution (81 digits, row by row) and grid (formatted), or, with show=hint, a hint instead of the solution. If the clues allow several solutions, status is \"multiple\" with solution_count (counting stops at 100; solution_count_is_minimum is then true) and two example_solutions, but no solution: tell the user that the puzzle has no single answer. hardest_technique names the hardest technique needed, or \"search\" if the techniques up to X-Wing were not enough. Clues that repeat a digit in a row, column or box, and puzzles without a solution, return an error that names the cells to check where possible. Cells are named r1c2 for row 1, column 2; boxes are numbered 1 to 9 from left to right, top to bottom.",
        parameters = schema_json()
    ),
)]
impl SudokuSolver {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "sudoku-solver", solve) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    // Puzzle and solution shown in Wikipedia, "Sudoku".
    const WIKI: &str = "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";
    const WIKI_SOLVED: &str = "534678912672195348198342567859761423426853791713924856961537284287419635345286179";

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored = json!({
            "type": "object",
            "properties": {
                "puzzle": { "type": "string", "description": PUZZLE },
                "show": { "type": "string", "enum": ["solution", "steps", "hint"], "default": "solution", "description": SHOW }
            },
            "required": ["puzzle"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "sudoku-solver", solve).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// The example and the limit in the description are real.
    #[test]
    fn description_is_true() {
        let example = PUZZLE.split('"').nth(1).unwrap();
        assert_eq!(call(json!({ "puzzle": example })).unwrap()["solution"], WIKI_SOLVED);
        assert!(PUZZLE.contains(&format!("at most {} characters", core::MAX_CHARS)));
    }

    #[test]
    fn response_shape() {
        let r = call(json!({ "puzzle": WIKI })).unwrap();
        assert_eq!((&r["status"], &r["solution"]), (&json!("unique"), &json!(WIKI_SOLVED)));
        assert_eq!((&r["clues"], &r["solution_count"]), (&json!(30), &json!(1)));
        assert!(r.get("steps").is_none() && r.get("hint").is_none());

        let r = call(json!({ "puzzle": WIKI, "show": "steps" })).unwrap();
        assert_eq!(r["steps"].as_array().unwrap().len(), 51);

        let r = call(json!({ "puzzle": WIKI, "show": "hint" })).unwrap();
        assert!(r.get("solution").is_none() && r.get("grid").is_none());
        let at = |k: &str| r["hint"][k].as_u64().unwrap() as usize;
        assert_eq!(usize::from(WIKI_SOLVED.as_bytes()[at("row") * 9 + at("column") - 10] - b'0'), at("digit"));

        let r = call(json!({ "puzzle": WIKI_SOLVED, "show": "hint" })).unwrap();
        assert_eq!(r["message"], "This grid is already complete and correct.");

        // Three solutions; see known_solution_counts in core.
        let several = "2...8.3...6..7...4.3.5..2.9...1.54.8.........4.27.6...3.1..7.4.72..4..6...4.1...3";
        let r = call(json!({ "puzzle": several })).unwrap();
        assert_eq!((&r["status"], &r["solution_count"]), (&json!("multiple"), &json!(3)));
        assert!(r.get("solution").is_none());
        assert_eq!(r["example_solutions"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn grids_as_arrays_and_bad_arguments() {
        let digits: Vec<u8> = WIKI.bytes().map(|b| if b == b'.' { 0 } else { b - b'0' }).collect();
        let nested: Vec<&[u8]> = digits.chunks(9).collect();
        assert_eq!(call(json!({ "puzzle": nested })).unwrap()["solution"], WIKI_SOLVED);
        assert!(call(json!({ "puzzle": 53 })).unwrap_err().contains("puzzle must be text"));
        assert!(call(json!({})).unwrap_err().contains("The puzzle is empty"));
        assert!(call(json!({ "puzzle": WIKI, "show": "all" })).unwrap_err().contains("solution, steps or hint"));
        assert!(call(json!({ "grid": WIKI })).unwrap_err().contains("unknown field `grid`"));
    }
}
