//! gizza-ai/number-base-convert: numbers between bases 2 to 36. Thin wrapper: the chat schema is
//! single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_number_base_convert_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    number: String,
    #[serde(deserialize_with = "text")]
    from_base: String,
    #[serde(deserialize_with = "text")]
    to_base: String,
    fraction_digits: Option<f64>,
    #[serde(deserialize_with = "text")]
    twos_complement: String,
    bits: Option<f64>,
    group_digits: Option<bool>,
    steps: Option<bool>,
}

/// Text, or a JSON number if it certainly arrived with all its digits.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        Value::Number(n) if n.is_i64() || n.is_u64() => Ok(n.to_string()),
        Value::Number(n) => {
            // A 64-bit float keeps 15 significant digits; more may have been lost on the way.
            let s = n.as_f64().unwrap_or(f64::NAN).to_string();
            let digits = s.trim_start_matches(['-', '0', '.']).chars().filter(char::is_ascii_digit).count();
            if digits <= 15 {
                Ok(s)
            } else {
                Err(serde::de::Error::custom("this number has too many digits for a JSON number, so some may be lost; send it as text in quotes"))
            }
        }
        _ => Err(serde::de::Error::custom("number, from_base, to_base and twos_complement must be text, such as \"255\"")),
    }
}

fn run(a: Args) -> Result<core::Conversion, SkillError> {
    core::convert(&core::Input {
        number: &a.number,
        from_base: &a.from_base,
        to_base: &a.to_base,
        fraction_digits: a.fraction_digits,
        twos_complement: &a.twos_complement,
        bits: a.bits,
        group_digits: a.group_digits.unwrap_or(false),
        steps: a.steps.unwrap_or(false),
    })
    .map_err(SkillError::InvalidArgs)
}

const NUMBER: &str = "One number as text, such as \"255\", \"-FF.8\" or \"0b1010\", of any size. Letters are digits from 10 (A) to 35 (Z), in upper or lower case. A minus sign goes in front. 0x (hexadecimal), 0b (binary) and 0o (octal) are read as prefixes if they agree with from_base. Use a point before a fraction. Digits that repeat forever go in parentheses: \"0.(3)\" is 1/3. Single spaces or _ may separate groups of digits; with spaces, groups of unequal length, and decimal groups other than three digits, are an error. \"1,234,567\" is accepted, but \"1,500\" is an error, because it could be 1500 or 1.5. Scientific notation (1e5), calculations and lists are errors. At most 10,000 characters.";
const FROM: &str = "Base the number is written in: 2 to 36, or auto (default). auto reads a prefix 0x, 0b or 0o and everything else as decimal, so \"1010\" is one thousand and ten, and \"FF\" is an error. Set it if you know the base.";
const TO: &str = "Base to convert to: 2 to 36, or common (default) for binary, octal, decimal and hexadecimal together.";
const FRACTION: &str = "Most digits to give after the point, 0 to 1000 (default 32). Longer fractions are cut off, not rounded; then exact is false and a note says so. Whole numbers are always complete.";
const TWOS: &str = "Two's complement for negative whole numbers, only with bits. off (default): a minus sign, -5 is -101. encode: number to bit pattern, -5 in 8 bits is 11111011; the number must fit the signed range, -128 to 127 for 8 bits. decode: the number is a bit pattern and the result is the signed number, 11111011 in 8 bits is -5.";
const BITS: &str = "Width for two's complement, 2 to 1024, such as 8, 16, 32 or 64. Required for encode and decode, an error with off. A shorter pattern to decode is filled with zeros in front.";
const GROUP: &str = "Put spaces between groups of digits in the whole part of the results: three digits for decimal and octal, four for other bases (default false).";
const STEPS: &str = "Include the written method: place values, repeated division and multiplication (default false). Only for numbers of at most 40 digits with a whole part below 2^64; at most 16 lines for a fraction.";

/// `first`, then the bases 2 to 36.
fn bases(first: &str) -> [String; 36] {
    std::array::from_fn(|i| if i == 0 { first.to_string() } else { (i + 1).to_string() })
}

