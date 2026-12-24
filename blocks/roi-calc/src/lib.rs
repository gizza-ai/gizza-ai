//! gizza-ai/roi-calc: return on investment and annualized ROI. Thin wrapper: the chat schema
//! is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_roi_calc_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    cost: String,
    #[serde(deserialize_with = "text")]
    returned: String,
    #[serde(deserialize_with = "text")]
    returned_is: String,
    #[serde(deserialize_with = "text")]
    period: String,
    #[serde(deserialize_with = "text")]
    period_unit: String,
    #[serde(deserialize_with = "text")]
    start_date: String,
    #[serde(deserialize_with = "text")]
    end_date: String,
}

/// Agents often send 10000 instead of "10000".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be a number or text, such as 10000 or \"3 years\"")),
    }
}

/// Without an exponent. The text 1.125 could be 1125 with a thousands point, but a JSON
/// number cannot, so it becomes 1.1250.
fn number_text(n: &serde_json::Number) -> String {
    let Some(v) = n.as_f64().filter(|_| n.is_f64()) else { return n.to_string() };
    let mut s = v.to_string();
    // 0.30000000000000004
    if s.split_once('.').is_some_and(|(_, fraction)| fraction.len() > core::MAX_DECIMALS) {
        s = format!("{v:.*}", core::MAX_DECIMALS);
    }
    if s.split_once('.').is_some_and(|(_, fraction)| fraction.len() == 3) {
        s.push('0');
    }
    s
}

fn run(a: Args) -> Result<core::Roi, SkillError> {
    core::calculate(&core::Input {
        cost: &a.cost,
        returned: &a.returned,
        returned_is: &a.returned_is,
        period: &a.period,
        period_unit: &a.period_unit,
        start_date: &a.start_date,
        end_date: &a.end_date,
    })
    .map_err(SkillError::InvalidArgs)
}

