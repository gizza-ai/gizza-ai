//! gizza-ai/net-run-rate: net run rate of one cricket team, per match and over a tournament.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_net_run_rate_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "lines")]
    matches: String,
    #[serde(default, deserialize_with = "number")]
    overs_per_innings: f64,
}

/// Agents often send a list of lines instead of one text.
fn lines<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let text = match Value::deserialize(d)? {
        Value::Null => Some(String::new()),
        Value::String(s) => Some(s),
        Value::Array(items) => items.iter().map(Value::as_str).collect::<Option<Vec<_>>>().map(|l| l.join("\n")),
        _ => None,
    };
    text.ok_or_else(|| serde::de::Error::custom("matches must be text with one match per line, such as \"287/6 in 50, 243/8 in 50\""))
}

/// 50 or "50"
fn number<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    let value = match Value::deserialize(d)? {
        Value::Null => Some(0.0),
        Value::Number(n) => n.as_f64(),
        Value::String(s) if s.trim().is_empty() => Some(0.0),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    };
    value.ok_or_else(|| serde::de::Error::custom("overs_per_innings must be a whole number, such as 20 or 50"))
}

#[derive(Serialize)]
struct Resp {
    result: String,
    net_run_rate: f64,
    run_rate_for: f64,
    run_rate_against: f64,
    runs_for: u32,
    overs_for: String,
    runs_against: u32,
    overs_against: String,
    matches: Vec<Row>,
    matches_left_out: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

#[derive(Serialize)]
struct Row {
    name: String,
    score_for: String,
    overs_for: String,
    run_rate_for: f64,
    score_against: String,
    overs_against: String,
    run_rate_against: f64,
    net_run_rate: f64,
}

/// The same three decimals as in the text
fn json(thousandths: i128) -> f64 {
    core::decimals(thousandths).parse().unwrap_or(f64::NAN)
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::calculate(&a.matches, a.overs_per_innings).map_err(|e| SkillError::InvalidArgs(e.message()))?;
    let [us, them] = r.total;
    Ok(Resp {
        result: r.headline(),
        net_run_rate: json(core::nrr(r.total)),
        run_rate_for: json(us.rate()),
        run_rate_against: json(them.rate()),
        runs_for: us.runs,
        overs_for: core::overs(us.balls),
        runs_against: them.runs,
        overs_against: core::overs(them.balls),
        matches: r
            .matches
            .iter()
            .map(|m| Row {
                name: m.name.clone(),
                score_for: core::score(&m.innings[0]),
                overs_for: core::overs(m.counted[0].balls),
                run_rate_for: json(m.counted[0].rate()),
                score_against: core::score(&m.innings[1]),
                overs_against: core::overs(m.counted[1].balls),
                run_rate_against: json(m.counted[1].rate()),
                net_run_rate: json(core::nrr(m.counted)),
            })
            .collect(),
        matches_left_out: r.left_out,
        notes: r.notes,
    })
}

const MATCHES: &str = "The matches of one team, one per line, your team first and then the opponent, whoever batted first: \"287/6 in 50, 243 all out in 47.2\". Between the sides a comma, semicolon, tab or v. One innings: \"287/6 in 50\", \"287/6 (50 ov)\", \"287 off 50\" or \"127 all out in 25.1\". Four columns are possible too: runs, overs, runs, overs, as in \"287/6, 50, 243/8, 50\", always in this order. Overs: 47.2 is 47 overs and 2 balls; the digit after the point is 0 to 5, so 47.6 and 47.33 are errors, and 47.5 is 47 overs and 5 balls. All out: write 243/10, \"243 all out\" or \"243 ao\"; that side counts as having faced its full overs (the overs themselves can be left out). A score without wickets is accepted only if the side faced its full overs: \"243 (47.2 ov)\" is an error, because scorecards mean all out by it and other people a chase; write \"243 all out\", the wickets, or \"243 not all out\". An innings that was short of the overs and not all out must be a chase that passed the other score by 1 to 6 runs. Wickets: 287/6, 287-6 and the Australian 6/287 are the same; if both numbers are 10 or less it is an error, so write the runs alone. Rain: for a revised target, enter for the side that batted first the revised target minus 1 and the revised overs, and put the overs a side after a slash: \"149 in 44/44, 150/4 in 26.2/44\". No DLS targets are calculated. A match without a result: \"no result\", or leave it out. Do not enter super overs. In front of a line, \"v India:\" (the opponent) or \"Match 3:\" is possible, but no other text. If you only have the sums of all matches, use one line: \"Total: 1016 in 238.2, 851 in 250\", with all-out innings already counted as full overs. At most 100 matches, 10000 characters, 200 characters per line and 999 runs per innings; no thousands separators.";
const OVERS: &str = "The full overs of one innings in this competition: 20 for a T20, 50 for a one-day international, or another whole number from 1 to 65. A side that was all out counts as having faced all of them, unless the line gives the overs a side of a shortened match (\"127 all out in 25.1/42\"). The Hundred (100 balls) is not supported. Not used for a \"Total:\" line.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("matches").required().describe(MATCHES))
        .param(Param::integer("overs_per_innings").required().min(1.0).max(f64::from(core::MAX_OVERS)).describe(OVERS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct NetRunRate;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/net-run-rate",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate a cricket team's net run rate (NRR) for each match and a whole tournament, with the all-out rule",
    skill(
        description = "Calculates the net run rate (NRR) of one cricket team, per match and over a whole tournament: all runs scored ÷ all overs faced − all runs conceded ÷ all overs bowled. A side that was all out counts as having faced its full overs. The tournament figure comes from the sums; it is not the average of the matches. Returns result (the answer in words), net_run_rate, run_rate_for and run_rate_against with three decimals, runs_for, runs_against, overs_for and overs_against (the overs that count, as text in cricket notation: 97.2 is 97 overs and 2 balls), and the same per match in matches. Read the notes: they name the innings that were taken as a completed chase, shortened matches, and how 47.5 overs was read. Not included: DLS targets, what a team needs in its next match, The Hundred, and league tables of several teams (run it once per team).",
        parameters = schema_json()
    ),
)]
impl NetRunRate {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "net-run-rate", run) {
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
                "matches": { "type": "string", "description": MATCHES },
                "overs_per_innings": { "type": "integer", "minimum": 1, "maximum": 65, "description": OVERS }
            },
            "required": ["matches", "overs_per_innings"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "net-run-rate", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits and the examples in the description are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_MATCHES, core::MAX_CHARS, core::MAX_LINE, core::MAX_RUNS, core::MAX_OVERS), (100, 10_000, 200, 999, 65));
        for good in ["287/6 in 50, 243 all out in 47.2", "287/6, 50, 243/8, 50", "149 in 44/44, 150/4 in 26.2/44", "Total: 1016 in 238.2, 851 in 250"] {
            assert!(MATCHES.contains(good));
            call(json!({ "matches": good, "overs_per_innings": 50 })).unwrap();
        }
        for (innings, balls) in [("287/6 in 50", "50"), ("287/6 (50 ov)", "50"), ("287 off 50", "50"), ("127 all out in 25.1", "50")] {
            assert!(MATCHES.contains(innings));
            let r = call(json!({ "matches": format!("{innings} v 1 all out"), "overs_per_innings": 50 })).unwrap();
            assert_eq!(r["overs_for"], balls);
        }
    }

    // Wikipedia, "Net run rate": 552/100 − 510/97.333 = 5.52 − 5.24 = 0.28
    #[test]
    fn response_and_other_json_types() {
        let lines = ["287/6 in 50, 243 all out in 47.2", "265/8 in 50, 267/5 in 47.2"];
        let expected = json!({
            "result": "Net run rate (2 matches): +0.280",
            "net_run_rate": 0.28, "run_rate_for": 5.52, "run_rate_against": 5.24,
            "runs_for": 552, "overs_for": "100", "runs_against": 510, "overs_against": "97.2",
            "matches": [
                { "name": "Match 1", "score_for": "287/6", "overs_for": "50", "run_rate_for": 5.74, "score_against": "243 all out", "overs_against": "50", "run_rate_against": 4.86, "net_run_rate": 0.88 },
                { "name": "Match 2", "score_for": "265/8", "overs_for": "50", "run_rate_for": 5.3, "score_against": "267/5", "overs_against": "47.2", "run_rate_against": 5.641, "net_run_rate": -0.341 }
            ],
            "matches_left_out": 0,
            "notes": ["Taken as a chase that reached its target, which counts over the overs faced: Match 2 (267/5 in 47.2). If rain shortened the match, add the overs a side after a slash, such as \"149 in 44/44\"."]
        });
        assert_eq!(call(json!({ "matches": lines, "overs_per_innings": "50" })).unwrap(), expected);
        assert_eq!(call(json!({ "matches": lines.join("\n"), "overs_per_innings": 50 })).unwrap(), expected);
        for (body, message) in [
            (json!({}), "Enter at least one match"),
            (json!({ "matches": lines }), "Enter the overs per innings"),
            (json!({ "matches": [[1]], "overs_per_innings": 50 }), "must be text"),
            (json!({ "matches": lines, "overs_per_innings": "fifty" }), "whole number"),
            (json!({ "matches": lines, "overs_per_innings": 50, "team": "India" }), "unknown field `team`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
