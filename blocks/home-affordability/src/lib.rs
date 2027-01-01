//! gizza-ai/home-affordability: the highest home price within two debt-to-income limits.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_home_affordability_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    income: String,
    #[serde(deserialize_with = "text")]
    monthly_debts: String,
    #[serde(deserialize_with = "text")]
    down_payment: String,
    #[serde(deserialize_with = "text")]
    interest_rate: String,
    #[serde(deserialize_with = "text")]
    loan_term: String,
    #[serde(deserialize_with = "text")]
    property_tax: String,
    #[serde(deserialize_with = "text")]
    home_insurance: String,
    #[serde(deserialize_with = "text")]
    hoa_fees: String,
    #[serde(deserialize_with = "text")]
    pmi_rate: String,
    #[serde(deserialize_with = "text")]
    front_end_limit: String,
    #[serde(deserialize_with = "text")]
    back_end_limit: String,
}

/// Agents often send 500 instead of "500".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be a number or text, such as 500 or \"90000/year\"")),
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

fn run(a: Args) -> Result<core::Estimate, SkillError> {
    core::calculate(&core::Input {
        income: &a.income,
        monthly_debts: &a.monthly_debts,
        down_payment: &a.down_payment,
        interest_rate: &a.interest_rate,
        loan_term: &a.loan_term,
        property_tax: &a.property_tax,
        home_insurance: &a.home_insurance,
        hoa_fees: &a.hoa_fees,
        pmi_rate: &a.pmi_rate,
        front_end_limit: &a.front_end_limit,
        back_end_limit: &a.back_end_limit,
    })
    .map_err(SkillError::InvalidArgs)
}

