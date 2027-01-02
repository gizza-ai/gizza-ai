//! gizza-ai/ab-test-significance: was the difference between the control and the variants of
//! an A/B test real? Thin wrapper: the chat schema is single-sourced from descriptor(); the
//! logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_ab_test_significance_core as core;
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    groups: String,
    #[serde(deserialize_with = "text")]
    control: String,
    #[serde(deserialize_with = "text")]
    confidence: String,
    #[serde(deserialize_with = "text")]
    sides: String,
    #[serde(deserialize_with = "text")]
    correction: String,
    #[serde(deserialize_with = "text")]
    planned_split: String,
}

/// Agents often send 95 instead of "95%".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text, such as groups: \"control 10000 200; B 10000 250\"")),
    }
}

fn run(a: Args) -> Result<core::Analysis, SkillError> {
    core::calculate(&core::Input {
        groups: &a.groups,
        control: &a.control,
        confidence: &a.confidence,
        sides: &a.sides,
        correction: &a.correction,
        planned_split: &a.planned_split,
    })
    .map_err(SkillError::InvalidArgs)
}

const GROUPS: &str = "The control and 1 to 10 variants, one per line or separated by semicolons: a name, the visitors and the conversions, in that order, such as \"control 10000 200; B 10000 250\". Also works: \"control 200/10000\", \"control 200 of 10000\", or a table (commas, tabs, semicolons or |) whose first line has headings, such as group,conversions,visitors, for any order of columns. Count each visitor once, so conversions cannot be more than visitors. Whole numbers up to 10^12, best without separators: 10,000 is read as 10000, with a note, but where a comma or space could also separate two numbers the line is an error. A rate with a percent sign instead of the conversions (\"B 10000 2.5%\") is turned into the nearest whole count, with a note; it is an error if no whole count rounds to it. At most 5000 characters, and 60 per name. Without names the groups are called A, B, C.";
const CONTROL: &str = "The name of the group that the others are compared with. Without it: the group called control, control group, original or baseline, or else the first one.";
const CONFIDENCE: &str = "Confidence level in percent, from 50 to 99.9999. Default 95. 0.95 is also read as 95%. This is not the significance level: for alpha 0.05 enter 95.";
const SIDES: &str = "two-sided (default): is the rate of the variant different, higher or lower? variant-better: one-sided, is it higher? It cannot find a drop, and gives only the lower end of the intervals. Choose it only if you decided so before you saw the result.";
const CORRECTION: &str = "Only for two or more variants: how p-values are corrected, because every extra comparison is another chance of a false positive. holm (default): Holm's correction; the verdicts use adjusted_p_value. none: the verdicts use the uncorrected p-values. The intervals are never corrected.";
const PLANNED_SPLIT: &str = "How the traffic was meant to be divided, one share per group in the order of the groups, such as \"50/50\", \"90:10\" or \"50% 25% 25%\". Shares from 0.0001 to 10^12, at most 200 characters. Default: equal shares. Used to check for a sample ratio mismatch (chi-square test, mismatch if p is below 0.01), which usually means that something is wrong with the test.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("groups").required().describe(GROUPS))
        .param(Param::string("control").describe(CONTROL))
        .param(Param::string("confidence").describe(CONFIDENCE))
        .param(Param::enumv("sides", core::SIDES).default("two-sided").describe(SIDES))
        .param(Param::enumv("correction", core::CORRECTIONS).default("holm").describe(CORRECTION))
        .param(Param::string("planned_split").describe(PLANNED_SPLIT))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct AbTestSignificance;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/ab-test-significance",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Test whether the difference between the variants of an A/B test is real",
    skill(
        description = "Test whether the conversion rates of an A/B test (one control, 1 to 10 variants) really differ. Example: {\"groups\": \"control 10000 200; B 10000 250\"}. Returns summary; control; per variant rate_percent, verdict, significant, difference_points (variant minus control, in percentage points), relative_lift_percent (in percent of the control's rate; null if the control has no conversions), both with low and high ends of the confidence interval (the high end is null for a one-sided test), z (null for Fisher's test), p_value (uncorrected; 0 means below 1e-300), adjusted_p_value (several variants, Holm's correction), test and interval_method; traffic_split (sample ratio mismatch check); and notes: read them, they say how unclear input was read and when a result is not reliable. Method: two-proportion z-test with pooled standard error and without continuity correction, the same as a 2x2 chi-square test and R's prop.test with correct = FALSE; unpooled (Wald) interval of the difference; interval of the lift from the logarithm of the ratio. If a count below 5 would be expected in any cell: Fisher's exact test. Then, and for rates of 0% or 100%: Newcombe's interval. Valid for one look at a finished test, not for repeated looks at a running one. Significant does not mean that the real lift is the measured one: report the interval. No Bayesian probabilities and no sequential tests. For averages such as revenue per visitor use t-test-calculator; to plan a test use sample-size-calc.",
        parameters = schema_json()
    ),
)]
impl AbTestSignificance {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "ab-test-significance", run) {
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
                "groups": { "type": "string", "description": GROUPS },
                "control": { "type": "string", "description": CONTROL },
                "confidence": { "type": "string", "description": CONFIDENCE },
                "sides": { "type": "string", "enum": ["two-sided", "variant-better"], "default": "two-sided", "description": SIDES },
                "correction": { "type": "string", "enum": ["holm", "none"], "default": "holm", "description": CORRECTION },
                "planned_split": { "type": "string", "description": PLANNED_SPLIT }
            },
            "required": ["groups"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "ab-test-significance", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// R 4.6.0: prop.test(c(250, 200), c(10000, 10000), correct = FALSE) has p = 0.017125828872195.
    #[test]
    fn response() {
        let r = call(json!({ "groups": "control 10000 200; B 10000 250", "confidence": 95 })).unwrap();
        let v = &r["variants"][0];
        assert!((v["p_value"].as_f64().unwrap() - 0.017125828872195).abs() < 1e-12);
        assert_eq!((&v["difference_points"], &v["relative_lift_percent"], &v["significant"]), (&json!(0.5), &json!(25.0), &json!(true)));
        assert!(v.get("adjusted_p_value").is_none() && r.get("report").is_none() && r["correction"].is_null());
        assert_eq!((&r["control"]["name"], &r["traffic_split"]["mismatch"]), (&json!("control"), &json!(false)));
        let r = call(json!({ "groups": "A 10 0; B 10 1", "sides": "variant-better", "control": null })).unwrap();
        let v = &r["variants"][0];
        assert!(v["z"].is_null() && v["relative_lift_percent"].is_null() && v["difference_high_points"].is_null());
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_NAME, core::MAX_VARIANTS, core::MAX_COUNT), (5000, 60, 10, 1_000_000_000_000));
        assert_eq!((core::MIN_CONFIDENCE, core::MAX_CONFIDENCE, core::SPLIT_ALPHA, core::MIN_EXPECTED), (50.0, 99.9999, 0.01, 5.0));
        assert_eq!(core::MAX_FIELD_CHARS, 200);
        for groups in ["control 10000 200; B 10000 250", "control 200/10000; B 250/10000", "control 200 of 10000; B 250 of 10000", "group,conversions,visitors\ncontrol,200,10000\nB,250,10000", "control 10,000 200; B 10000 2.5%"] {
            assert_eq!(call(json!({ "groups": groups })).unwrap()["variants"][0]["difference_points"], json!(0.5), "{groups}");
        }
        let three = "A 1000 100; B 1000 110; C 1000 120";
        for (groups, split) in [("A 10 1; B 10 1", "50/50"), ("A 10 1; B 10 1", "90:10"), (three, "50% 25% 25%")] {
            assert!(call(json!({ "groups": groups, "planned_split": split })).is_ok(), "{split}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "no groups were given"),
            (json!({ "groups": [{ "name": "A" }] }), "every parameter must be text"),
            (json!({ "groups": "A 10 1; B 10 2", "alpha": 0.05 }), "unknown field `alpha`"),
            (json!({ "groups": "A 10 1; B 10 2", "sides": "left" }), "Use one of: two-sided, variant-better"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
