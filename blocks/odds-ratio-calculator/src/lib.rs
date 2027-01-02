//! gizza-ai/odds-ratio-calculator: odds ratio, relative risk, risk difference and number
//! needed from a 2x2 table. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_odds_ratio_calculator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    table: String,
    #[serde(default)]
    groups_in: Option<String>,
    #[serde(default, deserialize_with = "percent")]
    confidence: Option<f64>,
}

/// 95, and also the texts "95" and "95%".
fn percent<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    let value = Value::deserialize(d)?;
    let number = match &value {
        Value::Null => return Ok(None),
        Value::Number(n) => n.as_f64(),
        Value::String(s) => {
            let t = s.trim();
            let t = t.strip_suffix('%').unwrap_or(t).trim_end();
            t.parse().ok().filter(|_| t.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
        }
        _ => None,
    };
    number.map(Some).ok_or_else(|| serde::de::Error::custom(format!("confidence must be a number in percent, such as 95, and not {value}")))
}

/// Agents often send [[20, 80], [10, 90]] instead of text.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let cell = |v: &Value| match v {
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) if !s.contains(['\n', '\t']) => Some(s.clone()),
        _ => None,
    };
    let line = |v: &Value| match v {
        Value::Array(row) => row.iter().map(cell).collect::<Option<Vec<_>>>().map(|r| r.join("\t")),
        Value::String(s) => Some(s.clone()),
        _ => None,
    };
    let rows = match Value::deserialize(d)? {
        Value::String(s) => Some(s),
        Value::Null => Some(String::new()),
        Value::Array(rows) => rows.iter().map(line).collect::<Option<Vec<_>>>().map(|r| r.join("\n")),
        _ => None,
    };
    rows.ok_or_else(|| serde::de::Error::custom("table must be text, such as \"Treated: 20/100\\nControl: 10/100\""))
}

fn run(a: Args) -> Result<core::Analysis, SkillError> {
    core::calculate(&a.table, a.groups_in.as_deref().unwrap_or_default(), a.confidence.unwrap_or(core::DEFAULT_CONFIDENCE)).map_err(SkillError::InvalidArgs)
}

