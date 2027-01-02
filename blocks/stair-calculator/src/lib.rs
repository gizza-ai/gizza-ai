//! gizza-ai/stair-calculator: a straight flight of stairs from the floor-to-floor height.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_stair_calculator_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    rise: String,
    #[serde(default, deserialize_with = "text")]
    max_riser: String,
    #[serde(default, deserialize_with = "text")]
    risers: String,
    #[serde(default, deserialize_with = "text")]
    going: String,
    #[serde(default, deserialize_with = "text")]
    run: String,
    #[serde(default, deserialize_with = "text")]
    min_going: String,
    #[serde(default, deserialize_with = "text")]
    top_step: String,
    #[serde(default, deserialize_with = "text")]
    units: String,
}

/// A bare number reaches core as text, so that it gets the advice to add a unit.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("lengths must be text with a unit, such as \"2700 mm\" or \"9 ft\", and risers a whole number")),
    }
}

#[derive(Serialize)]
struct Step {
    step: i64,
    height: f64,
    mark: String,
    distance: f64,
}

#[derive(Serialize)]
struct Check {
    limit: &'static str,
    met: bool,
    detail: String,
}

#[derive(Serialize)]
struct Choice {
    risers: i64,
    riser_height: f64,
    going_from: f64,
    going_to: f64,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Resp {
    Stair(Stair),
    Options { unit: &'static str, total_rise: f64, options: Vec<Choice>, notes: Vec<String> },
}

#[derive(Serialize)]
struct Stair {
    unit: &'static str,
    risers: i64,
    treads: i64,
    total_rise: f64,
    riser_height: f64,
    going: f64,
    total_run: f64,
    stringer_length: f64,
    pitch_line_length: f64,
    angle_degrees: f64,
    two_risers_plus_going: f64,
    two_risers_plus_going_mm: f64,
    comfort_600_to_640_mm: &'static str,
    steps: Vec<Step>,
    checks: Vec<Check>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let outcome = core::calculate(&core::Input {
        rise: &a.rise,
        max_riser: &a.max_riser,
        risers: &a.risers,
        going: &a.going,
        run: &a.run,
        min_going: &a.min_going,
        top_step: &a.top_step,
        units: &a.units,
    })
    .map_err(SkillError::InvalidArgs)?;
    let s = match outcome {
        core::Outcome::Stair(s) => s,
        core::Outcome::Options(o) => {
            let options = o.choices.into_iter().map(|c| Choice { risers: c.risers, riser_height: c.riser_height, going_from: c.going_from, going_to: c.going_to }).collect();
            return Ok(Resp::Options { unit: o.unit, total_rise: o.total_rise, options, notes: o.notes });
        }
    };
    Ok(Resp::Stair(Stair {
        unit: s.unit,
        risers: s.risers,
        treads: s.treads,
        total_rise: s.total_rise,
        riser_height: s.riser_height,
        going: s.going,
        total_run: s.total_run,
        stringer_length: s.stringer_length,
        pitch_line_length: s.pitch_line_length,
        angle_degrees: s.angle_degrees,
        two_risers_plus_going: s.comfort_value,
        two_risers_plus_going_mm: s.comfort_mm,
        comfort_600_to_640_mm: s.comfort,
        steps: s.steps.into_iter().map(|p| Step { step: p.step, height: p.height, mark: p.mark, distance: p.distance }).collect(),
        checks: s.checks.into_iter().map(|c| Check { limit: c.limit, met: c.met, detail: c.detail }).collect(),
        notes: s.notes,
    }))
}

const RISE: &str = "Total rise: the height from finished floor to finished floor, with its unit, from 20 mm to 200 m. Forms for this and every other length: \"2700 mm\", \"270 cm\", \"2.7 m\", \"2 m 70 cm\", \"108 in\", \"9 ft\", \"9' 2 1/2\\\"\", \"9 ft 2.5 in\", \"7-3/4 in\". A length without a unit is an error, and so are \"7,714 in\" and \"2.700 mm\", which can be read in two ways. With only rise the result is a list of possible numbers of risers, for riser heights of 150 to 200 mm. One length per field, no calculation or other words, at most 60 characters and 6 decimals.";
const MAX_RISER: &str = "The highest riser you allow, such as \"180 mm\" or \"7 3/4 in\", from 10 mm to 1000 mm. The number of risers is rise ÷ max_riser, rounded up. There is no built-in limit: take it from the local building code. With risers filled in, it is only checked. Give max_riser or risers, or both run and going (or min_going).";
const RISERS: &str = "The number of risers, if you want to set it: a whole number from 2 to 200. Count every step up, including the last one onto the upper floor. It is one more than the number of treads, unless top_step is level_tread.";
const GOING: &str = "The tread depth without nosing, from the front of one step to the front of the next, such as \"250 mm\" or \"10 in\", from 10 mm to 1000 mm. Leave it empty to divide run over the treads.";
const RUN: &str = "The available horizontal length, such as \"3500 mm\" or \"11 ft 6 in\", from 20 mm to 200 m. Without going it is divided over the treads. With going it is a limit that is checked. If neither max_riser nor risers is given, the flight gets as many treads of going (or min_going) as fit in it.";
const MIN_GOING: &str = "The smallest going you allow, such as \"220 mm\" or \"10 in\", from 10 mm to 1000 mm. It is checked; it is used as the going if going and run are both empty. There is no built-in limit: take it from the local building code.";
const TOP_STEP: &str = "upper_floor: the upper floor is the last step, so there is one tread fewer than risers (the usual case). level_tread: a top tread is level with the upper floor, so treads and risers are equal and the run is one going longer.";
const UNITS: &str = "Units of the result. auto: as in rise. metric: mm. imperial: inches, with marks to the nearest 1/16 in.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("rise").required().describe(RISE))
        .param(Param::string("max_riser").default("").describe(MAX_RISER))
        .param(Param::integer("risers").min(core::MIN_RISERS as f64).max(core::MAX_RISERS as f64).describe(RISERS))
        .param(Param::string("going").default("").describe(GOING))
        .param(Param::string("run").default("").describe(RUN))
        .param(Param::string("min_going").default("").describe(MIN_GOING))
        .param(Param::enumv("top_step", core::TOP_STEPS).default("upper_floor").describe(TOP_STEP))
        .param(Param::enumv("units", core::UNITS).default("auto").describe(UNITS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct StairCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/stair-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate a straight staircase from the floor-to-floor height: risers, treads, going, run, stringer length, angle and the height of each step",
    skill(
        description = "Calculate a straight flight of stairs from the total rise (finished floor to finished floor). Give rise, a way to get the number of risers (max_riser, risers, or run with going) and a way to get the going (going or run). With only rise the result is a list, options: each number of risers with its riser height and the going that suits it. Example: rise \"2700 mm\", max_riser \"180 mm\", going \"250 mm\" gives 15 risers of 180 mm, 14 treads, a run of 3500 mm, a stringer of 4420.4 mm and 35.75°. Lengths in the result are in unit (mm or in) with at most 3 decimals. All risers are equal. going is the tread depth without nosing. stringer_length is √(total_rise² + total_run²); pitch_line_length is treads × √(riser² + going²), along the step corners, which some guides call the stringer length. angle_degrees is the pitch, atan(riser ÷ going). steps has for each step the height from the lower floor, the same as a mark on a tape (nearest 1 mm or 1/16 in) and the distance from the first riser: use these heights and do not repeat one rounded riser. comfort_600_to_640_mm says if 2 × riser + going is within, below or above 600 to 640 mm, a rule of thumb and not a code. checks says if the limits you gave (max_riser, min_going, run) are met. No building code limits are built in; tell the user to check the local code. Show the notes: they say which reading was used if an input had two meanings. Not for winders, spirals, landings, headroom or structural sizing.",
        parameters = schema_json()
    ),
)]
impl StairCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "stair-calculator", run) {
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
                "rise": { "type": "string", "description": RISE },
                "max_riser": { "type": "string", "default": "", "description": MAX_RISER },
                "risers": { "type": "integer", "minimum": 2, "maximum": 200, "description": RISERS },
                "going": { "type": "string", "default": "", "description": GOING },
                "run": { "type": "string", "default": "", "description": RUN },
                "min_going": { "type": "string", "default": "", "description": MIN_GOING },
                "top_step": { "type": "string", "enum": ["upper_floor", "level_tread"], "default": "upper_floor", "description": TOP_STEP },
                "units": { "type": "string", "enum": ["auto", "metric", "imperial"], "default": "auto", "description": UNITS }
            },
            "required": ["rise"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "stair-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The forms, limits and example in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_DECIMALS, core::PART_MM, core::TOTAL_MM, core::COMFORT_MM), (60, 6, (10, 1000), (20, 200_000), (600, 640)));
        for rise in ["2700 mm", "270 cm", "2.7 m", "2 m 70 cm", "108 in", "9 ft", "9' 2 1/2\"", "9 ft 2.5 in"] {
            assert!(call(json!({ "rise": rise, "max_riser": "7-3/4 in", "going": "10 in" })).is_ok(), "{rise}");
        }
        for rise in [json!("2700"), json!(2700), json!("7,714 in"), json!("2.700 mm")] {
            assert!(call(json!({ "rise": rise, "max_riser": "180 mm", "going": "250 mm" })).is_err(), "{rise}");
        }
    }

