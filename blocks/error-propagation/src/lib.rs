//! gizza-ai/error-propagation: uncertainty of a formula from the uncertainties of its
//! variables. Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_error_propagation_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    formula: String,
    #[serde(deserialize_with = "text")]
    values: String,
    #[serde(deserialize_with = "text")]
    correlations: String,
    #[serde(deserialize_with = "text")]
    angle_unit: String,
    #[serde(deserialize_with = "text")]
    digits: String,
    #[serde(deserialize_with = "text")]
    coverage_factor: String,
}

/// Agents often send 2 instead of "2", or null for nothing.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text or a number; write the values as text, such as \"x = 5.1 ± 0.2\\ny = 3.0 ± 0.1\"")),
    }
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::calculate(&core::Input {
        formula: &a.formula,
        values: &a.values,
        correlations: &a.correlations,
        angle_unit: &a.angle_unit,
        digits: &a.digits,
        coverage_factor: &a.coverage_factor,
    })
    .map_err(SkillError::InvalidArgs)
}

const FORMULA: &str = "One formula with the names used in values, such as \"V / I * cos(phi)\" or \"R = V/I\". Operators + - * / ^ (or **) and brackets; -x^2 is -(x^2). Functions: sqrt, cbrt, abs, exp, ln, log10, log2, sin, cos, tan, asin, acos, atan, atan2(y, x), sinh, cosh, tanh, asinh, acosh, atanh. log is refused, because it could be ln or log10. Constants: pi, and e = 2.71828 unless values has its own e. Write every multiplication sign: 2x and x y work, with a note, but xy is one name, and 1/2x is an error. Capital and small letters are different. Decimal point only, no thousands separators, no units, no ± in the formula. At most 1000 characters and 100 levels of brackets.";
const VALUES: &str = "One variable per line (or separated by ;): name = value ± standard uncertainty. Accepted: \"x = 5.1 ± 0.2\", \"x = 5.1 +/- 0.2\", \"x = 5.1(2)\" (last digits, so 0.2), \"x = 5.1(0.2)\" (the same number of decimals; \"0.0123(1.5)\" is an error, because it could be ± 1.5 or ± 0.00015), \"x = 5.1 ± 2%\" (2% of the value), \"x = (5.1 ± 0.2)e-3\", \"x = 5.1e-3 ± 2e-4\". Without ± the value is exact. All uncertainties must be of the same kind, normally one standard deviation; divide an expanded uncertainty (k=2, 95%) by its factor first, and a rectangular tolerance ±a by sqrt(3). No units: convert first (mA to A). \"5,1\" is read as 5.1 with a note; \"1,500\" is an error, because it could be 1500 or 1.5. Not possible: different uncertainties for plus and minus, two uncertainties for one value, percentages as values. Names start with a letter and have at most 40 characters. At most 30 variables and 10000 characters; sizes from 1e-100 to 1e100.";
const CORRELATIONS: &str = "Optional. Correlation coefficients from -1 to 1, one pair per line (or separated by ;): \"r(V, I) = -0.36\" or \"V, I = -0.36\". Pairs that are not listed are independent. Not covariances: divide a covariance by both uncertainties first. A pair with an exact value has no effect. At most 10000 characters.";
const ANGLE_UNIT: &str = "Unit of the angles in sin, cos and tan, and of the results of asin, acos, atan and atan2: radians (default) or degrees. With degrees, the angle and its uncertainty are both in degrees. It does not convert angles outside these functions, as in r*theta.";
const DIGITS: &str = "Significant digits of the rounded uncertainty: 1 or 2 (default 2). The value is rounded to the same decimal place. The unrounded numbers are always included.";
const COVERAGE_FACTOR: &str = "Optional, 1 to 10. With 2, the result also has the expanded uncertainty U = 2u, about 95% if the result is normally distributed. Default 1: no expanded uncertainty. It does not change the input: values always needs standard uncertainties.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("formula").required().describe(FORMULA))
        .param(Param::string("values").required().describe(VALUES))
        .param(Param::string("correlations").describe(CORRELATIONS))
        .param(Param::enumv("angle_unit", ["radians", "degrees"]).default("radians").describe(ANGLE_UNIT))
        .param(Param::enumv("digits", ["1", "2"]).default("2").describe(DIGITS))
        .param(Param::number("coverage_factor").default(1.0).min(1.0).max(core::MAX_COVERAGE).describe(COVERAGE_FACTOR))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct ErrorPropagation;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/error-propagation",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Propagate measurement uncertainties through a formula, with the contribution of each variable",
    skill(
        description = "Error propagation (uncertainty) calculator. Give a formula and measured values with their uncertainties; get the result with its standard uncertainty from the first-order law of propagation of uncertainty (GUM, JCGM 100:2008, equations 10 and 13), using partial derivatives of the whole formula, so x - x gives 0 and x*x is right. Returns summary, value, uncertainty, relative_uncertainty_percent, rounded (value, uncertainty, text such as 9.811 ± 0.044, concise such as 9.811(44)), expanded, contributions (for each variable: sensitivity = partial derivative, contribution = |sensitivity| × uncertainty, share_percent of the squared uncertainty), correlation_share_percent, check, warnings and notes. Variables are independent unless correlations are given. check is a simulation with 20,000 normally distributed draws; low and high contain 68% of its results. If first_order_ok is false, tell the user the warning: near a point where the slope is zero (x^2 at 0) or with large uncertainties, the first-order uncertainty is wrong or rough. If uncertainty is missing, this method cannot give it at these values: report the simulated range from low to high, never ± 0. Read the notes: they say how unclear input was read. It does not find the uncertainty of repeated readings or fit data.",
        parameters = schema_json()
    ),
)]
impl ErrorPropagation {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "error-propagation", run) {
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
                "formula": { "type": "string", "description": FORMULA },
                "values": { "type": "string", "description": VALUES },
                "correlations": { "type": "string", "description": CORRELATIONS },
                "angle_unit": { "type": "string", "enum": ["radians", "degrees"], "default": "radians", "description": ANGLE_UNIT },
                "digits": { "type": "string", "enum": ["1", "2"], "default": "2", "description": DIGITS },
                "coverage_factor": { "type": "number", "default": 1.0, "minimum": 1, "maximum": 10, "description": COVERAGE_FACTOR }
            },
            "required": ["formula", "values"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "error-propagation", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// GUM H.2 without correlations: R = 127.732, u = 0.195 (table H.5, unrounded input);
    /// digits from the Python package uncertainties 3.3.0.
    #[test]
    fn response() {
        let r = call(json!({ "formula": "R = V/I*cos(phi)", "values": "V = 4.9990(32)\nI = 0.0196610(95)\nphi = 1.04446(75)", "coverage_factor": 2 })).unwrap();
        assert_eq!(r["value"], json!(127.732169928));
        assert_eq!(r["uncertainty"], json!(0.194117890168));
        assert_eq!(r["rounded"], json!({ "value": "127.73", "uncertainty": "0.19", "text": "127.73 ± 0.19", "concise": "127.73(19)" }));
        assert_eq!(r["expanded"]["text"], json!("R = 127.73 ± 0.39"));
        assert_eq!(r["contributions"][2]["name"], json!("phi"));
        assert_eq!(r["check"]["first_order_ok"], json!(true));
        assert!(r.get("correlation_share_percent").is_none());
        let flat = call(json!({ "formula": "x^2", "values": "x = 0 ± 0.1" })).unwrap();
        assert!(flat.get("uncertainty").is_none() && flat["check"]["high"].is_number());
    }

    #[test]
    fn descriptions_are_true() {
        assert!(FORMULA.contains(core::FUNCTIONS.split(", atan2").next().unwrap()) && FORMULA.contains(&format!("At most {} characters", core::MAX_FORMULA)));
        assert!(VALUES.contains(&format!("At most {} variables and {} characters", core::MAX_VARIABLES, core::MAX_VALUES)));
        assert!(CORRELATIONS.contains(&format!("At most {} characters", core::MAX_VALUES)));
        assert_eq!((core::DRAWS, core::MAX_COVERAGE), (20_000, 10.0));
        // Leaving the options out is the same as sending the defaults, as text or null too.
        let short = json!({ "formula": "x*2", "values": "x = 5.1(2)" });
        let mut full = short.clone();
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        for (key, property) in schema["properties"].as_object().unwrap() {
            if let Some(v) = property.get("default") {
                full[key] = v.clone();
            }
        }
        assert_eq!(call(short.clone()).unwrap(), call(full.clone()).unwrap());
        full["digits"] = json!(2);
        full["correlations"] = Value::Null;
        full["coverage_factor"] = json!("1");
        assert_eq!(call(short).unwrap(), call(full).unwrap());
        for v in ["x = 5.1 ± 0.2", "x = 5.1 +/- 0.2", "x = 5.1(2)", "x = 5.1(0.2)", "x = 5.1 ± 2%", "x = (5.1 ± 0.2)e-3", "x = 5.1e-3 ± 2e-4"] {
            assert!(VALUES.contains(v) && call(json!({ "formula": "x", "values": v })).is_ok(), "{v}");
        }
        assert!(VALUES.contains("0.0123(1.5)") && call(json!({ "formula": "x", "values": "x = 0.0123(1.5)" })).unwrap_err().contains("0.0123 ± 0.00015"));
        let page = include_str!("../page/content.md");
        assert!(page.contains("rounded away from zero, so 2.5 becomes 3 and −2.5 becomes −3") && !page.contains("rounded up"));
        for f in core::FUNCTIONS.split(", ") {
            let formula = if f == "atan2" { "atan2(x, x)".into() } else { format!("{f}({})", if f == "acosh" { "x + 1" } else { "x" }) };
            assert!(call(json!({ "formula": formula, "values": "x = 0.5 ± 0.01" })).is_ok(), "{formula}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "Values: missing"),
            (json!({ "values": "x = 1" }), "Formula: missing"),
            (json!({ "formula": "x", "values": { "x": 5 } }), "write the values as text"),
            (json!({ "formula": "x", "values": "x = 1", "angle": "deg" }), "unknown field `angle`"),
            (json!({ "formula": "x", "values": "x = 1", "digits": 3 }), "Use 1 or 2"),
            (json!({ "formula": "x", "values": "x = 1", "coverage_factor": 0.5 }), "from 1 to 10"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
