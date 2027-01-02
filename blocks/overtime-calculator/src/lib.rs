//! gizza-ai/overtime-calculator: regular, overtime and double-time hours of one workweek, pay, and
//! the balance against a schedule. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_overtime_calculator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    hours: String,
    #[serde(deserialize_with = "text")]
    rules: String,
    #[serde(deserialize_with = "text")]
    rate: String,
    #[serde(deserialize_with = "text")]
    unpaid_break_minutes: String,
    #[serde(deserialize_with = "text")]
    scheduled: String,
    #[serde(deserialize_with = "text")]
    opening_balance: String,
    #[serde(deserialize_with = "text")]
    workweek_start: String,
    #[serde(deserialize_with = "text")]
    daily_overtime_after: String,
    #[serde(deserialize_with = "text")]
    daily_double_time_after: String,
    #[serde(deserialize_with = "text")]
    weekly_overtime_after: String,
    #[serde(deserialize_with = "text")]
    overtime_rate: String,
    #[serde(deserialize_with = "text")]
    double_time_rate: String,
}

/// Agents often send 46 instead of "46", or [8, 8, 8.5] instead of "8, 8, 8.5".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    fn one(v: Value) -> Option<String> {
        match v {
            Value::String(s) => Some(s),
            Value::Number(n) => Some(n.to_string()),
            Value::Null => Some(String::new()),
            _ => None,
        }
    }
    match Value::deserialize(d)? {
        Value::Array(list) => list.into_iter().map(one).collect::<Option<Vec<_>>>().map(|l| l.join("; ")),
        v => one(v),
    }
    .ok_or_else(|| serde::de::Error::custom("every parameter must be text, such as \"8, 8, 8.5\""))
}

fn run(a: Args) -> Result<core::Week, SkillError> {
    let input = core::Input {
        hours: &a.hours,
        rules: &a.rules,
        rate: &a.rate,
        unpaid_break_minutes: &a.unpaid_break_minutes,
        scheduled: &a.scheduled,
        opening_balance: &a.opening_balance,
        workweek_start: &a.workweek_start,
        daily_overtime_after: &a.daily_overtime_after,
        daily_double_time_after: &a.daily_double_time_after,
        weekly_overtime_after: &a.weekly_overtime_after,
        overtime_rate: &a.overtime_rate,
        double_time_rate: &a.double_time_rate,
    };
    core::calculate(&input, &core::PARAMETERS).map_err(SkillError::InvalidArgs)
}

