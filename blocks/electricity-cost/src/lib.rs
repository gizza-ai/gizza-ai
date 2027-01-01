//! gizza-ai/electricity-cost: what electrical appliances cost to run. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_electricity_cost_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    power: String,
    #[serde(deserialize_with = "text")]
    hours_per_day: String,
    #[serde(deserialize_with = "text")]
    price: String,
    #[serde(deserialize_with = "text")]
    quantity: String,
    #[serde(deserialize_with = "text")]
    days_of_use: String,
    #[serde(deserialize_with = "text")]
    duty_cycle: String,
    #[serde(deserialize_with = "text")]
    more_appliances: String,
}

/// Agents often send 300 instead of "300".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be a number or text, such as 1500 or \"1500 W\"; more_appliances is one text with a line for each appliance")),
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
        power: &a.power,
        hours_per_day: &a.hours_per_day,
        price: &a.price,
        quantity: &a.quantity,
        days_of_use: &a.days_of_use,
        duty_cycle: &a.duty_cycle,
        more_appliances: &a.more_appliances,
    })
    .map_err(SkillError::InvalidArgs)
}

const POWER: &str = "Power of one appliance while it runs, such as 1500, \"1500 W\" or \"1.5 kW\"; a plain number is watts, but below 10 it needs a unit, because 2 could be 2 W or 2 kW, and 10 to 22 gets a note. From 0.01 W to 100 kW. Also possible: the value of an energy label, such as \"300 kWh/year\" (best for fridges and freezers; also /month, /week or /day), up to 1000000 kWh per year; it already counts the time, so then pass \"\" as hours_per_day; or \"9 kWh/1000 h\" from the label of a lamp or screen, which is 9 W and does need the hours; or volts and amps, such as \"120 V 1.5 A\" (90 to 280 V). kWh without a period, kW/h, mW, VA, hp and BTU are errors. A name may stand in front, such as \"Heater: 1500 W\". For several appliances put the first one here and the others in more_appliances, or put all of them there and pass \"\" for both power and hours_per_day; the two may be empty but not left out (on the command line: power= hours_per_day=). In all numbers a decimal comma as in \"1,5\" is read as 1.5 with a note; \"1,500 W\" is 1500 with a note, and \"1.500 W\" is an error. No sums, ranges or exponents. At most 100 characters per field.";
const HOURS: &str = "Always needed with a power in watts; pass \"\" only if power is a label value such as 300 kWh/year, or if power is \"\" too because all appliances are in more_appliances. Time in use on a day when it is used, such as 3, \"3 h\", \"45 min\", \"1 h 30 min\" or \"24/7\"; a plain number is hours, and 10 or more but below 24 gets a note, because it could be minutes. From 1 second to 24 hours. For several uses add up the time. \"1:30\" is 1 h 30 min and \"1.30\" is 1.3 hours, both with a note.";
const PRICE: &str = "Price of one kWh from the user's bill, such as 0.17, \"$0.17\", \"\u{20ac}0.30/kWh\", \"28p\" or \"17 ct\"; ask for it, as the tool knows no tariffs. Whole currency units unless p, ct, cents or \u{f6}re is written: a plain 5 or more, or 5 or more in $, \u{20ac}, \u{a3}, AUD, CAD, CHF, NZD or SGD, is an error, because 30 is probably cents. 1 to 5 in these is used, with a note. Other currencies need their sign or code, such as \"JPY 31\" or \"\u{20b9}8\"; nothing is converted. Three decimals such as \"1.875 kr\" are fine, but a plain or $ \"1.875\" is an error, because it could be 1875 pesos: write 1.8750; so is \"JPY 1,500\". In currencies with small units, such as VND or IDR, \"1,901\" is 1901. Capitals do not matter. From 0 to 1000000. Leave out fixed daily or monthly charges. With different day and night rates calculate each part on its own.";
const QUANTITY: &str = "How many of the appliance in power, a whole number from 1 to 10000. Default 1.";
const DAYS: &str = "Optional. The days on which it is used, such as \"5/week\", \"20/month\", \"120/year\", \"weekdays\" or \"daily\". Empty means every day, 365 a year. At most 7 per week, 31 per month (30 or more is every day) or 365 per year. A plain number up to 31 is an error, because it could be per week, month or year; 32 to 365 is days per year.";
const DUTY: &str = "Optional. Part of the time in use during which it really draws the power, such as \"33%\" or \"1/3\", from 0.1% to 100%. Empty means 100%. Set it for anything that switches itself on and off: the US Department of Energy counts a fridge as running a third of the time, so use hours_per_day 24 and duty_cycle 1/3. Do not set it for a measured average power; it is not used with kWh/year. 1 or less without a percent sign is an error, because 0.33 could be 0.33% or 33%.";
const MORE: &str = "Optional. Other appliances, one per line or separated by ; and added to the first one, as \"name: power, hours per day, quantity, days, duty cycle\", such as \"Fridge: 150 W, 24 h, 33%\\nLamps: 10 W, 5 h, x6, 5/week\\nFreezer: 200 kWh/year\". Only power and hours are needed, or kWh/year alone. Write the duty cycle with a percent sign: a fraction such as 1/3 gets a note, and 3/7, 20/30 or 73/365 is an error, because it could be days per week, month or year. Every number needs its unit (W, kW, h, min, x, %, /week, /month, /year) and commas between the values; the order is free. quantity, days_of_use and duty_cycle do not apply to these lines. At most 200 lines, 20000 bytes and 60 characters per name.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("power").required().describe(POWER))
        .param(Param::string("hours_per_day").required().describe(HOURS))
        .param(Param::string("price").required().describe(PRICE))
        .param(Param::string("quantity").default("1").describe(QUANTITY))
        .param(Param::string("days_of_use").describe(DAYS))
        .param(Param::string("duty_cycle").describe(DUTY))
        .param(Param::string("more_appliances").describe(MORE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct ElectricityCost;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/electricity-cost",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Work out what appliances cost to run per day, month and year from watts, hours and price per kWh",
    skill(
        description = "Work out what one or more electrical appliances cost to run per day, month and year: watts x hours / 1000 = kWh, times the price of one kWh. Counts quantity, days of use and the duty cycle of appliances such as fridges, and accepts kWh per year from an energy label. Returns summary, per_day, per_month and per_year (each kwh and cost), currency, price_per_kwh, appliances (cost_per_hour, cost_per_day_of_use, cost_per_month, cost_per_year, kwh_per_year and share_percent of each) and notes: read them, they say how unclear input was read and what looks wrong. A year is 365 days and a month a twelfth of that, 30.42 days; Amounts have the decimals of the currency, or more if needed for 3 significant digits, such as 0.012. per_day is the average over the year, so with fewer days_of_use look at cost_per_day_of_use. It knows no tariffs and no typical wattages: get the price from the user, and say which values you assumed. Fixed charges and solar power are not included. For charging an electric car use ev-charging-cost.",
        parameters = schema_json()
    ),
)]
impl ElectricityCost {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "electricity-cost", run) {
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
                "power": { "type": "string", "description": POWER },
                "hours_per_day": { "type": "string", "description": HOURS },
                "price": { "type": "string", "description": PRICE },
                "quantity": { "type": "string", "default": "1", "description": QUANTITY },
                "days_of_use": { "type": "string", "description": DAYS },
                "duty_cycle": { "type": "string", "description": DUTY },
                "more_appliances": { "type": "string", "description": MORE }
            },
            "required": ["power", "hours_per_day", "price"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "electricity-cost", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The window fan of the US Department of Energy: 200 W, 4 h, 120 days, 8.5 cents: 96 kWh
    /// and $8.16 a year.
    #[test]
    fn response() {
        let r = call(json!({ "power": 200, "hours_per_day": 4, "price": 0.085, "days_of_use": "120/year" })).unwrap();
        assert_eq!(r["per_year"], json!({ "kwh": 96.0, "cost": 8.16 }));
        assert_eq!(r["per_month"], json!({ "kwh": 8.0, "cost": 0.68 }));
        assert_eq!(r["appliances"], json!([{ "quantity": 1, "power_w": 200.0, "hours_per_day": 4.0, "days_per_year": 120.0, "duty_cycle_percent": 100.0, "cost_per_hour": 0.017, "cost_per_day_of_use": 0.068, "cost_per_month": 0.68, "cost_per_year": 8.16, "kwh_per_year": 96.0, "share_percent": 100.0 }]));
        assert_eq!((&r["currency"], &r["notes"], &r["days_per_month"]), (&json!(null), &json!([]), &json!(30.4166667)));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::POWER_RANGE, core::LABEL_RANGE.1, core::DUTY_RANGE, core::QUANTITY_RANGE), ((0.01, 100_000.0), 1e6, (0.1, 100.0), (1.0, 10_000.0)));
        assert_eq!((core::MAX_PRICE, core::HIGH_PRICE, core::SMALL_POWER, core::MAX_CHARS), (1e6, 5.0, 10.0, 100));
        assert_eq!((core::MAX_LINES, core::MAX_LIST_BYTES, core::MAX_NAME), (200, 20_000, 60));
        let base = json!({ "power": "1500 W", "hours_per_day": "3 h", "price": "0.17" });
        let with = |field: &str, value: Value| {
            let mut body = base.clone();
            body[field] = value;
            call(body)
        };
        for (field, values) in [
            ("power", vec![json!(1500), json!("1.5 kW"), json!("300 kWh/year"), json!("9 kWh/week"), json!("45 kWh/1000 h"), json!("Heater: 1500 W"), json!("120 V 1.5 A"), json!("1,5 kW"), json!("1,500 W"), json!(10), json!(1500.125)]),
            ("hours_per_day", vec![json!(3), json!("45 min"), json!("1 h 30 min"), json!("24/7"), json!("1:30"), json!("1.30")]),
            ("price", vec![json!(0.17), json!("$0.17"), json!("\u{20ac}0.30/kWh"), json!("28p"), json!("17 ct"), json!("JPY 31"), json!("\u{20b9}8"), json!(0), json!(1.125), json!("89 \u{f6}re"), json!("1.875 kr"), json!(1.875), json!("1.8750"), json!("VND 1,901"), json!("28 P")]),
            ("quantity", vec![json!(1), json!(10000)]),
            ("days_of_use", vec![json!("5/week"), json!("20/month"), json!("120/year"), json!("weekdays"), json!("daily"), json!(32), json!(365)]),
            ("duty_cycle", vec![json!("33%"), json!("1/3"), json!(33), json!("0.1%")]),
            ("more_appliances", vec![json!("Fridge: 150 W, 24 h, 33%\nLamps: 10 W, 5 h, x6, 5/week\nFreezer: 200 kWh/year"), json!("a: 5 W, 1 h; b: 5 W, 1 h"), json!("a: 5 W, 1 h, 1/3")]),
        ] {
            for value in values {
                assert!(with(field, value.clone()).is_ok(), "{field} {value}: {:?}", with(field, value.clone()));
            }
        }
        for (field, values) in [
            ("power", vec![json!(2), json!("9.99"), json!("1.500 W"), json!("5 kWh"), json!("2 kW/h"), json!("500 mW"), json!("500 VA"), json!("1 hp"), json!("9000 BTU"), json!("48 V 2 A")]),
            ("price", vec![json!(5), json!("$5"), json!("SGD 5"), json!("1,500"), json!("1.875"), json!("$1.875"), json!("JPY 1,500"), json!(1000001)]),
            ("days_of_use", vec![json!(5), json!(31), json!("8/week")]),
            ("duty_cycle", vec![json!(0.33), json!(1)]),
            ("more_appliances", vec![json!("100, 5"), json!("a: 5 W, 1 h, 3/7"), json!("a: 5 W, 1 h, 20/30"), json!("a: 5 W, 1 h, 73/365"), json!(["TV: 100 W, 5 h"])]),
        ] {
            for value in values {
                assert!(with(field, value.clone()).is_err(), "{field} {value}");
            }
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "Still needed: power"),
            (json!({ "power": 1500, "hours_per_day": 3 }), "Still needed: price"),
            (json!({ "power": 1500, "watts": 11 }), "unknown field `watts`"),
            (json!({ "power": [1500] }), "must be a number or text"),
            (json!({ "power": 1500, "hours_per_day": 3, "price": 30 }), "Write 30 ct or 30p"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
        // The descriptions say to pass "" here.
        let list = json!({ "power": "", "hours_per_day": "", "price": 0.3, "more_appliances": "TV: 100 W, 5 h" });
        // 0.1 kW x 5 h x 365 = 182.5 kWh, x 0.3 = 54.75.
        assert_eq!(call(list).unwrap()["per_year"], json!({ "kwh": 182.5, "cost": 54.75 }));
        assert_eq!(call(json!({ "power": "300 kWh/year", "hours_per_day": "", "price": 0.3 })).unwrap()["per_year"]["cost"], 90.0);
        assert!(POWER.contains("pass \"\" for both power and hours_per_day") && POWER.contains("then pass \"\" as hours_per_day") && HOURS.contains("pass \"\" only if"));
        for power in ["White lamp: 60 W", "50 kWh/1000 h"] {
            assert!(call(json!({ "power": power, "hours_per_day": "", "price": 0.2 })).unwrap_err().contains("Still needed: hours_per_day"));
        }
        // Only the list, and a label without hours.
        assert!(call(json!({ "price": 0.3, "more_appliances": "TV: 100 W, 5 h" })).is_ok());
        assert!(call(json!({ "price": 0.3, "power": "300 kWh/year", "quantity": "1" })).is_ok());
    }
}
