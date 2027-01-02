//! gizza-ai/mulch-calculator: loose material for garden beds. Thin wrapper: the chat schema is
//! single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_mulch_calculator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    bed: String,
    #[serde(deserialize_with = "text")]
    depth: String,
    #[serde(deserialize_with = "text")]
    bag_size: String,
    #[serde(deserialize_with = "text")]
    price: String,
    #[serde(deserialize_with = "text")]
    density: String,
}

/// A bare number reaches core as text, which then says that the unit is missing.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every value must be a text, such as bed \"10 ft x 20 ft\" and depth \"3 in\"; put a semicolon between several beds")),
    }
}

fn run(a: Args) -> Result<core::Amount, SkillError> {
    core::calculate(&core::Input { bed: &a.bed, depth: &a.depth, bag_size: &a.bag_size, price: &a.price, density: &a.density }).map_err(SkillError::InvalidArgs)
}

const BED: &str = "One or more beds with units. Rectangle: \"10 ft x 20 ft\", \"10' x 20'\", \"12 ft 6 in x 10 ft\" or \"5 m x 2 m\". Square: \"square 10 ft\". Circle: \"circle 6 ft diameter\" or \"circle 3 ft radius\"; \"circle 6 ft\" is an error, because it could be either. Triangle: \"triangle 6 ft x 8 ft\", which is base x height at a right angle to it. Area: \"200 sq ft\", \"20 sq yd\" or \"18 m2\". Put a semicolon between several beds: \"10 ft x 20 ft; circle 6 ft diameter\". Repeat a bed that occurs more than once; a count such as \"3 beds of\" is an error. Units: ft or ', in or \", yd, m, cm, mm. Without a unit it is an error, because 10x20 could be feet or meters; in \"10 x 20 ft\" and \"10 ft x 20\" both are feet, but \"4 m x 350\" is an error because the numbers differ too much. Do not put the depth here. \"1,500 sq ft\" is read as 1500 with a note, and \"1,500 m2\" is an error. Each length from 1 cm to 500 m; all beds together at most 100,000 m2 (1,076,391 sq ft), 100 beds and 2000 characters.";
const DEPTH: &str = "The depth of the layer, the same for all beds, with its unit: \"3 in\", \"2 1/2 in\", \"7.5 cm\", \"75 mm\" or \"0.25 ft\". Without a unit it is an error. 3' is 3 feet and 3\" is 3 inches. One value, not a range such as 2-3 in. For mulch, extension services name 2 to 4 inches (5 to 10 cm); that is advice, not a standard. From 1 mm to 2 m (6.56 ft); at most 100 characters.";
const BAG: &str = "The volume of one bag from its label, in cubic feet or liters: \"2 cu ft\", \"1.5 cu ft\", \"50 L\". Cubic yards and m3 work for big bags. Default 2 cu ft, also for metric beds. Without a unit it is an error, and so are a weight (\"40 lb\") and quarts or gallons. From 1 L to 3 m3; at most 100 characters.";
const PRICE: &str = "The price and what it is for, if you want the cost: \"$4.50 per bag\", \"35 per cu yd\", \"2 per cu ft\", \"60 per m3\" or \"0.10 per liter\". Without \"per ...\" it is an error. \"per yard\" is read as per cubic yard, with a note. A price per bag is for full bags; a price per volume is for the exact volume, not rounded up to what a supplier delivers. A price per ton is an error. A currency ($, €, £, ¥, ₹, USD, EUR, GBP, CAD, AUD, NZD, CHF, INR) is only repeated in the result. One price, from 0.001 to 100000; at most 100 characters.";
const DENSITY: &str = "How heavy the material is, if you want the weight: \"50 lb/cu ft\", \"1600 kg/m3\", \"1.6 t/m3\", \"1.4 tons per cu yd\" or \"40 lb per bag\" (with bag_size). Take it from the supplier, because it depends on the material and on how wet it is; there is no default, and without it the result has no weight. With cubic yards or cubic feet a ton is the US ton of 2,000 lb, with a note; with m3 write t for 1000 kg. From 10 to 5000 kg/m3 (0.62 to 312 lb/cu ft); at most 100 characters.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("bed").required().describe(BED))
        .param(Param::string("depth").required().describe(DEPTH))
        .param(Param::string("bag_size").default(core::DEFAULT_BAG).describe(BAG))
        .param(Param::string("price").describe(PRICE))
        .param(Param::string("density").describe(DENSITY))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct MulchCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/mulch-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate how much mulch, soil, compost or gravel garden beds need, in cubic yards, cubic meters, liters and bags",
    skill(
        description = "Calculate how much loose material (mulch, topsoil, compost, gravel) one or more garden beds need, from their size and the depth of the layer. Beds are rectangles, squares, circles, triangles or known areas, each with units. Only bed and depth are required. Returns summary, beds_read_as, depth_read_as, area_sq_ft, area_sq_m, cubic_yards, cubic_feet, cubic_meters, liters, bags (rounded up) of bag_size (2 cu ft unless you set it), one_cubic_yard_covers_sq_ft and one_cubic_meter_covers_sq_m at this depth, cost with currency and cost_is_for if you give a price, weight_lb and weight_kg if you give a density, and notes: read them, they say how unclear input was read. Nothing is added for settling or spilling. For concrete use concrete-calculator.",
        parameters = schema_json()
    ),
)]
impl MulchCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "mulch-calculator", run) {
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
                "bed": { "type": "string", "description": BED },
                "depth": { "type": "string", "description": DEPTH },
                "bag_size": { "type": "string", "default": "2 cu ft", "description": BAG },
                "price": { "type": "string", "description": PRICE },
                "density": { "type": "string", "description": DENSITY }
            },
            "required": ["bed", "depth"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "mulch-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// By hand: 200 sq ft x 0.25 ft = 50 cu ft = 25 bags, x 4.50 = 112.50; 50 x 40 lb = 2000 lb.
    #[test]
    fn response() {
        let r = call(json!({ "bed": "10 ft x 20 ft", "depth": "3 in", "price": "$4.50 per bag", "density": "40 lb/cu ft" })).unwrap();
        assert_eq!((&r["cubic_feet"], &r["bags"], &r["bag_size"], &r["cost"], &r["currency"], &r["weight_lb"]), (&json!(50.0), &json!(25), &json!("2 cu ft"), &json!(112.5), &json!("$"), &json!(2000.0)));
        let r = call(json!({ "bed": "5 m x 2 m", "depth": "7.5 cm", "bag_size": "50 L", "price": null })).unwrap();
        assert_eq!((&r["liters"], &r["bags"], r.get("cost"), r.get("weight_kg")), (&json!(750.0), &json!(15), None, None));
    }

    /// What the descriptions promise: every example in quotes works, unless it is called an error.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_BED_CHARS, core::MAX_BEDS, core::MAX_AREA), (100, 2000, 100, 100_000));
        for bed in ["10 ft x 20 ft", "10' x 20'", "12 ft 6 in x 10 ft", "5 m x 2 m", "square 10 ft", "circle 6 ft diameter", "circle 3 ft radius", "triangle 6 ft x 8 ft", "200 sq ft", "20 sq yd", "18 m2", "10 ft x 20 ft; circle 6 ft diameter", "10 x 20 ft", "1,500 sq ft"] {
            for depth in ["3 in", "2 1/2 in", "7.5 cm", "75 mm", "0.25 ft", "3'", "3\""] {
                assert!(call(json!({ "bed": bed, "depth": depth })).is_ok(), "{bed} {depth}");
            }
        }
        for bag in ["2 cu ft", "1.5 cu ft", "50 L", "1 cu yd", "1 m3"] {
            for price in ["$4.50 per bag", "35 per cu yd", "2 per cu ft", "60 per m3", "0.10 per liter", "35 per yard"] {
                assert!(call(json!({ "bed": "18 m2", "depth": "3 in", "bag_size": bag, "price": price })).is_ok(), "{bag} {price}");
            }
        }
        for density in ["50 lb/cu ft", "1600 kg/m3", "1.6 t/m3", "1.4 tons per cu yd", "40 lb per bag"] {
            assert!(call(json!({ "bed": "18 m2", "depth": "3 in", "density": density })).is_ok(), "{density}");
        }
        for currency in ["$", "€", "£", "¥", "₹", "USD", "EUR", "GBP", "CAD", "AUD", "NZD", "CHF", "INR"] {
            assert_eq!(call(json!({ "bed": "18 m2", "depth": "3 in", "price": format!("{currency} 5 per bag") })).unwrap()["currency"], currency);
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "bed is missing"),
            (json!({ "bed": "200 sq ft" }), "depth is missing"),
            (json!({ "bed": 200, "depth": "3 in" }), "\"200\" has no unit"),
            (json!({ "bed": "200 sq ft", "depth": 3 }), "could be inches or centimeters"),
            (json!({ "bed": [10, 20], "depth": "3 in" }), "must be a text"),
            (json!({ "bed": "circle 6 ft", "depth": "3 in" }), "the diameter or the radius"),
            (json!({ "bed": "3 beds of 4 ft x 8 ft", "depth": "3 in" }), "counts beds"),
            (json!({ "bed": "200 sq ft", "depth": "3 in", "bag_size": 2 }), "cubic feet or liters"),
            (json!({ "bed": "200 sq ft", "depth": "3 in", "bag_size": "40 lb" }), "is a weight"),
            (json!({ "bed": "200 sq ft", "depth": "3 in", "price": 4.5 }), "what it is for"),
            (json!({ "bed": "200 sq ft", "depth": "3 in", "price": "$30 per ton" }), "price by weight"),
            (json!({ "area": "200 sq ft", "depth": "3 in" }), "unknown field `area`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
