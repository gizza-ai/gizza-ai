//! gizza-ai/crosswind-calculator: crosswind and headwind or tailwind for runways. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_crosswind_calculator_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    wind: String,
    #[serde(default, deserialize_with = "text")]
    runway: String,
    #[serde(default, deserialize_with = "text")]
    heading: String,
}

/// Agents often send 27 instead of "27".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text, such as \"300 at 20\" or \"09/27, 18\", or a number")),
    }
}

#[derive(Serialize)]
struct Resp {
    result: String,
    wind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    wind_direction_deg: Option<f64>,
    wind_speed: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    gust_speed: Option<f64>,
    unit: &'static str,
    variable_worst_case: bool,
    runways: Vec<Row>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    most_headwind: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

#[derive(Serialize)]
struct Row {
    #[serde(skip_serializing_if = "Option::is_none")]
    runway: Option<String>,
    heading_deg: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    angle_deg: Option<f64>,
    crosswind: f64,
    crosswind_from: &'static str,
    headwind: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    gust_crosswind: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    gust_headwind: Option<f64>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::calculate(&a.wind, &a.runway, &a.heading).map_err(|e| SkillError::InvalidArgs(e.message()))?;
    let speed = r.wind.speed;
    Ok(Resp {
        result: r.headline(),
        wind: r.wind_text(),
        wind_direction_deg: r.wind.direction.filter(|_| speed.steady > 0.0).map(|d| d as f64 / 100.0),
        wind_speed: speed.steady,
        gust_speed: speed.gust,
        unit: speed.unit.name(),
        variable_worst_case: r.wind.direction.is_none() && speed.steady > 0.0,
        runways: r
            .rows
            .into_iter()
            .map(|row| Row {
                heading_deg: row.runway.heading as f64 / 100.0,
                runway: (!row.runway.exact).then_some(row.runway.label),
                angle_deg: row.angle,
                crosswind: row.steady.crosswind,
                crosswind_from: row.steady.from,
                headwind: row.steady.headwind,
                gust_crosswind: row.gust.map(|g| g.crosswind),
                gust_headwind: row.gust.map(|g| g.headwind),
            })
            .collect(),
        most_headwind: r.best,
        notes: r.notes,
    })
}

const WIND: &str = "Direction the wind comes FROM, in degrees from 0 to 360, then the speed. Accepted forms: \"300 at 20\", \"300/20\" (three digits before the slash), \"30020KT\", \"30010MPS\", \"00000KT\" or \"calm\", \"VRB05KT\" for a variable direction. A gust is its full speed, above the steady one: \"300 at 20 gusting 30\", \"300/20G30\", \"30020G30KT\". Unit after the speed: kt, m/s (or mps), km/h (or kmh) or mph; without one it is read as knots, with a note, except that the form 30020KT needs its unit. Results are in the same unit. Limit for wind and gust: 100 kt, 51 m/s, 185 km/h or 115 mph. At most two decimals, with a point. Only the wind, not a whole METAR, no compass letters such as NW. At most 200 characters, as in all fields.";
const RUNWAY: &str = "Runway number from 1 to 36, with L, R or C if it has one, such as \"27\", \"9\" or \"09L\". Its heading is the number × 10 degrees. \"09/27\" gives both ends of one runway. Put commas between several, such as \"09/27, 18/36\", at most 20 (09/27 counts as two), to see which has the most headwind. A heading in degrees such as 270 is an error here: put it in heading and write \"none\" as the runway.";
const HEADING: &str = "Exact heading of one runway in degrees, from 0 to 360, such as \"274\" or \"274.3\", instead of a runway number; then write \"none\" as the runway. At most two decimals, with a point. Use the same north, magnetic or true, as for the wind: no correction for magnetic variation is made.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("wind").required().describe(WIND))
        .param(Param::string("runway").required().describe(RUNWAY))
        .param(Param::string("heading").describe(HEADING))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct CrosswindCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/crosswind-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Split a wind, with gusts, into crosswind and headwind or tailwind for one or more runways",
    skill(
        description = "Crosswind and headwind or tailwind for runways: angle = wind direction − runway heading, crosswind = speed × sin(angle), headwind = speed × cos(angle). Returns result (the answer in words), the wind as it was read, unit, and for each of the runways: heading_deg, angle_deg (positive if the wind comes from the right), crosswind (never negative), crosswind_from (right, left, none or either), headwind (negative is a tailwind), and gust_crosswind and gust_headwind if there is a gust. Speeds are in the unit of the wind, rounded to 0.1. With several runways, most_headwind lists the one with the most headwind, or the least tailwind if none has a headwind; runways that are equal after rounding are all listed. A variable wind (VRB) has no direction: variable_worst_case is true, and the full speed is given as crosswind from either side and as tailwind (negative headwind). Read the notes: they say how an unclear input was read. No correction for magnetic variation is made: runway numbers are magnetic, the wind in a METAR or TAF is true, the wind from a tower or ATIS is magnetic. Not included: aircraft limits, whether to land, takeoff distance, reading whole METARs.",
        parameters = schema_json()
    ),
)]
impl CrosswindCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "crosswind-calculator", run) {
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
                "wind": { "type": "string", "description": WIND },
                "runway": { "type": "string", "description": RUNWAY },
                "heading": { "type": "string", "description": HEADING }
            },
            "required": ["wind", "runway"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "crosswind-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits in the descriptions are the real ones. The forms are tested in the core.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_RUNWAYS), (200, 20));
        let limits = core::Unit::ALL.map(|u| format!("{} {}", u.max(), u.name()));
        assert_eq!(limits, ["100 kt", "51 m/s", "185 km/h", "115 mph"]);
        for limit in limits {
            assert!(WIND.contains(&limit), "{limit}");
        }
    }

    #[test]
    fn response_and_other_json_types() {
        // From the task: runway 27, 300 at 20: 10.0 right, 17.3. By hand for the gust: 30 × 0.5 and 30 × 0.8660
        assert_eq!(
            call(json!({ "wind": "30020G30KT", "runway": 27 })).unwrap(),
            json!({
                "result": "Runway 27: crosswind 10.0 kt from the right, headwind 17.3 kt\nIn gusts: crosswind 15.0 kt from the right, headwind 26.0 kt",
                "wind": "from 300° at 20 kt, gusting 30 kt",
                "wind_direction_deg": 300.0, "wind_speed": 20.0, "gust_speed": 30.0, "unit": "kt", "variable_worst_case": false,
                "runways": [{
                    "runway": "27", "heading_deg": 270.0, "angle_deg": 30.0, "crosswind": 10.0, "crosswind_from": "right", "headwind": 17.3,
                    "gust_crosswind": 15.0, "gust_headwind": 26.0
                }],
                "notes": [core::NO_CORRECTION]
            })
        );
        let r = call(json!({ "wind": "280 at 12 kt", "runway": "09/27" })).unwrap();
        assert_eq!((&r["runways"][0]["headwind"], &r["runways"][0]["crosswind_from"], &r["most_headwind"]), (&json!(-11.8), &json!("left"), &json!(["27"])));
        let r = call(json!({ "wind": "VRB05KT", "runway": "27" })).unwrap();
        assert_eq!((&r["variable_worst_case"], &r["runways"][0]["crosswind"], &r["runways"][0]["headwind"]), (&json!(true), &json!(5.0), &json!(-5.0)));
        let r = call(json!({ "wind": "300 at 20 kt", "runway": "none", "heading": 274.3 })).unwrap();
        assert_eq!((&r["runways"][0]["heading_deg"], &r["runways"][0]["runway"]), (&json!(274.3), &Value::Null));
        for (body, message) in [
            (json!({}), "Enter the wind"),
            (json!({ "wind": "300 at 20" }), "Enter the runway"),
            (json!({ "wind": "300 at 20", "runway": null }), "Enter the runway"),
            (json!({ "wind": "300 at 20", "runway": 270 }), "heading field"),
            (json!({ "wind": "300 at 20", "runway": ["09", "27"] }), "must be text"),
            (json!({ "wind": 300, "speed": 20 }), "unknown field `speed`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
