//! gizza-ai/julian-date: calendar dates to astronomical Julian Dates and back.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_julian_date_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Number;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    input: String,
    #[serde(default)]
    number_type: Option<String>,
    #[serde(default)]
    calendar: Option<String>,
    #[serde(default)]
    date_order: Option<String>,
}

/// Agents sometimes send 2451545 or [2451545, "2000-01-01"] instead of text.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde_json::Value;
    fn plain(v: &Value) -> Option<String> {
        match v {
            Value::String(s) => Some(s.clone()),
            // f64 prints 2451545.0 as 2451545, and never uses an exponent.
            Value::Number(n) if n.is_f64() => n.as_f64().map(|f| f.to_string()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        }
    }
    let value = Value::deserialize(d)?;
    let text = match &value {
        Value::Array(list) => list.iter().map(plain).collect::<Option<Vec<_>>>().map(|l| l.join("\n")),
        other => plain(other),
    };
    text.ok_or_else(|| {
        serde::de::Error::custom("input must be text, for example \"2451545\", \"2000-01-01 12:00\" or \"2451545; 2000-01-01\"")
    })
}

#[derive(Serialize)]
struct Item {
    input: String,
    jd: Number,
    mjd: Number,
    jdn: i64,
    date: String,
    time_ut: String,
    calendar: &'static str,
    weekday: &'static str,
    day_of_year: i64,
    gregorian_date: String,
    julian_calendar_date: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

#[derive(Serialize)]
struct Resp {
    results: Vec<Item>,
}

/// 2451545 instead of 2451545.0. The numbers are finite and small.
fn number(n: f64) -> Number {
    match n.fract() == 0.0 {
        true => Number::from(n as i64),
        false => Number::from_f64(n).unwrap_or_else(|| Number::from(0)),
    }
}

fn now_ms() -> Option<i64> {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?;
    i64::try_from(since.as_millis()).ok()
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let convert = || {
        let blank = |o: &Option<String>| o.clone().unwrap_or_default();
        let options = core::Options::new(&blank(&a.number_type), &blank(&a.calendar), &blank(&a.date_order))?;
        core::convert(&a.input, options, now_ms())
    };
    let results = convert().map_err(SkillError::InvalidArgs)?;
    let item = |c: core::Conversion| Item {
        input: c.input,
        jd: number(c.jd),
        mjd: number(c.mjd),
        jdn: c.jdn,
        date: c.date,
        time_ut: c.time,
        calendar: c.calendar,
        weekday: c.weekday,
        day_of_year: c.day_of_year,
        gregorian_date: c.gregorian_date,
        julian_calendar_date: c.julian_calendar_date,
        notes: c.notes.into_iter().chain(c.noon_note).collect(),
    };
    Ok(Resp { results: results.into_iter().map(item).collect() })
}

const INPUT: &str = "A Julian Date such as \"2451545\" or \"2451545.25\", a Modified Julian Date such as \"MJD 51544.5\", or a calendar date such as \"2000-01-01 12:00\"; \"now\" is the current time. The direction is detected: numbers become dates and dates become Julian Dates. Several values, in either direction, go on separate lines or between semicolons, not commas; at most 500 values and 50000 characters. If one value is wrong, the whole call fails and the error names it. Times are in UT (UTC is close enough: they differ by less than 1 s) unless a UTC offset follows, as in \"2000-01-01 07:00-05:00\"; names such as EST are rejected. A date without a time is taken at 00:00 UT, so its JD ends in .5. Times are 14:30, 14:30:15.250 or 2:30 PM; digits after the milliseconds are dropped. The day can have decimals instead of a time: \"1957 October 4.81\". Dates: 2000-01-31, 31 Jan 2000, January 31, 2000, 1/31/2000 (see date_order), or year and day of the year, 2000-031. Month names must be in English. Years need at least 3 digits, unless BC or AD is written: 0033, or \"33 AD\". Years BC: \"44 BC March 15\", or the astronomical year -43 as in \"-0043-03-15\" (0 is 1 BC). Write numbers with a dot for decimals, without exponents; 2,451,545.5 is accepted, but 60,310 is an error. The range is JD -1931076.5 to 5373484.5, the years -9999 to 9999.";
const NUMBER_TYPE: &str = "What a number without a label is. auto (default): a Julian Date if it is 1000000 or more; a smaller or negative number such as 60310 or 0 could be a JD or an MJD and is an error that shows both readings. jd: always a Julian Date. mjd: always a Modified Julian Date (MJD = JD - 2400000.5). A label in the input, as in \"MJD 60310\" or \"JD 0\", takes precedence. No effect on dates. A 7-digit number such as 2024060 is read as a JD, not as day 60 of 2024, with a note; write 2024-060 for the day of the year.";
const CALENDAR: &str = "The calendar of the date, both entered and returned. historical (default), as astronomers and historians usually do: Julian calendar up to 1582-10-04, Gregorian from the next day, 1582-10-15; the days between are an error. Some countries changed later, such as Britain in 1752: for their older dates, use julian. gregorian: Gregorian also before 1582, as in ISO 8601 and most software, such as Python. julian: Julian calendar for all dates. This Julian calendar is not the Julian Date: it is the calendar with a leap year every 4 years.";
const DATE_ORDER: &str = "How to read dates that end with the year, such as 03/04/2024 or 3.4.2024. auto (default) accepts them only if one reading is possible, as in 31/1/2024, and otherwise gives an error. mdy: month first, as in the US. dmy: day first. No effect on numbers, on dates that start with the year, or on month names.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("input").required().describe(INPUT))
        .param(Param::enumv("number_type", core::NUMBER_TYPES).default("auto").describe(NUMBER_TYPE))
        .param(Param::enumv("calendar", core::CALENDARS).default("historical").describe(CALENDAR))
        .param(Param::enumv("date_order", core::DATE_ORDERS).default("auto").describe(DATE_ORDER))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct JulianDate;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/julian-date",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert calendar dates to Julian Date, MJD and Julian Day Number, and back",
    skill(
        description = "Convert calendar dates and times to the astronomical Julian Date (JD), Modified Julian Date (MJD) and Julian Day Number (JDN), and JD or MJD to dates, one value or a list. Returns results, one per value in the order given, each with input, jd and mjd (to 8 decimals, about 1 ms), jdn (the JD at noon of the date), date (YYYY-MM-DD, with a minus sign before year 0), time_ut (HH:MM:SS, with .mmm if it is not a whole second; always UT), calendar (gregorian or julian: the one that date and day_of_year are in), weekday (in English), day_of_year, gregorian_date, julian_calendar_date and notes. Read the notes if there are any: they say how doubtful input was read. Julian Days start at noon: before noon, the day in progress is jdn - 1, which is jd rounded down. Not included: leap seconds and conversion to TT or TDB, light-travel corrections (HJD, BJD), and other day counts such as RJD or spreadsheet dates. In logistics, food packing and the military, a \"Julian date\" is often a year and a day of the year; day_of_year gives that day.",
        parameters = schema_json()
    ),
)]
impl JulianDate {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "julian-date", run) {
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
                "input": { "type": "string", "description": INPUT },
                "number_type": { "type": "string", "enum": ["auto", "jd", "mjd"], "default": "auto", "description": NUMBER_TYPE },
                "calendar": { "type": "string", "enum": ["historical", "gregorian", "julian"], "default": "historical", "description": CALENDAR },
                "date_order": { "type": "string", "enum": ["auto", "mdy", "dmy"], "default": "auto", "description": DATE_ORDER }
            },
            "required": ["input"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "julian-date", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"]["results"].clone())
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "input": "2000-01-01 12:00\nMJD 51544.75" })).unwrap(),
            json!([
                {
                    "input": "2000-01-01 12:00", "jd": 2451545, "mjd": 51544.5, "jdn": 2451545, "date": "2000-01-01",
                    "time_ut": "12:00:00", "calendar": "gregorian", "weekday": "Saturday", "day_of_year": 1,
                    "gregorian_date": "2000-01-01", "julian_calendar_date": "1999-12-19"
                },
                {
                    "input": "MJD 51544.75", "jd": 2451545.25, "mjd": 51544.75, "jdn": 2451545, "date": "2000-01-01",
                    "time_ut": "18:00:00", "calendar": "gregorian", "weekday": "Saturday", "day_of_year": 1,
                    "gregorian_date": "2000-01-01", "julian_calendar_date": "1999-12-19"
                }
            ])
        );
        let r = call(json!({ "input": "2000-01-01" })).unwrap();
        assert!(r[0]["notes"][0].as_str().unwrap().contains("No time was entered"));
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(INPUT.contains(&format!("at most {} values and {} characters", core::MAX_VALUES, core::MAX_CHARS)));
        assert!(NUMBER_TYPE.contains(&core::MIN_PLAIN_JD.to_string()));
        for (input, jd) in [
            ("2451545.25", 2451545.25),
            ("MJD 51544.5", 2451545.0),
            ("2000-01-01 12:00", 2451545.0),
            ("2000-01-01 07:00-05:00", 2451545.0),
            ("1957 October 4.81", 2436116.31),
            ("2000-01-31", 2451574.5),
            ("31 Jan 2000", 2451574.5),
            ("January 31, 2000", 2451574.5),
            ("1/31/2000", 2451574.5),
            ("2000-031", 2451574.5),
            ("44 BC March 15", 1705425.5),
            ("-0043-03-15", 1705425.5),
            ("2,451,545.5", 2451545.5),
        ] {
            assert!(INPUT.contains(input), "{input}");
            assert_eq!(call(json!({ "input": input })).unwrap()[0]["jd"].as_f64(), Some(jd), "{input}");
        }
        assert!(call(json!({ "input": "60,310" })).is_err());
        assert!(call(json!({ "input": "2000-01-01 07:00 EST" })).is_err());
        for (input, date) in [("MJD 60310", "2024-01-01"), ("JD 0", "-4712-01-01"), ("2024-060", "2024-02-29")] {
            assert!(NUMBER_TYPE.contains(input));
            assert_eq!(call(json!({ "input": input })).unwrap()[0]["date"], date);
        }
        assert!(call(json!({ "input": "60310" })).is_err() && call(json!({ "input": "0" })).is_err());
        assert_eq!(call(json!({ "input": "60310", "number_type": "mjd" })).unwrap()[0]["date"], "2024-01-01");
        assert!(call(json!({ "input": "1582-10-10" })).is_err());
        assert_eq!(call(json!({ "input": "1582-10-04" })).unwrap()[0]["calendar"], "julian");
        assert_eq!(call(json!({ "input": "1582-10-15" })).unwrap()[0]["calendar"], "gregorian");
        assert_eq!(call(json!({ "input": "1066-10-14", "calendar": "gregorian" })).unwrap()[0]["calendar"], "gregorian");
        assert!(call(json!({ "input": "03/04/2024" })).is_err());
        assert_eq!(call(json!({ "input": "03/04/2024", "date_order": "mdy" })).unwrap()[0]["date"], "2024-03-04");
        assert_eq!(call(json!({ "input": "03/04/2024", "date_order": "dmy" })).unwrap()[0]["date"], "2024-04-03");
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        assert_eq!(call(json!({ "input": 2451545 })).unwrap()[0]["date"], "2000-01-01");
        assert_eq!(call(json!({ "input": 2451545.0, "number_type": null })).unwrap()[0]["jd"], 2451545);
        assert_eq!(call(json!({ "input": [2451545.75, "2000-01-31"] })).unwrap()[0]["time_ut"], "06:00:00");
        assert!(call(json!({ "input": 1e300 })).unwrap_err().contains("out of range"));
        assert!(call(json!({ "input": true })).unwrap_err().contains("input must be text"));
        assert!(call(json!({ "jd": 4 })).unwrap_err().contains("unknown field `jd`"));
        assert!(call(json!({ "input": "2451545", "calendar": "iso" })).unwrap_err().contains("gregorian"));
        assert!(call(json!({})).unwrap_err().contains("missing field `input`"));
    }

    #[test]
    fn now_is_after_this_was_written() {
        let r = call(json!({ "input": "now" })).unwrap();
        assert!(r[0]["jd"].as_f64().unwrap() > 2_461_390.5);
    }
}
