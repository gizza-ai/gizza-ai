//! gizza-ai/geohash-converter: coordinates to geohashes, and geohashes to cells. Thin wrapper:
//! the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{Input, Param, SkillError, SkillResultExt, ToolDescriptor};
use gizza_ai_geohash_converter_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    locations: String,
    #[serde(deserialize_with = "number")]
    precision: String,
    #[serde(deserialize_with = "text")]
    order: String,
    #[serde(deserialize_with = "text")]
    related: String,
}

fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        _ => Err(serde::de::Error::custom("locations, order and related must be text. Write locations as \"57.64911, 10.40744\" or \"u4pruydqqvj\", one per line")),
    }
}

/// Text, or a JSON number: 11 and 11.0 are "11".
fn number<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.as_f64().unwrap_or(f64::NAN).to_string()),
        _ => Err(serde::de::Error::custom("precision must be a number from 1 to 12, such as \"9\"")),
    }
}

/// Like block_utils::run_skill, but the result is written directly. That one builds a
/// serde_json::Value first, which takes a lot of memory for the largest lists.
fn respond(body: &[u8]) -> Result<Vec<u8>, SkillError> {
    #[derive(Serialize)]
    struct Response {
        result: core::Outcome,
    }
    let a: Args = serde_json::from_slice(body).invalid_args("geohash-converter")?;
    let input = core::Input { locations: &a.locations, precision: &a.precision, order: &a.order, related: &a.related };
    let result = core::convert(&input).map_err(SkillError::InvalidArgs)?;
    serde_json::to_vec(&Response { result }).map_err(|e| SkillError::Serialize(format!("serialize result: {e}")))
}

