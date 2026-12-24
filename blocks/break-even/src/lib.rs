//! gizza-ai/break-even: break-even point in units and revenue. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_break_even_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    fixed_costs: String,
    #[serde(default, deserialize_with = "text")]
    price: String,
    #[serde(default, deserialize_with = "text")]
    variable_cost: String,
    #[serde(default, deserialize_with = "text")]
    target_profit: String,
    #[serde(default, deserialize_with = "text")]
    expected_units: String,
}

/// Agents often send 18000 instead of "18000".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be a number or text, such as 18000 or \"49.99\"")),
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

#[derive(Serialize)]
struct Target {
    units: f64,
    units_exact: f64,
    revenue: f64,
    revenue_whole_units: f64,
}

#[derive(Serialize)]
struct Expected {
    units: f64,
    revenue: f64,
    total_costs: f64,
    profit: f64,
    margin_of_safety_units: f64,
    margin_of_safety_revenue: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    margin_of_safety_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    break_even_price: Option<f64>,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    break_even_units: f64,
    break_even_units_exact: f64,
    break_even_revenue: f64,
    break_even_revenue_whole_units: f64,
    variable_cost_per_unit: f64,
    contribution_margin_per_unit: f64,
    contribution_margin_percent: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<Target>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expected: Option<Expected>,
    #[serde(skip_serializing_if = "Option::is_none")]
    currency: Option<String>,
    calculation: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let input = core::Input { fixed_costs: &a.fixed_costs, price: &a.price, variable_cost: &a.variable_cost, target_profit: &a.target_profit, expected_units: &a.expected_units };
    let r = core::calculate(&input).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        summary: r.summary,
        break_even_units: r.break_even.units,
        break_even_units_exact: r.break_even.units_exact,
        break_even_revenue: r.break_even.revenue,
        break_even_revenue_whole_units: r.break_even.revenue_whole_units,
        variable_cost_per_unit: r.variable_cost_per_unit,
        contribution_margin_per_unit: r.contribution_margin_per_unit,
        contribution_margin_percent: r.contribution_margin_percent,
        target: r.target.map(|t| Target { units: t.units, units_exact: t.units_exact, revenue: t.revenue, revenue_whole_units: t.revenue_whole_units }),
        expected: r.expected.map(|e| Expected {
            units: e.units,
            revenue: e.revenue,
            total_costs: e.total_costs,
            profit: e.profit,
            margin_of_safety_units: e.margin_of_safety_units,
            margin_of_safety_revenue: e.margin_of_safety_revenue,
            margin_of_safety_percent: e.margin_of_safety_percent,
            break_even_price: e.break_even_price,
        }),
        currency: r.currency,
        calculation: r.calculation,
        notes: r.notes,
    })
}

