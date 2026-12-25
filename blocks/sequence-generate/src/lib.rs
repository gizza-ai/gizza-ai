//! gizza-ai/sequence-generate: exact terms of common number sequences.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_sequence_generate_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default, deserialize_with = "count")]
    count: Option<f64>,
    #[serde(default, deserialize_with = "text")]
    first_term: String,
    #[serde(default, deserialize_with = "text")]
    difference: String,
    #[serde(default, deserialize_with = "text")]
    ratio: String,
    #[serde(default, deserialize_with = "text")]
    up_to: String,
    #[serde(default, deserialize_with = "count")]
    start_index: Option<f64>,
    #[serde(default, deserialize_with = "text")]
    separator: String,
}

/// The CLI passes `count=2.5` through as text and agents send "20" as often as 20. What is
/// not a number becomes NaN, so that core gives its own message about the allowed range.
fn count<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    use serde_json::Value;
    Ok(match Value::deserialize(d)? {
        Value::Null => None,
        Value::Number(n) => n.as_f64(),
        Value::String(s) if s.trim().is_empty() => None,
        Value::String(s) => Some(s.trim().parse().unwrap_or(f64::NAN)),
        _ => Some(f64::NAN),
    })
}

/// Agents often send 5 instead of "5". A JSON number that was stored as a float has lost
/// digits above 2^53, so it is not used.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde::de::Error;
    use serde_json::Value;
    const EXACT: f64 = 9_007_199_254_740_992.0;
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        Value::Number(n) if n.is_f64() && n.as_f64().is_some_and(|x| x.abs() > EXACT) => {
            Err(D::Error::custom("a number is too large for a JSON number, which would change its digits. Send it as text, in quotes"))
        }
        Value::Number(n) if n.is_f64() && n.as_f64().is_some_and(|x| x.fract() == 0.0) => {
            Ok(n.to_string().trim_end_matches(".0").to_string())
        }
        Value::Number(n) => Ok(n.to_string()),
        _ => Err(D::Error::custom("each parameter takes one value as text, for example \"2.5\", not a list")),
    }
}

#[derive(Serialize)]
struct Resp {
    #[serde(rename = "type")]
    kind: &'static str,
    terms: String,
    count: usize,
    first_index: usize,
    last_index: usize,
    last_term: String,
    sum: String,
    formula: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::generate(&core::Input {
        kind: &a.kind,
        count: a.count,
        first_term: &a.first_term,
        difference: &a.difference,
        ratio: &a.ratio,
        up_to: &a.up_to,
        start_index: a.start_index,
        separator: &a.separator,
    })
    .map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        kind: s.kind.name(),
        terms: s.list(),
        count: s.terms.len(),
        first_index: s.first_index,
        last_index: s.last_index(),
        last_term: s.terms.last().cloned().unwrap_or_default(),
        sum: s.sum,
        formula: s.formula,
        notes: s.notes,
    })
}