const COST: &str = "Total amount invested, such as 10000 or \"$10,000\", with buying fees and later payments added. Above 0 and below 10^12, at most 8 decimals. In all amounts: a currency sign or ISO code is optional, must be the same everywhere and is not converted; k, m (million) and bn work; \"1,234.5\" and \"1.234,5\" work; \"1,500\" is read as 1500 and \"12,5\" as 12.5, with a note where unclear; the text \"1.500\" is an error, because it could be 1500 or 1.5 (a JSON number 1.125 is fine). One total: no sums, ranges, percentages or exponents. At most 100 characters per field.";
const RETURNED: &str = "By default everything received back, INCLUDING the amount invested, such as 12500 for a gain of 2500 on 10000. For an investment still held, its value now. Add dividends, interest or rent received and subtract selling fees. 0 is a total loss. To enter only the gain or loss, set returned_is to profit. An amount of money that follows the rules of cost.";
const RETURNED_IS: &str = "What returned is: total (everything received back, including the amount invested; 0 or more) or profit (only the gain, such as 2500; negative for a loss, such as -2500; \"(2,500)\" is read as a loss, with a note). Default total. A note says so if the other one looks likely.";
const PERIOD: &str = "Optional. How long the investment was held, such as \"3 years\", \"18 months\", \"90 days\" or \"1 year 6 months\"; quarters and weeks work too. Needed for annualized ROI, unless both dates are given. The unit must be here or in period_unit; without one it is an error. From 1 day to 200 years. A month is 1/12 of a year, a year has 365 days. 1.6 years is 19.2 months, not 1 year 6 months.";
const PERIOD_UNIT: &str = "Unit of period if it is a bare number. A different unit written in period is used instead, with a note. Ignored without period.";
const START_DATE: &str = "Optional, instead of period: the day of the investment as YYYY-MM-DD, such as 2021-03-31. Needs end_date. Other date orders are an error.";
const END_DATE: &str = "The day it was sold, or today's date if still held, as YYYY-MM-DD. After start_date, at most 200 years. The days between the dates are divided by 365, as in Excel's XIRR, so leap days make three calendar years slightly more than 3; use period for exact years. If period is given too, it must agree with the dates within 3 days and is used, with a note.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("cost").required().describe(COST))
        .param(Param::string("returned").required().describe(RETURNED))
        .param(Param::enumv("returned_is", ["total", "profit"]).default("total").describe(RETURNED_IS))
        .param(Param::string("period").describe(PERIOD))
        .param(Param::enumv("period_unit", ["years", "months", "weeks", "days"]).describe(PERIOD_UNIT))
        .param(Param::string("start_date").describe(START_DATE))
        .param(Param::string("end_date").describe(END_DATE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct RoiCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/roi-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate return on investment (ROI) and annualized ROI",
    skill(
        description = "Calculate return on investment (ROI) from the cost and the amount returned (the total received back, or only the profit or loss), and the annualized ROI from the holding period or two dates. ROI = profit / cost. Annualized ROI = (total returned / cost)^(1 / years) - 1, compounded. Returns summary, roi_percent, annualized_roi_percent, simple_annual_roi_percent (ROI / years, not compounded), profit, cost, total_returned, multiple, currency, holding_years, holding_days (with dates) and notes: read them, they say how unclear input was read. annualized_roi_percent is null without a holding period, after losing more than the cost, and above 1,000,000% per year. Under one year the yearly figures are only a projection. For one payment in and one total back: with money added or taken out at different times use an IRR tool. Taxes, inflation and risk are not included. Not financial advice.",
        parameters = schema_json()
    ),
)]
impl RoiCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "roi-calc", run) {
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
                "cost": { "type": "string", "description": COST },
                "returned": { "type": "string", "description": RETURNED },
                "returned_is": { "type": "string", "enum": ["total", "profit"], "default": "total", "description": RETURNED_IS },
                "period": { "type": "string", "description": PERIOD },
                "period_unit": { "type": "string", "enum": ["years", "months", "weeks", "days"], "description": PERIOD_UNIT },
                "start_date": { "type": "string", "description": START_DATE },
                "end_date": { "type": "string", "description": END_DATE }
            },
            "required": ["cost", "returned"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "roi-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Annualized rate from Python 3 `decimal`, 50 digits.
    #[test]
    fn response() {
        let r = call(json!({ "cost": 10000, "returned": 12500, "period": 3, "period_unit": "years" })).unwrap();
        assert_eq!(r, json!({
            "summary": "ROI is 25.00%: a profit of 2,500 on a cost of 10,000. Annualized (compounded) that is 7.72% per year over 3 years.",
            "roi_percent": 25.0, "annualized_roi_percent": 7.72173450159, "simple_annual_roi_percent": 8.33333333333,
            "profit": 2500.0, "cost": 10000.0, "total_returned": 12500.0, "multiple": 1.25, "currency": null, "holding_years": 3.0, "notes": []
        }));
        let r = call(json!({ "cost": "€100", "returned": -10, "returned_is": "profit" })).unwrap();
        assert_eq!((&r["roi_percent"], &r["annualized_roi_percent"], &r["currency"]), (&json!(-10.0), &json!(null), &json!("€")));
        let r = call(json!({ "cost": 100, "returned": 10, "returned_is": "profit", "start_date": "2024-02-29", "end_date": "2025-02-28" })).unwrap();
        assert_eq!((&r["holding_days"], &r["annualized_roi_percent"]), (&json!(365), &json!(10.0)));
    }

    #[test]
    fn json_numbers() {
        for (cost, value) in [(json!(1.125), 1.125), (json!(0.30000000000000004), 0.3), (json!(1e6), 1e6), (json!(1234.567), 1234.567)] {
            assert_eq!(call(json!({ "cost": cost, "returned": 2 })).unwrap()["cost"], json!(value));
        }
        assert_eq!(call(json!({ "cost": 1, "returned": 2, "period": 1.125, "period_unit": "months" })).unwrap()["holding_years"], json!(0.09375));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_DECIMALS, core::MAX_INT_DIGITS, core::MAX_YEARS, core::MAX_ANNUALIZED), (100, 8, 12, 200.0, 1e6));
        for (cost, value) in [("$10,000", 1e4), ("1,234.5", 1234.5), ("1.234,5", 1234.5), ("1,500", 1500.0), ("12,5", 12.5), ("5k", 5e3), ("5m", 5e6), ("5bn", 5e9), ("USD 5", 5.0)] {
            assert_eq!(call(json!({ "cost": cost, "returned": 1, "returned_is": "profit" })).unwrap()["cost"], json!(value), "{cost}");
        }
        for cost in ["1.500", "1e5", "5+5", "5-6", "20%"] {
            assert!(call(json!({ "cost": cost, "returned": 1, "returned_is": "profit" })).is_err(), "{cost}");
        }
        for period in ["3 years", "18 months", "90 days", "1 year 6 months", "2 quarters", "5 weeks", "1 day", "200 years"] {
            assert!(call(json!({ "cost": 100, "returned": 0.001, "returned_is": "profit", "period": period })).unwrap()["annualized_roi_percent"].is_number(), "{period}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "cost is missing"),
            (json!({ "cost": 100 }), "returned is missing"),
            (json!({ "cost": 100, "returned": 120, "period": 3 }), "years, months or days"),
            (json!({ "cost": 100, "returned": 120, "period": 3, "period_unit": "decades" }), "Use one of: years"),
            (json!({ "cost": [1] }), "must be a number or text"),
            (json!({ "cost": 100, "returned": 120, "fees": 2 }), "unknown field `fees`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
