//! gizza-ai/triangle-solver: solves a triangle from three parts. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_triangle_solver_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    known: String,
    right_triangle: Option<bool>,
    angle_unit: Option<String>,
    decimals: Option<f64>,
}

#[derive(Serialize)]
struct Sides {
    a: f64,
    b: f64,
    c: f64,
}

#[derive(Serialize)]
#[allow(non_snake_case)]
struct Angles {
    A: f64,
    B: f64,
    C: f64,
}

#[derive(Serialize)]
struct Solution {
    sides: Sides,
    angles_deg: Angles,
    angles_rad: Angles,
    area: f64,
    perimeter: f64,
    /// Height on side a, b and c.
    heights: Sides,
    medians: Sides,
    inradius: f64,
    circumradius: f64,
    #[serde(rename = "type")]
    kind: String,
    steps: Vec<String>,
}

#[derive(Serialize)]
struct Resp {
    result: String,
    given: String,
    case: String,
    solutions: usize,
    triangles: Vec<Solution>,
    #[serde(skip_serializing_if = "str::is_empty")]
    length_unit: &'static str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(args: Args) -> Result<Resp, SkillError> {
    let outcome = core::calculate(&core::Input {
        known: &args.known,
        right_triangle: args.right_triangle.unwrap_or(false),
        angle_unit: args.angle_unit.as_deref().unwrap_or("degrees"),
        decimals: args.decimals.unwrap_or(4.0),
    })
    .map_err(SkillError::InvalidArgs)?;
    let sides = |[a, b, c]: [f64; 3]| Sides { a: outcome.round(a), b: outcome.round(b), c: outcome.round(c) };
    let triangles = outcome
        .triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.angles;
            Solution {
                sides: sides(t.sides),
                angles_deg: Angles { A: outcome.round_degrees(a), B: outcome.round_degrees(b), C: outcome.round_degrees(c) },
                angles_rad: Angles { A: outcome.round(a.to_radians()), B: outcome.round(b.to_radians()), C: outcome.round(c.to_radians()) },
                area: outcome.round(t.area),
                perimeter: outcome.round(t.perimeter()),
                heights: sides(t.heights()),
                medians: sides(t.medians()),
                inradius: outcome.round(t.inradius()),
                circumradius: outcome.round(t.circumradius()),
                kind: outcome.kind(t),
                steps: outcome.steps(t),
            }
        })
        .collect();
    Ok(Resp {
        result: outcome.result(),
        case: outcome.case_text(),
        solutions: outcome.triangles.len(),
        triangles,
        length_unit: outcome.unit(),
        given: outcome.given,
        notes: outcome.notes,
    })
}

