//! gizza-ai/portfolio-rebalance: buys and sells that bring a portfolio to its target allocation.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_portfolio_rebalance_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    holdings: String,
    targets: String,
    #[serde(deserialize_with = "amount")]
    cash_flow: String,
    method: String,
    whole_shares: bool,
}

/// Agents often send 5000 instead of "5000".
fn amount<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(match n.as_f64().filter(|_| n.is_f64()) {
            None => n.to_string(),
            // Cents, without floating-point noise. A number of thousands is never meant here.
            Some(v) if (v * 100.0 - (v * 100.0).round()).abs() < 1e-6 => format!("{v:.2}"),
            Some(v) => format!("{v:.8}"),
        }),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("cash_flow must be a number or text, such as 5000 or \"-2000\"")),
    }
}

fn run(a: Args) -> Result<core::Rebalance, SkillError> {
    core::calculate(&core::Input {
        holdings: &a.holdings,
        targets: &a.targets,
        cash_flow: &a.cash_flow,
        method: &a.method,
        whole_shares: a.whole_shares,
    })
    .map_err(SkillError::InvalidArgs)
}

const HOLDINGS: &str = "What is held now, one holding per line: a name and its value, such as \"Stocks, 70000\", or a name, shares @ price, such as \"VTI, 120 @ 250.50\". Put a comma and a space, a tab or a semicolon after the name; a number with a decimal comma (\"70.000,00\") needs the tab or semicolon. For something you want to buy but do not own yet, write 0, or \"BND, 0 @ 72.10\" to get a number of shares. The target can follow on the same line with a percent sign (\"Stocks, 70000, 60%\"); then pass an empty text for targets. To rebalance by asset class, use the class as the name; lines with the same name are added up. A second number without a percent sign or @ is an error, and so is \"S&P 500,100\" without the space. One currency only, such as $, € or CHF; ¥ means yen, so write CNY for yuan. \"1,500\" is read as 1500, with a note where unclear; \"1.500\" as a value is an error unless other numbers show which sign is the decimal one, and as shares or a price it is 1.5, with a note where unclear. Negative values (loans, margin debt, short positions) are errors. At most 200 holdings, 20,000 characters, names of 100 characters, and every number below 10^12. Prices are not looked up.";
const TARGETS: &str = "The wanted percentage for each holding, with the same names as in holdings (upper and lower case do not matter): \"Stocks 60%, Bonds 30%, Cash 10%\", or one per line. \"60/30/10\" without names follows the order of the holdings. The targets must add up to 100%; between 99.75% and 100.25% they are scaled to 100%, with a note. Fractions that add up to 1 (0.6, 0.3, 0.1) work too. Every holding needs a target; 0% sells all of it. A name that is not among the holdings is counted as 0 now, with a note. Use a point for decimals (33.3%); \"Stocks 33,3%\" is an error. At most 20,000 characters. Pass an empty text if the lines in holdings have the percentages.";
const CASH_FLOW: &str = "Optional. Money to invest at the same time (5000), or to withdraw (-2000, less than the total value). In the currency of the holdings, with at most 2 decimals, and none in yen, won or dong; \"1,5\" is read as 1.5, with a note; \"1.500\" is an error unless the holdings show which sign is the decimal one. Default 0.";
const METHOD: &str = "buy_and_sell (default) trades until every holding is at its target. cash_flow_only never sells when money is added and never buys when money is withdrawn: cash_flow goes to, or comes from, the holdings that are furthest from their target relative to its size; the targets may then not be reached. It needs a cash_flow.";
const WHOLE_SHARES: &str = "true trades only whole shares, for holdings written as shares @ price. Each holding goes to the number of shares nearest to its target, as far as the money allows; it never spends more than is available and reports what is left over. Another share is sold only if that brings the holding closer to its target, or if a withdrawal needs it (with a note if a holding then ends further from its target than before). Selling out also sells a part of a share. Default false: parts of a share are possible.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("holdings").required().describe(HOLDINGS))
        .param(Param::string("targets").required().describe(TARGETS))
        .param(Param::string("cash_flow").describe(CASH_FLOW))
        .param(Param::enumv("method", ["buy_and_sell", "cash_flow_only"]).default("buy_and_sell").describe(METHOD))
        .param(Param::boolean("whole_shares").default(false).describe(WHOLE_SHARES))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct PortfolioRebalance;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/portfolio-rebalance",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the buys and sells that bring a portfolio to its target allocation",
    skill(
        description = "Calculate the exact buys and sells that bring a portfolio to its target allocation, from the current holdings and the target percentages. Can invest new money or withdraw money at the same time, with or without selling, and in whole shares. Returns summary (the trades in words, sells first), trades (for every holding: action buy, sell or hold, amount, shares if a price was given, current, target and new percentage), current_total, cash_flow, new_total, total_buys, total_sells, left_over (not invested because of whole shares), cash_flow_to_reach_targets (with cash_flow_only: what it would take in total) and notes: read them, they say how unclear input was read. Amounts are rounded to cents (yen, won and dong to whole units) and add up exactly. Prices are not looked up; taxes, fees and spreads are not included. Not financial advice.",
        parameters = schema_json()
    ),
)]
impl PortfolioRebalance {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "portfolio-rebalance", run) {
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
                "holdings": { "type": "string", "description": HOLDINGS },
                "targets": { "type": "string", "description": TARGETS },
                "cash_flow": { "type": "string", "description": CASH_FLOW },
                "method": { "type": "string", "enum": ["buy_and_sell", "cash_flow_only"], "default": "buy_and_sell", "description": METHOD },
                "whole_shares": { "type": "boolean", "default": false, "description": WHOLE_SHARES }
            },
            "required": ["holdings", "targets"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "portfolio-rebalance", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// calculator.academy, example 1: $52,000 / $22,000 / $6,000 at 60/30/10.
    #[test]
    fn response() {
        let r = call(json!({ "holdings": "Stocks, $52,000\nBonds, $22,000\nGold, $6,000", "targets": "Stocks 60%, Bonds 30%, Gold 10%" })).unwrap();
        assert_eq!(r["summary"], "Sell $4,000.00 of Stocks. Buy $2,000.00 of Bonds. Buy $2,000.00 of Gold.");
        assert_eq!(r["trades"][0], json!({ "name": "Stocks", "action": "sell", "amount": 4000.0, "shares": null, "price": null, "current_value": 52000.0, "current_percent": 65.0, "target_percent": 60.0, "new_value": 48000.0, "new_percent": 60.0 }));
        assert_eq!((&r["total_buys"], &r["total_sells"], &r["left_over"], &r["currency"]), (&json!(4000.0), &json!(4000.0), &json!(0.0), &json!("$")));
        assert_eq!(r["notes"], json!([]));
    }

    #[test]
    fn json_cash_flow() {
        for (value, read) in [(json!(1000), 1000.0), (json!(-250.5), -250.5), (json!(1.5), 1.5), (json!(1234.1), 1234.1), (json!("$1,000"), 1000.0), (json!(null), 0.0), (json!(""), 0.0)] {
            let r = call(json!({ "holdings": "A, 600\nB, 400", "targets": "50/50", "cash_flow": value })).unwrap();
            assert_eq!(r["cash_flow"], json!(read));
        }
        for value in [json!([1]), json!(1.125), json!(1e300)] {
            assert!(call(json!({ "holdings": "A, 600\nB, 400", "targets": "50/50", "cash_flow": value })).is_err(), "{value}");
        }
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_HOLDINGS, core::MAX_NAME), (20_000, 200, 100));
        let ok = |h: &str, t: &str| call(json!({ "holdings": h, "targets": t }));
        for h in ["Stocks, 70000\nBonds, 30000", "Stocks\t70000\nBonds\t30000", "Stocks; 70000\nBonds; 30000", "Stocks, 700 @ 100.00\nBonds, 30000"] {
            for t in ["Stocks 60%, Bonds 40%", "stocks 60%\nBONDS 40%", "60/40", "Stocks 0.6, Bonds 0.4"] {
                assert_eq!(ok(h, t).unwrap()["trades"][0]["amount"], json!(10000.0), "{h} {t}");
            }
        }
        assert_eq!(ok("Stocks, 70000, 60%\nBonds, 30000, 40%", "").unwrap()["trades"][1]["amount"], json!(10000.0));
        assert_eq!(ok("VTI, 100 @ 72.10\nBND, 0 @ 72.10", "50/50").unwrap()["trades"][1]["shares"], json!(50.0));
        assert_eq!(ok("A, 1\nB, 1", "A 49.75%, B 50%").unwrap()["notes"].as_array().unwrap().len(), 1);
        assert_eq!(ok("A, 1\nB, 1", "A 50.25%, B 50%").unwrap()["notes"].as_array().unwrap().len(), 1);
        for (h, t) in [("A, 1\nB, 1", "A 49.74%, B 50%"), ("A, 1\nB, 1", "A 50.26%, B 50%"), ("A, 1.500\nB, 1", "50/50"), ("A, -5\nB, 9", "50/50"), ("A, 1\nB, 1", "A 100%"), ("A, $5\nB, €5", "50/50")] {
            assert!(ok(h, t).is_err(), "{h} {t}");
        }
        assert!(call(json!({ "holdings": "A, 1\nB, 1", "targets": "50/50", "method": "cash_flow_only" })).is_err());
        assert!(call(json!({ "holdings": "A, 1\nB, 1", "targets": "50/50", "cash_flow": -2 })).is_err());
        assert!(call(json!({ "holdings": "A, 1\nB, 1", "targets": "50/50", "cash_flow": -1.99 })).is_ok());
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "holdings is missing"),
            (json!({ "holdings": "A, 1" }), "targets is missing"),
            (json!({ "holdings": "A, 1", "targets": "A 100%", "method": "sell" }), "Use one of: buy_and_sell, cash_flow_only"),
            (json!({ "holdings": "A, 1", "tolerance": 5 }), "unknown field `tolerance`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
