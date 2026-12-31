//! gizza-ai/line-equation-calculator: the equation of a straight line in every common form, from
//! two points, a point and a slope, an intercept, or an equation. Thin wrapper: the chat schema
//! is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_line_equation_calculator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    point: String,
    #[serde(deserialize_with = "text")]
    point2: String,
    #[serde(deserialize_with = "text")]
    slope: String,
    #[serde(deserialize_with = "text")]
    intercept: String,
    #[serde(deserialize_with = "text")]
    equation: String,
    #[serde(deserialize_with = "text")]
    through: String,
}

/// Agents often send 2, [1, 2] or {"x": 1, "y": 2} instead of text.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let single = |v: &Value| match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    };
    let value = Value::deserialize(d)?;
    let pair = match &value {
        Value::Null => return Ok(String::new()),
        Value::Array(a) if a.len() == 2 => (single(&a[0]), single(&a[1])),
        Value::Object(o) if o.len() == 2 => (o.get("x").and_then(single), o.get("y").and_then(single)),
        other => (single(other), None),
    };
    match pair {
        (Some(x), Some(y)) => Ok(format!("({x}; {y})")),
        (Some(s), None) if !value.is_array() && !value.is_object() => Ok(s),
        _ => Err(serde::de::Error::custom("every value must be text, such as \"(1, 2)\" for a point, \"1/3\" for a slope or \"y = 2x + 1\" for an equation")),
    }
}

fn run(a: Args) -> Result<core::Answer, SkillError> {
    core::calculate(&core::Input {
        point: &a.point,
        point2: &a.point2,
        slope: &a.slope,
        intercept: &a.intercept,
        equation: &a.equation,
        through: &a.through,
    })
    .map_err(SkillError::InvalidArgs)
}

