//! gizza-ai/sleep-cycle-calc: bedtimes or wake-up times around whole sleep cycles.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_sleep_cycle_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    wake_time: String,
    #[serde(default, deserialize_with = "text")]
    bedtime: String,
    #[serde(default, deserialize_with = "text")]
    cycle_length: String,
    #[serde(default, deserialize_with = "text")]
    fall_asleep: String,
}

/// A bare number reaches core as text, where it gets the same checks.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => {
            let n = n.to_string();
            Ok(n.strip_suffix(".0").unwrap_or(&n).to_string())
        }
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every argument is one text, such as wake_time=\"6:30 AM\" or cycle_length=\"90 min\"")),
    }
}

#[derive(Serialize)]
struct Choice {
    cycles: i32,
    time_24h: String,
    time_12h: String,
    day: &'static str,
    day_shift: i32,
    asleep: String,
    minutes_asleep: i32,
    hours_asleep: f64,
    seven_hours_or_more: bool,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    given: &'static str,
    given_24h: String,
    given_12h: String,
    /// What the times in `options` are.
    options_are: &'static str,
    options: Vec<Choice>,
    cycle_minutes: i32,
    fall_asleep_minutes: i32,
    notes: Vec<String>,
    about: &'static str,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let input = core::Input { wake_time: &a.wake_time, bedtime: &a.bedtime, cycle_length: &a.cycle_length, fall_asleep: &a.fall_asleep };
    let r = core::calculate(&input).map_err(SkillError::InvalidArgs)?;
    let (given, options_are) = match r.given {
        core::Kind::Wake => ("wake_time", "bedtimes"),
        core::Kind::Bed => ("bedtime", "wake_times"),
    };
    Ok(Resp {
        summary: r.summary,
        given,
        given_24h: core::clock_24(r.time),
        given_12h: core::clock_12(r.time),
        options_are,
        options: r
            .choices
            .iter()
            .map(|c| Choice {
                cycles: c.cycles,
                time_24h: core::clock_24(c.time),
                time_12h: core::clock_12(c.time),
                day: c.day,
                day_shift: c.day_shift,
                asleep: core::hours(c.minutes_asleep),
                minutes_asleep: c.minutes_asleep,
                hours_asleep: (f64::from(c.minutes_asleep) / 60.0 * 100.0).round() / 100.0,
                seven_hours_or_more: c.enough,
            })
            .collect(),
        cycle_minutes: r.cycle,
        fall_asleep_minutes: r.fall_asleep,
        notes: r.notes,
        about: core::ABOUT,
    })
}

