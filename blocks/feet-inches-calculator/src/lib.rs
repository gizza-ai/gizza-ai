//! gizza-ai/feet-inches-calculator: arithmetic with tape-measure lengths. Thin wrapper: the
//! chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_feet_inches_calculator_core as core;
use serde::{de::Error, Deserialize, Deserializer, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    a: String,
    operation: Option<String>,
    #[serde(default, deserialize_with = "text")]
    b: String,
    #[serde(default, deserialize_with = "text")]
    c: String,
    round_to: Option<String>,
}

/// Agents often send 2 instead of "2" for a plain factor.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match serde_json::Value::deserialize(d)? {
        serde_json::Value::String(text) => Ok(text),
        serde_json::Value::Number(n) => Ok(n.to_string()),
        serde_json::Value::Null => Ok(String::new()),
        _ => Err(D::Error::custom("a, b and c must be text, such as \"5' 3 1/2\\\"\", or a plain number for a factor")),
    }
}

#[derive(Serialize)]
struct Read {
    field: &'static str,
    entered: String,
    read_as: String,
}

#[derive(Serialize)]
struct Length {
    feet_inches: String,
    inches: String,
    decimal_inches: f64,
    decimal_feet: f64,
    mm: f64,
    cm: f64,
    m: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    exact_inches: Option<String>,
    rounded_to: String,
    rounding_error_in: f64,
    rounding_error_mm: f64,
}

#[derive(Serialize)]
struct Area {
    sq_ft: f64,
    sq_in: f64,
    sq_yd: f64,
    m2: f64,
}

#[derive(Serialize)]
struct Volume {
    cu_ft: f64,
    cu_yd: f64,
    cu_in: f64,
    m3: f64,
}

#[derive(Serialize)]
struct Quotient {
    value: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    whole_pieces: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    left_over: Option<String>,
}

