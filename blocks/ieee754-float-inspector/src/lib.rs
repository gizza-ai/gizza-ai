//! gizza-ai/ieee754-float-inspector: the sign, exponent and mantissa bits of a float32 or
//! float64, with its exact value, from a number or from the bits.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_ieee754_float_inspector_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    value: String,
    #[serde(default, deserialize_with = "text")]
    format: String,
    #[serde(default, deserialize_with = "text")]
    byte_order: String,
}

/// Agents often send 0.1 instead of "0.1". A JSON number is never a bit pattern, so
/// 12345678 gets ".0", which keeps it from being read as hex digits.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) if n.is_f64() => Ok(n.to_string()),
        Value::Number(n) => Ok(format!("{n}.0")),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text, such as \"0.1\" or \"0x3DCCCCCD\"")),
    }
}

#[derive(Serialize)]
struct Float {
    format: &'static str,
    hex: String,
    sign_bit: u8,
    exponent_bits: String,
    mantissa_bits: String,
    exponent_field: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    exponent: Option<i64>,
    mantissa_hex: String,
    r#type: &'static str,
    formula: String,
    exact_value: String,
    shortest_decimal: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    rounding: Option<String>,
    hex_float: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_below: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_above: Option<String>,
    bytes_little_endian: String,
}

#[derive(Serialize)]
struct Resp {
    result: String,
    read_as: String,
    floats: Vec<Float>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let found = core::inspect(&a.value, &a.format, &a.byte_order).map_err(SkillError::InvalidArgs)?;
    let result = found.summary();
    let floats = found.floats.into_iter().map(|f| {
        let (next_below, next_above) = f.neighbours.unzip();
        Float {
            format: f.format,
            hex: f.hex,
            sign_bit: f.sign_bit,
            exponent_bits: f.exponent_bits,
            mantissa_bits: f.mantissa_bits,
            exponent_field: f.exponent_field,
            exponent: f.exponent,
            mantissa_hex: f.mantissa_hex,
            r#type: f.class,
            formula: f.formula,
            exact_value: f.exact_value,
            shortest_decimal: f.shortest,
            rounding: f.rounding,
            hex_float: f.hex_float,
            next_below,
            next_above,
            bytes_little_endian: f.bytes_little_endian,
        }
    });
    Ok(Resp { result, read_as: found.read_as, floats: floats.collect(), notes: found.notes })
}

