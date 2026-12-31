//! gizza-ai/bayes-calc: posterior probabilities with Bayes' theorem, for a test, for prior odds
//! with a likelihood ratio, or for several hypotheses. Thin wrapper: the chat schema is
//! single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_bayes_calc_core as core;
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    prior: String,
    #[serde(deserialize_with = "text")]
    sensitivity: String,
    #[serde(deserialize_with = "text")]
    specificity: String,
    #[serde(deserialize_with = "text")]
    false_positive_rate: String,
    #[serde(deserialize_with = "text")]
    results: String,
    #[serde(deserialize_with = "text")]
    likelihood_ratio: String,
    #[serde(deserialize_with = "text")]
    hypotheses: String,
    normalize: bool,
}

/// Agents often send 0.8 instead of "0.8".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every value except normalize must be text, such as \"80%\"; hypotheses is one text with a line for each hypothesis, \"name, prior, likelihood\"")),
    }
}

fn run(a: Args) -> Result<core::Answer, SkillError> {
    core::calculate(&core::Input {
        prior: &a.prior,
        sensitivity: &a.sensitivity,
        specificity: &a.specificity,
        false_positive_rate: &a.false_positive_rate,
        results: &a.results,
        likelihood_ratio: &a.likelihood_ratio,
        hypotheses: &a.hypotheses,
        normalize: a.normalize,
    })
    .map_err(SkillError::InvalidArgs)
}