#[derive(Serialize)]
struct Resp {
    result: String,
    calculation: String,
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    length: Option<Length>,
    #[serde(skip_serializing_if = "Option::is_none")]
    area: Option<Area>,
    #[serde(skip_serializing_if = "Option::is_none")]
    volume: Option<Volume>,
    #[serde(skip_serializing_if = "Option::is_none")]
    quotient: Option<Quotient>,
    inputs: Vec<Read>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(args: Args) -> Result<Resp, SkillError> {
    let o = core::calculate(&core::Input {
        a: &args.a,
        operation: &args.operation.as_deref().unwrap_or("add").trim().to_ascii_lowercase(),
        b: &args.b,
        c: &args.c,
        round_to: args.round_to.as_deref().unwrap_or("1/16"),
    })
    .map_err(SkillError::InvalidArgs)?;
    let mut resp = Resp {
        result: o.result,
        calculation: o.calculation,
        kind: "length",
        length: None,
        area: None,
        volume: None,
        quotient: None,
        inputs: o.inputs.into_iter().map(|i| Read { field: i.field, entered: i.entered, read_as: i.read_as }).collect(),
        notes: o.notes,
    };
    match o.answer {
        core::Answer::Length(l) => {
            resp.length = Some(Length {
                feet_inches: l.feet_inches,
                inches: l.inches,
                decimal_inches: l.decimal_inches.value,
                decimal_feet: l.decimal_feet.value,
                mm: l.mm.value,
                cm: l.cm.value,
                m: l.m.value,
                exact_inches: l.exact_inches,
                rounded_to: o.round_to,
                rounding_error_in: l.error_inches.value,
                rounding_error_mm: l.error_mm.value,
            });
        }
        core::Answer::Area(a) => {
            resp.kind = "area";
            resp.area = Some(Area { sq_ft: a.sq_ft.value, sq_in: a.sq_in.value, sq_yd: a.sq_yd.value, m2: a.m2.value });
        }
        core::Answer::Volume(v) => {
            resp.kind = "volume";
            resp.volume = Some(Volume { cu_ft: v.cu_ft.value, cu_yd: v.cu_yd.value, cu_in: v.cu_in.value, m3: v.m3.value });
        }
        core::Answer::Number(q) => {
            resp.kind = "number";
            let (whole_pieces, left_over) = q.whole.map(|(n, rest)| (n.value, rest)).unzip();
            resp.quotient = Some(Quotient { value: q.value.value, whole_pieces, left_over });
        }
    }
    Ok(resp)
}

const A: &str = "The first length, with its unit: \"5' 3 1/2\\\"\", \"5'3-1/2\\\"\", \"5 ft 3.5 in\", \"63 1/2 in\", \"5' 3½\\\"\", \"2 yd 1 ft\", \"1615 mm\", \"1.2 m\" or \"1 m 20 cm\". Units: ' or ft, \\\" or in, yd, mm, cm, m; curly marks work too. A hyphen inside is a separator, never a minus; one in front makes the whole length negative. \"5-3-1/2\" and \"5 3 1/2\" without marks are read as 5 ft 3 1/2 in, with a note. 5.5' is 5' 6\\\", not 5' 5\\\". A single number without a unit, such as \"5\" or \"63 1/2\", is an error, except as a plain factor with multiply. U+2212 (the minus sign) inside a length is an error, because it means a subtraction. One length per field, no calculation in it, largest unit first, feet and metric not mixed. At most 100 characters, numbers up to 1,000,000,000 with up to 12 decimals.";
const OPERATION: &str = "add: a + b + c. subtract: a - b - c. multiply: a × b × c, where a number without a unit is a plain factor and the number of lengths decides the kind of result: one gives a length, two an area, three a volume (no factor of an area or a volume may be negative). divide: a ÷ b, where b is a number (gives a length) or a length (gives how many times it fits, with whole pieces and the rest). convert: only a, for example to or from metric. With add and an empty b, a is only converted, with a note.";
const B: &str = "The second value. For add and subtract a length with its unit, written as in a. For multiply and divide a length, or a plain number such as \"5\", \"2.5\" or \"1/2\". \"10\" is the number ten; for ten feet write \"10 ft\". Leave empty for convert.";
const C: &str = "Optional third value for add, subtract (a length) or multiply (a length, such as the height or thickness for a volume, or a plain number, such as 2 equal walls). Not for divide or convert.";
const ROUND_TO: &str = "Feet-and-inches results are rounded to the nearest 1/2, 1/4, 1/8, 1/16, 1/32 or 1/64 inch; halfway goes away from zero. Decimal and metric values, areas and volumes come from the exact fraction, not from the rounded length.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("a").required().describe(A))
        .param(Param::enumv("operation", core::OPERATIONS).default("add").describe(OPERATION))
        .param(Param::string("b").default("").describe(B))
        .param(Param::string("c").default("").describe(C))
        .param(Param::enumv("round_to", core::ROUND_TO).default("1/16").describe(ROUND_TO))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct FeetInchesCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/feet-inches-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Add, subtract, multiply, divide and convert lengths in feet, inches and fractions, to and from metric",
    skill(
        description = "Calculate with lengths in feet, inches and fractions as read from a tape measure: add, subtract, multiply or divide by a number, length × length (an area in sq ft, sq in, sq yd, m²), three lengths (a volume in cu ft, cu yd, cu in, m³), length ÷ length (how many pieces), and convert to and from mm, cm and m. The arithmetic uses exact fractions and 1 in = 25.4 mm exactly. Returns result (such as 8' 1 1/4\"), calculation (with ≈ if result is rounded), kind (length, area, volume or number), the values in all units, and inputs, which shows how each field was read; check it. For a length, feet_inches and inches are rounded to round_to, the other values are not; exact_inches is the exact fraction, which can be used as a in the next call; rounding_error_in and rounding_error_mm are positive if the rounded length is longer than the exact one. notes says which reading was used when an input had two meanings. Decimals have 6 or more significant digits. Not for the US survey foot, board feet or material estimates.",
        parameters = schema_json()
    ),
)]
impl FeetInchesCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "feet-inches-calculator", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored = json!({
            "type": "object",
            "properties": {
                "a": { "type": "string", "description": A },
                "operation": { "type": "string", "enum": ["add", "subtract", "multiply", "divide", "convert"], "default": "add", "description": OPERATION },
                "b": { "type": "string", "default": "", "description": B },
                "c": { "type": "string", "default": "", "description": C },
                "round_to": { "type": "string", "enum": ["1/2", "1/4", "1/8", "1/16", "1/32", "1/64"], "default": "1/16", "description": ROUND_TO }
            },
            "required": ["a"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "feet-inches-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The forms and limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_NUMBER, core::MAX_DECIMALS), (100, 1_000_000_000, 12));
        for a in ["5' 3 1/2\"", "5'3-1/2\"", "5 ft 3.5 in", "63 1/2 in", "5' 3½\"", "2 yd 1 ft", "1615 mm", "1.2 m", "1 m 20 cm", "5-3-1/2", "5 3 1/2"] {
            assert!(call(json!({ "a": a })).is_ok(), "{a}");
        }
        for b in ["5", "2.5", "1/2"] {
            assert_eq!(call(json!({ "a": "5'", "operation": "multiply", "b": b })).unwrap()["kind"], "length");
        }
        assert_eq!(call(json!({ "a": "5", "operation": "multiply", "b": "3'" })).unwrap()["result"], "15' 0\"");
        assert!(call(json!({ "a": "63 1/2" })).unwrap_err().contains("without a unit"));
    }

    // 1000 ÷ 25.4 = 39.37007874…; 39.375 − 39.37007874 = 0.00492126 in = 0.125 mm
    #[test]
    fn response() {
        let r = call(json!({ "a": "1000 mm", "operation": "convert", "b": null, "c": null, "round_to": null })).unwrap();
        assert_eq!((&r["result"], &r["kind"]), (&json!("3' 3 3/8\""), &json!("length")));
        let l = &r["length"];
        assert_eq!((&l["inches"], &l["decimal_inches"], &l["decimal_feet"]), (&json!("39 3/8\""), &json!(39.3701), &json!(3.28084)));
        assert_eq!((&l["mm"], &l["cm"], &l["m"], &l["exact_inches"]), (&json!(1000.0), &json!(100.0), &json!(1.0), &json!("39 47/127\"")));
        assert_eq!((&l["rounding_error_in"], &l["rounding_error_mm"], &l["rounded_to"]), (&json!(0.00492126), &json!(0.125), &json!("1/16")));
        assert!(r.get("notes").is_none() && r.get("area").is_none());

        // 12.5 × 10.25 = 128.125
        let r = call(json!({ "a": "12' 6\"", "operation": "multiply", "b": "10' 3\"" })).unwrap();
        assert_eq!((&r["result"], &r["area"]["sq_ft"], &r["area"]["sq_in"], &r["area"]["m2"]), (&json!("128.125 sq ft"), &json!(128.125), &json!(18450.0), &json!(11.9032)));
        let r = call(json!({ "a": "10 ft", "operation": "multiply", "b": "12 ft", "c": "4 in" })).unwrap();
        assert_eq!((&r["volume"]["cu_ft"], &r["volume"]["cu_yd"]), (&json!(40.0), &json!(1.48148)));
        let r = call(json!({ "a": "12' 6\"", "operation": "divide", "b": "16\"" })).unwrap();
        assert_eq!(r["quotient"], json!({ "value": 9.375, "whole_pieces": 9.0, "left_over": "6\"" }));
        let r = call(json!({ "a": "5-3-1/2", "b": "2' 9 3/4\"" })).unwrap();
        assert_eq!((&r["result"], &r["inputs"][0]["read_as"]), (&json!("8' 1 1/4\""), &json!("5 ft 3 1/2 in")));
        assert!(r["notes"][0].as_str().unwrap().contains("read as feet"));
    }

    #[test]
    fn numbers_and_capitals_from_agents() {
        for b in [json!(2), json!("2"), json!(2.0)] {
            assert_eq!(call(json!({ "a": "5 ft", "b": b, "operation": "Multiply" })).unwrap()["result"], "10' 0\"");
        }
        assert!(call(json!({ "a": 5 })).unwrap_err().contains("without a unit"));
        assert!(call(json!({ "a": ["5 ft"] })).unwrap_err().contains("must be text"));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "missing field `a`"),
            (json!({ "a": "" }), "Field a is empty"),
            (json!({ "a": "5'", "operation": "power" }), "must be add"),
            (json!({ "a": "5'", "round_to": "1/10" }), "round_to must be"),
            (json!({ "a": "5'", "unit": "ft" }), "unknown field `unit`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
