//! gizza-ai/a1c-glucose: A1C (HbA1c) in % and mmol/mol, and estimated average glucose. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_a1c_glucose_core as core;
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    value: String,
}

/// A plain number gets the message that asks for its unit.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        _ => Err(serde::de::Error::custom("value must be text, such as \"7%\"")),
    }
}

fn run(a: Args) -> Result<core::Conversion, SkillError> {
    core::convert(&a.value).map_err(SkillError::InvalidArgs)
}

const VALUE: &str = "One number with its unit. The unit is required and decides what is converted: \"7%\" (A1C, NGSP/DCCT percent, 3 to 20), \"53 mmol/mol\" (A1C, IFCC, 10 to 195), \"154 mg/dL\" (average glucose, 40 to 525), \"8.6 mmol/L\" (average glucose, 2.2 to 29) or \"1.54 g/L\" (average glucose, 0.4 to 5.25). mmol/mol and mmol/L are different things. Glucose must be an average over about 3 months, not a fasting value or a single reading. A number without a unit is an error, because 7 can be 7% or 7 mmol/L and 48 can be 48 mmol/mol or 48 mg/dL: ask the user, do not guess. \"7,5%\" is read as 7.5, with a note; a comma before exactly three digits, as in \"1,540\", is an error. No ranges, no < or >, no second value in brackets. Percentages on the older IFCC, Japanese JDS or Swedish Mono-S scales cannot be converted. At most 100 characters.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None).param(Param::string("value").required().describe(VALUE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct A1cGlucose;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/a1c-glucose",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert between A1C (HbA1c) in % or mmol/mol and estimated average glucose in mg/dL and mmol/L",
    skill(
        description = "Convert A1C (HbA1c) to estimated average glucose (eAG), average glucose to an estimated A1C, or A1C between % (NGSP) and mmol/mol (IFCC). Pass value with its unit, such as \"7%\", \"53 mmol/mol\", \"154 mg/dL\" or \"8.6 mmol/L\". Returns summary (quote this), a1c_percent, a1c_mmol_per_mol, average_glucose_mg_per_dl, average_glucose_mmol_per_l (rounded to 3 decimals, more than the estimate justifies), estimated (which of the two was estimated), caveat and notes; pass the caveat and notes on to the user. For an A1C of 5 to 12% also range_95_percent: the study's 95% prediction limits of the average, read off its table with straight lines between whole percentages. Equations: ADAG study (Nathan et al., Diabetes Care 2008), eAG mg/dL = 28.7 x A1C - 46.7 and eAG mmol/L = 1.5944 x A1C - 2.594; NGSP master equation for mmol/mol; 1 mmol/L of glucose = 18.016 mg/dL. The study's table covers 5 to 12% A1C, and 98.5% of its samples were from 4 to 10%; outside that a note says that the result is less reliable. A fasting value or a single reading cannot be converted. The A1C can be misleading with anemia, blood loss or transfusion, hemoglobin variants, kidney or liver disease, and in pregnancy; the study excluded these people and children (it had adults from 18 to 70). Sensors (CGM) report GMI, which uses another equation and can differ. Does not judge whether a value is normal and does not diagnose: that needs a doctor.",
        parameters = schema_json()
    ),
)]
impl A1cGlucose {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "a1c-glucose", run) {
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
            "properties": { "value": { "type": "string", "description": VALUE } },
            "required": ["value"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "a1c-glucose", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Nathan et al. 2008, table 2: 7% is 154 (123 to 185) mg/dL and 8.6 (6.8 to 10.3) mmol/L.
    #[test]
    fn response() {
        let r = call(json!({ "value": "7%" })).unwrap();
        assert_eq!(r["summary"], "An A1C of 7% (53 mmol/mol) means an estimated average glucose of 154 mg/dL (8.6 mmol/L).");
        assert_eq!((&r["a1c_percent"], &r["a1c_mmol_per_mol"]), (&json!(7.0), &json!(53.01)));
        assert_eq!((&r["average_glucose_mg_per_dl"], &r["average_glucose_mmol_per_l"]), (&json!(154.2), &json!(8.567)));
        assert_eq!(r["range_95_percent"], json!({ "mg_per_dl": [123.0, 185.0], "mmol_per_l": [6.8, 10.3] }));
        assert_eq!((&r["estimated"], &r["notes"], &r["input"]), (&json!("average glucose"), &json!([]), &json!("7%")));
        assert!(r["caveat"].as_str().unwrap().contains("not a diagnosis"));
        let r = call(json!({ "value": "154 mg/dL" })).unwrap();
        assert_eq!((&r["estimated"], r.get("range_95_percent")), (&json!("A1C"), None));
        assert!(r["caveat"].as_str().unwrap().contains("fasting value"));
    }

    #[test]
    fn descriptions_are_true() {
        let limits: Vec<_> = core::Unit::ALL.iter().map(|u| u.limits()).collect();
        assert_eq!(limits, [(3.0, 20.0), (10.0, 195.0), (40.0, 525.0), (2.2, 29.0), (0.4, 5.25)]);
        assert_eq!(core::MAX_CHARS, 100);
        for value in ["7%", "53 mmol/mol", "154 mg/dL", "8.6 mmol/L", "1.54 g/L"] {
            assert!(call(json!({ "value": value })).unwrap()["summary"].as_str().unwrap().contains("7.0%") || value == "7%");
        }
        for (body, message) in [
            (json!({ "value": 7 }), "7% (A1C) or 7 mmol/L (average glucose)"),
            (json!({ "value": "48" }), "48 mmol/mol (A1C) or 48 mg/dL (average glucose)"),
            (json!({ "value": "1,540 mg/dL" }), "is not clear"),
            (json!({ "value": "" }), "Enter a value with its unit"),
            (json!({}), "missing field `value`"),
            (json!({ "value": ["7%"] }), "value must be text"),
            (json!({ "value": "7%", "unit": "%" }), "unknown field `unit`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
