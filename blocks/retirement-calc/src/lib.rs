//! gizza-ai/retirement-calc: retirement savings projection. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_retirement_calc_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    current_age: String,
    #[serde(deserialize_with = "text")]
    retirement_age: String,
    #[serde(deserialize_with = "text")]
    current_savings: String,
    #[serde(deserialize_with = "text")]
    contribution: String,
    #[serde(deserialize_with = "text")]
    contribution_frequency: String,
    #[serde(deserialize_with = "text")]
    contribution_growth: String,
    #[serde(deserialize_with = "text")]
    annual_return: String,
    #[serde(deserialize_with = "text")]
    inflation: String,
    #[serde(deserialize_with = "text")]
    withdrawal_rate: String,
    #[serde(deserialize_with = "text")]
    desired_income: String,
    #[serde(deserialize_with = "text")]
    retirement_return: String,
    #[serde(deserialize_with = "text")]
    plan_to_age: String,
    #[serde(deserialize_with = "text")]
    compounding: String,
    #[serde(deserialize_with = "text")]
    schedule: String,
}

/// Agents often send 50000 instead of "50000".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be a number or text, such as 50000 or \"6.5%\"")),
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

fn run(a: Args) -> Result<core::Projection, SkillError> {
    core::calculate(&core::Input {
        current_age: &a.current_age,
        retirement_age: &a.retirement_age,
        current_savings: &a.current_savings,
        contribution: &a.contribution,
        contribution_frequency: &a.contribution_frequency,
        contribution_growth: &a.contribution_growth,
        annual_return: &a.annual_return,
        inflation: &a.inflation,
        withdrawal_rate: &a.withdrawal_rate,
        desired_income: &a.desired_income,
        retirement_return: &a.retirement_return,
        plan_to_age: &a.plan_to_age,
        compounding: &a.compounding,
        schedule: &a.schedule,
    })
    .map_err(SkillError::InvalidArgs)
}

const CURRENT_AGE: &str = "Your age now in whole years, 0 to 100, such as 35. Not a year of birth.";
const RETIREMENT_AGE: &str = "Age at which you stop saving and start taking money out, in whole years, such as 65. At most 100 and not lower than current_age. It is an age, not a number of years to go. If you are already retired, use the same number as current_age.";
const SAVINGS: &str = "Total saved for retirement so far, such as \"50000\", or 0 if nothing. In all amounts: a currency sign or ISO code is optional (\"$50,000\", \"50.000,00 €\", \"EUR 100\") and must be the same everywhere; \"50k\" is 50000 and \"1.2M\" is 1.2 million, with a note. \"1,500\" is read as 1500, with a note; \"12,5\" as 12.5, with a note. The text \"1.500\" is an error, because it could be 1500 or 1.5: write 1500, or 1.5000; a JSON number 1.125 is fine. No plain spaces inside a number, no sums, no ranges, no \"per month\", nothing negative. At most 12 digits before the decimal point, 6 decimals and 100 characters. Savings of more than 10^13 at retirement are an error.";
const CONTRIBUTION: &str = "Amount added every month, or every year if contribution_frequency is annually, such as \"500\". Default 0. Include an employer match. An amount, not a percentage of salary. It is paid at the end of each period until retirement_age. Same formats and limits as current_savings.";
const FREQUENCY: &str = "How often contribution is paid: monthly (default) or annually. For a payment every two weeks, multiply it by 26, enter that and use annually.";
const GROWTH: &str = "Percent by which the contribution is raised every year, such as \"2\" to keep up with a salary. 0 to 50, default 0: the contribution stays the same amount for all years. In all percentages the % sign is optional, but a number between 0 and 1 without it is an error, because 0.07 could be 0.07% or 7%: write \"7\", or \"0.5%\" for half a percent. \"6,5\" is read as 6.5, with a note.";
const RETURN: &str = "Expected return on the savings per year until retirement, in percent and before inflation (nominal), after fees: \"6\". -50 to 50, default 6. If you only know a return after inflation (real), enter it here, set inflation to 0 and read every result in today's money. Same format as contribution_growth.";
const INFLATION: &str = "Expected inflation per year in percent, -10 to 50, default 3. It is used to show results in today's money, to raise withdrawals every year, and to turn desired_income into the prices at retirement. It does not raise contributions; use contribution_growth for that. Same format as contribution_growth.";
const WITHDRAWAL: &str = "Percent of the savings taken out in the first year of retirement, 0.1 to 100, default 4 (the \"4% rule\"). A twelfth is taken at the start of each month; after each year the amount rises with inflation, whatever the balance is. Also sets the savings needed for desired_income: income ÷ rate. An amount of money goes into desired_income instead. Same format as contribution_growth.";
const DESIRED: &str = "Optional. Income you want from these savings per year, before tax, in today's money, such as \"40000\". First subtract pensions and state benefits. Adds goal: savings needed, surplus or shortfall, the contribution that reaches it and the earliest age. For a monthly amount, multiply it by 12. An amount, not a percentage of salary. Same formats and limits as current_savings.";
const LATER_RETURN: &str = "Optional. Return per year during retirement, in percent before inflation, such as \"5\" for safer investments. -50 to 50. If it is left out, annual_return is used. Same format as contribution_growth.";
const PLAN_AGE: &str = "Age the money should last to, in whole years, above retirement_age and at most 120. Default 95. The result says whether the money lasts to this age or when it runs out.";
const COMPOUNDING: &str = "How the yearly returns turn into monthly ones. annually (default): 6 means exactly 6% growth over a year, as fund returns are quoted. monthly: 6 means 0.5% a month, which is 6.17% over a year, as textbooks, bank rates and many other calculators use it.";
const SCHEDULE: &str = "Rows with the savings by age: five_years (default), yearly or none. The row at retirement_age is before the first withdrawal.";

