//! gizza-ai/boolean-expression-simplifier: minimal AND-OR forms of a boolean
//! function. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_boolean_expression_simplifier_core as core;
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
    dont_cares: Option<String>,
    #[serde(default)]
    single_letters: Option<bool>,
    #[serde(default)]
    notation: Option<String>,
}

#[derive(Serialize)]
struct Form {
    expression: String,
    terms: usize,
    literals: usize,
    proven_minimal: bool,
    at_least_terms: usize,
    other_minimal_forms: Vec<String>,
    all_minimal_forms_listed: bool,
}

impl From<core::Form> for Form {
    fn from(f: core::Form) -> Self {
        Form {
            expression: f.expression,
            terms: f.terms,
            literals: f.literals,
            proven_minimal: f.proven_minimal,
            at_least_terms: f.at_least_terms,
            other_minimal_forms: f.other_minimal_forms,
            all_minimal_forms_listed: f.all_listed,
        }
    }
}

#[derive(Serialize)]
struct Prime {
    term: String,
    pattern: String,
    rows: Vec<usize>,
    essential: bool,
    only_dont_cares: bool,
}

#[derive(Serialize)]
struct Resp {
    sum_of_products: Form,
    product_of_sums: Form,
    read_as: String,
    variables: Vec<String>,
    kind: &'static str,
    minterms: Vec<usize>,
    dont_cares: Vec<usize>,
    prime_implicant_count: usize,
    essential_count: usize,
    prime_implicants: Vec<Prime>,
    karnaugh_map: Option<String>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let options = core::Options {
        variables: a.variables.as_deref().unwrap_or(""),
        dont_cares: a.dont_cares.as_deref().unwrap_or(""),
        single_letters: a.single_letters.unwrap_or(false),
        notation: a.notation.as_deref().unwrap_or(""),
    };
    let s = core::simplify(&a.expression, &options).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        sum_of_products: s.sop.into(),
        product_of_sums: s.pos.into(),
        read_as: s.read_as,
        variables: s.variables,
        kind: s.kind,
        minterms: s.minterms,
        dont_cares: s.dont_cares,
        prime_implicant_count: s.prime_count,
        essential_count: s.essential_count,
        prime_implicants: s
            .primes
            .into_iter()
            .map(|p| Prime {
                term: p.term,
                pattern: p.pattern,
                rows: p.rows,
                essential: p.essential,
                only_dont_cares: p.only_dont_cares,
            })
            .collect(),
        karnaugh_map: s.karnaugh_map,
        notes: s.notes,
    })
}

