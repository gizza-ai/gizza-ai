//! gizza-ai/confidence-interval-calculator: confidence intervals for one mean or
//! one proportion. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_confidence_interval_calculator_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(rename = "type")]
    kind: String,
    data: String,
    #[serde(deserialize_with = "number")]
    n: Option<f64>,
    #[serde(deserialize_with = "number")]
    mean: Option<f64>,
    #[serde(deserialize_with = "number")]
    sd: Option<f64>,
    #[serde(deserialize_with = "number")]
    population_sd: Option<f64>,
    #[serde(deserialize_with = "number")]
    successes: Option<f64>,
    #[serde(deserialize_with = "number")]
    percent: Option<f64>,
    #[serde(deserialize_with = "number")]
    confidence: Option<f64>,
    side: String,
    proportion_method: String,
    #[serde(deserialize_with = "number")]
    decimals: Option<f64>,
}

/// Agents and the CLI sometimes send a number as text. Accept "100", and say
/// what is wrong with "1,000".
fn number<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Either {
        Number(f64),
        Text(String),
    }
    match Option::<Either>::deserialize(d)? {
        None => Ok(None),
        Some(Either::Number(v)) => Ok(Some(v)),
        Some(Either::Text(s)) if s.trim().is_empty() => Ok(None),
        Some(Either::Text(s)) => s.trim().parse().map(Some).map_err(|_| {
            let shown: String = s.chars().take(30).collect();
            serde::de::Error::custom(format!("\"{shown}\" is not a plain number. Write it without thousands separators, units or signs such as %, for example 1000 or 12.5"))
        }),
    }
}

impl From<Args> for core::Input {
    fn from(a: Args) -> Self {
        core::Input {
            kind: a.kind,
            data: a.data,
            n: a.n,
            mean: a.mean,
            sd: a.sd,
            population_sd: a.population_sd,
            successes: a.successes,
            percent: a.percent,
            confidence: a.confidence,
            side: a.side,
            proportion_method: a.proportion_method,
            decimals: a.decimals,
        }
    }
}

#[derive(Serialize)]
struct MethodLimits {
    method: &'static str,
    lower: Option<f64>,
    upper: Option<f64>,
}

#[derive(Serialize)]
struct Resp {
    #[serde(rename = "type")]
    kind: &'static str,
    interpretation: String,
    lower: Option<f64>,
    upper: Option<f64>,
    estimate: f64,
    margin_of_error: Option<f64>,
    confidence: f64,
    side: &'static str,
    method: &'static str,
    n: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "number")]
    successes: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "number")]
    sd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    standard_error: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    critical_value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    degrees_of_freedom: Option<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    all_methods: Vec<MethodLimits>,
    notes: Vec<String>,
}

impl From<core::Report> for Resp {
    fn from(r: core::Report) -> Self {
        Resp {
            kind: r.kind,
            interpretation: r.interpretation,
            lower: r.lower,
            upper: r.upper,
            estimate: r.estimate,
            margin_of_error: r.margin_of_error,
            confidence: r.confidence,
            side: r.side,
            method: r.method,
            n: r.n as u64,
            successes: r.successes,
            sd: r.sd,
            standard_error: r.standard_error,
            critical_value: r.critical_value,
            degrees_of_freedom: r.degrees_of_freedom.map(|d| d as u64),
            all_methods: r
                .all_methods
                .into_iter()
                .map(|(m, l)| MethodLimits { method: m.id(), lower: l.lower, upper: l.upper })
                .collect(),
            notes: r.notes,
        }
    }
}

fn calculate(a: Args) -> Result<Resp, SkillError> {
    core::calculate(&a.into()).map(Resp::from).map_err(SkillError::InvalidArgs)
}

