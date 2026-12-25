//! gizza-ai/ev-charging-cost: cost, added range and time of charging an electric car. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_ev_charging_cost_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    battery: String,
    #[serde(deserialize_with = "text")]
    start: String,
    #[serde(deserialize_with = "text")]
    target: String,
    #[serde(deserialize_with = "text")]
    price: String,
    #[serde(deserialize_with = "text")]
    charger_power: String,
    #[serde(deserialize_with = "text")]
    car_max_power: String,
    #[serde(deserialize_with = "text")]
    consumption: String,
    #[serde(deserialize_with = "text")]
    consumption_unit: String,
    consumption_includes_losses: Option<bool>,
    #[serde(deserialize_with = "text")]
    charging_efficiency: String,
    #[serde(deserialize_with = "text")]
    session_fee: String,
}

/// Agents often send 300 instead of "300".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter except consumption_includes_losses must be a number or text, such as 75 or \"75 kWh\"")),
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
        battery: &a.battery,
        start: &a.start,
        target: &a.target,
        price: &a.price,
        charger_power: &a.charger_power,
        car_max_power: &a.car_max_power,
        consumption: &a.consumption,
        consumption_unit: &a.consumption_unit,
        consumption_includes_losses: a.consumption_includes_losses.unwrap_or(false),
        charging_efficiency: &a.charging_efficiency,
        session_fee: &a.session_fee,
    })
    .map_err(SkillError::InvalidArgs)
}

