//! gizza-ai/kolmogorov-smirnov-test: two-sample and one-sample Kolmogorov-Smirnov tests. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_kolmogorov_smirnov_test_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "numbers")]
    data: String,
    #[serde(deserialize_with = "text")]
    compare_to: String,
    #[serde(deserialize_with = "numbers")]
    data2: String,
    #[serde(deserialize_with = "text")]
    mean: String,
    #[serde(deserialize_with = "text")]
    sd: String,
    #[serde(deserialize_with = "text")]
    min: String,
    #[serde(deserialize_with = "text")]
    max: String,
    #[serde(deserialize_with = "text")]
    rate: String,
    #[serde(deserialize_with = "text")]
    alternative: String,
    #[serde(deserialize_with = "text")]
    method: String,
    #[serde(deserialize_with = "text")]
    alpha: String,
    #[serde(deserialize_with = "text")]
    comma: String,
}

fn scalar(v: &Value) -> Option<String> {
    match v {
        Value::Null => Some(String::new()),
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// Numbers and text alike; the core checks them.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    scalar(&Value::deserialize(d)?).ok_or_else(|| serde::de::Error::custom("compare_to, mean, sd, min, max, rate, alternative, method, alpha and comma must be a single text or number"))
}

/// Agents sometimes send a real list instead of text.
fn numbers<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let v = Value::deserialize(d)?;
    match &v {
        Value::Array(items) => items.iter().map(|i| if i.is_null() { Some("null".into()) } else { scalar(i) }).collect::<Option<Vec<_>>>().map(|all| all.join("\n")),
        _ => scalar(&v),
    }
    .ok_or_else(|| serde::de::Error::custom("data and data2 must be text with numbers, such as \"4.1, 5.3, 6.0\""))
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::test(&core::Input {
        data: &a.data,
        compare_to: &a.compare_to,
        data2: &a.data2,
        mean: &a.mean,
        sd: &a.sd,
        min: &a.min,
        max: &a.max,
        rate: &a.rate,
        alternative: &a.alternative,
        method: &a.method,
        alpha: &a.alpha,
        comma: &a.comma,
    })
    .map_err(SkillError::InvalidArgs)
}

const DATA: &str = "The sample: numbers as text, such as \"4.1, 5.3, 6.0\", separated by spaces, commas, semicolons, tabs or new lines. From 2 to 10000 numbers and at most 200000 characters. Use a decimal point and no thousands separators; put a space after commas, or see comma. Raw values only, not counts, a frequency table or summary statistics. A heading without digits on the first line is skipped, with a note. Missing values, percent signs, units and ranges are errors. All numbers are read as one sample, also if they are in several columns.";
const COMPARE_TO: &str = "What to compare data with. sample: a second sample in data2 (two-sample test). estimated_normal: use this to ask whether data is normal when mean and sd are not known; they are taken from the data (sd with n - 1), and the Lilliefors test corrects the p-value for that. It needs at least 5 numbers and alternative two_sided, its p-value is approximate, and method is not used. normal: a normal distribution with a known mean and sd. uniform: a uniform distribution, with min and max. exponential: an exponential distribution that starts at 0, with rate or mean. Other distributions are not available.";
const DATA2: &str = "The second sample, only for compare_to = sample; same form and limits as data. The samples must be independent, so not two measurements of the same people. They can have different sizes.";
const MEAN: &str = "For normal: the mean. For exponential: the mean, which is 1 / rate, as an alternative to rate. Enter a value that was known without this data. If it was calculated from the data, the p-value is too large: use compare_to = estimated_normal instead.";
const SD: &str = "For normal: the standard deviation (not the variance), greater than 0. Known without this data, as for mean.";
const MIN: &str = "For uniform: the lower end, known without this data.";
const MAX: &str = "For uniform: the upper end, greater than min, known without this data.";
const RATE: &str = "For exponential: the rate, greater than 0, as in R's pexp; the mean is 1 / rate. SciPy's scale is the mean, not the rate. Enter rate or mean, not both.";
const ALTERNATIVE: &str = "two_sided (default): the distributions differ in any way. data_smaller: data tends to have smaller values than sample 2 or the distribution, so its cumulative curve is above the other (D+; SciPy and R call this \"greater\"). data_larger: data tends to have larger values, so its curve is below the other (D-; SciPy and R call this \"less\"). Choose a side before you look at the data.";
const METHOD: &str = "exact (default): the exact p-value, as SciPy gives it for up to 10000 values; for R, set exact = TRUE for larger samples. Exact means without ties (repeated values): with ties it is approximate, and a note says so. asymptotic: the formula for large samples, as SciPy's method = 'asymp', for comparison; it can be far off for small samples. For a one-sided test of one sample it is the limit that R uses.";
const ALPHA: &str = "Significance level for the conclusion, from 0.0001 to 0.5; default 0.05. The result is called significant if the p-value is at or below it. It does not change D or the p-value.";
const COMMA: &str = "What a comma between two digits means, in data and data2. auto (default): a separator, as in \"1,2,3\", if nothing else is possible; an error if it is unclear, such as 1,500 or 2,5 in a list. separator: 1,500 is 1 and 500. thousands: 1,500 is 1500, and the point is the decimal mark. decimal: 1,5 is 1.5, and 1.500 is 1500. A comma followed by a space always separates numbers.";

