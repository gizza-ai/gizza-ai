//! gizza-ai/uptime-calculator: availability to allowed downtime and back, in series and in parallel.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_uptime_calculator_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    mode: String,
    #[serde(deserialize_with = "text")]
    value: String,
    #[serde(default, deserialize_with = "text")]
    period: String,
    #[serde(default, deserialize_with = "text")]
    month_days: String,
    #[serde(default, deserialize_with = "text")]
    year_days: String,
}

/// A bare number reaches core as text, so 99.9 and 365.25 stay exact.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string().trim_end_matches(".0").to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every argument is one text or number; write several availabilities as one text, such as \"99.9%; 99.95%\"")),
    }
}

#[derive(Serialize)]
struct Row {
    period: String,
    length: String,
    downtime: String,
    downtime_seconds: f64,
}

impl From<core::Row> for Row {
    fn from(r: core::Row) -> Self {
        Row { period: r.period, length: r.length, downtime: r.downtime, downtime_seconds: r.downtime_seconds }
    }
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    availability_percent: String,
    unavailability_percent: String,
    #[serde(flatten)]
    chosen: Row,
    downtime_per: Vec<Row>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    components_percent: Vec<String>,
    calculation: String,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::calculate(&a.mode, &a.value, &a.period, &a.month_days, &a.year_days).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        summary: r.summary,
        availability_percent: r.availability_percent,
        unavailability_percent: r.unavailability_percent,
        chosen: r.chosen.into(),
        downtime_per: r.rows.into_iter().map(Row::from).collect(),
        components_percent: r.components,
        calculation: r.calculation,
        notes: r.notes,
    })
}

