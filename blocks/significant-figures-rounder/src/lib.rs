//! gizza-ai/significant-figures-rounder: round numbers to significant figures.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_significant_figures_rounder_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    input: String,
    #[serde(default)]
    figures: Option<f64>,
    #[serde(default)]
    rounding: Option<String>,
    #[serde(default)]
    notation: Option<String>,
    #[serde(default)]
    comma: Option<String>,
}

const DEFAULT_FIGURES: f64 = 3.0;

/// Agents sometimes send 1234.5 or [1234.5, "0.00456"] instead of text.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde_json::Value;
    fn plain(v: &Value) -> Option<String> {
        match v {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        }
    }
    let value = Value::deserialize(d)?;
    let text = match &value {
        Value::Array(list) => list.iter().map(plain).collect::<Option<Vec<_>>>().map(|l| l.join("\n")),
        other => plain(other),
    };
    text.ok_or_else(|| serde::de::Error::custom("input must be text, for example \"1234.5\" or \"1234.5; 0.00456\""))
}

#[derive(Serialize)]
struct Item {
    input: String,
    rounded: String,
    e_notation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
}

#[derive(Serialize)]
struct Resp {
    figures: usize,
    results: Vec<Item>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let round = || {
        let options = core::Options::new(
            a.figures.unwrap_or(DEFAULT_FIGURES),
            a.rounding.as_deref().unwrap_or(""),
            a.notation.as_deref().unwrap_or(""),
            a.comma.as_deref().unwrap_or(""),
        )?;
        Ok((options.figures, core::round_all(&a.input, options)?))
    };
    let (figures, results) = round().map_err(SkillError::InvalidArgs)?;
    let item = |r: core::Rounded| Item { input: r.input, rounded: r.rounded, e_notation: r.e_notation, note: r.note };
    Ok(Resp { figures, results: results.into_iter().map(item).collect() })
}

