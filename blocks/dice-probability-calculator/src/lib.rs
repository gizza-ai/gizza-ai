//! gizza-ai/dice-probability-calculator: exact distribution of a dice roll.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_dice_probability_calculator_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    dice: String,
    #[serde(default, deserialize_with = "text")]
    target: String,
    #[serde(default, deserialize_with = "text")]
    max_rows: String,
}

/// Agents send 15, 15.0 or "15".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.as_f64().filter(|x| n.is_f64() && x.fract() == 0.0 && x.abs() < 1e15).map_or_else(|| n.to_string(), |x| format!("{x:.0}"))),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text or a number, such as \"4d6dl1\" or 15")),
    }
}

#[derive(Serialize)]
struct Resp {
    roll: String,
    average: f64,
    standard_deviation: f64,
    variance: f64,
    min: i64,
    max: i64,
    median: f64,
    most_likely: String,
    most_likely_percent: f64,
    outcomes: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<Target>,
    distribution: Vec<Row>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

#[derive(Serialize)]
struct Target {
    total: i64,
    at_least_percent: f64,
    more_than_percent: f64,
    exactly_percent: f64,
    at_most_percent: f64,
    less_than_percent: f64,
}

#[derive(Serialize)]
struct Row {
    total: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    ways: Option<u64>,
    exactly_percent: f64,
    at_least_percent: f64,
    at_most_percent: f64,
}

/// 10 significant digits, without floating-point noise.
fn tidy(x: f64) -> f64 {
    format!("{x:.9e}").parse().unwrap_or(x)
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::calculate(&a.dice, &a.target, &a.max_rows).map_err(SkillError::InvalidArgs)?;
    let percent = |part: &core::Count| tidy(s.percent(part));
    Ok(Resp {
        average: tidy(s.average),
        standard_deviation: tidy(s.standard_deviation()),
        variance: tidy(s.variance),
        min: s.min,
        max: s.max,
        median: s.median,
        most_likely_percent: percent(&s.most_likely_ways),
        outcomes: s.outcomes.to_string(),
        target: s.target.as_ref().map(|t| Target {
            total: t.total,
            at_least_percent: percent(&t.at_least),
            more_than_percent: percent(&(&t.at_least - &t.exactly)),
            exactly_percent: percent(&t.exactly),
            at_most_percent: percent(&t.at_most),
            less_than_percent: percent(&(&t.at_most - &t.exactly)),
        }),
        distribution: s
            .rows
            .iter()
            .map(|r| Row { total: r.total, ways: s.ways(&r.ways), exactly_percent: percent(&r.ways), at_least_percent: percent(&r.at_least), at_most_percent: percent(&r.at_most) })
            .collect(),
        roll: s.roll,
        most_likely: s.most_likely,
        notes: s.notes,
    })
}

const DICE: &str = "The roll in dice notation: number of dice, d, number of faces, e.g. \"3d6\". Join parts with + and -, e.g. \"2d6 + 1d8 - 1\". Multiply a total with *, e.g. \"5d4*10\". Directly after the dice: kh (keep highest), kl (keep lowest), dh (drop highest) or dl (drop lowest) with a number, e.g. \"4d6dl1\"; only dl and dh can be combined, e.g. \"5d6dl1dh1\". Advantage is \"2d20kh1\", disadvantage \"2d20kl1\". d% is d100 and dF a Fate die (-1, 0, 1). Faces count from 1, so the 0 of a d10 is 10. \"4d6d1\" is read as dl1, \"4d6k3\" as kh3, kh without a number as kh1, and d66 as a die with 66 faces, each with a note. Errors: exploding dice (!, x), rerolls (r), counting successes (5d10>=8), division, brackets, decimals and thousands separators. Limits: 200 characters, 100 dice in all, 1000 faces, numbers up to 1000000, highest total at most 10000 above the lowest; dice with keep or drop: 20 in all, with at most 100 faces.";
const TARGET: &str = "Optional total to compare with, such as a difficulty class: one whole number, e.g. \"15\", from -1000000000 to 1000000000, without >=. The result then has the chances for at least, more than, exactly, at most and less than this total. Include bonuses in dice, not here. Special rules for a natural 1 or 20 are not considered.";
const MAX_ROWS: &str = "Largest number of totals to list in the distribution, 1 to 10001, default 200. If more totals are possible, the most likely ones are listed and a note says so. The statistics and the target always use all totals.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("dice").required().describe(DICE))
        .param(Param::string("target").describe(TARGET))
        .param(Param::integer("max_rows").default(core::DEFAULT_ROWS as i64).min(1.0).max(core::MAX_ROWS as f64).describe(MAX_ROWS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct DiceProbabilityCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/dice-probability-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the exact probability distribution and statistics of a dice roll such as 3d6 or 4d6dl1",
    skill(
        description = "Calculate the exact probability of every total of a dice roll in dice notation, such as 3d6, 2d20kh1 + 5 or 4d6dl1, and the chance to reach a target. It counts all outcomes and does not roll or simulate dice. Returns roll (how the notation was read; check it), average, standard_deviation, variance, min, max, median, most_likely, outcomes (number of equally likely outcomes, as text), target (chances in percent, if a target was given), distribution (for each possible total: ways, which is left out above 2^53 outcomes, and exactly, at least and at most in percent) and notes. Numbers are rounded to 10 significant digits. Read the notes if there are any: they say how doubtful notation was read, or that the list was shortened. All dice are fair and independent.",
        parameters = schema_json()
    ),
)]
impl DiceProbabilityCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "dice-probability-calculator", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored = json!({
            "type": "object",
            "properties": {
                "dice": { "type": "string", "description": DICE },
                "target": { "type": "string", "description": TARGET },
                "max_rows": { "type": "integer", "minimum": 1, "maximum": 10001, "default": 200, "description": MAX_ROWS }
            },
            "required": ["dice"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "dice-probability-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(DICE.contains(&format!(
            "Limits: {} characters, {} dice in all, {} faces, numbers up to {}, highest total at most {} above the lowest; dice with keep or drop: {} in all, with at most {} faces.",
            core::MAX_CHARS, core::MAX_DICE, core::MAX_FACES, core::MAX_NUMBER, core::MAX_SPAN, core::MAX_POOL_DICE, core::MAX_POOL_FACES
        )));
        assert!(TARGET.contains(&format!("from -{0} to {0}", core::MAX_TARGET)));
        assert!(MAX_ROWS.contains(&format!("1 to {}, default {}", core::MAX_ROWS, core::DEFAULT_ROWS)));
        for (dice, roll) in [
            ("3d6", "3d6"), ("2d6 + 1d8 - 1", "2d6 + 1d8 - 1"), ("5d4*10", "5d4 * 10"), ("4d6dl1", "[highest 3 of 4d6]"),
            ("5d6dl1dh1", "[5d6 without the lowest 1 and the highest 1]"), ("2d20kh1", "[highest 1 of 2d20]"), ("2d20kl1", "[lowest 1 of 2d20]"), ("d%", "1d100"), ("dF", "1dF"),
        ] {
            let r = call(json!({ "dice": dice })).unwrap();
            assert_eq!((&r["roll"], r.get("notes")), (&json!(roll), None), "{dice}");
        }
        for noted in ["4d6d1", "4d6k3", "2d20kh", "d66"] {
            assert_eq!(call(json!({ "dice": noted })).unwrap()["notes"].as_array().unwrap().len(), 1, "{noted}");
        }
        for bad in ["3d6!", "3d6x", "3d6r1", "5d10>=8", "2d6/2", "(1d6)", "1.5d6", "1,000d6"] {
            assert!(call(json!({ "dice": bad })).is_err(), "{bad}");
        }
        assert!(call(json!({ "dice": "1d20", "target": ">=15" })).is_err());
    }

    #[test]
    fn response_and_other_json_types() {
        // calculover.com: 2d6+3 reaches 10 with 21 of 36 outcomes, 58.33%.
        let r = call(json!({ "dice": "2d6+3", "target": 10, "max_rows": 1 })).unwrap();
        assert_eq!(
            r,
            json!({
                "roll": "2d6 + 3", "average": 10.0, "standard_deviation": 2.415229458, "variance": 5.833333333, "min": 5, "max": 15, "median": 10.0,
                "most_likely": "10", "most_likely_percent": 16.66666667, "outcomes": "36",
                "target": { "total": 10, "at_least_percent": 58.33333333, "more_than_percent": 41.66666667, "exactly_percent": 16.66666667, "at_most_percent": 58.33333333, "less_than_percent": 41.66666667 },
                "distribution": [{ "total": 10, "ways": 6, "exactly_percent": 16.66666667, "at_least_percent": 58.33333333, "at_most_percent": 58.33333333 }],
                "notes": ["The table has only 1 of the 11 possible totals, from 10 to 10; together they have a probability of 16.6667%. Set max_rows up to 10001 to list more."]
            })
        );
        assert_eq!(call(json!({ "dice": "1d6", "target": 4.0, "max_rows": "6" })).unwrap()["target"]["at_least_percent"], json!(50.0));
        assert_eq!(call(json!({ "dice": "1d6", "target": null, "max_rows": null })).unwrap().get("target"), None);
        // Too many outcomes for exact JSON numbers.
        let r = call(json!({ "dice": "100d6" })).unwrap();
        assert_eq!((r["distribution"][0].get("ways"), r["outcomes"].as_str().unwrap().len()), (None, 78));
        for (body, message) in [
            (json!({}), "Enter a roll"),
            (json!({ "dice": 20 }), "no dice"),
            (json!({ "dice": "1d6", "target": 3.5 }), "one whole number"),
            (json!({ "dice": "1d6", "target": 1e300 }), "whole number"),
            (json!({ "dice": "1d6", "max_rows": 10002 }), "from 1 to 10001"),
            (json!({ "dice": ["1d6"] }), "must be text or a number"),
            (json!({ "dice": "1d6", "goal": 3 }), "unknown field `goal`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
