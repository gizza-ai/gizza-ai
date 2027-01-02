//! gizza-ai/asset-depreciation-calculator: year-by-year depreciation schedule of one asset.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_asset_depreciation_calculator_core as core;
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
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
    salvage_value: String,
    #[serde(deserialize_with = "text")]
    method: String,
    #[serde(deserialize_with = "text")]
    useful_life: String,
    #[serde(deserialize_with = "text")]
    factor: String,
    #[serde(deserialize_with = "text")]
    switch_to_straight_line: String,
    #[serde(deserialize_with = "text")]
    recovery_period: String,
    #[serde(deserialize_with = "text")]
    total_units: String,
    #[serde(deserialize_with = "list")]
    units_per_year: String,
    #[serde(deserialize_with = "text")]
    first_year_months: String,
    #[serde(deserialize_with = "text")]
    start_year: String,
}

/// Agents often send 30000 instead of "30000".
fn plain(v: Value) -> Result<String, String> {
    match v {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Bool(b) => Ok(b.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err("every parameter must be a number or text, such as 30000 or \"60 months\"".into()),
    }
}

fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    plain(Value::deserialize(d)?).map_err(serde::de::Error::custom)
}

/// Also takes [1500, 1200].
fn list<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::Array(items) => items.into_iter().map(plain).collect::<Result<Vec<_>, _>>().map(|v| v.join(";")),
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

fn run(a: Args) -> Result<core::Schedule, SkillError> {
    core::calculate(&core::Input {
        cost: &a.cost,
        salvage_value: &a.salvage_value,
        method: &a.method,
        useful_life: &a.useful_life,
        factor: &a.factor,
        switch_to_straight_line: &a.switch_to_straight_line,
        recovery_period: &a.recovery_period,
        total_units: &a.total_units,
        units_per_year: &a.units_per_year,
        first_year_months: &a.first_year_months,
        start_year: &a.start_year,
    })
    .map_err(SkillError::InvalidArgs)
}

