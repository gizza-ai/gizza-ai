//! gizza-ai/probability-calc: probabilities, densities and quantiles of the normal,
//! binomial, Poisson, t, chi-square and F distributions.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_probability_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    distribution: String,
    find: String,
    #[serde(deserialize_with = "text")]
    x: String,
    #[serde(deserialize_with = "text")]
    x2: String,
    #[serde(deserialize_with = "text")]
    probability: String,
    #[serde(deserialize_with = "text")]
    mean: String,
    #[serde(deserialize_with = "text")]
    sd: String,
    #[serde(deserialize_with = "text")]
    n: String,
    #[serde(deserialize_with = "text")]
    p: String,
    #[serde(deserialize_with = "text")]
    df: String,
    #[serde(deserialize_with = "text")]
    df2: String,
}

/// Agents often send 1.96 instead of "1.96".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be one number or text, such as 1.96 or \"5%\"")),
    }
}

#[derive(Serialize)]
struct Quantiles {
    probability: f64,
    below: Option<f64>,
    above: Option<f64>,
    both_tails: Option<[f64; 2]>,
}

#[derive(Serialize)]
struct Resp {
    answer: String,
    value: Option<f64>,
    find: &'static str,
    distribution: String,
    #[serde(skip_serializing_if = "Map::is_empty")]
    probabilities: Map<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    density: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    quantiles: Option<Quantiles>,
    mean: Option<f64>,
    variance: Option<f64>,
    sd: Option<f64>,
    notes: Vec<String>,
}

fn calculate(a: Args) -> Result<Resp, SkillError> {
    let r = core::calculate(&core::Input {
        distribution: &a.distribution,
        find: &a.find,
        x: &a.x,
        x2: &a.x2,
        probability: &a.probability,
        mean: &a.mean,
        sd: &a.sd,
        n: &a.n,
        p: &a.p,
        df: &a.df,
        df2: &a.df2,
    })
    .map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        sd: r.sd(),
        answer: r.answer,
        value: r.value,
        find: r.find,
        distribution: r.distribution,
        probabilities: r.lines.iter().map(|l| (l.key.to_string(), Value::from(l.prob))).collect(),
        density: r.density,
        quantiles: r.quantiles.map(|q| Quantiles { probability: q.probability, below: q.lower, above: q.upper, both_tails: q.two_tailed.map(|(a, b)| [a, b]) }),
        mean: r.mean,
        variance: r.variance,
        notes: r.notes,
    })
}

