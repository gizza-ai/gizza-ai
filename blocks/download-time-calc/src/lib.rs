//! gizza-ai/download-time-calc: transfer time, speed or size from the other two.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_download_time_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    size: String,
    #[serde(default, deserialize_with = "text")]
    speed: String,
    #[serde(default, deserialize_with = "text")]
    time: String,
}

/// A bare number reaches core as text, so that it gets the advice to add a unit.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("size, speed and time must be text with a unit, such as \"50 GB\", \"100 Mbit/s\" and \"1 h 30 min\"")),
    }
}

#[derive(Serialize)]
#[serde(untagged)]
enum Resp {
    One(One),
    Table { size: String, size_bytes: f64, times: Vec<Row>, notes: Vec<String> },
}

#[derive(Serialize)]
struct Row {
    speed: String,
    time: String,
    seconds: f64,
}

#[derive(Serialize)]
struct One {
    solved_for: &'static str,
    answer: String,
    size: String,
    speed: String,
    time: String,
    calculation: String,
    seconds: f64,
    size_bytes: f64,
    size_bits: f64,
    speed_bits_per_second: f64,
    speed_bytes_per_second: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    fits: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    check: Option<String>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let o = match core::answer_for(&a.size, &a.speed, &a.time).map_err(SkillError::InvalidArgs)? {
        core::Answer::One(o) => o,
        core::Answer::Table(t) => {
            let times = t.rows.into_iter().map(|(speed, time, seconds)| Row { speed, time, seconds }).collect();
            return Ok(Resp::Table { size: t.size, size_bytes: t.size_bytes, times, notes: t.notes });
        }
    };
    Ok(Resp::One(One {
        solved_for: o.solved_for.name(),
        answer: o.answer,
        size: o.size,
        speed: o.speed,
        time: o.time,
        calculation: o.calculation,
        seconds: o.seconds,
        size_bytes: o.size_bytes,
        size_bits: o.size_bits,
        speed_bits_per_second: o.bits_per_second,
        speed_bytes_per_second: o.bytes_per_second,
        fits: o.fits,
        check: o.check,
        notes: o.notes,
    }))
}

