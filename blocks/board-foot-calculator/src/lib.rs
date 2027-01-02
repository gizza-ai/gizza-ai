//! gizza-ai/board-foot-calculator: board feet, cubic metres and cost of lumber.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_board_foot_calculator_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    boards: String,
    #[serde(default, deserialize_with = "text")]
    price: String,
    #[serde(default, deserialize_with = "text")]
    waste_percent: String,
}

/// A price or a percentage can arrive as a number.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("boards is one text, such as \"10 pcs 2x4x8\" with a line break or ; between boards; price and waste_percent are one value each")),
    }
}

#[derive(Serialize)]
struct Board {
    size: String,
    thickness_in: f64,
    width_in: f64,
    length_ft: f64,
    /// null for a total in linear feet.
    quantity: Option<u32>,
    board_feet_each: f64,
    board_feet: f64,
    cubic_metres: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    cost: Option<f64>,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    board_feet: f64,
    cubic_metres: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    cost: Option<f64>,
    linear_feet: f64,
    /// null if the list has linear feet in it.
    pieces: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    with_waste: Option<Waste>,
    boards: Vec<Board>,
    steps: Vec<String>,
    notes: Vec<String>,
}

#[derive(Serialize)]
struct Waste {
    waste_percent: f64,
    board_feet: f64,
    cubic_metres: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    cost: Option<f64>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let o = core::calculate(&core::Input { boards: &a.boards, price: &a.price, waste_percent: &a.waste_percent }).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        summary: o.summary,
        board_feet: o.board_feet,
        cubic_metres: o.cubic_metres,
        cost: o.cost,
        linear_feet: o.linear_feet,
        pieces: o.pieces,
        with_waste: (o.waste_percent > 0.0).then_some(Waste {
            waste_percent: o.waste_percent,
            board_feet: o.board_feet_with_waste,
            cubic_metres: o.cubic_metres_with_waste,
            cost: o.cost_with_waste,
        }),
        boards: o
            .rows
            .into_iter()
            .map(|r| Board {
                size: r.size,
                thickness_in: r.thickness_in,
                width_in: r.width_in,
                length_ft: r.length_ft,
                quantity: r.quantity,
                board_feet_each: r.board_feet_each,
                board_feet: r.board_feet,
                cubic_metres: r.cubic_metres,
                cost: r.cost,
            })
            .collect(),
        steps: o.steps,
        notes: o.notes,
    })
}

