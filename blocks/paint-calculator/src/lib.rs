//! gizza-ai/paint-calculator: how much paint a room needs. Thin wrapper: the chat schema is
//! single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_paint_calculator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    surface: String,
    #[serde(deserialize_with = "text")]
    size: String,
    #[serde(deserialize_with = "text")]
    doors: String,
    #[serde(deserialize_with = "text")]
    windows: String,
    #[serde(deserialize_with = "text")]
    ceiling: String,
    #[serde(deserialize_with = "number")]
    coats: Option<f64>,
    #[serde(deserialize_with = "text")]
    coverage: String,
    #[serde(deserialize_with = "text")]
    can_size: String,
    #[serde(deserialize_with = "number")]
    extra_percent: Option<f64>,
}

/// A bare number is kept: it can be a number of doors, and else core says what is missing.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        // 2.0 doors are 2 doors.
        Value::Number(n) => Ok(n.as_f64().map_or_else(|| n.to_string(), |v| v.to_string())),
        Value::Bool(b) => Ok(b.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("surface, size, doors, windows, ceiling, coverage and can_size must be text, such as \"12 ft x 15 ft x 8 ft\"; put a semicolon between several sizes")),
    }
}

/// The CLI passes unusual numbers through as text and agents send "10%". What is not a
/// number becomes NaN, so that core gives its own message about the allowed range.
fn number<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::Null => None,
        Value::Number(n) => n.as_f64(),
        Value::String(s) => core::number(&s),
        _ => Some(f64::NAN),
    })
}

fn run(a: Args) -> Result<core::Estimate, SkillError> {
    core::calculate(&core::Input {
        surface: &a.surface,
        size: &a.size,
        doors: &a.doors,
        windows: &a.windows,
        ceiling: &a.ceiling,
        coats: a.coats,
        coverage: &a.coverage,
        can_size: &a.can_size,
        extra_percent: a.extra_percent,
    })
    .map_err(SkillError::InvalidArgs)
}