const INPUT: &str = "The number to round, such as \"1234.5\", \"-0.00456\", \"6.022e23\" or \"1.2 x 10^-4\", or a list: use separate lines, tabs or semicolons, as in \"1234.5; 0.00456\". Spaces and commas also separate values where that is the only possible reading, as in \"1.5, 2.25\" or \"1.5 2.25\"; \"1 500\" is rejected because it could be one number or two, and for commas see the comma parameter. A dot is the decimal mark, so \"1.234\" is a little over one. Send text, not a JSON number, to keep trailing zeros and more than 15 digits. No units, currency signs, percent signs, fractions or calculations. Sizes from 1e-300 up to 9.99e300. At most 2000 values and 100000 characters; blank lines are skipped. If one value is wrong, the whole call fails and the error names it.";
const FIGURES: &str = "How many significant figures to keep, a whole number from 1 to 100. Default 3. This is not the number of decimal places: 0.012345 to 3 figures is 0.0123. If a number has fewer digits, zeros are added (5 becomes 5.00) and a note says so.";
const ROUNDING: &str = "What to do when the dropped part is exactly half. half-up (default) rounds away from zero, as taught in most schools: 2.5 to 1 figure is 3 and -2.5 is -3. half-even rounds to the even digit, as in NIST SP 811: 2.5 is 2 and 3.5 is 4. If the choice changes a result, a note gives the other one. The digits are rounded as written, without binary floating-point errors.";
const NOTATION: &str = "How the field rounded is written. decimal (default): 1230 or 0.00123, never with an exponent. scientific: 1.23 × 10^3. e-notation: 1.23e3. In decimal, zeros at the end of a whole number do not show whether they are significant; a note says so when it matters. Zero is never written with an exponent.";
const COMMA: &str = "What a comma inside the input means when no space follows it. auto (default) accepts it only if the reading is clear: 1,234,567 and 1,234.5 are read with thousands separators, with a note, and 1.5,2.5 as a list, but 1,500, 1,5 and 1,234,56 are rejected. thousands: 1,500 is 1500; the Indian 12,34,567 works too. decimal: 1,5 is 1.5 and 1.234,5 is 1234.5. separator: 1,500 is the two numbers 1 and 500. A comma followed by a space or a line end always separates values.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("input").required().describe(INPUT))
        .param(Param::integer("figures").default(3).min(1.0).max(core::MAX_FIGURES as f64).describe(FIGURES))
        .param(Param::enumv("rounding", ["half-up", "half-even"]).default("half-up").describe(ROUNDING))
        .param(
            Param::enumv("notation", ["decimal", "scientific", "e-notation"]).default("decimal").describe(NOTATION),
        )
        .param(
            Param::enumv("comma", ["auto", "thousands", "decimal", "separator"]).default("auto").describe(COMMA),
        )
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct SignificantFiguresRounder;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/significant-figures-rounder",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Round a number or a list to significant figures and keep the zeros that count",
    skill(
        description = "Round a number, or a list of numbers, to a given count of significant figures, keeping significant zeros: 0.04999 to 2 figures is 0.050. Returns figures (the count used) and results, one per value in the order given, each with input, rounded (text in the chosen notation), e_notation (the same result as 1.23e4, where every digit is significant) and note. rounded is text because a JSON number would lose the zeros. Read the note if there is one: it says when zeros are ambiguous (1000 to 2 figures), when zeros were added, when the other rounding rule gives a different result, or how commas were read. Zero has no significant figures and is returned as entered. For decimal places use round-decimals. Does not do arithmetic or apply the significant-figure rules for calculations.",
        parameters = schema_json()
    ),
)]
impl SignificantFiguresRounder {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "significant-figures-rounder", run) {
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
                "figures": { "type": "integer", "default": 3, "minimum": 1, "maximum": 100, "description": FIGURES },
                "rounding": { "type": "string", "enum": ["half-up", "half-even"], "default": "half-up", "description": ROUNDING },
                "notation": { "type": "string", "enum": ["decimal", "scientific", "e-notation"], "default": "decimal", "description": NOTATION },
                "comma": { "type": "string", "enum": ["auto", "thousands", "decimal", "separator"], "default": "auto", "description": COMMA }
            },
            "required": ["input"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes =
            run_skill(body.to_string().as_bytes(), "significant-figures-rounder", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    fn rounded(body: Value) -> Vec<String> {
        let result = call(body.clone()).unwrap_or_else(|e| panic!("{body}: {e}"));
        result["results"].as_array().unwrap().iter().map(|r| r["rounded"].as_str().unwrap().to_string()).collect()
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "input": "1234.5; 0.04999", "figures": 2 })).unwrap(),
            json!({ "figures": 2, "results": [
                { "input": "1234.5", "rounded": "1200", "e_notation": "1.2e3" },
                { "input": "0.04999", "rounded": "0.050", "e_notation": "5.0e-2" }
            ] })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(INPUT.contains(&format!("At most {} values and {} characters", core::MAX_VALUES, core::MAX_CHARS)));
        assert!(INPUT.contains(&format!("from 1e-{0} up to 9.99e{0}", core::MAX_EXPONENT)));
        for (input, figures, expected) in [
            ("1234.5; 0.00456", 3, vec!["1230", "0.00456"]),
            ("1.5, 2.25", 2, vec!["1.5", "2.3"]),
            ("1.5 2.25", 2, vec!["1.5", "2.3"]),
            ("1.2 x 10^-4", 2, vec!["0.00012"]),
            ("1.234", 2, vec!["1.2"]),
        ] {
            assert!(INPUT.contains(input));
            assert_eq!(rounded(json!({ "input": input, "figures": figures })), expected);
        }
        assert!(call(json!({ "input": "1 500" })).is_err());
        assert_eq!(rounded(json!({ "input": "0.012345" })), ["0.0123"]);
        assert_eq!(rounded(json!({ "input": "5" })), ["5.00"]);
        for (rule, expected) in [("half-up", ["3", "-3", "4"]), ("half-even", ["2", "-2", "4"])] {
            assert_eq!(rounded(json!({ "input": "2.5; -2.5; 3.5", "figures": 1, "rounding": rule })), expected);
        }
        for (notation, expected) in [("decimal", "1230"), ("scientific", "1.23 × 10^3"), ("e-notation", "1.23e3")] {
            assert!(NOTATION.contains(expected));
            assert_eq!(rounded(json!({ "input": "1234", "notation": notation })), [expected]);
        }
        for (comma, input, expected) in [
            ("auto", "1,234,567", vec!["1234567"]),
            ("auto", "1,234.5", vec!["1234.500"]),
            ("auto", "1.5,2.5", vec!["1.500000", "2.500000"]),
            ("thousands", "1,500", vec!["1500.000"]),
            ("thousands", "12,34,567", vec!["1234567"]),
            ("decimal", "1,5", vec!["1.500000"]),
            ("decimal", "1.234,5", vec!["1234.500"]),
            ("separator", "1,500", vec!["1.000000", "500.0000"]),
        ] {
            assert!(COMMA.contains(input));
            assert_eq!(rounded(json!({ "input": input, "figures": 7, "comma": comma })), expected);
        }
        assert!(call(json!({ "input": "1,500" })).is_err());
        assert!(call(json!({ "input": "1,5" })).is_err());
        assert!(call(json!({ "input": "1,234,56" })).is_err());
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        assert_eq!(rounded(json!({ "input": 1234.5, "figures": 2.0, "comma": null })), ["1200"]);
        assert_eq!(rounded(json!({ "input": [0.00012345, "9.996", 1e22] })), ["0.000123", "10.0", "10000000000000000000000"]);
        assert!(call(json!({ "input": true })).unwrap_err().contains("input must be text"));
        assert!(call(json!({ "input": "4", "figures": 0 })).unwrap_err().contains("from 1 to 100"));
        assert!(call(json!({ "input": "4", "decimals": 2 })).unwrap_err().contains("unknown field `decimals`"));
        assert!(call(json!({})).unwrap_err().contains("missing field `input`"));
    }
}
