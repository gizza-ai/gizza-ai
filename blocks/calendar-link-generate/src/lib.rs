//! gizza-ai/calendar-link-generate: "Add to calendar" links from the details of one event. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_calendar_link_generate_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    title: String,
    #[serde(deserialize_with = "text")]
    start: String,
    #[serde(deserialize_with = "text")]
    end: String,
    #[serde(deserialize_with = "text")]
    duration_minutes: String,
    all_day: Option<bool>,
    #[serde(deserialize_with = "text")]
    timezone: String,
    #[serde(deserialize_with = "text")]
    location: String,
    #[serde(deserialize_with = "text")]
    description: String,
}

/// A title such as 2027 may arrive as a number, and 90 minutes as 90, 90.0 or "90".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.as_f64().filter(|v| n.is_f64() && v.fract() == 0.0 && v.abs() < 1e15).map_or_else(|| n.to_string(), |v| format!("{v:.0}"))),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter except all_day must be text, such as \"2027-03-10 14:00\"")),
    }
}

fn run(a: Args) -> Result<core::Links, SkillError> {
    core::generate(&core::Input {
        title: &a.title,
        start: &a.start,
        end: &a.end,
        duration_minutes: &a.duration_minutes,
        all_day: a.all_day.unwrap_or(false),
        timezone: &a.timezone,
        location: &a.location,
        description: &a.description,
    })
    .map_err(SkillError::InvalidArgs)
}

