//! gizza-ai/plus-code: Google Plus Codes (Open Location Code), both ways. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_plus_code_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    location: String,
    #[serde(deserialize_with = "text")]
    reference: String,
    #[serde(deserialize_with = "digits")]
    digits: String,
}

fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        _ => Err(serde::de::Error::custom("location and reference must be text, such as \"47.3656, 8.5248\" (latitude first) or \"8FVC9G8F+6W\"")),
    }
}

/// Text, or a JSON number: 11 and 11.0 are "11".
fn digits<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.as_f64().unwrap_or(f64::NAN).to_string()),
        _ => Err(serde::de::Error::custom("digits must be text, such as \"10\"")),
    }
}

fn run(a: Args) -> Result<core::PlusCode, SkillError> {
    core::convert(&core::Input { location: &a.location, reference: &a.reference, digits: &a.digits }).map_err(SkillError::InvalidArgs)
}

const LOCATION: &str = "What to convert: coordinates, which are encoded, or one Plus Code, which is decoded. Coordinates: latitude first, then longitude, as decimal degrees \"47.3656, 8.5248\" (south and west negative) or degrees, minutes and seconds with letters \"47°21'56.0\\\"N 8°31'29.3\\\"E\". Swapped order is only noticed if the latitude is outside -90 to 90, which is an error. A longitude beyond 180, up to 360, is taken around the globe, with a note. Plus Code: full \"8FVC9G8F+6W\", with padding \"8FVC0000+\", or a plus.codes link; upper or lower case. The + is required. A short code such as \"9G8F+6W\" also needs reference. A town name next to a code is ignored, with a note, and decimal coordinates next to a code are an error; addresses and place names are not looked up. One place at a time, at most 200 characters.";
const REFERENCE: &str = "A point near the place, as coordinates \"47.4, 8.6\" or a full Plus Code; not a place name and not a short code. Required for a short code: the nearest match is returned, which is the right one only if this point is within 10° of the place if 2 digits are missing before the +, 0.5° (about 56 km) if 4 are missing, 0.025° (2.8 km) if 6, and 0.00125° (139 m) if 8. For the coordinates of the town that comes with the code, ask the user or use a reliable source; do not guess. Optional for coordinates or a full code: the result then has the short codes that work near this point, if it is within 0.3° of the center in latitude and longitude and the code has at least 8 digits. At most 200 characters.";
const DIGITS: &str = "Length of the code made from coordinates, without the +. Cell size at the equator: \"2\" 2226 km, \"4\" 111 km, \"6\" 5.6 km, \"8\" 278 m, \"10\" 13.9 m (default, the usual length), \"11\" 2.8 x 3.5 m, \"12\" 56 x 87 cm, \"13\" 11 x 22 cm, \"14\" 2 x 5 cm, \"15\" 4 x 14 mm. 3, 5, 7 and 9 do not exist. If location is a Plus Code, this is ignored.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("location").required().describe(LOCATION))
        .param(Param::string("reference").describe(REFERENCE))
        .param(Param::enumv("digits", core::DIGITS).default(core::DEFAULT_DIGITS).describe(DIGITS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct PlusCode;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/plus-code",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert latitude and longitude to a Google Plus Code (Open Location Code) and back, including short codes such as 9G8F+6W",
    skill(
        description = "Convert coordinates to a Google Plus Code (Open Location Code) such as 8FVC9G8F+6W, and a Plus Code back to coordinates. Short codes such as 9G8F+6W are completed with a reference point, and made for one. It calculates only: no addresses, place names or maps are looked up. Returns action (encoded, decoded or recovered), plus_code (the full code), digits, center, south_west and north_east of the cell as latitude and longitude in decimal degrees, height_m and width_m (approximate cell size in meters), location (the coordinates as read) and reference if given, short_codes (each with max_offset_degrees, how far the center may be from the reference point in latitude and longitude), map_link (plus.codes, not opened) and notes. A Plus Code is a cell, not a point: use center as its coordinates. Corners are exact up to 12 digits and rounded to 10 decimals beyond. Read the notes: they say how unclear input was read.",
        parameters = schema_json()
    ),
)]
impl PlusCode {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "plus-code", run) {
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
                "location": { "type": "string", "description": LOCATION },
                "reference": { "type": "string", "description": REFERENCE },
                "digits": { "type": "string", "enum": ["2", "4", "6", "8", "10", "11", "12", "13", "14", "15"], "default": "10", "description": DIGITS }
            },
            "required": ["location"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "plus-code", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// The code, center and short code are in the Open Location Code specification, "Short Codes".
    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "location": "8FVC9G8F+6W", "reference": "47.339563, 8.556687" })).unwrap(),
            json!({
                "action": "decoded",
                "plus_code": "8FVC9G8F+6W",
                "digits": 10,
                "center": { "latitude": 47.3655625, "longitude": 8.5248125 },
                "south_west": { "latitude": 47.3655, "longitude": 8.52475 },
                "north_east": { "latitude": 47.365625, "longitude": 8.524875 },
                "height_m": 13.9,
                "width_m": 9.42,
                "reference": { "latitude": 47.339563, "longitude": 8.556687 },
                "short_codes": [{ "code": "9G8F+6W", "max_offset_degrees": 0.5 }],
                "map_link": "https://plus.codes/8FVC9G8F+6W",
                "notes": []
            })
        );
        let r = call(json!({ "location": "47.3656, 8.5248" })).unwrap();
        assert_eq!((&r["action"], &r["plus_code"], &r["location"]["latitude"]), (&json!("encoded"), &json!("8FVC9G8F+6W"), &json!(47.3656)));
        assert_eq!((r["short_codes"].clone(), r.get("reference")), (json!([]), None));
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        for location in ["47.3656, 8.5248", "8FVC9G8F+6W", "8FVC0000+"] {
            assert!(LOCATION.contains(&format!("\"{location}\"")));
            call(json!({ "location": location })).unwrap();
        }
        assert!(LOCATION.contains("\"47°21'56.0\\\"N 8°31'29.3\\\"E\""));
        assert_eq!(call(json!({ "location": "47°21'56.0\"N 8°31'29.3\"E" })).unwrap()["plus_code"], "8FVC9G8F+6W");
        assert!(call(json!({ "location": "9G8F+6W" })).unwrap_err().contains("reference point is needed"));
        assert_eq!(call(json!({ "location": "9G8F+6W", "reference": "47.4, 8.6" })).unwrap()["plus_code"], "8FVC9G8F+6W");
        for (short, limit) in [("VC9G8F+6W", "10°"), ("9G8F+6W", "0.5° (about 55.7 km)"), ("8F+6W", "0.025° (about 2.78 km)"), ("+6WG", "0.00125° (about 139 m)")] {
            assert!(call(json!({ "location": short })).unwrap_err().contains(&format!("within {limit}")), "{short}");
        }
        assert_eq!(core::MAX_CHARS, 200);
        for d in core::DIGITS {
            assert!(DIGITS.contains(&format!("\"{d}\"")));
            assert_eq!(call(json!({ "location": "0, 0", "digits": d })).unwrap()["digits"].to_string(), d);
        }
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        assert_eq!(call(json!({ "location": "0, 0", "digits": 11 })).unwrap()["digits"], 11);
        assert_eq!(call(json!({ "location": "0, 0", "digits": 11.0, "reference": null })).unwrap()["digits"], 11);
        assert!(call(json!({ "location": "0, 0", "digits": 10.5 })).unwrap_err().contains("digits must be one of"));
        assert!(call(json!({ "location": [47.3, 8.5] })).unwrap_err().contains("latitude first"));
        assert!(call(json!({ "location": "0, 0", "length": 11 })).unwrap_err().contains("unknown field `length`"));
        assert!(call(json!({})).unwrap_err().contains("location is empty"));
    }
}