const POINT: &str = "A point of the line, such as \"(1, 2)\", \"(-3/4, 0.5)\" or \"1, 2\". Give it with point2, slope or intercept. For an x-intercept of 3, enter the point \"(3, 0)\". Coordinates are whole numbers, fractions, mixed numbers such as 1 1/2, decimals with a point, or a calculation such as (5-2)/7, and are exact: 0.333 is 333/1000, so write 1/3. With decimal commas, separate x and y with a semicolon: \"(1,5; 2,5)\"; \"1,5, 2,5\" and \"1 1/2\" are errors. \"1,500\" is the point (1, 500) and \"1,234.5\" is (1, 234.5), with a note. Two points in parentheses, \"(1, 2) (4, 3)\", work too. In every field, a numerator and a denominator have at most 20 digits, and the text at most 500 characters. No roots, pi or variables: write decimals.";
const POINT2: &str = "A second, different point of the line, written like point. With two points, the result also has the distance between them and the midpoint. Two points with the same x give a vertical line.";
const SLOPE: &str = "Slope, rise divided by run, such as \"1/3\", \"-2\" or \"0.5\"; also a calculation such as \"(3-2)/(4-1)\". Give it with point or intercept. \"undefined\" or \"vertical\" with a point gives a vertical line, 0 a horizontal one; \"none\" is an error because it could mean both. Not an angle or a percentage. \"1,500\" is an error because it could be 1500 or 1.5; \"1,5\" is read as 1.5, with a note, but \"(1,5)\" is an error because it could be a point.";
const INTERCEPT: &str = "The y-intercept b in y = mx + b, one number, such as \"5/3\". Give it with slope or point. Not the point: for (0, 5) enter 5; \"(0,5)\" is an error. \"0,5\" is read as 0.5, with a note. Not the x-intercept: enter that as a point.";
const EQUATION: &str = "Instead of the other fields: a linear equation in x and y in any form, such as \"y = 2x + 1\", \"3x - 2y = 6\", \"y - 2 = 1/3(x - 1)\", \"x/3 + y/4 = 1\", \"f(x) = 2x\" or \"x = 4\". \"1/2x\" is read as (1/2)x, with a note; \"x/2y\", \"1/2/3x\" and \"2 x 3\" are errors, so use * and parentheses. \"y(x)\" is read as y, a function of x, with a note. Without an = sign, \"2x + 3\" is read as y = 2x + 3, with a note. Without y, as in \"3x + 2 = 8\", it is a vertical line. No powers, inequalities, division by x or y, or other letters such as m and b. At most 20 nested parentheses. For where two lines meet, use linear-system-solver.";
const THROUGH: &str = "Optional: another point, written like point. The result then also has the parallel and the perpendicular to the line through this point.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("equation").describe(EQUATION))
        .param(Param::string("point").describe(POINT))
        .param(Param::string("point2").describe(POINT2))
        .param(Param::string("slope").describe(SLOPE))
        .param(Param::string("intercept").describe(INTERCEPT))
        .param(Param::string("through").describe(THROUGH))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct LineEquationCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/line-equation-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Find the equation of a line from two points, a point and a slope, or another equation",
    skill(
        description = "Find the equation of a straight line, in exact fractions. Enter one of: point and point2; point and slope; slope and intercept; point and intercept; or equation. More values than needed are checked, and an error says which one does not fit. Returns equation (\"y = (1/3)x + 5/3\", or \"x = 4\" for a vertical line), read_as (check it), slope_intercept, point_slope (from the first point, or else from the y-intercept), standard (Ax + By = C with whole numbers without a common factor, A not negative), slope as a fraction, angle_degrees (from -90 to 90) and inclination_degrees (counterclockwise from the x-axis, 0 to 180), both rounded to 10 significant digits, y_intercept and x_intercept (one number each), steps, and notes: read them, they say how unclear input was read. Fields ending in _decimal are rounded to 10 significant digits if needed, but a long whole part is kept; equation_decimal is null if there is no fraction, and has ≈ if it is rounded. Values are text. A vertical line has null for slope, slope_intercept, point_slope and y_intercept; a horizontal line has null for x_intercept. Two points also give distance (exact, such as \"√10\"; null if it cannot be simplified quickly), distance_decimal and midpoint. With through, parallel and perpendicular have equation, standard and slope. To fit a line to more than two points use least-squares-regression.",
        parameters = schema_json()
    ),
)]
impl LineEquationCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "line-equation-calculator", run) {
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
                "point": { "type": "string", "description": POINT },
                "point2": { "type": "string", "description": POINT2 },
                "slope": { "type": "string", "description": SLOPE },
                "intercept": { "type": "string", "description": INTERCEPT },
                "equation": { "type": "string", "description": EQUATION },
                "through": { "type": "string", "description": THROUGH }
            },
            "additionalProperties": false
        });
        let mut derived: Value = serde_json::from_str(&schema_json()).unwrap();
        // Nothing is required; an empty list says the same.
        if derived["required"] == json!([]) {
            derived.as_object_mut().unwrap().remove("required");
        }
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "line-equation-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The line and the two related ones by hand; calculator.net prints 5 and 53.13 for (3, 4) and (6, 8).
    #[test]
    fn response() {
        let r = call(json!({ "point": "(3, 4)", "point2": "(6, 8)", "through": "(0, 1)" })).unwrap();
        assert_eq!(
            r,
            json!({
                "equation": "y = (4/3)x",
                "read_as": "the line through (3, 4) and (6, 8)",
                "slope_intercept": "y = (4/3)x",
                "equation_decimal": "y ≈ 1.333333333x",
                "point_slope": "y - 4 = (4/3)(x - 3)",
                "standard": "4x - 3y = 0",
                "slope": "4/3",
                "slope_decimal": "1.333333333",
                "angle_degrees": "53.13010235",
                "inclination_degrees": "53.13010235",
                "y_intercept": "0",
                "y_intercept_decimal": "0",
                "x_intercept": "0",
                "x_intercept_decimal": "0",
                "distance": "5",
                "distance_decimal": "5",
                "midpoint": "(9/2, 6)",
                "midpoint_decimal": "(4.5, 6)",
                "parallel": { "equation": "y = (4/3)x + 1", "equation_decimal": "y ≈ 1.333333333x + 1", "standard": "4x - 3y = -3", "slope": "4/3" },
                "perpendicular": { "equation": "y = -(3/4)x + 1", "equation_decimal": "y = -0.75x + 1", "standard": "3x + 4y = 4", "slope": "-3/4" },
                "steps": r["steps"],
                "notes": []
            })
        );
        let r = call(json!({ "equation": "x = 4" })).unwrap();
        for field in ["slope", "slope_intercept", "point_slope", "y_intercept"] {
            assert_eq!(r[field], Value::Null, "{field}");
        }
        assert!(r.get("distance").is_none() && r.get("parallel").is_none());
        assert_eq!(call(json!({ "equation": "y = 4" })).unwrap()["x_intercept"], Value::Null);
    }

    #[test]
    fn other_json_types() {
        for (p, q) in [(json!([1, 2]), json!([4, 3])), (json!({ "x": 1, "y": "2" }), json!({ "x": 4.0, "y": 3 })), (json!(["1", "2"]), json!("4 3"))] {
            assert_eq!(call(json!({ "point": p, "point2": q, "slope": null })).unwrap()["standard"], "x - 3y = -5");
        }
        assert_eq!(call(json!({ "slope": 0.5, "intercept": -2 })).unwrap()["equation"], "y = (1/2)x - 2");
        for bad in [json!({ "point": [1, 2, 3] }), json!({ "point": [[1, 2], [4, 3]] }), json!({ "point": { "x": 1, "z": 2 } }), json!({ "slope": true })] {
            assert!(call(bad.clone()).unwrap_err().contains("every value must be text"), "{bad}");
        }
        assert!(call(json!({ "points": "(1, 2)" })).unwrap_err().contains("unknown field `points`"));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_DIGITS, core::MAX_NESTING, core::DECIMAL_DIGITS), (500, 20, 20, 10));
        for (p, is_possible) in [("(-3/4, 0.5)", true), ("1, 2", true), ("(1 1/2, (5-2)/7)", true), ("(1,5; 2,5)", true), ("1,500", true), ("1,5, 2,5", false), ("1 1/2", false), ("(pi, 1)", false)] {
            assert_eq!(call(json!({ "point": p, "slope": 1 })).is_ok(), is_possible, "{p}");
        }
        for (m, is_possible) in [("(3-2)/(4-1)", true), ("undefined", true), ("vertical", true), ("1,5", true), ("(1,5)", false), ("none", false), ("1,500", false), ("45°", false), ("50%", false)] {
            assert_eq!(call(json!({ "point": "(1, 2)", "slope": m })).is_ok(), is_possible, "{m}");
        }
        for (b, is_possible) in [("5/3", true), ("5", true), ("0,5", true), ("(0,5)", false), ("(0, 5)", false)] {
            assert_eq!(call(json!({ "slope": 1, "intercept": b })).is_ok(), is_possible, "{b}");
        }
        // "A long whole part is kept", in every field. 12345678901234567889 × √2 from Python, decimal.
        let r = call(json!({ "point": "(12345678901234567890, 1)", "point2": "(1, 12345678901234567890)" })).unwrap();
        assert_eq!((&r["distance_decimal"], &r["midpoint_decimal"]), (&json!("17459426538829296124"), &json!("(6172839450617283946, 6172839450617283946)")));
        for (e, is_possible) in [
            ("y = 2x + 1", true), ("3x - 2y = 6", true), ("y - 2 = 1/3(x - 1)", true), ("x/3 + y/4 = 1", true), ("f(x) = 2x", true), ("y(x) = 2x", true), ("x = 4", true),
            ("y = 1/2x", true), ("2x + 3", true), ("3x + 2 = 8", true), ("x/2y = 1", false), ("y = 1/2/3x", false), ("y = 2 x 3", false), ("y = mx + b", false),
        ] {
            assert_eq!(call(json!({ "equation": e })).is_ok(), is_possible, "{e}");
        }
    }
}
