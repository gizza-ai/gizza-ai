//! gizza-ai/easter-date: Easter in the Western and the Orthodox church, and the days that move
//! with it. Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_easter_date_core as core;
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    /// The schema asks for text, but a single year often arrives as a number.
    #[serde(default)]
    years: serde_json::Value,
    #[serde(default)]
    church: String,
    #[serde(default)]
    day: String,
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    let years = match &a.years {
        serde_json::Value::Null => String::new(),
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Number(n) => match n.as_f64() {
            Some(f) if f.fract() == 0.0 && f.abs() < 1e15 => format!("{f:.0}"),
            _ => n.to_string(),
        },
        _ => return Err(SkillError::InvalidArgs("years must be text, such as \"2027\", \"2025, 2027\" or \"2025 to 2030\".".into())),
    };
    core::calculate(&years, &a.church, &a.day).map_err(SkillError::InvalidArgs)
}

const YEARS: &str = "One year, a list, a range, or a mix, as text: \"2027\", \"2025, 2027, 2030\", \"2025 to 2030\", \"2025-2030\". Years from 1583 (the first full year of the Gregorian calendar) to 4099, with four digits; at most 500 different years and 20000 characters. A range includes its first and last year; if the later year comes first, it is turned around, with a note. Separate list entries with commas, semicolons, new lines, & or \"and\"; repeated years are listed once, with a note. Words that may stand before a year: Year, Easter, Easter Sunday, in, When is Easter in, Date of Easter in. Errors: 27 or '27 (no century), 2025-30, 2,027, a date (2027-03-28: enter only its year), two years with only a space or a slash between them, 2020s, next year (there is no clock). If one entry is wrong, the whole call fails and the error names it.";
const CHURCH: &str = "Which Easter to give. western: the Gregorian rules of the Catholic and Protestant churches. orthodox: the Julian reckoning of nearly all Orthodox churches (the Orthodox Church of Finland uses the Western date); its dates are given as Gregorian dates, and also in the Julian calendar. both: the two, and how many weeks later Orthodox Easter is.";
const DAY: &str = "all, or the one day that you need. Each is counted from the Easter of its own church: clean_monday (48 days before; the start of Orthodox Lent, not for western), ash_wednesday (46 before), palm_sunday (7 before), good_friday (2 before), easter_sunday, easter_monday (1 after), ascension (39 after), pentecost (49 after), whit_monday (50 after), corpus_christi (60 after). Ash Wednesday and Corpus Christi are Western days; for orthodox they are only counted, with a note. Ascension and Corpus Christi are given on the traditional Thursday; in some countries, the Catholic church celebrates on the Sunday after it.";

fn descriptor() -> ToolDescriptor {
    let mut days = ["all"; core::DAYS.len() + 1];
    for (key, day) in days.iter_mut().skip(1).zip(&core::DAYS) {
        *key = day.key;
    }
    ToolDescriptor::new(Input::None)
        .param(Param::string("years").required().describe(YEARS))
        .param(Param::enumv("church", ["both", "western", "orthodox"]).default("both").describe(CHURCH))
        .param(Param::enumv("day", days).default("all").describe(DAY))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct EasterDate;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/easter-date",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Date of Western and Orthodox Easter for any year, with Ash Wednesday, Good Friday, Pentecost and more",
    skill(
        description = "Date of Easter in the Western and the Orthodox church for one year, a list or a range from 1583 to 4099, with the days that move with it: Ash Wednesday, Palm Sunday, Good Friday, Easter Monday, Ascension, Pentecost, Whit Monday, Corpus Christi and the Orthodox Clean Monday. Returns text (the answer in sentences; for several years only a summary, the dates are in years), church, days, years and notes. days explains each key: name, days_from_easter, weekday (always the same) and kept_by (western, orthodox or both). years has one result per year: year, western and orthodox (each a date per day key, as YYYY-MM-DD in the Gregorian calendar), orthodox_in_julian_calendar (the same Orthodox days as Julian dates: do not mix them up) and orthodox_weeks_later (0 if both are on the same day). Each church counts from its own Easter. Read the notes. For many years, choose one day and one church to keep the result short. It does not say which days are public holidays: that differs by country. Not for Passover or the full moon.",
        parameters = schema_json()
    ),
)]
impl EasterDate {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "easter-date", run) {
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
                "church": { "type": "string", "enum": ["both", "western", "orthodox"], "default": "both", "description": CHURCH },
                "day": {
                    "type": "string",
                    "enum": ["all", "clean_monday", "ash_wednesday", "palm_sunday", "good_friday", "easter_sunday", "easter_monday", "ascension", "pentecost", "whit_monday", "corpus_christi"],
                    "default": "all", "description": DAY
                }
            },
            "required": ["years"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "easter-date", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// 2027: dates from python-dateutil 4.0.0, 2 days before each Easter.
    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "years": "2027", "day": "good_friday" })).unwrap(),
            json!({
                "text": "Western Good Friday 2027: Friday 26 March 2027. Orthodox Good Friday 2027: Friday 30 April 2027 (17 April in the Julian calendar). Orthodox Easter is 5 weeks later than Western Easter.",
                "church": "both",
                "days": [{ "key": "good_friday", "name": "Good Friday", "days_from_easter": -2, "weekday": "Friday", "kept_by": "both" }],
                "years": [{
                    "year": 2027,
                    "western": { "good_friday": "2027-03-26" },
                    "orthodox": { "good_friday": "2027-04-30" },
                    "orthodox_in_julian_calendar": { "good_friday": "2027-04-17" },
                    "orthodox_weeks_later": 5
                }],
                "notes": []
            })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(YEARS.contains(&format!("at most {} different years and {} characters", core::MAX_YEARS, core::MAX_CHARS)));
        assert!(YEARS.contains(&format!("from {} (", core::FIRST_YEAR)) && YEARS.contains(&format!("to {},", core::LAST_YEAR)));
        for ok in ["2025, 2027, 2030", "2025 to 2030", "2025-2030", "2025; 2026", "2025 & 2026", "2025 and 2026", "Year 2027", "Easter 2027", "in 2027", "When is Easter in 2027", "Date of Easter in 2027", "Easter Sunday 2027"] {
            assert!(call(json!({ "years": ok })).is_ok(), "{ok}");
        }
        for wrong in ["27", "'27", "2025-30", "2,027", "2027-03-28", "2025 2026", "2025/2026", "2020s", "next year"] {
            assert!(call(json!({ "years": wrong })).is_err(), "{wrong}");
        }
        for d in core::DAYS {
            let n = d.days_from_easter;
            let part = match n {
                0 => d.key.to_string(),
                1.. => format!("{} ({n} after", d.key),
                _ if d.key == "clean_monday" => format!("{} ({} days before", d.key, -n),
                _ => format!("{} ({} before", d.key, -n),
            };
            assert!(DAY.contains(&part), "{part}");
        }
    }

    #[test]
    fn other_types_and_arguments() {
        assert_eq!(call(json!({ "years": 2027, "church": "western" })).unwrap()["years"][0]["western"]["easter_sunday"], "2027-03-28");
        assert!(call(json!({ "years": 2027.0 })).is_ok());
        assert!(call(json!({ "years": 27 })).unwrap_err().contains("no century"));
        assert!(call(json!({ "years": 2027.5 })).is_err());
        assert!(call(json!({ "years": [2027] })).unwrap_err().contains("must be text"));
        assert!(call(json!({})).unwrap_err().contains("Enter a year"));
        assert!(call(json!({ "years": "2027", "year": 2027 })).unwrap_err().contains("unknown field `year`"));
    }
}
