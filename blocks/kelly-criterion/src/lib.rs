//! gizza-ai/kelly-criterion: bet and position size by the Kelly criterion. Thin wrapper: the
//! chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_kelly_criterion_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    win_probability: String,
    #[serde(deserialize_with = "text")]
    odds: String,
    #[serde(deserialize_with = "text")]
    odds_format: String,
    #[serde(deserialize_with = "text")]
    bankroll: String,
    #[serde(deserialize_with = "text")]
    kelly_fraction: String,
}

/// Agents often send 0.55 instead of "0.55".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be a number or text, such as 0.55 or \"55%\"")),
    }
}

/// Without an exponent. As text, a bankroll of 1.125 could be 1125 with a thousands point, but
/// a JSON number cannot, so it becomes 1.1250.
fn number_text(n: &serde_json::Number) -> String {
    let Some(v) = n.as_f64().filter(|_| n.is_f64()) else { return n.to_string() };
    let mut s = v.to_string();
    // 0.30000000000000004
    if s.split_once('.').is_some_and(|(_, fraction)| fraction.len() > 14) {
        s = format!("{v:.14}").trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if s.split_once('.').is_some_and(|(_, fraction)| fraction.len() == 3) {
        s.push('0');
    }
    s
}

fn run(a: Args) -> Result<core::Kelly, SkillError> {
    core::calculate(&core::Input {
        win_probability: &a.win_probability,
        odds: &a.odds,
        odds_format: &a.odds_format,
        bankroll: &a.bankroll,
        kelly_fraction: &a.kelly_fraction,
    })
    .map_err(SkillError::InvalidArgs)
}

const WIN_PROBABILITY: &str = "Your own estimate of the chance of winning, such as \"55%\", 0.55 or \"11/20\"; not the chance implied by the odds. Without a percent sign, a number below 1 is a fraction (0.55 is 55%, 0.5 is 50%) and one above 1 is a percentage (55 is 55%, 1.5 is 1.5%); exactly 1 is an error, because it could be 1% or 100%. 0%, or from 0.0001% to 99.9999%. One number: no ranges. In every field at most 100 characters; a decimal comma works (\"52,4%\"), exponents do not.";
const ODDS: &str = "What a win pays. For a bet that loses the whole stake if it is wrong: decimal odds (\"2.10\", with the stake), American (\"+110\", \"-110\", with the sign), fractional (\"11/10\", \"3 to 1\", \"evens\") or the price of a contract that pays 1 (\"40%\", \"40¢\"); from 1.0001 to 1,000,000 as decimal odds. For a trade or investment that can lose only part of its value: the gain and the loss as percentages of the position, gain first, such as \"20%/10%\" for +20% if it wins and -10% if it does not, for example at the stop-loss; the gain from 0.01% to 1,000,000%, the loss from 0.01% to 100%. A bare number below 100 is read as decimal odds, so 2 is a profit of 1 per 1 staked, not 2 to 1; a note says so where that is unclear. A bare number of 100 or more, a bare number of 1 or less, \"3:1\" and \"6-4\" are errors.";
const ODDS_FORMAT: &str = "How odds is written. auto (default) goes by the signs in it. Set it if a bare number is not decimal odds: american (150 is +150), fractional (1.5 is 1.5 to 1, a win/loss or reward-to-risk ratio), price (0.40 or 40 is 40 cents for a payout of 1), decimal (allows bare numbers from 100), gain_loss (20/10 is a gain of 20% or a loss of 10%; a bare number below 1 is an error, because 0.2 could be 20% or 0.2%).";
const BANKROLL: &str = "Optional. All the money set aside for betting or investing, to get the stake as an amount, such as 1000, \"$1,000\", \"1000 EUR\" or \"5k\". From 0.0001 to below 10^12. The currency is only repeated in the result. \"1,500\" is read as 1500, with a note where unclear; the text \"1.500\" is an error, because it could be 1500 or 1.5.";
const KELLY_FRACTION: &str = "Optional. The part of full Kelly to stake, from 0.001 to 1: \"half\", \"quarter\", \"1/2\", 0.25 or \"25%\". Default 1 (full Kelly). Many people use half or a quarter, because the win probability is only an estimate. 1 is full Kelly, not 1%; above 1 is an error, so write \"25%\" and not 25.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("win_probability").required().describe(WIN_PROBABILITY))
        .param(Param::string("odds").required().describe(ODDS))
        .param(Param::enumv("odds_format", ["auto", "decimal", "american", "fractional", "price", "gain_loss"]).default("auto").describe(ODDS_FORMAT))
        .param(Param::string("bankroll").describe(BANKROLL))
        .param(Param::string("kelly_fraction").describe(KELLY_FRACTION))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct KellyCriterion;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/kelly-criterion",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the optimal bet or position size with the Kelly criterion",
    skill(
        description = "Calculate the optimal bet or position size with the Kelly criterion, from the win probability and either the odds (decimal, American, fractional or a contract price) or the percentages a position gains and loses. For a bet: f = p - q / b, with b the profit per 1 staked and q = 1 - p. For a position that loses only part of its value: f = p / loss - q / gain. Returns summary, stake_percent (of the bankroll, after kelly_fraction; 0 means no bet), stake_amount (with a bankroll), full_kelly_percent (before kelly_fraction; negative if the bet loses money on average), break_even_probability_percent, expected_profit_percent (average profit as a percentage of the stake), growth_per_bet_percent (of the bankroll, compounded), risk_percent (of the bankroll, lost if it goes wrong), decimal_odds and american_odds (null for a trade), gain_percent, loss_percent and notes: read them, they say how unclear input was read. With gain and loss percentages the position can be above 100%, which needs borrowed money. For one bet at a time with two outcomes: several bets at once, pushes and commission are not included. The result is only as good as the win probability. Not financial or betting advice.",
        parameters = schema_json()
    ),
)]
impl KellyCriterion {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "kelly-criterion", run) {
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
                "win_probability": { "type": "string", "description": WIN_PROBABILITY },
                "odds": { "type": "string", "description": ODDS },
                "odds_format": { "type": "string", "enum": ["auto", "decimal", "american", "fractional", "price", "gain_loss"], "default": "auto", "description": ODDS_FORMAT },
                "bankroll": { "type": "string", "description": BANKROLL },
                "kelly_fraction": { "type": "string", "description": KELLY_FRACTION }
            },
            "required": ["win_probability", "odds"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "kelly-criterion", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Wikipedia, Kelly criterion: a 60% coin at even money is 20%, with a growth of 2.034% per bet.
    /// The other digits of the growth are from a numeric maximum in Python (see core/src/tests.rs).
    #[test]
    fn response() {
        let r = call(json!({ "win_probability": 0.6, "odds": 2.0, "bankroll": 25 })).unwrap();
        assert_eq!(r["stake_percent"], json!(20.0));
        assert_eq!(r["stake_amount"], json!(5.0));
        assert!((r["growth_per_bet_percent"].as_f64().unwrap() - 2.0340).abs() < 1e-3);
        assert_eq!((&r["decimal_odds"], &r["american_odds"], &r["currency"]), (&json!(2.0), &json!(100.0), &json!(null)));
        let r = call(json!({ "win_probability": "60%", "odds": "20%/20%" })).unwrap();
        assert_eq!((&r["stake_percent"], &r["risk_percent"], &r["decimal_odds"], &r["stake_amount"]), (&json!(100.0), &json!(20.0), &json!(null), &json!(null)));
    }

    #[test]
    fn json_numbers() {
        assert_eq!(call(json!({ "win_probability": 0.55, "odds": -110 })).unwrap()["full_kelly_percent"], json!(5.5));
        assert_eq!(call(json!({ "win_probability": 55, "odds": 150, "odds_format": "american" })).unwrap()["decimal_odds"], json!(2.5));
        assert_eq!(call(json!({ "win_probability": 0.30000000000000004, "odds": 5 })).unwrap()["win_probability_percent"], json!(30.0));
        assert_eq!(call(json!({ "win_probability": 0.6, "odds": 2.0, "bankroll": 1.125 })).unwrap()["bankroll"], json!(1.125));
        assert_eq!(call(json!({ "win_probability": 0.6, "odds": 1.909 })).unwrap()["decimal_odds"], json!(1.909));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!(core::MAX_CHARS, 100);
        assert_eq!((core::MIN_DECIMAL_ODDS, core::MAX_DECIMAL_ODDS, core::MIN_MOVE_PERCENT, core::MAX_GAIN_PERCENT), (1.0001, 1e6, 0.01, 1e6));
        assert_eq!((core::MIN_KELLY_FRACTION, core::MIN_BANKROLL, core::MAX_BANKROLL), (0.001, 0.0001, 1e12));
        assert_eq!((core::MIN_PROBABILITY, core::MAX_PROBABILITY), (1e-6, 1.0 - 1e-6));
        for (p, value) in [("55%", 55.0), ("0.55", 55.0), ("11/20", 55.0), ("0.5", 50.0), ("55", 55.0), ("1.5", 1.5), ("52,4%", 52.4), ("0", 0.0), ("0.0001%", 0.0001), ("99.9999%", 99.9999)] {
            assert_eq!(call(json!({ "win_probability": p, "odds": 2.5 })).unwrap()["win_probability_percent"], json!(value), "{p}");
        }
        for (odds, value) in [("2.10", 2.1), ("+110", 2.1), ("11/10", 2.1), ("3 to 1", 4.0), ("evens", 2.0), ("40%", 2.5), ("40¢", 2.5), ("2", 2.0)] {
            assert_eq!(call(json!({ "win_probability": 0.5, "odds": odds })).unwrap()["decimal_odds"], json!(value), "{odds}");
        }
        for odds in ["100", "1", "0.4", "3:1", "6-4", "1e3"] {
            assert!(call(json!({ "win_probability": 0.5, "odds": odds })).is_err(), "{odds}");
        }
        for (format, odds, value) in [("american", 150.0, 2.5), ("fractional", 1.5, 2.5), ("price", 0.4, 2.5), ("price", 40.0, 2.5), ("decimal", 100.0, 100.0), ("auto", 2.5, 2.5)] {
            assert_eq!(call(json!({ "win_probability": 0.5, "odds": odds, "odds_format": format })).unwrap()["decimal_odds"], json!(value), "{format}");
        }
        for (odds, fine) in [("20/10", true), ("20%/0.2%", true), ("20%/100%", true), ("20/0.2", false), ("20%/101%", false)] {
            assert_eq!(call(json!({ "win_probability": 0.5, "odds": odds, "odds_format": "gain_loss" })).is_ok(), fine, "{odds}");
        }
        for bankroll in ["1000", "$1,000", "1000 EUR", "5k", "1,500"] {
            assert!(call(json!({ "win_probability": 0.5, "odds": 3, "bankroll": bankroll })).is_ok(), "{bankroll}");
        }
        for (part, value) in [(json!("half"), 0.5), (json!("quarter"), 0.25), (json!("1/2"), 0.5), (json!(0.25), 0.25), (json!("25%"), 0.25), (json!(1), 1.0), (json!(0.001), 0.001), (json!(null), 1.0)] {
            assert_eq!(call(json!({ "win_probability": 0.5, "odds": 3, "kelly_fraction": part })).unwrap()["kelly_fraction"], json!(value), "{part}");
        }
        assert!(call(json!({ "win_probability": 0.5, "odds": 3, "kelly_fraction": 25 })).is_err());
        assert!(call(json!({ "win_probability": 0.5, "odds": 3, "bankroll": "1.500" })).is_err());
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "win_probability is missing"),
            (json!({ "win_probability": 0.5 }), "odds is missing"),
            (json!({ "win_probability": 0.5, "odds": 150 }), "Write +150 or -150"),
            (json!({ "win_probability": 0.5, "odds": 2, "odds_format": "hong kong" }), "Use one of: auto"),
            (json!({ "win_probability": [1] }), "must be a number or text"),
            (json!({ "win_probability": 0.5, "stake": 2 }), "unknown field `stake`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