const SIZE: &str = "File size or amount of data with its unit, such as \"50 GB\", \"700 MB\", \"50 GiB\" or \"400 Mbit\", from 1 bit to 1000 EB. Leave it out to calculate it. With only a size, the result is a list of times at common line speeds. kB, MB, GB, TB, PB, EB are powers of 1000; KiB, MiB, GiB, TiB, PiB, EiB are powers of 1024. Windows writes GB for GiB, so give a size read in Windows as GiB. A capital B is bytes; \"50 gb\" and \"50 gigs\" are read as bytes, \"50 Gb\" as gigabits, each with a note. A number without a unit is an error. One value, at most 60 characters, no other words.";
const SPEED: &str = "Transfer speed with its unit, such as \"100 Mbit/s\", \"100 Mbps\", \"10 MB/s\", \"50 MiB/s\" or \"2 TB/day\" (/s, /min, /h or /day), from 1 bit/s to 1 Ebit/s. Leave it out to calculate it. Internet plans are sold in Mbit/s (bits), file copies show MB/s (bytes), a factor of 8. \"100 mbps\", \"100 mb/s\" and \"100 megs\" are read as megabits per second, with a note. Errors: a number without a unit, all capitals (\"100 MBPS\"), and a plan with two speeds (\"100/20\" is down and up: give the one that is needed). One value, at most 60 characters, no other words.";
const TIME: &str = "Time available or taken, such as \"1 h 30 min\", \"90 min\", \"45 s\", \"2 days\", \"1h30\" or \"1:30:00\", from 1 ms to 36,500 days. Leave it out to calculate it; with size and speed as well, the result says if the transfer fits in this time. \"1:30\" is read as 1 h 30 min, with a note; write \"1:30 min\" or \"1 min 30 s\" for minutes and seconds. \"1.30 h\" is decimal hours (1 h 18 min). Weeks are fine; months and years are an error, as is a number without a unit. One value, at most 60 characters.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("size").default("").describe(SIZE))
        .param(Param::string("speed").default("").describe(SPEED))
        .param(Param::string("time").default("").describe(TIME))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/download-time-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Work out how long a download, upload or backup takes, or the speed or size from the other two.",
    skill(
        description = "Calculate how long a download, upload, copy or backup takes from the size and the speed, the speed needed to move a size in a given time, or the amount moved in a time. Give two of size, speed and time, each as text with its unit; the third is calculated exactly (size = speed × time, 1 byte = 8 bits). With all three, the time is calculated and fits and check say if it fits in the time given. With only a size, the result is a list of times from 10 Mbit/s to 10 Gbit/s. Example: size=\"50 GB\", speed=\"100 Mbit/s\" gives 1 h 6 min 40 s. Example: size=\"2 TB\", time=\"8 h\" gives the speed needed. The result has answer, size and speed in bits and bytes, the calculation, plain numbers (seconds, size_bytes, speed_bits_per_second) and notes. Show the notes: they say which reading was used if an input had two meanings, with the answer for the other one. The result is the time at full speed; real transfers usually take longer. It does not measure a connection, and does not cover data prices or compression.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "download-time-calc", run) {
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
        for name in ["size", "speed", "time"] {
            assert_eq!(schema["properties"][name]["type"], json!("string"));
            assert_eq!(schema["properties"][name]["default"], json!(""));
        }
        assert!(schema.get("required").is_none_or(|r| r == &json!([])));
    }

    // Every form that the descriptions promise
    #[test]
    fn described_forms() {
        for size in ["50 GB", "700 MB", "50 GiB", "400 Mbit", "50 gb", "50 gigs", "50 Gb"] {
            assert!(call(json!({ "size": size, "speed": "100 Mbit/s" })).is_ok(), "{size}");
        }
        for speed in ["100 Mbit/s", "100 Mbps", "10 MB/s", "50 MiB/s", "2 TB/day", "100 mbps", "100 mb/s", "100 megs"] {
            assert!(call(json!({ "size": "50 GB", "speed": speed })).is_ok(), "{speed}");
        }
        for time in ["1 h 30 min", "90 min", "45 s", "2 days", "1h30", "1:30:00", "1:30", "1:30 min", "1 min 30 s", "1.30 h", "1 week"] {
            assert!(call(json!({ "size": "50 GB", "time": time })).is_ok(), "{time}");
        }
    }

    // Value of the order for this tool
    #[test]
    fn response() {
        for time in [json!(null), json!("")] {
            let r = call(json!({ "size": "50 GiB", "speed": "100 Mbit/s", "time": time })).unwrap();
            assert_eq!((&r["solved_for"], &r["answer"], &r["seconds"]), (&json!("time"), &json!("about 1 h 11 min 35 s"), &json!(4294.967296)));
            assert_eq!((&r["size_bytes"], &r["speed_bytes_per_second"]), (&json!(53687091200.0), &json!(12500000.0)));
        }
    }

    #[test]
    fn one_and_three() {
        let r = call(json!({ "size": "50 GB" })).unwrap();
        assert_eq!(r["times"][3], json!({ "speed": "100 Mbit/s", "time": "1 h 6 min 40 s", "seconds": 4000.0 }));
        let r = call(json!({ "size": "50 GB", "speed": "100 Mbit/s", "time": "1 h" })).unwrap();
        assert_eq!((&r["answer"], &r["fits"]), (&json!("1 h 6 min 40 s"), &json!(false)));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "Fill in two"),
            (json!({ "size": 50, "speed": "100 Mbit/s" }), "has no unit"),
            (json!({ "size": ["50 GB"], "speed": "100 Mbit/s" }), "must be text with a unit"),
            (json!({ "size": "50 GB", "speed": "100 Mbit/s", "overhead": 10 }), "unknown field `overhead`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
