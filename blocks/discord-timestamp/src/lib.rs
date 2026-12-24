//! gizza-ai/discord-timestamp: Discord's <t:unix:style> codes from a date and time.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_discord_timestamp_core as core;
use serde::{Deserialize, Deserializer};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    datetime: String,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    style: Option<String>,
}

/// Agents sometimes send a Unix timestamp as a number.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde_json::Value;
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        // f64 prints 1618953630.0 as 1618953630, and never uses an exponent.
        Value::Number(n) if n.is_f64() => Ok(n.as_f64().unwrap_or(0.0).to_string()),
        Value::Number(n) => Ok(n.to_string()),
        _ => Err(serde::de::Error::custom("datetime must be one text, for example \"2027-03-10 14:00\". For several dates, call the tool once for each")),
    }
}

fn run(a: Args) -> Result<core::Stamp, SkillError> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    core::convert(&a.datetime, &a.timezone.unwrap_or_default(), &a.style.unwrap_or_default(), now).map_err(SkillError::InvalidArgs)
}

const DATETIME: &str = "One moment, at most 200 characters. A date and time: \"2027-03-10 14:00\", \"2027-03-10T14:00:30-05:00\", \"10 March 2027 2:00 PM\", \"March 10, 2027 at 2pm\"; \"today\", \"tomorrow\" or \"yesterday\" can replace the date and are calendar days in the time zone of the time. A length of time from now: \"now\", \"in 2 hours\", \"+1h30m\", \"3 days ago\" (whole weeks, days, hours, minutes, seconds; days go by the calendar in timezone). A Unix timestamp in seconds, \"1618953630\", or in milliseconds from 100000000000 on; write shorter numbers as \"unix 86400\". Or an existing code, \"<t:1618953630:R>\", to see its date and the other styles. A UTC offset, Z, or a name such as Europe/Paris after the time takes precedence over timezone. Without a time of day, 00:00 is used and a note says so. A time without AM or PM is on the 24-hour clock. These are errors: 03/04/2027 (write 2027-03-04, year first; 31/01/2027 has only one reading and is accepted), a date without a four-digit year, days of the week alone such as \"next Friday\", abbreviations such as EST, and ranges such as 9:00-11:00 (if -11:00 is the UTC offset, write 9:00 UTC-11:00). Month names must be in English. Years 1600 to 9998. Fractions of a second are dropped.";
const TIMEZONE: &str = "The time zone that the clock time in datetime is in: an IANA name such as \"America/New_York\" or \"Europe/London\", which includes summer time, or a UTC offset such as \"+05:30\" or \"UTC-5\". Default: UTC. Set it to the time zone of the person who gave the time. Abbreviations such as EST, CST or IST are errors, because they have several meanings. The local time and the examples in the result are also in this zone. The rules are those of the IANA time zone database, release 2026f; changes that countries announced later are not included. It does not change what a Unix timestamp or an existing code means. A time that is skipped when the clocks go forward is an error; of a time that happens twice when they go back, the first one is used, and a note has the code of the second.";
const STYLE: &str = "The style of the main result, code; all 9 styles are in codes anyway. Capitals matter. F (default): Tuesday, April 20, 2021 at 16:20. f: April 20, 2021 at 16:20, also what Discord shows for a code without a letter. D: April 20, 2021. d: 20/04/2021. T: 16:20:30. t: 16:20. S: 20/04/2021, 16:20:30. s: 20/04/2021, 16:20. R: relative time that keeps counting, such as \"in 2 hours\" or \"3 days ago\".";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("datetime").required().describe(DATETIME))
        .param(Param::string("timezone").default("UTC").describe(TIMEZONE))
        .param(Param::enumv("style", core::STYLES).default("F").describe(STYLE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct DiscordTimestamp;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/discord-timestamp",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Make Discord timestamp codes such as <t:1618953630:F> from a date and time",
    skill(
        description = "Make Discord timestamp codes, such as <t:1618953630:F>, from a date and time with its time zone, a time from now, or a Unix timestamp; or read an existing code. In a Discord message each reader sees the code in their own time zone and language. Returns code (paste it into the message as it is, not inside backticks), unix (seconds), utc, local (the same moment in timezone, with its offset), timezone, codes (all 9 styles, each with style, name, code and example) and notes. Read the notes: they say how doubtful input was read. The examples show the moment in timezone, in the format of Discord's documentation; the language and settings of a reader change the format, for example to a 12-hour clock. The example for R is the time from now, rounded. One moment per call: for a start and an end, call it twice.",
        parameters = schema_json()
    ),
)]
impl DiscordTimestamp {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "discord-timestamp", run) {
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
                "datetime": { "type": "string", "description": DATETIME },
                "timezone": { "type": "string", "default": "UTC", "description": TIMEZONE },
                "style": { "type": "string", "enum": ["F", "f", "D", "d", "T", "t", "S", "s", "R"], "default": "F", "description": STYLE }
            },
            "required": ["datetime"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "discord-timestamp", run).map_err(|e| e.to_string())?;
        Ok(serde_json::from_slice::<Value>(&bytes).unwrap()["result"].clone())
    }

    #[test]
    fn response_shape() {
        let r = call(json!({ "datetime": "2021-04-20 16:20:30", "timezone": "America/Chicago", "style": "s" })).unwrap();
        assert_eq!(r["code"], "<t:1618953630:s>");
        assert_eq!(r["unix"], 1618953630);
        assert_eq!(r["utc"], "2021-04-20T21:20:30Z");
        assert_eq!(r["local"], "2021-04-20T16:20:30-05:00");
        assert_eq!(r["timezone"], "America/Chicago");
        assert_eq!(r["notes"], json!([]));
        assert_eq!(r["codes"].as_array().unwrap().len(), 9);
        assert_eq!(
            r["codes"][0],
            json!({ "style": "F", "name": "Full date, short time", "code": "<t:1618953630:F>", "example": "Tuesday, April 20, 2021 at 16:20" })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(DATETIME.contains(&format!("at most {} characters", core::MAX_CHARS)));
        assert!(DATETIME.contains(&format!("Years {} to {}", core::MIN_YEAR, core::MAX_YEAR)));
        // `date -u -d ... +%s` (GNU coreutils)
        for (input, unix) in [
            ("2027-03-10 14:00", 1804687200),
            ("2027-03-10T14:00:30-05:00", 1804705230),
            ("10 March 2027 2:00 PM", 1804687200),
            ("March 10, 2027 at 2pm", 1804687200),
            ("1618953630", 1618953630),
            ("unix 86400", 86400),
            ("<t:1618953630:R>", 1618953630),
        ] {
            assert!(DATETIME.contains(input), "{input}");
            assert_eq!(call(json!({ "datetime": input })).unwrap()["unix"], unix, "{input}");
        }
        assert_eq!(call(json!({ "datetime": "31/01/2027" })).unwrap()["utc"], "2027-01-31T00:00:00Z");
        for input in ["03/04/2027", "10 March 14:00", "next Friday", "2027-03-10 14:00 EST", "2027-03-10 14:00 to 15:00", "2027-03-10 9:00-11:00"] {
            assert!(call(json!({ "datetime": input })).is_err(), "{input}");
        }
        for input in ["now", "in 2 hours", "+1h30m", "3 days ago", "today", "tomorrow", "yesterday"] {
            assert!(DATETIME.contains(input), "{input}");
            assert!(call(json!({ "datetime": input })).is_ok(), "{input}");
        }
        let r = call(json!({ "datetime": "2021-04-20 16:20:30" })).unwrap();
        for c in r["codes"].as_array().unwrap().iter().filter(|c| c["style"] != "R") {
            assert!(STYLE.contains(&format!("{}: {}", c["style"].as_str().unwrap(), c["example"].as_str().unwrap()).replace("F: ", "F (default): ")), "{c}");
        }
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        assert_eq!(call(json!({ "datetime": 1618953630, "timezone": null, "style": null })).unwrap()["code"], "<t:1618953630:F>");
        assert_eq!(call(json!({ "datetime": 1618953630.0 })).unwrap()["unix"], 1618953630);
        assert!(call(json!({ "datetime": 1e300 })).unwrap_err().contains("longer than 200 characters"));
        assert!(call(json!({ "datetime": ["2027-03-10"] })).unwrap_err().contains("must be one text"));
        assert!(call(json!({ "date": "x" })).unwrap_err().contains("unknown field `date`"));
        assert!(call(json!({})).unwrap_err().contains("missing field `datetime`"));
        assert!(call(json!({ "datetime": "now", "style": "x" })).unwrap_err().contains("F, f, D"));
    }

    #[test]
    fn now_is_after_this_was_written() {
        assert!(call(json!({ "datetime": "now" })).unwrap()["unix"].as_i64().unwrap() > 1_798_000_000);
    }
}
