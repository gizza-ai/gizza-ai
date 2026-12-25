//! gizza-ai/sample-size-calc: sample size, margin of error and smallest detectable
//! difference for surveys and A/B tests. Thin wrapper: the chat schema is single-sourced
//! from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_sample_size_calc_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    study: String,
    #[serde(deserialize_with = "text")]
    expected_percentage: String,
    #[serde(deserialize_with = "text")]
    standard_deviation: String,
    #[serde(deserialize_with = "text")]
    margin_of_error: String,
    #[serde(deserialize_with = "text")]
    difference: String,
    #[serde(deserialize_with = "text")]
    difference_type: String,
    #[serde(deserialize_with = "text")]
    sample_size: String,
    #[serde(deserialize_with = "text")]
    population: String,
    #[serde(deserialize_with = "text")]
    response_rate: String,
    #[serde(deserialize_with = "text")]
    confidence: String,
    #[serde(deserialize_with = "text")]
    power: String,
    #[serde(deserialize_with = "text")]
    sides: String,
}

/// Agents often send 5 instead of "5%".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be a number or text, such as 5 or \"5%\"")),
    }
}

/// Without an exponent. The text "1.125" gets a note or an error because of the three
/// decimals, but a JSON number has only one reading, so it becomes 1.1250.
fn number_text(n: &serde_json::Number) -> String {
    let Some(v) = n.as_f64().filter(|_| n.is_f64()) else { return n.to_string() };
    let mut s = v.to_string();
    // 0.30000000000000004
    if s.split_once('.').is_some_and(|(_, fraction)| fraction.len() > 14) {
        s = format!("{v:.14}").trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if s.split_once('.').is_some_and(|(_, fraction)| fraction.len() == 3) {
        s.push('0');
    }
    s
}

fn run(a: Args) -> Result<core::Plan, SkillError> {
    core::calculate(&core::Input {
        study: &a.study,
        margin_of_error: &a.margin_of_error,
        sample_size: &a.sample_size,
        expected_percentage: &a.expected_percentage,
        standard_deviation: &a.standard_deviation,
        difference: &a.difference,
        difference_type: &a.difference_type,
        population: &a.population,
        response_rate: &a.response_rate,
        confidence: &a.confidence,
        power: &a.power,
        sides: &a.sides,
    })
    .map_err(SkillError::InvalidArgs)
}

const STUDY: &str = "What is measured. survey_percentage (default): one group, the share that gives an answer, such as a poll. survey_average: one group, an average, such as mean spending. compare_percentages: two equal groups, such as an A/B test of conversion rates. compare_averages: two equal groups and their averages. For a survey give margin_of_error or sample_size; for a comparison give difference or sample_size. The one you leave out is calculated. Leave out fields you do not need; \"none\" also counts as empty. In every field: one number of at most 100 characters, no ranges or exponents; a decimal comma works.";
const EXPECTED_PERCENTAGE: &str = "For survey_percentage: the share you expect, optional; without it 50% is used, which gives the largest sample. For compare_percentages: the current percentage (baseline conversion rate), required. From 0.0001% to 99.9999%, such as \"10%\" or 10. A bare number is a percentage; a bare number below 1 is an error, because 0.1 could be 10% or 0.1%, so write \"10%\". Not for averages.";
const STANDARD_DEVIATION: &str = "Required for survey_average and compare_averages: how much single values differ, such as 15, from earlier data; not the variance. A comparison assumes the same value in both groups. For an effect size (Cohen's d), enter 1 here and the effect size as difference. From 0.000000001 to 10^12, without a unit. \"1,500\" is read as 1500 and \"1.500\" as 1.5, with a note.";
const MARGIN_OF_ERROR: &str = "Only for a survey: how far the result may be off to each side, to get the sample size. For survey_percentage in percentage points, from 0.01% to 50%, such as \"5%\" or 5 for plus or minus 5 points; a bare number below 1 is an error, because 0.05 could be 5% or 0.05%. For survey_average in the unit of the standard deviation, such as 2.5; there a percentage is an error. Leave out if you give sample_size. If both are left out, survey_percentage uses 5%, with a note.";
const DIFFERENCE: &str = "Only for a comparison: the smallest difference worth detecting (minimum detectable effect), to get the sample size. For compare_percentages write \"2 points\" (10% to 12%) or \"20% relative\" (10% to 12%); \"20%\" without a word is an error unless difference_type is set, or only one of the two is possible (then a note says which). Without a sign it is a rise; \"-2 points\" is a drop. For compare_averages a number in the unit of the standard deviation. Leave out if you give sample_size.";
const DIFFERENCE_TYPE: &str = "How to read a difference that has no word with it, for compare_percentages. points: 2 is 2 percentage points, 10% to 12%. relative: 20 is 20% of the current percentage, 10% to 12%. auto (default): it must be clear from difference itself. With points or relative, a bare number below 1 is an error; write \"0.5%\".";
const SAMPLE_SIZE: &str = "The number of completed responses you have or can get, to calculate the margin of error (survey) or the smallest detectable difference (comparison) instead. For a comparison this is per group, not the total, and at least 2. A whole number up to 10^12, such as 1000. Leave out if you give margin_of_error or difference.";
const POPULATION: &str = "Optional, only for a survey: how many people there are in the whole group you want to know about, such as 5000. A small population needs a smaller sample (finite population correction). A whole number from 1 to 10^12. \"1,500\" is read as 1500, \"20k\" as 20000 and \"5M\" or \"5m\" as 5 million; the text \"1.500\" is an error, because it could be 1500 or 1.5.";
const RESPONSE_RATE: &str = "Optional: the share of invited people who will complete it, from 0.1% to 100%, such as \"25%\", to get people_to_invite. For a comparison, the share that is left after dropouts, per group. A bare number is a percentage; a bare number of 1 or less is an error. Not used if you give sample_size.";
const CONFIDENCE: &str = "Confidence level in percent, from 50 to 99.9999. Default 95. 0.95 is also read as 95%. This is not the significance level: for alpha 0.05 enter 95.";
const POWER: &str = "Only for a comparison: the chance of finding the difference if it is real, in percent, from 50 to 99.9999. Default 80. 0.8 is also read as 80%. It must be higher than the significance level.";
const SIDES: &str = "Only for a comparison. two-sided (default) looks for a difference in either direction. one-sided looks for a change in one direction only and needs fewer people. A survey always has a margin on both sides.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::enumv("study", core::STUDIES).default("survey_percentage").describe(STUDY))
        .param(Param::string("expected_percentage").describe(EXPECTED_PERCENTAGE))
        .param(Param::string("standard_deviation").describe(STANDARD_DEVIATION))
        .param(Param::string("margin_of_error").describe(MARGIN_OF_ERROR))
        .param(Param::string("difference").describe(DIFFERENCE))
        .param(Param::enumv("difference_type", core::DIFFERENCE_TYPES).default("auto").describe(DIFFERENCE_TYPE))
        .param(Param::string("sample_size").describe(SAMPLE_SIZE))
        .param(Param::string("population").describe(POPULATION))
        .param(Param::string("response_rate").describe(RESPONSE_RATE))
        .param(Param::string("confidence").describe(CONFIDENCE))
        .param(Param::string("power").describe(POWER))
        .param(Param::enumv("sides", core::SIDES).default("two-sided").describe(SIDES))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct SampleSizeCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/sample-size-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the sample size or margin of error for a survey or an A/B test",
    skill(
        description = "Calculate how many people a survey or an A/B test needs, or the reverse: the margin of error or the smallest detectable difference for a given number of people. Four studies: a percentage or an average in one survey, and two percentages or two averages compared. Example: {\"margin_of_error\": \"5%\", \"population\": 5000} for a poll; {\"study\": \"compare_percentages\", \"expected_percentage\": \"10%\", \"difference\": \"2 points\"} for an A/B test. Returns summary, solved_for, sample_size (completed responses; per group for a comparison), total_sample_size (both groups), people_to_invite (with response_rate; per group for a comparison), margin_of_error (percentage points, or the unit of the standard deviation), and for a comparison new_percentage, difference (the given one, or the smallest detectable rise; percentage points or the unit of the standard deviation) and detectable_drop (negative; missing if no drop is detectable), and notes: read them, they say how unclear input was read and when the result is not reliable. Formulas: normal approximation for surveys (Cochran) with finite population correction; z-test with pooled variance, without continuity correction, for two percentages; t-test with equal variances for two averages. Sample sizes are rounded up. Assumes simple random samples and two equal groups: no clusters, weights, unequal groups, more than two groups, or repeated looks at the data. For the interval around a result you already have, use confidence-interval-calculator.",
        parameters = schema_json()
    ),
)]
impl SampleSizeCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "sample-size-calc", run) {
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
                "study": { "type": "string", "enum": ["survey_percentage", "survey_average", "compare_percentages", "compare_averages"], "default": "survey_percentage", "description": STUDY },
                "expected_percentage": { "type": "string", "description": EXPECTED_PERCENTAGE },
                "standard_deviation": { "type": "string", "description": STANDARD_DEVIATION },
                "margin_of_error": { "type": "string", "description": MARGIN_OF_ERROR },
                "difference": { "type": "string", "description": DIFFERENCE },
                "difference_type": { "type": "string", "enum": ["auto", "points", "relative"], "default": "auto", "description": DIFFERENCE_TYPE },
                "sample_size": { "type": "string", "description": SAMPLE_SIZE },
                "population": { "type": "string", "description": POPULATION },
                "response_rate": { "type": "string", "description": RESPONSE_RATE },
                "confidence": { "type": "string", "description": CONFIDENCE },
                "power": { "type": "string", "description": POWER },
                "sides": { "type": "string", "enum": ["two-sided", "one-sided"], "default": "two-sided", "description": SIDES }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "sample-size-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Krejcie & Morgan 1970: 1,000 people at ±5% need 278. statsmodels 0.15.0: 10% against
    /// 12% needs 3840.85 per group.
    #[test]
    fn response() {
        let r = call(json!({ "margin_of_error": 5, "population": 1000, "response_rate": "50%" })).unwrap();
        assert_eq!((&r["sample_size"], &r["people_to_invite"], &r["solved_for"]), (&json!(278), &json!(556), &json!("sample_size")));
        assert!(r.get("difference").is_none() && r.get("total_sample_size").is_none());
        let r = call(json!({ "study": "compare_percentages", "expected_percentage": 10, "difference": "2 points" })).unwrap();
        assert_eq!((&r["sample_size"], &r["total_sample_size"], &r["new_percentage"]), (&json!(3841), &json!(7682), &json!(12.0)));
        assert_eq!((&r["confidence_percent"], &r["power_percent"]), (&json!(95.0), &json!(80.0)));
    }