const BATTERY: &str = "Usable battery capacity in kWh, such as 75 or \"75 kWh\". From 0.1 to 1000 kWh; Wh works if written, kW and Ah are errors. Look up the car if the user names only a model. In all numbers: a decimal comma as in \"7,4\" is read as 7.4 with a note; where \"1,500\" or \"1.500\" could be 1500 or 1.5, the reading that fits the limits is used, with a note for thousands, and if both fit it is an error (a JSON number is never ambiguous). No sums, ranges or exponents. At most 100 characters per field.";
const START: &str = "Battery level before charging in percent, 0 to 100, below target. Default 20, named in notes when it was assumed. Write 20 or \"20%\"; 0.2 without a percent sign is an error, because it could be 0.2% or 20%.";
const TARGET: &str = "Battery level after charging in percent, up to 100, above start. Default 80, named in notes when it was assumed. 0.8 and 1 without a percent sign are errors.";
const PRICE: &str = "Optional. Price of one kWh, such as 0.17, \"$0.17\", \"€0.30/kWh\", \"28p\" or \"17 ct\"; 0 if it is free. Without it there is no cost. The currency sign or ISO code is optional and nothing is converted. Pence, cents and öre need p, ct or öre: a bare 5 or more is an error, because 17 could be cents, pence or a currency such as yen; with $, € or £ it is used, with a warning, and so is 10 or more in kr. \"1,500\" is 1.5 for currencies such as EUR and GBP and otherwise an error. Prices per minute are not supported. With a cheaper night rate, calculate each part of the session on its own. From 0 to 1000000.";
const CHARGER_POWER: &str = "Optional. Power of the charger in kW, such as 11 or \"7.4 kW\", or volts and amps of a single phase, such as \"240 V 32 A\". Without it there is no charging time. From 0.1 to 1000 kW; W works if written. For three phases enter kW: 16 A is 11 kW, 32 A is 22 kW. The time assumes this power from start to end. Above 22 kW (DC fast charging) cars slow down, most of all above about 80%, so enter the average power, not the peak.";
const CAR_MAX_POWER: &str = "Optional. The highest power in kW that the car accepts from this kind of charger, such as 11 for many cars on AC. The lower of this and charger_power is used. From 0.1 to 1000 kW.";
const CONSUMPTION: &str = "Optional. What the car uses, such as \"18 kWh/100 km\", \"3.5 mi/kWh\" or \"280 Wh/mi\", or its range on a full battery, such as \"300 miles\" or \"500 km\". Without it there is no added range. The unit must be here or in consumption_unit; \"28 kWh/100\" is an error. From 0.1 to 1000, for Wh/km and Wh/mi 2 to 5000, for MPGe 1 to 1000, for a full range 5 to 5000. A value that is unusual for a car gets a note.";
const CONSUMPTION_UNIT: &str = "Unit of consumption: mi_per_kwh, km_per_kwh, kwh_per_100mi, kwh_per_100km, wh_per_mi, wh_per_km, mpge (33.7 kWh per US gallon, always counted with charging losses), or full_range_mi and full_range_km if consumption is the range on a full battery. Not needed if consumption has its unit. A different unit written in consumption is used instead, with a note.";
const INCLUDES: &str = "true if consumption is an official figure measured at the socket, such as EPA kWh/100 mi or WLTP kWh/100 km: these already count charging losses. false (default) for the figure on the car's display, which counts only the battery. Ignored for a full range.";
const CHARGING_EFFICIENCY: &str = "Percent of the electricity paid for that reaches the battery, 50 to 100. Default 90, a common figure for AC charging, named in notes when it was assumed; a household socket is often lower, DC fast charging somewhat higher. 100 ignores losses. For losses of 10% enter 90. 0.9 is read as 90%, with a note. It changes the cost and the time.";
const SESSION_FEE: &str = "Optional. Fixed amount added once per session, such as \"$1\", \"€0.50\" or \"50p\", in the currency of price. Needs price. Parking and idle fees can be added here. \"1,500\" and \"1.500\" are errors, because they could be 1500 or 1.5. From 0 to 1000000.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("battery").required().describe(BATTERY))
        .param(Param::string("start").default("20").describe(START))
        .param(Param::string("target").default("80").describe(TARGET))
        .param(Param::string("price").describe(PRICE))
        .param(Param::string("charger_power").describe(CHARGER_POWER))
        .param(Param::string("car_max_power").describe(CAR_MAX_POWER))
        .param(Param::string("consumption").describe(CONSUMPTION))
        .param(Param::enumv("consumption_unit", core::CONSUMPTION_UNITS.map(|(name, _)| name)).describe(CONSUMPTION_UNIT))
        .param(Param::boolean("consumption_includes_losses").default(false).describe(INCLUDES))
        .param(Param::string("charging_efficiency").default("90").describe(CHARGING_EFFICIENCY))
        .param(Param::string("session_fee").describe(SESSION_FEE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct EvChargingCost;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/ev-charging-cost",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Estimate what charging an electric car costs, the range it adds and how long it takes",
    skill(
        description = "Estimate what one charging session of an electric car costs, how much range it adds and how long it takes, from the battery size, battery levels, price per kWh, charger power and consumption or full range. Only battery is required; each of cost, range and time appears when its input is given. Returns summary, energy_from_charger_kwh (what is paid for), energy_into_battery_kwh, cost (total, currency, per_100km, per_100mi, empty_to_full; all with the session fee), range (added_km, added_mi, per hour of charging), time (text, hours, power_kw) and notes: read them, they name assumed values and say how unclear input was read. It does not know current prices or car models: get those first, and tell the user what you assumed. The time is for constant power, so real DC fast charging takes longer. Cold weather is not included. For the electricity cost of a trip by distance use fuel-cost.",
        parameters = schema_json()
    ),
)]
impl EvChargingCost {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "ev-charging-cost", run) {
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
                "battery": { "type": "string", "description": BATTERY },
                "start": { "type": "string", "default": "20", "description": START },
                "target": { "type": "string", "default": "80", "description": TARGET },
                "price": { "type": "string", "description": PRICE },
                "charger_power": { "type": "string", "description": CHARGER_POWER },
                "car_max_power": { "type": "string", "description": CAR_MAX_POWER },
                "consumption": { "type": "string", "description": CONSUMPTION },
                "consumption_unit": { "type": "string", "enum": ["mi_per_kwh", "km_per_kwh", "kwh_per_100mi", "kwh_per_100km", "wh_per_mi", "wh_per_km", "mpge", "full_range_mi", "full_range_km"], "description": CONSUMPTION_UNIT },
                "consumption_includes_losses": { "type": "boolean", "default": false, "description": INCLUDES },
                "charging_efficiency": { "type": "string", "default": "90", "description": CHARGING_EFFICIENCY },
                "session_fee": { "type": "string", "description": SESSION_FEE }
            },
            "required": ["battery"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "ev-charging-cost", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// calculator.academy, EV charging cost (example 1) and time (table: 58 min and 139.5
    /// miles per hour for 50 kW DC at 93%, with 3 miles per kWh).
    #[test]
    fn response() {
        let r = call(json!({ "battery": 75, "start": 20, "target": 80, "price": 0.17, "charging_efficiency": 90 })).unwrap();
        assert_eq!(r["cost"], json!({ "total": 8.5, "currency": null, "empty_to_full": 14.17 }));
        assert_eq!((&r["energy_from_charger_kwh"], &r["energy_into_battery_kwh"]), (&json!(50.0), &json!(45.0)));
        assert!(r.get("range").is_none() && r.get("time").is_none());
        assert_eq!(r["notes"], json!([]));
        let r = call(json!({ "battery": 75, "charger_power": 50, "consumption": 3, "consumption_unit": "mi_per_kwh", "charging_efficiency": 93 })).unwrap();
        assert_eq!((&r["time"]["text"], &r["range"]["mi_per_hour_of_charging"], &r["range"]["added_mi"]), (&json!("58 min"), &json!(139.5), &json!(135.0)));
        assert!(r.get("cost").is_none());
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::BATTERY_RANGE, core::POWER_RANGE, core::CHARGING_EFFICIENCY_RANGE), ((0.1, 1000.0), (0.1, 1000.0), (50.0, 100.0)));
        assert_eq!((core::MAX_MONEY, core::MAX_CHARS, core::HIGH_PRICE), (1e6, 100, 5.0));
        assert_eq!((core::DEFAULT_START, core::DEFAULT_TARGET, core::DEFAULT_CHARGING_EFFICIENCY), (20.0, 80.0, 90.0));
        for (name, unit) in core::CONSUMPTION_UNITS {
            let expected = match name {
                "wh_per_mi" | "wh_per_km" => (2.0, 5000.0),
                "mpge" => (1.0, 1000.0),
                "full_range_mi" | "full_range_km" => (5.0, 5000.0),
                _ => (0.1, 1000.0),
            };
            assert_eq!(unit.range(), expected, "{name}");
        }
        for (field, values) in [
            ("price", vec![json!(0.17), json!("$0.17"), json!("€0.30/kWh"), json!("28p"), json!("17 ct"), json!(0), json!("$17"), json!("€1,500"), json!(1.125)]),
            ("charger_power", vec![json!(11), json!("7.4 kW"), json!("240 V 32 A"), json!("2300 W")]),
            ("consumption", vec![json!("18 kWh/100 km"), json!("3.5 mi/kWh"), json!("280 Wh/mi"), json!("300 miles"), json!("500 km")]),
            ("charging_efficiency", vec![json!(0.9), json!("90%")]),
        ] {
            for value in values {
                assert!(call(json!({ "battery": "75 kWh", field: value })).is_ok(), "{field} {value}");
            }
        }
        for (field, value) in [("price", json!(5)), ("price", json!("1,500")), ("start", json!(0.2)), ("target", json!(1)), ("consumption", json!("28 kWh/100")), ("session_fee", json!("$1"))] {
            assert!(call(json!({ "battery": "75 kWh", field: value })).is_err(), "{field} {value}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "battery is missing"),
            (json!({ "battery": [75] }), "must be a number or text"),
            (json!({ "battery": 75, "power": 11 }), "unknown field `power`"),
            (json!({ "battery": 75, "consumption": 18 }), "has no unit"),
            (json!({ "battery": 75, "start": 90 }), "target is empty, so 80% was assumed"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