const PRIOR: &str = "Probability before the evidence: the prevalence or base rate of the condition, or the pre-test probability. Needed with sensitivity or likelihood_ratio, not with hypotheses. Write \"1%\", \"0.01\", \"1 in 100\", \"1/100\", \"5 per 1,000\", or odds with the word odds: \"odds 1:4\" (20%), \"4:1 against\" (20%). A number without a percent sign must be below 1: \"5\" and \"80\" are errors, and so is \"1\", which can mean 1% or 100%. \"1:4\" without the word odds, \"1,234%\", \"1 in 1.000\", \"5-10%\" and \"<1%\" are errors too. \"2,5%\" is read as 2.5%, with a note. 0%, 100%, or from 0.0000001% to 99.9999999%. At most 100 characters.";
const SENSITIVITY: &str = "Sensitivity or true positive rate: the share of people WITH the condition who test positive, such as \"80%\" or \"0.8\". 100% minus the false negative rate. Written like prior, but not as odds.";
const SPECIFICITY: &str = "Specificity or true negative rate: the share of people WITHOUT the condition who test negative, such as \"90%\". It is 100% minus the false positive rate; do not swap them. Enter specificity or false_positive_rate; if both are given, they must add up to 100%. Written like prior, but not as odds.";
const FALSE_POSITIVE_RATE: &str = "Instead of specificity: the share of people WITHOUT the condition who test positive anyway, such as \"9.6%\". It is 100% minus the specificity. It is not the share of positive results that are wrong. Written like prior, but not as odds.";
const RESULTS: &str = "Optional, with sensitivity: the results of a repeated test in order, such as \"++-\" or \"positive, negative\". Up to 20. They are combined as if they were independent for people with and for people without the condition. That is an assumption: repeating the same test often repeats the same error. Without it, the result shows one positive and one negative test.";
const LIKELIHOOD_RATIO: &str = "Instead of sensitivity and specificity: how many times more probable the evidence is if the condition or hypothesis is true than if it is false, such as \"8.3\" or \"0.8/0.096\". After a negative result, use the negative likelihood ratio. Up to 20 ratios separated by semicolons, such as \"8.3; 18; 3.5\", are multiplied as if the pieces of evidence were independent. Each is 0, or from 0.000000001 to 1000000000. \"1,500\" and percentages are errors; \"1,5\" is read as 1.5, with a note. At most 500 characters. In every text field, \"none\" counts as empty.";
const HYPOTHESES: &str = "For 2 to 50 hypotheses of which exactly one is true: one per line (or separated by semicolons) as name, prior, likelihood, such as \"Machine A, 20%, 5%\\nMachine B, 30%, 3%\\nMachine C, 50%, 1%\". The likelihood is the probability of the evidence if that hypothesis is true; likelihoods need not add up to 100%, priors must. Values are written like prior; likelihoods not as odds, and they can be as small as 1e-100. Use percent signs for all values of a column or for none. \"1\" is read as 100%, with a note, only if another value of the column is a plain number between 0 and 1. With decimal commas, separate name, prior and likelihood with semicolons. Names must differ and have at most 60 characters. At most 10000 characters in all. Leave the other fields empty.";
const NORMALIZE: &str = "Only for hypotheses. If the priors do not add up to 100%: false (default) gives an error, true divides them by their sum, with a note. Rounding of up to 0.1 percentage points, such as 3 x 33.3%, is always scaled, with a note.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("prior").describe(PRIOR))
        .param(Param::string("sensitivity").describe(SENSITIVITY))
        .param(Param::string("specificity").describe(SPECIFICITY))
        .param(Param::string("false_positive_rate").describe(FALSE_POSITIVE_RATE))
        .param(Param::string("results").describe(RESULTS))
        .param(Param::string("likelihood_ratio").describe(LIKELIHOOD_RATIO))
        .param(Param::string("hypotheses").describe(HYPOTHESES))
        .param(Param::boolean("normalize").default(false).describe(NORMALIZE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct BayesCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/bayes-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Compute posterior probabilities with Bayes' theorem, with natural frequencies and a tree",
    skill(
        description = "Compute posterior probabilities with Bayes' theorem. Three forms: (1) a test: prior, sensitivity, and specificity or false_positive_rate give the probability of the condition after a positive and after a negative result, or after several results; (2) prior and likelihood_ratio; (3) hypotheses, a list with priors and likelihoods. Every form returns form (test, odds or hypotheses), answer (text), read_as (how the input was read), tree (a text tree; for a test and for hypotheses with whole numbers of 10,000 people or cases, or more if a group would be below 5) and notes: read them, they name assumptions, unclear input and swapped values. Probabilities are numbers from 0 to 1. A test also returns posterior_if_positive (positive predictive value) and posterior_if_negative (probability of the condition in spite of a negative result; 1 minus the negative predictive value), each null if that result cannot occur; probability_of_positive; likelihood_ratio_positive and likelihood_ratio_negative (null if they divide by 0); natural_frequencies; and with results posterior_after_results and steps. Odds also returns prior_odds, posterior, posterior_odds (odds are null at 100%) and steps. Hypotheses also returns most_probable, probability_of_evidence and the posterior of each hypothesis. It is arithmetic, not medical advice. For normal, binomial and other distributions use probability-calc.",
        parameters = schema_json()
    ),
)]
impl BayesCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "bayes-calc", run) {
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
                "prior": { "type": "string", "description": PRIOR },
                "sensitivity": { "type": "string", "description": SENSITIVITY },
                "specificity": { "type": "string", "description": SPECIFICITY },
                "false_positive_rate": { "type": "string", "description": FALSE_POSITIVE_RATE },
                "results": { "type": "string", "description": RESULTS },
                "likelihood_ratio": { "type": "string", "description": LIKELIHOOD_RATIO },
                "hypotheses": { "type": "string", "description": HYPOTHESES },
                "normalize": { "type": "boolean", "default": false, "description": NORMALIZE }
            },
            "additionalProperties": false
        });
        let mut derived: Value = serde_json::from_str(&schema_json()).unwrap();
        // Nothing is required; an empty list says the same.
        if derived["required"] == json!([]) {
            derived.as_object_mut().unwrap().remove("required");
        }
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "bayes-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    fn near(value: &Value, expected: f64) {
        assert!((value.as_f64().unwrap() - expected).abs() < 1e-11, "{value} is not {expected}");
    }

    /// Wikipedia, "Bayes' theorem", revision 1157496542: 45/235 for the drug test, 5/24 for machine C.
    #[test]
    fn response() {
        let r = call(json!({ "prior": 0.05, "sensitivity": 0.9, "specificity": "80%", "likelihood_ratio": null })).unwrap();
        near(&r["posterior_if_positive"], 45.0 / 235.0);
        assert_eq!((&r["form"], &r["false_positive_rate"], &r["natural_frequencies"]["true_positives"]), (&json!("test"), &json!(0.2), &json!(450.0)));
        assert!(r.get("steps").is_none());
        let r = call(json!({ "hypotheses": "Machine A, 20%, 5%\nMachine B, 30%, 3%\nMachine C, 50%, 1%" })).unwrap();
        near(&r["hypotheses"][2]["posterior"], 5.0 / 24.0);
        assert_eq!((&r["most_probable"], &r["probability_of_evidence"]), (&json!(["Machine A"]), &json!(0.024)));
        // 40% and LR 2 give 57% (Wikipedia, "Likelihood ratios in diagnostic testing"); exactly 4/7.
        let r = call(json!({ "prior": "40%", "likelihood_ratio": 2 })).unwrap();
        near(&r["posterior"], 4.0 / 7.0);
        assert_eq!(call(json!({ "prior": "100%", "likelihood_ratio": 2 })).unwrap()["posterior_odds"], Value::Null);
        let r = call(json!({ "prior": "1%", "sensitivity": "0%", "specificity": "100%" })).unwrap();
        assert_eq!((&r["posterior_if_positive"], &r["likelihood_ratio_positive"]), (&Value::Null, &Value::Null));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MIN_PROB, core::MIN_LIKELIHOOD, core::MIN_RATIO, core::MAX_RATIO), (100, 1e-9, 1e-100, 1e-9, 1e9));
        assert_eq!((core::MAX_STEPS, core::MAX_ROWS, core::MAX_NAME_CHARS, core::MAX_TABLE_CHARS, core::SUM_TOLERANCE), (20, 50, 60, 10_000, 0.001));
        for (prior, p) in [("1%", 0.01), ("0.01", 0.01), ("1 in 100", 0.01), ("1/100", 0.01), ("5 per 1,000", 0.005), ("odds 1:4", 0.2), ("4:1 against", 0.2), ("2,5%", 0.025), ("0.0000001%", 1e-9)] {
            near(&call(json!({ "prior": prior, "likelihood_ratio": 1 })).unwrap()["prior"], p);
        }
        for prior in ["5", "80", "1", "1:4", "1,234%", "1 in 1.000", "5-10%", "<1%"] {
            assert!(call(json!({ "prior": prior, "likelihood_ratio": 1 })).is_err(), "{prior}");
        }
        for (lr, is_possible) in [("8.3", true), ("0.8/0.096", true), ("8.3; 18; 3.5", true), ("1,5", true), ("0", true), ("1,500", false), ("80%", false)] {
            assert_eq!(call(json!({ "prior": "1%", "likelihood_ratio": lr })).is_ok(), is_possible, "{lr}");
        }
        for results in ["++-", "positive, negative"] {
            assert!(call(json!({ "prior": "1%", "sensitivity": "80%", "specificity": "90%", "results": results })).unwrap()["posterior_after_results"].is_number());
        }
        let two = "A, 40%, 5%; B, 50%, 1%";
        assert!(call(json!({ "hypotheses": two })).is_err());
        assert!(call(json!({ "hypotheses": two, "normalize": true })).is_ok());
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "Nothing to calculate"),
            (json!({ "prior": 1, "sensitivity": 0.8, "specificity": 0.9 }), "can mean 1% or 100%"),
            (json!({ "prior": 0.01, "sensitivity": 80, "specificity": 90 }), "sensitivity: \"80\" has no percent sign"),
            (json!({ "hypotheses": [["A", 0.5, 0.5]] }), "one text with a line for each hypothesis"),
            (json!({ "prevalence": "1%" }), "unknown field `prevalence`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