const SURFACE: &str = "What size describes. room: a rectangular room as length x width x height; all four walls are counted (perimeter x height). walls: single walls as length x height each, or areas you already know. For a room that is not rectangular use walls with the total length of all walls x height; for a ceiling alone use walls with its length x width.";
const SIZE: &str = "The measurements with units, with an x between them. For surface room: \"12 ft x 15 ft x 8 ft\" (length x width x height; a floor area is not enough). For surface walls: \"12 ft x 8 ft; 10 ft x 8 ft\" or \"400 sq ft\". Put a semicolon between several rooms or walls; \"2 x 12 ft x 8 ft\" is two equal walls. Units: ft or ', in or \", yd, m, cm, mm; areas in sq ft, sq yd or m2. 8 feet 6 inches is 8'6\", 8 ft 6 in or 8.5 ft, not 8.6 ft. If only some numbers have a unit, as in \"12 x 15 x 8 ft\", the others get the same one and a note says so; without any unit it is an error. \"1,500 sq ft\" is read as 1500 and \"2,5 m\" as 2.5, with a note; \"1,500 mm\", \"1,500 m2\", \"1.500 m2\" and ranges are errors. Each measurement from 1 cm to 1,000 m (for a room at least 50 cm), all walls together and all ceilings together up to 1,000,000 m2 each; at most 100 entries and 2000 characters.";
const DOORS: &str = "Doors that are not painted, subtracted from the walls. A number alone is how many standard doors of 21 sq ft (1.95 m2, 3 x 7 ft) there are: \"2\". Or their sizes as width x height with units: \"3 ft x 7 ft; 2 x 80 cm x 200 cm\", or an area: \"40 sq ft\". At most 100 equal ones, 100 entries and 2000 characters. Default: none. A door larger than the largest wall, or doors and windows that cover all walls, are errors.";
const WINDOWS: &str = "Windows, subtracted from the walls. A number alone is how many standard windows of 15 sq ft (1.39 m2, 3 x 5 ft) there are: \"2\". Or their sizes as width x height with units: \"4 ft x 5 ft; 2 x 90 cm x 120 cm\", or an area: \"30 sq ft\". At most 100 equal ones, 100 entries and 2000 characters. Default: none. The same rules as for doors.";
const CEILING: &str = "Whether to add the ceiling (length x width), only for surface room. none (default): walls only. same_paint: walls and ceiling share the cans. separate_paint: the cans are counted for each. The ceiling gets the same number of coats and the same coverage as the walls; if they differ, calculate it on its own with surface walls.";
const COATS: &str = "Number of coats, a whole number from 1 to 10. Default 2. The coverage is per coat, so 2 coats need twice the paint.";
const COVERAGE: &str = "How much area the paint covers in one coat, from the can: \"400 sq ft/gal\" or \"12 m2/L\". gal is the US gallon (3.785 L); write \"imperial gal\" for the UK one (4.546 L). Default: 350 sq ft/gal, or 10 m2/L if every measurement in size is metric. Paint makers state about 350 to 450 sq ft/gal and 10 to 17 m2/L on smooth walls; rough, new or bare walls take more paint, so use less, such as 250 sq ft/gal. A number alone from 200 to 600 is read as sq ft/gal and from 5 to 20 as m2/L, with a note; other numbers alone and a range such as 350-400 are errors. From 1 to 30 m2/L (41 to 1,222 sq ft/gal); at most 200 characters.";
const CAN_SIZE: &str = "Size of the cans to count, with a unit: \"1 gal\", \"5 gal\", \"1 qt\", \"2.5 L\", \"1 imperial gal\". gal and qt are US units. Whole cans are rounded up once, at the end, for each kind of paint. Default: 1 gal if coverage is per US gallon or quart, else 2.5 L. The result also gives the count for other common sizes. A number without a unit is an error. From 0.1 L to 250 L; at most 200 characters.";
const EXTRA: &str = "Extra paint for touch-ups, waste or a rough wall, as a percentage from 0 to 50. Default 0; 10 is common advice. 10 means 10%; a value between 0 and 1 or between 1 and 2 is an error, because 0.1 or 1.1 could also mean 10%.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::enumv("surface", core::SURFACES).required().describe(SURFACE))
        .param(Param::string("size").required().describe(SIZE))
        .param(Param::string("doors").describe(DOORS))
        .param(Param::string("windows").describe(WINDOWS))
        .param(Param::enumv("ceiling", core::CEILINGS).default("none").describe(CEILING))
        .param(Param::integer("coats").min(1.0).max(core::MAX_COATS).default(2).describe(COATS))
        .param(Param::string("coverage").describe(COVERAGE))
        .param(Param::string("can_size").describe(CAN_SIZE))
        .param(Param::number("extra_percent").min(0.0).max(core::MAX_EXTRA).default(0.0).describe(EXTRA))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct PaintCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/paint-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate how much paint a room or some walls need, in liters, US gallons and whole cans",
    skill(
        description = "Calculate how much paint a room or some walls need, in US gallons, liters and whole cans. Takes the size of the room (length x width x height) or of single walls with units, the doors and windows to subtract, the number of coats (2 unless you set it), the coverage of the paint (350 sq ft per US gallon or 10 m2 per liter unless you set it) and optionally the ceiling. Returns summary, how size, doors and windows were read, the areas in sq ft and m2 (walls, openings, ceiling, area_to_paint for one coat), coats, coverage per US gallon and per liter, us_gallons and liters for all coats (not rounded), can_size and cans (rounded up at the end), paints (one entry, or two if the ceiling has a separate paint, each with area, amount, cans, other_can_sizes and, if can_size was not set, least_left_over) and notes: read them, they say how unclear input was read. It is an estimate: the texture and color of the wall change the coverage. For primer, call it with 1 coat and the coverage of the primer. It does not count trim or prices.",
        parameters = schema_json()
    ),
)]
impl PaintCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "paint-calculator", run) {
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
                "surface": { "type": "string", "enum": ["room", "walls"], "description": SURFACE },
                "size": { "type": "string", "description": SIZE },
                "doors": { "type": "string", "description": DOORS },
                "windows": { "type": "string", "description": WINDOWS },
                "ceiling": { "type": "string", "enum": ["none", "same_paint", "separate_paint"], "default": "none", "description": CEILING },
                "coats": { "type": "integer", "minimum": 1, "maximum": 10, "default": 2, "description": COATS },
                "coverage": { "type": "string", "description": COVERAGE },
                "can_size": { "type": "string", "description": CAN_SIZE },
                "extra_percent": { "type": "number", "minimum": 0, "maximum": 50, "default": 0.0, "description": EXTRA }
            },
            "required": ["surface", "size"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "paint-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// thisoldhouse.com: a 20 x 10 ft room, 8 ft high, with 60 sq ft of doors and windows has 420 sq ft
    /// to paint; two coats at 400 sq ft per gallon are 2.1 gallons: 3 gallons, or 2 and a quart.
    #[test]
    fn response() {
        let r = call(json!({ "surface": "room", "size": "20 ft x 10 ft x 8 ft", "doors": "2 x 20 sq ft", "windows": "2 x 10 sq ft", "coverage": "400 sq ft/gal" })).unwrap();
        assert_eq!((&r["wall_area_sq_ft"], &r["area_to_paint_sq_ft"], &r["us_gallons"], &r["cans"], &r["can_size"]), (&json!(480.0), &json!(420.0), &json!(2.1), &json!(3), &json!("1 US gal")));
        assert_eq!(r["paints"][0]["least_left_over"], json!([{ "can_size": "1 US gal", "count": 2 }, { "can_size": "1 US qt", "count": 1 }]));
        assert_eq!(r["size_read_as"], "20 ft long × 10 ft wide × 8 ft high");
    }

    #[test]
    fn numbers_as_text_and_text_as_numbers() {
        for (doors, coats, extra) in [(json!(2), json!(3), json!(10)), (json!("2"), json!("3"), json!("10%")), (json!(2.0), json!(3.0), json!(10.0)), (json!("2 doors"), json!(3), json!("10"))] {
            let r = call(json!({ "surface": "room", "size": "12 ft x 15 ft x 8 ft", "doors": doors, "coats": coats, "extra_percent": extra, "coverage": 350, "windows": null })).unwrap();
            assert_eq!((&r["openings_area_sq_ft"], &r["coats"], &r["extra_percent"], &r["coverage_sq_ft_per_us_gallon"]), (&json!(42.0), &json!(3), &json!(10.0), &json!(350.0)));
        }
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_LIST_CHARS, core::MAX_ITEMS, core::MAX_COUNT, core::MIN_LENGTH, core::MAX_LENGTH, core::MAX_AREA), (200, 2000, 100, 100.0, 0.01, 1000.0, 1e6));
        assert_eq!((core::DOOR, core::WINDOW, core::DEFAULT_COATS, core::MAX_COATS, core::MIN_COVERAGE, core::MAX_COVERAGE), (21.0, 15.0, 2.0, 10.0, 1.0, 30.0));
        for (surface, size, coverage, can) in [("room", "12 ft x 15 ft x 8 ft", 350.0, "1 US gal"), ("room", "12 x 15 x 8 ft", 350.0, "1 US gal"), ("walls", "12 ft x 8 ft; 10 ft x 8 ft", 350.0, "1 US gal"), ("walls", "1,500 sq ft", 350.0, "1 US gal"), ("walls", "2,5 m x 3 m", 407.4584, "2.5 L"), ("room", "4 m x 5 m x 8 ft", 350.0, "1 US gal")] {
            let r = call(json!({ "surface": surface, "size": size })).unwrap();
            assert!((r["coverage_sq_ft_per_us_gallon"].as_f64().unwrap() - coverage).abs() < 1e-3, "{size}");
            assert_eq!((&r["can_size"], &r["coats"]), (&json!(can), &json!(2)), "{size}");
        }
        for size in ["8 x 10", "1,500 mm x 2 m", "1,500 m2", "1.500 m2", "10-12 ft x 8 ft"] {
            assert!(call(json!({ "surface": "walls", "size": size })).is_err(), "{size}");
        }
        for doors in ["2", "3 ft x 7 ft; 2 x 80 cm x 200 cm", "40 sq ft", "4 ft x 5 ft; 2 x 90 cm x 120 cm"] {
            assert!(call(json!({ "surface": "room", "size": "12 ft x 15 ft x 8 ft", "doors": doors })).is_ok(), "{doors}");
        }
        for can in ["1 gal", "5 gal", "1 qt", "2.5 L", "1 imperial gal"] {
            assert!(call(json!({ "surface": "walls", "size": "400 sq ft", "can_size": can, "coverage": "12 m2/L" })).is_ok(), "{can}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "surface is missing"),
            (json!({ "surface": "room" }), "size is missing"),
            (json!({ "surface": "room", "size": 10 }), "\"10\" has no unit"),
            (json!({ "surface": "room", "size": [10, 10, 4] }), "must be text"),
            (json!({ "surface": "walls", "size": "400 sq ft", "coats": 11 }), "from 1 to 10"),
            (json!({ "surface": "walls", "size": "400 sq ft", "coats": "two" }), "from 1 to 10"),
            (json!({ "surface": "walls", "size": "400 sq ft", "extra_percent": 51 }), "from 0 to 50"),
            (json!({ "surface": "room", "size": "3 m x 4 m x 2.5 m", "ceiling": true }), "Use none, same_paint"),
            (json!({ "surface": "walls", "size": "400 sq ft", "can_size": 5 }), "gallons or liters"),
            (json!({ "surface": "walls", "area": "400 sq ft" }), "unknown field `area`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
