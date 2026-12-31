//! gizza-ai/black-scholes: price, Greeks and implied volatility of European options. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_black_scholes_core as core;
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    spot: String,
    #[serde(deserialize_with = "text")]
    strike: String,
    #[serde(deserialize_with = "text")]
    time: String,
    #[serde(deserialize_with = "text")]
    time_unit: String,
    #[serde(deserialize_with = "text")]
    rate: String,
    #[serde(deserialize_with = "text")]
    volatility: String,
    #[serde(deserialize_with = "text")]
    market_price: String,
    #[serde(deserialize_with = "text")]
    option_type: String,
    #[serde(deserialize_with = "text")]
    dividend_yield: String,
    #[serde(deserialize_with = "text")]
    day_count: String,
}

/// Agents often send 42 instead of "42".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be a number or text, such as 42 or \"30 days\"")),
    }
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

fn run(a: Args) -> Result<core::Quote, SkillError> {
    let input = core::Input {
        spot: &a.spot,
        strike: &a.strike,
        time: &a.time,
        time_unit: &a.time_unit,
        day_count: &a.day_count,
        rate: &a.rate,
        dividend_yield: &a.dividend_yield,
        volatility: &a.volatility,
        market_price: &a.market_price,
        option_type: &a.option_type,
    };
    core::calculate(&input, &core::PARAMETERS).map_err(SkillError::InvalidArgs)
}

