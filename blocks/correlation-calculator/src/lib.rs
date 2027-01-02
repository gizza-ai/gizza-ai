//! gizza-ai/correlation-calculator: Pearson, Spearman and Kendall correlation of two columns,
//! with a scatter plot. Thin wrapper: the chat schema is single-sourced from descriptor(); the
//! logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{build_media_envelope, Input, Param, SkillError, SkillResultExt, ToolDescriptor};
use gizza_ai_correlation_calculator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

const MAX_OUTPUT_BYTES: usize = 2 * 1024 * 1024;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    data: String,
    #[serde(default, deserialize_with = "text")]
    x: String,
    #[serde(default, deserialize_with = "text")]
    y: String,
    #[serde(default = "usual_confidence")]
    confidence: f64,
}

fn usual_confidence() -> f64 {
    core::DEFAULT_CONFIDENCE
}

/// Agents often send [1, 2] or [[1, 2], [3, 4]] instead of text. null is a missing value.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let wrong = || serde::de::Error::custom("data, x and y must be text, such as data \"1,2\\n2,4\\n3,5\" or x \"1 2 3\"");
    let cell = |v: &Value| match v {
        Value::Null => Some("NA".to_string()),
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) if !s.contains(['\n', '\t']) => Some(s.clone()),
        _ => None,
    };
    let line = |v: &Value| match v {
        Value::Array(row) => row.iter().map(cell).collect::<Option<Vec<_>>>().map(|r| r.join("\t")),
        v => cell(v),
    };
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Array(rows) => rows.iter().map(line).collect::<Option<Vec<_>>>().map(|r| r.join("\n")).ok_or_else(wrong),
        _ => Err(wrong()),
    }
}

const DATA: &str = "Two columns of numbers, one x,y pair per line, such as \"1,2\\n2,1\\n3,4\\n4,3\". Required unless x and y are given; do not give both. Columns are separated by a comma, semicolon, tab or space. Two rows (first all x, then all y), points such as (1, 2), (2, 1) and a Markdown table work too. Needs 3 to 20,000 pairs and at most 1,000,000 characters. More than two columns are an error, so keep only the two to compare. Heading lines are left out with a note, and the last one gives the names; a heading of plain numbers, such as the years 2019 and 2020, cannot be told from data, so delete it. Rows with an empty cell, NA or a cell that is not a number (\"<5\", \"5x\") are left out as pairs, counted and listed; if that is more than half of the rows because of unreadable cells, it is an error. A unit (\"5 kg\") is fine if the same one is at every value of the column. DECIMAL COMMAS: separate the columns with a semicolon or tab, \"1,5;2,5\"; \"1,5\" alone on a line is x = 1, y = 5. \"1,500\" in a cell is 1500 or 1.5, whichever the other numbers show; if they do not show it, it is an error unless it makes no difference or the other values make thousands likely, and a note says how it was read. Best is to write plain numbers such as 1234.5. Numbers from 1e-100 to 1e100.";
const X: &str = "The x values as a list, such as \"1, 2, 3.5, 4\" or one per line. Needs y with the same number of values; the first x belongs to the first y. Use it instead of data. Separate by a comma, semicolon, space, tab or line break. Write NA for a missing value, so that the pairs stay together; an empty line between single values counts as missing too. With decimal commas put a semicolon or line break between the values: \"1,5; 2,5\". A name in front with a colon (\"Height 2020: 150, 160\") and a remark such as \" # second run\" at the end of a line are taken off. Other words or a unit only at the first or last of several values on a line (\"about 1, 2, 3\", \"1, 2, 3 cm\") are an error. Lists of unequal length are an error.";
const Y: &str = "The y values as a list, in the same order as x and with the same number of values, such as \"2, 1, 4.5, 3\".";
const CONFIDENCE: &str = "Confidence level of the interval for Pearson's r in percent, 50 to 99.99. Default 95. Write 95, not 0.95. It does not change the coefficients or p-values.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("data").describe(DATA))
        .param(Param::string("x").describe(X))
        .param(Param::string("y").describe(Y))
        .param(Param::number("confidence").default(core::DEFAULT_CONFIDENCE).min(core::MIN_CONFIDENCE).max(core::MAX_CONFIDENCE).describe(CONFIDENCE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

fn run(body: &[u8]) -> Result<Vec<u8>, SkillError> {
    let a: Args = serde_json::from_slice(body).invalid_args("correlation-calculator")?;
    let s = core::solve(&core::Input { data: &a.data, x: &a.x, y: &a.y, confidence: a.confidence }).map_err(SkillError::InvalidArgs)?;
    build_media_envelope(s.svg.as_bytes(), "image/svg+xml", "correlation-scatter-plot.svg".into(), s.report, MAX_OUTPUT_BYTES)
}

#[cfg(target_arch = "wasm32")]
struct CorrelationCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/correlation-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Pearson, Spearman and Kendall correlation of two columns, with p-values and a scatter plot",
    skill(
        description = "Calculate the correlation between two columns of numbers. Returns text and an SVG scatter plot: Pearson's r with r², its two-sided p-value (Student's t) and a confidence interval (Fisher z, 95% unless set), Spearman's rho and Kendall's tau-b with two-sided p-values, and the number of pairs. Give either data (two columns) or x and y (two lists). Equal values (ties) get average ranks for Spearman and the tau-b correction for Kendall. The text says which p is given: Spearman's comes from the t approximation, and up to 9 pairs, or if the ranks agree completely, an exact one is given too or instead; Kendall's is exact without ties up to 33 pairs (and with at most one pair out of order), otherwise a normal approximation, the same rule as in SciPy. If r changes by more than 0.1 without its most influential point, the text says so and gives r without that point: report it, because one outlier can make or break r. r measures only how close the points are to a straight line; a curve can have r near 0. A column in which all values are equal has no correlation, and this is an error and not 0. Read the notes at the end: they list the rows that were left out and how unclear commas were read. Correlation does not show a cause. Not possible here: a regression equation (use least-squares-regression), a matrix of many columns (use covariance-matrix-builder or correlation-heatmap), partial correlation, one-sided p-values, and intervals for rho and tau.",
        parameters = schema_json()
    ),
)]
impl CorrelationCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run(&body) {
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
                "x": { "type": "string", "description": X },
                "y": { "type": "string", "description": Y },
                "confidence": { "type": "number", "default": 95.0, "minimum": 50, "maximum": 99.99, "description": CONFIDENCE }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<String, String> {
        let bytes = run(body.to_string().as_bytes()).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!((&v["_for_ui"]["mime"], &v["_for_ui"]["filename"]), (&json!("image/svg+xml"), &json!("correlation-scatter-plot.svg")));
        Ok(v["_for_llm"].as_str().unwrap().to_string())
    }

