//! gizza-ai/tvm-calculator: four of N, I/Y, PV, PMT and FV give the fifth.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_tvm_calculator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    solve_for: String,
    #[serde(deserialize_with = "text")]
    mode: String,
    #[serde(deserialize_with = "text")]
    periods: String,
    #[serde(deserialize_with = "text")]
    rate: String,
    #[serde(deserialize_with = "text")]
    present_value: String,
    #[serde(deserialize_with = "text")]
    payment: String,
    #[serde(deserialize_with = "text")]
    future_value: String,
    #[serde(deserialize_with = "text")]
    payments_per_year: String,
    #[serde(deserialize_with = "text")]
    timing: String,
    #[serde(deserialize_with = "text")]
    compounds_per_year: String,
}

/// Agents often send 200000 instead of "200000". A JSON number has no thousands separator, so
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
        _ => Err(serde::de::Error::custom("every parameter must be a number or text, such as 200000 or \"6%\"")),
    }
}

fn run(a: Args) -> Result<core::Solution, SkillError> {
    core::calculate(&core::Input {
        solve_for: &a.solve_for,
        mode: &a.mode,
        periods: &a.periods,
        rate: &a.rate,
        present_value: &a.present_value,
        payment: &a.payment,
        future_value: &a.future_value,
        payments_per_year: &a.payments_per_year,
        timing: &a.timing,
        compounds_per_year: &a.compounds_per_year,
    })
    .map_err(SkillError::InvalidArgs)
}

