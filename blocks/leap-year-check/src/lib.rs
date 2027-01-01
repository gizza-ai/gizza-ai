//! gizza-ai/leap-year-check: is a year a leap year, by which rule, and how many are in a
//! range. Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_leap_year_check_core as core;
use serde::Deserialize;
use wafer_sdk::*;

/// The schema asks for text, but a single year often arrives as a number.
#[derive(Deserialize)]
#[serde(untagged)]
enum Years {
    Text(String),
    Number(i64),
}

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    years: Option<Years>,
    #[serde(default)]
    calendar: String,
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    let years = match a.years {
        Some(Years::Text(text)) => text,
        Some(Years::Number(n)) => n.to_string(),
        None => String::new(),
    };
    core::calculate(&years, &a.calendar).map_err(SkillError::InvalidArgs)
}

const YEARS: &str = "One year, a list, a range, or a mix, as text: \"2024\", \"1900, 2000, 2100\", \"2000 to 2050\", \"1996; 2000-2010\". Separate entries with commas, semicolons, new lines or \"and\"; at most 500 entries and 20000 characters. If one entry is wrong, the whole call fails and the error names it. A range includes its first and last year and can be written backwards. Write years with four digits, without a thousands separator: 24, '24, 2000-24 and 1,900 are errors, because the century or the meaning is not clear. Three digits (800) are fine; for earlier years write AD 24 or 0024. Years before AD 1: 44 BC or 44 BCE, or the astronomical year -43 (0 is 1 BC, -4 is 5 BC). If one end of a range has BC, write BC or AD at the other too (300 BC to 200 BC); in a list, BC applies only to the year it is written at. The limits are -99999 and 99999. Of a date (2024-02-29, 29/02/2024, February 29, 2024) only the year is used, with a note; a range between two dates counts whole years, not the 29ths of February between them. Write decades and centuries as ranges (1901 to 2000). Words such as today are errors.";
const CALENDAR: &str = "The leap year rule for all entries. gregorian: the calendar in general use today; divisible by 4, but not by 100 unless by 400. It is also applied to years before it began in October 1582 (proleptic Gregorian calendar, as in ISO 8601); a note says if the Julian rule gives another answer. julian: every year divisible by 4, as in Europe before 1582, in Britain until 1752 and in Russia until 1918. Leap years before about AD 8 were irregular in practice; the rule is applied all the same. Hebrew, Islamic, Chinese and other calendars are not supported.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("years").required().describe(YEARS))
        .param(Param::enumv("calendar", ["gregorian", "julian"]).default("gregorian").describe(CALENDAR))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct LeapYearCheck;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/leap-year-check",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Check if a year is a leap year and why, for one year, a list or a range",
    skill(
        description = "Check whether years are leap years, and why, and count or list the leap years in a range. Returns text (the answer in a sentence), calendar, years, ranges and notes. years has one result per single year, in the order given: input, year (a number; 0 is 1 BC and -4 is 5 BC), name (2024, AD 33, 44 BC), leap (true or false), days (365 or 366), rule (not_divisible_by_4, divisible_by_4, divisible_by_100 for a century year that is not a leap year, divisible_by_400), reason (a sentence), previous_leap_year and next_leap_year (not counting the year itself). ranges has one result per range: input, from, to, name, years (both ends included), leap_count, common_count, days (in all its years), leap_years (at most 1000 are listed for all ranges together; truncated is true if some are missing, but all are counted), skipped_century_count (century years that are not leap years), and the leap years before and after the range. Years in numbers use the numbering with a year 0; use name to show them to people. Read the notes: they say how unclear input was read and where the Julian calendar gives another answer. Not for leap seconds. To move a date by days or years use date-add-subtract; for the days between two dates use date-diff.",
        parameters = schema_json()
    ),
)]
impl LeapYearCheck {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "leap-year-check", run) {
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
                "years": { "type": "string", "description": YEARS },
                "calendar": { "type": "string", "enum": ["gregorian", "julian"], "default": "gregorian", "description": CALENDAR }
            },
            "required": ["years"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "leap-year-check", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // U.S. Naval Observatory: 2000 is a leap year. Python: leapdays(2000, 2011) is 3.
        assert_eq!(
            call(json!({ "years": "2000; 2000 to 2010" })).unwrap(),
            json!({
                "text": "Yes, 2000 is a leap year: it has 366 days. 2000 to 2010 has 3 leap years in 11 years (first and last year included).",
                "calendar": "gregorian",
                "years": [{
                    "input": "2000", "year": 2000, "name": "2000", "leap": true, "days": 366, "rule": "divisible_by_400",
                    "reason": "2000 is divisible by 400. Most years divisible by 100 are not leap years, but those divisible by 400 are.",
                    "previous_leap_year": 1996, "next_leap_year": 2004
                }],
                "ranges": [{
                    "input": "2000 to 2010", "from": 2000, "to": 2010, "name": "2000 to 2010", "years": 11, "leap_count": 3, "common_count": 8,
                    "days": 4018, "leap_years": [2000, 2004, 2008], "truncated": false, "skipped_century_count": 0,
                    "previous_leap_year": 1996, "next_leap_year": 2012
                }],
                "notes": []
            })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(YEARS.contains(&format!("at most {} entries and {} characters", core::MAX_ITEMS, core::MAX_CHARS)));
        assert!(YEARS.contains(&format!("-{0} and {0}", core::MAX_YEAR)));
        for ok in ["2024", "1900, 2000, 2100", "2000 to 2050", "1996; 2000-2010", "800", "AD 24", "0024", "44 BCE", "-43", "29/02/2024", "February 29, 2024"] {
            assert!(call(json!({ "years": ok })).is_ok(), "{ok}");
        }
        for wrong in ["24", "'24", "2000-24", "1,900", "today"] {
            assert!(call(json!({ "years": wrong })).is_err(), "{wrong}");
        }
    }

    #[test]
    fn year_as_a_number() {
        assert_eq!(call(json!({ "years": 1900 })).unwrap()["years"][0]["leap"], false);
        assert_eq!(call(json!({ "years": 1900, "calendar": "julian" })).unwrap()["years"][0]["leap"], true);
        assert!(call(json!({ "years": 24 })).unwrap_err().contains("century"));
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({})).unwrap_err().contains("Enter a year"));
        assert!(call(json!({ "years": "2024", "year": 2024 })).unwrap_err().contains("unknown field `year`"));
        assert!(call(json!({ "years": "2024", "calendar": "hebrew" })).unwrap_err().contains("calendar must be gregorian or julian"));
    }
}