const TYPE: &str = "Which sequence. arithmetic (add a fixed difference) and geometric (multiply by a fixed ratio) need first_term and difference or ratio. The others need nothing else: fibonacci 0, 1, 1, 2; primes 2, 3, 5, 7; triangular 1, 3, 6, 10; squares; cubes; factorials 1, 1, 2, 6; lucas 2, 1, 3, 4; tribonacci 0, 0, 1, 1, 2; pell 0, 1, 2, 5; catalan 1, 1, 2, 5; pentagonal 1, 5, 12; hexagonal 1, 6, 15. Even numbers: arithmetic with first_term 2, difference 2. Powers of 2: geometric with first_term 1, ratio 2.";
const COUNT: &str = "How many terms to list, a whole number from 1 to 10000. Without count and up_to there are 20; with only up_to, all terms up to that value (an error if there are more than 10000). With both, the list ends at whichever comes first. The list can be at most 200000 characters, which with the default start and separator is enough for 1373 Fibonacci numbers or 446 factorials, and no term can have more than 10000 digits (in a fraction, both parts together); beyond that you get an error that says how many terms fit.";
const FIRST: &str = "First term, for arithmetic and geometric only (required there): one number such as \"3\", \"-2.5\", \"1/3\" or \"1e6\", not 0 for geometric, at most 100 characters; exponents from -100 to 100. This is a value, not the number of terms. If any of first_term, difference or ratio is a fraction, terms are written as fractions, otherwise as exact decimals. 1,500 is read as 1500 and 1.500 as 1.5, with a note; 1,5 and 50% are rejected.";
const DIFFERENCE: &str = "What is added each time, for arithmetic only (required there). Same number forms as first_term. Negative for a falling sequence, 0 for a constant one.";
const RATIO: &str = "What each term is multiplied by, for geometric only (required there). Same number forms as first_term, not 0. Growth of 5% per term is 1.05; halving is 0.5 or 1/2. A negative ratio alternates the sign.";
const UP_TO: &str = "Stop at this value; a term equal to it is still listed. Type primes with up_to 100 gives the 25 primes up to 100. It is a value, not a number of terms. In a falling sequence it is the smallest value that can be listed. Not possible with a negative ratio or a sequence whose terms are all the same. Same number forms as first_term.";
const START: &str = "The number of the first listed term, a whole number from 0 to 10000. Use it to begin later: fibonacci with start_index 100 and count 1 gives F(100), primes with start_index 100 and count 1 gives the 100th prime. Default 0 for fibonacci (F(0) = 0), lucas, tribonacci, pell, catalan and factorials (0! = 1), 1 for the others; 0 is not possible for arithmetic, geometric and primes. Set 1 for Fibonacci numbers that begin 1, 1, 2, 3 or factorials that begin 1, 2, 6.";
const SEPARATOR: &str = "What to put between the terms: comma (comma and space, the default), newline (one term per line, to paste into a spreadsheet column) or space.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::enumv("type", core::KINDS.map(|(name, _)| name)).required().describe(TYPE))
        .param(Param::integer("count").min(1.0).max(core::MAX_COUNT as f64).describe(COUNT))
        .param(Param::string("first_term").describe(FIRST))
        .param(Param::string("difference").describe(DIFFERENCE))
        .param(Param::string("ratio").describe(RATIO))
        .param(Param::string("up_to").describe(UP_TO))
        .param(Param::integer("start_index").min(0.0).max(core::MAX_START as f64).describe(START))
        .param(Param::enumv("separator", ["comma", "newline", "space"]).default("comma").describe(SEPARATOR))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct SequenceGenerate;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/sequence-generate",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Generate number sequences: arithmetic, geometric, Fibonacci, primes, triangular and more",
    skill(
        description = "List the terms of a number sequence exactly: arithmetic, geometric, Fibonacci, primes, triangular, squares, cubes, factorials, Lucas, tribonacci, Pell, Catalan, pentagonal or hexagonal numbers. Give a count (the first 20 Fibonacci numbers), a largest value (primes up to 100), or a start_index (the 100th prime). Returns type, terms (one text, joined by separator), count, first_index and last_index (the numbers of the first and last term), last_term, sum (of the listed terms), formula and notes. Terms and sum are text, exact at any size, without rounding. Read the notes if there are any: they say where the sequence starts when lists differ (Fibonacci from 0 or from 1), how a number such as 1,500 was read, and whether count ended the list before up_to.",
        parameters = schema_json()
    ),
)]
impl SequenceGenerate {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "sequence-generate", run) {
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
                "type": { "type": "string", "enum": ["fibonacci", "arithmetic", "geometric", "primes", "triangular", "squares", "cubes", "factorials", "lucas", "tribonacci", "pell", "catalan", "pentagonal", "hexagonal"], "description": TYPE },
                "count": { "type": "integer", "minimum": 1, "maximum": 10000, "description": COUNT },
                "first_term": { "type": "string", "description": FIRST },
                "difference": { "type": "string", "description": DIFFERENCE },
                "ratio": { "type": "string", "description": RATIO },
                "up_to": { "type": "string", "description": UP_TO },
                "start_index": { "type": "integer", "minimum": 0, "maximum": 10000, "description": START },
                "separator": { "type": "string", "enum": ["comma", "newline", "space"], "default": "comma", "description": SEPARATOR }
            },
            "required": ["type"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "sequence-generate", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    // OEIS A000040.
    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "type": "primes", "count": 5 })).unwrap(),
            json!({
                "type": "primes", "terms": "2, 3, 5, 7, 11", "count": 5, "first_index": 1, "last_index": 5,
                "last_term": "11", "sum": "28", "formula": "p(n) = the n-th prime number, with p(1) = 2 (OEIS A000040)"
            })
        );
    }

    /// What the descriptions promise is what core does. Values: OEIS A000040, A000045, A000142.
    #[test]
    fn descriptions_are_true() {
        let last = |v: Value| call(v).unwrap()["last_term"].as_str().unwrap().to_string();
        assert_eq!(last(json!({ "type": "primes", "start_index": 100, "count": 1 })), "541");
        assert_eq!(last(json!({ "type": "fibonacci", "start_index": 100, "count": 1 })), "354224848179261915075");
        assert_eq!(call(json!({ "type": "primes", "up_to": "100" })).unwrap()["count"], 25);
        assert_eq!(call(json!({ "type": "fibonacci" })).unwrap()["count"], core::DEFAULT_COUNT);
        // CPython: str() of the exact terms, joined with ", ", counted up to 200000 characters.
        assert!(COUNT.contains("enough for 1373 Fibonacci numbers or 446 factorials"));
        assert!(include_str!("../page/content.md").contains("enough for 1373 Fibonacci numbers or 446 factorials"));
        for (kind, fits) in [("fibonacci", 1373), ("factorials", 446)] {
            assert_eq!(call(json!({ "type": kind, "count": fits })).unwrap()["count"], fits);
            let error = call(json!({ "type": kind, "count": fits + 1 })).unwrap_err();
            assert!(error.contains("200000 characters") && error.contains(&format!("set count to {fits} or less")), "{error}");
        }
        // Every start of a sequence that TYPE and START mention.
        for (part, kind) in TYPE.split("nothing else: ").nth(1).unwrap().split(". Even").next().unwrap().split("; ")
            .filter_map(|p| p.split_once(' ').map(|(kind, terms)| (terms, kind)))
        {
            assert!(call(json!({ "type": kind })).unwrap()["terms"].as_str().unwrap().starts_with(&format!("{part}, ")), "{kind}");
        }
    }

    #[test]
    fn json_numbers_and_wrong_types() {
        for five in [json!(5), json!("5"), json!(5.0)] {
            let v = call(json!({ "type": "arithmetic", "first_term": five, "difference": 0.1, "count": "3" })).unwrap();
            assert_eq!(v["terms"], "5, 5.1, 5.2");
        }
        for empty in [json!(null), json!("")] {
            let v = call(json!({ "type": "primes", "first_term": empty, "count": empty, "start_index": empty, "separator": empty })).unwrap();
            assert_eq!(v["count"], 20);
        }
        let fails = |v: Value, part: &str| {
            let error = call(v).unwrap_err();
            assert!(error.contains(part), "{error}");
        };
        fails(json!({ "type": "geometric", "first_term": 1e300, "ratio": 2 }), "Send it as text");
        fails(json!({ "type": "geometric", "first_term": [1, 2], "ratio": 2 }), "not a list");
        for bad in [json!("1,500"), json!(2.5), json!(true), json!("x"), json!(0), json!(10001)] {
            fails(json!({ "type": "primes", "count": bad }), "count must be a whole number from 1 to 10000");
        }
        fails(json!({ "type": "primes", "limit": 5 }), "unknown field `limit`");
        fails(json!({ "count": 5 }), "missing field `type`");
    }
}