const SOLVE_FOR: &str = "What to calculate: payment (PMT), future_value (FV), present_value (PV), rate (I/Y) or periods (N). Leave that parameter out and give the other four. An amount that you leave out counts as 0, with a note: a loan that is paid off has future_value 0. A value given for what is calculated is not used, with a note.";
const MODE: &str = "Who pays what. signed (default): you write the signs, as on an HP-12C and in Excel: money you receive is positive, money you pay is negative. The other modes take amounts without a sign and set it: a minus sign is an error on money you receive, and is not used, with a note, on money you pay. loan: you receive present_value, pay payment, and still owe future_value at the end (a balance or balloon). savings: you pay in present_value and payment, and receive future_value. payout: you pay in present_value, and receive payment and what is left, future_value (a pension or withdrawals). Results always have the signs: a loan payment comes out negative.";
const PERIODS: &str = "N, the number of payments (not years), such as 360, or a time such as \"30 years\", \"30y\", \"360 months\" or \"2 years 6 months\", which is converted with payments_per_year. Above 0, at most 100,000 payments. A bare number up to 50 is read as payments, with a note. Weeks and days only work with weekly (or two-weekly) and daily payments. A fraction such as 24.5 is used in the equation as it is, as Excel does. Required unless it is calculated.";
const RATE: &str = "I/Y, the nominal rate per year in percent, such as 6 or \"6.25%\". It is divided over the payments of a year: do not divide by 12 yourself. Without a % sign a number between 0 and 1 is an error (0.05 could be 0.05% or 5%), and so is one above 100. \"0.5% per month\" works if payments_per_year is 12. \"6% monthly\" is an error, because it could be 6% a month or 6% a year compounded monthly. For an effective rate (APY, AER, EU or UK APR) set compounds_per_year to 1. A comma is the decimal mark, with a note: \"6,125\" is 6.125%. Above -100% and at most 10,000%; 0 and negative rates work. Required unless it is calculated.";
const PRESENT_VALUE: &str = "PV, the amount at the start, such as 200000, \"200,000\", \"200k\" or \"1.5 million\". The sign depends on mode. \"1.199,10\" and \"1,199.10\" both work; \"1,500\" is 1500. \"1.500\", \"2000,000\" and \"5m\" are errors, because they can mean two things. \"200,00\" is read as 200, with a note. At most 10^12. A currency sign is optional and nothing is converted. Empty counts as 0.";
const PAYMENT: &str = "PMT, the amount paid every period, always the same, such as -400, or 400 in mode loan, savings or payout. Same forms as present_value. \"500 a month\" works if payments_per_year is 12. Empty counts as 0.";
const FUTURE_VALUE: &str = "FV, the amount at the end, after the last period: a savings goal, or what is still owed on a loan. Same forms as present_value. Empty counts as 0.";
const PAYMENTS: &str = "Payments per year: 1, 2, 4, 6, 12 (default), 24, 26, 52 or 365. Set 1 for yearly payments or yearly periods. Without payments it sets how long a period is.";
const TIMING: &str = "When payments are made: end (default) of each period, as with most loans, or begin, as with rent, leases and deposits that start today.";
const COMPOUNDS: &str = "How often a year interest is added: same (default) as payments_per_year, or 1, 2, 4, 6, 12, 24, 26, 52 or 365. For example 2 for a Canadian mortgage, and 1 if the rate is an effective yearly rate.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::enumv("solve_for", core::SOLVE_FOR).required().describe(SOLVE_FOR))
        .param(Param::enumv("mode", core::MODES).default("signed").describe(MODE))
        .param(Param::string("periods").describe(PERIODS))
        .param(Param::string("rate").describe(RATE))
        .param(Param::string("present_value").describe(PRESENT_VALUE))
        .param(Param::string("payment").describe(PAYMENT))
        .param(Param::string("future_value").describe(FUTURE_VALUE))
        .param(Param::enumv("payments_per_year", core::PAYMENTS).default("12").describe(PAYMENTS))
        .param(Param::enumv("timing", core::TIMINGS).default("end").describe(TIMING))
        .param(Param::enumv("compounds_per_year", core::COMPOUNDING).default("same").describe(COMPOUNDS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct TvmCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/tvm-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Solve a time-value-of-money problem: give four of periods, rate, present value, payment and future value, and get the fifth",
    skill(
        description = "Solves the time-value-of-money equation like a financial calculator (the N, I/Y, PV, PMT and FV keys of an HP-12C or BA II Plus; Excel's PMT, FV, PV, NPER and RATE): give four and get the fifth. Loan payment: {\"solve_for\": \"payment\", \"mode\": \"loan\", \"periods\": \"30 years\", \"rate\": \"6%\", \"present_value\": \"200000\"} gives -1199.10 a month. Savings: {\"solve_for\": \"future_value\", \"mode\": \"savings\", \"periods\": \"120\", \"rate\": \"5%\", \"present_value\": \"10000\", \"payment\": \"200\"} gives 47526.55. Rate of a loan: {\"solve_for\": \"rate\", \"mode\": \"loan\", \"periods\": \"60\", \"present_value\": \"20000\", \"payment\": \"400\"} gives 7.4201% a year. Yearly payments need payments_per_year 1. In the result, money that you pay is negative and money that you receive is positive, in every mode. Returns summary; solved_for, answer and answer_unit; all five values; rate_percent_per_period and effective_annual_rate_percent; total_of_payments, total_you_pay, total_you_receive and interest (received minus paid: negative is interest you pay); whole_payments if N is not a whole number, with the size of the last payment, which total_of_payments then uses; other_rate_percent_per_year if two rates fit; the equation, also with the numbers; and notes: read them, they say how unclear input was read. If no rate or N fits, the error says why. Payments are equal and regular. Not for uneven cash flows (use npv-irr-calculator), a payment table (amortization-schedule), fees or a legal APR. Not financial advice.",
        parameters = schema_json()
    ),
)]
impl TvmCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "tvm-calculator", run) {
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
                "solve_for": { "type": "string", "enum": ["payment", "future_value", "present_value", "rate", "periods"], "description": SOLVE_FOR },
                "mode": { "type": "string", "enum": ["signed", "loan", "savings", "payout"], "default": "signed", "description": MODE },
                "periods": { "type": "string", "description": PERIODS },
                "rate": { "type": "string", "description": RATE },
                "present_value": { "type": "string", "description": PRESENT_VALUE },
                "payment": { "type": "string", "description": PAYMENT },
                "future_value": { "type": "string", "description": FUTURE_VALUE },
                "payments_per_year": { "type": "string", "enum": ["1", "2", "4", "6", "12", "24", "26", "52", "365"], "default": "12", "description": PAYMENTS },
                "timing": { "type": "string", "enum": ["end", "begin"], "default": "end", "description": TIMING },
                "compounds_per_year": { "type": "string", "enum": ["same", "1", "2", "4", "6", "12", "24", "26", "52", "365"], "default": "same", "description": COMPOUNDS }
            },
            "required": ["solve_for"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "tvm-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The three calls in the description; values from numpy-financial 1.0.0 (pmt, fv, rate).
    #[test]
    fn response() {
        let answer = |body: Value| call(body).unwrap()["answer"].as_f64().unwrap();
        assert!((answer(json!({ "solve_for": "payment", "mode": "loan", "periods": "30 years", "rate": "6%", "present_value": "200000" })) + 1199.101050305518).abs() < 1e-8);
        assert!((answer(json!({ "solve_for": "future_value", "mode": "savings", "periods": "120", "rate": "5%", "present_value": "10000", "payment": "200" })) - 47526.55).abs() < 0.005);
        assert!((answer(json!({ "solve_for": "rate", "mode": "loan", "periods": "60", "present_value": "20000", "payment": "400" })) - 7.4201).abs() < 5e-5);
        // Numbers instead of text, and null
        let r = call(json!({ "solve_for": "payment", "periods": 360, "rate": 6.125, "present_value": 200000.125, "payment": null, "payments_per_year": 12 })).unwrap();
        assert_eq!((&r["rate_percent_per_year"], &r["present_value"], &r["payments_per_year"]), (&json!(6.125), &json!(200000.125), &json!(12)));
        assert!(r.get("report").is_none() && r.get("whole_payments").is_none());
    }

    /// ISO 80000-1, 7.3.2: the comma is a decimal sign too. A JSON number never gets a note about it.
    #[test]
    fn notes_about_the_comma() {
        let notes = |pv: Value| call(json!({ "solve_for": "payment", "mode": "loan", "periods": 360, "rate": 6, "present_value": pv })).unwrap()["notes"].to_string();
        assert!(notes(json!("200,00")).contains("was read as 200, with the comma as the decimal mark"));
        for pv in [json!(2000.125), json!(200000), json!(2000.5), json!("2,000,000")] {
            assert!(!notes(pv.clone()).contains("decimal mark"), "{pv}");
        }
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_PERIODS, core::MAX_RATE, core::MAX_AMOUNT), (100, 1e5, 1e4, 1e12));
        for (body, message) in [
            (json!({ "rate": 0.05 }), "could mean 0.05% or 5%"),
            (json!({ "rate": 650 }), "percent or basis points"),
            (json!({ "rate": "6% monthly" }), "could mean 6% per year"),
            (json!({ "rate": "6% APY" }), "Set compounds_per_year to 1"),
            (json!({ "present_value": "1.500" }), "could mean 1.500 or 1500"),
            (json!({ "present_value": "2000,000" }), "could mean 2000 or 2000000"),
            (json!({ "mode": "payout", "payment": "-5" }), "write it without a minus sign"),
            (json!({ "present_value": "5m" }), "thousand or million"),
            (json!({ "periods": "90 days" }), "Weeks and days only work"),
            (json!({ "solve_for": "" }), "solve_for: this is missing"),
            (json!({ "pv": 5 }), "unknown field `pv`"),
            (json!({ "payment": [1] }), "must be a number or text"),
        ] {
            let mut full = json!({ "solve_for": "future_value", "periods": 120, "rate": 5, "present_value": 1000 });
            for (k, v) in body.as_object().unwrap() {
                full[k] = v.clone();
            }
            let error = call(full.clone()).unwrap_err();
            assert!(error.contains(message), "{full}: {error}");
        }
    }
}
