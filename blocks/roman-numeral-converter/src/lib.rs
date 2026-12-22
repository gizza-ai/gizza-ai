//! gizza-ai/roman-numeral-converter: Roman numerals to integers and back. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_roman_numeral_converter_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    input: String,
    #[serde(default)]
    large_numbers: Option<String>,
    #[serde(default)]
    letter_case: Option<String>,
}

/// Agents sometimes send 2026 or [4, "IX"] instead of text.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde_json::Value;
    fn plain(v: &Value) -> Option<String> {
        match v {
            Value::String(s) => Some(s.clone()),
            // f64 prints 2026.0 as 2026.
            Value::Number(n) if n.is_f64() => n.as_f64().map(|f| f.to_string()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        }
    }
    let value = Value::deserialize(d)?;
    let text = match &value {
        Value::Array(list) => list.iter().map(plain).collect::<Option<Vec<_>>>().map(|l| l.join("\n")),
        other => plain(other),
    };
    text.ok_or_else(|| serde::de::Error::custom("input must be text, for example \"2026\", \"MMXXVI\" or \"4, IX, 2026\""))
}

#[derive(Serialize)]
struct Item {
    input: String,
    number: u32,
    roman: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
}

#[derive(Serialize)]
struct Resp {
    results: Vec<Item>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let convert = || {
        let style = core::Style::new(a.large_numbers.as_deref().unwrap_or(""), a.letter_case.as_deref().unwrap_or(""))?;
        core::convert(&a.input, style)
    };
    let results = convert().map_err(SkillError::InvalidArgs)?;
    let item = |c: core::Conversion| Item { input: c.input, number: c.number, roman: c.roman, note: c.note };
    Ok(Resp { results: results.into_iter().map(item).collect() })
}

const INPUT: &str = "A whole number from 1 to 3999999, such as \"2026\", or a Roman numeral in upper or lower case, such as \"MCMXCIV\". The direction is detected. For several values, in either direction, separate them with commas, semicolons or new lines: \"4, IX, 2026\". Write numbers with digits only: decimals, signs and thousands separators are rejected, and \"1,994\" is rejected because it could be two values. Spaces inside a value are rejected too. There is no numeral for 0. For a date, give its parts as separate values: \"22, 12, 2026\". In a numeral, a letter with an overline counts 1000 times; write it with an underscore before each such letter (\"_X_X_V\" is 25000) or with the character U+0305 or U+0304 after it. Brackets such as (IV) are rejected. Additive forms with up to four equal letters, such as IIII or MDCCCCX, are read and get a note with the standard form; other malformed numerals such as IC, IIX or VV are rejected. Unicode numerals such as Ⅻ also work. Fractions and the old forms with a reversed C (Ↄ) are not supported. Give only the values, not a sentence. At most 10000 characters. If one value is wrong, the whole call fails and the error names it.";
const LARGE_NUMBERS: &str = "How to write numerals from 4000 on, whose thousands need a line above the letters. overline (default) puts the character U+0305 after each such letter; underscore puts _ before it, which is safer in plain text: 4000 is _I_V. No effect below 4000.";
const LETTER_CASE: &str = "Case of the numerals in the result: upper (default) or lower, as used for page numbers.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("input").required().describe(INPUT))
        .param(Param::enumv("large_numbers", ["overline", "underscore"]).default("overline").describe(LARGE_NUMBERS))
        .param(Param::enumv("letter_case", ["upper", "lower"]).default("upper").describe(LETTER_CASE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct RomanNumeralConverter;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/roman-numeral-converter",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert numbers to Roman numerals and Roman numerals to numbers",
    skill(
        description = "Convert whole numbers from 1 to 3999999 to Roman numerals, and Roman numerals to numbers, one value or a list. Returns results, one per value in the order given, each with input, number, roman (always the standard numeral for that number) and, if the numeral entered was readable but not in standard form, a note. Malformed numerals give an error with the reason instead of a guess. Does not find numerals inside a sentence.",
        parameters = schema_json()
    ),
)]
impl RomanNumeralConverter {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "roman-numeral-converter", run) {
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
                "input": { "type": "string", "description": INPUT },
                "large_numbers": { "type": "string", "enum": ["overline", "underscore"], "default": "overline", "description": LARGE_NUMBERS },
                "letter_case": { "type": "string", "enum": ["upper", "lower"], "default": "upper", "description": LETTER_CASE }
            },
            "required": ["input"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "roman-numeral-converter", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"]["results"].clone())
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "input": "2026, IIII" })).unwrap(),
            json!([
                { "input": "2026", "number": 2026, "roman": "MMXXVI" },
                { "input": "IIII", "number": 4, "roman": "IV", "note": "IIII is not the standard form. The standard form of 4 is IV." }
            ])
        );
        assert_eq!(call(json!({ "input": "4000", "letter_case": "lower" })).unwrap()[0]["roman"], "i\u{305}v\u{305}");
        assert_eq!(call(json!({ "input": "4000", "large_numbers": "underscore", "letter_case": null })).unwrap()[0]["roman"], "_I_V");
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(INPUT.contains(&format!("from 1 to {},", core::MAX_NUMBER)));
        assert!(INPUT.contains(&format!("At most {} characters", core::MAX_CHARS)));
        for (input, number) in [("MCMXCIV", 1994), ("_X_X_V", 25000), ("MDCCCCX", 1910), ("Ⅻ", 12), ("4, IX, 2026", 4), ("22, 12, 2026", 22)] {
            assert!(INPUT.contains(input));
            assert_eq!(call(json!({ "input": input })).unwrap()[0]["number"], number);
        }
        for input in ["1,994", "(IV)", "IC", "IIX", "VV"] {
            assert!(INPUT.contains(input));
            assert!(call(json!({ "input": input })).is_err());
        }
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        assert_eq!(call(json!({ "input": 2026 })).unwrap()[0]["roman"], "MMXXVI");
        assert_eq!(call(json!({ "input": 2026.0 })).unwrap()[0]["roman"], "MMXXVI");
        assert_eq!(call(json!({ "input": [4, "IX"] })).unwrap()[1]["number"], 9);
        assert!(call(json!({ "input": 1.5 })).unwrap_err().contains("not a whole number"));
        assert!(call(json!({ "input": 1e300 })).unwrap_err().contains("too large"));
        assert!(call(json!({ "input": -4 })).unwrap_err().contains("negative"));
        assert!(call(json!({ "input": true })).unwrap_err().contains("input must be text"));
        assert!(call(json!({ "number": 4 })).unwrap_err().contains("unknown field `number`"));
        assert!(call(json!({ "input": "4", "letter_case": "title" })).unwrap_err().contains("upper or lower"));
        assert!(call(json!({})).unwrap_err().contains("missing field `input`"));
    }
}