const WAKE_TIME: &str = "The time to wake up, to get bedtimes. Give wake_time or bedtime, not both. One time of day: \"6:30 AM\", \"18:30\", \"0630\", \"18h30\", \"6.30 am\", \"7 PM\", \"noon\" or \"midnight\" (12 AM is midnight). Without AM or PM, 1:00 to 11:59 is read as the morning, with a note, and 12:00 to 12:59 is an error. A zero in front (\"06:30\") or \"hrs\" after it (\"0630 hrs\", \"18:30 h\") means the 24-hour form. A time zone abbreviation (\"6:30 AM EST\") is not used and seconds are left out, both with a note. \"now\", dates and other words are errors. At most 40 characters.";
const BEDTIME: &str = "The time you go to bed, to get wake-up times. Give bedtime or wake_time, not both. Same forms as wake_time: \"11 PM\", \"23:00\", \"2300\". Without AM or PM, 7:00 to 11:59 is read as the evening and 1:00 to 4:59 as the night, both with a note; 5:00 to 6:59 and 12:00 to 12:59 are errors, so add AM or PM. A zero in front (\"09:30\") means the 24-hour form, so the morning. This tool has no clock: for \"now\" give the user's current local time with AM or PM, such as \"10:05 AM\".";
const CYCLE: &str = "Length of one sleep cycle, from 70 to 120 minutes, in whole minutes: \"90\", \"90 min\", \"5400 s\", \"1.5 h\" or \"1 h 30 min\". A number without a unit is in minutes, but up to 2 it is in hours (\"1.5\" is 90 minutes, with a note). \"1.30\" and \"1.30 h\" are errors: they can be 1.3 hours or 1 h 30 min. The default of 90 minutes is an average, not a fact about one person.";
const FALL_ASLEEP: &str = "Time it takes to fall asleep, from 0 to 60 minutes, in whole minutes: \"15\", \"20 min\" or \"0.25 h\". A number without a unit is in minutes, so \"0.25\" is an error. The default is 15 minutes; 10 to 20 is usual.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("wake_time").describe(WAKE_TIME))
        .param(Param::string("bedtime").describe(BEDTIME))
        .param(Param::string("cycle_length").default("90 min").describe(CYCLE))
        .param(Param::string("fall_asleep").default("15 min").describe(FALL_ASLEEP))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/sleep-cycle-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate bedtimes from a wake-up time, or wake-up times from a bedtime, for 3 to 6 whole sleep cycles.",
    skill(
        description = "Sleep calculator: from a wake-up time it gives the bedtimes for 3, 4, 5 and 6 whole sleep cycles, and from a bedtime the wake-up times. Each option has the time in 24-hour and 12-hour form, the day (the evening before, the same day, the next day), the hours asleep and a mark for 7 hours or more. Example: wake_time=\"6:30 AM\" gives bedtimes 21:15 (6 cycles, 9 h), 22:45 (5, 7 h 30 min), 00:15 (4, 6 h) and 01:45 (3, 4 h 30 min). Example: bedtime=\"23:00\" gives wake-up times 03:45, 05:15, 06:45 and 08:15. Bedtime is when the person goes to bed; the time to fall asleep (15 minutes unless given) is added. Give exactly one of wake_time and bedtime, always with its name: a value without a name is an error, because neither is required. The tool has no clock, so give the current local time with AM or PM if the user says \"now\". Show the notes, which say how a time without AM or PM was read, and the line in about: cycle lengths are averages, so these times are estimates and no promise of feeling rested. It knows no dates, so it does not count a change to or from summer time in that night. Not for sleep disorders, children, naps or shift plans.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "sleep-cycle-calc", run) {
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
        assert_eq!(schema["properties"]["cycle_length"]["default"], json!("90 min"));
        assert_eq!(schema["properties"]["fall_asleep"]["default"], json!("15 min"));
        for p in schema["properties"].as_object().unwrap().values() {
            assert!(p["description"].as_str().is_some_and(|d| !d.is_empty()));
        }
        // The shared CLI fills only required options with a bare value, so this tool takes none.
        // If one becomes required, the sentence in the description is wrong.
        let manifest: Value = serde_json::from_str(include_str!("../manifest.json")).unwrap();
        assert!(schema["required"].as_array().is_none_or(|r| r.is_empty()));
        assert!(manifest["tool"]["description"].as_str().unwrap().contains("a value without a name is an error, because neither is required"));
        // The defaults in the schema are the ones that core uses.
        let with = call(json!({ "wake_time": "6:30 AM", "cycle_length": "90 min", "fall_asleep": "15 min" }));
        assert_eq!(with, call(json!({ "wake_time": "6:30 AM" })));
    }

    // The values of the examples come from the order for this tool.
    #[test]
    fn results() {
        let r = call(json!({ "wake_time": "6:30 AM", "bedtime": null })).unwrap();
        assert_eq!(r["options"][1], json!({ "cycles": 5, "time_24h": "22:45", "time_12h": "10:45 PM", "day": "the evening before", "day_shift": -1, "asleep": "7 h 30 min", "minutes_asleep": 450, "hours_asleep": 7.5, "seven_hours_or_more": true }));
        assert_eq!((&r["options_are"], &r["given_24h"]), (&json!("bedtimes"), &json!("06:30")));
        let r = call(json!({ "bedtime": 2300, "cycle_length": 1.5, "fall_asleep": 15.0 })).unwrap();
        let times: Vec<&Value> = r["options"].as_array().unwrap().iter().map(|o| &o["time_24h"]).collect();
        assert_eq!(times, ["03:45", "05:15", "06:45", "08:15"]);
        assert_eq!(r["cycle_minutes"], json!(90));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({ "wake_time": ["6:30"] }), "every argument is one text"),
            (json!({ "wake": "6:30" }), "unknown field `wake`"),
            (json!({}), "Give the time to wake up"),
            (json!({ "wake_time": 6.3 }), "is not one time of day"),
            (json!({ "bedtime": "now" }), "has no clock"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }

    /// The list of slowest inputs for the speed check: each must be accepted.
    #[test]
    fn largest_inputs_are_accepted() {
        let inputs: Vec<Value> = serde_json::from_str(include_str!("testdata/worst.json")).unwrap();
        assert_eq!(inputs.len(), 3);
        for input in inputs {
            assert!(call(input.clone()).is_ok(), "{input}");
        }
        // Spaces around a value do not count towards the 40 characters.
        assert!(call(json!({ "wake_time": format!("{}6:30 AM", " ".repeat(90_000)) })).is_ok());
    }
}
