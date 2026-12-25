//! gizza-ai/meeting-cost-calc: what a meeting costs in working time. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_meeting_cost_calc_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    attendees: String,
    #[serde(deserialize_with = "text")]
    rate: String,
    #[serde(deserialize_with = "text")]
    duration: String,
    #[serde(deserialize_with = "text")]
    other_attendees: String,
    #[serde(deserialize_with = "text")]
    frequency: String,
    #[serde(deserialize_with = "text")]
    meetings_per_year: String,
    #[serde(deserialize_with = "text")]
    overhead: String,
    #[serde(deserialize_with = "text")]
    prep_time: String,
    #[serde(deserialize_with = "text")]
    extra_costs: String,
    #[serde(deserialize_with = "text")]
    hours_per_year: String,
}

/// Agents often send 8 instead of "8".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be a number or text, such as 8 or \"$60/hour\"; put several groups in other_attendees as one text with a line per group")),
    }
}

/// Without an exponent. The text 1.125 could be 1125 with a thousands point, but a JSON
/// number cannot, so it becomes 1.1250.
fn number_text(n: &serde_json::Number) -> String {
    let Some(v) = n.as_f64().filter(|_| n.is_f64()) else { return n.to_string() };
    let mut s = v.to_string();
    if s.split_once('.').is_some_and(|(_, fraction)| fraction.len() == 3) {
        s.push('0');
    }
    s
}

fn run(a: Args) -> Result<core::Estimate, SkillError> {
    core::calculate(&core::Input {
        attendees: &a.attendees,
        rate: &a.rate,
        duration: &a.duration,
        other_attendees: &a.other_attendees,
        overhead: &a.overhead,
        prep_time: &a.prep_time,
        extra_costs: &a.extra_costs,
        frequency: &a.frequency,
        meetings_per_year: &a.meetings_per_year,
        hours_per_year: &a.hours_per_year,
    })
    .map_err(SkillError::InvalidArgs)
}

