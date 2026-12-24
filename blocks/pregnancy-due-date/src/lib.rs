//! gizza-ai/pregnancy-due-date: due date, gestational age and trimester. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_pregnancy_due_date_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    date: String,
    #[serde(default, deserialize_with = "text")]
    method: String,
    #[serde(default, deserialize_with = "text")]
    cycle_length: String,
    #[serde(default, deserialize_with = "text")]
    as_of: String,
}

/// Agents often send "28" instead of 28, or null for a default.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        // 28.0 is 28.
        Value::Number(n) => Ok(n.as_f64().filter(|f| n.is_f64() && f.fract() == 0.0).map_or(n.to_string(), |f| f.to_string())),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text or a number, such as \"2026-09-16\" or 28")),
    }
}

#[derive(Serialize)]
struct Age {
    weeks: i64,
    days: i64,
    total_days: i64,
    text: String,
}

#[derive(Serialize)]
struct Resp {
    due_date: String,
    due_weekday: &'static str,
    as_of: String,
    gestational_age: Option<Age>,
    trimester: Option<i64>,
    days_until_due: i64,
    method: &'static str,
    date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    cycle_length: Option<i64>,
    counted_from: String,
    conception_date: String,
    second_trimester_starts: String,
    third_trimester_starts: String,
    early_term_starts: String,
    full_term_starts: String,
    postterm_starts: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

/// The date in UTC: neither the chat nor the CLI knows the time zone of the user.
fn today() -> core::Day {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    core::Day((since.as_secs() / 86_400) as i64)
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let input = core::Input { date: &a.date, method: &a.method, cycle_length: &a.cycle_length, as_of: &a.as_of };
    let e = core::calculate(&input, today()).map_err(SkillError::InvalidArgs)?;
    let mut notes = e.notes;
    if ["", "today"].contains(&a.as_of.trim().to_ascii_lowercase().as_str()) {
        notes.push(format!("as_of is today's date in UTC, {}. If it is another day where the user is, set as_of.", e.as_of.iso()));
    }
    Ok(Resp {
        due_date: e.due_date.iso(),
        due_weekday: e.due_date.weekday(),
        as_of: e.as_of.iso(),
        gestational_age: e.age_days.map(|d| Age { weeks: d / 7, days: d % 7, total_days: d, text: core::age(d) }),
        trimester: e.trimester,
        days_until_due: e.days_until_due,
        method: e.method,
        date: e.date.iso(),
        cycle_length: e.cycle_length,
        counted_from: e.counted_from.iso(),
        conception_date: e.conception.iso(),
        second_trimester_starts: e.second_trimester.iso(),
        third_trimester_starts: e.third_trimester.iso(),
        early_term_starts: e.early_term.iso(),
        full_term_starts: e.full_term.iso(),
        postterm_starts: e.postterm.iso(),
        notes,
    })
}

const DATE: &str = "The date to count from; method says what it is. Best as YYYY-MM-DD, such as 2026-09-16; 16 Sep 2026, 16/09/2026 and 20260916 also work. 03/04/2026 is an error, because it could be 4 March or 3 April. English month names, a year of four digits from 1900 to 2200, no time of day, at most 40 characters.";
const METHOD: &str = "What date is. last_period (default): the FIRST day of the last menstrual period, due 280 days later in a 28-day cycle. conception: the day of conception (ovulation or insemination), due 266 days later; after intercourse, conception can be up to about 5 days later. ivf_day3, ivf_day5, ivf_day6: the day an IVF embryo of that age in days was transferred, fresh or frozen, due 263, 261 or 260 days later. due_date: a due date you already have, for example from an ultrasound scan, to get the gestational age and trimester.";
const CYCLE: &str = "Only for last_period: the usual number of days from the first day of one period to the day before the next, a whole number from 20 to 45. Not the days of bleeding. The due date and the gestational age move by the difference from 28 days; a note also gives the results without this. Leave it at 28 if unknown.";
const AS_OF: &str = "The date to give the gestational age, trimester and days until the due date for, in the same forms as date. Default: today in UTC, which can be a day off from the user's own date, so set it if you know their date.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("date").required().describe(DATE))
        .param(Param::enumv("method", core::METHODS).default("last_period").describe(METHOD))
        .param(Param::integer("cycle_length").default(28).min(core::MIN_CYCLE as f64).max(core::MAX_CYCLE as f64).describe(CYCLE))
        .param(Param::string("as_of").describe(AS_OF))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct PregnancyDueDate;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/pregnancy-due-date",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the due date, gestational age and trimester from the last period, conception or an IVF transfer",
    skill(
        description = "Calculate the estimated due date of a pregnancy, and how far along it is on a given day, from the first day of the last period, the conception date, an IVF embryo transfer or a known due date. Returns due_date and due_weekday, gestational_age on as_of (complete weeks and days, counted from the last period, so about 2 weeks more than the time since conception), trimester (1, 2 or 3), days_until_due (negative after the due date), counted_from (week 0 day 0: the start of the last period in a 28-day cycle), conception_date (an estimate unless entered) and the dates on which the second trimester (14 weeks 0 days), third trimester (28 weeks), early term (37), full term (39) and postterm (42) start. All dates are YYYY-MM-DD. gestational_age and trimester are null if the pregnancy has not started on as_of or started 44 weeks or more before it. Read the notes: they say how the input was read and what to check. Some sources start the second or third trimester up to about a week earlier. This is an estimate, not medical advice: only about 4% of babies are born on the due date, and a due date set by a midwife or doctor, for example after an early ultrasound scan, takes precedence.",
        parameters = schema_json()
    ),
)]
impl PregnancyDueDate {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "pregnancy-due-date", run) {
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
            "properties": {
                "date": { "type": "string", "description": DATE },
                "method": { "type": "string", "enum": ["last_period", "conception", "ivf_day3", "ivf_day5", "ivf_day6", "due_date"], "default": "last_period", "description": METHOD },
                "cycle_length": { "type": "integer", "default": 28, "minimum": 20, "maximum": 45, "description": CYCLE },
                "as_of": { "type": "string", "description": AS_OF }
            },
            "required": ["date"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "pregnancy-due-date", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// 2026-01-01 to 2026-10-08: ajdesigner.com/pregnancy-due-date. The rest: Python's datetime.
    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "date": "2026-01-01", "as_of": "2026-04-09" })).unwrap(),
            json!({
                "due_date": "2026-10-08", "due_weekday": "Thursday", "as_of": "2026-04-09",
                "gestational_age": { "weeks": 14, "days": 0, "total_days": 98, "text": "14 weeks 0 days" },
                "trimester": 2, "days_until_due": 182, "method": "last_period", "date": "2026-01-01", "cycle_length": 28,
                "counted_from": "2026-01-01", "conception_date": "2026-01-15",
                "second_trimester_starts": "2026-04-09", "third_trimester_starts": "2026-07-16",
                "early_term_starts": "2026-09-17", "full_term_starts": "2026-10-01", "postterm_starts": "2026-10-22"
            })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(DATE.contains(&format!("from {} to {}", core::MIN_YEAR, core::MAX_YEAR)));
        assert!(DATE.contains(&format!("at most {} characters", core::MAX_CHARS)));
        assert!(CYCLE.contains(&format!("from {} to {}", core::MIN_CYCLE, core::MAX_CYCLE)));
        for text in ["2026-09-16", "16 Sep 2026", "16/09/2026", "20260916"] {
            assert!(DATE.contains(text));
            assert_eq!(call(json!({ "date": text })).unwrap()["date"], "2026-09-16");
        }
        assert!(call(json!({ "date": "03/04/2026" })).unwrap_err().contains("2026-03-04"));
        // ACOG Committee Opinion 700, and 266 less 6 days.
        for (method, date) in [("ivf_day3", "2026-11-19"), ("ivf_day5", "2026-11-17"), ("ivf_day6", "2026-11-16")] {
            assert_eq!(call(json!({ "date": "2026-03-01", "method": method })).unwrap()["due_date"], date);
        }
        let r = call(json!({ "date": "2026-01-01", "as_of": "2026-11-05" })).unwrap();
        assert!(r["gestational_age"].is_null() && r["trimester"].is_null() && r.get("trimester").is_some());
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        let r = call(json!({ "date": 20260101, "cycle_length": "32", "method": null, "as_of": "2026-04-09" })).unwrap();
        assert_eq!(r["due_date"], "2026-10-12");
        assert_eq!(call(json!({ "date": "2026-01-01", "cycle_length": 32.0 })).unwrap()["due_date"], "2026-10-12");
        assert!(call(json!({ "date": "2026-01-01", "cycle_length": 28.5 })).unwrap_err().contains("whole number"));
        assert!(call(json!({ "lmp": "2026-01-01" })).unwrap_err().contains("unknown field `lmp`"));
        assert!(call(json!({ "date": ["2026-01-01"] })).unwrap_err().contains("must be text"));
        assert!(call(json!({})).unwrap_err().contains("date is empty"));
    }

    #[test]
    fn default_day_is_named() {
        for as_of in [json!(null), json!("Today")] {
            let r = call(json!({ "date": "2026-12-01", "as_of": as_of })).unwrap();
            assert!(r["as_of"].as_str().unwrap() >= "2026-12-23");
            assert!(r["notes"].as_array().unwrap().last().unwrap().as_str().unwrap().contains("in UTC"));
        }
    }
}