const TABLE: &str = "Counts of two groups, one group per line, group 1 first. All ratios are group 1 ÷ group 2, so put the reference or control group second. Clearest form: events/total with a name, \"Treated: 20/100\\nControl: 10/100\"; a semicolon instead of the line break works too. \"20/100\" and \"20 of 100\" are events of total. \"20 80\" (with a space, comma, tab, semicolon or | between) is events and non-events, and read_as says so. A third number that is the sum of the other two is read as the total, and a third line with the sums as the totals of the groups. A first line with headings is fine, if it says what the numbers are: \"group,events,total\" (also N, At risk, Number of patients) makes the second number the total; \"group,events,no events\", \"Died, Survived\" and \"Relapse, No relapse\" are events and non-events, in this order. Other pairs of headings are an error, and so is \"Y, N\". Names: put a colon after a name that ends with a number (\"Dose 50: 20 80\"). Whole counts from 0 to 1,000,000,000, best without separators; \"1,500\" is read as 1500 with a note if it is clear, otherwise it is an error. Percentages, proportions, averages and person-years are refused, and so are more than two groups; only a percentage in brackets that fits its fraction, \"20/100 (20%)\", is left out with a note. If the second number is the same in both lines without a heading (\"20 100\\n10 100\"), it is an error, because it looks like a total: write 20/100. At most 2000 characters.";
const GROUPS_IN: &str = "Where the groups are in the table. rows (default): one line per group. columns: one column per group, and the first line of counts holds the events, the second the non-events (or the totals, if it is called Total), such as \",Treated,Control\\nEvent,20,10\\nNo event,80,90\". The relative risk of a table that is read the wrong way round is wrong, so names that show the other direction, such as a line called Event or Infected or a column called Treated, are an error, and so are most names that leave it open; otherwise a note says what was taken for the groups. Outcomes in the lines and groups in the columns need columns.";
const CONFIDENCE: &str = "Confidence level of the intervals in percent, 50 to 99.99. Default 95. Write 95, not 0.95. The comparison of the results uses 1 minus this level, so 0.05 for 95.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("table").required().describe(TABLE))
        .param(Param::enumv("groups_in", core::LAYOUTS).default("rows").describe(GROUPS_IN))
        .param(Param::number("confidence").default(core::DEFAULT_CONFIDENCE).min(core::MIN_CONFIDENCE).max(core::MAX_CONFIDENCE).describe(CONFIDENCE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct OddsRatioCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/odds-ratio-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Odds ratio, relative risk, risk difference and NNT of a 2x2 table, with confidence intervals",
    skill(
        description = "Compare how often an event happens in two groups, from a 2x2 table of counts. Example: {\"table\": \"Treated: 20/100\\nControl: 10/100\"}. Returns odds_ratio (Woolf's logit interval), relative_risk (Katz's log interval), both group 1 ÷ group 2, risk_difference (group 1 − group 2 as a decimal, Wald's interval, cut off at -1 and 1), each with value, low and high; number_needed (to treat or to harm: 1 ÷ |difference|; events_in_group_1 says whether group 1 has more or fewer events); fisher_p_value, chi_square and chi_square_yates, all two-sided (a p-value of 0 means below 1e-300); agreement (one sentence on whether the p-values and intervals lead to the same conclusion; they can disagree, then report all of them); groups and read_as (check that the table was read as you meant it); notes; and report (everything as text). If a zero count makes a ratio infinite, 0 or without an interval, 0.5 is added to each cell (Haldane-Anscombe): corrected is true and reason gives the ratio without it. null means not estimable, with the reason: the number needed if the interval of the risk difference includes 0, and the odds ratio if nobody or everybody had the event. In a case-control study only the odds ratio has a meaning. Statistics only, no medical advice. Not possible here: percentages instead of counts, stratified tables (Mantel-Haenszel), matched pairs (McNemar), logistic regression, exact intervals. For larger tables use chi-square-test; for conversion rates of an A/B test use ab-test-significance.",
        parameters = schema_json()
    ),
)]
impl OddsRatioCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "odds-ratio-calculator", run) {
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
                "table": { "type": "string", "description": TABLE },
                "groups_in": { "type": "string", "enum": ["rows", "columns"], "default": "rows", "description": GROUPS_IN },
                "confidence": { "type": "number", "default": 95.0, "minimum": 50, "maximum": 99.99, "description": CONFIDENCE }
            },
            "required": ["table"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "odds-ratio-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// SciPy 1.18.1: fisher_exact([[20, 80], [10, 90]]) has p = 0.07342758972137636.
    #[test]
    fn response() {
        for table in [json!("Treated: 20/100\nControl: 10/100"), json!([[20, 80], [10, 90]]), json!([["", "events", "no events"], ["A", 20, 80], ["B", 10, 90]]), json!(["20/100", "10/100"])] {
            let r = call(json!({ "table": table, "groups_in": null, "confidence": null })).unwrap();
            assert!((r["fisher_p_value"].as_f64().unwrap() - 0.07342758972137636).abs() < 1e-14);
            assert_eq!((&r["odds_ratio"]["value"], &r["relative_risk"]["value"], &r["number_needed"]["rounded_up"]), (&json!(2.25), &json!(2.0), &json!(10)));
        }
        let r = call(json!({ "table": "15/100\n10/100" })).unwrap();
        assert!(r["number_needed"]["value"].is_null() && r["number_needed"]["reason"].as_str().unwrap().contains("includes 0"));
        assert_eq!(call(json!({ "table": "5/15\n0/15" })).unwrap()["odds_ratio"]["corrected"], json!(true));
    }

    /// SciPy: relative_risk(20, 100, 10, 100).confidence_interval(0.9) starts at 1.105266819352837.
    #[test]
    fn confidence_as_text() {
        for confidence in [json!(90), json!("90"), json!("90%"), json!(" 90 % "), json!("90.0")] {
            let r = call(json!({ "table": "20/100\n10/100", "confidence": confidence, "groups_in": "ROWS" })).unwrap();
            assert!((r["relative_risk"]["low"].as_f64().unwrap() - 1.105266819352837).abs() < 1e-12, "{confidence}");
        }
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_COUNT, core::MIN_CONFIDENCE, core::MAX_CONFIDENCE, core::DEFAULT_CONFIDENCE), (2000, 1_000_000_000, 50.0, 99.99, 95.0));
        for (table, possible) in [("20/100; 10/100", true), ("20 of 100\n10 of 100", true), ("20|80\n10|90", true), ("20 80 100\n10 90 100\n30 170 200", true), ("group,events,total\nA,20,100\nB,10,100", true), ("Died, Survived\n20, 80\n10, 90", true), ("Dose 50: 20 80\nDose 10: 10 90", true), ("20 100\n10 100", false), ("20%\n10%", false)] {
            assert_eq!(call(json!({ "table": table })).is_ok(), possible, "{table}");
        }
        let columns = ",Treated,Control\nEvent,20,10\nNo event,80,90";
        assert_eq!(call(json!({ "table": columns, "groups_in": "columns" })).unwrap()["relative_risk"]["value"], json!(2.0));
        assert!(call(json!({ "table": columns })).is_err());
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "The table is empty"),
            (json!({ "table": { "a": 20 } }), "table must be text"),
            (json!({ "table": "20/100\n10/100", "alpha": 0.05 }), "unknown field `alpha`"),
            (json!({ "table": "20/100\n10/100", "confidence": 0.95 }), "Write 95 for 95%"),
            (json!({ "table": "20/100\n10/100", "groups_in": "left" }), "Use rows or columns"),
            (json!({ "table": "20/100\n10/100", "confidence": "high" }), "such as 95, and not \"high\""),
            (json!({ "table": "20/100\n10/100", "confidence": "0.95" }), "Write 95 for 95%"),
            (json!({ "table": "20/100\n10/100", "confidence": true }), "such as 95, and not true"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
