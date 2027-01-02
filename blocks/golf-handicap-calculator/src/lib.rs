//! gizza-ai/golf-handicap-calculator: Score Differentials and the Handicap Index (WHS).
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_golf_handicap_calculator_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    rounds: String,
    #[serde(default, deserialize_with = "text")]
    differentials: String,
    #[serde(default, deserialize_with = "text")]
    order: String,
}

/// A single differential can arrive as a bare number.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every argument is one text: rounds such as \"85 71.2 131; 90 70.1 125; 88 71 120\", or differentials such as \"11.9, 14.2, 9.8\"")),
    }
}

#[derive(Serialize)]
struct Row {
    round: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    adjusted_gross_score: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    course_rating: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    slope_rating: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pcc: Option<i64>,
    differential: f64,
    counts: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    calculation: String,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    /// As golfers write it, "+1.2" for a plus handicap. Null with fewer than 3 rounds.
    handicap_index: Option<String>,
    /// The same as a number, below zero for a plus handicap.
    handicap_index_value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    basis: Option<String>,
    rounds_given: usize,
    rounds_considered: usize,
    lowest_used: usize,
    adjustment: i64,
    differentials: Vec<Row>,
    steps: Vec<String>,
    notes: Vec<String>,
}

fn tenths(v: i64) -> f64 {
    v as f64 / 10.0
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let o = core::calculate(&a.rounds, &a.differentials, &a.order).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        basis: o.basis(),
        summary: o.summary,
        handicap_index: o.shown,
        handicap_index_value: o.index.map(tenths),
        rounds_given: o.given,
        rounds_considered: o.rows.len(),
        lowest_used: o.lowest_used,
        adjustment: o.adjustment,
        differentials: o
            .rows
            .into_iter()
            .map(|r| Row {
                round: r.number,
                adjusted_gross_score: r.round.map(|x| x.score),
                course_rating: r.round.map(|x| tenths(x.rating)),
                slope_rating: r.round.map(|x| x.slope),
                pcc: r.round.map(|x| x.pcc),
                differential: tenths(r.differential),
                counts: r.counts,
                calculation: r.step,
            })
            .collect(),
        steps: o.steps,
        notes: o.notes,
    })
}

