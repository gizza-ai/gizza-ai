//! gizza-ai/excel-serial-date-converter: spreadsheet serial numbers to dates and
//! back. Thin wrapper: the chat schema is single-sourced from descriptor(); the
//! logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_excel_serial_date_converter_core as core;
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
    date_system: Option<String>,
    #[serde(default)]
    date_order: Option<String>,
}

/// Agents sometimes send 45292 or [45292, "2024-01-01"] instead of text.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde_json::Value;
    fn plain(v: &Value) -> Option<String> {
        match v {
            Value::String(s) => Some(s.clone()),
            // f64 prints 45292.0 as 45292, and never uses an exponent.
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
        serde::de::Error::custom("input must be text, for example \"45292\", \"2024-01-31\" or \"45292; 45293.5\"")
    })
}

#[derive(Serialize)]
struct Item {
    input: String,
    serial: Number,
    #[serde(skip_serializing_if = "Option::is_none")]
    date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    weekday: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
}

#[derive(Serialize)]
struct Resp {
    results: Vec<Item>,
}

/// 45292 instead of 45292.0. Serial numbers are finite and small.
fn number(n: f64) -> Number {
    match n.fract() == 0.0 {
        true => Number::from(n as i64),
        false => Number::from_f64(n).unwrap_or_else(|| Number::from(0)),
    }
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let convert = || {
        let options =
            core::Options::new(a.date_system.as_deref().unwrap_or(""), a.date_order.as_deref().unwrap_or(""))?;
        core::convert(&a.input, options)
    };
    let results = convert().map_err(SkillError::InvalidArgs)?;
    let item = |c: core::Conversion| Item {
        input: c.input,
        serial: number(c.serial),
        date: c.date,
        time: c.time,
        weekday: c.weekday,
        note: c.note,
    };
    Ok(Resp { results: results.into_iter().map(item).collect() })
}

