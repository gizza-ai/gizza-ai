//! gizza-ai/bond-pricer: price, yield, duration and convexity of a fixed-coupon bond.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_bond_pricer_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    maturity: String,
    #[serde(deserialize_with = "text")]
    coupon_rate: String,
    #[serde(deserialize_with = "text")]
    yield_rate: String,
    #[serde(deserialize_with = "text")]
    price: String,
    #[serde(deserialize_with = "text")]
    price_type: String,
    #[serde(deserialize_with = "text")]
    settlement: String,
    #[serde(deserialize_with = "text")]
    coupons_per_year: String,
    #[serde(deserialize_with = "text")]
    day_count: String,
    #[serde(deserialize_with = "text")]
    face_amount: String,
    #[serde(deserialize_with = "text")]
    redemption: String,
}

/// Agents often send 5.75 instead of "5.75". A JSON number has no thousands separator, so
/// 1.125 becomes 1.1250, which cannot be read as 1125.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => {
            let Some(v) = n.as_f64().filter(|_| n.is_f64()) else { return Ok(n.to_string()) };
            let s = v.to_string();
            Ok(if s.split_once('.').is_some_and(|(_, decimals)| decimals.len() == 3) { format!("{s}0") } else { s })
        }
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be a number or text, such as 5.75 or \"10 years\"")),
    }
}

fn run(a: Args) -> Result<core::Valuation, SkillError> {
    core::calculate(&core::Input {
        maturity: &a.maturity,
        coupon_rate: &a.coupon_rate,
        yield_rate: &a.yield_rate,
        price: &a.price,
        price_type: &a.price_type,
        settlement: &a.settlement,
        coupons_per_year: &a.coupons_per_year,
        day_count: &a.day_count,
        face_amount: &a.face_amount,
        redemption: &a.redemption,
    })
    .map_err(SkillError::InvalidArgs)
}