const MODE: &str = "What to calculate. availability-to-downtime (the default): the downtime that one availability allows. downtime-to-availability: the percentage that follows from a downtime in the period. series: several components that must all work (the product of the availabilities). parallel: redundant components of which one is enough (1 minus the product of the unavailabilities). Series and parallel assume independent failures. For a system with both, calculate the parallel part first and use its result in series.";
const VALUE: &str = "For availability-to-downtime, one availability: \"99.9%\", \"99,9 %\", \"0.999\", \"three nines\", \"4 nines\" or \"four and a half nines\" (99.995%; one to twelve nines). Without a % sign, a number of 1 or less is a fraction (0.999 = 99.9%, 1 = 100%) and a number above 1 a percentage; a note says which. From 0% to 100%, with at most 12 decimals. For series and parallel, two or more of these, separated by a semicolon, a line break, or a comma with a space: \"99.9%; 99.95%\". Equal ones: \"2 x 99%\" (with the % sign). A comma between two digits is a decimal mark (\"99,95\" is one number), unless the number also has a point (\"99.9,99.95\" is two). At most 100 components in series and 20 in parallel; no names. For downtime-to-availability, one downtime: \"43m12s\", \"4h\", \"90 min\", \"1 day 2 hours\", \"1:30\" (hours and minutes, with a note) or \"0:43:12\" (hours, minutes, seconds). Units: w, d, h, m or min, s, ms; a number without a unit is an error, except 0; the largest unit first, each once; at most 6 decimals, in the last part only. Add up separate outages first. At most 5000 characters.";
const PERIOD: &str = "The period of the main answer, and for downtime-to-availability the period in which the downtime happened: day, week, month (the default), year, or a length such as \"90 days\" or \"12 hours\" (1 second to 3660 days). \"3m\", \"3 months\" and \"quarter\" are errors: write the days. The downtime per day, week, month and year is always in the result too.";
const MONTH: &str = "Days in a month, from 28 to 31, with at most 6 decimals. The default is 30; use 30.4375 for the average month (365.25 / 12).";
const YEAR: &str = "Days in a year, from 365 to 366, with at most 6 decimals. The default is 365; use 365.25 for the average year or 366 for a leap year.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("value").required().describe(VALUE))
        .param(Param::enumv("mode", core::MODES).default(core::MODES[0]).describe(MODE))
        .param(Param::string("period").default("month").describe(PERIOD))
        .param(Param::number("month_days").default(30.0).min(28.0).max(31.0).describe(MONTH))
        .param(Param::number("year_days").default(365.0).min(365.0).max(366.0).describe(YEAR))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/uptime-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert an availability such as 99.9% to allowed downtime and back, and combine services in series or parallel.",
    skill(
        description = "Convert an availability (uptime or SLA percentage) to the allowed downtime per day, week, month and year, convert a downtime back to a percentage, or combine the availability of components in series or in parallel. Example: value=\"99.9%\" gives 43 min 12 s in a month of 30 days and 8 h 45 min 36 s in a year of 365 days. Example: mode=\"downtime-to-availability\", value=\"4h\", period=\"month\" gives 99.444444%. Example: mode=\"series\", value=\"99.9%; 99.95%\" gives 99.85005%. Example: mode=\"parallel\", value=\"2 x 99%\" gives 99.99%. The lengths of a month (30 days) and a year (365 days) are conventions: say which were used, and set month_days or year_days if a contract uses others. availability_percent is exact up to 12 decimals, otherwise rounded down; times are rounded down to milliseconds or 4 digits if they have more decimals. Show the notes: they say how an ambiguous input was read. It does not cover the service credits of a provider, MTBF and MTTR, or measuring uptime.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "uptime-calculator", run) {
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
        assert_eq!(schema["required"], json!(["value"]));
        assert_eq!(schema["properties"]["mode"]["enum"], json!(core::MODES));
        assert_eq!(schema["properties"]["period"]["default"], json!("month"));
        assert_eq!(schema["properties"]["month_days"]["default"], json!(30.0));
        assert_eq!(schema["properties"]["year_days"]["maximum"], json!(366));
    }

    // Values of the order for this tool
    #[test]
    fn results() {
        let r = call(json!({ "value": "99.9%" })).unwrap();
        assert_eq!((&r["downtime"], &r["downtime_seconds"], &r["length"]), (&json!("43 min 12 s"), &json!(2592.0), &json!("30 days")));
        assert_eq!(r["downtime_per"][3], json!({ "period": "year", "length": "365 days", "downtime": "8 h 45 min 36 s", "downtime_seconds": 31536.0 }));
        assert!(r.get("components_percent").is_none());
        let r = call(json!({ "value": 99.9, "period": "year", "month_days": 30.0, "year_days": 365.25 })).unwrap();
        assert_eq!(r["downtime"], json!("8 h 45 min 57.6 s"));
        let r = call(json!({ "value": "2 x 99%", "mode": "parallel", "period": null })).unwrap();
        assert_eq!((&r["availability_percent"], &r["components_percent"]), (&json!("99.99"), &json!(["99", "99"])));
    }

    // Every form and every error that the descriptions promise
    #[test]
    fn described_forms() {
        for value in ["99.9%", "99,9 %", "0.999", "three nines", "4 nines", "four and a half nines", "twelve nines"] {
            assert!(call(json!({ "value": value })).is_ok(), "{value}");
        }
        for value in ["99.9%; 99.95%", "99.9%\n99.95%", "99.9%, 99.95%", "2 x 99%", "99.9,99.95"] {
            assert!(call(json!({ "value": value, "mode": "series" })).is_ok(), "{value}");
        }
        for value in ["43m12s", "4h", "90 min", "1 day 2 hours", "1:30", "0:43:12", "0", "1 w", "5 ms"] {
            assert!(call(json!({ "value": value, "mode": "downtime-to-availability" })).is_ok(), "{value}");
        }
        for period in ["day", "week", "month", "year", "90 days", "12 hours"] {
            assert!(call(json!({ "value": 99.9, "period": period })).is_ok(), "{period}");
        }
        for period in ["3m", "3 months", "quarter"] {
            assert!(call(json!({ "value": 99.9, "period": period })).is_err(), "{period}");
        }
        assert!(call(json!({ "value": "99.9%", "month_days": 30.4375, "year_days": 366 })).is_ok());
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "missing field `value`"),
            (json!({ "value": [99.9, 99.95] }), "every argument is one text"),
            (json!({ "value": "99.9%", "sla": 1 }), "unknown field `sla`"),
            (json!({ "value": 90, "mode": "downtime-to-availability" }), "has no unit"),
            (json!({ "value": 101 }), "above 100"),
            (json!({ "value": 99.9, "month_days": 27 }), "from 28 to 31"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
