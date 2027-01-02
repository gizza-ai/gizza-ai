//! gizza-ai/kinematics-solver: motion with constant acceleration (SUVAT). Thin wrapper:
//! the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_kinematics_solver_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    displacement: String,
    #[serde(default, deserialize_with = "text")]
    initial_velocity: String,
    #[serde(default, deserialize_with = "text")]
    final_velocity: String,
    #[serde(default, deserialize_with = "text")]
    acceleration: String,
    #[serde(default, deserialize_with = "text")]
    time: String,
}

/// Agents often send 20 instead of "20".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text such as \"20 m/s\" or \"none\", or a number")),
    }
}

#[derive(Serialize)]
struct Resp {
    result: String,
    solutions: Vec<Row>,
    calculated: Vec<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

#[derive(Serialize)]
struct Row {
    displacement_m: f64,
    initial_velocity_m_s: f64,
    final_velocity_m_s: f64,
    acceleration_m_s2: f64,
    time_s: f64,
    distance_travelled_m: f64,
    equations: [String; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    motion: Option<String>,
}

fn field(q: core::Quantity) -> &'static str {
    FIELDS[q as usize]
}

const FIELDS: [&str; 5] = ["displacement", "initial_velocity", "final_velocity", "acceleration", "time"];

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::calculate([&a.displacement, &a.initial_velocity, &a.final_velocity, &a.acceleration, &a.time]).map_err(|e| SkillError::InvalidArgs(e.message()))?;
    Ok(Resp {
        result: r.headline(),
        solutions: r
            .solutions
            .iter()
            .map(|x| {
                let [s, u, v, a, t] = x.motion;
                Row {
                    displacement_m: s,
                    initial_velocity_m_s: u,
                    final_velocity_m_s: v,
                    acceleration_m_s2: a,
                    time_s: t,
                    distance_travelled_m: x.travelled(),
                    equations: x.steps.clone(),
                    motion: r.motion_text(x),
                }
            })
            .collect(),
        calculated: r.calculated.iter().map(|q| field(*q)).collect(),
        notes: r.notes,
    })
}

const DISPLACEMENT: &str = "Displacement s: how far the object ends from where it starts, with a sign, such as \"75 m\", \"-30\" or \"none\" if unknown. Negative is the other direction. If the object turns back this is not the distance travelled. Units: m, km, cm, mm, ft, mi, yd, in; without a unit it is m, with a note. Give exactly three of the five values and write \"none\" for the other two; four or five values are an error. Name each value, as in time=3: without names the order is displacement, initial_velocity, final_velocity, acceleration, time. In all fields: one number with a point for decimals and no commas, spaces or other separators (1,500 and 4,5 are errors), then the unit; at most 100 characters, 0 or a size from 1e-20 to 1e20 in SI units. No sums or ranges, no foot or inch marks (5' and 6\" are errors: write 5 ft and 6 in), and no compound values such as 5 ft 6 in.";
const INITIAL: &str = "Initial velocity u, at time 0, with a sign, such as \"20 m/s\", \"100 km/h\" or \"none\" if unknown. \"0\" if it starts from rest. Units: m/s, km/h (or kph), mph, ft/s, km/s, cm/s, kn; without a unit it is m/s, with a note. If the other velocity has a unit other than m/s, this one needs a unit too, unless it is 0.";
const FINAL: &str = "Final velocity v, at the end of the time, with a sign, such as \"0\" if it stops, \"-5 m/s\" if it moves backwards, or \"none\" if unknown. Same units and rules as initial_velocity.";
const ACCELERATION: &str = "Constant acceleration a, with a sign, such as \"2 m/s²\" (or m/s2, m/s^2), \"-9.81\" or \"none\" if unknown. Braking needs the opposite sign of the velocity: -5 for a car with a positive velocity. For free fall, type gravity yourself: \"-9.81\" if up is positive, \"9.81\" if down is positive. \"g\" is 9.80665 m/s² and \"-g\" its negative; schoolbooks use 9.8 or 9.81. Units: m/s², ft/s², g, cm/s², km/h/s, mph/s; without a unit it is m/s², with a note, but 32, 32.17, 32.174 and 32.2 need a unit, because they look like gravity in ft/s². \"9.81 g\" is an error: write \"9.81 m/s²\" or \"1 g\".";
const TIME: &str = "Time t from the start, 0 or more, such as \"8 s\", \"1.5 min\" or \"none\" if unknown. Units: s, min, h, ms; without a unit it is s, with a note. \"5 m\" is an error, because m is metres: write min. So are 1:30 and \"1 min 30 s\": write 90 s.";

