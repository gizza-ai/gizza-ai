//! gizza-ai/dca-calc: dollar-cost averaging compared with a lump sum. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_dca_calc_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    amount: String,
    #[serde(deserialize_with = "text")]
    amount_is: String,
    #[serde(deserialize_with = "text")]
    frequency: String,
    #[serde(deserialize_with = "text")]
    duration: String,
    #[serde(deserialize_with = "text")]
    duration_unit: String,
    #[serde(deserialize_with = "text")]
    annual_return: String,
    #[serde(deserialize_with = "text")]
    return_type: String,
    #[serde(deserialize_with = "text")]
    timing: String,
    #[serde(deserialize_with = "text")]
    cash_return: String,
    #[serde(deserialize_with = "list")]
    prices: String,
    #[serde(deserialize_with = "text")]
    current_price: String,
    #[serde(deserialize_with = "text")]
    show_table: String,
}

/// Agents often send 500 instead of "500".
fn plain(v: Value) -> Result<String, String> {
    match v {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Bool(b) => Ok(b.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err("every parameter must be a number or text, such as 500 or \"6.5%\"".into()),
    }
}

fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    plain(Value::deserialize(d)?).map_err(serde::de::Error::custom)
}

/// Also takes [20, 16.5].
fn list<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::Array(items) => items.into_iter().map(plain).collect::<Result<Vec<_>, _>>().map(|v| v.join("\n")),
        v => plain(v),
    }
    .map_err(serde::de::Error::custom)
}

/// Without an exponent. The text 1.125 could be 1125 with a thousands point, but a JSON
/// number cannot, so it becomes 1.1250.
fn number_text(n: &serde_json::Number) -> String {
    let Some(v) = n.as_f64().filter(|_| n.is_f64()) else { return n.to_string() };
    let mut s = v.to_string();
    if s.split_once('.').is_some_and(|(_, fraction)| fraction.len() == 3) {
        s.push('0');
    }
    s
}

fn run(a: Args) -> Result<core::Plan, SkillError> {
    core::calculate(&core::Input {
        amount: &a.amount,
        amount_is: &a.amount_is,
        frequency: &a.frequency,
        duration: &a.duration,
        duration_unit: &a.duration_unit,
        annual_return: &a.annual_return,
        return_type: &a.return_type,
        timing: &a.timing,
        cash_return: &a.cash_return,
        prices: &a.prices,
        current_price: &a.current_price,
        show_table: &a.show_table,
    })
    .map_err(SkillError::InvalidArgs)
}

