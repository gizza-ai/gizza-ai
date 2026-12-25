//! gizza-ai/business-days-counter: working days between two dates. Thin wrapper: the chat schema
//! is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_business_days_counter_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    start_date: String,
    #[serde(deserialize_with = "text")]
    end_date: String,
    #[serde(deserialize_with = "text")]
    include_dates: String,
    #[serde(deserialize_with = "text")]
    weekend_days: String,
    #[serde(deserialize_with = "text")]
    custom_weekend: String,
    #[serde(deserialize_with = "text")]
    holidays: String,
}

/// Text, a number such as 20260105, or a JSON list of these, which agents send for lists.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    fn one(v: &Value) -> Option<String> {
        match v {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            Value::Null => Some(String::new()),
            _ => None,
        }
    }
    let value = Value::deserialize(d)?;
    let read = match &value {
        Value::Array(items) => items.iter().map(one).collect::<Option<Vec<_>>>().map(|items| items.join("\n")),
        other => one(other),
    };
    read.ok_or_else(|| serde::de::Error::custom("every parameter must be text, such as \"2026-01-05\""))
}

fn today_utc() -> Option<chrono::NaiveDate> {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?;
    chrono::DateTime::from_timestamp(i64::try_from(since.as_secs()).ok()?, 0).map(|t| t.date_naive())
}

fn run(a: Args) -> Result<core::Count, SkillError> {
    let input = core::Input {
        start_date: &a.start_date,
        end_date: &a.end_date,
        include_dates: &a.include_dates,
        weekend_days: &a.weekend_days,
        custom_weekend: &a.custom_weekend,
        holidays: &a.holidays,
    };
    core::calculate(&input, today_utc()).map_err(SkillError::InvalidArgs)
}