const TITLE: &str = "Name of the event. Line breaks become spaces.";
const START: &str = "Start, year first: \"2027-03-10 14:00\", \"2027-03-10T14:00:00\" or \"2027-03-10 2:00 PM\", in the time zone given by timezone. Only a date, \"2027-03-10\", makes an all-day event. A UTC offset or Z may follow (\"2027-03-10T19:00:00Z\"): it then fixes the moment, and timezone is only used to show it. Years 1970 to 2099. Refused: \"03/04/2027\" (two readings), words such as \"tomorrow\", 24:00, abbreviations such as EST. \"2:30\" is read as 02:30, with a note.";
const END: &str = "End, written like start, or only a time (\"15:30\") on the same day. For an event past midnight give the date too. For an all-day event the last day, which is included: 2027-03-10 to 2027-03-12 is three days. Leave out for one day, or to use duration_minutes. At most 366 days after start.";
const DURATION: &str = "Length in minutes instead of end, a whole number from 1 to 527040 (366 days); 90 for 1 hour 30 minutes. Without end and duration_minutes a timed event lasts 60 minutes, with a note. If both are given they must agree. For all-day events use end.";
const ALL_DAY: &str = "true for an all-day event; times are then left out, with a note. Default false. A start without a time is an all-day event anyway.";
const TIMEZONE: &str = "Time zone of the event, required unless start has a UTC offset or the event is all-day. An IANA name such as America/New_York, Europe/London or Asia/Tokyo; daylight saving time is applied for that date. Also UTC, or a fixed offset such as UTC+2. Refused: EST, CST, IST and similar abbreviations. \"floating\" means the same clock time in everyone's own zone. If unknown, ask the user. A time that the clocks skip is an error; one that happens twice is read as the first, with a note. Zone rules: IANA release 2026f; later changes are not included.";
const LOCATION: &str = "Optional. Address, room or meeting link, as free text.";
const DESCRIPTION: &str = "Optional. Plain text; line breaks are kept. Simple HTML such as <a href> works in Google and Outlook, and Yahoo removes the tags. Title, location and description must fit in links of at most 8000 characters, or it is an error; above 2000 a note warns that some email programs cut long links. In a link a space takes 3 characters, an accented letter 6 and an emoji 12. Everyone who has a link can read all details in it, so no passwords.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("title").required().describe(TITLE))
        .param(Param::string("start").required().describe(START))
        .param(Param::string("end").describe(END))
        .param(Param::integer("duration_minutes").min(1.0).max(core::MAX_MINUTES as f64).describe(DURATION))
        .param(Param::boolean("all_day").default(false).describe(ALL_DAY))
        .param(Param::string("timezone").describe(TIMEZONE))
        .param(Param::string("location").describe(LOCATION))
        .param(Param::string("description").describe(DESCRIPTION))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct CalendarLinkGenerate;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/calendar-link-generate",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Make Add to Calendar links for Google, Outlook, Office 365 and Yahoo",
    skill(
        description = "Make 'Add to calendar' links for Google Calendar, Outlook.com (outlook), Microsoft 365 work and school accounts (office365) and Yahoo from the details of one event. Whoever opens a link gets a filled-in event form in their own calendar and saves it there. Returns google, outlook, office365 and yahoo (the links; use them unchanged), when (date, weekday and time in words: check it against what the user asked for), start, end (for all-day events the last day), all_day and notes. Read the notes and tell the user about any that matter: they say how unclear input was read. Timed links hold the exact moment, so people in other time zones see their own local time. An all-day event of several days shows in Yahoo as running from midnight to midnight. Not supported: repeating events, guests, reminders, and Apple Calendar, which has no such links and needs an .ics file. Links do not update when the event changes. The services do not document these links and can change them, so advise a test click before sending them to many people. Nothing is sent or saved by this tool.",
        parameters = schema_json()
    ),
)]
impl CalendarLinkGenerate {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "calendar-link-generate", run) {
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
                "title": { "type": "string", "description": TITLE },
                "start": { "type": "string", "description": START },
                "end": { "type": "string", "description": END },
                "duration_minutes": { "type": "integer", "minimum": 1, "maximum": 527040, "description": DURATION },
                "all_day": { "type": "boolean", "default": false, "description": ALL_DAY },
                "timezone": { "type": "string", "description": TIMEZONE },
                "location": { "type": "string", "description": LOCATION },
                "description": { "type": "string", "description": DESCRIPTION }
            },
            "required": ["title", "start"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "calendar-link-generate", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// 14:00 in New York on 10 March 2027 is 19:00 UTC (Python zoneinfo); the form of the links is
    /// that of github.com/InteractionDesignFoundation/add-event-to-calendar-docs.
    #[test]
    fn response() {
        let r = call(json!({ "title": "Team meeting", "start": "2027-03-10 14:00", "end": "15:00", "timezone": "America/New_York", "location": "Room 5" })).unwrap();
        assert_eq!(r, json!({
            "title": "Team meeting",
            "when": "Wednesday, 10 March 2027, 14:00 to 15:00 in America/New_York (UTC-05:00)",
            "start": "2027-03-10T14:00:00-05:00",
            "end": "2027-03-10T15:00:00-05:00",
            "all_day": false,
            "google": "https://calendar.google.com/calendar/render?action=TEMPLATE&text=Team%20meeting&dates=20270310T190000Z/20270310T200000Z&location=Room%205",
            "outlook": "https://outlook.live.com/calendar/deeplink/compose?path=/calendar/action/compose&rru=addevent&startdt=2027-03-10T19:00:00Z&enddt=2027-03-10T20:00:00Z&subject=Team%20meeting&location=Room%205",
            "office365": "https://outlook.office.com/calendar/deeplink/compose?path=/calendar/action/compose&rru=addevent&startdt=2027-03-10T19:00:00Z&enddt=2027-03-10T20:00:00Z&subject=Team%20meeting&location=Room%205",
            "yahoo": "https://calendar.yahoo.com/?v=60&TITLE=Team%20meeting&ST=20270310T190000Z&ET=20270310T200000Z&in_loc=Room%205",
            "notes": []
        }));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_MINUTES, core::DEFAULT_MINUTES, core::MAX_LINK, core::LONG_LINK), (527040, 60, 8000, 2000));
        assert_eq!((core::MIN_YEAR, core::MAX_YEAR), (1970, 2099));
        let r = |start: Value, end: Value, zone: Value| call(json!({ "title": 2027, "start": start, "end": end, "timezone": zone }));
        for start in ["2027-03-10 14:00", "2027-03-10T14:00:00", "2027-03-10 2:00 PM"] {
            for zone in ["America/New_York", "Europe/London", "Asia/Tokyo", "UTC", "UTC+2", "floating"] {
                assert_eq!(r(json!(start), json!("15:30"), json!(zone)).unwrap()["title"], "2027", "{start} {zone}");
            }
            for zone in ["EST", "CST", "IST", ""] {
                assert!(r(json!(start), json!("15:30"), json!(zone)).is_err());
            }
        }
        for start in ["03/04/2027", "tomorrow", "2027-03-10 24:00", "2027-03-10 14:00 EST"] {
            assert!(r(json!(start), json!(null), json!("UTC")).is_err(), "{start}");
        }
        assert_eq!(r(json!("2027-03-10T19:00:00Z"), json!(null), json!(null)).unwrap()["when"], "Wednesday, 10 March 2027, 19:00 to 20:00 UTC");
        assert_eq!(r(json!(20270310), json!("2027-03-12"), json!(null)).unwrap()["all_day"], true);
        let long = call(json!({ "title": " é🎉", "start": "2027-03-10" })).unwrap();
        assert!(long["google"].as_str().unwrap().contains("text=%C3%A9%F0%9F%8E%89&"));
        for minutes in [json!(90), json!(90.0), json!("90")] {
            assert_eq!(call(json!({ "title": "T", "start": "2027-03-10 14:00Z", "duration_minutes": minutes })).unwrap()["end"], "2027-03-10T15:30:00+00:00");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "title is missing"),
            (json!({ "title": "T" }), "start is missing"),
            (json!({ "title": "T", "start": "2027-03-10 14:00" }), "timezone is missing"),
            (json!({ "title": ["T"] }), "must be text"),
            (json!({ "title": "T", "start": "2027-03-10", "guests": "a@example.com" }), "unknown field `guests`"),
            (json!({ "title": "T", "start": "2027-03-10 14:00Z", "duration_minutes": 527041 }), "from 1 to 527040"),
            (json!({ "title": "T", "start": "2027-03-10 14:00Z", "duration_minutes": 1.5 }), "whole number"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
