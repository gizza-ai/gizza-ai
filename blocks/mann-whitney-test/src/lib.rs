//! gizza-ai/mann-whitney-test: the Mann-Whitney U test for two independent samples. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_mann_whitney_test_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "numbers")]
    data: String,
    #[serde(deserialize_with = "numbers")]
    data2: String,
    #[serde(deserialize_with = "text")]
    alternative: String,
    #[serde(deserialize_with = "text")]
    method: String,
    #[serde(deserialize_with = "text")]
    continuity: String,
    #[serde(deserialize_with = "text")]
    alpha: String,
    #[serde(deserialize_with = "text")]
    layout: String,
    #[serde(deserialize_with = "text")]
    comma: String,
}

fn scalar(v: &Value) -> Option<String> {
    match v {
        Value::Null => Some(String::new()),
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// Numbers and text alike; the core checks them.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    scalar(&Value::deserialize(d)?).ok_or_else(|| serde::de::Error::custom("alternative, method, continuity, alpha, layout and comma must be a single value"))
}

/// Agents sometimes send a real list, or a list of two lists, instead of text.
fn numbers<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let list = |v: &Value| -> Option<String> {
        let all: Option<Vec<String>> = v.as_array()?.iter().map(|i| if i.is_null() { Some("null".into()) } else { scalar(i) }).collect();
        all.map(|a| a.join(", "))
    };
    let v = Value::deserialize(d)?;
    let nested = || v.as_array()?.iter().map(list).collect::<Option<Vec<_>>>().map(|rows| rows.join("\n"));
    scalar(&v).or_else(|| list(&v)).or_else(nested).ok_or_else(|| serde::de::Error::custom("data and data2 must be text with numbers, such as \"5.1, 6.2, 4.8\""))
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    core::test(&core::Input {
        data: &a.data,
        data2: &a.data2,
        alternative: &a.alternative,
        method: &a.method,
        continuity: &a.continuity,
        alpha: &a.alpha,
        layout: &a.layout,
        comma: &a.comma,
    })
    .map_err(SkillError::InvalidArgs)
}

