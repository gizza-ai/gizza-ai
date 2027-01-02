//! gizza-ai/lottery-odds-calculator: odds of every prize tier from the format of a lottery.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_lottery_odds_calculator_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    main: String,
    #[serde(default, deserialize_with = "text")]
    bonus: String,
    #[serde(default, deserialize_with = "text")]
    extra: String,
    #[serde(default, deserialize_with = "text")]
    paying: String,
}

/// Agents often send 1 instead of "1".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string().trim_end_matches(".0").to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text, such as \"5 of 69\", or \"5+1, 5+0, 4+1\" for a list of tiers")),
    }
}

#[derive(Serialize)]
struct Resp {
    result: String,
    format: String,
    possible_tickets: String,
    tiers: Vec<TierRow>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    main_only: Vec<MainRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    any_prize: Option<Chance>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

#[derive(Serialize)]
struct Chance {
    ways: String,
    probability: f64,
    one_in: f64,
}

#[derive(Serialize)]
struct TierRow {
    tier: String,
    main: u32,
    bonus: u32,
    #[serde(flatten)]
    chance: Chance,
    #[serde(skip_serializing_if = "Option::is_none")]
    pays: Option<bool>,
}

#[derive(Serialize)]
struct MainRow {
    main: u32,
    #[serde(flatten)]
    chance: Chance,
}

fn chance(ways: u128, total: u128) -> Chance {
    Chance {
        ways: ways.to_string(),
        probability: ways as f64 / total as f64,
        // The same rounding as in the text
        one_in: core::one_in(ways, total).parse().unwrap_or(f64::NAN),
    }
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let o = core::calculate(&a.main, &a.bonus, &a.extra, &a.paying).map_err(|e| SkillError::InvalidArgs(e.message()))?;
    Ok(Resp {
        result: o.headline(),
        format: o.format_text(),
        possible_tickets: o.total.to_string(),
        tiers: o
            .tiers
            .iter()
            .map(|t| TierRow {
                tier: o.label(t),
                main: t.main,
                bonus: t.bonus,
                chance: chance(t.ways, o.total),
                pays: o.any_prize.map(|_| t.pays),
            })
            .collect(),
        main_only: o.main_only.iter().map(|(main, ways)| MainRow { main: *main, chance: chance(*ways, o.total) }).collect(),
        any_prize: o.any_prize.map(|ways| chance(ways, o.total)),
        notes: o.notes,
    })
}

const MAIN: &str = "How many main numbers you pick and how many there are, such as \"5 of 69\" or \"6/49\" (also \"5 from 69\", \"5 out of 69\"). The pick comes first: 1 to 20 numbers, from a pool of at most 100. The lottery draws as many main numbers as you pick, so this is not for keno. Only the main numbers: the bonus goes in bonus and extra. Game names are not known. At most 100 characters.";
const BONUS: &str = "Kind of bonus ball; the kinds give different odds, so there is no default. none: no bonus ball. second_pool: you also pick one or more numbers from a separate set, as in Powerball and EuroMillions. same_pool: you pick no bonus number; after the main numbers, one or more extra balls are drawn from the numbers that are left in the main pool, as in many 6/49 games.";
const EXTRA: &str = "For second_pool (required there): how many you pick from it and how many there are, such as \"1 of 26\" or \"2/12\"; 1 to 10 numbers, from a pool of at most 100, and as many are drawn as you pick. A pool from 0 to 9 has ten numbers: \"1 of 10\". For same_pool: only how many bonus balls are drawn, 1 to 10, such as \"1\"; if empty, 1 is used, with a note. For none: leave empty, or write \"none\". At most 100 characters.";
const PAYING: &str = "Optional: the tiers that pay, to get the chance of any prize. Main + bonus numbers that match, with commas, semicolons or new lines between the tiers: \"5+1, 5+0, 4+1\". Each tier is exact, not \"at least\": 0+1 is the bonus ball without any main number. A main count alone, such as 4, covers 4 with or without the bonus ball; a note says so unless every 4 with a bonus is listed too. Forms such as 3+ and 3-6 are errors: list every tier. At most 3000 characters.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("main").required().describe(MAIN))
        .param(Param::enumv("bonus", ["none", "second_pool", "same_pool"]).required().describe(BONUS))
        .param(Param::string("extra").describe(EXTRA))
        .param(Param::string("paying").describe(PAYING))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct LotteryOddsCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/lottery-odds-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the odds of the jackpot and every smaller prize tier of a lottery from its format",
    skill(
        description = "Odds of the jackpot and of every other result of one lottery ticket in one draw, from the format of the lottery: pick k of n, without a bonus ball, with numbers from a second pool (5 of 69 plus 1 of 26), or with bonus balls drawn from the same pool (6 of 49 plus a bonus ball). Exact counts: C(k, m) × C(n − k, k − m), times the count for the bonus, over all tickets. Returns result (jackpot, and any prize if paying is given), format (how the input was read), possible_tickets, and tiers: every possible result, exactly main + bonus matches, with ways (the number of tickets with that result), probability (0 to 1) and one_in. main_only has the same for a count of main numbers with or without the bonus: use it for prizes that ignore the bonus ball, such as 3 of 6 in a 6/49 game. any_prize is the chance of any of the paying tiers. ways and possible_tickets are exact whole numbers as text; one_in is rounded to 2 decimals, or 4 below 10, unless it is whole. one_in is N in \"1 in N\"; the odds against are N − 1 to 1. Read the notes: they say how an unclear input was read. The format must be given, because game names are not known and formats change. Not included: prize amounts, expected value, taxes, several tickets or draws, multipliers, keno, choosing numbers.",
        parameters = schema_json()
    ),
)]
impl LotteryOddsCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "lottery-odds-calculator", run) {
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
                "main": { "type": "string", "description": MAIN },
                "bonus": { "type": "string", "enum": ["none", "second_pool", "same_pool"], "description": BONUS },
                "extra": { "type": "string", "description": EXTRA },
                "paying": { "type": "string", "description": PAYING }
            },
            "required": ["main", "bonus"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "lottery-odds-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_MAIN, core::MAX_SIZE, core::MAX_EXTRA), (20, 100, 10));
        assert_eq!((core::MAX_CHARS, core::MAX_PAYING_CHARS), (100, 3000));
    }

    #[test]
    fn response() {
        // By hand: C(5,2) = 10 tickets; 1, 2 × 1, 2 × 2, 1 × 2 and C(2,2) = 1 of them
        assert_eq!(
            call(json!({ "main": "2 of 5", "bonus": "same_pool", "extra": 1, "paying": "2+0, 1+1" })).unwrap(),
            json!({
                "result": "Jackpot: 1 in 10 (odds of 9 to 1 against)\nAny prize: 1 in 3.3333 (30%)",
                "format": "you pick 2 numbers from 5, and 2 are drawn; then 1 bonus ball from the other 3",
                "possible_tickets": "10",
                "tiers": [
                    { "tier": "2 + 0", "main": 2, "bonus": 0, "ways": "1", "probability": 0.1, "one_in": 10.0, "pays": true },
                    { "tier": "1 + 1", "main": 1, "bonus": 1, "ways": "2", "probability": 0.2, "one_in": 5.0, "pays": true },
                    { "tier": "1 + 0", "main": 1, "bonus": 0, "ways": "4", "probability": 0.4, "one_in": 2.5, "pays": false },
                    { "tier": "0 + 1", "main": 0, "bonus": 1, "ways": "2", "probability": 0.2, "one_in": 5.0, "pays": false },
                    { "tier": "0 + 0", "main": 0, "bonus": 0, "ways": "1", "probability": 0.1, "one_in": 10.0, "pays": false }
                ],
                "main_only": [
                    { "main": 2, "ways": "1", "probability": 0.1, "one_in": 10.0 },
                    { "main": 1, "ways": "6", "probability": 0.6, "one_in": 1.6667 },
                    { "main": 0, "ways": "3", "probability": 0.3, "one_in": 3.3333 }
                ],
                "any_prize": { "ways": "3", "probability": 0.3, "one_in": 3.3333 }
            })
        );
        let plain = call(json!({ "main": "6/49", "bonus": "none" })).unwrap();
        assert_eq!((&plain["tiers"][0]["tier"], &plain["tiers"][0]["pays"], &plain["any_prize"]), (&json!("6"), &Value::Null, &Value::Null));
    }

    #[test]
    fn other_json_types_and_errors() {
        // powerball.com: 1 in 292,201,338
        let r = call(json!({ "main": "5/69", "bonus": "second_pool", "extra": "1/26", "paying": null })).unwrap();
        assert_eq!(r["tiers"][0]["one_in"], json!(292201338.0));
        assert_eq!(call(json!({ "main": "6/49", "bonus": "same_pool", "extra": 1.0 })).unwrap()["notes"], Value::Null);
        for (body, message) in [
            (json!({}), "Enter the main numbers"),
            (json!({ "main": "6/49" }), "Choose the kind of bonus ball"),
            (json!({ "main": "5/69", "bonus": "second_pool" }), "1 of 26"),
            (json!({ "main": 6, "bonus": "none" }), "could not be read as the main numbers"),
            (json!({ "main": "6/49", "bonus": true }), "must be text"),
            (json!({ "main": "6/49", "bonus": "none", "paying": ["3", "4"] }), "must be text"),
            (json!({ "main": "6/49", "bonus": "none", "tickets": 2 }), "unknown field `tickets`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
