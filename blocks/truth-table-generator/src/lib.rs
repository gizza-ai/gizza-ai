//! gizza-ai/truth-table-generator: every row of a boolean expression. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_truth_table_generator_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    expression: String,
    #[serde(default)]
    variables: Option<String>,
    #[serde(default)]
    steps: Option<bool>,
    #[serde(default)]
    values: Option<String>,
    #[serde(default)]
    order: Option<String>,
    #[serde(default)]
    format: Option<String>,
}

#[derive(Serialize)]
struct Resp {
    expression: String,
    variables: Vec<String>,
    table: String,
    row_count: usize,
    true_rows: usize,
    kind: &'static str,
    minterms: Vec<usize>,
    maxterms: Vec<usize>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let options = core::Options {
        variables: a.variables.as_deref().unwrap_or(""),
        values: a.values.as_deref().unwrap_or(""),
        order: a.order.as_deref().unwrap_or(""),
        format: a.format.as_deref().unwrap_or(""),
        steps: a.steps.unwrap_or(false),
    };
    let t = core::truth_table(&a.expression, &options).map_err(SkillError::InvalidArgs)?;
    let (minterms, maxterms) = (t.rows_with(true), t.rows_with(false));
    Ok(Resp {
        kind: t.kind(),
        expression: t.expression,
        variables: t.variables,
        table: t.table,
        row_count: t.result.len(),
        true_rows: minterms.len(),
        minterms,
        maxterms,
        notes: t.notes,
    })
}

const EXPRESSION: &str = "One boolean expression, e.g. \"(A AND B) OR NOT C\". Operators, as words in any case or as symbols: NOT ! ~ ¬ or ' after a name; AND & && * . · ∧ /\\; OR | || + ∨ \\/; XOR ^ ⊕ (^ is never AND); NAND ↑; NOR ↓; XNOR ⊙; IMPLIES -> => →; IFF <-> <=> ↔ ≡. Constants: 0, 1, true, false (T and F are variables). Order: NOT, then AND, then OR or XOR, then IMPLIES, then IFF. A -> B -> C is A -> (B -> C). Brackets are required where there is no agreed order: OR next to XOR or XNOR, and NAND or NOR next to any operator except NOT, IMPLIES and IFF. Names start with a letter and have letters, digits and _, at most 30 characters; names that differ only in capital letters are rejected. AB is rejected as unclear unless `variables` is set: write A*B for A AND B. A'B, A(B+C) and (A+B)(C+D) are read as AND. = and == are not supported. At most 1000 characters, 10 variables (1024 rows) and 100 nested brackets.";
const VARIABLES: &str = "Optional. The variables in the order of the columns, separated by commas, e.g. \"C, B, A\". Default: the names in the expression in alphabetical order. Needed for names in capitals or of two letters, such as \"CLK, EN\", for names that contain a one-letter variable, such as cat next to t, and to use AB as A AND B: with \"A, B, C\", AB + A'C is A AND B OR NOT A AND C. The list must have every variable of the expression. Extra ones get a column too. At most 10.";
const STEPS: &str = "true adds a column for each intermediate step, such as NOT C and A AND B. At most 20 steps. Default false.";
const VALUES: &str = "How to print the values: 1/0 (default) or T/F.";
const ORDER: &str = "false-first (default) counts up from all variables 0, as in digital logic. true-first starts with all variables true, as in many logic books. Minterm numbers do not depend on it.";
const FORMAT: &str = "Format of the table: text (default, aligned columns; long steps are numbered and explained below it), markdown, csv or latex (an array in display math).";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("expression").required().describe(EXPRESSION))
        .param(Param::string("variables").describe(VARIABLES))
        .param(Param::boolean("steps").default(false).describe(STEPS))
        .param(Param::enumv("values", ["1/0", "T/F"]).default("1/0").describe(VALUES))
        .param(Param::enumv("order", ["false-first", "true-first"]).default("false-first").describe(ORDER))
        .param(Param::enumv("format", ["text", "markdown", "csv", "latex"]).default("text").describe(FORMAT))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct TruthTableGenerator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/truth-table-generator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Generate the full truth table of a boolean expression",
    skill(
        description = "Generate the full truth table of a boolean expression with AND, OR, NOT, XOR, NAND, NOR, XNOR, implication and equivalence, for up to 10 variables. Returns table (text, Markdown, CSV or LaTeX, optionally with intermediate steps), expression (as it was read, with all brackets written out; check it if the input had few), variables, row_count, true_rows, kind (tautology, contradiction or contingency), minterms and maxterms (row numbers where the result is 1 or 0, with the first variable as the highest binary digit) and notes on how the input was read. To test whether two expressions are equivalent, enter (first) <-> (second): they are if kind is tautology. It does not simplify expressions.",
        parameters = schema_json()
    ),
)]
impl TruthTableGenerator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "truth-table-generator", run) {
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
                "expression": { "type": "string", "description": EXPRESSION },
                "variables": { "type": "string", "description": VARIABLES },
                "steps": { "type": "boolean", "default": false, "description": STEPS },
                "values": { "type": "string", "enum": ["1/0", "T/F"], "default": "1/0", "description": VALUES },
                "order": { "type": "string", "enum": ["false-first", "true-first"], "default": "false-first", "description": ORDER },
                "format": { "type": "string", "enum": ["text", "markdown", "csv", "latex"], "default": "text", "description": FORMAT }
            },
            "required": ["expression"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the ones core enforces.
    #[test]
    fn descriptions_state_the_real_limits() {
        let limits = format!(
            "{} characters, {} variables ({} rows) and {} nested brackets",
            core::MAX_CHARS, core::MAX_VARIABLES, 1 << core::MAX_VARIABLES, core::MAX_BRACKETS
        );
        assert!(EXPRESSION.contains(&limits));
        assert!(EXPRESSION.contains(&format!("at most {} characters", core::MAX_NAME)));
        assert!(VARIABLES.contains(&format!("At most {}.", core::MAX_VARIABLES)));
        assert!(STEPS.contains(&format!("At most {} steps", core::MAX_STEPS)));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "truth-table-generator", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // Wikipedia, "Truth table", condensed table of binary operators: implication is T F T T
        assert_eq!(
            call(json!({ "expression": "p -> q", "values": "T/F", "order": "true-first" })).unwrap(),
            json!({
                "expression": "p → q",
                "variables": ["p", "q"],
                "table": "p q | p → q\n----+------\nT T | T\nT F | F\nF T | T\nF F | T",
                "row_count": 4,
                "true_rows": 3,
                "kind": "contingency",
                "minterms": [0, 1, 3],
                "maxterms": [2],
                "notes": []
            })
        );
        assert!(call(json!({ "expression": "A", "vars": "A" })).unwrap_err().contains("unknown field `vars`"));
        assert!(call(json!({ "expression": "A", "variables": null, "steps": null })).is_ok());
    }
}