const FIXED: &str = "Costs that stay the same however much is sold, such as rent and salaries, for one period such as a month: \"18000\". Several costs can be added up with +, at most 20: \"1200 + 450 + 300\". target_profit and expected_units must be for the same period. In all amounts: a currency sign or ISO code is optional (\"$1,234.50\", \"1.234,50 €\", \"EUR 100\") and must be the same everywhere; k is thousand (\"50k\"), M is an error because it can be a thousand or a million. \"1,500\" is read as 1500, with a note; \"12,5\" as 12.5, with a note. The text \"1.500\" is an error, because it could be 1500 or 1.5: write 1500, or 1.5000; a JSON number 1.125 is fine. No plain spaces inside a number, no ranges, no words such as \"per month\", no cents (\"50c\"). Nothing negative. At most 12 digits before the decimal point, 6 decimals and 200 characters.";
const PRICE: &str = "Selling price of one unit, such as \"100\" or \"49.99\", above 0 and higher than the variable cost. Enter it without sales tax or VAT and after discounts. Same formats and limits as fixed_costs, but one amount only, no sum.";
const VARIABLE: &str = "Cost of making and selling one more unit, such as material, packaging and fees: \"20\". This is per unit, not the total. A percentage is a part of the price: \"40%\". Amounts and percentages can be added up, at most 20: \"12 + 2.9% + 0.30\" for a card fee. Without a % sign, 40 is an amount of money. Enter 0 if there is none. Same formats and limits as fixed_costs.";
const TARGET: &str = "Optional. Profit you want in the same period as the fixed costs, before tax, such as \"5000\". Adds the units and revenue needed for it. An amount, not a percentage; for a profit of 10% of revenue, leave this out and add 10% to variable_cost: \"20 + 10%\". For a profit after tax, divide it by (1 − tax rate) first. Same formats and limits as fixed_costs, but no sum.";
const EXPECTED: &str = "Optional. Units you sell or expect to sell in the same period as the fixed costs, such as \"300\". Adds the profit or loss at that number, the margin of safety and the lowest price without a loss, rounded up to the next cent or as finely as the price is given. A number of units, not revenue; 0 and decimals such as 2.5 are possible. \"1,200\" is read as 1200, with a note; the text \"1.200\" is an error. Same limits as fixed_costs, no sum.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("fixed_costs").required().describe(FIXED))
        .param(Param::string("price").required().describe(PRICE))
        .param(Param::string("variable_cost").required().describe(VARIABLE))
        .param(Param::string("target_profit").describe(TARGET))
        .param(Param::string("expected_units").describe(EXPECTED))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct BreakEven;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/break-even",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the break-even point in units and revenue from fixed costs, price and variable cost",
    skill(
        description = "Calculate how many units of one product must be sold to cover all costs: fixed costs ÷ (price − variable cost per unit), and the revenue at that point. Optionally also the units and revenue for a target profit, and the profit or loss, margin of safety and lowest price without a loss at an expected number of units. Returns summary, break_even_units (rounded up to whole units), break_even_units_exact, break_even_revenue (for the exact units; break_even_revenue_whole_units is for the rounded ones), variable_cost_per_unit, contribution_margin_per_unit, contribution_margin_percent (of the price), target, expected, currency if one was given, calculation and notes. Read the notes if there are any: they say how an unclear number was read. In expected, a negative profit is a loss, and a negative margin of safety is what is missing to break even. Totals are rounded to the decimals of the currency, 2 if none is given. If the price is not higher than the variable cost, there is no break-even point and the result is an error that says so. More than 10^15 units is an error too. Price and costs are assumed to be the same for every unit: no discounts by quantity, no steps in fixed costs, and one product, not a mix. For the break-even ROAS of ads use roas-calc.",
        parameters = schema_json()
    ),
)]
impl BreakEven {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "break-even", run) {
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
                "fixed_costs": { "type": "string", "description": FIXED },
                "price": { "type": "string", "description": PRICE },
                "variable_cost": { "type": "string", "description": VARIABLE },
                "target_profit": { "type": "string", "description": TARGET },
                "expected_units": { "type": "string", "description": EXPECTED }
            },
            "required": ["fixed_costs", "price", "variable_cost"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "break-even", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// OpenStax, Principles of Managerial Accounting, 3.2: Hicks Manufacturing.
    #[test]
    fn response() {
        assert_eq!(
            call(json!({ "fixed_costs": 18000, "price": "$100", "variable_cost": 20.0, "target_profit": "16000", "expected_units": 300 })).unwrap(),
            json!({
                "summary": "Break-even at 225 units or $22,500 of revenue. A profit of $16,000 takes 425 units or $42,500 of revenue. At 300 units: a profit of $6,000.",
                "break_even_units": 225.0, "break_even_units_exact": 225.0, "break_even_revenue": 22500.0, "break_even_revenue_whole_units": 22500.0,
                "variable_cost_per_unit": 20.0, "contribution_margin_per_unit": 80.0, "contribution_margin_percent": 80.0,
                "target": { "units": 425.0, "units_exact": 425.0, "revenue": 42500.0, "revenue_whole_units": 42500.0 },
                "expected": { "units": 300.0, "revenue": 30000.0, "total_costs": 24000.0, "profit": 6000.0, "margin_of_safety_units": 75.0, "margin_of_safety_revenue": 7500.0, "margin_of_safety_percent": 25.0, "break_even_price": 80.0 },
                "currency": "$",
                "calculation": [
                    "Contribution margin per unit = price − variable cost = $100 − $20 = $80",
                    "Break-even units = fixed costs ÷ contribution margin = $18,000 ÷ $80 = 225 units",
                    "Break-even revenue = fixed costs × price ÷ contribution margin = $18,000 × $100 ÷ $80 = $22,500",
                    "Units for the target profit = (fixed costs + target profit) ÷ contribution margin = ($18,000 + $16,000) ÷ $80 = 425 units"
                ]
            })
        );
    }

    /// The limits and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(FIXED.contains(&format!("at most {}: ", core::MAX_PARTS)));
        assert!(FIXED.contains(&format!("At most {} digits before the decimal point, {} decimals and {} characters", core::MAX_INT_DIGITS, core::MAX_DECIMALS, core::MAX_CHARS)));
        assert_eq!(core::MAX_UNITS, 10_i128.pow(15));
        let fixed = |v: Value| call(json!({ "fixed_costs": v, "price": 1, "variable_cost": 0 })).map(|r| r["break_even_units_exact"].as_f64().unwrap());
        for (v, value) in [
            (json!("1200 + 450 + 300"), 1950.0), (json!("$1,234.50"), 1234.5), (json!("1.234,50 €"), 1234.5), (json!("EUR 100"), 100.0), (json!("50k"), 50000.0),
            (json!("1,500"), 1500.0), (json!("12,5"), 12.5), (json!("1.5000"), 1.5), (json!(1.125), 1.125),
        ] {
            assert_eq!(fixed(v.clone()).unwrap(), value, "{v}");
        }
        for bad in ["1.500", "2M", "1 500", "10-12", "100 per month", "50c", "-1"] {
            assert!(fixed(json!(bad)).is_err(), "{bad}");
        }
        for (key, bad) in [("price", "1 + 2"), ("price", "0"), ("price", "20"), ("target_profit", "10%"), ("target_profit", "1+1"), ("expected_units", "1.200"), ("expected_units", "$300")] {
            let mut body = json!({ "fixed_costs": 100, "price": 50, "variable_cost": 20 });
            body[key] = json!(bad);
            assert!(call(body).is_err(), "{key} {bad}");
        }
        // 10% of revenue: 100 ÷ (50 − 20 − 5) = 4 units, 200 revenue, 20 profit.
        let r = call(json!({ "fixed_costs": 100, "price": 50, "variable_cost": "20 + 10%" })).unwrap();
        assert_eq!((&r["break_even_units"], &r["break_even_revenue"]), (&json!(4.0), &json!(200.0)));
        assert_eq!(call(json!({ "fixed_costs": 100, "price": 50, "variable_cost": 20, "expected_units": 2.5 })).unwrap()["expected"]["profit"], json!(-25.0));
    }

    #[test]
    fn json_numbers_keep_their_value() {
        for cents in 0..100_000_i64 {
            let n = serde_json::Number::from_f64(cents as f64 / 1000.0).unwrap();
            assert_eq!(number_text(&n).parse::<f64>().unwrap(), cents as f64 / 1000.0);
        }
        for v in [49.99, 1.125, 0.001, 0.000001, 123.4567, 1e5, 18000.5] {
            let r = call(json!({ "fixed_costs": v, "price": 1, "variable_cost": 0, "expected_units": null })).unwrap();
            assert_eq!((&r["break_even_units_exact"], r.get("notes")), (&json!(v), None));
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "fixed_costs is missing"),
            (json!({ "fixed_costs": 1, "price": 2 }), "variable_cost is missing"),
            (json!({ "fixed_costs": [1], "price": 2 }), "must be a number or text"),
            (json!({ "fixed_costs": 1, "price": 2, "variable_cost": 1, "units": 5 }), "unknown field `units`"),
            (json!({ "fixed_costs": 1, "price": 1, "variable_cost": 2 }), "no break-even point"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