const VALUE: &str = "One number, or the bits of one float. Number: \"0.1\", \"-118.625\", \"1e-3\", \"0.1f\" (the f after a dot or exponent means float32), \"-0\", \"inf\", \"nan\", or a hex float such as \"0x1.8p+1\". Bits: all 8 or 16 hex digits, such as \"0x40490FDB\", bytes such as \"DB 0F 49 40\", or all 32 or 64 binary digits, with or without spaces and 0b. Always write 0x for hex: 0x40490FDB is the bits, not the integer 1078530011. Without it, digits that could be a number, such as \"40400000\" or \"1e100000\", are an error; write 40400000.0 or 0x40400000. 32 or 64 digits that are all 0 or 1 are read as bits, with a note. Shorter bit patterns are errors, never padded; 16-bit floats are not supported. Two groups of 8 hex digits are an error unless format is float64. A dot is the decimal mark: \"1,500\" is an error, because it could be 1500 or 1.5; \"0,1\" is read as 0.1, with a note. No fractions, calculations or spaces in a number. Send text rather than a JSON number, which is rounded to 64 bits before it gets here. At most 1200 characters.";
const FORMAT: &str = "float32 (single precision, C float), float64 (double precision, C double, JavaScript and Python numbers), or auto (default): for bits the format with that many bits, for a number both. Bits of the other length are an error, they are not converted, and so is a number with f and float64.";
const BYTE_ORDER: &str = "Only for bits: big (default) if the first byte has the sign, as in 0x40490FDB; little if the bytes are in the order of a PC's memory or a little-endian file, as in \"DB 0F 49 40\". Separate bytes read as big get a note with the value for little. little with a number is an error.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("value").required().describe(VALUE))
        .param(Param::enumv("format", core::FORMATS).default("auto").describe(FORMAT))
        .param(Param::enumv("byte_order", core::BYTE_ORDERS).default("big").describe(BYTE_ORDER))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct FloatInspector;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/ieee754-float-inspector",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Show the sign, exponent and mantissa bits, hex and exact value of a 32- or 64-bit float",
    skill(
        description = "Take an IEEE 754 float32 or float64 apart. Give a decimal number to see how it is stored, rounded to the nearest float with ties to even, or give the bits as hex or binary to see their value. Returns result (one line for each format), read_as (how the value was read) and floats, with for each format: hex, sign_bit, exponent_bits, mantissa_bits, exponent_field (with the bias), exponent (the power of two, without the bias; missing for infinity and NaN), mantissa_hex, type (normal, subnormal, zero, infinity, quiet NaN or signaling NaN), formula, exact_value (every decimal digit), shortest_decimal (the fewest digits that give the same bits), rounding (only for numbers: how far the stored value is from the one entered), hex_float, next_below and next_above (missing for infinity and NaN) and bytes_little_endian. notes, if there are any, say how an unclear input was read. Only 32 and 64 bits: no float16, bfloat16, 80- or 128-bit floats, and one value at a time.",
        parameters = schema_json()
    ),
)]
impl FloatInspector {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "ieee754-float-inspector", run) {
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
                "value": { "type": "string", "description": VALUE },
                "format": { "type": "string", "enum": ["auto", "float32", "float64"], "default": "auto", "description": FORMAT },
                "byte_order": { "type": "string", "enum": ["big", "little"], "default": "big", "description": BYTE_ORDER }
            },
            "required": ["value"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "ieee754-float-inspector", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limit and examples in the descriptions are the real ones. `None` is an error;
    /// otherwise the first hex and whether there is a note.
    #[test]
    fn descriptions_are_true() {
        assert!(VALUE.contains(&format!("At most {} characters", core::MAX_CHARS)));
        // Bits of the numbers: glibc strtof through Python.
        for (value, format, order, expected) in [
            ("0.1", "auto", "big", Some(("0x3DCCCCCD", false))),
            ("-118.625", "auto", "big", Some(("0xC2ED4000", false))),
            ("0.1f", "auto", "big", Some(("0x3DCCCCCD", false))),
            ("0.1f", "float64", "big", None),
            ("-0", "auto", "big", Some(("0x80000000", false))),
            ("inf", "auto", "big", Some(("0x7F800000", false))),
            ("nan", "auto", "big", Some(("0x7FC00000", true))),
            ("0x1.8p+1", "auto", "big", Some(("0x40400000", false))),
            ("0x40490FDB", "auto", "big", Some(("0x40490FDB", false))),
            ("0x40490FDB", "float64", "big", None),
            ("DB 0F 49 40", "auto", "little", Some(("0x40490FDB", false))),
            ("DB 0F 49 40", "auto", "big", Some(("0xDB0F4940", true))),
            ("0.1", "auto", "little", None),
            ("40400000", "auto", "big", None),
            ("1e100000", "auto", "big", None),
            ("40400000.0", "auto", "big", Some(("0x4C1A1D20", false))),
            ("01000000010010010000111111011011", "auto", "big", Some(("0x40490FDB", true))),
            ("0x4049", "auto", "big", None),
            ("40091EB8 51EB851F", "auto", "big", None),
            ("40091EB8 51EB851F", "float64", "big", Some(("0x40091EB851EB851F", false))),
            ("1,500", "auto", "big", None),
            ("0,1", "auto", "big", Some(("0x3DCCCCCD", true))),
            ("1/3", "auto", "big", None),
            ("1 500", "auto", "big", None),
        ] {
            let found = call(json!({ "value": value, "format": format, "byte_order": order })).ok();
            let found = found.as_ref().map(|r| (r["floats"][0]["hex"].as_str().unwrap(), r["notes"].is_array()));
            assert_eq!(found, expected, "{value} {format} {order}");
        }
    }

    #[test]
    fn response_and_other_json_types() {
        // Bits and exact value: Python, struct.pack(">f", 0.1) and decimal.Decimal. Neighbours:
        // the shortest decimals of 0x3DCCCCCC and 0x3DCCCCCE.
        let expected = json!({
            "result": "float32 0x3DCCCCCD = 0 01111011 10011001100110011001101, exact value 0.100000001490116119384765625",
            "read_as": "the number 0.1",
            "floats": [{
                "format": "float32", "hex": "0x3DCCCCCD", "sign_bit": 0, "exponent_bits": "01111011", "mantissa_bits": "10011001100110011001101",
                "exponent_field": 123, "exponent": -4, "mantissa_hex": "0x4CCCCD", "type": "normal",
                "formula": "(-1)^0 × 2^(123 - 127) × 1.60000002384185791015625",
                "exact_value": "0.100000001490116119384765625", "shortest_decimal": "0.1",
                "rounding": "the stored value is 1.49e-9 above the number entered",
                "hex_float": "0x1.99999ap-4", "next_below": "0.099999994", "next_above": "0.10000001",
                "bytes_little_endian": "CD CC CC 3D"
            }]
        });
        for value in [json!(0.1), json!("0.1")] {
            assert_eq!(call(json!({ "value": value, "format": "float32", "byte_order": null })).unwrap(), expected);
        }
        // A JSON number is a number, also with 8 digits. glibc strtof: 4B3C614E.
        assert_eq!(call(json!({ "value": 12345678 })).unwrap()["floats"][0]["hex"], json!("0x4B3C614E"));
        let nan = call(json!({ "value": "0x7F800001" })).unwrap();
        assert_eq!((&nan["floats"][0]["type"], nan["floats"][0].get("exponent")), (&json!("signaling NaN"), None));
        for (body, message) in [
            (json!({}), "value is empty"),
            (json!({ "value": [1] }), "must be text"),
            (json!({ "value": "1", "format": "float16" }), "format must be one of auto, float32, float64"),
            (json!({ "value": "1", "byte_order": "middle" }), "byte_order must be one of big, little"),
            (json!({ "value": "1", "precision": 32 }), "unknown field `precision`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