fn descriptor() -> ToolDescriptor {
    let mut d = ToolDescriptor::new(Input::None);
    // All required, with "none": then the CLI example that the site writes is complete.
    for (name, text) in FIELDS.into_iter().zip([DISPLACEMENT, INITIAL, FINAL, ACCELERATION, TIME]) {
        d = d.param(Param::string(name).required().describe(text));
    }
    d
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct KinematicsSolver;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/kinematics-solver",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Solve motion with constant acceleration (SUVAT): any three of displacement, velocities, acceleration and time give the other two",
    skill(
        description = "Solves motion in a line with constant acceleration (SUVAT): give any three of displacement s, initial velocity u, final velocity v, acceleration a and time t, and write \"none\" for the other two. Use the names of the parameters: values without a name are taken in the order displacement, initial_velocity, final_velocity, acceleration, time. For falling, braking and speeding up. Returns result (the answer in words, rounded to 6 digits), calculated (the names of the two values that were not given), and solutions: each has all five values in SI units (displacement_m, initial_velocity_m_s, final_velocity_m_s, acceleration_m_s2, time_s; the calculated ones have 12 digits), distance_travelled_m (more than the displacement if the object turns back), the equations with the numbers filled in, and motion if it slows down or turns back. There can be TWO solutions if s and a are given with only one velocity, such as a ball that passes a height on the way up and on the way down: report both, the shortest time is first. A negative time is left out, with a note. Signs matter: choose one direction as positive for all values; braking is a negative acceleration for a positive velocity. It is an error if the object never gets there, if no motion fits the values, or if more than three are given. Read the notes: they say which units were assumed. Not included: motion in two dimensions (use projectile-motion), changing acceleration, air resistance, forces, two objects that meet.",
        parameters = schema_json()
    ),
)]
impl KinematicsSolver {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "kinematics-solver", run) {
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
                "displacement": { "type": "string", "description": DISPLACEMENT },
                "initial_velocity": { "type": "string", "description": INITIAL },
                "final_velocity": { "type": "string", "description": FINAL },
                "acceleration": { "type": "string", "description": ACCELERATION },
                "time": { "type": "string", "description": TIME }
            },
            "required": ["displacement", "initial_velocity", "final_velocity", "acceleration", "time"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "kinematics-solver", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The units and limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::SMALLEST, core::LARGEST), (100, 1e-20, 1e20));
        // Values without a name follow the order of `required`, and --help lists the options by alphabet.
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(schema["required"], json!(FIELDS));
        assert!(DISPLACEMENT.contains(&format!("without names the order is {}.", FIELDS.join(", "))));
        for (q, text) in core::Quantity::ALL.into_iter().zip([DISPLACEMENT, INITIAL, INITIAL, ACCELERATION, TIME]) {
            let units = text.split("Units: ").nth(1).unwrap().split(';').next().unwrap().replace(" (or kph)", "");
            assert_eq!(units, q.units().iter().map(|u| u.name).collect::<Vec<_>>().join(", "));
        }
    }

    #[test]
    fn response_and_other_json_types() {
        // From the task: u 0, a 9.81, t 3: s 44.145 m, v 29.43 m/s
        assert_eq!(
            call(json!({ "displacement": "none", "initial_velocity": 0, "final_velocity": null, "acceleration": "9.81 m/s²", "time": "3 s" })).unwrap(),
            json!({
                "result": "Displacement s = 44.145 m, final velocity v = 29.43 m/s",
                "solutions": [{
                    "displacement_m": 44.145, "initial_velocity_m_s": 0.0, "final_velocity_m_s": 29.43, "acceleration_m_s2": 9.81, "time_s": 3.0, "distance_travelled_m": 44.145,
                    "equations": ["v = u + at = 0 + 9.81 × 3 = 29.43 m/s", "s = ut + ½at² = 0 × 3 + ½ × 9.81 × 3² = 44.145 m"]
                }],
                "calculated": ["displacement", "final_velocity"]
            })
        );
        // From the task: two answers
        let r = call(json!({ "displacement": 10, "initial_velocity": 15, "acceleration": -9.81 })).unwrap();
        assert_eq!(r["solutions"].as_array().unwrap().len(), 2);
        assert_eq!(r["solutions"][1]["final_velocity_m_s"].as_f64().map(|v| (v * 1000.0).round()), Some(-5367.0));
        // 11.4679 up and 1.4679 down
        assert_eq!(r["solutions"][1]["distance_travelled_m"].as_f64().map(|v| (v * 1000.0).round()), Some(12936.0));
        for (body, message) in [
            (json!({}), "Enter three of the five values"),
            (json!({ "time": [3] }), "must be text"),
            (json!({ "distance": 20 }), "unknown field `distance`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