const KNOWN: &str = "Three known parts with their names, at least one of them a side: \"a=5, b=7, C=60°\". Small a, b, c are the sides; capital A, B, C are the angles opposite them, so C is between a and b. Also read as names: alpha, beta, gamma, and AB, BC, CA for the side between two corners (BC is a). An angle can be 60, \"60°\", \"60 deg\", \"60°30'\", \"1.05 rad\" or \"pi/3\" (pi is always radians), from 0.0001° to 179.9999°, and at least 0.0001° must be left for the third angle. A side can be 7.25, \"2/3\", \"sqrt(3)/2\" or \"5 cm\" (nm, µm, mm, cm, dm, m, km, in, ft, yd, mi; the same unit for all sides), from 1e-9 to 1e12. Three numbers without names, \"13, 14, 15\", are read as the sides, with a note. \"1,500\" as a side is read as 1500, with a note. Give exactly three parts; more is an error, except three angles that add up to 180° with one side. Three angles alone are an error, because they do not fix the size. One triangle, at most 500 characters.";
const RIGHT: &str = "true for a right triangle: C is then 90°, c is the hypotenuse, a and b are the legs, and known needs only two other parts, at least one of them a side, such as \"a=3, c=5\" or \"A=30°, c=10\". Two numbers without names are read as the two legs. If known already has A=90° or B=90°, the right angle stays there. The words \"right triangle\" in known do the same.";
const ANGLE_UNIT: &str = "Unit of angles that are written without one, and of the angles in result and steps. An angle with ° or rad, or with pi, keeps its own unit. triangles has the angles in both units.";
const DECIMALS: &str = "Decimals in the results, from 0 to 10. Zeros at the end are left out. Values below 1 have decimals + 1 significant digits instead, and no value has more than 12 significant digits.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("known").required().describe(KNOWN))
        .param(Param::boolean("right_triangle").default(false).describe(RIGHT))
        .param(Param::enumv("angle_unit", core::ANGLE_UNITS).default("degrees").describe(ANGLE_UNIT))
        .param(Param::integer("decimals").min(0.0).max(f64::from(core::MAX_DECIMALS)).default(4).describe(DECIMALS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct TriangleSolver;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/triangle-solver",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Solve a triangle from three sides or angles, or a right triangle from two: sides, angles, area, heights and steps",
    skill(
        description = "Solve a plane triangle from any three known parts with at least one side (SSS, SAS, ASA, AAS, SSA), or a right triangle from two. Returns all sides and angles (degrees and radians), area, perimeter, heights, medians, radii of the inscribed and circumscribed circle, type and the steps of the calculation. With two sides and an angle opposite one of them (SSA) there can be two different triangles: then solutions is 2 and triangles has both; tell the user both. Side a is opposite angle A. given shows how the input was read, and notes says which reading was used when the input had two meanings. If no triangle fits, the error says which numbers are in conflict. Not for spherical triangles or triangles from coordinates, and area, perimeter or heights cannot be given as known parts.",
        parameters = schema_json()
    ),
)]
impl TriangleSolver {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "triangle-solver", run) {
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
                "known": { "type": "string", "description": KNOWN },
                "right_triangle": { "type": "boolean", "default": false, "description": RIGHT },
                "angle_unit": { "type": "string", "enum": ["degrees", "radians"], "default": "degrees", "description": ANGLE_UNIT },
                "decimals": { "type": "integer", "minimum": 0, "maximum": 10, "default": 4, "description": DECIMALS }
            },
            "required": ["known"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "triangle-solver", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MIN_ANGLE, core::LENGTHS, core::MAX_DECIMALS), (500, 0.0001, (1e-9, 1e12), 10));
        for angle in ["60", "60°", "60 deg", "60°30'", "1.05 rad", "pi/3", "0.0001", "179.9999"] {
            assert!(call(json!({ "known": format!("a=5, b=7, C={angle}") })).is_ok(), "{angle}");
        }
        for side in ["7.25", "2/3", "sqrt(3)/2", "1e-9", "1e12"] {
            assert!(call(json!({ "known": format!("a={side}, B=40, C=60") })).is_ok(), "{side}");
        }
        for unit in "nm µm mm cm dm m km in ft yd mi".split(' ') {
            assert_eq!(call(json!({ "known": format!("a=5 {unit}, B=40, C=60") })).unwrap()["length_unit"], unit);
        }
        for known in ["a=3, c=5", "A=30°, c=10", "3 4", "B=90, a=3, b=5"] {
            assert!(call(json!({ "known": known, "right_triangle": true })).is_ok(), "{known}");
        }
        assert!(call(json!({ "known": "right triangle a=3, c=5" })).is_ok());
    }

    /// 13-14-15: area 84, inradius 4, circumradius 65/8 (Heronian triangle, Wikipedia), so
    /// the heights are 168 ÷ 13, 12 and 11.2; median on b: ½√(2·169 + 2·225 − 196) = 12.1655.
    #[test]
    fn response() {
        let r = call(json!({ "known": "a=13 cm, b=14 cm, c=15 cm", "decimals": 2 })).unwrap();
        assert_eq!((&r["solutions"], &r["case"], &r["length_unit"], &r["given"]), (&json!(1), &json!("SSS, three sides"), &json!("cm"), &json!("a = 13 cm, b = 14 cm, c = 15 cm")));
        assert!(r.get("notes").is_none());
        let t = &r["triangles"][0];
        assert_eq!(t["sides"], json!({ "a": 13.0, "b": 14.0, "c": 15.0 }));
        assert_eq!(t["angles_deg"], json!({ "A": 53.13, "B": 59.49, "C": 67.38 }));
        assert_eq!(t["heights"], json!({ "a": 12.92, "b": 12.0, "c": 11.2 }));
        assert_eq!((&t["area"], &t["perimeter"], &t["inradius"], &t["circumradius"]), (&json!(84.0), &json!(42.0), &json!(4.0), &json!(8.13)));
        assert_eq!((&t["medians"]["b"], &t["type"]), (&json!(12.17), &json!("scalene, acute")));
        assert_eq!(r["result"], "a = 13 cm, b = 14 cm, c = 15 cm; A = 53.13°, B = 59.49°, C = 67.38°; area 84 cm²; perimeter 42 cm");
    }

    #[test]
    fn two_solutions_and_errors() {
        let r = call(json!({ "known": "A=30, a=6, b=10", "angle_unit": null, "decimals": null, "right_triangle": null })).unwrap();
        assert_eq!((&r["solutions"], &r["triangles"][0]["sides"]["c"], &r["triangles"][1]["sides"]["c"]), (&json!(2), &json!(11.9769), &json!(5.3436)));
        assert_eq!((&r["triangles"][0]["angles_deg"]["B"], &r["triangles"][1]["angles_deg"]["B"]), (&json!(56.4427), &json!(123.5573)));
        for (body, message) in [
            (json!({}), "missing field `known`"),
            (json!({ "known": "" }), "Enter three parts"),
            (json!({ "known": "3,4,5", "decimals": 11 }), "from 0 to 10"),
            (json!({ "known": "3,4,5", "angle_unit": "gon" }), "must be degrees or radians"),
            (json!({ "known": "3,4,5", "side": 5 }), "unknown field `side`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
