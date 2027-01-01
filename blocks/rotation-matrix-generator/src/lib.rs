//! gizza-ai/rotation-matrix-generator: 2D and 3D rotation matrices from an angle, an axis and an
//! angle, or Euler angles. Thin wrapper: the chat schema is single-sourced from descriptor();
//! the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_rotation_matrix_generator_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Number, Value};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    angle: String,
    #[serde(deserialize_with = "text")]
    axis: String,
    sequence: Option<String>,
    frame: Option<String>,
    #[serde(deserialize_with = "text")]
    point: String,
    unit: Option<String>,
    convention: Option<String>,
    decimals: Option<f64>,
}

/// Agents often send 90, [1, 0, 0] or {"x": 1, "y": 0, "z": 0} instead of text.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let single = |v: &Value| match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    };
    let list = match Value::deserialize(d)? {
        Value::Null => return Ok(String::new()),
        Value::Array(a) if (1..=6).contains(&a.len()) => a.iter().map(single).collect::<Option<Vec<_>>>(),
        Value::Object(o) if o.keys().all(|k| ["x", "y", "z"].contains(&k.as_str())) && o.len() >= 2 => {
            ["x", "y", "z"].iter().filter_map(|k| o.get(*k)).map(single).collect()
        }
        other => return single(&other).ok_or_else(|| serde::de::Error::custom("angle, axis and point must be text, such as \"90\", \"10, 20, 30\", \"z\" or \"(1, 0, 0)\"")),
    };
    // Semicolons keep a decimal comma inside a value apart from the next value.
    list.map(|l| l.join("; ")).ok_or_else(|| serde::de::Error::custom("a list for angle, axis or point must hold only numbers, such as [1, 0, 0]"))
}

#[derive(Serialize)]
struct Quaternion {
    x: Number,
    y: Number,
    z: Number,
    w: Number,
}

#[derive(Serialize)]
struct AxisAngle {
    axis: Option<Vec<Number>>,
    angle_degrees: Number,
    angle_radians: Number,
}

#[derive(Serialize)]
struct Resp {
    read_as: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    same_as: Option<String>,
    convention: String,
    formula: String,
    matrix: Vec<Vec<Number>>,
    matrix_exact: Option<Vec<Vec<String>>>,
    inverse: Vec<Vec<Number>>,
    quaternion: Quaternion,
    axis_angle: AxisAngle,
    #[serde(skip_serializing_if = "Option::is_none")]
    point: Option<Vec<Number>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rotated_point: Option<Vec<Number>>,
    notes: Vec<String>,
}

/// 0 and not 0.0. All values are finite and at most 1e13 in size.
fn number(x: f64) -> Number {
    if x.fract() == 0.0 {
        return (x as i64).into();
    }
    Number::from_f64(x).unwrap_or_else(|| 0.into())
}

fn numbers(v: &[f64]) -> Vec<Number> {
    v.iter().copied().map(number).collect()
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let field = |t: &Option<String>| t.clone().unwrap_or_default();
    let (sequence, frame, unit, convention) = (field(&a.sequence), field(&a.frame), field(&a.unit), field(&a.convention));
    let mut r = core::calculate(&core::Input {
        angle: &a.angle,
        axis: &a.axis,
        sequence: &sequence,
        frame: &frame,
        point: &a.point,
        unit: &unit,
        convention: &convention,
        decimals: a.decimals,
    })
    .map_err(SkillError::InvalidArgs)?;
    // The page always sends a sequence, so this note is only for callers who chose one.
    if !r.euler && !sequence.trim().is_empty() {
        r.notes.push("The sequence was not used, because it needs three angles.".into());
    }
    let table = |m: &[Vec<f64>]| m.iter().map(|r| numbers(r)).collect();
    let [x, y, z, w] = r.quaternion.map(number);
    Ok(Resp {
        matrix: table(&r.matrix),
        inverse: table(&r.inverse),
        quaternion: Quaternion { x, y, z, w },
        axis_angle: AxisAngle { axis: r.axis.map(|a| numbers(&a)), angle_degrees: number(r.angle_degrees), angle_radians: number(r.angle_radians) },
        point: r.point.as_deref().map(numbers),
        rotated_point: r.rotated_point.as_deref().map(numbers),
        read_as: r.read_as,
        same_as: r.same_as,
        convention: r.convention,
        formula: r.formula,
        matrix_exact: r.matrix_exact,
        notes: r.notes,
    })
}