const EXPRESSION: &str = "The function, as an expression or as row numbers. Expression, e.g. \"A & !B | A & C\": operators as words in any case or as symbols: NOT ! ~ ¬ or ' after a name; AND & && * . · ∧; OR | || + ∨; XOR ^ ⊕ (^ is never AND); NAND ↑; NOR ↓; XNOR ⊙; IMPLIES -> =>; IFF <-> <=>; constants 0, 1, true, false (T and F are variables). Order: NOT, then AND, then OR or XOR, then IMPLIES, then IFF. Brackets are required where there is no agreed order: OR next to XOR or XNOR, and NAND or NOR next to AND, OR, XOR or another NAND or NOR. AB is rejected as unclear unless `variables` or `single_letters` is set: write A*B. Names that differ only in capital letters are rejected. Row numbers: \"m(4,8,10,11,12,15) + d(9,14)\" for minterms (rows that are 1; also Σm) with don't-cares, or \"M(0,2)\" for maxterms (rows that are 0; also ΠM); small m and capital M differ. Ranges such as 8-11 work. Row numbers are decimal, with the first variable as the highest bit: with A, B, C, row 6 is A=1, B=1, C=0. \"F(A,B,C) = ...\" sets the variables too. At most 10 variables, 1000 characters for an expression, 8000 for row numbers, and 100 nested brackets.";
const VARIABLES: &str = "Optional. The variables from the highest to the lowest bit of the row numbers, separated by commas, e.g. \"A, B, C, D\". Default for an expression: its names in alphabetical order. Default for row numbers: A, B, C, ..., the fewest that fit the highest row, so m(0,1) is a function of A only; fill this in if there are more. Also makes AB mean A AND B if A and B are listed, and allows names in capitals such as CLK. At most 10 names of at most 30 characters.";
const DONT_CARES: &str = "Optional. Row numbers whose value does not matter, e.g. \"9, 14\" or \"12-15\". Use it with an expression, whose value on these rows is then ignored; with row numbers, d(9,14) in `expression` does the same. A row cannot be both a minterm or maxterm and a don't-care.";
const SINGLE_LETTERS: &str = "true reads every letter in an expression as a variable, with the digits after it, so AB + A'C is A AND B OR NOT A AND C, and x1x2 is x1 AND x2. Ignored if `variables` is set. Default false: AB is rejected as unclear.";
const NOTATION: &str = "How to write the results: algebra (default, AB' + C, with · between longer names), words (A AND NOT B) OR C, or code (A && !B) || C.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("expression").required().describe(EXPRESSION))
        .param(Param::string("variables").describe(VARIABLES))
        .param(Param::string("dont_cares").describe(DONT_CARES))
        .param(Param::boolean("single_letters").default(false).describe(SINGLE_LETTERS))
        .param(Param::enumv("notation", ["algebra", "words", "code"]).default("algebra").describe(NOTATION))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct BooleanExpressionSimplifier;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/boolean-expression-simplifier",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Simplify a boolean expression to its minimal sum of products and product of sums",
    skill(
        description = "Simplify a boolean function of up to 10 variables, given as an expression or as minterms or maxterms with don't-cares, to its minimal sum of products and minimal product of sums (Quine-McCluskey with an exact cover search: fewest terms, then fewest literals). Returns sum_of_products and product_of_sums (each with expression, terms, literals, proven_minimal, at_least_terms and other_minimal_forms: if there are any, the minimum is not unique, so do not present one as the only answer; at most 9 others are listed, and all_minimal_forms_listed is false if more may exist), read_as (the input with its brackets written out, except around NOT; check it), variables, kind (tautology, contradiction or contingency), minterms, dont_cares, prime_implicants (the first 100, each with term, pattern such as -100, rows and essential), karnaugh_map (text, for 2 to 4 variables) and notes. Check proven_minimal: the search stops at a fixed amount of work, and if that happens it is false, a note says so, and the form is correct but maybe not the shortest. This can happen with any function that has many non-essential prime implicants, mostly from 8 variables on. Minimal means two levels, AND then OR or OR then AND: it does not factor, use XOR or NAND gates in the result, share terms between outputs, or show algebra steps.",
        parameters = schema_json()
    ),
)]
impl BooleanExpressionSimplifier {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "boolean-expression-simplifier", run) {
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
                "dont_cares": { "type": "string", "description": DONT_CARES },
                "single_letters": { "type": "boolean", "default": false, "description": SINGLE_LETTERS },
                "notation": { "type": "string", "enum": ["algebra", "words", "code"], "default": "algebra", "description": NOTATION }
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
        assert!(EXPRESSION.contains(&format!(
            "At most {} variables, {} characters for an expression, {} for row numbers, and {} nested brackets",
            core::MAX_VARIABLES, core::MAX_CHARS, core::MAX_LIST_CHARS, core::MAX_BRACKETS
        )));
        assert!(VARIABLES.contains(&format!("At most {} names of at most {} characters", core::MAX_VARIABLES, core::MAX_NAME)));
        // In the skill description.
        assert_eq!((core::MAX_FORMS, core::MAX_PRIMES, core::MAX_MAP_VARIABLES), (10, 100, 4));
    }

    /// An unproven result does not depend on the number of variables alone, so
    /// the texts must not promise a proof below some number.
    #[test]
    fn texts_state_when_the_search_stops() {
        let manifest: Value = serde_json::from_str(include_str!("../manifest.json")).unwrap();
        let description = manifest["tool"]["description"].as_str().unwrap();
        let page = include_str!("../page/content.md");
        for text in [description, page] {
            assert!(text.contains("stops a") && text.contains("fixed amount of work"), "{text}");
            assert!(text.contains("any function that has many"), "{text}");
            assert!(!text.contains("only for some") && !text.contains("For some irregular functions"), "{text}");
        }
        assert!(description.contains("Check proven_minimal"));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "boolean-expression-simplifier", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // Wikipedia, "Petrick's method": A'B' + BC' + AC and A'C' + B'C + AB
        let r = call(json!({ "expression": "m(0,1,2,5,6,7)", "variables": "A,B,C" })).unwrap();
        assert_eq!(
            r["sum_of_products"],
            json!({
                "expression": "AC + A'B' + BC'",
                "terms": 3,
                "literals": 6,
                "proven_minimal": true,
                "at_least_terms": 3,
                "other_minimal_forms": ["AB + A'C' + B'C"],
                "all_minimal_forms_listed": true
            })
        );
        assert_eq!(r["prime_implicant_count"], 6);
        assert_eq!(
            r["prime_implicants"][0],
            json!({ "term": "AB", "pattern": "11-", "rows": [6, 7], "essential": false, "only_dont_cares": false })
        );
        assert_eq!(r["karnaugh_map"], "Rows: A. Columns: B C.\n  | 00 01 11 10\n--+------------\n0 |  1  1  0  1\n1 |  0  1  1  1");
        assert_eq!((&r["kind"], &r["notes"], &r["dont_cares"]), (&json!("contingency"), &json!([]), &json!([])));
        assert!(call(json!({ "expression": "A", "vars": "A" })).unwrap_err().contains("unknown field `vars`"));
        assert!(call(json!({ "expression": "A", "variables": null, "single_letters": null })).is_ok());
    }
}
