//! gizza-ai/projectile-motion: range, height and flight time of a projectile.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{build_media_envelope, Input, Param, SkillError, SkillResultExt, ToolDescriptor};
use gizza_ai_projectile_motion_core as core;
use serde::{Deserialize, Deserializer};
use wafer_sdk::*;

/// The picture is under 12 kB.
const MAX_OUTPUT_BYTES: usize = 100_000;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    speed: String,
    #[serde(default, deserialize_with = "text")]
    angle: String,
    #[serde(default, deserialize_with = "text")]
    height: String,
    #[serde(default, deserialize_with = "text")]
    landing_height: String,
    #[serde(default, deserialize_with = "text")]
    distance: String,
    #[serde(default, deserialize_with = "text")]
    gravity: String,
    #[serde(default, deserialize_with = "text")]
    units: String,
    #[serde(default, deserialize_with = "text")]
    table_points: String,
}

/// Agents often send 20 instead of "20".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde_json::Value;
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        other => Err(serde::de::Error::custom(format!("expected a number or text such as \"20 m/s\", not {}", if other.is_boolean() { "true or false" } else { "a list or an object" }))),
    }
}

const SPEED: &str = "Launch speed: a number, or a number with m/s, km/h, mph, ft/s, knots, km/s or cm/s, e.g. \"20\" or \"60 mph\". Without a unit it is m/s, or ft/s if units is imperial. 0 to 100000 m/s; not negative. Write \"solve\" to calculate the speed that hits a target; that needs angle and distance. In all number fields, use a dot for decimals and no thousands separators: 1,500 is an error because it could be 1.5. At most 60 characters per field.";
const ANGLE: &str = "Launch angle above the horizontal in degrees, from -90 to 90, e.g. \"45\"; 0 is horizontal, 90 straight up, negative is downward. Radians need the unit: \"0.785 rad\" or \"pi/4\". Write \"solve\" to calculate the angles that hit a target; that needs speed and distance. There are usually two, a low and a high one.";
const HEIGHT: &str = "Launch height, default 0, measured from the same level as landing_height. A number, or a number with m, cm, mm, km, ft, in, yd or mi, or \"5 ft 6 in\"; without a unit it is m, or ft if units is imperial. For a throw from a cliff or a hand, enter the height above the ground, as a positive number. A negative height is an error unless landing_height is given. Up to 10000 km.";
const LANDING_HEIGHT: &str = "Height at which the projectile lands, or the height of the target, default 0; same format as height. If it is above the launch height, the result is for the second time the projectile is at this height, on the way down. It is an error if the projectile never gets that high.";
const DISTANCE: &str = "Optional horizontal distance from the launch point, more than 0; same format as height. With both speed and angle: the result also has the height of the projectile there, e.g. to check if it clears a wall. With speed or angle set to \"solve\": the distance of the target, whose height is landing_height. A calculated flight ends at the target, also if it is hit on the way up.";
const GRAVITY: &str = "Gravity, default earth, which is standard gravity, 9.80665 m/s². Textbooks often use 9.8, 9.81 or 10: enter that number to get their results. A number from 0.01 to 1000 m/s² (ft/s² if units is imperial), a number with m/s2, ft/s2 or g, or a name: earth, moon (1.62), mars (3.71), mercury (3.7), venus (8.87), jupiter (24.79), saturn (10.44), uranus (8.87), neptune (11.15), pluto (0.62). 32.2 without a unit is an error if units is metric, and so is 9.81 if units is imperial.";
const UNITS: &str = "Units of the result, and of numbers without a unit. metric (default): m, m/s and m/s². imperial: ft, ft/s and ft/s².";
const TABLE_POINTS: &str = "Number of points of the path to list as comma-separated time, x, y, vx, vy and speed, at equal time steps from launch to landing: 2 to 500. 0 (default) for no table.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("speed").required().describe(SPEED))
        .param(Param::string("angle").required().describe(ANGLE))
        .param(Param::string("height").default("0").describe(HEIGHT))
        .param(Param::string("landing_height").describe(LANDING_HEIGHT))
        .param(Param::string("distance").describe(DISTANCE))
        .param(Param::string("gravity").default("earth").describe(GRAVITY))
        .param(Param::enumv("units", ["metric", "imperial"]).default("metric").describe(UNITS))
        .param(Param::integer("table_points").default(0).min(0.0).max(f64::from(core::MAX_TABLE_POINTS)).describe(TABLE_POINTS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

fn run(body: &[u8]) -> Result<Vec<u8>, SkillError> {
    let a: Args = serde_json::from_slice(body).invalid_args("projectile-motion")?;
    let s = core::solve(&core::Input {
        speed: &a.speed,
        angle: &a.angle,
        height: &a.height,
        landing_height: &a.landing_height,
        distance: &a.distance,
        gravity: &a.gravity,
        units: &a.units,
        table_points: &a.table_points,
    })
    .map_err(SkillError::InvalidArgs)?;
    build_media_envelope(s.svg().as_bytes(), "image/svg+xml", "projectile-motion.svg".into(), s.report(), MAX_OUTPUT_BYTES)
}

#[cfg(target_arch = "wasm32")]
struct ProjectileMotion;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/projectile-motion",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Solve projectile motion: range, maximum height, flight time and a plot of the path",
    skill(
        description = "Solve 2D projectile motion without air resistance. From a launch speed and angle it calculates the range, maximum height, flight time, impact speed and angle, velocity components, the equation of the path, and the angle for the longest range. The launch and landing heights can differ, and gravity can be that of another planet. It can also calculate the speed or the angles needed to hit a target at a distance and height, or the height at a distance. Returns text with numbers to 6 significant digits, and an SVG picture of the path. Read the notes at the end of the text if there are any: they say how doubtful input was read. Flat ground and constant gravity are assumed; air resistance, wind, spin and the curve of the planet are ignored, so fast or light objects such as bullets, golf balls and shuttlecocks fly very differently in air.",
        parameters = schema_json()
    ),
)]
impl ProjectileMotion {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run(&body) {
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
                "speed": { "type": "string", "description": SPEED },
                "angle": { "type": "string", "description": ANGLE },
                "height": { "type": "string", "default": "0", "description": HEIGHT },
                "landing_height": { "type": "string", "description": LANDING_HEIGHT },
                "distance": { "type": "string", "description": DISTANCE },
                "gravity": { "type": "string", "default": "earth", "description": GRAVITY },
                "units": { "type": "string", "enum": ["metric", "imperial"], "default": "metric", "description": UNITS },
                "table_points": { "type": "integer", "minimum": 0, "maximum": 500, "default": 0, "description": TABLE_POINTS }
            },
            "required": ["speed", "angle"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<String, String> {
        let bytes = run(body.to_string().as_bytes()).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!((&v["_for_ui"]["mime"], &v["_for_ui"]["filename"]), (&json!("image/svg+xml"), &json!("projectile-motion.svg")));
        Ok(v["_for_llm"].as_str().unwrap().to_string())
    }

    /// The limits, values and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(SPEED.contains(&format!("0 to {} m/s", core::MAX_SPEED)) && SPEED.contains(&format!("At most {} characters", core::MAX_CHARS)));
        assert!(HEIGHT.contains(&format!("Up to {} km", core::MAX_LENGTH / 1000.0)));
        assert!(GRAVITY.contains(&format!("from {} to {} m/s²", core::MIN_GRAVITY, core::MAX_GRAVITY)));
        assert!(GRAVITY.contains(&core::STANDARD_G.to_string()));
        assert!(TABLE_POINTS.contains(&format!("2 to {}", core::MAX_TABLE_POINTS)));
        for (name, g) in &core::BODIES[1..] {
            assert!(GRAVITY.contains(&format!("{} ({g})", name.to_lowercase())), "{name}");
        }
        for unit in ["m/s", "km/h", "mph", "ft/s", "knots", "km/s", "cm/s"] {
            assert!(SPEED.contains(unit) && call(json!({ "speed": format!("5 {unit}"), "angle": 45 })).is_ok(), "{unit}");
        }
        for unit in ["m", "cm", "mm", "km", "ft", "in", "yd", "mi"] {
            assert!(HEIGHT.contains(unit) && call(json!({ "speed": 5, "angle": 45, "height": format!("5 {unit}") })).is_ok(), "{unit}");
        }
        for angle in ["45", "0.785 rad", "pi/4"] {
            assert!(ANGLE.contains(angle) && call(json!({ "speed": "60 mph", "angle": angle, "height": "5 ft 6 in" })).is_ok());
        }
        assert!(call(json!({ "speed": "1,500", "angle": 45 })).is_err());
        assert!(call(json!({ "speed": 20, "angle": 45, "height": -5 })).is_err());
        assert!(call(json!({ "speed": 20, "angle": 45, "height": -5, "landing_height": 0 })).is_ok());
        assert!(call(json!({ "speed": 20, "angle": 45, "gravity": 32.2 })).is_err());
        assert!(call(json!({ "speed": 20, "angle": 45, "gravity": 9.81, "units": "imperial" })).is_err());
        assert!(call(json!({ "speed": 20, "angle": "solve", "distance": 30 })).unwrap().contains("(low path) or"));
    }

    #[test]
    fn response_and_other_json_types() {
        // albert.io: 20 m/s at 45° with g = 9.8 gives 40.82 m.
        let r = call(json!({ "speed": 20, "angle": 45.0, "gravity": 9.8, "distance": null, "table_points": 2 })).unwrap();
        assert!(r.starts_with("Range: 40.8163 m\n"), "{r}");
        assert!(r.contains("\ntime_s,x_m,y_m,"));
        assert!(call(json!({ "speed": 20 })).unwrap_err().contains("angle is missing"));
        assert!(call(json!({})).unwrap_err().contains("Enter a speed and an angle"));
        assert!(call(json!({ "speed": [20], "angle": 45 })).unwrap_err().contains("expected a number or text"));
        assert!(call(json!({ "speed": 20, "angle": 45, "velocity": 3 })).unwrap_err().contains("unknown field `velocity`"));
        assert!(call(json!({ "speed": 20, "angle": 45, "units": "us" })).unwrap_err().contains("metric or imperial"));
    }

    #[test]
    fn longest_table_and_picture_fit() {
        assert!(call(json!({ "speed": 20.123, "angle": "solve", "distance": 30.7, "table_points": 500 })).is_ok());
    }
}
