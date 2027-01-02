//! gizza-ai/time-duration-calculator: sums of durations, time between clock times, and a
//! clock time plus or minus a duration. The logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_time_duration_calculator_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    expression: String,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    colon_format: Option<String>,
}

#[derive(Serialize)]
struct Resp {
    /// duration, time_between or clock_time
    kind: &'static str,
    result: String,
    #[serde(flatten)]
    details: Details,
    items: Vec<Item>,
    notes: Vec<String>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Details {
    Duration { text: String, decimal_hours: f64, total_minutes: f64, total_seconds: f64 },
    Clock { clock_12_hour: String, day_shift: i64, day: String, moved_by: String, moved_by_seconds: f64 },
}

#[derive(Serialize)]
struct Item {
    sign: char,
    input: String,
    read_as: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    seconds: Option<f64>,
}

fn number(q: &core::Q, places: u32) -> f64 {
    core::decimal(q, places).parse().unwrap_or(0.0)
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let answer = (|| {
        let mode = core::Mode::read(a.mode.as_deref().unwrap_or(""))?;
        let format = core::Format::read(a.colon_format.as_deref().unwrap_or(""))?;
        core::calculate(&a.expression, mode, format)
    })()
    .map_err(SkillError::InvalidArgs)?;
    let (kind, result, details) = match &answer.outcome {
        core::Outcome::Duration { seconds, between } => (
            if *between { "time_between" } else { "duration" },
            core::hms(seconds),
            Details::Duration {
                text: core::words(seconds),
                decimal_hours: number(&(seconds / core::Q::from_integer(3600.into())), 6),
                total_minutes: number(&(seconds / core::Q::from_integer(60.into())), 6),
                total_seconds: number(seconds, 3),
            },
        ),
        core::Outcome::Clock { time, days, added } => (
            "clock_time",
            core::clock(*time),
            Details::Clock { clock_12_hour: core::clock_12(*time), day_shift: *days, day: core::day(*days), moved_by: core::hms(added), moved_by_seconds: number(added, 3) },
        ),
    };
    let items = answer.items.into_iter().map(|i| Item { sign: i.sign, input: i.input, read_as: i.read_as, seconds: i.seconds.map(|s| number(&s, 3)) }).collect();
    Ok(Resp { kind, result, details, items, notes: answer.notes })
}

const EXPRESSION: &str = "What to calculate. Three kinds: (1) durations with + - × ÷ (also * x /), such as \"7:45 + 8:30 - 0:30\" or \"2:30 × 3\", or a list to add up, separated by commas or one per line; × and ÷ go before + and -; multiply or divide only by a plain number. (2) The time between two clock times: \"9:15 PM to 6:40 AM\" or \"9:00-17:30\"; an end earlier than the start is on the next day; breaks can follow: \"9:00 to 17:30 - 30 min\". (3) A clock time plus or minus durations: \"22:30 + 3 h 45 min\" or \"2 h + 9 PM\" (one line). Durations: 1:30 (h:mm, see colon_format), 1:23:45, 2h 15m, 90 min, 1 h 30 min and 15 s, 1.5 h, 7h45, 1 day, 2 weeks (a day is 24 hours, a week 7 days); they can pass 24 hours. A number with a point and no unit is decimal hours: 1.30 is 1 h 18 min, not 1:30. A whole number without a unit is an error. Clock times: 17:30, 1730, 9 PM, 7.45pm, noon, midnight; 12 AM is midnight, 12 PM noon; 0:00 to 23:59, and 24:00 as the end of a range. Write \"to\" for a range and spaces around \"-\" to subtract a duration. \"5:30 PM - 9:00 AM\", \"1730 - 0900\" and \"22:00-06:00\" are errors, as they can be a range to the next day or a subtraction: write the start first, with \"to\" (\"9:00 AM to 5:30 PM\"). \"9:00 to 5:00\" is an error too (add AM/PM or write 17:00). A day name is accepted only at the start of a line (\"Mon 9:00-17:30\") and not used. Not accepted: brackets, decimal commas and thousands separators (1,5 h), dates, time zones, labels and other words. At most 20,000 characters, 1000 values, 50 signs × and ÷, 15 characters per number, and 1,000,000,000,000 seconds.";
const MODE: &str = "auto (default) finds out from the text what to calculate. durations: every value is a duration and every \"-\" subtracts. between: the time between clock times, so every row needs a range such as 9:00 - 17:30. clock: the first value, or the only one with am, pm, noon or midnight, is a clock time and the rest are durations. In auto, \"9:00-17:30\" (no spaces) is a range if the second time is later; with spaces it is one only if the second time is later and at least one such end is 12:00 or later, or the text has other ranges. Two times with am/pm or 4 digits (9am-5pm, 0900 - 1730) are a range if the second is later, and an error if it is earlier; in between, an earlier second time is on the next day, but if both times are from 1:00 to 12:59 you are asked to write am, pm or 24-hour times. A first time of 12:00 or later with a colon, followed only by values with units (22:30 + 3 h), is a clock time; 22:30 + 3:45 is a sum of durations. Notes in the result say how it was read and give the other reading.";
const COLON_FORMAT: &str = "What a duration with one colon means: h:mm (default), so 1:30 is 1 hour 30 minutes, or mm:ss, so 1:30 is 1 minute 30 seconds. 1:23:45 is always h:mm:ss. Clock times do not depend on it.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("expression").required().describe(EXPRESSION))
        .param(Param::enumv("mode", core::Mode::KEYS).default("auto").describe(MODE))
        .param(Param::enumv("colon_format", core::Format::KEYS).default("h:mm").describe(COLON_FORMAT))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/time-duration-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Add, subtract, multiply and divide durations, and get the time between clock times or a clock time plus a duration.",
    skill(
        description = "Calculate with durations and clock times. Adds, subtracts, multiplies and divides durations (\"7:45 + 8:30 + 6:50\" gives 23:05:00 = 23.083333 hours), gives the time between two clock times, also over midnight (\"9:15 PM to 6:40 AM\" gives 9:25:00), and moves a clock time by a duration (\"22:30 + 3 h 45 min\" gives 02:15 the next day). A duration comes back as h:mm:ss in result, with decimal_hours, total_minutes and total_seconds (rounded to 6, 6 and 3 decimals); a negative one keeps its sign. A clock time comes back in 24-hour and 12-hour form with day_shift. items show how each part was read, and notes name the reading that was used where the text has two: check them, and show the user those that matter. It does not know dates, time zones, summer time (clock changes) or pay.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "time-duration-calculator", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn call(body: Value) -> Result<Value, String> {
        let args: Args = serde_json::from_value(body).map_err(|e| e.to_string())?;
        run(args).map(|r| serde_json::to_value(r).unwrap()).map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn schema() {
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(schema["additionalProperties"], json!(false));
        assert_eq!(schema["required"], json!(["expression"]));
        assert_eq!(schema["properties"]["mode"]["enum"], json!(["auto", "durations", "between", "clock"]));
        assert_eq!(schema["properties"]["mode"]["default"], json!("auto"));
        assert_eq!(schema["properties"]["colon_format"]["enum"], json!(["h:mm", "mm:ss"]));
        assert_eq!(schema["properties"]["colon_format"]["default"], json!("h:mm"));
    }

    // Values of the order for this tool
    #[test]
    fn results() {
        let r = call(json!({ "expression": "7:45, 8:30, 6:50" })).unwrap();
        assert_eq!((&r["kind"], &r["result"], &r["text"]), (&json!("duration"), &json!("23:05:00"), &json!("23 h 5 min")));
        assert_eq!((&r["decimal_hours"], &r["total_minutes"], &r["total_seconds"]), (&json!(23.083333), &json!(1385.0), &json!(83100.0)));
        assert_eq!(r["items"][1], json!({ "sign": "+", "input": "8:30", "read_as": "8 h 30 min", "seconds": 30600.0 }));
        let r = call(json!({ "expression": "9:15 PM to 6:40 AM", "mode": "between" })).unwrap();
        assert_eq!((&r["kind"], &r["result"]), (&json!("time_between"), &json!("9:25:00")));
        let r = call(json!({ "expression": "22:30 + 3 h 45 min", "mode": null })).unwrap();
        assert_eq!((&r["kind"], &r["result"], &r["clock_12_hour"], &r["day_shift"], &r["day"]), (&json!("clock_time"), &json!("02:15"), &json!("2:15 AM"), &json!(1), &json!("the next day")));
        let r = call(json!({ "expression": "1:30", "colon_format": "mm:ss" })).unwrap();
        assert_eq!(r["total_seconds"], json!(90.0));
    }

    // Every form and error that the descriptions promise
    #[test]
    fn described() {
        for e in ["7:45 + 8:30 - 0:30", "9:00 to 17:30 - 30 min", "1 day", "2 h + 9 PM", "1 h 30 min and 15 s", "2 weeks", "Mon 9:00-17:30", "9am-5pm", "0900 - 1730", "9:00 AM to 5:30 PM", "1730 to 7.45pm", "18:00 to 24:00", "2:30 * 3", "2:30 x 3", "2:30 / 3"] {
            assert!(call(json!({ "expression": e })).is_ok(), "{e}");
        }
        for e in ["90", "9:00 to 5:00", "22:00-06:00", "5:30 PM - 9:00 AM", "1730 - 0900", "total: 1:30", "(1:30)", "1,5 h", "24:00 + 1 h"] {
            assert!(call(json!({ "expression": e, "mode": if e.starts_with("24") { "clock" } else { "auto" } })).is_err(), "{e}");
        }
        for (e, kind) in [("22:30 + 3 h", "clock_time"), ("22:30 + 3:45", "duration"), ("9:00-11:30", "time_between"), ("9:00 - 11:30", "duration"), ("9:00 - 12:00", "time_between")] {
            assert_eq!(call(json!({ "expression": e })).unwrap()["kind"], json!(kind), "{e}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "missing field `expression`"),
            (json!({ "expression": "1:30", "unit": "h" }), "unknown field `unit`"),
            (json!({ "expression": "1:30", "mode": "sum" }), "Use auto, durations, between or clock."),
            (json!({ "expression": "1:30", "colon_format": "ss" }), "Use h:mm or mm:ss."),
            (json!({ "expression": "" }), "nothing to calculate"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