    #[test]
    fn json_numbers() {
        let r = call(json!({ "study": "survey_average", "standard_deviation": 1.125, "sample_size": 100.0, "confidence": 0.95 })).unwrap();
        assert_eq!(r["notes"], json!(["confidence: 0.95 was read as 95%."]));
        assert!((r["margin_of_error"].as_f64().unwrap() - 0.1125 * 1.959963984540054).abs() < 1e-9);
        assert!(call(json!({ "margin_of_error": 0.05 })).unwrap_err().contains("could be 5% or 0.05%"));
        assert_eq!(call(json!({ "margin_of_error": 5, "difference": null, "power": "" })).unwrap()["sample_size"], json!(385));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_COUNT, core::MIN_LEVEL, core::MAX_LEVEL), (100, 1e12, 50.0, 99.9999));
        assert_eq!((core::MIN_MARGIN, core::MAX_MARGIN, core::MIN_SHARE, core::MAX_SHARE), (0.01, 50.0, 0.0001, 99.9999));
        assert_eq!((core::MIN_MEASURE, core::MAX_MEASURE, core::MIN_RESPONSE), (1e-9, 1e12, 0.1));
        let compare = |difference: &str, kind: &str| call(json!({ "study": "compare_percentages", "expected_percentage": "10%", "difference": difference, "difference_type": kind }));
        for (difference, kind, to) in [("2 points", "auto", 12.0), ("20% relative", "auto", 12.0), ("-2 points", "auto", 8.0), ("2", "points", 12.0), ("20", "relative", 12.0), ("0.5%", "points", 10.5)] {
            assert_eq!(compare(difference, kind).unwrap()["new_percentage"], json!(to), "{difference}");
        }
        for (difference, kind) in [("20%", "auto"), ("0.5", "points"), ("0.5", "relative")] {
            assert!(compare(difference, kind).is_err(), "{difference}");
        }
        for (population, value) in [("1,500", 1500), ("20k", 20000), ("5M", 5000000), ("5m", 5000000)] {
            assert_eq!(call(json!({ "margin_of_error": "5%", "population": population })).unwrap()["population"], json!(value));
        }
        assert!(call(json!({ "margin_of_error": "5%", "population": "1.500" })).is_err());
        let r = call(json!({ "difference": "none" })).unwrap();
        assert_eq!((&r["margin_of_error"], r["notes"].as_array().unwrap().len()), (&json!(core::USUAL_MARGIN), 1));
        assert!(call(json!({ "margin_of_error": "5%", "expected_percentage": 0.1 })).is_err());
        assert!(call(json!({ "margin_of_error": "5%", "response_rate": 1 })).is_err());
        assert!(call(json!({ "study": "compare_averages", "standard_deviation": 1, "sample_size": 1 })).is_err());
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({ "study": "survey_average", "standard_deviation": 15 }), "margin_of_error is missing"),
            (json!({ "study": "ab" }), "Use one of: survey_percentage"),
            (json!({ "margin_of_error": [5] }), "must be a number or text"),
            (json!({ "margin_of_error": 5, "alpha": 0.05 }), "unknown field `alpha`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
