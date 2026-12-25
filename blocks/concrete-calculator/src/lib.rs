//! gizza-ai/concrete-calculator: concrete volume and bag count. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_concrete_calculator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    shape: String,
    #[serde(deserialize_with = "text")]
    size: String,
    #[serde(deserialize_with = "number")]
    quantity: Option<f64>,
    #[serde(deserialize_with = "number")]
    waste_percent: Option<f64>,
    #[serde(deserialize_with = "text")]
    bag_size: String,
    #[serde(deserialize_with = "text")]
    bag_yield: String,
}

/// A bare number is kept, so that core can say that its unit is missing.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("shape, size, bag_size and bag_yield must be text, such as \"10 ft x 12 ft x 4 in\"")),
    }
}

/// The CLI passes `quantity=1,000` through as text and agents send "10%". What is not a
/// number becomes NaN, so that core gives its own message about the allowed range.
fn number<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::Null => None,
        Value::Number(n) => n.as_f64(),
        Value::String(s) => core::number(&s),
        _ => Some(f64::NAN),
    })
}

fn run(a: Args) -> Result<core::Concrete, SkillError> {
    core::calculate(&core::Input {
        shape: &a.shape,
        size: &a.size,
        quantity: a.quantity,
        waste_percent: a.waste_percent,
        bag_size: &a.bag_size,
        bag_yield: &a.bag_yield,
    })
    .map_err(SkillError::InvalidArgs)
}

