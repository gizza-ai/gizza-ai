//! gizza-ai/haversine-distance: great-circle distance and bearings between two points.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_haversine_distance_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    from: String,
    #[serde(default, deserialize_with = "text")]
    to: String,
    #[serde(default)]
    unit: Option<String>,
    #[serde(default)]
    radius_km: Option<f64>,
}

/// An array would leave the order of latitude and longitude open.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("from and to must each be one text with latitude, then longitude, such as \"51.5074, -0.1278\"")),
    }
}

#[derive(Serialize)]
struct LatLon {
    lat: f64,
    lon: f64,
}

impl From<core::Point> for LatLon {
    fn from(p: core::Point) -> Self {
        let p = p.rounded();
        LatLon { lat: p.lat, lon: p.lon }
    }
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    distance: f64,
    unit: &'static str,
    distance_km: f64,
    distance_mi: f64,
    distance_nmi: f64,
    initial_bearing_deg: Option<f64>,
    initial_compass: Option<&'static str>,
    final_bearing_deg: Option<f64>,
    midpoint: Option<LatLon>,
    from: LatLon,
    to: LatLon,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let input = core::Input { from: &a.from, to: &a.to, unit: a.unit.as_deref().unwrap_or(""), radius_km: a.radius_km.unwrap_or(core::EARTH_KM) };
    let r = core::calculate(&input).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        summary: r.summary(),
        distance: r.distance,
        unit: r.unit,
        distance_km: r.km,
        distance_mi: r.miles,
        distance_nmi: r.nautical_miles,
        initial_bearing_deg: r.initial_bearing,
        initial_compass: r.initial_bearing.map(core::compass),
        final_bearing_deg: r.final_bearing,
        midpoint: r.midpoint.map(LatLon::from),
        from: r.from.into(),
        to: r.to.into(),
        notes: r.notes,
    })
}

