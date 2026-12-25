//! gizza-ai/cvss-calculator: CVSS v3.1 scores from a vector string. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_cvss_calculator_core as core;
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    vector: String,
}

fn run(a: Args) -> Result<core::Scores, SkillError> {
    core::calculate(&a.vector).map_err(SkillError::InvalidArgs)
}

const VECTOR: &str = "One CVSS v3.1 vector string, such as \"CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H/E:P/RL:O/RC:C\", without a score or other text around it. All 8 base metrics are required: AV:N|A|L|P (Attack Vector: Network, Adjacent, Local, Physical), AC:L|H (Attack Complexity), PR:N|L|H (Privileges Required), UI:N|R (User Interaction: None, Required), S:U|C (Scope: Unchanged, Changed), C, I and A:H|L|N (Confidentiality, Integrity, Availability). Optional temporal metrics: E:X|U|P|F|H (Exploit Code Maturity), RL:X|O|T|W|U (Remediation Level), RC:X|U|R|C (Report Confidence). Optional environmental metrics: CR, IR, AR:X|L|M|H and MAV, MAC, MPR, MUI, MS, MC, MI, MA with the base values or X. X means Not Defined, the same as leaving the metric out. Any order; each metric only once, also with the same value. Without the label CVSS:3.1/ it is read as v3.1, small letters are read as capitals, both with a note. A CVSS:3.0 vector is accepted, because its base and temporal scores are the same, but not with environmental metrics. v2 and v4.0 vectors are refused. At most 300 characters.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None).param(Param::string("vector").required().describe(VECTOR))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct CvssCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/cvss-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate CVSS v3.1 base, temporal and environmental scores and severity from a vector string",
    skill(
        description = "Calculate the CVSS v3.1 base score and temporal score (0.0 to 10.0) with their severity ratings from a vector string, and the environmental score if the vector has environmental metrics. Returns summary, vector (in the standard order, without Not Defined metrics), base, temporal and, only if set, environmental (each with score and severity: None 0.0, Low 0.1 to 3.9, Medium 4.0 to 6.9, High 7.0 to 8.9, Critical 9.0 to 10.0), impact_subscore and exploitability_subscore of the base score (1 decimal, a negative impact is shown as 0), temporal_metrics_set (false: the temporal score is the base score), metrics (each value in words and its weight) and notes: read them, they say how unclear input was read. Follows the formulas of the FIRST specification, with its integer Roundup. Does not calculate v2 or v4.0 scores, does not look up a CVE, and scores one vector per call. The score measures severity, not the risk for a certain organisation.",
        parameters = schema_json()
    ),
)]
impl CvssCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "cvss-calculator", run) {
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
            "properties": { "vector": { "type": "string", "description": VECTOR } },
            "required": ["vector"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "cvss-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The vector in the description. Scores from FIRST's cvsscalc31.js: 9.8 and 8.8.
    #[test]
    fn response() {
        let vector = VECTOR.split('"').nth(1).unwrap();
        let r = call(json!({ "vector": vector })).unwrap();
        assert_eq!(r["base"], json!({ "score": 9.8, "severity": "Critical" }));
        assert_eq!(r["temporal"], json!({ "score": 8.8, "severity": "High" }));
        assert_eq!((&r["impact_subscore"], &r["exploitability_subscore"]), (&json!(5.9), &json!(3.9)));
        assert_eq!((&r["vector"], &r["temporal_metrics_set"]), (&json!(vector), &json!(true)));
        assert_eq!(r["metrics"][0], json!({ "metric": "AV", "name": "Attack Vector", "value": "N", "meaning": "Network", "weight": 0.85 }));
        assert_eq!(r["metrics"][4], json!({ "metric": "S", "name": "Scope", "value": "U", "meaning": "Unchanged" }));
        assert!(r.get("environmental").is_none());
        // 7.6: FIRST's code.
        let r = call(json!({ "vector": format!("{vector}/MAV:L") })).unwrap();
        assert_eq!(r["environmental"], json!({ "score": 7.6, "severity": "High" }));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "vector is missing"),
            (json!({ "vector": ["CVSS:3.1/AV:N"] }), "expected a string"),
            (json!({ "vector": "CVSS:3.1/AV:N", "version": "4.0" }), "unknown field `version`"),
            (json!({ "vector": "CVSS:3.1/AV:N/AC:L" }), "missing: PR (Privileges Required), UI (User Interaction)"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