const MATURITY: &str = "Maturity date, such as \"2035-11-15\" (then settlement is required), or the time to maturity, such as \"10 years\" or \"18 months\". Above 0 and at most 100 years after settlement. \"10\" is 10 years, with a note. Days and weeks, such as \"90 days\", are an error: give the date, or months. \"15 Nov 2035\" and \"11/15/2035\" work; \"03/04/2035\" is an error, because day and month could be swapped. Years from 1900 to 2300. Coupon dates are counted back from this date; if it is the last day of a month, every coupon date is a month end. At most 100 characters, like every other field.";
const COUPON: &str = "Coupon rate in percent of face value per year, from 0 to 100, such as \"5.75\" or \"5.75%\". 0 is a zero-coupon bond. Without a % sign, a number below 0.1 is read as a fraction, with a note (0.0575 is 5.75%), and from 0.1 to below 1 it is an error: write \"0.5%\" or \"50%\".";
const YIELD: &str = "Yield to maturity in percent per year, such as \"6.5\" or \"6.5%\", to get the price. Write \"solve\" to get the yield from price instead. From -50 to 1000; write the % sign above 100. Negative yields are valid. Without a % sign, a number between -0.1 and 0.1 is read as a fraction, with a note (0.065 is 6.5%), and 0.1 to below 1 (or -1 to -0.1) is an error: write \"0.5%\". It is compounded coupons_per_year times a year, as in Excel, and is not an effective annual yield; the result has both.";
const PRICE: &str = "The price to get the yield from, such as \"94.63\"; then set yield_rate to \"solve\". If both are numbers, the price is used and a note gives the price at your yield. Per 100 of face value and without accrued interest, unless price_type says otherwise. Above 0, and at most 300 per 100 of face value. Use decimals, not 32nds: 99-16 is 99.5. \"94,63\" works, \"94,634\" is an error.";
const PRICE_TYPE: &str = "What price is. clean_per_100 (default): the quoted price per 100 of face value, without accrued interest. dirty_per_100: per 100 with accrued interest. clean_amount or dirty_amount: an amount of money for the whole face_amount, which is then required, such as 946.34 for a face amount of 1000. Not used without price.";
const SETTLEMENT: &str = "Date on which the bond is paid for, such as \"2026-02-15\"; before maturity. Required if maturity is a date. Same date formats as maturity, without a time. \"today\" does not work. Leave it out with a time to maturity such as \"10 years\" to calculate without dates, with equal coupon periods.";
const FREQUENCY: &str = "Coupons per year, which is also how often the yield is compounded: 1, 2 (default, usual for US bonds), 4 or 12. Many European government bonds pay once a year. For a zero-coupon bond it only sets the compounding. Excel has no 12; the same formulas are used.";
const DAY_COUNT: &str = "Day count for accrued interest, as Excel's basis: 30_360_us (default, basis 0, US corporate and municipal bonds), actual_actual (basis 1, US Treasury notes and bonds, most government bonds), actual_360 (basis 2), actual_365 (basis 3), 30e_360 (basis 4, European). Days are counted as Excel counts them; where that differs from the published 30/360 US rule (settlement on the 31st in a period that starts at the end of February) or from the days really left until the next coupon, a note gives the result of the other count too. No effect without dates.";
const FACE: &str = "Face amount (par value) held, such as \"1000\" (default), \"100k\" or \"1e5\", for the results in money; from 1 to below 10^12. The prices per 100 do not depend on it. \"1,000\" is read as 1000, with a note; \"1.000\" is an error. A currency sign is optional and nothing is converted.";
const REDEMPTION: &str = "Amount paid back at maturity per 100 of face value, from 10 to 200. Default 100, also for a bond of 1000.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("maturity").required().describe(MATURITY))
        .param(Param::string("coupon_rate").required().describe(COUPON))
        .param(Param::string("yield_rate").required().describe(YIELD))
        .param(Param::string("price").describe(PRICE))
        .param(Param::enumv("price_type", core::PRICE_TYPES).default("clean_per_100").describe(PRICE_TYPE))
        .param(Param::string("settlement").describe(SETTLEMENT))
        .param(Param::enumv("coupons_per_year", core::FREQUENCIES).default("2").describe(FREQUENCY))
        .param(Param::enumv("day_count", core::DAY_COUNTS).default("30_360_us").describe(DAY_COUNT))
        .param(Param::string("face_amount").describe(FACE))
        .param(Param::string("redemption").describe(REDEMPTION))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct BondPricer;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/bond-pricer",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Price a fixed-coupon bond from its yield, or find the yield from its price, with duration and convexity",
    skill(
        description = "Prices a fixed-coupon bond from a yield, or finds the yield to maturity from a price, as Excel's PRICE and YIELD do. Price: {\"settlement\": \"2008-02-15\", \"maturity\": \"2017-11-15\", \"coupon_rate\": \"5.75\", \"yield_rate\": \"6.5\"} gives a clean price of 94.63436. Yield: {\"settlement\": \"2008-02-15\", \"maturity\": \"2016-11-15\", \"coupon_rate\": \"5.75\", \"yield_rate\": \"solve\", \"price\": \"95.04287\"} gives 6.5%. Without dates: {\"maturity\": \"10 years\", \"coupon_rate\": \"5\", \"yield_rate\": \"4\"}. Returns summary; clean_price, accrued_interest, dirty_price (what the buyer pays) and basis_point_value, all per 100 of face value; the same in amounts for face_amount; yield_to_maturity_percent (compounded coupons_per_year times a year), effective_annual_yield_percent, current_yield_percent; macaulay_duration_years, modified_duration_years, convexity_years_squared (second derivative of the price divided by the dirty price, not divided by 100); previous and next coupon date; days (accrued, in_coupon_period, to_next_coupon, and to_next_coupon_in_price: the period minus the accrued days, which Excel's PRICE uses); payments_left, which is 1 for a zero-coupon bond, and coupon_periods_left, the periods over which the yield is compounded; cash_flows with date, years, payment and present_value for face_amount; conventions in words; and notes: read them, they say how unclear input was read. basis_point_value is the fall in price for a rise in yield of 0.01 percentage points. When one coupon period is left, simple interest is used, as in Excel. Coupon dates are not moved for weekends. Maturities up to 100 years. Not for callable, floating-rate or inflation-linked bonds, odd first or last coupons, credit spreads, yield curves or taxes. Treasury bills quoted at a discount rate are not supported. Not financial advice.",
        parameters = schema_json()
    ),
)]
impl BondPricer {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "bond-pricer", run) {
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
                "maturity": { "type": "string", "description": MATURITY },
                "coupon_rate": { "type": "string", "description": COUPON },
                "yield_rate": { "type": "string", "description": YIELD },
                "price": { "type": "string", "description": PRICE },
                "price_type": { "type": "string", "enum": ["clean_per_100", "dirty_per_100", "clean_amount", "dirty_amount"], "default": "clean_per_100", "description": PRICE_TYPE },
                "settlement": { "type": "string", "description": SETTLEMENT },
                "coupons_per_year": { "type": "string", "enum": ["1", "2", "4", "12"], "default": "2", "description": FREQUENCY },
                "day_count": { "type": "string", "enum": ["30_360_us", "actual_actual", "actual_360", "actual_365", "30e_360"], "default": "30_360_us", "description": DAY_COUNT },
                "face_amount": { "type": "string", "description": FACE },
                "redemption": { "type": "string", "description": REDEMPTION }
            },
            "required": ["maturity", "coupon_rate", "yield_rate"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "bond-pricer", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Microsoft, help pages of PRICE (94.63) and YIELD (6.5%).
    #[test]
    fn response() {
        let r = call(json!({ "settlement": "2008-02-15", "maturity": "2017-11-15", "coupon_rate": 5.75, "yield_rate": 6.5, "coupons_per_year": 2, "price": null })).unwrap();
        assert!((r["clean_price"].as_f64().unwrap() - 94.63436).abs() < 5e-6);
        assert_eq!((&r["solved_for"], &r["next_coupon_date"], &r["notes"], r["cash_flows"].as_array().unwrap().len()), (&json!("price"), &json!("2008-05-15"), &json!([]), 20));
        assert_eq!(r["days"], json!({ "accrued": 90, "in_coupon_period": 180.0, "to_next_coupon": 90.0, "to_next_coupon_in_price": 90.0 }));
        assert!(r.get("report").is_none());
        let r = call(json!({ "settlement": "2008-02-15", "maturity": "2016-11-15", "coupon_rate": "5.75", "yield_rate": "solve", "price": "95.04287" })).unwrap();
        assert!((r["yield_to_maturity_percent"].as_f64().unwrap() - 6.5).abs() < 1e-5);
        let r = call(json!({ "maturity": 10, "coupon_rate": 5.125, "yield_rate": 4, "face_amount": 1000.125 })).unwrap();
        assert_eq!((&r["coupon_rate_percent"], &r["amounts"]["face_amount"], r.get("maturity")), (&json!(5.125), &json!(1000.125), None));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_YEARS, core::MAX_COUPON, core::MAX_PRICE, core::DEFAULT_FACE), (100, 100, 100.0, 300.0, 1000.0));
        assert_eq!((core::YIELD_RANGE, core::REDEMPTION_RANGE, core::FIRST_YEAR, core::LAST_YEAR, core::MIN_FACE, core::MAX_FACE), ((-50.0, 1000.0), (10.0, 200.0), 1900, 2300, 1.0, 1e12));
        for (body, message) in [
            (json!({ "maturity": "03/04/2035", "settlement": "2026-02-15" }), "could be 2035-03-04 or 2035-04-03"),
            (json!({ "settlement": "today" }), "is not a full date"),
            (json!({ "yield_rate": "0.5" }), "could be 0.5% or 50%"),
            (json!({ "yield_rate": "-0.1" }), "could be -0.1% or -10%"),
            (json!({ "yield_rate": "120" }), "% sign"),
            (json!({ "face_amount": "1.000" }), "could be 1000"),
            (json!({ "yield_rate": "solve", "price": "94,634" }), "could be"),
            (json!({ "yield_rate": "solve", "price": "946.34", "price_type": "dirty_amount" }), "face_amount: this is missing"),
            (json!({ "frequency": 2 }), "unknown field `frequency`"),
            (json!({ "price": [1] }), "must be a number or text"),
        ] {
            let mut full = json!({ "maturity": "10 years", "coupon_rate": 5, "yield_rate": 4 });
            for (k, v) in body.as_object().unwrap() {
                full[k] = v.clone();
            }
            let error = call(full.clone()).unwrap_err();
            assert!(error.contains(message), "{full}: {error}");
        }
    }
}
