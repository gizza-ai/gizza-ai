//! gizza-ai/flooring-calculator: tiles, planks and boxes for a floor. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_flooring_calculator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    room: String,
    #[serde(deserialize_with = "text")]
    minus: String,
    #[serde(deserialize_with = "text")]
    tile_size: String,
    #[serde(deserialize_with = "text")]
    waste_percent: String,
    #[serde(deserialize_with = "text")]
    pieces_per_box: String,
    #[serde(deserialize_with = "text")]
    box_coverage: String,
    #[serde(deserialize_with = "text")]
    price: String,
}

/// A bare number reaches core as text, which then says what is missing, such as the unit.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        // 8.0 pieces are 8 pieces.
        Value::Number(n) => Ok(n.as_f64().map_or_else(|| n.to_string(), |v| v.to_string())),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every value must be a text or a number, such as room \"12 ft x 15 ft\"; put a semicolon between several rectangles")),
    }
}

fn run(a: Args) -> Result<core::Estimate, SkillError> {
    core::calculate(&core::Input {
        room: &a.room,
        minus: &a.minus,
        tile_size: &a.tile_size,
        waste_percent: &a.waste_percent,
        pieces_per_box: &a.pieces_per_box,
        box_coverage: &a.box_coverage,
        price: &a.price,
    })
    .map_err(SkillError::InvalidArgs)
}