const INCOME: &str = "Income before tax, with its period: \"90000/year\", \"7500/month\", \"1700/week\" or \"3400 every two weeks\". A number without a period is an error, because it could be per year or per month. Add several incomes with +, each with its period: \"60000/year + 1500/month\" (at most 20). Income after tax is an error. In all amounts a currency sign or code is optional (\"$90,000/year\", \"EUR 7500/month\") and must be the same everywhere; nothing is converted. k is thousand, M is an error. \"1,500\" is 1500, \"1.500\" is an error because it could be 1500 or 1.5, and \"12,5\" is 12.5 with a note. No ranges or calculations. At most 1000000000000 per amount and 200 characters per field.";
const DEBTS: &str = "Payments on other debts per month: car, student and personal loans, minimum card payments, support. Not the balance still owed, not the current rent, not living costs. Such as 500 or \"350 + 150\"; a plain number is per month, \"6000/year\" also works. At most 20 amounts. Empty counts as 0, with a note, so ask the user.";
const DOWN: &str = "Down payment: an amount such as 60000 or \"60k\", or a percentage of the price such as \"20%\" (0% to 90%). 0 if there is none. A plain number from above 0 to 100 is an error, because 20 could be 20% or an amount. Closing costs, often 2% to 5% of the price, are not counted, so leave them out of this amount.";
const RATE: &str = "Yearly interest rate of the mortgage, such as 6.5 or \"6.5%\", from 0% to 100%. The tool knows no current rates, so ask the user. A plain number between 0 and 1 is an error, because 0.065 could be 0.065% or 6.5%; write \"0.5%\" for a rate that low. A plain number above 25 gets a note, and so does an APR, because it includes fees. Fixed rate, charged monthly as in the US; Canadian mortgages compound twice a year and differ slightly.";
const TERM: &str = "Length of the loan in years, such as 30 or \"15 years\", or \"180 months\". From 1 to 50 years, in whole months. Default 30.";
const TAX: &str = "Property tax: per year as a percentage of the home price, such as \"1.1%\" (0% to 10%), which is solved together with the price; or an amount with its period, such as \"4800/year\" or \"400/month\", which stays the same whatever the price. A plain number other than 0 is an error. Empty is not counted, with a note, and makes the price too high, so ask the user.";
const INSURANCE: &str = "Home insurance, in the same form as property_tax: \"0.5%\" of the price per year (0% to 10%), \"1800/year\" or \"150/month\". A plain number other than 0 is an error. Empty is not counted, with a note.";
const HOA: &str = "Homeowners association or condo fees, such as 150; a plain number is per month, \"1800/year\" also works. Empty is 0.";
const PMI: &str = "Private mortgage insurance: yearly rate as a percentage of the loan, such as \"0.5%\", from 0% to 5%. Counted only while the down payment is under 20% of the price. A plain number below 0.1 is an error, because 0.005 could be 0.005% or 0.5%. Empty is not counted, with a note if the down payment is under 20%. Upfront fees, such as those of FHA loans, are not counted.";
const FRONT: &str = "Front-end limit: the highest part of the income for housing alone (loan payment, property tax, insurance, HOA fees, mortgage insurance), from 1% to 100%, such as 28 or \"28%\". Default 28%. FHA loans usually use 31%. \"none\" switches it off, as for VA loans. A plain number of 1 or less is an error, because 0.28 could be 28%.";
const BACK: &str = "Back-end limit: the highest part of the income for housing plus monthly_debts, from 1% to 100%, such as 36 or \"36%\". Default 36%. FHA loans usually use 43%, VA loans 41%. Above 50% gets a note. A plain number of 1 or less is an error, because 0.36 could be 36%.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("income").required().describe(INCOME))
        .param(Param::string("monthly_debts").describe(DEBTS))
        .param(Param::string("down_payment").required().describe(DOWN))
        .param(Param::string("interest_rate").required().describe(RATE))
        .param(Param::string("loan_term").default("30").describe(TERM))
        .param(Param::string("property_tax").describe(TAX))
        .param(Param::string("home_insurance").describe(INSURANCE))
        .param(Param::string("hoa_fees").describe(HOA))
        .param(Param::string("pmi_rate").describe(PMI))
        .param(Param::string("front_end_limit").default("28%").describe(FRONT))
        .param(Param::string("back_end_limit").default("36%").describe(BACK))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct HomeAffordability;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/home-affordability",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Estimate the highest home price that fits your income, debts and down payment under the 28/36 rule",
    skill(
        description = "Estimate the highest home price someone can afford from income before tax, monthly debts, down payment and mortgage rate. Housing alone may take 28% of income (front end) and housing plus debts 36% (back end); both can be changed. Property tax and insurance as a percentage of the price are solved together with the price, and mortgage insurance is counted under 20% down if pmi_rate is given. Returns summary, affordable (false with a price of 0 if the debts or fees leave no room), max_home_price (rounded down to a whole unit), loan_amount, down_payment, monthly_cost (total and its parts), binding_limit (front_end, back_end, both, or mortgage_insurance if a higher price would need mortgage insurance that does not fit), front_end_max_housing, back_end_max_housing, housing_percent_of_income, total_debt_percent_of_income and notes: read them, they say what was not counted. It knows no current rates, taxes or premiums: ask the user, and say which values you assumed. It is an estimate, not a lender's decision; credit score, closing costs, reserves and upkeep are not counted. For the payment on a known price use mortgage-calculator, for rent use rent-affordability.",
        parameters = schema_json()
    ),
)]
impl HomeAffordability {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "home-affordability", run) {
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
                "income": { "type": "string", "description": INCOME },
                "monthly_debts": { "type": "string", "description": DEBTS },
                "down_payment": { "type": "string", "description": DOWN },
                "interest_rate": { "type": "string", "description": RATE },
                "loan_term": { "type": "string", "default": "30", "description": TERM },
                "property_tax": { "type": "string", "description": TAX },
                "home_insurance": { "type": "string", "description": INSURANCE },
                "hoa_fees": { "type": "string", "description": HOA },
                "pmi_rate": { "type": "string", "description": PMI },
                "front_end_limit": { "type": "string", "default": "28%", "description": FRONT },
                "back_end_limit": { "type": "string", "default": "36%", "description": BACK }
            },
            "required": ["income", "down_payment", "interest_rate"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "home-affordability", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// mortgagecalculator.org prints this home of 400,000 with 1,918.56 + 225 + 200 = 2,343.56
    /// a month. 28% of 100,500 a year is 2,345, which is 1.44 more.
    #[test]
    fn response() {
        let r = call(json!({ "income": "100500/year", "monthly_debts": 600, "down_payment": 80000, "interest_rate": 6, "property_tax": "2700/year", "home_insurance": "2400/year" })).unwrap();
        // 1,920 / 0.0059955053 (6%, 30 years; Python decimal) = 320,239.9, rounded down.
        assert_eq!((&r["max_home_price"], &r["loan_amount"], &r["down_payment"]), (&json!(400239.0), &json!(320239.0), &json!(80000.0)));
        assert_eq!(r["monthly_cost"], json!({ "total": 2344.99, "principal_and_interest": 1919.99, "property_tax": 225.0, "home_insurance": 200.0, "hoa_fees": 0.0, "mortgage_insurance": 0.0 }));
        assert_eq!((&r["binding_limit"], &r["affordable"], &r["currency"], &r["notes"]), (&json!("front_end"), &json!(true), &json!(null), &json!(["The down payment is 19.99% of the price. Below 20% most lenders ask for mortgage insurance, which lowers the price. Enter its yearly rate in pmi_rate to count it."])));
        assert_eq!((&r["front_end_max_housing"], &r["back_end_max_housing"]), (&json!(2345.0), &json!(2415.0)));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::DOWN_PERCENT, core::YEARS_RANGE, core::DEFAULT_YEARS, core::MAX_INTEREST), ((0.0, 90.0), (1, 50), 30, 100.0));
        assert_eq!((core::MAX_COST_PERCENT, core::MAX_PMI, core::LIMIT_RANGE, core::FRONT_END, core::BACK_END), (10.0, 5.0, (1.0, 100.0), 28.0, 36.0));
        assert_eq!((core::MAX_AMOUNT, core::MAX_CHARS, core::MAX_PARTS), (1e12, 200, 20));
        let base = json!({ "income": "90000/year", "down_payment": 60000, "interest_rate": 6.5 });
        let with = |field: &str, value: Value| {
            let mut body = base.clone();
            body[field] = value;
            call(body)
        };
        for (field, values) in [
            ("income", vec![json!("7500/month"), json!("1700/week"), json!("3400 every two weeks"), json!("60000/year + 1500/month"), json!("$90,000/year"), json!("EUR 7500/month"), json!("90k/year"), json!("1000000000000/year")]),
            ("monthly_debts", vec![json!(500), json!("350 + 150"), json!("6000/year"), json!(0), json!(""), json!(null)]),
            ("down_payment", vec![json!("60k"), json!("20%"), json!(0), json!("0%"), json!("90%"), json!(101)]),
            ("interest_rate", vec![json!("6.5%"), json!("0.5%"), json!(0), json!(1), json!(100), json!(6.125), json!("6,5")]),
            ("loan_term", vec![json!(30), json!("15 years"), json!("180 months"), json!(1), json!(50)]),
            ("property_tax", vec![json!("1.1%"), json!("4800/year"), json!("400/month"), json!(0), json!("10%")]),
            ("home_insurance", vec![json!("0.5%"), json!("1800/year"), json!("150/month")]),
            ("hoa_fees", vec![json!(150), json!("1800/year")]),
            ("pmi_rate", vec![json!("0.5%"), json!(0.5), json!("5%"), json!("0.05%")]),
            ("front_end_limit", vec![json!(28), json!("28%"), json!("none"), json!("1%"), json!(100)]),
            ("back_end_limit", vec![json!(36), json!("36%"), json!(43)]),
        ] {
            for value in values {
                assert!(with(field, value.clone()).is_ok(), "{field} {value}: {:?}", with(field, value.clone()));
            }
        }
        for (field, values) in [
            ("income", vec![json!(90000), json!("90000"), json!("60000 + 1500/month"), json!("5000/month net"), json!("1.500/month"), json!("0.1M/year"), json!("1000000000001/year")]),
            ("monthly_debts", vec![json!("12%"), json!(-1), json!([500])]),
            ("down_payment", vec![json!(20), json!(100), json!("91%"), json!(-5000)]),
            ("interest_rate", vec![json!(0.065), json!("100.1"), json!(-1)]),
            ("loan_term", vec![json!(0), json!(51), json!(360), json!("7.3 years")]),
            ("property_tax", vec![json!(1.1), json!(4800), json!("10.1%")]),
            ("home_insurance", vec![json!(1800)]),
            ("pmi_rate", vec![json!(0.005), json!("5.1%")]),
            ("front_end_limit", vec![json!(0.28), json!(1), json!("101%")]),
            ("back_end_limit", vec![json!(0.36), json!("none")]),
        ] {
            for value in values {
                assert!(with(field, value.clone()).is_err(), "{field} {value}");
            }
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "Still needed: income"),
            (json!({ "income": "90000/year", "down_payment": 0 }), "Still needed: interest_rate"),
            (json!({ "income": 90000, "down_payment": 0, "interest_rate": 6 }), "Write 90000/year or 90000/month"),
            (json!({ "salary": 1 }), "unknown field `salary`"),
            (json!({ "income": [1] }), "must be a number or text"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