const AMOUNT: &str = "Money invested at each purchase, such as \"500\", or the total if amount_is is total. Above 0. A currency sign or ISO code is optional (\"$1,234.50\", \"1.234,50 €\", \"EUR 100\") and must be the same as in prices; \"5k\" is 5000 and \"1.2M\" is 1.2 million, with a note. \"1,500\" is read as 1500 and \"12,5\" as 12.5, with a note. The text \"1.500\" is an error, because it could be 1500 or 1.5: write 1500, or 1.50. No spaces inside the number, no ranges, no percentages, no \"per month\". At most 12 digits before the decimal point, 6 decimals and 100 characters.";
const AMOUNT_IS: &str = "per_purchase (default): amount is invested every time, so 1000 monthly for a year is 12000 in total. total: amount is all the money, such as a windfall, and is divided equally over the purchases.";
const FREQUENCY: &str = "How often you invest in the projection: weekly (52 a year), every_two_weeks (26 a year), monthly (default), quarterly or annually. Not used for prices.";
const DURATION: &str = "How long you invest, such as \"10\" (years, unless duration_unit says otherwise), \"1.5\" or \"18 months\". For the projection. Default 10 years, with a note, unless prices are given; with prices it needs annual_return too. Must give a whole number of purchases, otherwise an error names the nearest ones. At most 100 years. Not a calendar year.";
const DURATION_UNIT: &str = "Unit of duration: years (default), months or purchases (the number of times you invest).";
const ANNUAL_RETURN: &str = "Assumed return per year in percent, the same every year, after fees: \"7\". -99 to 1000. For the projection. Default 7, with a note, unless prices are given; with prices it needs duration too. It decides the result, so tell the user which value was used. The % sign is optional, but a number between 0 and 1 without it is an error, because 0.07 could be 0.07% or 7%: write \"7\", or \"0.5%\" for half a percent. \"6,5\" is read as 6.5, with a note.";
const RETURN_TYPE: &str = "How the yearly return becomes a return per period. effective (default): 7 means 7% growth over a full year, as fund returns are quoted; a month is 1.07^(1/12) - 1. nominal: 7 is divided by the number of purchases per year, as in a spreadsheet FV(7%/12; ...) and many other calculators; monthly that is 7.23% over a year. It also applies to cash_return and the lump sum.";
const TIMING: &str = "start (default): purchases at the start of each period, the first one today, and the value is one period after the last one (FV type 1). end: at the end of each period, the last one on the final day (FV type 0, the spreadsheet default). The lump sum is always invested on the first day.";
const CASH_RETURN: &str = "Optional. Interest per year in percent, 0 to 100, on money that waits to be invested, such as \"3\" for a savings account. Default 0. Only useful if you have the whole total today; the interest is invested with each purchase and counted as gain. Same format as annual_return. Only for the projection.";
const PRICES: &str = "Optional. Prices per share or coin at which you bought, in the order of the purchases, such as \"20, 16, 25, 20\", one per line or a JSON array. The amount is invested once at each price. Gives the shares bought, average cost, value and the comparison with investing everything at the first price. Without duration and annual_return only this part is calculated. Only prices: no dates, shares or other columns; a header line without digits is skipped. Separate prices by line breaks, a comma AND a space, semicolons or tabs, not by spaces alone. \"1,500\" is read as 1500 and \"10.125\" as a decimal number, with a note, unless another price shows the decimal mark; unclear lists such as \"20,16\" or \"100,105,110\" are an error. Prices must be above 0, with at most 12 digits before the decimal point and 12 decimals. At most 1000 prices and 50000 characters. This tool has no market data.";
const CURRENT_PRICE: &str = "Optional, only with prices: the price now, to value the shares. If it is left out, the last price in the list is used. 0 is possible. Same format as prices.";
const SHOW_TABLE: &str = "Include the rows: values at the end of each year (projection of more than a year) and every purchase (at most 100 prices). Default true.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("amount").required().describe(AMOUNT))
        .param(Param::enumv("amount_is", ["per_purchase", "total"]).default("per_purchase").describe(AMOUNT_IS))
        .param(Param::enumv("frequency", core::FREQUENCIES).default("monthly").describe(FREQUENCY))
        .param(Param::string("duration").describe(DURATION))
        .param(Param::enumv("duration_unit", ["years", "months", "purchases"]).default("years").describe(DURATION_UNIT))
        .param(Param::string("annual_return").describe(ANNUAL_RETURN))
        .param(Param::enumv("return_type", ["effective", "nominal"]).default("effective").describe(RETURN_TYPE))
        .param(Param::enumv("timing", ["start", "end"]).default("start").describe(TIMING))
        .param(Param::string("cash_return").describe(CASH_RETURN))
        .param(Param::string("prices").describe(PRICES))
        .param(Param::string("current_price").describe(CURRENT_PRICE))
        .param(Param::boolean("show_table").default(true).describe(SHOW_TABLE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct DcaCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/dca-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Project dollar-cost averaging, compare it with a lump sum, or get the average cost per share",
    skill(
        description = "Dollar-cost averaging (DCA) calculator with two independent parts. (1) Projection: pass amount, duration (default 10 years) and annual_return (default 7) to get the value of investing a fixed amount regularly at an assumed constant return, compared with investing the same total at once on the first day. (2) At real prices: pass amount and prices to get shares bought, average cost per share (total ÷ shares, the harmonic mean), average price, value and the comparison with buying everything at the first price. Both can be used in one call. Returns summary, projection (regular_value, lump_sum_value, lump_sum_advantage: negative if regular investing gives more, by_year), at_prices (shares, average_cost, average_price, regular_value, lump_sum_value, lump_sum_advantage, by_purchase), assumptions and notes: read the notes, they say how unclear input was read. With a constant positive return the lump sum always wins; that follows from the assumption and is not evidence about real markets, so say this to the user. No market data, taxes, fees or inflation; fractions of a share are assumed. Results above 10^12 are an error. Not financial advice. For a starting balance plus deposits use compound-interest-calculator, for the yearly return of dated purchases xirr-calculator.",
        parameters = schema_json()
    ),
)]
impl DcaCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "dca-calc", run) {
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
                "amount": { "type": "string", "description": AMOUNT },
                "amount_is": { "type": "string", "enum": ["per_purchase", "total"], "default": "per_purchase", "description": AMOUNT_IS },
                "frequency": { "type": "string", "enum": ["weekly", "every_two_weeks", "monthly", "quarterly", "annually"], "default": "monthly", "description": FREQUENCY },
                "duration": { "type": "string", "description": DURATION },
                "duration_unit": { "type": "string", "enum": ["years", "months", "purchases"], "default": "years", "description": DURATION_UNIT },
                "annual_return": { "type": "string", "description": ANNUAL_RETURN },
                "return_type": { "type": "string", "enum": ["effective", "nominal"], "default": "effective", "description": RETURN_TYPE },
                "timing": { "type": "string", "enum": ["start", "end"], "default": "start", "description": TIMING },
                "cash_return": { "type": "string", "description": CASH_RETURN },
                "prices": { "type": "string", "description": PRICES },
                "current_price": { "type": "string", "description": CURRENT_PRICE },
                "show_table": { "type": "boolean", "default": true, "description": SHOW_TABLE }
            },
            "required": ["amount"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "dca-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Microsoft's FV help page, example 2: 12 payments of 1000 at 12%/12 give 12,682.50.
    #[test]
    fn projection_response() {
        let r = call(json!({ "amount": 1000, "duration": 1, "annual_return": 12, "return_type": "nominal", "timing": "end" })).unwrap();
        assert_eq!(r["projection"], json!({
            "amount_per_purchase": 1000.0, "purchases": 12, "years": 1.0, "total_invested": 12000.0,
            "regular_value": 12682.5, "regular_gain": 682.5, "regular_gain_percent": 5.69,
            "lump_sum_value": 13521.9, "lump_sum_gain": 1521.9, "lump_sum_gain_percent": 12.68, "lump_sum_advantage": 839.4,
            "return_per_period_percent": 1.0, "effective_annual_return_percent": 12.682503
        }));
        assert!(r.get("at_prices").is_none());
    }

    /// empower.com: 200 at 20, 16, 25 and 20 buys 40.5 shares; average cost 19.75, average price 20.25.
    #[test]
    fn prices_response() {
        let text = call(json!({ "amount": 200, "prices": "20, 16, 25, 20" })).unwrap();
        assert_eq!(text, call(json!({ "amount": 200, "prices": [20, 16, 25.0, "20"], "show_table": true })).unwrap());
        let r = &text["at_prices"];
        assert_eq!((&r["shares"], &r["average_cost"], &r["average_price"], &r["regular_value"], &r["lump_sum_value"]), (&json!(40.5), &json!(19.7530864198), &json!(20.25), &json!(810.0), &json!(800.0)));
        assert_eq!(r["by_purchase"][1], json!({ "purchase": 2, "price": 16.0, "shares": 12.5, "total_shares": 22.5 }));
        assert!(text.get("projection").is_none());
        assert_eq!(call(json!({ "amount": 1.125, "prices": [1.125] })).unwrap()["at_prices"]["shares"], json!(1.0));
    }

    #[test]
    fn descriptions_are_true() {
        assert!(AMOUNT.contains(&format!("At most {} digits before the decimal point, {} decimals and {} characters", core::MAX_INT_DIGITS, core::MAX_DECIMALS, core::MAX_CHARS)));
        assert!(PRICES.contains(&format!("at most {} digits before the decimal point and {} decimals. At most {} prices and {} characters", core::MAX_INT_DIGITS, core::MAX_PRICE_DECIMALS, core::MAX_PRICES, core::MAX_LIST_CHARS)));
        assert!(SHOW_TABLE.contains(&format!("at most {} prices", core::MAX_ROWS)));
        assert_eq!((core::RETURN_RANGE, core::CASH_RANGE, core::MAX_YEARS, core::MAX_VALUE), ((-99.0, 1000.0), (0.0, 100.0), 100.0, 1e12));
        assert_eq!((core::DEFAULT_YEARS, core::DEFAULT_RETURN), (10.0, 7.0));
        // Leaving the options out is the same as sending the defaults.
        let short = json!({ "amount": 500, "duration": 10, "annual_return": 7, "prices": "20, 16" });
        let mut full = short.clone();
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        for (key, property) in schema["properties"].as_object().unwrap() {
            if let Some(v) = property.get("default") {
                full[key] = v.clone();
            }
        }
        assert_eq!(call(short).unwrap(), call(full).unwrap());
        let total = |v: Value| call(json!({ "amount": v, "prices": "1" })).map(|r| r["at_prices"]["total_invested"].as_f64().unwrap());
        for (v, value) in [
            (json!("$1,234.50"), 1234.5), (json!("1.234,50 €"), 1234.5), (json!("EUR 100"), 100.0), (json!("5k"), 5000.0), (json!("1.2M"), 1.2e6),
            (json!("1,500"), 1500.0), (json!("12,5"), 12.5), (json!("1.50"), 1.5), (json!(1.125), 1.13),
        ] {
            assert_eq!(total(v.clone()).unwrap(), value, "{v}");
        }
        for bad in ["1.500", "1 500", "10-12", "100 per month", "-1", "5%", "0"] {
            assert!(total(json!(bad)).is_err(), "{bad}");
        }
        // "monthly that is 7.23% over a year"
        let r = call(json!({ "amount": 500, "duration": "18 months", "annual_return": 7, "return_type": "nominal" })).unwrap();
        assert_eq!((&r["projection"]["effective_annual_return_percent"], &r["projection"]["purchases"]), (&json!(7.229008), &json!(18)));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "amount is missing"),
            (json!({ "amount": 500, "duration": 10, "prices": "20" }), "annual_return is missing"),
            (json!({ "amount": 500, "duration": 10, "annual_return": 0.07 }), "could be 0.07% or 7%"),
            (json!({ "amount": [500] }), "must be a number or text"),
            (json!({ "amount": 500, "years": 10 }), "unknown field `years`"),
            (json!({ "amount": 500, "prices": [[20, 5]] }), "must be a number or text"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
