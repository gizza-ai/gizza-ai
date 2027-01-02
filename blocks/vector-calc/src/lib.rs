//! gizza-ai/vector-calc: vector operations with exact results.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_vector_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Map, Value};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default = "all")]
    operation: String,
    #[serde(default, deserialize_with = "text")]
    a: String,
    #[serde(default, deserialize_with = "text")]
    b: String,
    #[serde(default, deserialize_with = "text")]
    c: String,
    #[serde(default, deserialize_with = "text")]
    scalar: String,
}

fn all() -> String {
    "all".into()
}

/// Agents also send [1, 2, 3] and 2.5 as JSON; both are clear.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let wrong = || serde::de::Error::custom("a, b and c must be text such as \"1, 2, 3\" or a list of numbers, and scalar must be one number");
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        Value::Array(list) => {
            let parts: Option<Vec<String>> = list.iter().map(|v| v.as_number().map(ToString::to_string)).collect();
            Ok(format!("[{}]", parts.ok_or_else(wrong)?.join("; ")))
        }
        _ => Err(wrong()),
    }
}

#[derive(Serialize)]
struct Resp {
    operation: String,
    inputs: Map<String, Value>,
    results: Vec<Item>,
    notes: Vec<String>,
}

#[derive(Serialize)]
struct Item {
    name: String,
    text: String,
    value: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    exact: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    steps: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::run(&a.operation, &a.a, &a.b, &a.c, &a.scalar).map_err(SkillError::InvalidArgs)?;
    let brief = r.operation == "all";
    let results = r.items.into_iter().map(|i| Item {
        name: i.name,
        text: i.text,
        value: match i.value {
            core::Value::None => Value::Null,
            core::Value::Number(n) => json!(n),
            core::Value::List(l) => json!(l),
        },
        exact: i.exact,
        steps: if brief { Vec::new() } else { i.steps },
    });
    Ok(Resp {
        results: results.collect(),
        operation: r.operation,
        inputs: r.inputs.into_iter().map(|(n, t)| (n, json!(t))).collect(),
        notes: r.notes,
    })
}

const OPERATION: &str = "What to calculate. all: everything that the given inputs allow, without steps. add: a + b. subtract: a - b. scale: scalar × a. dot: a · b. cross: a × b in this order, for 3 numbers; for 2 numbers only the z-component. magnitude: the length of each given vector. unit: the unit vector of each given vector. angle: between a and b, in degrees and radians. projection: of a on b (vector, scalar, and the part perpendicular to b). distance: |a - b|. triple: the scalar triple product a · (b × c). Angle, unit vector and projection on b are an error for the zero vector.";
const A: &str = "Vector a, 2 to 10 real numbers. Accepted forms: \"1, 2, 3\" (or \"1,2,3\"), \"1 2 3\", \"1,5; 2,5\" and \"2i - 3j + k\", with or without one pair of brackets ( ), [ ], < > or { }. Each number is whole, a decimal, a fraction such as 1/3, or 1.6e-19; at most 30 digits, size 0 or from 1e-50 to 1e50. No roots, π, names or complex numbers. Decimal commas need semicolons between the numbers: \"1,5; 2,5\" is (1.5, 2.5), \"1,5\" is (1, 5), and \"1,5, 2,5\" is an error. Write large numbers without separators (1000). At most 1000 characters.";
const B: &str = "Vector b, in the same forms as a. Needed for add, subtract, dot, cross, angle, projection, distance and triple. It must have as many numbers as a. Exceptions: for cross and triple, a vector of 2 numbers next to one of 3 gets a 0 as its third number, with a note; and a vector written with only i and j gets 0k.";
const C: &str = "Vector c, in the same forms as a. Only for triple (3 numbers), and optional for all, magnitude and unit.";
const SCALAR: &str = "The number to multiply a by, for scale (and optional for all), such as \"3\", \"-2.5\", \"2,5\" or \"1/2\".";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("a").required().describe(A))
        .param(Param::string("b").default("").describe(B))
        .param(Param::enumv("operation", core::OPERATIONS).default("all").describe(OPERATION))
        .param(Param::string("c").default("").describe(C))
        .param(Param::string("scalar").default("").describe(SCALAR))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/vector-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate dot and cross product, magnitude, angle, unit vector, projection and more, with exact results.",
    skill(
        description = "Calculate with vectors of 2 to 10 real numbers: add, subtract, scale, dot product, cross product (3D, or the z-component in 2D), magnitude, unit vector, angle between two vectors, scalar and vector projection of a on b, distance, and scalar triple product. Results are exact (fractions and square roots such as √14) with decimals rounded to 10 digits after a ≈ sign; long exact forms are left out. Single operations show their steps. Example: a=\"1, 2, 3\", b=\"4, 5, 6\", operation=\"cross\" gives a × b = (-3, 6, -3). Without an operation it calculates everything that the inputs allow. Each entry of results has a name, text to show, value (a number or a list, null if not defined) and exact. inputs shows the vectors as they were read; show the notes, they say what was assumed. For matrices use matrix-multiply; for ranking many vectors by similarity use vector-similarity. No complex vectors and no vector calculus.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "vector-calc", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(body: Value) -> Result<Value, String> {
        let args: Args = serde_json::from_value(body).map_err(|e| e.to_string())?;
        run(args).map(|r| serde_json::to_value(r).unwrap()).map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn schema() {
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(schema["additionalProperties"], json!(false));
        assert_eq!(schema["required"], json!(["a"]));
        assert_eq!(schema["properties"]["operation"]["default"], json!("all"));
        assert_eq!(schema["properties"]["operation"]["enum"].as_array().unwrap().len(), 12);
        for name in ["b", "c", "scalar"] {
            assert_eq!(schema["properties"][name]["default"], json!(""));
        }
    }

    #[test]
    fn response() {
        let r = call(json!({ "a": "1, 2, 3", "b": "4, 5, 6", "operation": "cross" })).unwrap();
        assert_eq!(r["inputs"], json!({ "a": "(1, 2, 3)", "b": "(4, 5, 6)" }));
        assert_eq!(r["results"][0]["value"], json!([-3.0, 6.0, -3.0]));
        assert_eq!(r["results"][0]["text"], json!("a × b = (-3, 6, -3)"));
        assert_eq!(r["results"][1]["exact"], json!("3√6"));
        let r = call(json!({ "a": "0, 0" })).unwrap();
        assert_eq!(r["results"][1]["value"], Value::Null);
    }

    #[test]
    fn json_numbers_and_lists() {
        let r = call(json!({ "a": [1, 2.5, -3], "scalar": 2, "operation": "scale", "b": null })).unwrap();
        assert_eq!(r["results"][0]["value"], json!([2.0, 5.0, -6.0]));
        // 1.125 in a list cannot be 1125, but the note does no harm; the value must be right.
        let r = call(json!({ "a": [1.125, 2], "operation": "magnitude" })).unwrap();
        assert_eq!(r["inputs"]["a"], json!("(1.125, 2)"));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({ "a": "" }), "a: Enter a vector"),
            (json!({}), "a: Enter a vector"),
            (json!({ "a": ["1", "2"] }), "a list of numbers"),
            (json!({ "a": [[1, 2], [3, 4]] }), "a list of numbers"),
            (json!({ "a": "1, 2", "operation": "curl" }), "is not known"),
            (json!({ "a": "1, 2", "k": 2 }), "unknown field `k`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