const ROUNDS: &str = "The 18-hole rounds, one per line or separated by semicolons. Each round is the adjusted gross score, the Course Rating, the Slope Rating and, if known, the PCC, in this order: \"85 71.2 131; 90 70.1 125; 95 69.8 120 1\". Spaces, tabs or commas (\"85, 71.2, 131\") between the values; \"85 71.2/131\", \"85 71.2 131 pcc 1\" and \"Score 85, CR 71.2, Slope 131\" work too. A pair with a slash is always Course Rating/Slope Rating and must be behind the score. Limits: score 40 to 200, whole, and at most 20 below the Course Rating; Course Rating 40 to 90 with at most one decimal, above 80 with its decimal (\"81.0\"); Slope Rating 55 to 155, whole; PCC -1, 0, 1, 2 or 3 (default 0). The adjusted gross score counts every hole as at most net double bogey, or par + 5 before a first Handicap Index; a plain gross score can give an index that is too high. For another order, put a line with headings above: Score, Course Rating, Slope Rating, Rating/Slope, PCC; columns Date, Course, Tees, Par, Differential and # are skipped with a note, other headings are errors. Tables with | between the cells, as in Markdown, work too. Values that do not fit in this order are an error, not corrected. Two kinds of lists without headings also fit in another order and are read in this order, with a note: whole numbers (\"85 72 70\", \"113 72 85\"), and lists in which every score is higher than its Slope Rating (\"131 71.2 85\"). There is no note if another round in the list rules the other order out, or if a rating and slope in it has a slash (\"85 72/70\"). List numbers (\"1. 85 71.2 131\") are skipped. A remark at the end of a round, \"(home course)\" or \"# home course\", is skipped with a note; one with a digit or with a word such as holes, nine, not or net is an error. 9-hole scores are not supported. At most 200 rounds and 20000 characters. Required unless differentials is given. On the command line always write the key, rounds=\"85 71.2 131\": this tool has no required option that a value without a key could fill.";
const DIFFERENTIALS: &str = "Ready 18-hole Score Differentials, separated by commas, spaces, semicolons or line breaks: \"11.9, 14.2, 9.8\". From -20 to 100. Write -1.2 for a round better than the Course Rating; \"+1.2\" is an error because it can mean both. More than one decimal is first rounded to the nearest tenth, with a note. A comma between two digits is a decimal mark in \"11,9 14,2 9,8\", with a note; \"11,14,9\" and \"10,5 12.3 9.8\" are errors because they are unclear. A list with numbers 1., 2., 3. and one value behind each is accepted if at least one value has a decimal, and so are asterisks behind values, both with a note. A table with the headings Date and Differential works too: other known columns are skipped, with a note, and the dates are not used for the order. A remark at the end in brackets or behind # is skipped with a note, if it has no digit and no word such as holes, nine, not or net. At most 200 values and 20000 characters. With rounds as well, both are added up, with a note: enter each round in one of them only, and at most 20 together. The same differentials in both are an error.";
const ORDER: &str = "The order of the list: oldest-first or newest-first. Needed only above 20 rounds, because only the latest 20 count; above 20 it is an error to leave it at not-given (the default). A column with dates is not used for this.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("rounds").describe(ROUNDS))
        .param(Param::string("differentials").describe(DIFFERENTIALS))
        .param(Param::enumv("order", core::ORDERS).default(core::ORDERS[0]).describe(ORDER))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/golf-handicap-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate World Handicap System score differentials and a Handicap Index from 3 to 20 golf rounds.",
    skill(
        description = "Calculate golf Score Differentials and an estimated Handicap Index under the World Handicap System (Rules of Handicapping 2024, Rules 5.1 to 5.3) from 18-hole rounds with score, Course Rating and Slope Rating, from ready differentials, or from both together. Example: rounds=\"85 71.2 131; 90 70.1 125; 88 71 120\" gives the differentials 11.9, 18.0 and 16.0 and the Handicap Index 9.9 (the lowest, minus 2.0). Example: differentials=\"11.9, 14.2, 9.8\" gives 7.8. At least 3 rounds are needed for an index; with 1 or 2 the result has only the differentials and handicap_index is null. Of more than 20 rounds only the latest 20 count, so then set order. handicap_index is written as golfers do: \"+1.2\" is a plus handicap, better than scratch, and handicap_index_value is then -1.2. The highest index is 54.0. The scores must be adjusted gross scores: ask if the user gives plain gross scores. Show the notes. It does not cover 9-hole scores, the soft and hard caps, exceptional score reductions, committee adjustments, or the Course and Playing Handicap, so the result is an estimate and not an official index.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "golf-handicap-calculator", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn call(body: Value) -> Result<Value, String> {
        let args: Args = serde_json::from_value(body).map_err(|e| e.to_string())?;
        run(args).map(|r| serde_json::to_value(r).unwrap()).map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn schema() {
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(schema["additionalProperties"], json!(false));
        assert_eq!(schema["properties"]["order"]["enum"], json!(core::ORDERS));
        assert_eq!(schema["properties"]["order"]["default"], json!("not-given"));
        assert!(schema["properties"]["rounds"]["description"].as_str().unwrap().contains("adjusted gross score"));
    }

    // The examples in the descriptions; differentials by hand: 113/131 x 13.8 = 11.90,
    // 113/125 x 19.9 = 17.99, 113/120 x 17 = 16.01.
    #[test]
    fn described_examples() {
        let r = call(json!({ "rounds": "85 71.2 131; 90 70.1 125; 88 71 120" })).unwrap();
        assert_eq!((&r["handicap_index"], &r["handicap_index_value"], &r["adjustment"]), (&json!("9.9"), &json!(9.9), &json!(-2)));
        assert_eq!(r["differentials"][0], json!({ "round": 1, "adjusted_gross_score": 85, "course_rating": 71.2, "slope_rating": 131, "pcc": 0, "differential": 11.9, "counts": true, "calculation": "(113 ÷ 131) × (85 − 71.2) ≈ 11.9038" }));
        assert_eq!((&r["differentials"][1]["differential"], &r["differentials"][2]["differential"]), (&json!(18.0), &json!(16.0)));
        let r = call(json!({ "differentials": "11.9, 14.2, 9.8", "rounds": null })).unwrap();
        assert_eq!((&r["handicap_index"], &r["differentials"][2]), (&json!("7.8"), &json!({ "round": 3, "differential": 9.8, "counts": true })));
        let r = call(json!({ "differentials": "0.8, 2, 3" })).unwrap();
        assert_eq!((&r["handicap_index"], &r["handicap_index_value"]), (&json!("+1.2"), &json!(-1.2)));
        let r = call(json!({ "differentials": 11.9 })).unwrap();
        assert_eq!((&r["handicap_index"], &r["rounds_given"]), (&Value::Null, &json!(1)));
        let r = call(json!({ "rounds": "85 71.2 131", "differentials": "14.2, 9.8" })).unwrap();
        assert_eq!((&r["handicap_index"], &r["rounds_given"]), (&json!("7.8"), &json!(3)));
        for rounds in ["85 71.2 131; 90 70.1 125; 95 69.8 120 1", "85, 71.2, 131", "85 71.2/131", "Score 85, CR 71.2, Slope 131", "110 69 84", "85 81.0 113", "1. 85 71.2 131", "85 71.2 131 pcc 1", "113 72 85", "131 71.2 85", "85 72/70", "85 71.2 131 (home course)", "85 71.2 131 # home course"] {
            assert!(call(json!({ "rounds": rounds })).is_ok(), "{rounds}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "There are no rounds"),
            (json!({ "rounds": [[85, 71.2, 131]] }), "every argument is one text"),
            (json!({ "scores": "85" }), "unknown field `scores`"),
            (json!({ "rounds": "85 131 71.2" }), "in this order: 85 71.2 131"),
            (json!({ "differentials": "+1.2" }), "better or worse"),
            (json!({ "differentials": "11,14,9" }), "decimal mark"),
            (json!({ "differentials": "10,5 12.3 9.8" }), "decimal mark"),
            (json!({ "rounds": "85 81 113" }), "needs its decimal"),
            (json!({ "differentials": "1 ".repeat(21) }), "oldest-first or newest-first"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