const TYPE: &str = "What the interval is for. auto (default) decides from the fields you fill in: mean, sd or population_sd means a mean; successes or percent means a proportion; data is read as yes/no outcomes if it contains only such words, otherwise as numbers. Set it to mean or proportion when data contains only 0s and 1s, because auto rejects that as unclear.";
const DATA: &str = "Raw sample, instead of summary statistics. For a mean: numbers separated by spaces, commas, semicolons or line breaks, e.g. \"12.1, 14.3, 11.8\"; use a decimal point and no thousands separators (values like \"1,234 2,345\" are rejected as unclear), and leave out headers, units and NA markers. For a proportion: one outcome per item, written 1/0, yes/no, y/n, true/false, success/failure or pass/fail in any case; the first of each pair counts as a success. At most 100000 values and 2000000 characters. Do not combine with n, mean, sd, successes or percent.";
const N: &str = "Sample size: the number of observations, trials or people asked, a whole number from 1 to 1000000000. Required with summary statistics; leave out with data. A t interval needs at least 2.";
const MEAN: &str = "Sample mean, for the interval of a mean from summary statistics. Needs n, and sd or population_sd.";
const SD: &str = "Sample standard deviation (the n - 1 version), not the variance or standard error. Gives a t interval with n - 1 degrees of freedom at every sample size. Do not combine with population_sd.";
const POPULATION_SD: &str = "Population standard deviation (sigma), only if it is known independently of this sample. Gives a z interval. Can be combined with data, whose own standard deviation is then not used.";
const SUCCESSES: &str = "For a proportion: how many of the n had the outcome, a whole number from 0 to n, e.g. 45 with n 100.";
const PERCENT: &str = "Sample proportion as a percentage from 0 to 100, for when the count is not known: 52 means 52%. Needs n. Values between 0 and 1 are rejected as unclear, so for 0.52 write 52, and for a rate below 1% give successes. A rounded percentage is used as given, but rejected if no whole count out of n comes near it.";
const CONFIDENCE: &str = "Confidence level in percent, from 50 to 99.9999. Default 95. Write 95, not 0.95.";
const SIDE: &str = "two-sided (default) gives a lower and an upper limit. lower gives only a lower bound (\"at least\"), upper only an upper bound (\"at most\"), each with the full confidence level on that one side; the other limit is then null for a mean and 0 or 1 for a proportion.";
const METHOD: &str = "Formula for a proportion; ignored for a mean. wilson (default) suits nearly all cases. wilson-cc adds a continuity correction. clopper-pearson is the exact binomial interval, which is wider than needed. agresti-coull and jeffreys are close to Wilson. wald is the textbook p ± z·sqrt(p(1-p)/n), unreliable with fewer than about 10 successes or failures. The result lists the limits by all six.";
const DECIMALS: &str = "Decimal places, 0 to 10, for the estimate, limits and margin of error. For a proportion this counts places of the decimal form: 4 shows 0.4500 and 45.00%. Leave out to choose automatically from the width of the interval (JSON results are then not rounded).";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("data").describe(DATA))
        .param(Param::enumv("type", ["auto", "mean", "proportion"]).default("auto").describe(TYPE))
        .param(Param::integer("n").min(1.0).max(core::MAX_N).describe(N))
        .param(Param::number("mean").describe(MEAN))
        .param(Param::number("sd").min(0.0).describe(SD))
        .param(Param::number("population_sd").min(0.0).describe(POPULATION_SD))
        .param(Param::integer("successes").min(0.0).max(core::MAX_N).describe(SUCCESSES))
        .param(Param::number("percent").min(0.0).max(100.0).describe(PERCENT))
        .param(
            Param::number("confidence")
                .default(95.0)
                .min(core::MIN_CONFIDENCE)
                .max(core::MAX_CONFIDENCE)
                .describe(CONFIDENCE),
        )
        .param(Param::enumv("side", ["two-sided", "lower", "upper"]).default("two-sided").describe(SIDE))
        .param(
            Param::enumv(
                "proportion_method",
                ["wilson", "wilson-cc", "clopper-pearson", "agresti-coull", "jeffreys", "wald"],
            )
            .default("wilson")
            .describe(METHOD),
        )
        .param(Param::integer("decimals").min(0.0).max(core::MAX_DECIMALS).describe(DECIMALS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct ConfidenceIntervalCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/confidence-interval-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Confidence interval for a mean or a proportion, from summary statistics or raw data",
    skill(
        description = "Calculate a confidence interval for one mean or one proportion, from summary statistics or raw data. Mean: give data, or mean, sd and n, for a t interval; give population_sd instead of sd for a z interval. Proportion: give successes and n, or percent and n, or yes/no data; the default is the Wilson score interval, and the limits by all six methods (Wilson, Wilson with continuity correction, Clopper-Pearson exact, Agresti-Coull, Jeffreys, Wald) are listed in all_methods. Any confidence level from 50 to 99.9999 percent, two-sided or a one-sided bound. Returns lower, upper, estimate and an interpretation sentence, plus standard_error, critical_value and margin_of_error where the method has them (margin_of_error is null for proportion methods other than wald, because their limits are not the same distance from the estimate). Proportions are returned as decimals: 0.45 is 45%. Assumes a simple random sample that is small compared with the population; no survey weights, clustering or finite population correction. It does not compare two groups: t-test-calculator gives the interval for a difference between two means.",
        parameters = schema_json()
    ),
)]
impl ConfidenceIntervalCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "confidence-interval-calculator", calculate) {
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
                "type": { "type": "string", "enum": ["auto", "mean", "proportion"], "default": "auto", "description": TYPE },
                "data": { "type": "string", "description": DATA },
                "n": { "type": "integer", "minimum": 1, "maximum": 1000000000, "description": N },
                "mean": { "type": "number", "description": MEAN },
                "sd": { "type": "number", "minimum": 0, "description": SD },
                "population_sd": { "type": "number", "minimum": 0, "description": POPULATION_SD },
                "successes": { "type": "integer", "minimum": 0, "maximum": 1000000000, "description": SUCCESSES },
                "percent": { "type": "number", "minimum": 0, "maximum": 100, "description": PERCENT },
                "confidence": { "type": "number", "default": 95.0, "minimum": 50, "maximum": 99.9999, "description": CONFIDENCE },
                "side": { "type": "string", "enum": ["two-sided", "lower", "upper"], "default": "two-sided", "description": SIDE },
                "proportion_method": { "type": "string", "enum": ["wilson", "wilson-cc", "clopper-pearson", "agresti-coull", "jeffreys", "wald"], "default": "wilson", "description": METHOD },
                "decimals": { "type": "integer", "minimum": 0, "maximum": 10, "description": DECIMALS }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the ones core enforces.
    #[test]
    fn descriptions_state_the_real_limits() {
        assert!(DATA.contains(&format!("{} values and {} characters", core::MAX_VALUES, core::MAX_CHARS)));
        assert!(N.contains(&core::MAX_N.to_string()));
        assert!(CONFIDENCE.contains(&format!("{} to {}", core::MIN_CONFIDENCE, core::MAX_CONFIDENCE)));
        assert!(DECIMALS.contains(&format!("0 to {}", core::MAX_DECIMALS)));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "confidence-interval-calculator", calculate)
            .map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // Limits: scipy 1.18.1 binomtest(45, 100).proportion_ci(method="wilson")
        let r = call(json!({ "successes": 45, "n": 100 })).unwrap();
        assert!((r["lower"].as_f64().unwrap() - 0.35614537979511984).abs() < 1e-9);
        assert!((r["upper"].as_f64().unwrap() - 0.5475539700255787).abs() < 1e-9);
        assert_eq!(r["type"], "proportion");
        assert_eq!(r["n"], 100);
        assert!(r["margin_of_error"].is_null());
        assert_eq!(r["all_methods"].as_array().unwrap().len(), 6);

        let r = call(json!({ "mean": 5, "sd": 1, "n": 40, "side": "lower" })).unwrap();
        assert!(r["upper"].is_null() && r["lower"].is_number());
        assert_eq!(r["degrees_of_freedom"], 39);
        assert!(r.get("all_methods").is_none());
    }

    #[test]
    fn numbers_as_text_and_unknown_keys() {
        let r = call(json!({ "successes": "45", "n": "100", "mean": null, "percent": "" })).unwrap();
        assert_eq!((r["successes"].as_f64(), r["n"].as_u64()), (Some(45.0), Some(100)));
        assert!(call(json!({ "successes": 45, "n": "1,000" })).unwrap_err().contains("\"1,000\" is not a plain number"));
        assert!(call(json!({ "successes": 45, "n": 100, "alpha": 0.05 })).unwrap_err().contains("unknown field `alpha`"));
    }
}
