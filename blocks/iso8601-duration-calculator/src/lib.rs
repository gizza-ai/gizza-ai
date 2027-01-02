//! gizza-ai/iso8601-duration-calculator: reads, totals and writes ISO 8601 durations. Thin wrapper:
//! the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_iso8601_duration_calculator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    durations: String,
}

/// Agents often send 5400 instead of "5400".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.as_f64().filter(|v| v.fract() == 0.0 && v.abs() < 1e15).map_or(n.to_string(), |v| v.to_string())),
        _ => Err(serde::de::Error::custom("durations must be text, such as \"PT1H30M\", with a line break between two durations")),
    }
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::calculate(&a.durations).map_err(SkillError::InvalidArgs)
}

const DURATIONS: &str = "One duration per line, in ISO 8601 or plain text; the form is recognised per line. ISO 8601: \"P1Y2M3DT4H5M6S\", \"PT36H\", \"P2W\" or \"P0001-02-03T04:05:06\". M before the T is months, after it minutes: P5M is 5 months, PT5M is 5 minutes. Only the last part can have a decimal fraction, with a point or comma (PT0.5H, PT0,5H). Accepted with a note: small letters, weeks with other parts (P1W2D), a sign in front (-PT1H). Plain text, largest unit first: \"1h 30m\", \"90 min\", \"1 day, 12 hours\", \"2 weeks\", \"250 ms\", \"1:30:00\" (h:mm:ss), \"1:12:00:00\" (d:hh:mm:ss), \"1 day, 2:03:04\", or a bare number, which is read as seconds (5400) with a note. Units: y, mo, w, d, h, min or m, s, ms and the whole words. Errors, because they are unclear: 1:30 (write 1:30:00 or 1m 30s), 5M and 1y 3m without a P (write min or mo), 2000,000, 1 500. Also errors: P1H (write PT1H), P alone, fractions like 1/2, intervals and repeating intervals with /, and dates. At most 500 durations, 50000 characters, 200 characters per line, and per number 10 digits before and 17 after the decimal mark.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None).param(Param::string("durations").required().describe(DURATIONS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Iso8601DurationCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/iso8601-duration-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Read ISO 8601 durations like PT36H in words and seconds, or write 1h 30m as one, and add them up",
    skill(
        description = "Read ISO 8601 durations (PT1H30M, P2W) and write plain ones (\"1h 30m\", \"90 min\", \"1:30:00\", 5400 seconds) as ISO 8601. One per line; several are also added up. Returns text, results, sum, errors (how many lines could not be read) and notes. Each of results has line, input, result, error and notes; result has iso (carried over: PT36H is P1DT12H), negative, words and parts (as written), total_seconds, clock (d:hh:mm:ss), shortest and longest. With years or months total_seconds and clock are null, because these have no fixed length; shortest and longest then give the range in days (P1M: P28D to P31D), or null for a fraction of a month. Whole weeks alone stay weeks (P2W); otherwise a week is 7 days. Days are never carried over to months. sum has the same fields without words and parts; it is null with a single line, if a line has an error, or if ISO 8601 cannot write it (P1M with -P1D). total_seconds is a JSON number, exact to about 16 digits; text has all digits. A day is counted as 24 hours, which is not so when clocks change. One line that cannot be read is an error of the whole call only if no other line can be read. Read the notes: they say how unclear input was read. Not covered: adding a duration to a date (date-add-subtract), the time between two dates (date-diff), intervals with / and repeating intervals.",
        parameters = schema_json()
    ),
)]
impl Iso8601DurationCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "iso8601-duration-calculator", run) {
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
            "properties": { "durations": { "type": "string", "description": DURATIONS } },
            "required": ["durations"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "iso8601-duration-calculator", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// P1DT12H = 129,600 s and P1M is 28 to 31 days: ISO 8601, see core.
    #[test]
    fn response_shape() {
        let mut got = call(json!({ "durations": "P1M\nPT36H\nP1H" })).unwrap();
        got.as_object_mut().unwrap().remove("text");
        for item in got["results"].as_array_mut().unwrap() {
            item.as_object_mut().unwrap().remove("notes");
        }
        assert_eq!(
            got["results"],
            json!([
                { "line": 1, "input": "P1M", "error": null, "result": { "iso": "P1M", "negative": false, "total_seconds": null, "clock": null, "shortest": "P28D", "longest": "P31D", "words": "1 month", "parts": { "months": 1.0 } } },
                { "line": 2, "input": "PT36H", "error": null, "result": { "iso": "P1DT12H", "negative": false, "total_seconds": 129600.0, "clock": "1:12:00:00", "shortest": null, "longest": null, "words": "36 hours", "parts": { "hours": 36.0 } } },
                { "line": 3, "input": "P1H", "error": "\"P1H\" lacks the T that stands in front of hours, minutes and seconds. Write PT1H.", "result": null }
            ])
        );
        assert_eq!((&got["sum"], &got["errors"]), (&Value::Null, &json!(1)));
        let sum = call(json!({ "durations": "P1M\nPT36H" })).unwrap();
        assert_eq!(sum["sum"], json!({ "iso": "P1M1DT12H", "negative": false, "total_seconds": null, "clock": null, "shortest": "P29DT12H", "longest": "P32DT12H" }));
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(DURATIONS.contains(&format!("At most {} durations, {} characters, {} characters per line, and per number {} digits before and {} after", core::MAX_LINES, core::MAX_TEXT, core::MAX_LINE, core::MAX_WHOLE, core::MAX_DECIMALS)));
        for (input, iso) in [
            ("P1Y2M3DT4H5M6S", "P1Y2M3DT4H5M6S"), ("PT36H", "P1DT12H"), ("P2W", "P2W"), ("P0001-02-03T04:05:06", "P1Y2M3DT4H5M6S"), ("P5M", "P5M"), ("PT5M", "PT5M"), ("PT0.5H", "PT30M"), ("PT0,5H", "PT30M"),
            ("P1W2D", "P9D"), ("-PT1H", "-PT1H"), ("1h 30m", "PT1H30M"), ("90 min", "PT1H30M"), ("1 day, 12 hours", "P1DT12H"), ("2 weeks", "P2W"), ("250 ms", "PT0.25S"), ("1:30:00", "PT1H30M"), ("1:12:00:00", "P1DT12H"),
            ("1 day, 2:03:04", "P1DT2H3M4S"), ("5400", "PT1H30M"), ("1m 30s", "PT1M30S"), ("PT1H", "PT1H"),
        ] {
            let v = call(json!({ "durations": input })).unwrap_or_else(|e| panic!("{input}: {e}"));
            assert_eq!(v["results"][0]["result"]["iso"], json!(iso), "{input}");
        }
        for input in ["1:30", "5M", "1y 3m", "2000,000", "1 500", "P1H", "P", "1/2 h", "2024-01-01/P1D", "R3/P1D", "2024-01-01"] {
            assert!(call(json!({ "durations": input })).is_err(), "{input}");
        }
        assert_eq!(call(json!({ "durations": 5400 })).unwrap()["results"][0]["result"]["iso"], json!("PT1H30M"));
        assert_eq!(call(json!({ "durations": 5400.0 })).unwrap()["results"][0]["result"]["iso"], json!("PT1H30M"));
    }

    #[test]
    fn largest_inputs_are_accepted() {
        let list: Vec<Value> = serde_json::from_str(include_str!("testdata/worst.json")).unwrap();
        for args in list {
            call(args).unwrap();
        }
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({})).unwrap_err().contains("durations"));
        assert!(call(json!({ "durations": "PT1H", "unit": "s" })).unwrap_err().contains("unknown field `unit`"));
        assert!(call(json!({ "durations": ["PT1H"] })).unwrap_err().contains("must be text"));
    }
}
