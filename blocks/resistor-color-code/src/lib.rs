//! gizza-ai/resistor-color-code: resistor bands to value and back. Thin wrapper:
//! the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{build_media_envelope, Input, Param, SkillError, SkillResultExt, ToolDescriptor};
use gizza_ai_resistor_color_code_core as core;
use serde::{Deserialize, Deserializer};
use wafer_sdk::*;

/// A picture is about 3 kB.
const MAX_OUTPUT_BYTES: usize = 100_000;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    bands: String,
    #[serde(deserialize_with = "text")]
    value: String,
    #[serde(deserialize_with = "text")]
    band_count: String,
    #[serde(deserialize_with = "text")]
    tolerance: String,
    #[serde(deserialize_with = "text")]
    tempco: String,
}

/// Agents and the CLI sometimes send 4700 or ["red", "red"] instead of text.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde_json::Value;
    Ok(match Value::deserialize(d)? {
        Value::Null => String::new(),
        Value::String(s) => s,
        // f64 prints without an exponent, unlike serde_json.
        Value::Number(n) if n.is_f64() => n.as_f64().unwrap_or_default().to_string(),
        Value::Number(n) => n.to_string(),
        list @ Value::Array(_) => list.to_string(),
        _ => return Err(serde::de::Error::custom("every parameter must be text, for example bands \"yellow violet red gold\" or value \"4.7k\"")),
    })
}

const BANDS: &str = "Band colors to read, from left to right, for example \"yellow violet red gold\". Start at the end where the bands sit close together; the tolerance band is usually set apart. Give 3 to 6 colors, or only \"black\" for a zero-ohm link. Bands by count: 3 = 2 digits and multiplier (always ±20%); 4 = 2 digits, multiplier, tolerance; 5 = 3 digits, multiplier, tolerance; 6 = the same plus temperature coefficient. Colors: black, brown, red, orange, yellow, green, blue, violet (purple), grey (gray), white, gold, silver, pink, or the IEC 60757 codes BK BN RD OG YE GN BU VT GY WH GD SR PK. Separate them with spaces, commas, hyphens or slashes; at most 200 characters. Leave out the body color. A military failure-rate band is not supported: leave it out too. Do not combine with tolerance or tempco.";
const VALUE: &str = "Resistance to turn into bands, in ohms or with a prefix: \"4700\", \"4.7k\", \"4k7\", \"0R47\", \"1M\", \"220 ohms\". At most 2 significant digits fit on 3 or 4 bands (0.01 ohm to 99G) and 3 on 5 or 6 bands (0.1 ohm to 999G); a value with more digits is rejected with the nearest standard values. 0 gives a zero-ohm link. Use a decimal point and no commas. A small m is rejected as unclear: write 10M for megohms or 0.01 for 10 milliohms. Exponents such as 4e3 are rejected too. At most 30 characters. Leave it out when you only want to read bands. If both are given, value is compared with what the bands mean, and a difference is an error.";
const BAND_COUNT: &str = "Number of bands for value. auto (default) uses 6 if tempco is given, 3 for a tolerance of 20, 5 for a value with 3 digits or a tolerance of 2 or less, and otherwise 4. With bands, leave it at auto; the colors are counted.";
const TOLERANCE: &str = "Tolerance in percent for value, for example 5 for ±5%. auto (default) means 20 for 3 bands, 5 for 4 bands and 1 for 5 or 6 bands; the result says when it was assumed. 20 is only possible with 3 bands, which have no other tolerance. Do not combine with bands.";
const TEMPCO: &str = "Temperature coefficient in ppm/K for value, shown by the 6th band. auto (default) means 100 if band_count is 6, and none otherwise. Only possible with 6 bands. Do not combine with bands.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("bands").describe(BANDS))
        .param(Param::string("value").describe(VALUE))
        .param(Param::enumv("band_count", ["auto", "3", "4", "5", "6"]).default("auto").describe(BAND_COUNT))
        .param(
            Param::enumv("tolerance", ["auto", "20", "10", "5", "2", "1", "0.5", "0.25", "0.1", "0.05", "0.02", "0.01"])
                .default("auto")
                .describe(TOLERANCE),
        )
        .param(
            Param::enumv("tempco", ["auto", "250", "100", "50", "25", "20", "15", "10", "5", "1"])
                .default("auto")
                .describe(TEMPCO),
        )
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

fn run(body: &[u8]) -> Result<Vec<u8>, SkillError> {
    let a: Args = serde_json::from_slice(body).invalid_args("resistor-color-code")?;
    let input = core::Input { bands: a.bands, value: a.value, band_count: a.band_count, tolerance: a.tolerance, tempco: a.tempco };
    let report = core::run(&input).map_err(SkillError::InvalidArgs)?;
    build_media_envelope(report.svg().as_bytes(), "image/svg+xml", "resistor.svg".into(), report.text(), MAX_OUTPUT_BYTES)
}