// The first one is what the example command on the page uses, so it must work with data alone.
const COMPARISONS: [&str; 5] = ["estimated_normal", "sample", "normal", "uniform", "exponential"];

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("data").required().describe(DATA))
        .param(Param::enumv("compare_to", COMPARISONS).required().describe(COMPARE_TO))
        .param(Param::string("data2").describe(DATA2))
        .param(Param::number("mean").describe(MEAN))
        .param(Param::number("sd").describe(SD))
        .param(Param::number("min").describe(MIN))
        .param(Param::number("max").describe(MAX))
        .param(Param::number("rate").describe(RATE))
        .param(Param::enumv("alternative", ["two_sided", "data_smaller", "data_larger"]).default("two_sided").describe(ALTERNATIVE))
        .param(Param::enumv("method", ["exact", "asymptotic"]).default("exact").describe(METHOD))
        .param(Param::number("alpha").default(core::ALPHA).min(core::MIN_ALPHA).max(core::MAX_ALPHA).describe(ALPHA))
        .param(Param::enumv("comma", ["auto", "separator", "thousands", "decimal"]).default("auto").describe(COMMA))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct KolmogorovSmirnovTest;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/kolmogorov-smirnov-test",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Kolmogorov-Smirnov test: compare two samples, or one sample with a distribution",
    skill(
        description = "Kolmogorov-Smirnov (KS) test on raw numbers. Compares two independent samples, or one sample with a normal, uniform or exponential distribution, and tests in any respect: location, spread and shape. With compare_to = estimated_normal it is the Lilliefors test for normality. Returns text (the conclusion in a sentence), test (two-sample, one-sample or lilliefors), null_hypothesis, alternative (the direction in words), d (the largest distance between the cumulative curves), d_location (x where it is first reached, and the height of both curves there; just_below means just before the step at x; null if a one-sided d is 0), p_value, method (exact, asymptotic or approximate) and method_detail, p_value_with_ties (only for two samples with repeated values, exact method: the exact p-value that counts the ties, as in R), alpha, significant, data and data2 (n, min, median, max, mean, sd: check that the numbers were read correctly), distribution, reading (how commas and points were read) and notes. Read the notes: they warn about ties, parameters that seem to be calculated from the data, samples that are too small to be significant, and unclear input. A p-value above alpha does not prove that the distributions are the same. At most 10000 numbers per sample. To compare means use t-test-calculator or anova; for counts use chi-square-test.",
        parameters = schema_json()
    ),
)]
impl KolmogorovSmirnovTest {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "kolmogorov-smirnov-test", run) {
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
                "data": { "type": "string", "description": DATA },
                "compare_to": { "type": "string", "enum": ["estimated_normal", "sample", "normal", "uniform", "exponential"], "description": COMPARE_TO },
                "data2": { "type": "string", "description": DATA2 },
                "mean": { "type": "number", "description": MEAN },
                "sd": { "type": "number", "description": SD },
                "min": { "type": "number", "description": MIN },
                "max": { "type": "number", "description": MAX },
                "rate": { "type": "number", "description": RATE },
                "alternative": { "type": "string", "enum": ["two_sided", "data_smaller", "data_larger"], "default": "two_sided", "description": ALTERNATIVE },
                "method": { "type": "string", "enum": ["exact", "asymptotic"], "default": "exact", "description": METHOD },
                "alpha": { "type": "number", "default": 0.05, "minimum": 0.0001, "maximum": 0.5, "description": ALPHA },
                "comma": { "type": "string", "enum": ["auto", "separator", "thousands", "decimal"], "default": "auto", "description": COMMA }
            },
            "required": ["data", "compare_to"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "kolmogorov-smirnov-test", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // SciPy 1.18.1: ks_2samp([1, 2, 3], [2.5, 3.5, 4.5, 6]) gives 0.75, p 0.22857142857142862, at 3.
        let r = call(json!({ "data": "1, 2, 3", "compare_to": "sample", "data2": "2.5, 3.5, 4.5, 6" })).unwrap();
        assert_eq!(r["text"], "Not significant at alpha = 0.05: the data does not show that the distributions differ. That does not prove that they are the same (D = 0.75, p = 0.2286).");
        assert_eq!((&r["d"], &r["p_value"]), (&json!(0.75), &json!(0.228571428571)));
        assert_eq!(r["d_location"], json!({ "x": 3.0, "just_below": false, "data_cdf": 1.0, "other_cdf": 0.25 }));
        assert_eq!((&r["test"], &r["method"], &r["significant"]), (&json!("two-sample"), &json!("exact"), &json!(false)));
        assert_eq!(r["data"], json!({ "n": 3, "min": 1.0, "median": 2.0, "max": 3.0, "mean": 2.0, "sd": 1.0 }));
        assert_eq!(r["data2"]["n"], 4);
        assert!(r.get("p_value_with_ties").is_none() && r.get("distribution").is_none());
    }

    #[test]
    fn numbers_and_lists_as_json() {
        let r = call(json!({ "data": [0.5, "1.5", -2], "compare_to": "normal", "mean": 0, "sd": "1", "alpha": 0.01, "data2": null })).unwrap();
        assert_eq!((&r["data"]["n"], &r["alpha"]), (&json!(3), &json!(0.01)));
        assert!(call(json!({ "data": [1, null, 3], "compare_to": "sample", "data2": "1 2" })).unwrap_err().contains("missing"));
        assert!(call(json!({ "data": [[1, 2]], "data2": "1 2" })).unwrap_err().contains("must be text with numbers"));
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(DATA.contains(&format!("to {} numbers and at most {} characters", core::MAX_VALUES, core::MAX_CHARS)));
        assert!(ALPHA.contains(&format!("from {} to {}; default {}", core::MIN_ALPHA, core::MAX_ALPHA, core::ALPHA)));
        let n = |data: &str, comma: &str| call(json!({ "data": data, "compare_to": "sample", "data2": "1 2 3", "comma": comma })).map(|r| (r["data"]["n"].as_u64().unwrap(), r["data"]["max"].as_f64().unwrap()));
        assert_eq!(n("1,2,3", "auto").unwrap(), (3, 3.0));
        assert!(n("1,500 7", "auto").is_err() && n("2,5 7", "auto").is_err());
        assert_eq!(n("1,500 7", "separator").unwrap(), (3, 500.0));
        assert_eq!(n("1,500 7", "thousands").unwrap(), (2, 1500.0));
        assert_eq!(n("1,5 1", "decimal").unwrap(), (2, 1.5));
        assert_eq!(n("1.500 7", "decimal").unwrap(), (2, 1500.0));
        assert_eq!(n("1, 500, 7", "thousands").unwrap(), (3, 500.0));
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({ "compare_to": "sample" })).unwrap_err().contains("data is empty"));
        assert!(call(json!({ "data": "1 2 3", "sigma": 2 })).unwrap_err().contains("unknown field `sigma`"));
        assert!(call(json!({ "data": "1 2 3", "compare_to": "sample", "data2": "1 2", "alternative": "greater" })).unwrap_err().contains("data_smaller"));
        assert!(call(json!({ "data": "1 2 3", "compare_to": "poisson" })).unwrap_err().contains("must be one of sample, estimated_normal, normal, uniform, exponential"));
    }
}
