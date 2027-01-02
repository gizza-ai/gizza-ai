//! gizza-ai/parallel-resistor-calc: resistors, capacitors or inductors in parallel or in series.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_parallel_resistor_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    values: String,
    #[serde(default = "resistor")]
    component: String,
    #[serde(default = "parallel")]
    connection: String,
    #[serde(default, deserialize_with = "text")]
    target: String,
}

fn resistor() -> String {
    "resistor".into()
}

fn parallel() -> String {
    "parallel".into()
}

/// Agents often send 100 instead of "100", or a list instead of text.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    fn one(v: &Value) -> Option<String> {
        match v {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        }
    }
    let v = Value::deserialize(d)?;
    let text = match &v {
        Value::Null => Some(String::new()),
        Value::Array(items) => items.iter().map(one).collect::<Option<Vec<_>>>().map(|l| l.join("\n")),
        v => one(v),
    };
    text.ok_or_else(|| serde::de::Error::custom("values and target must be text, such as \"100, 4.7k\""))
}

#[derive(Serialize)]
struct Resp {
    result: String,
    total: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    needed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    total_before: Option<f64>,
    unit: &'static str,
    share_of: &'static str,
    parts: Vec<Row>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

#[derive(Serialize)]
struct Row {
    value: f64,
    share_percent: Option<f64>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::calculate(&a.values, &a.component, &a.connection, &a.target).map_err(|e| SkillError::InvalidArgs(e.message()))?;
    Ok(Resp {
        result: r.headline(),
        total: core::number(&r.total),
        needed: r.added.as_ref().map(|x| core::number(&x.value)),
        total_before: r.added.as_ref().map(|x| core::number(&x.before)),
        unit: r.component.unit(),
        share_of: r.connection.shared(),
        parts: r.parts.iter().map(|p| Row { value: core::number(&p.value), share_percent: p.share.as_ref().map(|s| core::number(&(s * core::ten(2)))) }).collect(),
        notes: r.notes,
    })
}

const VALUES: &str = "The values, such as \"4.7k, 10k, 22k\": 2 to 50, or 1 to 49 together with a target. Separate them with a comma and a space, a semicolon or a new line; || (also // or ∥) is possible for parallel only and + for series only. A space alone is an error: \"1 100\". Resistors: 470, 470R, 470 Ω, 470 ohm, 4.7k, 4.7 kΩ, 4k7, 4R7, 2M2, 1 MΩ, 1G, 10 mΩ, 100 µΩ; without a unit it is Ω; k and K are kilo, M is mega, small m is milli. Capacitors: 100n, 4.7 µF, 4.7uF, 4u7, 220 pF, 10 mF, 1 F. Inductors: 10 mH, 4.7 µH, 4u7, 100n, 1 H. Capacitors and inductors always need a unit, because 104 is a code there. Use a point for decimals and no thousands separators: 1,500 and 4,7k are errors, and \"100,220\" without a space is read as two values, with a note. Also errors: 1e3, 4E7 and 100E (E is an exponent or ohm), R47 (write 0.47), names such as R1, tolerances, 3 x 100, and \"10, 22, 47 kΩ\" with a unit at the last value only. Range: resistors 0 or 1 µΩ to 1000 GΩ, capacitors 0.001 pF to 100000 F, inductors 0 or 1 pH to 1000000 H; at most 12 digits and 30 characters per value, 2000 characters in total.";
const COMPONENT: &str = "What the values are: resistor (default), capacitor or inductor. Capacitors have the opposite rules: in parallel they add up. All values must be of this kind.";
const CONNECTION: &str = "How all values are connected: parallel (default) or series. For a mixed circuit, calculate one group first and enter its total as a value.";
const TARGET: &str = "The total that you want, such as \"75\" or \"6.875 µF\". Then the tool calculates the one part to add, in the same connection, to the values (to their total if there are several). One value in the same forms as in values, above 0. \"none\" (default) gives only the total. In parallel, a resistor or inductor can only make the total lower, and a capacitor only higher; in series it is the other way round. Another target is an error.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("values").required().describe(VALUES))
        .param(Param::enumv("component", core::Component::NAMES).default("resistor").describe(COMPONENT))
        .param(Param::enumv("connection", core::Connection::NAMES).default("parallel").describe(CONNECTION))
        .param(Param::string("target").default("none").describe(TARGET))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct ParallelResistorCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/parallel-resistor-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate resistors, capacitors or inductors in parallel or in series, or the part to add to reach a target value",
    skill(
        description = "Calculates the total of 2 to 50 resistors, capacitors or inductors in parallel or in series, and how they share the current (parallel) or the voltage (series). With a target it calculates the part to add instead, such as 300 Ω in parallel with 100 Ω for 75 Ω. Returns result (the answer in words, rounded to 6 digits), total and needed (the part to add, only with a target) as numbers with 12 digits in the base unit that is in unit: Ω, F or H, so 6.875 µF is 0.000006875; total_before (the total without the added part), share_of (current or voltage), and parts with value and share_percent in the order of the input, the added part last. share_percent is null if several values of 0 are parallel or all are 0 in series. A resistor or inductor of 0 in parallel is a short circuit: the total is 0. Read the notes: they say how unclear values were read, such as a small m as milli. The calculation is for ideal parts: no tolerances, no magnetic coupling between inductors, no leakage in capacitors. Not included: mixed circuits, impedance at a frequency, power, and the nearest standard value. To decode the marking on a part use capacitor-code-decoder or resistor-color-code.",
        parameters = schema_json()
    ),
)]
impl ParallelResistorCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "parallel-resistor-calc", run) {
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
                "values": { "type": "string", "description": VALUES },
                "component": { "type": "string", "enum": ["resistor", "capacitor", "inductor"], "default": "resistor", "description": COMPONENT },
                "connection": { "type": "string", "enum": ["parallel", "series"], "default": "parallel", "description": CONNECTION },
                "target": { "type": "string", "default": "none", "description": TARGET }
            },
            "required": ["values"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "parallel-resistor-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits and the examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_PARTS, core::MAX_CHARS, core::MAX_VALUE_CHARS), (50, 2000, 30));
        for (from, component) in [("Resistors: ", "resistor"), ("Capacitors: ", "capacitor"), ("Inductors: ", "inductor")] {
            let text = VALUES.split(from).nth(1).unwrap();
            let end = text.find("; ").into_iter().chain(text.find(". ")).min().unwrap();
            let list = &text[..end];
            let r = call(json!({ "values": list, "component": component })).unwrap();
            assert_eq!(r["parts"].as_array().unwrap().len(), list.split(", ").count(), "{list}");
        }
        for bad in ["1 100", "1,500", "4,7k", "1e3", "4E7", "100E", "R47", "R1", "3 x 100", "10, 22, 47 kΩ"] {
            assert!(VALUES.contains(bad));
            assert!(call(json!({ "values": format!("5 Ω\n{bad}") })).is_err() && call(json!({ "values": bad })).is_err(), "{bad}");
        }
    }

    #[test]
    fn response_and_other_json_types() {
        // From the task: 100 ∥ 220 = 68.75 Ω
        assert_eq!(
            call(json!({ "values": [100, "220"] })).unwrap(),
            json!({
                "result": "Total resistance: 68.75 Ω (2 resistors in parallel)",
                "total": 68.75, "unit": "Ω", "share_of": "current",
                "parts": [{ "value": 100.0, "share_percent": 68.75 }, { "value": 220.0, "share_percent": 31.25 }]
            })
        );
        // From the task: 100 Ω needs 300 Ω for 75 Ω
        assert_eq!(
            call(json!({ "values": 100, "target": 75 })).unwrap(),
            json!({
                "result": "Resistor to add in parallel: 300 Ω. With 100 Ω the total is 75 Ω.",
                "total": 75.0, "needed": 300.0, "total_before": 100.0, "unit": "Ω", "share_of": "current",
                "parts": [{ "value": 100.0, "share_percent": 75.0 }, { "value": 300.0, "share_percent": 25.0 }],
                "notes": ["The target has no unit and was read as 75 Ω."]
            })
        );
        let r = call(json!({ "values": "10uF, 22uF", "component": "capacitor", "connection": "series", "target": null })).unwrap();
        assert_eq!((r["total"].as_f64(), r["unit"].as_str()), (Some(6.875e-6), Some("F")));
        assert_eq!(call(json!({ "values": "0, 0" })).unwrap()["parts"][0]["share_percent"], Value::Null);
        for (body, message) in [
            (json!({}), "Enter the values"),
            (json!({ "values": "100" }), "only one value"),
            (json!({ "values": [[1], 2] }), "must be text"),
            (json!({ "values": "1, 2", "voltage": 5 }), "unknown field `voltage`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