    /// r = -0.5 by hand: (1,2), (2,3), (3,1) has sums of squares 2 and 2, of products -1.
    #[test]
    fn response() {
        for body in [
            json!({ "data": "1,2\n2,3\n3,1" }), json!({ "x": "1 2 3", "y": "2 3 1", "data": null }), json!({ "x": [1, 2, 3], "y": [2.0, "3", 1] }),
            json!({ "data": [[1, 2], [2, 3], [3, 1]] }), json!({ "data": [[1, 2, 3], [2, 3, 1]], "confidence": 90 }), json!({ "x": [1, 2, null, 3], "y": [2, 3, 9, 1] }),
        ] {
            assert!(call(body.clone()).unwrap().starts_with("Pearson's r = -0.5\n"), "{body}");
        }
        for (body, message) in [
            (json!({}), "Enter two columns"), (json!({ "data": [{ "x": 1 }] }), "must be text"), (json!({ "data": "1,2", "method": "pearson" }), "unknown field `method`"),
            (json!({ "data": "1,2\n2,3\n3,1", "confidence": 0.95 }), "Write 95 for 95%"),
        ] {
            assert!(call(body).unwrap_err().contains(message), "{message}");
        }
    }

    /// A misspelt name must not be ignored; the message lists the valid ones.
    #[test]
    fn names_are_case_sensitive() {
        for body in [json!({ "X": "1;2;3", "Y": "2;3;1" }), json!({ "data": "1,2\n2,3\n3,1", "Confidence": 90 })] {
            let e = call(body).unwrap_err();
            assert!(e.contains("unknown field `") && ["`data`", "`x`", "`y`", "`confidence`"].iter().all(|n| e.contains(n)), "{e}");
        }
    }

    /// Scipy 1.18.1 for the five pairs of the review: r = 0.7745966692414834.
    #[test]
    fn arrays_are_accepted() {
        assert!(call(json!({ "x": [1, 2, 3, 4, 5], "y": [2, 4, 5, 4, 5] })).unwrap().starts_with("Pearson's r = 0.774597\n"));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_PAIRS, core::MAX_CHARS, core::MIN_CONFIDENCE, core::MAX_CONFIDENCE, core::DEFAULT_CONFIDENCE), (20_000, 1_000_000, 50.0, 99.99, 95.0));
        for (data, possible) in [
            ("1,2\n2,1\n3,4\n4,3", true), ("(1, 2), (2, 1), (3, 4)", true), ("1 2 3\n2 1 4", true), ("1,2,3\n2,1,4\n3,4,1", false), ("1,2\n2,1", false), ("1;<5\n2;5x\n3;4\n4;3\n5;9\n6;1", true), ("1;<5\n2;5x\n3;4a\n4;>3\n5;9\n6;1\n7;4", false),
            ("1;5 kg\n2;6 kg\n3;1 kg", true), ("1;5 kg\n2;6 g\n3;1 kg", false), ("1,5;2,5\n1;3\n2;2", true), ("5,1\n5,2\n5,3", false),
        ] {
            assert_eq!(call(json!({ "data": data })).is_ok(), possible, "{data}");
        }
        for (x, y, possible) in [("Height 2020: 150, 160, 170 # second run", "1 2 2", true), ("about 1, 2, 3", "1 2 2", false), ("1, 2, 3 cm", "1 2 2", false), ("1, 2, 3.5, 4", "2, 1, 4.5, 3", true), ("1,5; 2,5; 3", "1 2 2", true), ("1 2 NA 3 4", "1 2 3 4 5", true), ("1 2 3", "1 2 3 4", false)] {
            assert_eq!(call(json!({ "x": x, "y": y })).is_ok(), possible, "{x}");
        }
    }

    /// The page form reads manifest.json, which scripts/sync-tool-manifest.py writes from the
    /// installed CLI. An old CLI writes old texts, so compare with the source itself.
    #[test]
    fn manifest_is_in_sync_with_the_source() {
        let manifest: Value = serde_json::from_str(include_str!("../manifest.json")).unwrap();
        let live: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(manifest["tool"]["parameters"], live, "run quick.sh, then sync-tool-manifest.py");
        assert!(include_str!("../wafer.toml").contains(&format!("\nsummary = {}\n", manifest["summary"])));
    }
}
