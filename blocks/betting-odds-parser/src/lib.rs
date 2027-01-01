//! gizza-ai/betting-odds-parser: betting odds in any form to all the others.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_betting_odds_parser_core as core;
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "list")]
    odds: String,
    #[serde(deserialize_with = "text")]
    odds_format: String,
    #[serde(deserialize_with = "text")]
    mode: String,
    #[serde(deserialize_with = "text")]
    stake: String,
}

/// Agents often send 3.5 instead of "3.5".
fn plain(v: Value) -> Result<String, String> {
    match v {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err("every parameter must be text or a number, such as \"5/2\" or 3.5".into()),
    }
}

fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let v = Value::deserialize(d)?;
    // A JSON number has no thousands separator, so 1.125 is not 1125.
    let number = v.is_f64();
    let mut s = plain(v).map_err(serde::de::Error::custom)?;
    if number && s.split_once('.').is_some_and(|(_, f)| f.len() == 3) {
        s.push('0');
    }
    Ok(s)
}

/// Also takes ["5/2", 3.5].
fn list<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::Array(items) => items.into_iter().map(plain).collect::<Result<Vec<_>, _>>().map(|v| v.join("\n")),
        v => plain(v),
    }
    .map_err(serde::de::Error::custom)
}

fn run(a: Args) -> Result<core::Odds, SkillError> {
    core::calculate(&core::Input { odds: &a.odds, odds_format: &a.odds_format, mode: &a.mode, stake: &a.stake }).map_err(SkillError::InvalidArgs)
}