    // The values of the order for this tool
    #[test]
    fn response() {
        for risers in [json!(null), json!(15), json!("15"), json!(15.0)] {
            let r = call(json!({ "rise": "2700 mm", "max_riser": "180 mm", "going": "250 mm", "risers": risers })).unwrap();
            assert_eq!((&r["unit"], &r["risers"], &r["treads"], &r["riser_height"]), (&json!("mm"), &json!(15), &json!(14), &json!(180.0)));
            assert_eq!((&r["total_run"], &r["stringer_length"], &r["angle_degrees"]), (&json!(3500.0), &json!(4420.4), &json!(35.75)));
            assert_eq!((&r["two_risers_plus_going_mm"], &r["comfort_600_to_640_mm"], &r["checks"][0]["met"]), (&json!(610.0), &json!("within"), &json!(true)));
            assert_eq!(r["steps"][14], json!({ "step": 15, "height": 2700.0, "mark": "2700", "distance": 3500.0 }));
        }
    }

    #[test]
    fn only_rise() {
        let r = call(json!({ "rise": "2700 mm", "risers": null, "units": null })).unwrap();
        assert_eq!(r["options"][1], json!({ "risers": 15, "riser_height": 180.0, "going_from": 240.0, "going_to": 280.0 }));
        assert!(r["notes"][0].as_str().unwrap().contains("a list to choose from"));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "missing field `rise`"),
            (json!({ "rise": 2.7, "risers": 15, "going": "250 mm" }), "has no unit"),
            (json!({ "rise": ["2.7 m"] }), "text with a unit"),
            (json!({ "rise": "2.7 m", "risers": 14.5, "going": "250 mm" }), "whole number"),
            (json!({ "rise": "2.7 m", "steps": 15 }), "unknown field `steps`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