const FROM: &str = "Start point as latitude, then longitude, such as \"51.5074, -0.1278\". South and west are negative, or use letters: \"51.5074 N, 0.1278 W\". Degrees, minutes and seconds work too: 51°30'27\"N 0°7'40\"W or \"51 30 27 N, 0 7 40 W\"; only the last part can have decimals. With N, S, E, W or the labels lat and lon, either order works. Without them the first number is always the latitude, and a swapped pair is only noticed if the latitude is outside -90 to 90, so check from and to in the result. \"[51.5, -0.12]\" is read as [latitude, longitude], with a note; GeoJSON has the longitude first. Use a dot for decimals: \"51,5074 -0,1278\" is read as decimal commas, with a note; \"51,5074,-0,1278\" is an error. \"52,13\" is latitude 52 and longitude 13, with a note. A direction on only one number, a sign together with a letter, O for west or east, exponents such as 1e-5, and \"51.5 - 0.12\" are errors. Longitude is -180 to 180; 180 to 360 without a letter is converted, with a note. One point per field, at most 200 characters. No place names, addresses, map links, UTM or geohash codes. On the command line, write a value that starts with a minus sign with its name: 'from=-33.8688, 151.2093'.";
const TO: &str = "End point, in the same formats as from, such as \"40.7128, -74.0060\". The initial bearing is the direction from the start point to this one.";
const UNIT: &str = "Unit of distance: km (default), mi (miles of 1609.344 m), nmi (nautical miles of 1852 m), m (meters) or ft (feet of 0.3048 m). Kilometers, miles and nautical miles are always returned as well.";
const RADIUS: &str = "Radius of the sphere in kilometers, from 1 to 100000. The default 6371.0088 is the mean radius of the Earth. Use 6371 to compare with calculators that round it, or 3389.5 for Mars.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("from").required().describe(FROM))
        .param(Param::string("to").required().describe(TO))
        .param(Param::enumv("unit", core::UNIT_VALUES).default("km").describe(UNIT))
        .param(Param::number("radius_km").default(core::EARTH_KM).min(core::MIN_RADIUS_KM).max(core::MAX_RADIUS_KM).describe(RADIUS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct HaversineDistance;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/haversine-distance",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Great-circle distance and initial bearing between two latitude/longitude points",
    skill(
        description = "Calculate the great-circle distance (as the crow flies, haversine formula) and the initial bearing between two latitude/longitude points. Returns summary, distance in the chosen unit, distance_km, distance_mi, distance_nmi, initial_bearing_deg (degrees clockwise from true north, 0 to below 360, 2 decimals) with initial_compass (one of 16 compass points), final_bearing_deg on arrival, midpoint, from and to as they were read, and, if there are any, notes that say how an unclear input was read. Distances have 3 decimals, or 6 significant digits below 1. The Earth is taken as a sphere, so distances differ by up to about 0.6% from the real, slightly flattened shape. Not for surveying, road or travel distances, height differences or magnetic compass headings. Bearings are null if both points are the same; bearings and midpoint are null if the points are exactly opposite each other. Coordinates only: place names are not looked up.",
        parameters = schema_json()
    ),
)]
impl HaversineDistance {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "haversine-distance", run) {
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
                "from": { "type": "string", "description": FROM },
                "to": { "type": "string", "description": TO },
                "unit": { "type": "string", "enum": ["km", "mi", "nmi", "m", "ft"], "default": "km", "description": UNIT },
                "radius_km": { "type": "number", "default": 6371.0088, "minimum": 1, "maximum": 100000, "description": RADIUS }
            },
            "required": ["from", "to"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "haversine-distance", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The examples and limits in the descriptions are the real ones: the flag says whether
    /// there is a note, `None` is an error.
    #[test]
    fn descriptions_are_true() {
        assert!(FROM.contains(&format!("at most {} characters", core::MAX_CHARS)));
        for (text, expected) in [
            ("51.5074, -0.1278", Some((51.5074, -0.1278, false))),
            ("51.5074 N, 0.1278 W", Some((51.5074, -0.1278, false))),
            ("51°30'27\"N 0°7'40\"W", Some((51.5075, -0.127778, false))),
            ("51 30 27 N, 0 7 40 W", Some((51.5075, -0.127778, false))),
            ("0.1278 W, 51.5074 N", Some((51.5074, -0.1278, false))),
            ("lon -0.1278 lat 51.5074", Some((51.5074, -0.1278, false))),
            ("[51.5, -0.12]", Some((51.5, -0.12, true))),
            ("51,5074 -0,1278", Some((51.5074, -0.1278, true))),
            ("51,5074,-0,1278", None),
            ("52,13", Some((52.0, 13.0, true))),
            ("0, 190", Some((0.0, -170.0, true))),
            ("0 N, 190 E", None),
            ("51.5 N, 0.12", None),
            ("51.5 N, -0.12 W", None),
            ("51.5 N, 0.12 O", None),
            ("1e-5, 0", None),
            ("51.5 - 0.12", None),
            ("51.5 30 N, 0 W", None),
            ("London", None),
            ("30U 699316 5710164", None),
        ] {
            let found = call(json!({ "from": text, "to": "1.5, 1.5" })).ok().map(|r| (r["from"]["lat"].as_f64().unwrap(), r["from"]["lon"].as_f64().unwrap(), r["notes"].is_array()));
            assert_eq!(found, expected, "{text}");
        }
        for (radius, valid) in [(1.0, true), (100_000.0, true), (0.9, false), (100_001.0, false)] {
            assert_eq!(call(json!({ "from": "0, 0", "to": "1, 1", "radius_km": radius })).is_ok(), valid, "{radius}");
        }
    }

    /// The numbers are those of the npm package geodesy 2.4.0 with a radius of 6371.0088 km:
    /// 5570.229874 km, 51.212617°, 108.329702°, midpoint 52.368440, -41.290307.
    #[test]
    fn response() {
        let expected = json!({
            "summary": "3461.18 miles, initial bearing 51.21° (NE)",
            "distance": 3461.18, "unit": "mi", "distance_km": 5570.23, "distance_mi": 3461.18, "distance_nmi": 3007.684,
            "initial_bearing_deg": 51.21, "initial_compass": "NE", "final_bearing_deg": 108.33,
            "midpoint": { "lat": 52.36844, "lon": -41.290307 },
            "from": { "lat": 40.7128, "lon": -74.006 }, "to": { "lat": 51.5074, "lon": -0.1278 }
        });
        assert_eq!(call(json!({ "from": "40.7128, -74.0060", "to": "51.5074, -0.1278", "unit": "mi" })).unwrap(), expected);
        let r = call(json!({ "from": "0, 0", "to": "0, 180", "unit": null, "radius_km": null })).unwrap();
        assert!(r["initial_bearing_deg"].is_null() && r["final_bearing_deg"].is_null() && r["midpoint"].is_null() && r["unit"] == "km");
    }

    #[test]
    fn wrong_arguments() {
        for (body, message) in [
            (json!({}), "from is empty"),
            (json!({ "from": "1, 1" }), "to is empty"),
            (json!({ "from": [51.5, -0.12], "to": "1, 1" }), "latitude, then longitude"),
            (json!({ "from": 51.5, "to": "1, 1" }), "latitude, then longitude"),
            (json!({ "from": "1, 1", "to": "2, 2", "unit": "miles" }), "Use km, mi (miles)"),
            (json!({ "from": "1, 1", "to": "2, 2", "lat": 1 }), "unknown field `lat`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
