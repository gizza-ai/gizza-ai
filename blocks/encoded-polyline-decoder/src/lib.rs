//! gizza-ai/encoded-polyline-decoder: an encoded polyline to coordinates, or back. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_encoded_polyline_decoder_core as core;
use serde::Deserialize;
use wafer_sdk::*;

/// The schema asks for text, but 6 often arrives as a number.
#[derive(Deserialize)]
#[serde(untagged)]
enum Precision {
    Text(String),
    Number(i64),
}

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    input: String,
    #[serde(default)]
    precision: Option<Precision>,
    #[serde(default)]
    format: String,
    #[serde(default)]
    order: String,
    #[serde(default)]
    escaped: String,
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    let precision = match a.precision {
        Some(Precision::Text(text)) => text,
        Some(Precision::Number(n)) => n.to_string(),
        None => String::new(),
    };
    core::calculate(&core::Input { input: &a.input, precision: &precision, format: &a.format, order: &a.order, escaped: &a.escaped }).map_err(SkillError::InvalidArgs)
}

const INPUT: &str = "An encoded polyline to decode, or coordinates to encode; the tool sees which it is. Polyline: one string, such as _p~iF~ps|U_ulLnnqC_mqNvxq`@ (quotes around it, enc: in front and codes such as %7C from a web address are removed, with a note). Coordinates: decimal degrees, one point per line, latitude first unless order says otherwise, such as \"38.5, -120.2\" or \"38.5 N, 120.2 W\", with a comma, semicolon, tab or space between them; or (38.5, -120.2), (40.7, -120.95); or a table with a heading that names lat and lon columns in any order; or a list of {\"lat\": 38.5, \"lng\": -120.2}; or GeoJSON with exactly one LineString (longitude first, elevations left out). Use a dot for decimals; a decimal comma works only if a semicolon or tab separates the values. Errors: degrees with minutes, several points on a line without brackets or |, KML, WKT, HERE flexible polylines, and a polyline inside a JSON response (give only its value). At most 100000 points and 5000000 bytes. If one point is wrong, the whole call fails and the error names it.";
const PRECISION: &str = "Number of decimals in the polyline, for decoding and encoding. 5: Google Maps and most others. 6: polyline6 of OSRM and Valhalla, and Mapbox with geometries=polyline6. A polyline does not say which one it has. With 5, data of precision 6 gives coordinates 10 times too large, which is an error if they are not on Earth; within 9 degrees of the equator and 18 degrees of Greenwich it cannot be noticed. With 6, data of precision 5 gives coordinates near 0, 0, and a note shows the other start.";
const FORMAT: &str = "How decoded points are written in output. lines: \"38.5, -120.2\" per line, latitude first. csv: with the heading latitude,longitude. geojson: a LineString geometry, longitude first (a Point if there is only one). gpx: a GPX 1.1 track without times or elevations. Not used for encoding, which gives a polyline.";
const ORDER: &str = "Which value comes first in coordinates that you enter: lat_lon or lon_lat. Not used for GeoJSON (always longitude first), a table with a lat/lon heading, values with N, S, E or W, or objects with lat and lng; and it does not change the result of decoding. Set lon_lat for bare lists copied from GeoJSON, such as [[-120.2, 38.5], [-120.95, 40.7]].";
const ESCAPED: &str = "Whether each backslash in the polyline is written twice (\\\\), as in source code or raw JSON. Only for decoding. auto: if all backslashes come in pairs, each pair is read as one, unless only the other reading is a valid polyline; a note says so and gives the other reading if that is valid too. yes: always read two as one. no: take the string as it is; use this if it comes from a parsed JSON value.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("input").required().describe(INPUT))
        .param(Param::enumv("precision", ["5", "6"]).default("5").describe(PRECISION))
        .param(Param::enumv("format", core::FORMATS).default("lines").describe(FORMAT))
        .param(Param::enumv("order", core::ORDERS).default("lat_lon").describe(ORDER))
        .param(Param::enumv("escaped", core::ESCAPED).default("auto").describe(ESCAPED))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct EncodedPolylineDecoder;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/encoded-polyline-decoder",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Decode an encoded polyline to coordinates, CSV, GeoJSON or GPX, or encode coordinates",
    skill(
        description = "Decode a Google encoded polyline (precision 5 or 6) to latitude/longitude points, or encode points or a GeoJSON LineString to a polyline. Returns text (the answer in a sentence), action (decode or encode), output (the points in the chosen format, or the polyline), format, escaped_output (when encoding, the polyline with doubled backslashes for source code; null if it has none), precision, point_count, length_m (sum of the haversine distances, mean Earth radius 6371.0088 km, in meters), bounding_box (south, west, north, east; west is greater than east if the route crosses the 180 degree meridian), start, end and notes. Length, box, start and end are of the points as the polyline holds them, after rounding. Read the notes: they say how unclear input was read and when another precision or backslash reading is possible. Not for polylines with elevations, drawing a map or finding a route. To make a route simpler use gpx-simplify; for the distance and bearing between two points use haversine-distance.",
        parameters = schema_json()
    ),
)]
impl EncodedPolylineDecoder {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "encoded-polyline-decoder", run) {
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
                "precision": { "type": "string", "enum": ["5", "6"], "default": "5", "description": PRECISION },
                "format": { "type": "string", "enum": ["lines", "csv", "geojson", "gpx"], "default": "lines", "description": FORMAT },
                "order": { "type": "string", "enum": ["lat_lon", "lon_lat"], "default": "lat_lon", "description": ORDER },
                "escaped": { "type": "string", "enum": ["auto", "yes", "no"], "default": "auto", "description": ESCAPED }
            },
            "required": ["input"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "encoded-polyline-decoder", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    /// Points and string: Google's page on the format. Length: Python haversine 2.9.0.
    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "input": "_p~iF~ps|U_ulLnnqC_mqNvxq`@" })).unwrap(),
            json!({
                "text": "Decoded 3 points with precision 5, from 38.5, -120.2 to 43.252, -126.453, 788.907 km long (latitude, longitude).",
                "action": "decode",
                "output": "38.5, -120.2\n40.7, -120.95\n43.252, -126.453",
                "format": "lines",
                "escaped_output": null,
                "precision": 5,
                "point_count": 3,
                "length_m": 788906.96,
                "bounding_box": { "south": 38.5, "west": -126.453, "north": 43.252, "east": -120.2 },
                "start": { "lat": 38.5, "lon": -120.2 },
                "end": { "lat": 43.252, "lon": -126.453 },
                "notes": []
            })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(INPUT.contains(&format!("At most {} points and {} bytes", core::MAX_POINTS, core::MAX_BYTES)));
        for ok in ["38.5, -120.2", "38.5 N, 120.2 W", "(38.5, -120.2), (40.7, -120.95)", "[{\"lat\": 38.5, \"lng\": -120.2}]", "38,5; -120,2", "38.5,-120.2|40.7,-120.95"] {
            let r = call(json!({ "input": ok })).unwrap();
            assert!(r["action"] == "encode" && r["output"].as_str().unwrap().starts_with("_p~iF~ps|U"), "{ok}");
        }
        let lon_first = call(json!({ "input": "[[-120.2, 38.5], [-120.95, 40.7]]", "order": "lon_lat" })).unwrap();
        assert_eq!(lon_first["output"], "_p~iF~ps|U_ulLnnqC");
        for wrong in ["38°30'N 120°12'W", "38.5,-120.2 40.7,-120.95", "LINESTRING(-120.2 38.5, -120.95 40.7)", "BFoz5xJ67i1B1B7PzIhaxL7Y", "{\"points\": \"_p~iF~ps|U\"}", "38,5, -120,2"] {
            assert!(call(json!({ "input": wrong })).is_err(), "{wrong}");
        }
    }

    #[test]
    fn precision_as_a_number() {
        assert_eq!(call(json!({ "input": "38.5, -120.2", "precision": 6 })).unwrap()["output"], "_izlhA~rlgdF");
        assert!(call(json!({ "input": "38.5, -120.2", "precision": 7 })).unwrap_err().contains("precision must be 5"));
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({})).unwrap_err().contains("input is empty"));
        assert!(call(json!({ "input": "??", "polyline": "??" })).unwrap_err().contains("unknown field `polyline`"));
        assert!(call(json!({ "input": "??", "format": "kml" })).unwrap_err().contains("format must be one of"));
    }
}