const BOARDS: &str = "One board, or a list with a line break or ; between boards. Each is thickness x width x length: \"2x4x8\" is 2 in x 4 in x 8 ft. Units: in or \", ft or ', mm, cm, m, as in \"1x6x96 in\", \"1.5 x 3.5 in x 8 ft 6 in\" or \"19 mm x 140 mm x 2.4 m\". Without a unit, thickness (up to 12) and width (up to 24) are inches and length (up to 24) is feet; a longer length without a unit is an error, so write 96 in or 8 ft. With mm or cm, write a unit after every size. Fractions: \"3/4\", \"1 1/2\"; quarters \"4/4\" to \"24/4\" are a thickness in quarter inches (8/4 is 2 in). Quantity: \"10 pcs 1x6x8\" or \"1x6x8 x10\", with a space before the last x and none after it; \"1x6x8x10\" and \"10 1x6x8\" are errors. Linear feet, as a total without a quantity: \"100 lf of 1x6\". A 2x4 is calculated as 2 x 4 in; for softwood sizes a note gives the total with the planed size, 1.5 x 3.5 in. No headings, names, tables or commas between sizes. Write 2400 and not 2,400. Limits: thickness 1 mm to 24 in, width 1 mm to 60 in, length 1 in to 100 ft (100,000 linear ft), quantity 1 to 100,000, 500 boards, 200 characters for one board, 20,000 in all.";
const PRICE: &str = "Price of one board foot, for the cost: \"4.50\", \"$4.50\" or \"4.50 EUR\", from 0.01 to 10,000. Leave it out for no cost. A price for 1000 board feet (MBF), a piece or a linear foot is an error: $850 per MBF is 0.85. Write 1500 and not 1,500.";
const WASTE: &str = "Extra wood for waste in percent of the board feet: 10 gives 10% more, so 100 board feet become 110. 0, or 1 to 100; 0.1 is an error, because it could mean 10%. Default 0: leave it out unless the user asks for waste.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("boards").required().describe(BOARDS))
        .param(Param::string("price").describe(PRICE))
        .param(Param::number("waste_percent").min(0.0).max(core::MAX_WASTE).default(0.0).describe(WASTE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/board-foot-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate board feet of lumber from thickness, width and length, for one board or a list, with cost and cubic metres.",
    skill(
        description = "Calculate the board feet of sawn lumber from thickness, width and length, for one board or a list, with the cost at a price per board foot, the volume in cubic metres and the linear feet. Board feet = thickness (in) x width (in) x length (ft) / 12; 1 board foot = 144 cubic inches = 0.002359737 m3. Example: boards=\"10 pcs 2x4x8\" price=\"$4.50\" gives 53.33 board feet, 0.1259 m3 and $240.00. Example: boards=\"8/4 x 7 in x 96 in\" gives 9.333 board feet. Example: boards=\"100 lf of 1x6\" gives 50 board feet. Results have 4 digits, or 2 decimals from 100 up. Show the notes: they give the total with planed (actual) or nominal softwood sizes, the total if boards under 1 in are billed as 1 in, and how a size without a unit was read. Not for logs (Doyle, Scribner), hardwood grading and its rounding, plywood sheets or weight. For floors use flooring-calculator.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "board-foot-calculator", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn call(body: Value) -> Result<Value, String> {
        let args: Args = serde_json::from_value(body).map_err(|e| e.to_string())?;
        run(args).map(|r| serde_json::to_value(r).unwrap()).map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn schema() {
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(schema["additionalProperties"], json!(false));
        assert_eq!(schema["required"], json!(["boards"]));
        let p = schema["properties"].as_object().unwrap();
        assert_eq!(p.len(), 3);
        assert_eq!((&p["waste_percent"]["minimum"], &p["waste_percent"]["maximum"], &p["waste_percent"]["default"]), (&json!(0), &json!(100), &json!(0.0)));
    }

    // The examples in the descriptions; by hand: 2 × 4 × 8 ÷ 12 × 10 = 53.333, × 4.50 = 240.
    #[test]
    fn described_examples() {
        let r = call(json!({ "boards": "10 pcs 2x4x8", "price": "$4.50" })).unwrap();
        assert_eq!((&r["board_feet"], &r["cubic_metres"], &r["cost"], &r["pieces"], &r["linear_feet"]), (&json!(53.33), &json!(0.1259), &json!(240.0), &json!(10), &json!(80.0)));
        assert!(r.get("with_waste").is_none());
        assert_eq!(r["boards"][0]["size"], "2 × 4 in × 8 ft");
        let r = call(json!({ "boards": "100 lf of 1x6" })).unwrap();
        assert_eq!((&r["board_feet"], &r["pieces"], &r["boards"][0]["quantity"]), (&json!(50.0), &Value::Null, &Value::Null));
        assert!(r.get("cost").is_none());
        let r = call(json!({ "boards": "20 pcs 2x6x12; 8/4 x 7 in x 96 in", "price": 2, "waste_percent": 10 })).unwrap();
        // 249.333 × 1.1 = 274.267, × 2 = 548.53
        assert_eq!(r["with_waste"], json!({ "waste_percent": 10.0, "board_feet": 274.27, "cubic_metres": 0.6472, "cost": 548.53 }));
        for boards in ["1x6x96 in", "1.5 x 3.5 in x 8 ft 6 in", "19 mm x 140 mm x 2.4 m", "3/4 x 6 x 8", "1 1/2 x 6 x 8", "24/4 x 6 x 8", "1x6x8 x10"] {
            assert!(call(json!({ "boards": boards })).is_ok(), "{boards}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "boards is missing"),
            (json!({ "boards": ["2x4x8"] }), "boards is one text"),
            (json!({ "boards": "2x4x8", "waste": 5 }), "unknown field `waste`"),
            (json!({ "boards": "2x4x96" }), "96 in for inches"),
            (json!({ "boards": "1x6x8x10" }), "which one is the quantity"),
            (json!({ "boards": "10 1x6x8" }), "two numbers next to each other"),
            (json!({ "boards": "2x4x8", "price": "$850 per MBF" }), "0.85"),
            (json!({ "boards": "2x4x8", "price": -1 }), "below zero"),
            (json!({ "boards": "2x4x8", "waste_percent": 0.1 }), "Write 10 for 10%"),
            (json!({ "boards": "2x4x8", "waste_percent": 1e30 }), "waste_percent"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