const LOCATIONS: &str = "What to convert, one per line: coordinates are encoded, geohashes are decoded, and both can be in one list. At most 5000 places and 500000 bytes. Coordinates: latitude first, then longitude (see order), as decimal degrees \"57.64911, 10.40744\" (south and west negative, a point for decimals) or degrees, minutes and seconds \"57°38'57\\\"N 10°24'27\\\"E\"; with the letters N, S, E, W or the labels lat and lon the order does not matter. At most 200 characters per pair. Latitude must be from -90 to 90; a longitude beyond 180, up to 360, is taken around the globe, with a note. Geohash: 1 to 12 characters, upper or lower case, digits and letters without a, i, l and o, such as \"u4pruydqqvj\"; several on one line can be separated by spaces or commas. \"52 13\" is read as latitude 52 and longitude 13, and a single \"52\" or \"51n\" as a geohash, each with a note. Names and addresses are not looked up. A first line \"lat,lon\" or \"lon,lat\" sets the order. One wrong entry does not stop the others.";
const PRECISION: &str = "Characters of a geohash made from coordinates, \"1\" to \"12\". Cell size at the equator, width x height: \"1\" 5000 x 5000 km, \"2\" 1250 x 625 km, \"3\" 157 x 156 km, \"4\" 39 x 19 km, \"5\" 4.9 x 4.9 km, \"6\" 1.2 x 0.6 km, \"7\" 153 x 152 m, \"8\" 38 x 19 m, \"9\" 4.8 x 4.7 m (default), \"10\" 119 x 59 cm, \"11\" 15 x 15 cm, \"12\" 37 x 19 mm. Away from the equator cells are narrower. Not used for geohashes, which keep their length.";
const ORDER: &str = "Order of two plain numbers in locations. \"lat_lon\" (default): latitude first, as on most maps. \"lon_lat\": longitude first (x, y), as in GeoJSON and WKT; enter only the numbers, not the whole GeoJSON. Letters (N, S, E, W), labels, a header line and geo: links decide for themselves. A wrong order is only noticed if the latitude is then outside -90 to 90, so check location in the result.";
const RELATED_TEXT: &str = "Whether to add the 8 neighbors and the 32 children (the cells one character longer). \"auto\" (default): both for one place, neither for a list. \"neighbors\": only the neighbors. \"all\": both. \"none\": neither. With neighbors or all, a list can have at most 500 places. The parent is always included.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("locations").required().describe(LOCATIONS))
        .param(Param::enumv("precision", core::LENGTHS).default(core::DEFAULT_LENGTH).describe(PRECISION))
        .param(Param::enumv("order", core::ORDERS).default("lat_lon").describe(ORDER))
        .param(Param::enumv("related", core::RELATED).default("auto").describe(RELATED_TEXT))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct GeohashConverter;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/geohash-converter",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert latitude and longitude to a geohash and back, with the cell's bounds, neighbors, parent and children",
    skill(
        description = "Encode latitude and longitude to a geohash of 1 to 12 characters, such as u4pruydqqvj, and decode a geohash to its cell, one or a list. Returns count, error_count, order (how plain pairs were read), notes and results, one entry per place: line, input, action (encoded or decoded), geohash, precision (characters), location (the coordinates as read, if encoded), center, south_west and north_east as latitude and longitude in decimal degrees, height_degrees, width_degrees, latitude_error and longitude_error (half the cell), height_m and width_m (meters on the WGS84 ellipsoid, three digits; the width is that at the center), parent (null for one character), and for one place or if asked neighbors (n, ne, e, se, s, sw, w, nw; null beyond a pole, wrapped at 180°) and children. An entry that could not be read has error instead. A geohash is a cell, not a point: center is rounded to the decimals the cell justifies, and the corners are exact up to 5 characters and rounded up to 10 decimals beyond. A point exactly on an edge belongs to the cell north and east of it. Places close together can have completely different geohashes, for example on both sides of the equator or of Greenwich, so search neighbors too. Read the notes: they say how unclear input was read. Calculates only; no names, addresses or maps. Not included: geohash-36, H3, S2, quadkeys, filling a polygon. For Google Plus Codes use plus-code.",
        parameters = schema_json()
    ),
)]
impl GeohashConverter {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match respond(&body) {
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
                "locations": { "type": "string", "description": LOCATIONS },
                "precision": { "type": "string", "enum": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12"], "default": "9", "description": PRECISION },
                "order": { "type": "string", "enum": ["lat_lon", "lon_lat"], "default": "lat_lon", "description": ORDER },
                "related": { "type": "string", "enum": ["auto", "neighbors", "all", "none"], "default": "auto", "description": RELATED_TEXT }
            },
            "required": ["locations"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = respond(body.to_string().as_bytes()).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// Wikipedia, "Geohash": ezs42 is 42.605, -5.603. Corners: python-geohash 0.9.2. Neighbors: get_adjacent of pygeohash 3.6.0.
    #[test]
    fn response_shape() {
        let r = call(json!({ "locations": "ezs42\ndr5l", "related": "neighbors" })).unwrap();
        assert_eq!(
            r,
            json!({
                "count": 2,
                "error_count": 1,
                "order": "lat_lon",
                "results": [{
                    "line": 1,
                    "input": "ezs42",
                    "action": "decoded",
                    "geohash": "ezs42",
                    "precision": 5,
                    "center": { "latitude": 42.605, "longitude": -5.603 },
                    "south_west": { "latitude": 42.5830078125, "longitude": -5.625 },
                    "north_east": { "latitude": 42.626953125, "longitude": -5.5810546875 },
                    "height_degrees": 0.0439453125,
                    "width_degrees": 0.0439453125,
                    "latitude_error": 0.02197265625,
                    "longitude_error": 0.02197265625,
                    "height_m": 4880.0,
                    "width_m": 3610.0,
                    "parent": "ezs4",
                    "neighbors": { "n": "ezs48", "ne": "ezs49", "e": "ezs43", "se": "ezs41", "s": "ezs40", "sw": "ezefp", "w": "ezefr", "nw": "ezefx" },
                    "notes": []
                }, {
                    "line": 2,
                    "input": "dr5l",
                    "error": "'l' is not in the geohash alphabet, which has the digits and all letters except a, i, l and o. Look for a 1 that was read as i or l, or a 0 as o. Names and addresses are not looked up.",
                    "notes": []
                }],
                "notes": []
            })
        );
        let r = call(json!({ "locations": "57.64911, 10.40744", "precision": 11 })).unwrap();
        let r = &r["results"][0];
        assert_eq!((&r["geohash"], &r["action"], &r["location"]["longitude"]), (&json!("u4pruydqqvj"), &json!("encoded"), &json!(10.40744)));
        assert_eq!(r["children"].as_array().unwrap().len(), 32);
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(LOCATIONS.contains(&format!("{} places and {} bytes", core::MAX_PLACES, core::MAX_BYTES)) && RELATED_TEXT.contains(&format!("{} places", core::MAX_RELATED)));
        assert_eq!(call(json!({ "locations": "57°38'57\"N 10°24'27\"E", "precision": "7" })).unwrap()["results"][0]["geohash"], "u4pruyd");
        // The cell sizes in the description, from the cell that touches the equator.
        for (i, part) in PRECISION.split("height: ").nth(1).unwrap().split(". Away").next().unwrap().split(", ").enumerate() {
            let precision = (i + 1).to_string();
            let (name, size) = part.trim_end_matches(" (default)").split_once(' ').unwrap();
            assert_eq!(name, format!("\"{precision}\""));
            let words: Vec<&str> = size.split(' ').collect();
            let unit = match words[3] { "km" => 1000.0, "m" => 1.0, "cm" => 0.01, "mm" => 0.001, u => panic!("{u}") };
            let r = call(json!({ "locations": "0, 0", "precision": precision })).unwrap();
            // The width is that at the center, so take it from the degrees.
            let width = r["results"][0]["width_degrees"].as_f64().unwrap() * 111_319.5;
            let height = r["results"][0]["height_m"].as_f64().unwrap();
            for (shown, real) in [(words[0], width), (words[2], height)] {
                let shown = shown.parse::<f64>().unwrap() * unit;
                assert!((shown / real - 1.0).abs() < 0.03, "{part}: {shown} {real}");
            }
        }
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        assert_eq!(call(json!({ "locations": "0, 0", "precision": 5.0, "order": null })).unwrap()["results"][0]["geohash"], "s0000");
        assert!(call(json!({ "locations": "0, 0", "precision": 5.5 })).unwrap_err().contains("precision must be one of"));
        assert!(call(json!({ "locations": [57.6, 10.4] })).unwrap_err().contains("must be text"));
        assert!(call(json!({ "locations": "0, 0", "length": 5 })).unwrap_err().contains("unknown field `length`"));
        assert!(call(json!({})).unwrap_err().contains("locations is empty"));
    }
}
