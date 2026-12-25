//! gizza-ai/xirr-calculator: money-weighted yearly return of dated cash flows. Thin wrapper:
//! the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_xirr_calculator_core as core;
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    cash_flows: String,
    #[serde(default)]
    date_format: Option<String>,
}

fn run(a: Args) -> Result<core::Xirr, SkillError> {
    core::calculate(&a.cash_flows, a.date_format.as_deref().unwrap_or("")).map_err(SkillError::InvalidArgs)
}

const CASH_FLOWS: &str = "One cash flow per line, the date and the amount, such as \"2023-01-15, -10000\\n2023-07-01, -5000\\n2024-12-31, 17250\" (semicolons instead of line breaks also work). MINUS for money paid in (deposits, purchases), no sign for money received (withdrawals, sales, dividends). If the investment is still held, add its value today as a last positive line. At least one amount of each kind and two different dates. Any order; amounts on the same day are added up. Dates: best YYYY-MM-DD; \"31 Jan 2024\", \"Jan 31, 2024\" and 31/01/2024 also work (see date_format); times and UTC offsets are ignored; years 1800 to 2400. Amounts: below 10^12, rounded to 8 decimals; a currency sign or common ISO code is optional and must be the same everywhere. \"1,500\" is read as 1500, with a note where unclear; \"1.500\" is an error unless another amount shows the decimal mark; a decimal comma (\"12,50\") needs a semicolon, tab or space after the date; \"(500)\" is read as -500, with a note. No other columns, percentages, exponents or short forms such as 5k. A header line without digits is skipped. At most 2000 cash flows and 100000 characters.";
const DATE_FORMAT: &str = "Order of numeric dates such as 03/04/2024: day_first is 3 April, month_first is March 4. With auto (default) another date in the list, such as 25/04/2024, decides, with a note; if none does, it is an error. Ignored for YYYY-MM-DD and for dates with the name of the month.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("cash_flows").required().describe(CASH_FLOWS))
        .param(Param::enumv("date_format", ["auto", "day_first", "month_first"]).default("auto").describe(DATE_FORMAT))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct XirrCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/xirr-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the yearly return (XIRR) of deposits and withdrawals on any dates",
    skill(
        description = "Calculate XIRR, the money-weighted yearly return (internal rate of return) of cash flows on irregular dates, such as deposits into and withdrawals from an investment, a savings plan or a loan. Same definition as Excel's XIRR: the rate at which the sum of amount / (1 + rate)^(days / 365) is 0, with 365 days also in leap years. Finds every rate between -99.9999999% and 1,000,000,000% by bracketing, without a guess. Returns summary, xirr_percent (per year), rates_percent (all rates that fit), period_return_percent (over the whole time, not per year), paid_in, received, net, currency, first_date, last_date, days, cash_flows, sign_changes and notes: read them, they say how unclear input was read. If the amounts change between minus and plus more than once, several rates can fit; then xirr_percent is the one closest to 10%, a note lists all, and none is a reliable return. xirr_percent is null if no rate fits or it is outside that range. Under a year the yearly rate is only a projection. For evenly spaced periods, NPV or MIRR use npv-irr-calculator. Taxes and inflation are not included. Not financial advice.",
        parameters = schema_json()
    ),
)]
impl XirrCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "xirr-calculator", run) {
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
                "cash_flows": { "type": "string", "description": CASH_FLOWS },
                "date_format": { "type": "string", "enum": ["auto", "day_first", "month_first"], "default": "auto", "description": DATE_FORMAT }
            },
            "required": ["cash_flows"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "xirr-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// With Python mpmath, 40 digits: 10.262980794382 per year, 21.1245052014 over 716 days.
    #[test]
    fn response() {
        let r = call(json!({ "cash_flows": "2023-01-15, -$10,000\n2023-07-01, -$5,000\n2024-03-29, $2,000\n2024-12-31, $15,750" })).unwrap();
        assert_eq!(r, json!({
            "summary": "XIRR: 10.26% per year. Paid in $15,000, received $17,750: a net gain of $2,750, from 2023-01-15 to 2024-12-31 (716 days).",
            "xirr_percent": 10.26298079, "rates_percent": [10.26298079], "period_return_percent": 21.1245052,
            "paid_in": 15000.0, "received": 17750.0, "net": 2750.0, "currency": "$",
            "first_date": "2023-01-15", "last_date": "2024-12-31", "days": 716, "cash_flows": 4, "sign_changes": 1, "notes": []
        }));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_FLOWS, core::MAX_CHARS, core::MAX_INT_DIGITS, core::MAX_DECIMALS, core::YEARS), (2000, 100_000, 12, 8, 1800..=2400));
        assert_eq!((core::LOWEST * 100.0, core::HIGHEST * 100.0), (-99.9999999, 1e9));
        for (first, amount) in [("2024-01-31, -1,500", 1500.0), ("31 Jan 2024; -12,50", 12.5), ("Jan 31, 2024 (500)", 500.0), ("31/01/2024 USD -5", 5.0), ("2024-01-31T10:00Z -7", 7.0)] {
            let r = call(json!({ "cash_flows": format!("Date Amount\n{first}; 2025-02-01 8") })).unwrap();
            assert_eq!((&r["paid_in"], &r["first_date"]), (&json!(amount), &json!("2024-01-31")), "{first}");
        }
        let r = call(json!({ "cash_flows": "03/04/2024 -5; 03/04/2025 8", "date_format": "month_first" })).unwrap();
        assert_eq!(r["first_date"], json!("2024-03-04"));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "no cash flows yet"),
            (json!({ "cash_flows": "2024-01-31 -1.500; 2025-01-31 2" }), "could be 1500 or 1.500"),
            (json!({ "cash_flows": "03/04/2024 -5; 03/04/2025 8", "date_format": null }), "Set date_format to day_first or month_first"),
            (json!({ "cash_flows": "2024-01-31 -5; 2025-01-31 8", "guess": 0.1 }), "unknown field `guess`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