const ATTENDEES: &str = "Number of people who cost the same, such as 8. A whole number from 1 to 100000. If people have different pay, enter the first group here and the others in other_attendees.";
const RATE: &str = "What ONE of these people costs, with its period: \"$60/hour\", \"$800/day\", \"€1200/week\", \"€5000/month\", \"$120,000/year\" or \"$120k/year\". Without a period it is per hour, and 1000 or more without a period is an error, because it could be a salary. For different salaries use an average or other_attendees. The currency sign or ISO code is optional; all amounts must be in one currency, nothing is converted. A day counts as 8 hours; week, month and year are turned into hours with hours_per_year. In all numbers a decimal comma as in \"7,5\" is read as 7.5 with a note; \"1,500\" is 1500; \"1.500\" is an error where it could be 1500 or 1.5, but 1500 per week, month or year. No sums, ranges or exponents. Amounts from 0 to 10000000000, at most 100 characters; a result over 1000000000000 is an error.";
const DURATION: &str = "Length of the meeting with its unit: \"45 min\", \"1.5 h\", \"1 h 30 min\" or \"1:30\" (hours and minutes). From 1 min to 100 h. A number without a unit is minutes from 15 up, with a note; below 15 it is an error, because 1 or 2 could be hours. For several days enter the working hours, such as \"16 h\". Not a start and end time.";
const OTHER_ATTENDEES: &str = "Optional. More people, with other rates, added to attendees (do not count them there too). One group per line or separated by semicolons, the number of people first: \"2 x $120/hour\", \"3 engineers at $80/hour\" or \"CEO: 1 x $250,000/year\". Rates work as in rate, for one person. At most 200 groups, 20000 bytes, 100 characters per group and 100000 people in all.";
const FREQUENCY: &str = "How often the meeting takes place, to get the cost per year: once (default, no yearly cost), every_workday (260 per year), weekly (52), every_2_weeks (26), monthly (12) or quarterly (4). No holidays or vacation are taken off; use meetings_per_year for that or for any other rhythm.";
const MEETINGS_PER_YEAR: &str = "Optional. Number of meetings in a year, such as 46 for a weekly meeting with 6 weeks off. A whole number from 1 to 10000. Used instead of frequency.";
const OVERHEAD: &str = "Percent added on top of all pay for benefits, employer taxes, office and equipment, such as 30 or \"30%\"; a factor needs an x, such as \"1.4x\" for 40%. From 0 to 300. Default 0: only the pay that was entered. A bare number up to 3, such as 0.3 or 1.4, is an error, because it could be a percentage or a factor. Leave it at 0 if the rates already include these costs, as for contractors.";
const PREP_TIME: &str = "Optional. Preparation and follow-up per person, for everyone, such as \"10 min\". It is paid time added to duration. Written like duration, from 0 to 100 h. Default 0.";
const EXTRA_COSTS: &str = "Optional. Fixed costs of one meeting in total, not per person, such as \"$150\" for a room, food or travel. In the currency of rate. \"1.500\" is an error, because it could be 1500 or 1.5. No overhead is added. From 0 to 10000000000.";
const HOURS_PER_YEAR: &str = "Hours that pay per week, month or year covers in one year. Default 2080 (40 hours for 52 weeks), named in notes when it was assumed. Use 1950 for 37.5 hours a week, 2087 for US federal pay, or about 1800 to count only hours really worked, without vacation and holidays. A whole number from 500 to 4000. Not used for pay per hour or day.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("attendees").required().describe(ATTENDEES))
        .param(Param::string("rate").required().describe(RATE))
        .param(Param::string("duration").required().describe(DURATION))
        .param(Param::string("other_attendees").describe(OTHER_ATTENDEES))
        .param(Param::enumv("frequency", core::FREQUENCIES.map(|(name, _)| name)).default("once").describe(FREQUENCY))
        .param(Param::string("meetings_per_year").describe(MEETINGS_PER_YEAR))
        .param(Param::string("overhead").default("0").describe(OVERHEAD))
        .param(Param::string("prep_time").describe(PREP_TIME))
        .param(Param::string("extra_costs").describe(EXTRA_COSTS))
        .param(Param::string("hours_per_year").default("2080").describe(HOURS_PER_YEAR))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct MeetingCostCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/meeting-cost-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Estimate what a meeting costs from the attendees, their pay and its length",
    skill(
        description = "Estimate what a meeting costs in working time, from the number of attendees, what they are paid (per hour, day, week, month or year) and how long it lasts. Can mix groups with different pay and add overhead, preparation time, fixed costs such as a room, and the cost per year of a repeated meeting. Returns summary, cost_per_meeting, currency, cost_per_minute (without preparation and extra costs), cost_per_person, people, person_hours (with preparation), breakdown (meeting_time, preparation, overhead, extra_costs, which add up to the cost before rounding), groups, per_year (meetings, cost, person_hours; only for a repeated meeting) and notes: read them, they name assumed values and say how unclear input was read. It does not know typical salaries: ask for the pay or tell the user what you assumed. Overhead is 0 unless given. To convert a salary into other periods use salary-convert.",
        parameters = schema_json()
    ),
)]
impl MeetingCostCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "meeting-cost-calc", run) {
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
                "attendees": { "type": "string", "description": ATTENDEES },
                "rate": { "type": "string", "description": RATE },
                "duration": { "type": "string", "description": DURATION },
                "other_attendees": { "type": "string", "description": OTHER_ATTENDEES },
                "frequency": { "type": "string", "enum": ["once", "every_workday", "weekly", "every_2_weeks", "monthly", "quarterly"], "default": "once", "description": FREQUENCY },
                "meetings_per_year": { "type": "string", "description": MEETINGS_PER_YEAR },
                "overhead": { "type": "string", "default": "0", "description": OVERHEAD },
                "prep_time": { "type": "string", "description": PREP_TIME },
                "extra_costs": { "type": "string", "description": EXTRA_COSTS },
                "hours_per_year": { "type": "string", "default": "2080", "description": HOURS_PER_YEAR }
            },
            "required": ["attendees", "rate", "duration"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "meeting-cost-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// calculate.co.nz, meeting cost calculator: 8 people at 95,000 with 15% on-costs, one
    /// hour a week: 52.52 per person and hour, 420 per meeting, 8 hours, 21,850 per year.
    #[test]
    fn response() {
        let r = call(json!({ "attendees": 8, "rate": "$95,000/year", "duration": 60, "overhead": 15, "frequency": "weekly", "hours_per_year": 2080 })).unwrap();
        assert_eq!(r["cost_per_meeting"], json!(420.19));
        assert_eq!(r["per_year"], json!({ "meetings": 52, "cost": 21850.0, "person_hours": 416.0 }));
        assert_eq!(r["groups"], json!([{ "people": 8, "rate": "$95,000.00 per year", "hourly_cost_per_person": 52.52, "cost": 420.19 }]));
        assert_eq!((&r["people"], &r["person_hours"], &r["currency"]), (&json!(8), &json!(8.0), &json!("$")));
        assert_eq!(r["breakdown"], json!({ "meeting_time": 365.38, "preparation": 0.0, "overhead": 54.81, "extra_costs": 0.0 }));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::PEOPLE_RANGE, core::MEETINGS_RANGE, core::HOURS_RANGE), ((1.0, 100_000.0), (1.0, 10_000.0), (500.0, 4000.0)));
        assert_eq!(core::MAX_TOTAL, 1e12);
        assert_eq!((core::MAX_MONEY, core::MAX_HOURS, core::MAX_OVERHEAD, core::NEEDS_PERIOD), (1e10, 100.0, 300.0, 1000.0));
        assert_eq!((core::DEFAULT_HOURS, core::HOURS_PER_DAY, core::BARE_MINUTES), (2080.0, 8.0, 15.0));
        assert_eq!((core::MAX_GROUPS, core::MAX_GROUPS_BYTES, core::MAX_CHARS), (200, 20_000, 100));
        assert_eq!(core::FREQUENCIES.map(|(_, n)| n), [1.0, 260.0, 52.0, 26.0, 12.0, 4.0]);
        let base = json!({ "attendees": 8, "rate": 60, "duration": "1 h" });
        let with = |field: &str, value: Value| {
            let mut body = base.clone();
            body[field] = value;
            call(body)
        };
        for (field, values) in [
            ("rate", vec![json!("$60/hour"), json!("$800/day"), json!("€1200/week"), json!("€5000/month"), json!("$120,000/year"), json!("$120k/year"), json!(7.125), json!(0)]),
            ("duration", vec![json!("45 min"), json!("1.5 h"), json!("1 h 30 min"), json!("1:30"), json!(15), json!("16 h"), json!("100 h")]),
            ("other_attendees", vec![json!("2 x $120/hour"), json!("3 engineers at $80/hour"), json!("CEO: 1 x $250,000/year"), json!("2 x 120; 3 x 80")]),
            ("overhead", vec![json!(30), json!("30%"), json!("1.4x"), json!(300)]),
            ("prep_time", vec![json!("10 min"), json!(0)]),
        ] {
            for value in values {
                assert!(with(field, value.clone()).is_ok(), "{field} {value}: {:?}", with(field, value.clone()));
            }
        }
        for (field, value) in [("rate", json!(1000)), ("rate", json!("1.500")), ("duration", json!(2)), ("overhead", json!(0.3)), ("overhead", json!(1.4)), ("overhead", json!(301)), ("extra_costs", json!("1.500")), ("hours_per_year", json!(40)), ("attendees", json!(0))] {
            assert!(with(field, value.clone()).is_err(), "{field} {value}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "Still needed: attendees"),
            (json!({ "attendees": 8, "rate": 60 }), "Still needed: duration"),
            (json!({ "attendees": 8, "duration": "1 h" }), "Still needed: rate"),
            (json!({ "attendees": 8, "rate": [60, 80], "duration": "1 h" }), "must be a number or text"),
            (json!({ "attendees": 8, "rate": 60, "duration": "1 h", "salary": 1 }), "unknown field `salary`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