const ODDS: &str = "One value or a list, such as \"5/2\", \"3.50\", \"+250\", \"-120\", \"evens\", \"40%\", \"5 to 2\" or \"1 in 5\". Separate values with semicolons or new lines (commas and spaces work if they are clear), or send a JSON array, where every comma separates. A name can go before a colon: \"Home: 2.10; Draw: 3.40; Away: 3.60\". It can be a number or end in one: \"1: 2.10; X: 3.40; 2: 3.60\" and \"Team 1:2.10\" work, but \"Team 1:2\" and \"1: 2\" are errors, because 1:2 is also a fraction; write \"Team 1: 2.00\". At most 200 values (50 for market and parlay) and 20000 characters; numbers up to 15 digits. Possible are odds from 1/10000 to 1000000/1. Always write the sign of American odds: a plain 150 is an error, because it could be American or decimal. A plain 2.5 is read as decimal odds, with a note. 5:2 and 5-2 are read as 5/2 (profit first), with a note; a time such as 12:30 is an error. Write fractions with whole numbers: 1/2.10 is an error, only 2.5/1 is read as 2.5 to 1, with a note. \"4/1 on\" is 1/4; \"1/4 on\" is an error. Values from 0 to 1 without a sign need odds_format. \"2.10/3.40\" and \"2,10\" are errors, because they could be one value or two; a comma is fine if it is clearly a decimal comma, as in \"2,10; 3,40\". A form can also go before one value: \"Malay: -0.5\".";
const FORMAT: &str = "The form of plain numbers in odds. auto (default) reads numbers with a sign from 100 up as American, -1 to 0 as Malay and plain numbers above 1 as decimal; it asks for the form when two are likely. Set it if you know it: always for hong_kong and indonesian, for positive malay odds, and for american odds without a sign. hong_kong is the profit per 1 staked; indonesian is 1 and up or -1 and down; malay is from -1 to 1; probability takes 40 or 0.40. A number with a sign from 100 up, such as +250, is American and an error with every form except auto and american. Fractions, percentages and evens are always read as they are written, except that with probability a fraction such as 1/4 is a probability.";
const MODE: &str = "convert (default): every value on its own. market: the values are all the outcomes of one market, of which exactly one wins (2 to 50); adds the sum of the implied probabilities, the overround, and fair probabilities and odds by proportional scaling. parlay: one bet on all the values together, also called accumulator (2 to 50 legs, combined decimal odds up to 10^12); multiplies the decimal odds.";
const STAKE: &str = "Optional amount for profit and total_return, such as \"100\", \"$25.50\" or \"EUR 100\" (a common symbol or an ISO 4217 code). Above 0, at most 1000000000, at most 2 decimals and 40 characters. In convert and market it is the stake of each bet, in parlay of the whole bet. Profit is rounded to cents. \"1,500\" is read as 1500, with a note; \"1.500\" is an error, because it could be 1500 or 1.50. The total return can be at most 10^12.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("odds").required().describe(ODDS))
        .param(Param::enumv("odds_format", core::FORMS).default("auto").describe(FORMAT))
        .param(Param::enumv("mode", core::MODES).default("convert").describe(MODE))
        .param(Param::string("stake").describe(STAKE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct BettingOddsParser;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/betting-odds-parser",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert betting odds between decimal, fractional, American, Hong Kong, Indonesian and Malay, with implied probability",
    skill(
        description = "Reads betting odds in any common form and gives all the others. Example: {\"odds\": \"5/2\"} is 3.5 decimal, +250 American and 28.57% implied probability. A market with its margin removed: {\"odds\": \"-110; -110\", \"mode\": \"market\"}. A parlay: {\"odds\": \"2.10; 5/4; -120\", \"mode\": \"parlay\", \"stake\": \"10\"}. Returns summary; values, each with input, read_as (the form it was read as), decimal, fractional (exact, lowest terms), customary_fraction (the nearest fraction bookmakers print; only equal if customary_is_exact), american (not rounded; american_rounded and its probability if it is not whole), hong_kong, indonesian, malay, implied_probability_percent, and with a stake profit and total_return; for market also fair per value, and market with total_implied_probability_percent, overround_percent, hold_percent (1 - 1/total) and method; for parlay also parlay; and notes: read them, they say how unclear input was read. Numbers are calculated as exact fractions and rounded only for output (6 decimals, more for small values). Implied probabilities of single values include the bookmaker's margin. Fair odds use proportional scaling, which is one of several methods. No live odds, no advice on bets, no each-way or Asian handicap settlement, no tax. For the size of a bet use kelly-criterion.",
        parameters = schema_json()
    ),
)]
impl BettingOddsParser {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "betting-odds-parser", run) {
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
                "odds": { "type": "string", "description": ODDS },
                "odds_format": { "type": "string", "enum": ["auto", "decimal", "fractional", "american", "hong_kong", "indonesian", "malay", "probability"], "default": "auto", "description": FORMAT },
                "mode": { "type": "string", "enum": ["convert", "market", "parlay"], "default": "convert", "description": MODE },
                "stake": { "type": "string", "description": STAKE }
            },
            "required": ["odds"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "betting-odds-parser", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// https://www.sportsbookreview.com/picks/tools/odds-converter/: -125 = 1.8 = 4/5 = 0.8 Hong
    /// Kong = -1.25 Indonesian = 0.8 Malay = 55.56%.
    #[test]
    fn response() {
        let r = call(json!({ "odds": -125, "stake": 100 })).unwrap();
        assert_eq!(r["values"], json!([{
            "input": "-125", "read_as": "american", "decimal": 1.8, "fractional": "4/5", "customary_fraction": "4/5", "customary_is_exact": true, "customary_decimal": 1.8,
            "american": "-125", "hong_kong": 0.8, "indonesian": -1.25, "malay": 0.8, "implied_probability_percent": 55.555556, "profit": 80.0, "total_return": 180.0
        }]));
        assert_eq!((&r["mode"], &r["stake"], &r["notes"]), (&json!("convert"), &json!(100.0), &json!([])));
        assert!(r.get("market").is_none() && r.get("parlay").is_none());
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_VALUES, core::MAX_OUTCOMES, core::MAX_CHARS, core::MAX_STAKE, core::MAX_STAKE_CHARS), (200, 50, 20_000, 1_000_000_000, 40));
        assert_eq!((core::MIN_PROFIT, core::MAX_PROFIT, core::MAX_COMBINED), ((1, 10_000), 1_000_000, 1_000_000_000_000));
        let decimals = |body: Value| -> Vec<f64> { call(body).unwrap()["values"].as_array().unwrap().iter().map(|v| v["decimal"].as_f64().unwrap()).collect() };
        assert_eq!(decimals(json!({ "odds": "5/2; 3.50; +250; -120; evens; 40%; 5 to 2; 1 in 5; 5:2; 5-2; Malay: -0.5" })), [3.5, 3.5, 3.5, 1.833333, 2.0, 2.5, 3.5, 5.0, 3.5, 3.5, 3.0]);
        assert_eq!(decimals(json!({ "odds": ["5/2", 3.5, "+250", -120] })), [3.5, 3.5, 3.5, 1.833333]);
        assert_eq!(decimals(json!({ "odds": [40, "0.40", "1/4"], "odds_format": "probability" })), [2.5, 2.5, 4.0]);
        assert_eq!(decimals(json!({ "odds": "1: 2.10; X: 3.40; 2: 3.60; Team 1:2.10; Team 1: 2.00; 2.5/1; 4/1 on" })), [2.1, 3.4, 3.6, 2.1, 2.0, 3.5, 1.25]);
        assert_eq!(decimals(json!({ "odds": [2, 3] })), decimals(json!({ "odds": "[2,3]" })));
        for odds in ["Team 1:2", "1: 2", "12:30", "1/2.10", "1/4 on"] {
            assert!(call(json!({ "odds": odds })).is_err(), "{odds}");
        }
        for form in ["decimal", "fractional", "hong_kong", "indonesian", "malay", "probability"] {
            assert!(call(json!({ "odds": "+250", "odds_format": form })).is_err(), "{form}");
        }
        let r = call(json!({ "odds": "-110; -110", "mode": "market" })).unwrap();
        assert_eq!((&r["values"][0]["fair"]["decimal"], &r["market"]["total_implied_probability_percent"], &r["market"]["hold_percent"]), (&json!(2.0), &json!(104.761905), &json!(4.545455)));
        let r = call(json!({ "odds": "2.10; 5/4; -120", "mode": "parlay", "stake": "10" })).unwrap();
        // 2.1 * 2.25 * 11/6 = 8.6625
        assert_eq!((&r["parlay"]["decimal"], &r["parlay"]["profit"], &r["parlay"]["total_return"]), (&json!(8.6625), &json!(76.63), &json!(86.63)));
        assert!(call(json!({ "odds": 3, "stake": 1.125 })).unwrap_err().contains("2 decimals"));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "odds is missing"),
            (json!({ "odds": {} }), "must be text or a number"),
            (json!({ "odds": "2", "format": "decimal" }), "unknown field `format`"),
            (json!({ "odds": 150 }), "could be American or decimal odds"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
