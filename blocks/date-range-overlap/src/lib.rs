//! gizza-ai/date-range-overlap: do date or date-time ranges overlap, when, and what is the
//! gap. Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_date_range_overlap_core as core;
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    ranges: String,
    end: String,
    date_order: String,
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::calculate(&core::Input { ranges: &a.ranges, end: &a.end, date_order: &a.date_order }).map_err(SkillError::InvalidArgs)
}

const RANGES: &str = "The ranges to compare, at least 2 and at most 200, as text with one range per line or separated by semicolons. Each is an optional name, a comma, the start and the end: \"Anna, 2026-01-05, 2026-01-10; Ben, 2026-01-08 to 2026-01-15\". Write dates as year-month-day and times as 2026-01-05 09:00 or 2026-01-05T09:00+01:00. An end time without a date (2026-01-05 09:00 to 12:00) is on the day of the start. Dates with a month name (5 Jan 2026, January 5, 2026) work too; for 03/04/2026 see date_order. Years from 1583 to 9999 with four digits. Write 24:00 for the end of a day, not 23:59. Use a UTC offset (Z, +01:00) on all times or on none: with offsets, times are compared as real moments and shown at the first offset; without, as written, without clock changes. Time zone names such as EST or Europe/Paris are errors. Put \" to \" before an end time, because 09:00-05:00 means a UTC offset. Without am or pm, times are read with 24 hours. Whole dates and times can be mixed. An end before the start is an error. At most 50000 characters, and 100 per name.";
const END: &str = "Whether the end of each range counts. auto: whole dates include the end day (5 to 7 January is 3 days), times do not include the end time (until 10:00 and from 10:00 do not overlap). included: end times count as well, so such ranges share that one moment. excluded: end days do not count either, as for hotel nights and check-out days (5 to 7 January is 2 days). Ranges that only touch overlap under one rule and not under another; a note says so when it matters. Applies to all ranges.";
const DATE_ORDER: &str = "How to read dates such as 03/04/2026 or 03-04-2026. auto: an error if day and month could be swapped; with dots (03.04.2026) the day comes first, with a note. day_first: 3 April. month_first: March 4. Dates that start with the year are not affected.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("ranges").required().describe(RANGES))
        .param(Param::enumv("end", ["auto", "included", "excluded"]).default("auto").describe(END))
        .param(Param::enumv("date_order", ["auto", "day_first", "month_first"]).default("auto").describe(DATE_ORDER))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct DateRangeOverlap;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/date-range-overlap",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Check whether date or time ranges overlap, with the shared part, gaps and merged ranges",
    skill(
        description = "Check whether two or more date or date-time ranges overlap, for bookings, leave, projects or contracts. Returns text (the answer in a sentence), overlap (true if any two ranges overlap), overlapping_pairs (names a and b, the shared start, end and length, and Allen's interval relation of a to b: overlaps, overlapped_by, starts, started_by, during, contains, finishes, finished_by, equals, or meets and met_by if they share only one moment; at most 500 are listed, all are counted in overlapping_pair_count), shared_by_all (the part all ranges have in common, or null), merged (ranges that overlap or follow each other directly, joined), covered (length of the merged ranges together), gaps between the merged ranges, ranges as they were read, reading (which ends count and how UTC offsets were used) and notes. For exactly two ranges also relation (then also before or after, and meets or met_by if one starts right where the other ends) and relation_text. Lengths are in days for whole dates and in seconds for times. By default a whole end date counts and an end time does not; set end to change that. Read the notes: they say how unclear input was read and whether the answer depends on the end rule. For the length of one span use date-diff; for .ics calendars use calendar-freebusy-overlap.",
        parameters = schema_json()
    ),
)]
impl DateRangeOverlap {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "date-range-overlap", run) {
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
                "ranges": { "type": "string", "description": RANGES },
                "end": { "type": "string", "enum": ["auto", "included", "excluded"], "default": "auto", "description": END },
                "date_order": { "type": "string", "enum": ["auto", "day_first", "month_first"], "default": "auto", "description": DATE_ORDER }
            },
            "required": ["ranges"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "date-range-overlap", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // MAX(start) is 8 January, MIN(end) is 10 January: 10 - 8 + 1 = 3 days.
        let result = call(json!({ "ranges": "Anna, 2026-01-05, 2026-01-10; Ben, 2026-01-08 to 2026-01-15" })).unwrap();
        assert_eq!(
            result,
            json!({
                "text": "Yes, Anna and Ben overlap for 3 days: 2026-01-08 to 2026-01-10.",
                "overlap": true, "relation": "overlaps", "relation_text": "Anna starts first and ends during Ben.",
                "range_count": 2, "pair_count": 1, "overlapping_pair_count": 1,
                "overlapping_pairs": [{ "a": "Anna", "b": "Ben", "relation": "overlaps", "start": "2026-01-08", "end": "2026-01-10", "length": "3 days", "days": 3 }],
                "shared_by_all": { "start": "2026-01-08", "end": "2026-01-10", "length": "3 days", "days": 3 },
                "merged": [{ "start": "2026-01-05", "end": "2026-01-15", "length": "11 days", "days": 11 }],
                "covered": { "length": "11 days", "days": 11 },
                "gaps": [],
                "ranges": [
                    { "name": "Anna", "start": "2026-01-05", "end": "2026-01-10", "length": "6 days", "days": 6 },
                    { "name": "Ben", "start": "2026-01-08", "end": "2026-01-15", "length": "8 days", "days": 8 }
                ],
                "reading": "Whole dates: the end day is included, so 5 to 7 January is 3 days.",
                "notes": []
            })
        );
        let timed = call(json!({ "ranges": "2026-01-05 09:00 to 12:00\n2026-01-05 13:30 to 14:00" })).unwrap();
        assert_eq!(timed["shared_by_all"], Value::Null);
        assert_eq!(timed["gaps"], json!([{ "start": "2026-01-05T12:00:00", "end": "2026-01-05T13:30:00", "length": "1 hour 30 minutes", "seconds": 5400 }]));
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(RANGES.contains(&format!("at most {} characters", core::MAX_CHARS).replace("at", "At")));
        assert!(RANGES.contains(&format!("at most {} as text", core::MAX_RANGES).replace(" as", ", as")));
        assert!(RANGES.contains(&format!("from {} to {}", core::MIN_YEAR, core::MAX_YEAR)));
        assert!(RANGES.contains(&format!("and {} per name", core::MAX_NAME_CHARS)));
        let count = |ranges: &str, end: &str| call(json!({ "ranges": ranges, "end": end })).unwrap();
        let days = "2026-01-05 to 2026-01-07; 2026-01-07 to 2026-01-09";
        assert_eq!(count(days, "auto")["ranges"][0]["days"], 3);
        assert_eq!(count(days, "excluded")["ranges"][0]["days"], 2);
        let times = "2026-01-05 09:00 to 10:00; 2026-01-05 10:00 to 11:00";
        assert_eq!(count(times, "auto")["overlap"], false);
        assert_eq!(count(times, "included")["overlapping_pairs"][0]["seconds"], 0);
        assert_eq!(count(times, "included")["overlapping_pairs"][0]["relation"], "meets");
        let order = |order: &str| call(json!({ "ranges": "03/04/2026 to 03/04/2026; 2026-01-01 to 2026-12-31", "date_order": order }));
        assert!(order("auto").unwrap_err().contains("date_order"));
        assert_eq!(order("day_first").unwrap()["ranges"][0]["start"], "2026-04-03");
        assert_eq!(order("month_first").unwrap()["ranges"][0]["start"], "2026-03-04");
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({})).unwrap_err().contains("at least two ranges"));
        assert!(call(json!({ "ranges": "2026-01-01 to 2026-01-02", "inclusive": true })).unwrap_err().contains("unknown field `inclusive`"));
        assert!(call(json!({ "ranges": "2026-01-01 to 2026-01-02", "end": "yes" })).unwrap_err().contains("end must be one of auto, included, excluded"));
    }
}