const SPOT: &str = "Price of the underlying asset now, such as \"42\". Above 0, at most 12 digits before and 12 after the decimal point. A sign or code such as $ or EUR is optional and must be the same in all prices; nothing is converted. \"1,500\" is read as 1500 and \"1.500\" as 1.5, with a note, and both are an error if another price shows a decimal comma (\"99,50\"). No spaces inside a number, no \"5k\", no fractions such as 5 1/4. For an option on a future, enter the futures price and set dividend_yield equal to rate. For a currency option, enter the exchange rate and use the foreign interest rate as dividend_yield. For known cash dividends before expiry, subtract their present value here and leave dividend_yield at 0.";
const STRIKE: &str = "Strike (exercise) price of the option, in the same unit as spot. Same format as spot.";
const TIME: &str = "Time from today until expiry, best with its unit: \"30 days\", \"6 months\", \"0.5 years\". A number without a unit needs time_unit, otherwise it is an error, because 1 could be a day or a year. A unit in the text wins over time_unit, with a note. A week is 7/365 year, a month 1/12 year. 0 means that the option expires now. At most 100 years. No dates: count the days first. Hours are a part of a day: 6 hours are \"0.25 days\".";
const TIME_UNIT: &str = "Unit of time if time is only a number: days, weeks, months or years. No default. Less than 1 with the unit days is an error, because 0.5 is often meant in years: write \"0.5 days\" or \"0.5 years\" in time.";
const RATE: &str = "Risk-free interest rate in percent per year, continuously compounded: \"5\" or \"4.25%\". -20 to 200. Use 0 to ignore interest. The % sign is optional, but a number between -1 and 1 without it is an error, because 0.05 could be 0.05% or 5%. A rate quoted with yearly compounding, i, is 100 × ln(1 + i/100) here: 5% becomes 4.879%.";
const VOLATILITY: &str = "Volatility in percent per year: \"20\" or \"20%\". 0 to 1000. Gives the price. A number above 0 and below 3 without the % sign is an error, because 0.2 could be 0.2% or 20%, and 1.5 could be 1.5% or 150%: write \"20%\", \"1.5%\" or \"150%\". Write \"implied\" to get the implied volatility from market_price instead. With a number and a market_price, you get the implied volatility, and the price and Greeks at this volatility.";
const MARKET_PRICE: &str = "Observed price of the option, to get its implied volatility. Needs option_type call or put. Per share, not per contract: a contract for 100 shares that costs 250 is 2.50 here. Same format as spot. A price outside the no-arbitrage limits, or at one of them, has no implied volatility; the error then gives the limits. So does time 0. An implied volatility above 1000% is an error.";
const OPTION_TYPE: &str = "What market_price is the price of: call or put. Needed with market_price, no default. Otherwise not used: the result always contains the call and the put.";
const DIVIDEND_YIELD: &str = "Dividend yield of the asset in percent per year, continuous: \"1.5\". Default 0. -20 to 200. Same format as rate. It is a yield, not an amount of money per share.";
const DAY_COUNT: &str = "How days become years, and the day of theta_per_day. calendar_365 (default): days are calendar days, 365 a year. trading_252: days are trading days, 252 a year, so 30 days are about 6 weeks. Weeks, months and years are not affected.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("spot").required().describe(SPOT))
        .param(Param::string("strike").required().describe(STRIKE))
        .param(Param::string("time").required().describe(TIME))
        .param(Param::enumv("time_unit", core::TIME_UNITS).describe(TIME_UNIT))
        .param(Param::string("rate").required().describe(RATE))
        .param(Param::string("volatility").required().describe(VOLATILITY))
        .param(Param::string("market_price").describe(MARKET_PRICE))
        .param(Param::enumv("option_type", core::OPTION_TYPES).describe(OPTION_TYPE))
        .param(Param::string("dividend_yield").describe(DIVIDEND_YIELD))
        .param(Param::enumv("day_count", core::DAY_COUNTS).default("calendar_365").describe(DAY_COUNT))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct BlackScholes;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/black-scholes",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Price European options with Black-Scholes, with the Greeks, or get the implied volatility",
    skill(
        description = "Black-Scholes-Merton calculator for European calls and puts on an asset with a continuous dividend yield. Pass spot, strike, time with its unit, rate in percent, and volatility in percent for the price and Greeks. For the implied volatility pass volatility \"implied\", market_price and option_type; the Greeks are then at that volatility. Percentages are percent, not decimals: write \"20%\", not 0.2. Returns summary, call and put (price, delta, gamma, vega_per_point, theta_per_day, theta_per_year, rho_per_point, dividend_rho_per_point, intrinsic_value, time_value, break_even, probability_in_the_money_percent, which is risk-neutral and not a forecast), volatility_percent and volatility_from, implied_volatility, d1, d2, inputs, assumptions and notes: read the notes, they say how unclear input was read and when an implied volatility is uncertain. Vega and rho are per 1 percentage point; multiply by 100 for the textbook values per 1.00. Theta is per day (calendar or trading day, see day_count) and per year. All values are per share. A Greek is null where it is not defined, such as exactly at the money at expiry. Not for American options: most options on single stocks are American and can be worth more, above all puts and calls before a dividend; say this to the user. No market data. Not financial advice.",
        parameters = schema_json()
    ),
)]
impl BlackScholes {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "black-scholes", run) {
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
                "spot": { "type": "string", "description": SPOT },
                "strike": { "type": "string", "description": STRIKE },
                "time": { "type": "string", "description": TIME },
                "time_unit": { "type": "string", "enum": ["days", "weeks", "months", "years"], "description": TIME_UNIT },
                "rate": { "type": "string", "description": RATE },
                "volatility": { "type": "string", "description": VOLATILITY },
                "market_price": { "type": "string", "description": MARKET_PRICE },
                "option_type": { "type": "string", "enum": ["call", "put"], "description": OPTION_TYPE },
                "dividend_yield": { "type": "string", "description": DIVIDEND_YIELD },
                "day_count": { "type": "string", "enum": ["calendar_365", "trading_252"], "default": "calendar_365", "description": DAY_COUNT }
            },
            "required": ["spot", "strike", "time", "rate", "volatility"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "black-scholes", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// QuantLib 1.44.1, BlackCalculator, for Hull's example (S 42, K 40, 10%, 20%, half a year).
    #[test]
    fn response() {
        let r = call(json!({ "spot": 42, "strike": 40, "time": 0.5, "time_unit": "years", "rate": 10, "volatility": 20 })).unwrap();
        for (path, value) in [
            ("/call/price", 4.759422393), ("/call/delta", 0.7791312909), ("/call/gamma", 0.04996267041), ("/call/vega_per_point", 0.0881341506),
            ("/call/theta_per_year", -4.559092195), ("/call/theta_per_day", -4.559092195 / 365.0), ("/call/rho_per_point", 0.1398204591),
            ("/call/dividend_rho_per_point", -0.1636175711), ("/put/price", 0.8085993729), ("/put/delta", -0.2208687091), ("/put/rho_per_point", -0.05042542577),
        ] {
            let got = r.pointer(path).and_then(Value::as_f64).unwrap();
            assert!((got - value).abs() < 1e-9 * value.abs().max(1.0), "{path}: {got}");
        }
        assert_eq!((&r["volatility_from"], &r["notes"], r.get("implied_volatility")), (&json!("volatility"), &json!([]), None));
        assert_eq!(r["inputs"], json!({ "spot": 42.0, "strike": 40.0, "time_years": 0.5, "days_per_year": 365.0, "rate_percent": 10.0, "dividend_yield_percent": 0.0 }));
    }

    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_DIGITS, core::MAX_VOLATILITY, core::MAX_YEARS, core::RATE_RANGE, core::UNCLEAR_VOLATILITY), (12, 1000.0, 100.0, (-20.0, 200.0), 3.0));
        let base = json!({ "spot": 100, "strike": 100, "time": "1 year", "rate": 5, "volatility": 20 });
        let with = |changes: Value| {
            let mut body = base.clone();
            for (key, value) in changes.as_object().unwrap() {
                body[key] = value.clone();
            }
            call(body)
        };
        // Leaving the options out is the same as sending the defaults.
        assert_eq!(with(json!({})).unwrap(), with(json!({ "day_count": "calendar_365", "dividend_yield": 0, "market_price": "" })).unwrap());
        for (changes, path, value) in [
            (json!({ "spot": "1,500" }), "/inputs/spot", 1500.0),
            (json!({ "spot": "1.500" }), "/inputs/spot", 1.5),
            (json!({ "spot": 1.125 }), "/inputs/spot", 1.125),
            (json!({ "spot": "$42", "strike": "$40" }), "/inputs/spot", 42.0),
            (json!({ "time": "0.25 days" }), "/inputs/time_years", 0.0006849315068),
            (json!({ "time": "1 week" }), "/inputs/time_years", 0.01917808219),
            (json!({ "time": "30 days", "day_count": "trading_252" }), "/inputs/time_years", 0.119047619),
            (json!({ "rate": "4.25%" }), "/inputs/rate_percent", 4.25),
            (json!({ "volatility": "150%" }), "/volatility_percent", 150.0),
        ] {
            assert_eq!(with(changes.clone()).unwrap().pointer(path), Some(&json!(value)), "{changes}");
        }
        // mpmath: 10.450583572185567 is the price at 20%.
        let r = with(json!({ "volatility": "implied", "market_price": 10.450583572186, "option_type": "call" })).unwrap();
        assert_eq!((&r["volatility_percent"], &r["volatility_from"]), (&json!(20.0), &json!("market_price")));
        for (changes, message) in [
            (json!({ "time": 1 }), "days or in years"),
            (json!({ "time": 0.5, "time_unit": "days" }), "less than one day"),
            (json!({ "rate": 0.05 }), "0.05% or 5%"),
            (json!({ "volatility": 0.2 }), "0.2% or 20%"),
            (json!({ "volatility": 1.5 }), "1.5% or 150%"),
            (json!({ "volatility": null }), "Missing: volatility for a price, or market_price"),
            (json!({ "volatility": "implied" }), "Missing: volatility for a price, or market_price"),
            (json!({ "market_price": 10 }), "option_type: is market_price the price of a call or of a put"),
            (json!({ "spot": "5k" }), "5k is 5000"),
            (json!({ "spot": [100] }), "must be a number or text"),
            (json!({ "sigma": 20 }), "unknown field `sigma`"),
        ] {
            let error = with(changes.clone()).unwrap_err();
            assert!(error.contains(message), "{changes}: {error}");
        }
    }
}