const ANGLE: &str = "One angle, such as \"90\", \"-45.5\" or \"pi/2\", or three Euler angles in the order of the sequence, such as \"10, 20, 30\" (0 for an angle that is not used). Positive is counterclockwise; write a clockwise angle as a negative number. Without a unit an angle is in degrees, unless unit is radians; angles with pi are in radians; \"90 deg\" or \"1.5 rad\" sets the unit of one angle, and a unit after only the last of three angles counts for all three. \"1.5708\" is read as degrees, with a note. Numbers can be decimals with a point, fractions such as 1/3, multiples of pi such as 2pi/3, or roots such as sqrt(2)/2; no sums. \"1,500\" is an error because it could be 1500 or 1.5; \"1,5\" and \"1.500\" are read as 1.5, with a note; separate values with decimal commas by semicolons. No minutes and seconds, turns or gradians. At most 1000000 degrees or 1000 radians. In angle, axis and point, a number has at most 60 characters and 30 digits, and the text at most 500 characters.";
const AXIS: &str = "For one angle in 3D: the axis through the origin, as x, y, z, -x, -y, -z or a vector such as \"(1, 1, 0)\". A vector that has not the length 1 is scaled to it, with a note. (0, 0, 0) is an error. Leave it empty for a 2D rotation, and for Euler angles.";
const SEQUENCE: &str = "Required for three angles: the axes in the order of the angles. ZYX with the angles yaw, pitch, roll is common in aerospace and robotics. Use upper case and set frame; lower case without frame is an error, because it means extrinsic in SciPy but not elsewhere. Ignored for one angle.";
const FRAME: &str = "For three angles: \"intrinsic\" (default) turns about the axes of the object, which move with every turn; for ZYX, R = Rz(a)·Ry(b)·Rx(c). \"extrinsic\" turns about the fixed axes, first angle first; for ZYX, R = Rx(c)·Ry(b)·Rz(a). Intrinsic ZYX with a, b, c equals extrinsic XYZ with c, b, a. In SciPy, upper case is intrinsic and lower case is extrinsic.";
const POINT: &str = "Optional: a point to rotate about the origin, such as \"(1, 0)\" in 2D or \"(1, 0, 0)\" in 3D. To rotate about another center, subtract the center first and add it again afterwards. \"1,500\" is the point (1, 500) and \"1 1/2\" is (1, 1/2), each with a note. Coordinates are at most 1000000000000 in size.";
const UNIT: &str = "Unit of angles that have no unit of their own: \"degrees\" (default) or \"radians\". Angles with pi are always in radians.";
const CONVENTION: &str = "\"active\" (default) turns the point and keeps the axes. \"passive\" turns the axes and keeps the point, which gives the transpose; use it for direction cosine matrices that convert coordinates into a rotated frame.";
const DECIMALS: &str = "Decimals of the results, 2 to 12 (default 10). Trailing zeros are not shown. A rotated point larger than 10000 can have fewer decimals, because it is rounded to 15 significant digits, and one smaller than 1 can have more.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("angle").required().describe(ANGLE))
        .param(Param::string("axis").describe(AXIS))
        .param(Param::enumv("sequence", core::SEQUENCES).describe(SEQUENCE))
        .param(Param::enumv("frame", core::FRAMES).default("intrinsic").describe(FRAME))
        .param(Param::string("point").describe(POINT))
        .param(Param::enumv("unit", core::UNITS).default("degrees").describe(UNIT))
        .param(Param::enumv("convention", core::CONVENTIONS).default("active").describe(CONVENTION))
        .param(
            Param::integer("decimals")
                .default(core::DEFAULT_DECIMALS)
                .min(f64::from(core::MIN_DECIMALS))
                .max(f64::from(core::MAX_DECIMALS))
                .describe(DECIMALS),
        )
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct RotationMatrixGenerator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/rotation-matrix-generator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Make a 2D or 3D rotation matrix from an angle, an axis and an angle, or Euler angles",
    skill(
        description = "Make a rotation matrix. Enter angle alone for a 2D (2 × 2) matrix; angle and axis for a 3D rotation about x, y, z or any vector (Rodrigues' formula); or three angles and a sequence for Euler angles (12 sequences, intrinsic or extrinsic). Right-handed axes, column vectors (p' = R·p), counterclockwise for positive angles, and active (the point turns) unless convention is passive. Returns read_as (check it), same_as (the same Euler rotation in the other frame), convention, formula, matrix (rows of numbers), matrix_exact (rows of texts such as \"√3/2\"; null unless all angles are multiples of 15° and the values are short), inverse (the transpose), quaternion (labelled x, y, z, w, where w is the real part; SciPy also uses the order x, y, z, w, but many other programs put w first; w is not negative, and the quaternion with all signs changed is the same rotation), axis_angle (unit axis, and the angle from 0 to 180 degrees; axis is null if nothing turns), and notes: read them, they say how unclear input was read. With point also point (as read) and rotated_point. For 2D, quaternion and axis_angle are for the same turn about z. With passive, all results belong to the passive matrix. To multiply matrices use matrix-multiply.",
        parameters = schema_json()
    ),
)]
impl RotationMatrixGenerator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "rotation-matrix-generator", run) {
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
                "angle": { "type": "string", "description": ANGLE },
                "axis": { "type": "string", "description": AXIS },
                "sequence": { "type": "string", "enum": ["ZYX", "XYZ", "XZY", "YXZ", "YZX", "ZXY", "ZXZ", "ZYZ", "XYX", "XZX", "YXY", "YZY"], "description": SEQUENCE },
                "frame": { "type": "string", "enum": ["intrinsic", "extrinsic"], "default": "intrinsic", "description": FRAME },
                "point": { "type": "string", "description": POINT },
                "unit": { "type": "string", "enum": ["degrees", "radians"], "default": "degrees", "description": UNIT },
                "convention": { "type": "string", "enum": ["active", "passive"], "default": "active", "description": CONVENTION },
                "decimals": { "type": "integer", "minimum": 2, "maximum": 12, "default": 10, "description": DECIMALS }
            },
            "required": ["angle"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "rotation-matrix-generator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// 90° about z moves (1, 0, 0) to (0, 1, 0): Wikipedia, "Rotation matrix". The quaternion is
    /// SciPy's from_euler('z', 90, degrees=True).as_quat(), in the order x, y, z, w.
    #[test]
    fn response() {
        let r = call(json!({ "angle": "90", "axis": "z", "point": "(1, 0, 0)" })).unwrap();
        assert_eq!(r["matrix"].to_string(), "[[0,-1,0],[1,0,0],[0,0,1]]");
        assert_eq!(r["inverse"].to_string(), "[[0,1,0],[-1,0,0],[0,0,1]]");
        assert_eq!(r["quaternion"], json!({ "x": 0, "y": 0, "z": 0.7071067812, "w": 0.7071067812 }));
        assert_eq!(r["axis_angle"], json!({ "axis": [0, 0, 1], "angle_degrees": 90, "angle_radians": 1.5707963268 }));
        assert_eq!((&r["point"], &r["rotated_point"]), (&json!([1, 0, 0]), &json!([0, 1, 0])));
        assert_eq!(r["notes"], json!([]));
        assert!(r.get("same_as").is_none());
        let r = call(json!({ "angle": "20" })).unwrap();
        assert_eq!(r["matrix_exact"], Value::Null);
        assert!(r.get("rotated_point").is_none());
        assert_eq!(call(json!({ "angle": "0" })).unwrap()["axis_angle"]["axis"], Value::Null);
    }

    #[test]
    fn other_json_types() {
        assert_eq!(call(json!({ "angle": 90, "axis": null })).unwrap()["matrix"], json!([[0, -1], [1, 0]]));
        let want = call(json!({ "angle": "10, 20, 30", "sequence": "ZYX", "point": "1, 2, 3" })).unwrap();
        for (angle, point) in [(json!([10, 20, 30]), json!([1, 2, 3])), (json!(["10", "20", 30.0]), json!({ "x": 1, "y": 2, "z": 3 }))] {
            let r = call(json!({ "angle": angle, "sequence": "ZYX", "point": point })).unwrap();
            assert_eq!((&r["matrix"], &r["rotated_point"]), (&want["matrix"], &want["rotated_point"]));
        }
        assert_eq!(call(json!({ "angle": [90], "axis": [0, 0, 2] })).unwrap()["matrix"][1][0], json!(1));
        for bad in [json!({ "angle": true }), json!({ "angle": "90", "axis": [[1, 0, 0]] }), json!({ "angle": "90", "point": { "a": 1, "b": 2 } })] {
            assert!(call(bad.clone()).unwrap_err().contains("must"), "{bad}");
        }
        assert!(call(json!({ "angle": "90", "angles": "1" })).unwrap_err().contains("unknown field `angles`"));
        assert!(call(json!({})).unwrap_err().contains("Enter \"angle\""));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_NUMBER_CHARS, core::MAX_DEGREES, core::MAX_RADIANS, core::MAX_COORDINATE), (500, 60, 1_000_000, 1000.0, 1e12));
        for (angle, is_possible) in [("90", true), ("-45.5", true), ("pi/2", true), ("2pi/3", true), ("1/3", true), ("sqrt(2)/2", true), ("90 deg", true), ("1.5 rad", true), ("1.5708", true), ("1,5", true), ("1,500", false), ("1+2", false), ("30° 15'", false), ("1 turn", false), ("1000000", true), ("1000000.1", false), ("1000 rad", true), ("1000.1 rad", false), ("0.123456789012345678901234567890", true), ("1.1234567890123456789012345678901", false)] {
            assert_eq!(call(json!({ "angle": angle })).is_ok(), is_possible, "{angle}");
        }
        let has_note = |body: Value| !call(body).unwrap()["notes"].as_array().unwrap().is_empty();
        for body in [json!({ "angle": "1.5708" }), json!({ "angle": "1,5" }), json!({ "angle": "1.500" }), json!({ "angle": "9", "axis": "(1, 1, 0)" }), json!({ "angle": "9", "point": "1,500" }), json!({ "angle": "9", "point": "1 1/2" }), json!({ "angle": "90", "sequence": "ZYX" })] {
            assert!(has_note(body.clone()), "{body}");
        }
        assert!(call(json!({ "angle": "1, 2, 3" })).unwrap_err().contains("sequence"));
        assert!(call(json!({ "angle": "1, 2, 3", "sequence": "zyx" })).is_err());
        let r = call(json!({ "angle": "1, 2, 3", "sequence": "ZYX" })).unwrap();
        assert_eq!(r["formula"], "R = Rz(1°) · Ry(2°) · Rx(3°)");
        assert_eq!(r["same_as"], "extrinsic XYZ with the angles 3°, 2°, 1°");
        let r = call(json!({ "angle": "1, 2, 3", "sequence": "ZYX", "frame": "extrinsic" })).unwrap();
        assert_eq!(r["formula"], "R = Rx(3°) · Ry(2°) · Rz(1°)");
        let decimals = |x: &str| {
            let r = call(json!({ "angle": "20", "point": format!("{x}, 0") })).unwrap();
            r["rotated_point"][0].to_string().split('.').nth(1).map_or(0, str::len)
        };
        assert_eq!((decimals("9999"), decimals("100000")), (10, 9));
    }
}
