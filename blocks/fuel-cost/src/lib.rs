//! gizza-ai/fuel-cost: fuel or electricity for a trip and what it costs. Thin wrapper: the
//! chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_fuel_cost_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    distance: String,
    #[serde(deserialize_with = "text")]
    distance_unit: String,
    #[serde(deserialize_with = "text")]
    efficiency: String,
    #[serde(deserialize_with = "text")]
    efficiency_unit: String,
    #[serde(deserialize_with = "text")]
    price: String,
    #[serde(deserialize_with = "text")]
    price_unit: String,
    round_trip: Option<bool>,
    #[serde(deserialize_with = "text")]
    trips: String,
    #[serde(deserialize_with = "text")]
    people: String,
}

/// Agents often send 300 instead of "300".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter except round_trip must be a number or text, such as 300 or \"300 miles\"")),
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
        distance: &a.distance,
        distance_unit: &a.distance_unit,
        efficiency: &a.efficiency,
        efficiency_unit: &a.efficiency_unit,
        price: &a.price,
        price_unit: &a.price_unit,
        round_trip: a.round_trip.unwrap_or(false),
        trips: &a.trips,
        people: &a.people,
    })
    .map_err(SkillError::InvalidArgs)
}

const DISTANCE: &str = "Distance of one trip, one way, such as \"300 miles\" or \"480 km\". The unit must be here or in distance_unit; without one it is an error. Set round_trip instead of doubling it. From 0.001 to 1000000. In all numbers: \"1,234.5\" and \"1.234,5\" work; \"12,5\" is read as 12.5 and \"1,500\" as 1500, with a note; the text \"1.500\" is an error, because it could be 1500 or 1.5 (a JSON number 1.125 is fine). No sums, ranges or exponents. At most 100 characters per field.";
const DISTANCE_UNIT: &str = "Unit of distance: mi (miles) or km. Not needed if distance has its unit. A different unit written in distance is used instead, with a note.";
const EFFICIENCY: &str = "How far the car goes on its fuel, or how much it uses, such as \"30 mpg (US)\", \"7.5 L/100 km\", \"15 km/L\" or, for an electric car, \"18 kWh/100 km\". The unit must be here or in efficiency_unit. \"30 mpg\" alone is an error, because US and UK gallons differ by 20%: use the one of the user's country. One number, not city/highway \"25/32\". From 0.1 to 1000, or 1 to 5000 for Wh/km and Wh/mi. \"7,5\" and \"7,125\" are read with a decimal comma, with a note, except that \"1,500\" Wh is 1500. A value that is unusual for a car gets a note.";
const EFFICIENCY_UNIT: &str = "Unit of efficiency: mpg_us or mpg_uk (miles per US or UK gallon), l_per_100km, km_per_l, gal_us_per_100mi; for electric cars kwh_per_100km, kwh_per_100mi, wh_per_km, wh_per_mi, km_per_kwh, mi_per_kwh or mpge (33.7 kWh per US gallon). Not needed if efficiency has its unit. A different unit written in efficiency is used instead, with a note.";
const PRICE: &str = "Optional. Price of one litre, gallon or kWh, such as \"3.50\", \"$3.599/US gal\", \"€1.65/L\" or \"28p/kWh\". Without it only the fuel is calculated. The unit must be here or in price_unit. A currency sign or ISO code is optional and nothing is converted between currencies. Pence and cents work with p or ct: \"145.9p\" is £1.459, with a note. Without a currency, 50 or more per litre or gallon, or 5 or more per kWh, is an error, because it could be pence, cents or a currency such as yen. \"1,599\" is 1.599 for euros and 1599 for JPY, with a note; without a currency or with $ it is an error, and so is \"25.000\". From 0 to 1000000; a cost above 10^12 is an error.";
const PRICE_UNIT: &str = "What price is for: us_gallon, uk_gallon, litre or kwh. Needed with price unless the unit is written there. It may differ from the efficiency: mpg_uk with litre is fine. Electric efficiencies need kwh, the others a litre or gallon. In \"$3.50/gal\" the gallon is the one of price_unit or efficiency_unit. A different unit written in price is used instead, with a note.";
const ROUND_TRIP: &str = "true if the car also drives back: the distance is doubled. Default false.";
const TRIPS: &str = "How many times the trip is made, such as 22 for the workdays of a month. With round_trip each one is there and back. 1 to 1000, default 1.";
const PEOPLE: &str = "Number of people who share the cost equally, including the driver if they pay too. 1 to 100, default 1.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("distance").required().describe(DISTANCE))
        .param(Param::enumv("distance_unit", core::DISTANCE_UNITS.map(|(name, _)| name)).describe(DISTANCE_UNIT))
        .param(Param::string("efficiency").required().describe(EFFICIENCY))
        .param(Param::enumv("efficiency_unit", core::EFFICIENCY_UNITS.map(|(name, _)| name)).describe(EFFICIENCY_UNIT))
        .param(Param::string("price").describe(PRICE))
        .param(Param::enumv("price_unit", core::PRICE_UNITS.map(|(name, _)| name)).describe(PRICE_UNIT))
        .param(Param::boolean("round_trip").default(false).describe(ROUND_TRIP))
        .param(Param::integer("trips").default(1).min(1.0).max(f64::from(core::MAX_TRIPS)).describe(TRIPS))
        .param(Param::integer("people").default(1).min(1.0).max(f64::from(core::MAX_PEOPLE)).describe(PEOPLE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct FuelCost;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/fuel-cost",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Estimate the fuel or electricity a trip takes and what it costs",
    skill(
        description = "Estimate the fuel (or electricity for an electric car) a road trip takes and what it costs, from distance, vehicle efficiency and fuel price, in any mix of miles, km, US and UK gallons, litres and kWh. Can double for the way back, repeat for a commute and split between people. Returns summary, cost (total, currency, per_km, per_mi, and per_trip and per_person if asked), fuel (litres, us_gallons, uk_gallons) or electricity_kwh, total distance, the efficiency in other units, and notes: read them, they say how unclear input was read. It does not know current fuel prices, distances between places or the efficiency of car models: get those first, and tell the user which values you assumed. Tolls, parking, wear, charging losses and plug-in hybrids are not included. Totals are for all trips there and back.",
        parameters = schema_json()
    ),
)]
impl FuelCost {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "fuel-cost", run) {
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
                "distance": { "type": "string", "description": DISTANCE },
                "distance_unit": { "type": "string", "enum": ["mi", "km"], "description": DISTANCE_UNIT },
                "efficiency": { "type": "string", "description": EFFICIENCY },
                "efficiency_unit": { "type": "string", "enum": ["mpg_us", "mpg_uk", "l_per_100km", "km_per_l", "gal_us_per_100mi", "kwh_per_100km", "kwh_per_100mi", "wh_per_km", "wh_per_mi", "km_per_kwh", "mi_per_kwh", "mpge"], "description": EFFICIENCY_UNIT },
                "price": { "type": "string", "description": PRICE },
                "price_unit": { "type": "string", "enum": ["us_gallon", "uk_gallon", "litre", "kwh"], "description": PRICE_UNIT },
                "round_trip": { "type": "boolean", "default": false, "description": ROUND_TRIP },
                "trips": { "type": "integer", "minimum": 1, "maximum": 1000, "default": 1, "description": TRIPS },
                "people": { "type": "integer", "minimum": 1, "maximum": 100, "default": 1, "description": PEOPLE }
            },
            "required": ["distance", "efficiency"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "fuel-cost", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// omnicalculator.com/everyday-life/gas: 295 km at 8 L/100 km and 1.6 €/L is 23.6 L and
    /// €37.76, €9.44 for each of 4 people.
    #[test]
    fn response() {
        let r = call(json!({ "distance": 295, "distance_unit": "km", "efficiency": 8, "efficiency_unit": "l_per_100km", "price": 1.6, "price_unit": "litre", "people": 4 })).unwrap();
        assert_eq!(r["cost"], json!({ "total": 37.76, "currency": null, "per_person": 9.44, "per_km": 0.128, "per_mi": 0.205996032 }));
        assert_eq!(r["fuel"]["litres"], json!(23.6));
        assert!(r.get("electricity_kwh").is_none());
        let r = call(json!({ "distance": "200 km", "efficiency": "18 kWh/100 km" })).unwrap();
        assert_eq!(r["electricity_kwh"], json!(36.0));
        assert!(r.get("cost").is_none() && r.get("fuel").is_none());
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MIN_DISTANCE, core::MAX_DISTANCE, core::MAX_PRICE, core::MAX_COST, core::MAX_CHARS), (0.001, 1e6, 1e6, 1e12, 100));
        assert_eq!((core::EFFICIENCY_RANGE, core::WH_RANGE), ((0.1, 1000.0), (1.0, 5000.0)));
        let cost = |price: Value| call(json!({ "distance": "100 km", "efficiency": "10 L/100 km", "price": price, "price_unit": "litre" })).map(|r| r["cost"]["total"].as_f64().unwrap());
        for (price, total) in [(json!("€1.65/L"), 16.5), (json!("145.9p"), 14.59), (json!("€1,599"), 15.99), (json!("¥1599"), 15990.0), (json!("JPY 1,599"), 15990.0), (json!(1.125), 11.25), (json!(49.9), 499.0)] {
            assert_eq!(cost(price.clone()).unwrap(), total, "{price}");
        }
        for price in ["1,599", "$1,599", "25.000", "50"] {
            assert!(cost(json!(price)).is_err(), "{price}");
        }
        let used = |distance: &str, efficiency: &str| call(json!({ "distance": distance, "efficiency": efficiency }));
        for efficiency in ["30 mpg (US)", "7.5 L/100 km", "15 km/L", "18 kWh/100 km", "7,125 L/100 km", "1,500 Wh/mi"] {
            for distance in ["300 miles", "480 km", "1,234.5 km", "1.234,5 km", "12,5 km", "1,500 km"] {
                assert!(used(distance, efficiency).is_ok(), "{distance} {efficiency}");
            }
        }
        for (distance, efficiency) in [("1.500 km", "8 L/100 km"), ("5 km", "30 mpg"), ("5 km", "25/32 mpg (US)"), ("5", "8 L/100 km"), ("1e3 km", "8 L/100 km")] {
            assert!(used(distance, efficiency).is_err(), "{distance} {efficiency}");
        }
        let two = call(json!({ "distance": "10 km", "efficiency": "10 L/100 km", "round_trip": true, "trips": 22 })).unwrap();
        assert_eq!(two["total_distance_km"], json!(440.0));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "distance is missing"),
            (json!({ "distance": 300, "efficiency": 30 }), "miles or kilometres"),
            (json!({ "distance": 300, "distance_unit": "mi" }), "efficiency is missing"),
            (json!({ "distance": 300, "distance_unit": "miles" }), "Use one of: mi, km"),
            (json!({ "distance": [1] }), "must be a number or text"),
            (json!({ "distance": "300 mi", "efficiency": "30 mpg (US)", "passengers": 2 }), "unknown field `passengers`"),
            (json!({ "distance": "300 mi", "efficiency": "30 mpg (US)", "trips": 1001 }), "from 1 to 1000"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