fn descriptor() -> ToolDescriptor {
    let (from, to) = (bases("auto"), bases("common"));
    ToolDescriptor::new(Input::None)
        .param(Param::string("number").required().describe(NUMBER))
        .param(Param::enumv("from_base", from.each_ref().map(String::as_str)).default("auto").describe(FROM))
        .param(Param::enumv("to_base", to.each_ref().map(String::as_str)).default("common").describe(TO))
        .param(Param::integer("fraction_digits").default(core::DEFAULT_FRACTION_DIGITS).min(0.0).max(f64::from(core::MAX_FRACTION_DIGITS)).describe(FRACTION))
        .param(Param::enumv("twos_complement", core::TWOS_COMPLEMENT).default("off").describe(TWOS))
        .param(Param::integer("bits").min(f64::from(core::MIN_BITS)).max(f64::from(core::MAX_BITS)).describe(BITS))
        .param(Param::boolean("group_digits").default(false).describe(GROUP))
        .param(Param::boolean("steps").default(false).describe(STEPS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct NumberBaseConvert;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/number-base-convert",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert numbers of any size between binary, octal, decimal, hex and any base from 2 to 36",
    skill(
        description = "Convert a number between binary, octal, decimal, hexadecimal and any other base from 2 to 36. Exact for whole numbers of any size and for fractions, with optional two's complement in a chosen number of bits. Returns number and from_base (how the input was read; check them), results with one entry per target base (base, name, digits, exact, and repeating, such as \"0.0(0011)\", if at most 200 digits come before the digits start to repeat a second time), steps if asked for, and notes. digits is the full value if exact is true; otherwise digits after the point were cut off, not rounded. Read the notes: they say how unclear input was read. For AND, OR, XOR and shifts use bitwise-calculator, for the bits of floating-point numbers ieee754-float-inspector.",
        parameters = schema_json()
    ),
)]
impl NumberBaseConvert {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "number-base-convert", run) {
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
        let bases = |first: &str| -> Vec<Value> { std::iter::once(json!(first)).chain((2..=36).map(|b: u32| json!(b.to_string()))).collect() };
        let authored = json!({
            "type": "object",
            "properties": {
                "number": { "type": "string", "description": NUMBER },
                "from_base": { "type": "string", "enum": bases("auto"), "default": "auto", "description": FROM },
                "to_base": { "type": "string", "enum": bases("common"), "default": "common", "description": TO },
                "fraction_digits": { "type": "integer", "minimum": 0, "maximum": 1000, "default": 32, "description": FRACTION },
                "twos_complement": { "type": "string", "enum": ["off", "encode", "decode"], "default": "off", "description": TWOS },
                "bits": { "type": "integer", "minimum": 2, "maximum": 1024, "description": BITS },
                "group_digits": { "type": "boolean", "default": false, "description": GROUP },
                "steps": { "type": "boolean", "default": false, "description": STEPS }
            },
            "required": ["number"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "number-base-convert", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    fn digits(body: Value) -> String {
        call(body).unwrap()["results"][0]["digits"].as_str().unwrap().to_string()
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "number": "0xFF", "to_base": 2 })).unwrap(),
            json!({ "number": "FF", "from_base": 16, "results": [{ "base": 2, "name": "binary", "digits": "11111111", "exact": true }], "notes": [] })
        );
        let r = call(json!({ "number": "0.1", "from_base": "10", "to_base": "2", "fraction_digits": 8 })).unwrap();
        assert_eq!(r["results"][0], json!({ "base": 2, "name": "binary", "digits": "0.00011001", "exact": false, "repeating": "0.0(0011)" }));
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        for (n, value) in [("255", "255"), ("0b1010", "10")] {
            assert!(NUMBER.contains(n));
            assert_eq!(digits(json!({ "number": n, "to_base": "10" })), value);
        }
        assert_eq!(digits(json!({ "number": "-FF.8", "from_base": 16, "to_base": "10" })), "-255.5");
        assert_eq!(digits(json!({ "number": "0.(3)", "to_base": "3" })), "0.1");
        assert_eq!(digits(json!({ "number": "1010", "to_base": "10" })), "1010");
        assert_eq!(digits(json!({ "number": "1,234,567", "to_base": "10" })), "1234567");
        for bad in ["FF", "1,500", "1e5"] {
            assert!(call(json!({ "number": bad })).is_err(), "{bad}");
        }
        assert_eq!(core::MAX_CHARS, 10_000);
        assert_eq!(digits(json!({ "number": "-5", "to_base": "2" })), "-101");
        assert_eq!(digits(json!({ "number": "-5", "to_base": "2", "twos_complement": "encode", "bits": 8 })), "11111011");
        assert_eq!(digits(json!({ "number": "11111011", "from_base": "2", "to_base": "10", "twos_complement": "decode", "bits": 8 })), "-5");
        assert_eq!(digits(json!({ "number": "1234567", "to_base": "10", "group_digits": true })), "1 234 567");
        assert!(!call(json!({ "number": "5", "steps": true })).unwrap()["steps"].as_array().unwrap().is_empty());
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        assert_eq!(digits(json!({ "number": 255, "from_base": 10, "to_base": 16.0, "bits": null })), "FF");
        assert_eq!(digits(json!({ "number": 0.5, "to_base": 2 })), "0.1");
        assert_eq!(digits(json!({ "number": u64::MAX, "to_base": 16 })), "F".repeat(16));
        assert!(call(serde_json::from_str("{\"number\": 123456789012345678901234567890}").unwrap()).unwrap_err().contains("send it as text"));
        assert!(call(json!({ "number": [1, 2] })).unwrap_err().contains("must be text"));
        assert!(call(json!({ "number": "1", "base": 2 })).unwrap_err().contains("unknown field `base`"));
        assert!(call(json!({})).unwrap_err().contains("Enter a number"));
    }
}
