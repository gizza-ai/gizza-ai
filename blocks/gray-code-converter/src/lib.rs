//! gizza-ai/gray-code-converter: standard binary to reflected binary Gray code and back.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_gray_code_converter_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    values: String,
    mode: String,
    base: String,
    bits: Option<f64>,
}

/// Text, or one whole JSON number.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        Value::Number(n) if n.is_i64() || n.is_u64() => Ok(n.to_string()),
        _ => Err(serde::de::Error::custom("values must be text with whole numbers, such as \"5, 6, 7\" or \"0b0110\"")),
    }
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::calculate(&core::Input { values: &a.values, mode: &a.mode, base: &a.base, bits: a.bits }).map_err(SkillError::InvalidArgs)
}

const VALUES: &str = "The whole numbers or Gray codes to convert, as text: one value or a list separated by commas, semicolons or line breaks, such as \"0110\", \"5, 6, 7\" or \"0x1F\". At most 500 values of up to 64 bits (18446744073709551615), and 50000 characters. Prefixes 0b and 0x and underscores between digits (0b1010_0101) are allowed. Negative numbers, fractions and ranges such as 0-7 are errors. \"1,500\" is an error, because it can be one number or two: write 1500, or \"1, 500\" with a space. Groups of bits with spaces (1011 0110) are an error too: write 1011_0110 for one value or a comma for two. Required, except in sequence mode, which does not use it.";
const MODE: &str = "What to do; the digits do not show whether a value is already Gray code, so set this. binary_to_gray (default): the values are ordinary numbers, give their Gray code (0110 becomes 0101). gray_to_binary: the values are already Gray code, give the ordinary numbers (0101 becomes 0110). sequence: list the Gray codes of 0, 1, 2 and so on for all numbers of the width in bits. The mode sets the direction; base only says how the digits are written.";
const BASE: &str = "How the digits of the values are written, in both directions; gray_to_binary with decimal 5 means the Gray bits 101. auto: 0b and 0x prefixes decide; without a prefix, all values are hex if one has letters, decimal if one has a digit from 2 to 9, and otherwise binary, so 101 is read as binary, with a note. Unclear values such as 0110b, 1e3, or 10 next to 0x1F are errors. Set binary, decimal or hex to be sure. A prefix that does not fit the chosen base is an error.";
const BITS: &str = "Width of the results in bits, from 1 to 64; shorter values get leading zeros, and a value that does not fit is an error. If left out, binary values keep their number of digits with leading zeros, hex values have 4 bits per digit, and decimal values all get the width of the largest one. In sequence mode it is required and at most 12, which gives 4096 codes.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("values").describe(VALUES))
        .param(Param::enumv("mode", core::MODES).default("binary_to_gray").describe(MODE))
        .param(Param::enumv("base", core::BASES).default("auto").describe(BASE))
        .param(Param::integer("bits").min(1.0).max(f64::from(core::MAX_BITS)).describe(BITS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct GrayCodeConverter;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/gray-code-converter",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert numbers between binary and reflected Gray code, or list the n-bit Gray sequence",
    skill(
        description = "Convert whole numbers between standard binary and reflected binary Gray code (n XOR n/2) in either direction, for one value or a list written in binary, decimal or hex, or list the full Gray code sequence of 1 to 12 bits. Returns text (the conversions in words, the first 8 of a list), reading (how the input was read), notes and results with, for each value: input, bits (the width), binary, decimal and hex of the ordinary number, gray (the Gray code bits), and gray_decimal and gray_hex (the Gray bits read as if they were an ordinary number). These fields mean the same in both directions; decimal values are text, so no digits are lost. In sequence mode it returns bits and sequence, the Gray codes in order, where the first is the code of 0. Check reading and notes: they say which direction and base were used. Other kinds of Gray code, such as balanced ones, are not supported. For other number bases use number-base-convert, for XOR and shifts bitwise-calculator.",
        parameters = schema_json()
    ),
)]
impl GrayCodeConverter {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "gray-code-converter", run) {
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
                "values": { "type": "string", "description": VALUES },
                "mode": { "type": "string", "enum": ["binary_to_gray", "gray_to_binary", "sequence"], "default": "binary_to_gray", "description": MODE },
                "base": { "type": "string", "enum": ["auto", "binary", "decimal", "hex"], "default": "auto", "description": BASE },
                "bits": { "type": "integer", "minimum": 1, "maximum": 64, "description": BITS }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "gray-code-converter", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // Wikipedia, "Gray code": 6 is 0110 in binary and 0101 in Gray code.
        assert_eq!(
            call(json!({ "values": "0101", "mode": "gray_to_binary" })).unwrap(),
            json!({
                "text": "Gray 0101 is binary 0110 (decimal 6).",
                "mode": "gray_to_binary",
                "reading": "Input read as Gray code, in binary, because there are only the digits 0 and 1. For ordinary numbers, choose binary to Gray.",
                "results": [{
                    "input": "0101", "bits": 4, "binary": "0110", "decimal": "6", "hex": "0x6",
                    "gray": "0101", "gray_decimal": "5", "gray_hex": "0x5"
                }],
                "notes": []
            })
        );
        let sequence = call(json!({ "mode": "sequence", "bits": 2 })).unwrap();
        assert_eq!(sequence["sequence"], json!(["00", "01", "11", "10"]));
        assert_eq!(sequence["bits"], 2);
        assert!(sequence.get("results").is_none());
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(VALUES.contains(&format!("At most {} values of up to {} bits ({}), and {} characters", core::MAX_VALUES, core::MAX_BITS, u64::MAX, core::MAX_CHARS)));
        assert!(BITS.contains(&format!("at most {}, which gives {} codes", core::MAX_SEQUENCE_BITS, 1 << core::MAX_SEQUENCE_BITS)));
        let to_gray = |values: &str| call(json!({ "values": values, "mode": "binary_to_gray" }));
        for bad in ["0-7", "1,500", "1011 0110", "0110b", "1e3", "0x1F, 10", "-5", "1.5"] {
            assert!(to_gray(bad).is_err(), "{bad}");
        }
        for good in ["0110", "5, 6, 7", "0x1F", "0b1010_0101", "1, 500", "1011_0110"] {
            assert!(to_gray(good).is_ok(), "{good}");
        }
        assert_eq!(to_gray("0110").unwrap()["results"][0]["gray"], "0101");
        let five = call(json!({ "values": "5", "mode": "gray_to_binary", "base": "decimal" })).unwrap();
        assert_eq!(five["results"][0]["gray"], "101");
    }

    #[test]
    fn arguments() {
        assert_eq!(call(json!({ "values": 6, "mode": "binary_to_gray", "bits": 4.0 })).unwrap()["results"][0]["gray"], "0101");
        assert!(call(json!({ "values": -6, "mode": "binary_to_gray" })).unwrap_err().contains("negative"));
        assert!(call(json!({ "values": [5, 6], "mode": "binary_to_gray" })).unwrap_err().contains("values must be text"));
        assert_eq!(call(json!({ "values": "6" })).unwrap()["mode"], "binary_to_gray");
        assert!(call(json!({ "mode": "gray_to_binary" })).unwrap_err().contains("at least one value"));
        assert!(call(json!({ "values": "6", "mode": "binary_to_gray", "width": 4 })).unwrap_err().contains("unknown field `width`"));
    }
}