const COST: &str = "What the asset cost, above 0 and below 10^12, such as \"30000\". A currency sign or code is optional (\"$30,000\", \"EUR 1.234,50\"), and \"30k\" and \"1.2M\" work. \"30,000\" is read as 30000, with a note. The text \"1.500\" is an error, because it could be 1500 or 1.5. Rounded to cents. At most 100 characters, like every other field except units_per_year.";
const SALVAGE: &str = "What the asset is still worth after its useful life, from 0 to the cost. Default 0. An amount like cost, or a percentage of the cost such as \"10%\". A plain 0.1 is ten cents, not 10%. Ignored by macrs, as in the tax rules.";
const METHOD: &str = "straight_line (default): the same amount every year, as Excel's SLN. declining_balance: factor / useful_life of the book value, as Excel's DDB, or VDB with switch_to_straight_line; double-declining balance is this method with factor 2. sum_of_years_digits: as Excel's SYD. units_of_production: by use; needs units_per_year. macrs: US tax depreciation with the percentages of IRS Publication 946, Table A-1 (half-year convention); needs recovery_period. excel_db: Excel's fixed-declining balance function DB, whose rate is rounded to 3 decimals.";
const LIFE: &str = "Useful life in years, such as \"10\" or \"7.5\", at most 100; or in months with the word: \"60 months\". Default 10, with a note; it decides the result, so always set it for straight_line, declining_balance (at least 1 year), sum_of_years_digits and excel_db (both whole years only). Not used by units_of_production and macrs. Rounded to 4 decimals.";
const FACTOR: &str = "Only for declining_balance: the yearly rate is this factor divided by useful_life. 2 (default) is double-declining balance and 1.5 is 150%; \"200%\" and \"150%\" work too. Above 0, at most 10. If you know the yearly rate, multiply it by the life: 20% a year over 10 years is factor 2. The rate is limited to 100%.";
const SWITCH: &str = "Only for declining_balance: change to straight line in the first year in which that gives at least as much, as Excel's VDB does. Then the whole cost minus the salvage value is depreciated. Default false: as Excel's DDB, and a part may be left above the salvage value (not_depreciated).";
const RECOVERY: &str = "Only for macrs, and required there: 3, 5, 7, 10, 15 or 20 years. This is the property class of the tax rules, not the expected life: for example 5 for cars, trucks and computers, 7 for office furniture. Buildings (27.5 and 39 years) are not supported.";
const TOTAL_UNITS: &str = "Only for units_of_production: all the units the asset can make in its life, such as \"100000\" miles, hours or pieces. Above 0 and below 10^12, at most 4 decimals. Without it the sum of the list in units_per_year is used, with a note. Required if units_per_year is one number.";
const UNITS: &str = "Only for units_of_production, and required there: the units of each year in order, such as \"1500; 1200; 1000\", one per line, or a JSON array. One single number counts for every year until total_units is reached. 0 is possible for a year without use. At most 100 years and 5000 characters. \"1,500\" is read as 1500, with a note, but \"100,200\" is an error, because it could be one number or two: use semicolons. Units above total_units do not count.";
const MONTHS: &str = "Months in use in the first year, a whole number from 1 to 12. Default 12. This is a number of months, not the month of purchase: in use from 1 July in a calendar year is 6. The rest of the last year moves to an extra year at the end. For straight_line, declining_balance, sum_of_years_digits and excel_db; macrs always counts half a year.";
const START: &str = "Optional: the first year as four digits, from 1900 to 2200, such as 2026. Only adds calendar years to the schedule.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("cost").required().describe(COST))
        .param(Param::string("salvage_value").describe(SALVAGE))
        .param(Param::enumv("method", core::METHODS).default("straight_line").describe(METHOD))
        .param(Param::string("useful_life").describe(LIFE))
        .param(Param::string("factor").describe(FACTOR))
        .param(Param::boolean("switch_to_straight_line").default(false).describe(SWITCH))
        .param(Param::string("recovery_period").describe(RECOVERY))
        .param(Param::string("total_units").describe(TOTAL_UNITS))
        .param(Param::string("units_per_year").describe(UNITS))
        .param(Param::string("first_year_months").describe(MONTHS))
        .param(Param::string("start_year").describe(START))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct AssetDepreciationCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/asset-depreciation-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Build the year-by-year depreciation schedule of an asset: straight line, declining balance, MACRS and more",
    skill(
        description = "Year-by-year depreciation schedule of one asset. Example: {\"cost\": \"30000\", \"salvage_value\": \"7500\", \"useful_life\": \"10\"} is straight line, 2250 a year. Double-declining balance: {\"cost\": \"2400\", \"salvage_value\": \"300\", \"useful_life\": \"10\", \"method\": \"declining_balance\", \"factor\": \"2\"}. US tax: {\"cost\": \"10000\", \"method\": \"macrs\", \"recovery_period\": \"7\"}. Returns summary; rate; years with depreciation, accumulated_depreciation, book_value (at the end of the year) and the rate of each year; total_depreciation; final_book_value; not_depreciated (what is left above the salvage value); and notes: read them, they say how unclear input was read, which year takes the rounding difference and what the method leaves out. The book value never falls below the salvage value. Amounts are rounded to cents, and the last depreciation makes the total exact. At most 100 years. For macrs the mid-quarter and mid-month conventions, Section 179 and bonus depreciation are not included, and for other methods no tax tables of any country. One asset only. Not tax advice. For loans use amortization-schedule.",
        parameters = schema_json()
    ),
)]
impl AssetDepreciationCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "asset-depreciation-calculator", run) {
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
                "salvage_value": { "type": "string", "description": SALVAGE },
                "method": { "type": "string", "enum": ["straight_line", "declining_balance", "sum_of_years_digits", "units_of_production", "macrs", "excel_db"], "default": "straight_line", "description": METHOD },
                "useful_life": { "type": "string", "description": LIFE },
                "factor": { "type": "string", "description": FACTOR },
                "switch_to_straight_line": { "type": "boolean", "default": false, "description": SWITCH },
                "recovery_period": { "type": "string", "description": RECOVERY },
                "total_units": { "type": "string", "description": TOTAL_UNITS },
                "units_per_year": { "type": "string", "description": UNITS },
                "first_year_months": { "type": "string", "description": MONTHS },
                "start_year": { "type": "string", "description": START }
            },
            "required": ["cost"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "asset-depreciation-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Microsoft, help page of SLN: SLN(30000, 7500, 10) = 2250.
    #[test]
    fn response() {
        let r = call(json!({ "cost": 30000, "salvage_value": 7500.0, "useful_life": "10", "start_year": 2026 })).unwrap();
        assert_eq!(r["years"][0], json!({ "year": 1, "calendar_year": 2026, "depreciation": 2250.0, "accumulated_depreciation": 2250.0, "book_value": 27750.0, "rate": "10%" }));
        assert_eq!((&r["method"], &r["final_book_value"], &r["not_depreciated"], &r["notes"]), (&json!("straight_line"), &json!(7500.0), &json!(0.0), &json!([])));
        assert!(r.get("report").is_none());
        let r = call(json!({ "cost": 10000, "method": "macrs", "recovery_period": 7, "salvage_value": null })).unwrap();
        assert!(r["salvage_value"].is_null() && r["years"][0].get("calendar_year").is_none());
        // A JSON number has no thousands separator.
        assert_eq!(call(json!({ "cost": 1.125, "useful_life": 1 })).unwrap()["cost"], json!(1.13));
        let r = call(json!({ "cost": 1000, "method": "units_of_production", "units_per_year": [100, "300", 1.125] })).unwrap();
        assert_eq!((&r["years"][2]["rate"], r["years"].as_array().unwrap().len()), (&json!("1.125 units"), 3));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((call(json!({ "cost": 30000 })).unwrap()["years"].as_array().unwrap().len(), core::DEFAULT_LIFE), (10, 10));
        assert_eq!((core::MAX_CHARS, core::MAX_LIST_CHARS, core::MAX_YEARS, core::MAX_FACTOR, core::MAX_INT_DIGITS), (100, 5000, 100, 10, 12));
        for (cost, value) in [("30000", 30000.0), ("$30,000", 30000.0), ("EUR 1.234,50", 1234.5), ("30k", 30000.0), ("1.2M", 1_200_000.0)] {
            assert_eq!(call(json!({ "cost": cost, "useful_life": "60 months" })).unwrap()["cost"], json!(value), "{cost}");
        }
        for factor in ["2", "200%", "150%", "1.5", "10"] {
            assert!(call(json!({ "cost": 1000, "useful_life": 7.5, "method": "declining_balance", "factor": factor })).is_ok(), "{factor}");
        }
        let r = call(json!({ "cost": 2400, "salvage_value": "300", "useful_life": "10", "method": "declining_balance", "factor": "2" })).unwrap();
        assert_eq!(r["years"][0]["depreciation"], json!(480.0));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "no cost was given"),
            (json!({ "cost": {} }), "must be a number or text"),
            (json!({ "cost": 1000, "life": 5 }), "unknown field `life`"),
            (json!({ "cost": 1000, "recovery_period": 5 }), "method: this is missing, and recovery_period is not for straight line"),
            (json!({ "cost": 1000, "method": "ddb", "useful_life": 5 }), "use declining_balance with factor 2"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