const DISTRIBUTION: &str = "Which distribution, with the parameters it takes: normal (mean and sd; leave out both for the standard normal), binomial (n and p), poisson (mean), t (df), chi-square (df), f (df and df2). Parameters of another distribution are an error.";
const FIND: &str = "What to calculate. From x: at-most is P(X ≤ x), less-than P(X < x), at-least P(X ≥ x), more-than P(X > x), exactly P(X = x), density the height of the curve (PDF; for counts the same as exactly), two-tailed P(|X - mean| ≥ |x - mean|), only for normal and t. For binomial and poisson, less-than and at-most differ. For the four continuous distributions they are the same, and exactly is always 0. between is P(x ≤ X ≤ x2) with both ends included; the versions without an end are listed too. From probability: quantile is the x with that probability below it, upper-quantile the x with it above (critical value of a right-tailed test), two-tailed-quantile the two values with half of it below and half above (critical values of a two-tailed test; for the middle 95% give 0.05). auto (default) picks at-most if only x is given, between for x and x2, quantile if only probability is given, and says so.";
const X: &str = "The value, or the lower end for between. Any plain number such as 1.96 or -2 (up to 1e100 in size); a whole number for binomial and poisson (up to 1e15), where 2.5 is an error. For t, chi-square and f this is the test statistic. No thousands separators, fractions, percentages or signs like ≤: \"1,500\" is an error because it could be 1500 or 1.5. At most 100 characters.";
const X2: &str = "The upper end of the range, only for between. Must not be below x, and for continuous distributions not equal to it. It counts as part of the range.";
const PROBABILITY: &str = "Only for the quantiles: the area in the tail, above 0 (from 1e-300) and below 1, written 0.05, 5% or 1/20. 5 without a percent sign is an error. For counts the result is the smallest count with P(X ≤ x) at or above it (quantile) or P(X > x) at or below it (upper-quantile), as in R. A quantile above 1e150, or below 1e-150 for chi-square and f, is an error.";
const MEAN: &str = "normal: the mean μ, needed together with sd. poisson: the average count λ, above 0 and at most 1000000000. Not for binomial, which takes n and p, or for t.";
const SD: &str = "normal: the standard deviation σ, above 0. Not the variance: for a variance of 225 enter 15.";
const N: &str = "binomial: the number of trials, a whole number from 1 to 1000000000. Not a sample size for t or chi-square; those take df.";
const P: &str = "binomial: the chance of success in one trial, from 0 to 1, written 0.25, 25% or 1/4. 25 without a percent sign is an error; 1 is read as 100%.";
const DF: &str = "t and chi-square: degrees of freedom; f: the numerator degrees of freedom, the first of the two. From 0.1 to 1000000000, decimals allowed (Welch test). For a one-sample t test df = n - 1.";
const DF2: &str = "Only for f: the denominator degrees of freedom, the second of the two, from 0.1 to 1000000000. Swapping df and df2 gives another result.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::enumv("distribution", core::DISTRIBUTIONS).required().describe(DISTRIBUTION))
        .param(Param::enumv("find", core::FINDS).default("auto").describe(FIND))
        .param(Param::string("x").describe(X))
        .param(Param::string("x2").describe(X2))
        .param(Param::string("probability").describe(PROBABILITY))
        .param(Param::string("mean").describe(MEAN))
        .param(Param::string("sd").describe(SD))
        .param(Param::string("n").describe(N))
        .param(Param::string("p").describe(P))
        .param(Param::string("df").describe(DF))
        .param(Param::string("df2").describe(DF2))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct ProbabilityCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/probability-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Probabilities, p-values and quantiles of the normal, binomial, Poisson, t, chi-square and F distributions",
    skill(
        description = "Calculate probabilities, densities and quantiles (critical values) of six distributions: normal, binomial, Poisson, Student's t, chi-square and F. Give x for a probability such as P(X ≤ x), P(X < x) or a two-tailed p-value, x and x2 for a range, or probability for a quantile. Binomial and Poisson results are exact, not normal approximations. Returns answer (a sentence), value (the number asked for; null for two-tailed-quantile, whose two values are in quantiles.both_tails, and for an infinite density), probabilities (all directions for the same x, so P(X < x) and P(X ≤ x) can be compared; for a quantile only for counts), density for a single x, quantiles (below, above, both_tails; null where not calculable), mean, variance and sd of the distribution (null where undefined) and notes about how unclear input was read. Numbers are rounded to 12 significant digits. It takes distribution parameters, not raw data: it does not calculate sample statistics or run tests on data.",
        parameters = schema_json()
    ),
)]
impl ProbabilityCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "probability-calc", calculate) {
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
            "required": ["distribution"],
            "properties": {
                "distribution": { "type": "string", "enum": ["normal", "binomial", "poisson", "t", "chi-square", "f"], "description": DISTRIBUTION },
                "find": { "type": "string", "enum": ["auto", "at-most", "less-than", "at-least", "more-than", "exactly", "between", "two-tailed", "density", "quantile", "upper-quantile", "two-tailed-quantile"], "default": "auto", "description": FIND },
                "x": { "type": "string", "description": X },
                "x2": { "type": "string", "description": X2 },
                "probability": { "type": "string", "description": PROBABILITY },
                "mean": { "type": "string", "description": MEAN },
                "sd": { "type": "string", "description": SD },
                "n": { "type": "string", "description": N },
                "p": { "type": "string", "description": P },
                "df": { "type": "string", "description": DF },
                "df2": { "type": "string", "description": DF2 }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the ones core enforces.
    #[test]
    fn descriptions_state_the_real_limits() {
        for text in [MEAN, N, DF, DF2] {
            assert!(text.contains(&core::MAX_SIZE.to_string()), "{text}");
        }
        assert!(DF.contains(&format!("From {} to", core::MIN_DF)) && DF2.contains(&format!("from {} to", core::MIN_DF)));
        assert!(X.contains(&format!("{} characters", core::MAX_CHARS)));
        for find in core::FINDS {
            assert!(FIND.contains(find), "{find}");
        }
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "probability-calc", calculate).map_err(|e| e.to_string())?;
        Ok(serde_json::from_slice::<Value>(&bytes).unwrap()["result"].clone())
    }

    #[test]
    fn response_shape() {
        // 176/1024: the coefficients 1 + 10 + 45 + 120 over 2^10.
        let r = call(json!({ "distribution": "binomial", "x": 3, "n": 10, "p": 0.5 })).unwrap();
        assert_eq!(r["value"], 0.171875);
        assert_eq!(r["probabilities"]["less_than"], 0.0546875);
        assert_eq!(r["find"], "at-most");
        assert!(r.get("quantiles").is_none());

        // R 4.6.0: qt(0.975, 10) = 2.2281388519862739
        let r = call(json!({ "distribution": "t", "find": "two-tailed-quantile", "probability": "5%", "df": "10" })).unwrap();
        assert!(r["value"].is_null());
        assert_eq!(r["quantiles"]["both_tails"], json!([-2.22813885199, 2.22813885199]));
        assert!(r.get("probabilities").is_none());
    }

    #[test]
    fn numbers_empty_values_and_unknown_keys() {
        let r = call(json!({ "distribution": "normal", "x": -1.96, "mean": null, "sd": "", "find": "" })).unwrap();
        // R 4.6.0: pnorm(-1.96) = 0.024997895148220435
        assert_eq!(r["value"], 0.0249978951482);
        assert!(call(json!({ "distribution": "normal", "x": 1, "lambda": 2 })).unwrap_err().contains("unknown field `lambda`"));
        assert!(call(json!({ "distribution": "normal", "x": [1, 2] })).unwrap_err().contains("must be one number"));
        assert!(call(json!({ "x": 1 })).unwrap_err().contains("distribution is missing"));
    }
}