#[cfg(target_arch = "wasm32")]
struct ResistorColorCode;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/resistor-color-code",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Read resistor color bands, or turn a resistance into 3, 4, 5 or 6 bands",
    skill(
        description = "Read the color bands of a resistor, or find the bands for a resistance. Give bands (3 to 6 colors) or value (such as 4.7k); give both only to check that they match. Returns text with the resistance, tolerance, lowest and highest value, temperature coefficient for 6 bands, the meaning of each band, and whether it is a standard E-series value or which ones are nearest, plus an SVG picture of the resistor. Uses the colors of IEC 60062:2016. Pass on the lines that start with Note: they name a second possible reading, for example from the other end, and any tolerance that was assumed. Only for resistors with color bands: not for the printed codes on SMD resistors, and not for capacitors or inductors.",
        parameters = schema_json()
    ),
)]
impl ResistorColorCode {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run(&body) {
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
                "bands": { "type": "string", "description": BANDS },
                "value": { "type": "string", "description": VALUE },
                "band_count": { "type": "string", "enum": ["auto", "3", "4", "5", "6"], "default": "auto", "description": BAND_COUNT },
                "tolerance": { "type": "string", "enum": ["auto", "20", "10", "5", "2", "1", "0.5", "0.25", "0.1", "0.05", "0.02", "0.01"], "default": "auto", "description": TOLERANCE },
                "tempco": { "type": "string", "enum": ["auto", "250", "100", "50", "25", "20", "15", "10", "5", "1"], "default": "auto", "description": TEMPCO }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run(body.to_string().as_bytes()).map_err(|e| e.to_string())?;
        Ok(serde_json::from_slice(&bytes).unwrap())
    }

    fn text(body: Value) -> String {
        call(body).unwrap()["_for_llm"].as_str().unwrap().to_string()
    }

    /// Everything the descriptions offer is accepted, and the limits are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(BANDS.contains(&format!("at most {} characters", core::MAX_BANDS_CHARS)));
        assert!(VALUE.contains(&format!("At most {} characters", core::MAX_VALUE_CHARS)));
        for example in ["4700", "4.7k", "4k7", "0R47", "1M", "220 ohms"] {
            assert!(VALUE.contains(example));
            call(json!({ "value": example })).unwrap();
        }
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        for t in schema["properties"]["tolerance"]["enum"].as_array().unwrap() {
            let r = text(json!({ "value": "4.7k", "tolerance": t }));
            assert!(t == "auto" || r.contains(&format!("4.7 kΩ ±{}%\n", t.as_str().unwrap())), "{r}");
        }
        for t in schema["properties"]["tempco"]["enum"].as_array().unwrap() {
            let r = text(json!({ "value": "4.7k", "tempco": t }));
            assert!(t == "auto" || r.contains(&format!("Temperature coefficient: {} ppm/K", t.as_str().unwrap())), "{r}");
        }
        for n in ["3", "4", "5", "6"] {
            assert!(text(json!({ "value": "4.7k", "band_count": n })).contains(&format!("Bands ({n}): ")));
        }
        assert!(text(json!({ "bands": "YE VT RD GD", "value": 4700 })).contains("Note: The bands match the given value."));
        assert!(text(json!({ "bands": "YE VT RD GD" })).starts_with("4.7 kΩ ±5%\n"));
    }

    #[test]
    fn picture_and_text() {
        let r = call(json!({ "bands": "yellow violet red gold" })).unwrap();
        assert!(r["_for_llm"].as_str().unwrap().starts_with("4.7 kΩ ±5%\nBands (4): yellow, violet, red, gold\n"));
        assert_eq!((&r["_for_ui"]["mime"], &r["_for_ui"]["filename"]), (&json!("image/svg+xml"), &json!("resistor.svg")));
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        assert!(text(json!({ "value": 4700, "band_count": 5, "tolerance": 0.5 })).starts_with("4.7 kΩ ±0.5%\n"));
        assert!(text(json!({ "value": 1e10, "bands": null })).starts_with("10 GΩ"));
        assert!(text(json!({ "value": 0.1 })).starts_with("0.1 Ω"));
        assert!(text(json!({ "bands": ["red", "red", "orange", "gold"] })).starts_with("22 kΩ"));
        assert!(call(json!({ "value": 1e300 })).unwrap_err().contains("the limit is 30"));
        assert!(call(json!({ "value": -5 })).unwrap_err().contains("cannot be negative"));
        assert!(call(json!({ "value": true })).unwrap_err().contains("must be text"));
        assert!(call(json!({ "colors": "red" })).unwrap_err().contains("unknown field `colors`"));
        assert!(call(json!({})).unwrap_err().contains("Give bands to read a resistor"));
    }
}