const START: &str = "First date, such as \"2026-01-05\", \"20260105\", \"5 January 2026\" or \"Jan 5, 2026\" (English month names), or \"today\", \"tomorrow\" or \"yesterday\" (by the UTC date). From 1583-01-01 to 9999-12-31, with a four-digit year. 13/1/2026 is accepted, but 3/4/2026 is an error, because it could be March or April. Dates with dots are read day first: 3.4.2026 is 3 April. A time of day may follow and is ignored, without converting time zones. At most 100 characters.";
const END: &str = "Last date, in the same forms as start_date. It is counted too, unless include_dates says otherwise. If it is before start_date, the count is negative, as in NETWORKDAYS.";
const INCLUDE: &str = "Which of the two dates count, if they are working days. both (default): start and end, as in Excel's NETWORKDAYS; Monday to Friday of one week is 5. start_only: leave out the end date, as many online calculators and NumPy's busday_count do (4). end_only: leave out the start date, for the working days that have passed since it (4). neither: only the days in between (3).";
const WEEKEND: &str = "The weekly days off. sat-sun (default), fri-sat, thu-fri, sun-only, fri-only, or none to subtract only the listed holidays. For any other days, use custom_weekend.";
const CUSTOM: &str = "Optional. Other weekly days off; replaces weekend_days. English names of the days off, not of the days worked, such as \"Wed, Sun\" or \"Fri to Sun\", or a pattern of seven digits as in Excel's NETWORKDAYS.INTL, from Monday to Sunday with 1 for a day off: \"0010001\" is Wednesday and Sunday. \"wed-sun\" is an error, because it could be two days or five, and so are Excel's weekend numbers such as 7 or 11. At most 100 characters.";
const HOLIDAYS: &str = "Optional. Dates to leave out, separated by commas, semicolons or new lines, in the same forms as start_date but without today and the like, such as \"2026-12-25, 2027-01-01\". Only these are subtracted: no public holidays are built in, so look them up and list them. A holiday on a weekly day off is not subtracted twice, and a repeated date counts once. Each date needs its year. Ranges and holiday names are errors. At most 1,000 dates and 50,000 characters.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("start_date").required().describe(START))
        .param(Param::string("end_date").required().describe(END))
        .param(Param::enumv("include_dates", core::INCLUDE).default(core::INCLUDE[0]).describe(INCLUDE))
        .param(Param::enumv("weekend_days", core::WEEKENDS).default(core::WEEKENDS[0]).describe(WEEKEND))
        .param(Param::string("custom_weekend").describe(CUSTOM))
        .param(Param::string("holidays").describe(HOLIDAYS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct BusinessDaysCounter;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/business-days-counter",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Count the working days between two dates, without weekends and the holidays you list",
    skill(
        description = "Count the business days (working days) between two dates, like NETWORKDAYS and NETWORKDAYS.INTL in Excel. Both dates are counted unless include_dates says otherwise. Weekly days off can be chosen, and holidays come only from the list you give: without one, public holidays count as business days. Returns business_days (negative if the end is before the start), summary, the two dates with their weekdays, include_dates, days_off, and the breakdown calendar_days = weekend_days_excluded + holidays_excluded + business days (these are never negative). holidays_on_working_days lists the holidays that were subtracted, holidays_on_days_off those on a weekend, which are not subtracted again, and holidays_outside_range those without effect. Read the notes: they say how the input was read. To find the date a number of business days from now, use date-add-subtract instead.",
        parameters = schema_json()
    ),
)]
impl BusinessDaysCounter {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "business-days-counter", run) {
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
                "start_date": { "type": "string", "description": START },
                "end_date": { "type": "string", "description": END },
                "include_dates": { "type": "string", "enum": ["both", "start_only", "end_only", "neither"], "default": "both", "description": INCLUDE },
                "weekend_days": { "type": "string", "enum": ["sat-sun", "fri-sat", "thu-fri", "sun-only", "fri-only", "none"], "default": "sat-sun", "description": WEEKEND },
                "custom_weekend": { "type": "string", "description": CUSTOM },
                "holidays": { "type": "string", "description": HOLIDAYS }
            },
            "required": ["start_date", "end_date"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "business-days-counter", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// 107: the example on Microsoft's NETWORKDAYS page.
    #[test]
    fn response_shape() {
        let r = call(json!({ "start_date": "2012-10-01", "end_date": "2013-03-01", "holidays": ["2012-11-22", "2012-12-04", "2013-01-21"] })).unwrap();
        assert_eq!(
            r,
            json!({
                "business_days": 107,
                "summary": "107 business days from Monday, 1 October 2012 to Friday, 1 March 2013, counting both dates.",
                "start_date": "2012-10-01", "start_weekday": "Monday", "end_date": "2013-03-01", "end_weekday": "Friday",
                "include_dates": "both", "calendar_days": 152, "weekend_days_excluded": 42, "holidays_excluded": 3,
                "days_off": ["Saturday", "Sunday"],
                "holidays_on_working_days": ["2012-11-22", "2012-12-04", "2013-01-21"],
                "holidays_on_days_off": [], "holidays_outside_range": [], "notes": []
            })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        for date in ["2026-01-05", "20260105", "5 January 2026", "Jan 5, 2026"] {
            assert!(START.contains(&format!("\"{date}\"")), "{date}");
            assert_eq!(call(json!({ "start_date": date, "end_date": date })).unwrap()["start_date"], "2026-01-05", "{date}");
        }
        for word in ["today", "tomorrow", "yesterday"] {
            assert!(START.contains(&format!("\"{word}\"")) && call(json!({ "start_date": word, "end_date": word })).is_ok());
        }
        assert!(START.contains(&format!("{}-01-01 to {}-12-31", core::MIN_YEAR, core::MAX_YEAR)));
        assert!(START.contains(&format!("At most {} characters", core::MAX_CHARS)) && CUSTOM.contains(&format!("At most {} characters", core::MAX_CHARS)));
        assert_eq!((core::MAX_HOLIDAYS, core::MAX_HOLIDAY_CHARS), (1_000, 50_000));
        assert!(HOLIDAYS.contains("At most 1,000 dates and 50,000 characters"));
        for (date, ok) in [("1583-01-01", true), ("9999-12-31", true), ("1582-12-31", false), ("13/1/2026", true), ("3/4/2026", false)] {
            assert_eq!(call(json!({ "start_date": date, "end_date": "2026-01-05" })).is_ok(), ok, "{date}");
        }
        assert_eq!(call(json!({ "start_date": "3.4.2026", "end_date": "2026-04-03" })).unwrap()["start_date"], "2026-04-03");
        for (include, n) in [("both", 5), ("start_only", 4), ("end_only", 4), ("neither", 3)] {
            assert_eq!(call(json!({ "start_date": "2026-01-05", "end_date": "2026-01-09", "include_dates": include })).unwrap()["business_days"], n);
        }
        for (days, off) in [("Wed, Sun", json!(["Wednesday", "Sunday"])), ("0010001", json!(["Wednesday", "Sunday"])), ("Fri to Sun", json!(["Friday", "Saturday", "Sunday"]))] {
            assert!(CUSTOM.contains(&format!("\"{days}\"")));
            assert_eq!(call(json!({ "start_date": "2026-01-05", "end_date": "2026-01-09", "custom_weekend": days })).unwrap()["days_off"], off);
        }
        for days in ["wed-sun", "7", "11"] {
            assert!(call(json!({ "start_date": "2026-01-05", "end_date": "2026-01-09", "custom_weekend": days })).is_err());
        }
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        let r = call(json!({ "start_date": 20260105, "end_date": "2026-01-09", "holidays": null, "weekend_days": null })).unwrap();
        assert_eq!(r["business_days"], 5);
        assert!(call(json!({ "start_date": { "y": 2026 }, "end_date": "2026-01-09" })).unwrap_err().contains("must be text"));
        assert!(call(json!({ "start_date": "2026-01-05", "end_date": "2026-01-09", "holiday": "x" })).unwrap_err().contains("unknown field `holiday`"));
        assert!(call(json!({})).unwrap_err().contains("Enter start_date"));
    }
}