const INPUT: &str = "A serial number such as \"45292\" or \"45292.5\", or a date such as \"2024-01-31\", with or without a time: \"2024-01-31 14:30\". The direction is detected: a plain number is always a serial number (\"2024\" is not read as a year), anything else is a date. For several values, in either direction, use separate lines, tabs or semicolons, not commas: \"45292; 45293.5; 2024-01-31\". At most 2000 values and 100000 characters; blank lines are skipped. Write numbers with a dot for decimals and without thousands separators or exponents. Dates need a day, a month and a four-digit year: 2024-01-31, 2024/1/31, 31 Jan 2024, January 31, 2024, or 1/31/2024 (see date_order). Month names must be in English. Times are 14:30, 14:30:15, 14:30:15.250 or 2:30 PM; digits after the milliseconds are dropped. A time alone, such as \"14:30\", gives the fraction of a day. Time zones and UTC offsets (Z, +02:00) are rejected, because serial numbers have none. If one value is wrong, the whole call fails and the error names it.";
const DATE_SYSTEM: &str = "How the spreadsheet counts days. excel-1900 (default): Excel on Windows and current Excel for Mac; 1 is 1900-01-01 and 2958465 is 9999-12-31. It counts a 1900-02-29 that never existed as 60, so 60 has no real date, and earlier numbers are one lower than in Google Sheets. excel-1904: workbooks with the 1904 option on, often from old Mac versions; 0 is 1904-01-01, 2957003 is 9999-12-31, and numbers are 1462 lower than in excel-1900. google-sheets: 0 is 1899-12-30, there is no false leap day, and negative whole numbers are earlier dates, back to 1582-10-15 (-115858); negative numbers with a time are rejected. From 1900-03-01 on, google-sheets and excel-1900 are the same. The number itself does not show its system: if dates are 4 years and 1 day off, use the other Excel system.";
const DATE_ORDER: &str = "How to read dates that end with the year, such as 03/04/2024 or 3.4.2024. auto (default) accepts them only if one reading is possible, as in 31/1/2024, and otherwise gives an error. mdy: month first, as in the US. dmy: day first. No effect on serial numbers, on dates that start with the year, or on month names.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("input").required().describe(INPUT))
        .param(
            Param::enumv("date_system", ["excel-1900", "excel-1904", "google-sheets"])
                .default("excel-1900")
                .describe(DATE_SYSTEM),
        )
        .param(Param::enumv("date_order", ["auto", "mdy", "dmy"]).default("auto").describe(DATE_ORDER))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct ExcelSerialDateConverter;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/excel-serial-date-converter",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert Excel and Google Sheets serial numbers to dates and dates to serial numbers",
    skill(
        description = "Convert Excel or Google Sheets serial date numbers to calendar dates, and dates to serial numbers, one value or a list, with times of day. Handles Excel's false leap day in 1900 and the 1904 date system. Returns results, one per value in the order given, each with input, serial (calculated ones have up to 15 significant digits), date (YYYY-MM-DD), time (HH:MM:SS, with .mmm if it is not a whole second), weekday (the real one, in English) and note. date and weekday are missing for a time without a date and for serial 60 in excel-1900, which is not a real day; time is missing for a date at midnight, unless a time was entered. Read the note if there is one: it explains a special case or a doubtful reading. Does not read spreadsheet files.",
        parameters = schema_json()
    ),
)]
impl ExcelSerialDateConverter {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "excel-serial-date-converter", run) {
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
                "date_system": { "type": "string", "enum": ["excel-1900", "excel-1904", "google-sheets"], "default": "excel-1900", "description": DATE_SYSTEM },
                "date_order": { "type": "string", "enum": ["auto", "mdy", "dmy"], "default": "auto", "description": DATE_ORDER }
            },
            "required": ["input"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes =
            run_skill(body.to_string().as_bytes(), "excel-serial-date-converter", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"]["results"].clone())
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "input": "45292.5\n2024-01-31\n14:24" })).unwrap(),
            json!([
                { "input": "45292.5", "serial": 45292.5, "date": "2024-01-01", "time": "12:00:00", "weekday": "Monday" },
                { "input": "2024-01-31", "serial": 45322, "date": "2024-01-31", "weekday": "Wednesday" },
                { "input": "14:24", "serial": 0.6, "time": "14:24:00" }
            ])
        );
        let phantom = &call(json!({ "input": "60" })).unwrap()[0];
        assert!(phantom.get("date").is_none() && phantom["note"].as_str().unwrap().contains("never existed"));
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(INPUT.contains(&format!("At most {} values and {} characters", core::MAX_VALUES, core::MAX_CHARS)));
        for (input, serial) in [
            ("45292; 45293.5; 2024-01-31", json!(45292)),
            ("2024/1/31", json!(45322)),
            ("31 Jan 2024", json!(45322)),
            ("January 31, 2024", json!(45322)),
            ("1/31/2024", json!(45322)),
            ("2024", json!(2024)),
        ] {
            assert!(INPUT.contains(input));
            assert_eq!(call(json!({ "input": input })).unwrap()[0]["serial"], serial);
        }
        for (system, input, date) in [
            ("excel-1900", "1", "1900-01-01"),
            ("excel-1900", "2958465", "9999-12-31"),
            ("excel-1904", "0", "1904-01-01"),
            ("excel-1904", "2957003", "9999-12-31"),
            ("google-sheets", "0", "1899-12-30"),
            ("google-sheets", "-115858", "1582-10-15"),
        ] {
            assert!(DATE_SYSTEM.contains(input) && DATE_SYSTEM.contains(date));
            assert_eq!(call(json!({ "input": input, "date_system": system })).unwrap()[0]["date"], date);
        }
        assert!(call(json!({ "input": "03/04/2024" })).is_err());
        assert_eq!(call(json!({ "input": "03/04/2024", "date_order": "mdy" })).unwrap()[0]["date"], "2024-03-04");
        assert_eq!(call(json!({ "input": "03/04/2024", "date_order": "dmy" })).unwrap()[0]["date"], "2024-04-03");
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        assert_eq!(call(json!({ "input": 45292 })).unwrap()[0]["date"], "2024-01-01");
        assert_eq!(call(json!({ "input": 45292.0, "date_system": null })).unwrap()[0]["serial"], 45292);
        assert_eq!(call(json!({ "input": [45292.75, "2024-01-31"] })).unwrap()[0]["time"], "18:00:00");
        assert!(call(json!({ "input": 1e300 })).unwrap_err().contains("outside the range"));
        assert!(call(json!({ "input": true })).unwrap_err().contains("input must be text"));
        assert!(call(json!({ "serial": 4 })).unwrap_err().contains("unknown field `serial`"));
        assert!(call(json!({ "input": "4", "date_system": "1904" })).unwrap_err().contains("excel-1904"));
        assert!(call(json!({})).unwrap_err().contains("missing field `input`"));
    }
}