const HOURS: &str = "Hours worked on each day of ONE workweek, first day first: \"8, 8, 10, 8, 9\", or with the days: \"Mon-Thu 8, Fri 9:30, Sat 4\". Write 0 for a day off. Hours and minutes are 7:30 or 7h 30m, decimal hours 7.5 or 7.3h. \"7.30\" is refused, because it can be 7:30 or 7.3 hours (7:18). Decimals need a point: \"7,5\" is refused in a list with commas. A single value over 24, such as \"46\", or \"20 per week\" is the total of the week; that is enough for us-federal, but not for rules with a daily limit such as california. At most 7 days, 24 hours a day and 1000 characters. Calculate each week separately: hours may not be averaged over two weeks. Leave out unpaid meal breaks (or use unpaid_break_minutes) and paid leave, because sick days, holidays and vacation are not hours worked. No start and end times. Hours of a night shift belong to the workday in which they are worked, not always to the day the shift starts.";
const RULES: &str = "us-federal: 1.5 times the rate over 40 hours in the workweek, no daily limit. california: 1.5 times over 8 hours in a day, over 40 regular hours in the workweek and for the first 8 hours on the seventh consecutive day of the workweek; 2 times over 12 hours in a day and over 8 on that seventh day. custom: your own limits, for other states, countries or contracts; set at least one of daily_overtime_after, daily_double_time_after and weekly_overtime_after. No default. Not covered: alternative workweek schedules, the special rules for some occupations, and exempt employees, who get no overtime.";
const RATE: &str = "Pay per hour, such as \"25\" or \"$25.50\", above 0 and at most 10000. Leave it out for hours only. It must be the regular rate, which includes shift differentials and most bonuses. With two rates in one week use the weighted average: all straight-time pay divided by all hours. A salary must first be divided by the hours it is for. \"1,500\" is refused; write 1500. Regular, overtime and double-time pay are each rounded to the cent, and then added.";
const BREAK: &str = "Whole minutes of unpaid break to subtract from every day with work, 0 to 240. Only if hours includes the breaks. Under US federal rules breaks of 20 minutes or less are normally paid, and meal breaks of 30 minutes or more are unpaid only if the employee is free from all duties.";
const SCHEDULED: &str = "Planned hours, without unpaid breaks, to get undertime and the flex-time balance. In the same form as hours, as in \"Mon-Fri 8\", or the total of the week, as in \"40\" or \"20 per week\". With values for each day the days are compared one by one; with a total only the whole week. If only one of hours and scheduled names the days, both need the same number of values.";
const OPENING: &str = "Flex-time balance before this week, such as \"3:30\" or \"-2\", from -10000 to 10000 hours. Needs scheduled. The new balance is this plus hours worked minus hours scheduled.";
const START: &str = "First day of the employer's fixed workweek. It matters for the seventh consecutive day in California, and it names the days if hours has no names. first-listed: the first day in hours. California uses Sunday if the employer has not set a workweek.";
const DAILY: &str = "Only for custom rules: overtime starts after this many hours in a day, such as \"8\" or \"7:30\". Above 0, at most 24. Leave it out for no daily limit. Hours over this limit do not count again towards weekly_overtime_after.";
const DAILY_DOUBLE: &str = "Only for custom rules: double time starts after this many hours in a day, such as \"12\". At most 24, and more than daily_overtime_after.";
const WEEKLY: &str = "Only for custom rules: overtime starts after this many regular hours in the week, such as \"40\" or \"37:30\". Above 0, at most 168.";
const OVERTIME: &str = "Only for custom rules: what an overtime hour is paid, as a multiple of the rate: \"1.5\" or \"150%\" (used if left out). From 1 to 10. Not only the extra part: 0.5 is refused.";
const DOUBLE: &str = "Only for custom rules: what a double-time hour is paid, as a multiple of the rate: \"2\" or \"200%\" (used if left out). From 1 to 10, and not below overtime_rate.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("hours").required().describe(HOURS))
        .param(Param::enumv("rules", core::RULES).required().describe(RULES))
        .param(Param::string("rate").describe(RATE))
        .param(Param::string("unpaid_break_minutes").describe(BREAK))
        .param(Param::string("scheduled").describe(SCHEDULED))
        .param(Param::string("opening_balance").describe(OPENING))
        .param(Param::enumv("workweek_start", core::WEEK_STARTS).default("first-listed").describe(START))
        .param(Param::string("daily_overtime_after").describe(DAILY))
        .param(Param::string("daily_double_time_after").describe(DAILY_DOUBLE))
        .param(Param::string("weekly_overtime_after").describe(WEEKLY))
        .param(Param::string("overtime_rate").describe(OVERTIME))
        .param(Param::string("double_time_rate").describe(DOUBLE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct OvertimeCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/overtime-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate overtime, double time, pay and flex-time balance for one workweek under US federal, California or custom rules",
    skill(
        description = "Calculate regular, overtime and double-time hours of one workweek from the hours worked each day, under US federal law (over 40 hours a week), California law (over 8 and 12 hours a day, over 40 a week, seventh consecutive day) or custom limits. With rate also the pay before tax; with scheduled also undertime and the flex-time balance. Each hour gets one rate: hours that are daily overtime do not count again towards the weekly limit. Returns total_hours, regular_hours, overtime_hours, double_time_hours, days with the split of each day, pay (regular_pay, overtime_pay, double_time_pay, total_pay) and schedule (over_schedule_hours, undertime_hours, difference_hours, flex_balance_hours, and flex_balance_without_overtime_hours for when the overtime is paid out). Hours are decimal: 7.3333 is 7:20. Calculate two weeks separately. Always tell the user the disclaimer: it is an estimate, not legal advice, and exempt employees get no overtime. Read notes: they say how unclear input was read. Not for start and end times or project hours: use timesheet-calculator to add those up first.",
        parameters = schema_json()
    ),
)]
impl OvertimeCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "overtime-calculator", run) {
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
                "hours": { "type": "string", "description": HOURS },
                "rules": { "type": "string", "enum": ["us-federal", "california", "custom"], "description": RULES },
                "rate": { "type": "string", "description": RATE },
                "unpaid_break_minutes": { "type": "string", "description": BREAK },
                "scheduled": { "type": "string", "description": SCHEDULED },
                "opening_balance": { "type": "string", "description": OPENING },
                "workweek_start": { "type": "string", "enum": ["first-listed", "sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"], "default": "first-listed", "description": START },
                "daily_overtime_after": { "type": "string", "description": DAILY },
                "daily_double_time_after": { "type": "string", "description": DAILY_DOUBLE },
                "weekly_overtime_after": { "type": "string", "description": WEEKLY },
                "overtime_rate": { "type": "string", "description": OVERTIME },
                "double_time_rate": { "type": "string", "description": DOUBLE }
            },
            "required": ["hours", "rules"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "overtime-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// 29 CFR 778.110(a): 46 hours at $12 is $588.
    #[test]
    fn response() {
        let r = call(json!({ "hours": 46, "rules": "us-federal", "rate": 12, "scheduled": "40", "opening_balance": -2 })).unwrap();
        assert_eq!(r["pay"], json!({ "currency": "", "rate": 12.0, "regular_pay": 480.0, "overtime_pay": 108.0, "double_time_pay": 0.0, "total_pay": 588.0 }));
        assert_eq!(r["schedule"], json!({ "scheduled_hours": 40.0, "over_schedule_hours": 6.0, "undertime_hours": 0.0, "compared": "whole week", "difference_hours": 6.0, "opening_balance_hours": -2.0, "flex_balance_hours": 4.0, "flex_balance_without_overtime_hours": -2.0 }));
        assert_eq!((r.get("days"), &r["overtime_hours"]), (None, &json!(6.0)));
        assert!(r["disclaimer"].as_str().unwrap().contains("not legal advice"));
        let r = call(json!({ "hours": [10, 8.5], "rules": "california", "rate": null })).unwrap();
        assert_eq!(r["days"][0], json!({ "day": "Day 1", "worked_hours": 10.0, "regular_hours": 8.0, "overtime_hours": 2.0, "double_time_hours": 0.0 }));
        assert_eq!((r.get("pay"), r.get("schedule"), &r["notes"]), (None, None, &json!([])));
    }

    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_RATE, core::MAX_BREAK, core::MAX_BALANCE), (1000, 10_000, 240, 10_000));
        for hours in ["8, 8, 10, 8, 9", "Mon-Thu 8, Fri 9:30, Sat 4", "20 per week", "7h 30m, 7.3h"] {
            assert!(call(json!({ "hours": hours, "rules": "us-federal", "rate": "$25.50" })).is_ok(), "{hours}");
        }
        for (body, message) in [
            (json!({ "hours": "7.30", "rules": "us-federal" }), "7.30h for decimal hours (7:18)"),
            (json!({ "hours": "7,5, 8", "rules": "us-federal" }), "commas are not clear"),
            (json!({ "hours": "46", "rules": "california" }), "daily limit"),
            (json!({ "hours": "46" }), "rules must be us-federal, california or custom"),
            (json!({ "rules": "us-federal" }), "enter the hours worked"),
            (json!({ "hours": { "mon": 8 }, "rules": "us-federal" }), "every parameter must be text"),
            (json!({ "hours": "46", "rules": "us-federal", "breaks": 30 }), "unknown field `breaks`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