const SHAPE: &str = "What is poured. It decides which measurements size needs: slab (length x width x thickness), footing (length x width x depth), column (rectangular: side x side x height), round_column (diameter x height; also for tubes, piers and post holes), round_slab (diameter x thickness). A wall can be entered as a footing: length x thickness x height.";
const SIZE: &str = "The measurements of one piece in the order that shape gives, with an x between them and a unit on every one: \"10 ft x 12 ft x 4 in\" for a slab, \"12 in x 4 ft\" for a round_column (the diameter first, not the radius). Units: ft or ', in or \", yd, m, cm, mm; also 5 ft 6 in, 5'6\", 10 1/2 in. A number without a unit is an error, because it could be feet, inches or meters. A slab can also be an area and a thickness: \"200 sq ft x 4 in\" (sq ft, sq yd or m2). \"1,500 ft\" is read as 1500 and \"2,5 m\" as 2.5, with a note; \"1,500 mm\", \"1.500 mm\", a range such as 4-6 in and words such as long or thick are errors. Each measurement from 1 mm to 1,000 m, an area up to 1,000,000 m2, all pieces together with waste up to 10,000,000 m3; at most 200 characters.";
const QUANTITY: &str = "How many pieces of this size, a whole number from 1 to 10000. Default 1.";
const WASTE: &str = "Extra concrete for spillage and uneven ground, as a percentage from 0 to 50. Default 10, which is included in the volume and the bags; use 0 for the exact volume. 10 means 10%; a value between 0 and 1 or between 1 and 2 is an error, because 0.1 or 1.1 could also mean 10%.";
const BAG_SIZE: &str = "Bag of ready-to-use concrete mix (not of pure cement) to count. auto (default) is 20kg if every measurement is metric, else 80lb. Yields used: 0.6 cu ft for 80lb, 0.45 for 60lb, 0.375 for 50lb, 0.3 for 40lb, 0.675 for 90lb (Quikrete concrete mix); 9 L for 20kg, 11.25 L for 25kg, 13.5 L for 30kg, 18 L for 40kg (makers state 9 to 10 L for 20 kg). The result also gives the count for the other sizes in the same unit.";
const BAG_YIELD: &str = "Optional. How much concrete one bag makes, as printed on it, if it differs from the usual yield: \"0.5 cu ft\", \"9.5 L\" or \"0.01 m3\". With a unit, from 1 L to 100 L (0.04 to 3.5 cu ft); at most 200 characters. It must fit bag_size (1000 to 3000 kg of dry mix per m3 of concrete); with bag_size auto it is used alone.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::enumv("shape", core::SHAPES).required().describe(SHAPE))
        .param(Param::string("size").required().describe(SIZE))
        .param(Param::integer("quantity").min(1.0).max(core::MAX_QUANTITY).default(1).describe(QUANTITY))
        .param(Param::number("waste_percent").min(0.0).max(core::MAX_WASTE).default(core::DEFAULT_WASTE).describe(WASTE))
        .param(Param::enumv("bag_size", core::BAG_SIZES).default("auto").describe(BAG_SIZE))
        .param(Param::string("bag_yield").describe(BAG_YIELD))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct ConcreteCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/concrete-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate how much concrete and how many bags a slab, footing or column needs",
    skill(
        description = "Calculate how much concrete a slab, footing or column needs, in cubic yards, cubic feet and cubic meters, and how many bags of concrete mix that is. Takes the shape and its size with units, the number of pieces, an extra percentage for waste (10% unless you set it) and the bag size. Returns summary, size_read_as (how the size was read), cubic_yards, cubic_feet and cubic_meters (all pieces, with the waste), net_cubic_yards, net_cubic_feet and net_cubic_meters (without it), bag_count (whole bags) with bag_size (null if only bag_yield was given) and the yield per bag, other_bag_sizes, ready_mix_order (rounded up to a quarter) with ready_mix_unit, concrete_weight_lb and concrete_weight_kg (without the waste, at 150 lb per cu ft) and notes: read them, they say how unclear input was read. For hollow shapes, steps or several sizes, add up several calls. It does not check strength, rebar or building codes.",
        parameters = schema_json()
    ),
)]
impl ConcreteCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "concrete-calculator", run) {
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
                "shape": { "type": "string", "enum": ["slab", "footing", "column", "round_column", "round_slab"], "description": SHAPE },
                "size": { "type": "string", "description": SIZE },
                "quantity": { "type": "integer", "minimum": 1, "maximum": 10000, "default": 1, "description": QUANTITY },
                "waste_percent": { "type": "number", "minimum": 0, "maximum": 50, "default": 10.0, "description": WASTE },
                "bag_size": { "type": "string", "enum": ["auto", "80lb", "60lb", "50lb", "40lb", "90lb", "20kg", "25kg", "30kg", "40kg"], "default": "auto", "description": BAG_SIZE },
                "bag_yield": { "type": "string", "description": BAG_YIELD }
            },
            "required": ["shape", "size"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "concrete-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// concretenetwork.com: a 10 x 10 ft slab, 4 in thick, with 10% extra is 1.36 cu yd or 62 bags of 80 lb.
    #[test]
    fn response() {
        let r = call(json!({ "shape": "slab", "size": "10 ft x 10 ft x 4 in" })).unwrap();
        assert!((r["cubic_yards"].as_f64().unwrap() - 1.36).abs() < 0.005);
        assert_eq!((&r["bag_count"], &r["bag_size"], &r["bag_yield_cubic_feet"], &r["ready_mix_order"]), (&json!(62), &json!("80lb"), &json!(0.6), &json!(1.5)));
        assert_eq!(r["size_read_as"], "10 ft long × 10 ft wide × 4 in thick");
        assert_eq!(r["other_bag_sizes"][0], json!({ "bag_size": "60lb", "count": 82 }));
    }

    #[test]
    fn numbers_as_text() {
        for (quantity, waste) in [(json!(8), json!(10)), (json!("8"), json!("10%")), (json!(8.0), json!(null))] {
            let r = call(json!({ "shape": "round_column", "size": "12 in x 4 ft", "quantity": quantity, "waste_percent": waste })).unwrap();
            assert_eq!((&r["quantity"], &r["waste_percent"]), (&json!(8), &json!(10.0)));
        }
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MIN_LENGTH, core::MAX_LENGTH, core::MAX_VOLUME), (200, 0.001, 1000.0, 1e7));
        for (bag, yields, field) in [("80lb", 0.6, "bag_yield_cubic_feet"), ("60lb", 0.45, "bag_yield_cubic_feet"), ("50lb", 0.375, "bag_yield_cubic_feet"), ("40lb", 0.3, "bag_yield_cubic_feet"), ("90lb", 0.675, "bag_yield_cubic_feet"), ("20kg", 9.0, "bag_yield_liters"), ("25kg", 11.25, "bag_yield_liters"), ("30kg", 13.5, "bag_yield_liters"), ("40kg", 18.0, "bag_yield_liters")] {
            assert_eq!(call(json!({ "shape": "slab", "size": "10 ft x 10 ft x 4 in", "bag_size": bag })).unwrap()[field], json!(yields), "{bag}");
        }
        for (size, bag) in [("3 m x 3 m x 100 mm", "20kg"), ("3 m x 3 m x 4 in", "80lb"), ("200 sq ft x 4 in", "80lb"), ("20 m2 x 10 cm", "20kg"), ("1,500 ft x 5'6\" x 10 1/2 in", "80lb"), ("2,5 m x 3 m x 100 mm", "20kg")] {
            assert_eq!(call(json!({ "shape": "slab", "size": size })).unwrap()["bag_size"], bag, "{size}");
        }
        for size in ["10 x 10 x 4", "1,500 mm x 2 m x 100 mm", "1.500 mm x 2 m x 100 mm", "10 ft x 10 ft x 4-6 in", "10 ft long x 10 ft wide x 4 in thick"] {
            assert!(call(json!({ "shape": "slab", "size": size })).is_err(), "{size}");
        }
        for bag_yield in ["0.5 cu ft", "9.5 L", "0.01 m3"] {
            let r = call(json!({ "shape": "slab", "size": "3 m x 3 m x 100 mm", "bag_yield": bag_yield })).unwrap();
            assert_eq!((&r["bag_size"], &r["other_bag_sizes"]), (&json!(null), &json!([])));
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "shape is missing"),
            (json!({ "shape": "slab" }), "size is missing"),
            (json!({ "shape": "slab", "size": 10 }), "\"10\" has no unit"),
            (json!({ "shape": "slab", "size": [10, 10, 4] }), "must be text"),
            (json!({ "shape": "slab", "size": "1 m x 1 m x 1 m", "quantity": "1,000" }), "from 1 to 10000"),
            (json!({ "shape": "slab", "size": "1 m x 1 m x 1 m", "quantity": 10001 }), "from 1 to 10000"),
            (json!({ "shape": "slab", "size": "1 m x 1 m x 1 m", "waste_percent": 51 }), "from 0 to 50"),
            (json!({ "shape": "slab", "size": "1 m x 1 m x 1 m", "waste_percent": true }), "from 0 to 50"),
            (json!({ "shape": "slab", "thickness": "4 in" }), "unknown field `thickness`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