const ROOM: &str = "The floor as length x width with units: \"12 ft x 15 ft\", \"12' 6\\\" x 10'\", \"4 m x 3.5 m\", or an area you already know: \"180 sq ft\", \"14 m2\". For an L-shape or several rooms, put a semicolon between the rectangles: \"12 ft x 15 ft; 4 ft x 6 ft\". Units: ft or ', in or \", yd, m, cm, mm; areas in sq ft, sq yd or m2. Without a unit it is an error, because 12 x 15 could be feet or meters; in \"12 x 15 ft\" and \"12 ft x 15\" both are feet, but \"4 m x 350\" is an error because the numbers differ too much. Do not give a height or a count in front. 12 feet 6 inches is 12' 6\" or 12.5 ft, not 12.6 ft. \"1,500 sq ft\" is read as 1500 and \"3,5 m\" as 3.5, with a note; \"1,500 m2\" and \"1.500 m2\" are errors. Each side from 10 cm to 500 m, at most 100,000 m2 (1,076,391 sq ft) in total, 100 entries and 2000 characters.";
const MINUS: &str = "Parts inside the room that get no flooring, such as a kitchen island or a fireplace, in the same forms as room: \"3 ft x 6 ft; 12 sq ft\". For an L-shape you can also give the full rectangle as room and the missing corner here. Each side from 1 cm. Together they must be smaller than the room. Default: none.";
const TILE: &str = "Width x length of one tile or plank, with units: \"12 x 24 in\", \"60 x 60 cm\", \"7 1/4 in x 48 in\", \"192 x 1285 mm\". Needed for the number of pieces. Without a unit it is an error, because sizes are in inches in the US and in cm or mm elsewhere. Leave out the thickness. Use the exact size from the box: the size in the name of a tile is often rounded. One size only. Each side from 1 cm to 5 m, the shorter one at most 2 m; at most 200 characters. Joints are not counted.";
const WASTE: &str = "Extra for cuts, broken pieces and mistakes, in percent from 0 to 50. Default 10. This is a trade habit, not a standard: sellers name about 10% for a straight lay and 15 to 20% for diagonal or herringbone. 10 means 10%; a value between 0 and 1 or between 1 and 2 is an error, because 0.1 or 1.1 could also mean 10%.";
const PIECES: &str = "How many tiles or planks are in one box, a whole number from 1 to 10000. Needs tile_size or box_coverage. Give this or box_coverage to get the number of boxes. If tile_size, pieces_per_box and box_coverage are all given and differ by more than 1%, it is an error.";
const COVERAGE: &str = "The area that one box covers, from its label, with a unit: \"22.5 sq ft\" or \"1.44 m2\". Enough for the number of boxes without tile_size. Without a unit it is an error. \"1,44 m2\" and \"1,858 m2\" are read as 1.44 and 1.858, with a note. With tile_size, the pieces per box are worked out from it if that gives a whole number up to 40. From 0.01 to 50 m2 (0.11 to 538 sq ft); at most 200 characters.";
const PRICE: &str = "The price and what it is for: \"45 per box\", \"2.10 per piece\", \"$3.49 per sq ft\" or \"30/m2\" (also per sq yd). Without \"per ...\" it is an error. If the number of boxes is known, the cost is for full boxes, also with a price per piece or per area. A price per box needs the number of boxes, and a price per piece needs tile_size or the pieces per box. A currency ($, €, £, ¥, ₹, USD, EUR, GBP, CAD, AUD, NZD, CHF, INR) is only repeated in the result. \"3,49\" is read as 3.49 with a note; \"1,500\" and \"3.495\" are errors (write 1500 and 3.4950). Above 0 and at most 10000; at most 200 characters.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("room").required().describe(ROOM))
        .param(Param::string("minus").describe(MINUS))
        .param(Param::string("tile_size").describe(TILE))
        .param(Param::number("waste_percent").min(0.0).max(core::MAX_WASTE as f64).default(core::DEFAULT_WASTE as f64).describe(WASTE))
        .param(Param::integer("pieces_per_box").min(1.0).max(core::MAX_PIECES as f64).describe(PIECES))
        .param(Param::string("box_coverage").describe(COVERAGE))
        .param(Param::string("price").describe(PRICE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct FlooringCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/flooring-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the floor area, tiles or planks, boxes and cost for a room, with a waste allowance",
    skill(
        description = "Calculate how much flooring (tiles, laminate, vinyl, wood planks) a room needs: the floor area, the area with waste, the number of pieces and full boxes, and the cost. Takes one or more rectangles or an area with units, parts to leave out, the waste in percent (10 unless you set it), the size of a tile or plank, the pieces per box or the area on the label of a box, and a price. Only room is required; pieces need tile_size (or pieces_per_box with box_coverage), and boxes need box_coverage, or tile_size with pieces_per_box. Returns summary, how room, minus and tile_size were read, net_area and area_with_waste in sq ft and m2, pieces, pieces_without_waste, pieces_per_box, box_coverage (the smaller one if the label and the pieces differ a little), boxes, boxes_cover, cost with currency and cost_is_for, and notes: read them, they say how unclear input was read. Fields that cannot be worked out are left out. Numbers are rounded up once, at the end. Pieces are counted by area (area with waste / area of a piece), not from a drawing. It does not count joints, grout, adhesive, underlay or trim.",
        parameters = schema_json()
    ),
)]
impl FlooringCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "flooring-calculator", run) {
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
                "room": { "type": "string", "description": ROOM },
                "minus": { "type": "string", "description": MINUS },
                "tile_size": { "type": "string", "description": TILE },
                "waste_percent": { "type": "number", "minimum": 0, "maximum": 50, "default": 10.0, "description": WASTE },
                "pieces_per_box": { "type": "integer", "minimum": 1, "maximum": 10000, "description": PIECES },
                "box_coverage": { "type": "string", "description": COVERAGE },
                "price": { "type": "string", "description": PRICE }
            },
            "required": ["room"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "flooring-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// By hand: 180 sq ft, 198 with 10%, 99 tiles of 2 sq ft, 13 boxes of 8, 13 x 45 = 585.
    #[test]
    fn response() {
        for (waste, pieces) in [(json!(10), json!(8)), (json!("10%"), json!("8")), (json!(10.0), json!(8.0)), (json!(null), json!("8 tiles"))] {
            let r = call(json!({ "room": "12 ft x 15 ft", "tile_size": "12 x 24 in", "waste_percent": waste, "pieces_per_box": pieces, "price": "$45 per box" })).unwrap();
            assert_eq!((&r["net_area_sq_ft"], &r["area_with_waste_sq_ft"], &r["pieces"], &r["boxes"], &r["cost"], &r["currency"]), (&json!(180.0), &json!(198.0), &json!(99), &json!(13), &json!(585.0), &json!("$")));
        }
        let r = call(json!({ "room": "14 m2" })).unwrap();
        assert_eq!((&r["net_area_sq_m"], r.get("boxes"), r.get("cost")), (&json!(14.0), None, None));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_LIST_CHARS, core::MAX_ENTRIES, core::MAX_AREA, core::MAX_WASTE, core::MAX_PIECES, core::MAX_PRICE), (200, 2000, 100, 100_000, 50, 10_000, 10_000));
        for room in ["12 ft x 15 ft", "12' 6\" x 10'", "4 m x 3.5 m", "180 sq ft", "14 m2", "12 ft x 15 ft; 4 ft x 6 ft", "12 x 15 ft", "12 ft x 15", "1,500 sq ft", "3,5 m x 4 m"] {
            for tile in ["12 x 24 in", "60 x 60 cm", "7 1/4 in x 48 in", "192 x 1285 mm"] {
                for price in ["2.10 per piece", "$3.49 per sq ft", "30/m2", "3,49 per sq yd", "45 per box"] {
                    assert!(call(json!({ "room": room, "tile_size": tile, "price": price, "pieces_per_box": 8 })).is_ok(), "{room} {tile} {price}");
                }
            }
        }
        for price in ["$", "€", "£", "¥", "₹", "USD", "EUR", "GBP", "CAD", "AUD", "NZD", "CHF", "INR"] {
            let r = call(json!({ "room": "14 m2", "box_coverage": "1.44 m2", "minus": "3 ft x 6 ft; 12 sq ft", "price": format!("{price} 5 per box") })).unwrap();
            assert_eq!(r["currency"], price);
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "room is missing"),
            (json!({ "room": 180 }), "\"180\" has no unit"),
            (json!({ "room": [12, 15] }), "must be a text or a number"),
            (json!({ "room": "180 sq ft", "waste_percent": 51 }), "from 0 to 50"),
            (json!({ "room": "180 sq ft", "waste_percent": 0.1 }), "could be 0.1% or 10%"),
            (json!({ "room": "180 sq ft", "tile_size": "12x24" }), "has no unit"),
            (json!({ "room": "180 sq ft", "box_coverage": 22.5 }), "has no unit"),
            (json!({ "room": "180 sq ft", "pieces_per_box": 8 }), "Add tile_size"),
            (json!({ "room": "180 sq ft", "price": 3.49 }), "does not say what it is for"),
            (json!({ "area": "180 sq ft" }), "unknown field `area`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