const DATA: &str = "The first sample, with the second one in data2: \"5.1, 6.2, 4.8\". Or both samples here, in one of three forms. Two lines, with or without names: \"Control: 5.1, 6.2, 4.8\", new line, \"Treated: 7.3, 6.9\". Two columns, with or without a line of names, of equal or unequal length; an empty cell is left out, not counted as zero. Or a group and one value on each line: \"A,5.1\". The sample that comes first is the first sample. From 2 to 5000 raw numbers per sample, at most 200000 characters per field. Separate numbers with commas, semicolons, tabs, spaces or new lines. Write a decimal point and no thousands separators; decimal commas are read if semicolons or tabs separate the cells (5,1;6,2), otherwise see comma. Three or more groups, NA, percent signs and units are errors. The samples must be independent: before and after values of the same people need the Wilcoxon signed-rank test, which this tool does not have.";
const DATA2: &str = "The second sample, if data has only the first: numbers in any of the separators above, on one or more lines, perhaps with a name in front (\"Treated: 7.3, 6.9\"). Same limits as data; the sizes can differ. Leave it empty, or write none, if data has both samples.";
const ALTERNATIVE: &str = "two_sided (default): one sample tends to have larger values, whichever it is. less: the first sample tends to have smaller values. greater: the first sample tends to have larger values. Same meaning as in SciPy and R. Choose a side before you look at the data.";
const METHOD: &str = "How the p-value is calculated. auto (default), as in SciPy: exact if there are no ties and at least one sample has 8 values or fewer, otherwise asymptotic. exact: the exact distribution of U, also with ties, which are then counted as in R 4.6 (twice the smaller tail if two-sided); only if one sample has at most 100 values and n1 x n2 is at most 40000. asymptotic: the normal approximation with tie correction. R chooses exact if both samples have fewer than 50 values, so set exact to compare with R.";
const CONTINUITY: &str = "Continuity correction of 0.5 in the normal approximation; default true, as in SciPy and R. It changes z and the asymptotic p-value, not an exact one.";
const ALPHA: &str = "Significance level for the conclusion, from 0.0001 to 0.5; default 0.05. The result is called significant if the p-value is at or below it. It does not change U or the p-value.";
const LAYOUT: &str = "How to read two samples in data; not used with data2. auto (default): found from the text, with an error if two readings fit, such as two lines with two numbers, or a column of 1 and 2 that can be group codes. lines: one sample per line. columns: one sample per column. groups: a group and a value on each line, also if the groups are numbers (1,23 is the value 23 in group 1).";
const COMMA: &str = "What a comma between two digits means. auto (default): a separator in 1,2,3; the decimal mark if semicolons or tabs separate the cells; an error if it is unclear, such as \"1,5 2,5\" or 1,500;2,300. decimal: 1,5 is 1.5, and a comma followed by a space separates. separator: 1,5 is 1 and 5.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("data").required().describe(DATA))
        .param(Param::string("data2").describe(DATA2))
        .param(Param::enumv("alternative", ["two_sided", "less", "greater"]).default("two_sided").describe(ALTERNATIVE))
        .param(Param::enumv("method", ["auto", "exact", "asymptotic"]).default("auto").describe(METHOD))
        .param(Param::boolean("continuity").default(true).describe(CONTINUITY))
        .param(Param::number("alpha").default(core::ALPHA).min(core::MIN_ALPHA).max(core::MAX_ALPHA).describe(ALPHA))
        .param(Param::enumv("layout", ["auto", "lines", "columns", "groups"]).default("auto").describe(LAYOUT))
        .param(Param::enumv("comma", ["auto", "decimal", "separator"]).default("auto").describe(COMMA))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct MannWhitneyTest;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/mann-whitney-test",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Mann-Whitney U test (Wilcoxon rank-sum) for two independent samples, with exact p-values",
    skill(
        description = "Mann-Whitney U test, also called the Wilcoxon rank-sum test: do the values of one of two independent samples tend to be larger? It uses ranks, so the data need not be normally distributed. Returns text (the full report), u1 (U of the first sample: SciPy's statistic, W in R), u2, u_min (the smaller one, for tables in textbooks), p_value, method (exact or asymptotic) and method_detail (with the corrections used), alternative, alpha, significant, conclusion, z and p_asymptotic (the normal approximation, given in every case; z is null if all values are equal), rank_biserial ((u1 - u2) / (n1 x n2), above 0 if the first sample tends to be larger), probability_larger (share of pairs in which the first sample has the larger value, ties count half), tied_values, samples (name, n, median, rank_sum, mean_rank, u: check that the numbers were read correctly), layout (how data was read), ranks (only for up to 50 values in total) and notes. Read the notes: they warn about paired data, unclear input and samples that are too small to be significant. A p-value above alpha does not prove that the samples are the same. Not for paired data (Wilcoxon signed-rank test) or for three or more groups (Kruskal-Wallis test); this tool has neither, and no confidence intervals. To compare means use t-test-calculator or anova; to compare whole distributions use kolmogorov-smirnov-test.",
        parameters = schema_json()
    ),
)]
impl MannWhitneyTest {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "mann-whitney-test", run) {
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
                "data2": { "type": "string", "description": DATA2 },
                "alternative": { "type": "string", "enum": ["two_sided", "less", "greater"], "default": "two_sided", "description": ALTERNATIVE },
                "method": { "type": "string", "enum": ["auto", "exact", "asymptotic"], "default": "auto", "description": METHOD },
                "continuity": { "type": "boolean", "default": true, "description": CONTINUITY },
                "alpha": { "type": "number", "default": 0.05, "minimum": 0.0001, "maximum": 0.5, "description": ALPHA },
                "layout": { "type": "string", "enum": ["auto", "lines", "columns", "groups"], "default": "auto", "description": LAYOUT },
                "comma": { "type": "string", "enum": ["auto", "decimal", "separator"], "default": "auto", "description": COMMA }
            },
            "required": ["data"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "mann-whitney-test", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // U and p: scipy.stats.mannwhitneyu 1.18.1. The ranks can be counted by hand.
        let mut got = call(json!({ "data": "A: 1, 4\nB: 2, 3, 3" })).unwrap();
        let text = got.as_object_mut().unwrap().remove("text").unwrap();
        assert!(text.as_str().unwrap().starts_with("U = 3, p = 1 (two-sided; normal approximation"));
        assert_eq!(
            got,
            json!({
                "u1": 3.0, "u2": 3.0, "u_min": 3.0, "p_value": 1.0, "method": "asymptotic",
                "method_detail": "normal approximation, with tie correction and a continuity correction of 0.5",
                "alternative": "two_sided", "alpha": 0.05, "significant": false,
                "conclusion": "Not significant at alpha = 0.05: no clear difference between A and B was found. This does not show that they are the same.",
                "z": 0.0, "p_asymptotic": 1.0, "continuity": true, "rank_biserial": 0.0, "probability_larger": 0.5, "tied_values": 2,
                "samples": [
                    { "name": "A", "n": 2, "median": 2.5, "rank_sum": 6.0, "mean_rank": 3.0, "u": 3.0 },
                    { "name": "B", "n": 3, "median": 3.0, "rank_sum": 9.0, "mean_rank": 3.0, "u": 3.0 }
                ],
                "layout": "lines",
                "ranks": [
                    { "sample": "A", "value": 1.0, "rank": 1.0 }, { "sample": "A", "value": 4.0, "rank": 5.0 },
                    { "sample": "B", "value": 2.0, "rank": 2.0 }, { "sample": "B", "value": 3.0, "rank": 3.5 }, { "sample": "B", "value": 3.0, "rank": 3.5 }
                ],
                "notes": ["With ties and a sample this small the normal approximation is rough. Set method to exact for an exact p-value that counts the ties, as R 4.6 gives it."]
            })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        assert!(DATA.contains(&format!("From {} to {} raw numbers per sample, at most {} characters per field", core::MIN_VALUES, core::MAX_VALUES, core::MAX_CHARS)));
        assert!(METHOD.contains(&format!("has {} values or fewer", core::SMALL)));
        assert!(METHOD.contains(&format!("at most {}", core::MAX_EXACT_PAIRS)));
        assert!(METHOD.contains(&format!("one sample has at most {} values", core::MAX_EXACT_SMALLER)));
        assert!(call(json!({ "data": "1 2 3\n4 5 6", "data2": "none" })).is_ok());
        for ok in ["Control: 5.1, 6.2, 4.8\nTreated: 7.3, 6.9", "5.1\t6.2\n4.8\t\n5\t6", "A,5.1\nA,6\nB,7\nB,7.5", "5,1;6,2\n5,3;6,4\n5,5;6,6"] {
            assert!(call(json!({ "data": ok })).is_ok(), "{ok}");
        }
        for wrong in ["A,1\nB,2\nC,3", "NA, 2, 3\n4, 5, 6", "5%, 6%, 7%\n8%, 9%, 9%", "5 kg, 6 kg, 7 kg\n1, 2, 3", "1 2\n3 4", "1,5 2,5 3,5\n1,5 2,5 4,5", "1,500;2,300\n1,600;2,400\n1,700;2,500"] {
            assert!(call(json!({ "data": wrong })).is_err(), "{wrong}");
        }
        assert_eq!(call(json!({ "data": "1,23\n1,25\n2,30\n2,31", "layout": "groups" })).unwrap()["samples"][0]["median"], 24.0);
    }

    #[test]
    fn lists_and_other_types() {
        let p = |v: Value| call(v).unwrap()["p_value"].clone();
        let expected = p(json!({ "data": "1,2,3,4,5", "data2": "6,7,8,9,10" }));
        assert_eq!(p(json!({ "data": [1, 2, 3, 4, 5], "data2": ["6", "7", 8, 9.0, 10] })), expected);
        assert_eq!(p(json!({ "data": [[1, 2, 3, 4, 5], [6, 7, 8, 9, 10]], "data2": null })), expected);
        // SciPy 1.18.1: the asymptotic value, without continuity correction.
        let z = call(json!({ "data": "19,22,16,29,24", "data2": "20,11,17,12", "method": "asymptotic", "continuity": false, "alpha": "0.1" })).unwrap();
        assert_eq!(z["p_value"], 0.0864107329737);
        assert_eq!(z["significant"], true);
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({})).unwrap_err().contains("Enter two samples"));
        assert!(call(json!({ "data": [1, null, 3], "data2": [1, 2] })).unwrap_err().contains("Leave missing values out"));
        assert!(call(json!({ "data": { "a": [1, 2] } })).unwrap_err().contains("must be text with numbers"));
        assert!(call(json!({ "data": "1 2", "data2": "3 4", "paired": true })).unwrap_err().contains("unknown field `paired`"));
        assert!(call(json!({ "data": "1 2", "data2": "3 4", "alternative": "larger" })).unwrap_err().contains("two_sided or less or greater"));
    }
}
