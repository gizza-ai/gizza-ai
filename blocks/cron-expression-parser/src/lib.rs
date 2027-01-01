//! gizza-ai/cron-expression-parser: explains a cron expression in plain English. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_cron_expression_parser_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    expression: String,
    #[serde(default)]
    clock: Option<String>,
}

#[derive(Serialize)]
struct Field {
    field: &'static str,
    written: String,
    allowed: &'static str,
    every_value: bool,
    values: Vec<u8>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    names: Vec<&'static str>,
}

#[derive(Serialize)]
struct Resp {
    description: String,
    expression: String,
    fields: Vec<Field>,
    runs_on: &'static str,
    never_runs: bool,
    warnings: Vec<String>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let e = core::explain(&a.expression, a.clock.as_deref().unwrap_or("")).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        description: e.description,
        expression: e.expression,
        fields: e
            .fields
            .into_iter()
            .map(|f| Field { field: f.name, written: f.written, allowed: f.allowed, every_value: f.every_value, values: f.values, names: f.names })
            .collect(),
        runs_on: e.day_rule.name(),
        never_runs: e.never_runs,
        warnings: e.warnings,
        notes: e.notes,
    })
}

const EXPRESSION: &str = "The cron expression. 5 fields separated by spaces: minute (0-59), hour (0-23), day of month (1-31), month (1-12 or JAN-DEC), day of week (0-7 or SUN-SAT, 0 and 7 are Sunday), such as \"0 9 * * MON-FRI\". 6 fields are read with seconds first, with a warning. Also @hourly, @daily, @midnight, @weekly, @monthly, @yearly and @annually. Fields take *, values, lists (1,15), ranges (9-17) and steps (*/15, 10-50/5), without spaces inside a field. \"5/15\" is read as 5-59/15 with a warning, because Linux cron refuses it. \"FRI-SUN\" is read as 5-7; other backwards ranges such as 22-6 are an error that shows the fix. If day of month and day of week are both set, a day that matches either one counts; if one of them starts with *, such as */2, both must match, as in Linux cron. A command after 5 fields is ignored with a warning. Not read, with an error that says why: Quartz and AWS EventBridge syntax (?, L, W, #, a year field, cron(...)), Jenkins H, ~, @reboot, @every and CRON_TZ=. One expression, at most 1000 characters.";
const CLOCK: &str = "How to write times in the description: 24h (default, 17:30) or 12h (5:30 PM).";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("expression").required().describe(EXPRESSION))
        .param(Param::enumv("clock", core::CLOCKS).default("24h").describe(CLOCK))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct CronExpressionParser;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/cron-expression-parser",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Explain a cron expression in plain English, field by field, with warnings",
    skill(
        description = "Explain what a cron expression means: a plain-English description, every field with the values it matches, and warnings about common mistakes. Use it to read or check a crontab line; use cron-next-runs to list the next run times. Returns description, expression (the fields that were read, with shortcuts expanded), fields (field, written, allowed, every_value, values in ascending order with Sunday as 0, and names for months and weekdays), runs_on (every day, day of month, day of week, either day field, or both day fields), never_runs (true for impossible dates such as February 30), warnings and notes. Read the warnings: they say how unclear input was read and where the schedule differs from what it seems to say, for example that */7 in day of month is not every 7 days, that */90 minutes is not every 90 minutes, that a set day of month and day of week run on either match, or that months without a 31st are skipped. The rules are those of Linux cron (crontab(5), cronie); other schedulers can differ. Times are in the time zone of the server that runs the job; no time zone is converted.",
        parameters = schema_json()
    ),
)]
impl CronExpressionParser {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "cron-expression-parser", run) {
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
                "expression": { "type": "string", "description": EXPRESSION },
                "clock": { "type": "string", "enum": ["24h", "12h"], "default": "24h", "description": CLOCK }
            },
            "required": ["expression"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "cron-expression-parser", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        let r = call(json!({ "expression": "30 17 1 JAN,JUL *", "clock": "12h" })).unwrap();
        assert_eq!(r["description"], "At 5:30 PM, on day 1 of the month, in January and July");
        assert_eq!(r["fields"][0], json!({ "field": "minute", "written": "30", "allowed": "0-59", "every_value": false, "values": [30] }));
        assert_eq!(
            r["fields"][3],
            json!({ "field": "month", "written": "JAN,JUL", "allowed": "1-12 or JAN-DEC", "every_value": false, "values": [1, 7], "names": ["January", "July"] })
        );
        assert_eq!((&r["runs_on"], &r["never_runs"], &r["warnings"]), (&json!("day of month"), &json!(false), &json!([])));
        assert_eq!(call(json!({ "expression": "@daily", "clock": null })).unwrap()["expression"], "0 0 * * *");
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        for e in ["0 9 * * MON-FRI", "@hourly", "@daily", "@midnight", "@weekly", "@monthly", "@yearly", "@annually", "10-50/5 9-17 1,15 * *"] {
            assert!(call(json!({ "expression": e })).is_ok(), "{e}");
        }
        for e in ["0 0 ? * *", "0 0 L * *", "0 0 1W * *", "0 0 * * 1#1", "0 0 1 1 * 2025", "cron(0 0 * * ? *)", "H 0 * * *", "~ 0 * * *", "@reboot", "@every 1h", "CRON_TZ=UTC 0 0 * * *", "0 22-6 * * *"] {
            assert!(call(json!({ "expression": e })).is_err(), "{e}");
        }
        assert!(EXPRESSION.contains(&format!("at most {} characters", core::MAX_CHARS)));
    }

    #[test]
    fn wrong_types_and_names() {
        assert!(call(json!({})).unwrap_err().contains("expression"));
        assert!(call(json!({ "expression": "* * * * *", "format": "json" })).unwrap_err().contains("unknown field `format`"));
        assert!(call(json!({ "expression": "* * * * *", "clock": "am" })).unwrap_err().contains("24h or 12h"));
    }
}