fn descriptor() -> ToolDescriptor {
    let max = f64::from(core::MAX_RETIREMENT_AGE);
    ToolDescriptor::new(Input::None)
        .param(Param::integer("current_age").required().min(0.0).max(max).describe(CURRENT_AGE))
        .param(Param::integer("retirement_age").required().min(0.0).max(max).describe(RETIREMENT_AGE))
        .param(Param::string("current_savings").required().describe(SAVINGS))
        .param(Param::string("contribution").default("0").describe(CONTRIBUTION))
        .param(Param::enumv("contribution_frequency", ["monthly", "annually"]).default("monthly").describe(FREQUENCY))
        .param(Param::string("contribution_growth").default("0").describe(GROWTH))
        .param(Param::string("annual_return").default("6").describe(RETURN))
        .param(Param::string("inflation").default("3").describe(INFLATION))
        .param(Param::string("withdrawal_rate").default("4").describe(WITHDRAWAL))
        .param(Param::string("desired_income").describe(DESIRED))
        .param(Param::string("retirement_return").describe(LATER_RETURN))
        .param(Param::integer("plan_to_age").default(core::DEFAULT_PLAN_AGE).min(1.0).max(f64::from(core::MAX_PLAN_AGE)).describe(PLAN_AGE))
        .param(Param::enumv("compounding", ["annually", "monthly"]).default("annually").describe(COMPOUNDING))
        .param(Param::enumv("schedule", ["five_years", "yearly", "none"]).default("five_years").describe(SCHEDULE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct RetirementCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/retirement-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Project retirement savings, the income they give and how long the money lasts",
    skill(
        description = "Project retirement savings from current savings, contributions, return and inflation, and the income a withdrawal rate gives. Returns summary, savings_at_retirement, total_contributions, total_growth, income (first year, monthly, whether the money lasts to plan_to_age or the age it runs out), schedule by age, assumptions and notes. With desired_income also goal: savings needed, surplus (negative: missing), contribution_needed per month or year, and earliest_retirement_age (null if not by age 100). Fields ending in _today are in today's money; all others are amounts of that future year. runs_out_age 84.25 is 84 years and 3 months. The defaults are 6% return, 3% inflation, a 4% withdrawal rate and age 95: tell the user when you rely on them, and read the notes. Assumes the same return every year, contributions at the end and withdrawals at the start of each period, and no taxes, fees, pension or other income. It is an estimate, not advice. For growth of a lump sum without retirement use compound-interest-calculator.",
        parameters = schema_json()
    ),
)]
impl RetirementCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "retirement-calc", run) {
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
                "current_age": { "type": "integer", "minimum": 0, "maximum": 100, "description": CURRENT_AGE },
                "retirement_age": { "type": "integer", "minimum": 0, "maximum": 100, "description": RETIREMENT_AGE },
                "current_savings": { "type": "string", "description": SAVINGS },
                "contribution": { "type": "string", "default": "0", "description": CONTRIBUTION },
                "contribution_frequency": { "type": "string", "enum": ["monthly", "annually"], "default": "monthly", "description": FREQUENCY },
                "contribution_growth": { "type": "string", "default": "0", "description": GROWTH },
                "annual_return": { "type": "string", "default": "6", "description": RETURN },
                "inflation": { "type": "string", "default": "3", "description": INFLATION },
                "withdrawal_rate": { "type": "string", "default": "4", "description": WITHDRAWAL },
                "desired_income": { "type": "string", "description": DESIRED },
                "retirement_return": { "type": "string", "description": LATER_RETURN },
                "plan_to_age": { "type": "integer", "minimum": 1, "maximum": 120, "default": 95, "description": PLAN_AGE },
                "compounding": { "type": "string", "enum": ["annually", "monthly"], "default": "annually", "description": COMPOUNDING },
                "schedule": { "type": "string", "enum": ["five_years", "yearly", "none"], "default": "five_years", "description": SCHEDULE }
            },
            "required": ["current_age", "retirement_age", "current_savings"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "retirement-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Microsoft's FV help page, example 2: 12 payments of 1000 at 12%/12 give 12,682.50.
    #[test]
    fn response() {
        let r = call(json!({ "current_age": 64, "retirement_age": 65, "current_savings": 0, "contribution": 1000, "annual_return": 12, "inflation": 0, "compounding": "monthly", "plan_to_age": 95, "schedule": "none" })).unwrap();
        assert_eq!((&r["savings_at_retirement"], &r["total_contributions"], &r["total_growth"]), (&json!(12682.5), &json!(12000.0), &json!(682.5)));
        assert_eq!(r["income"]["first_year"], json!(507.3));
        assert!(r.get("goal").is_none() && r.get("schedule").is_none());
    }

    #[test]
    fn descriptions_are_true() {
        assert!(SAVINGS.contains(&format!("At most {} digits before the decimal point, {} decimals and {} characters", core::MAX_INT_DIGITS, core::MAX_DECIMALS, core::MAX_CHARS)));
        assert_eq!(core::MAX_BALANCE, 1e13);
        assert_eq!((core::RETURN_RANGE, core::INFLATION_RANGE, core::GROWTH_RANGE, core::WITHDRAWAL_RANGE), ((-50.0, 50.0), (-10.0, 50.0), (0.0, 50.0), (0.1, 100.0)));
        // Leaving the options out is the same as sending the defaults.
        let short = call(json!({ "current_age": 35, "retirement_age": 65, "current_savings": 50000 })).unwrap();
        let mut full = json!({ "current_age": 35, "retirement_age": 65, "current_savings": 50000 });
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        for (key, property) in schema["properties"].as_object().unwrap() {
            if let Some(v) = property.get("default") {
                full[key] = v.clone();
            }
        }
        assert_eq!(short, call(full).unwrap());
        let savings = |v: Value| call(json!({ "current_age": 65, "retirement_age": 65, "current_savings": v })).map(|r| r["savings_at_retirement"].as_f64().unwrap());
        for (v, value) in [
            (json!("$50,000"), 50000.0), (json!("50.000,00 €"), 50000.0), (json!("EUR 100"), 100.0), (json!("50k"), 50000.0), (json!("1.2M"), 1.2e6),
            (json!("1,500"), 1500.0), (json!("12,5"), 12.5), (json!("1.5000"), 1.5), (json!(1.125), 1.13), (json!(1234.5), 1234.5),
        ] {
            assert_eq!(savings(v.clone()).unwrap(), value, "{v}");
        }
        for bad in ["1.500", "1 500", "1+2", "10-12", "100 per month", "-1", "5%"] {
            assert!(savings(json!(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "current_age is missing"),
            (json!({ "current_age": 35 }), "retirement_age is missing"),
            (json!({ "current_age": 35, "retirement_age": 65 }), "current_savings is missing"),
            (json!({ "current_age": 35, "retirement_age": 65, "current_savings": 0 }), "nothing to project"),
            (json!({ "current_age": 35.5, "retirement_age": 65 }), "whole years"),
            (json!({ "current_age": [1] }), "must be a number or text"),
            (json!({ "current_age": 35, "retirement_age": 65, "savings": 5 }), "unknown field `savings`"),
            (json!({ "current_age": 35, "retirement_age": 65, "current_savings": 0, "contribution": 5, "annual_return": 0.07 }), "could be 0.07% or 7%"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
