//! gizza-ai/semver-range-parser: what does a version range of npm or Cargo mean, and which
//! versions satisfy it? Thin wrapper: the chat schema is single-sourced from descriptor(); the
//! logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_semver_range_parser_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "range")]
    range: String,
    #[serde(default, deserialize_with = "list")]
    versions: String,
    #[serde(default)]
    dialect: Option<String>,
    #[serde(default)]
    include_prerelease: Option<bool>,
}

/// A number would lose its zeros: 1.20 arrives as 1.2.
fn range<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        _ => Err(serde::de::Error::custom("range must be text, such as \"^1.2.3\"")),
    }
}

/// Agents often send a JSON list instead of text.
fn list<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let wrong = || serde::de::Error::custom("versions must be text, such as \"1.2.3, 1.3.0\"");
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Null => Ok(String::new()),
        Value::Array(items) => items.iter().map(|i| i.as_str().ok_or_else(wrong)).collect::<Result<Vec<_>, _>>().map(|v| v.join("\n")),
        _ => Err(wrong()),
    }
}

fn run(a: Args) -> Result<core::Analysis, SkillError> {
    core::analyze(&core::Input {
        range: &a.range,
        versions: &a.versions,
        dialect: a.dialect.as_deref().unwrap_or("npm"),
        include_prerelease: a.include_prerelease.unwrap_or(false),
    })
    .map_err(SkillError::InvalidArgs)
}

const RANGE: &str = "The version range. npm: \"^1.2.3\", \"~0.2\", \"1.2.x\", \">=1.2.0 <2.0.0 || 3.x\" (a space means AND, || means OR), \"1.2.3 - 2.3\" (spaces around the hyphen). An empty text means any version. Cargo: \"1.2.3\" (means ^1.2.3), \"~1.2\", \"1.2.*\", \">=1.2, <1.5\" (a comma means AND; no ||, no hyphen ranges, at most 32 comparators). Only the range, without a package name. At most 2000 characters. Ranges of Python (PEP 440), Composer, Ruby and Maven are not supported; ~> and ~= are read as npm reads them (~), with a note.";
const VERSIONS: &str = "The versions to test, separated by commas, spaces, semicolons or new lines, such as \"1.2.3, 1.3.0-beta.1, 2.0.0\". The JSON list from \"npm view <package> versions --json\" also works. At most 2000 versions and 200000 characters. Each needs three numbers: 1.2 is skipped and listed in invalid_versions, with the reason. npm also accepts v1.2.3, Cargo does not. Without versions, only the range is explained. Versions of a package are not looked up.";
const DIALECT: &str = "Whose rules to use, because the same text can mean different things. npm (default): node-semver in strict mode, as in package.json; 1.2.3 means exactly 1.2.3. cargo: the Rust crate semver, as in Cargo.toml; 1.2.3 means ^1.2.3.";
const INCLUDE_PRERELEASE: &str = "Only for npm; an error with cargo. false (default): a prerelease such as 1.3.0-beta matches only if a comparator of the same set has the same three numbers and a prerelease, as npm install does it. true: prereleases are compared like other versions (includePrerelease of node-semver).";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("range").required().describe(RANGE))
        .param(Param::string("versions").describe(VERSIONS))
        .param(Param::enumv("dialect", core::DIALECTS).default("npm").describe(DIALECT))
        .param(Param::boolean("include_prerelease").default(false).describe(INCLUDE_PRERELEASE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct SemverRangeParser;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/semver-range-parser",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Explain a semver range of npm or Cargo and test versions against it",
    skill(
        description = "Explain a semantic version range of npm (package.json) or Cargo (Cargo.toml) and test which versions satisfy it. Example: {\"range\": \"^1.2.3\", \"versions\": \"1.2.2, 1.9.0, 2.0.0\"}. Returns summary; dialect; normalized (the range as plain comparators, >=1.2.3 <2.0.0-0, the same as semver.validRange of node-semver); sets (the alternatives joined by ||, each with text, comparators, in_words and can_match); can_match (false: no version can ever satisfy the range); lowest_possible and upper_limit (null: no limit; <2.0.0-0 means below 2.0.0 and all its prereleases); satisfying_count, highest_satisfying and lowest_satisfying (of the versions given); versions in order of precedence, lowest first, each with satisfies and either set (number of the first set that matches, from 1) or reason; invalid_versions, which were skipped; and notes: read them, they say how unclear input was read. Always tell the user the dialect, because 1.2.3 means exactly 1.2.3 in npm but ^1.2.3 in Cargo. Order: semver.org 2.0.0, build metadata (+sha) is ignored. Does not fetch the versions of a package, read lock files, or support ranges of Python (PEP 440), Composer, Ruby or Maven; no tool here does.",
        parameters = schema_json()
    ),
)]
impl SemverRangeParser {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "semver-range-parser", run) {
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
                "range": { "type": "string", "description": RANGE },
                "versions": { "type": "string", "description": VERSIONS },
                "dialect": { "type": "string", "enum": ["npm", "cargo"], "default": "npm", "description": DIALECT },
                "include_prerelease": { "type": "boolean", "default": false, "description": INCLUDE_PRERELEASE }
            },
            "required": ["range"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "semver-range-parser", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// node-semver 7.8.6: validRange('^1.2.3'), and satisfies for each version.
    #[test]
    fn response() {
        let r = call(json!({ "range": "^1.2.3", "versions": "2.0.0, 1.2.2, 1.9.0, 1.2" })).unwrap();
        assert_eq!((&r["normalized"], &r["dialect"], &r["upper_limit"]), (&json!(">=1.2.3 <2.0.0-0"), &json!("npm"), &json!("<2.0.0-0")));
        assert_eq!(r["versions"], json!([
            { "version": "1.2.2", "satisfies": false, "reason": "too low for >=1.2.3" },
            { "version": "1.9.0", "satisfies": true, "set": 1 },
            { "version": "2.0.0", "satisfies": false, "reason": "too high for <2.0.0-0" }
        ]));
        assert_eq!((&r["highest_satisfying"], &r["invalid_versions"][0]["version"]), (&json!("1.9.0"), &json!("1.2")));
        assert!(r.get("report").is_none());
        let list = call(json!({ "range": "1.2.3", "versions": ["1.2.3", "1.3.0"], "dialect": "cargo", "include_prerelease": null })).unwrap();
        assert_eq!((&list["satisfying_count"], &list["normalized"]), (&json!(2), &json!(">=1.2.3, <2.0.0-0")));
        let any = call(json!({ "range": "", "versions": "1.0.0-rc.1", "include_prerelease": true })).unwrap();
        assert_eq!((&any["normalized"], &any["satisfying_count"], &any["upper_limit"]), (&json!("*"), &json!(1), &Value::Null));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_RANGE, core::MAX_VERSIONS, core::MAX_LIST), (2000, 2000, 200_000));
        for (dialect, ranges) in [
            ("npm", &["^1.2.3", "~0.2", "1.2.x", ">=1.2.0 <2.0.0 || 3.x", "1.2.3 - 2.3"][..]),
            ("cargo", &["1.2.3", "~1.2", "1.2.*", ">=1.2, <1.5"][..]),
        ] {
            for range in ranges {
                assert_eq!(call(json!({ "range": range, "dialect": dialect })).unwrap()["can_match"], json!(true), "{range}");
            }
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "missing field `range`"),
            (json!({ "range": 1.2 }), "range must be text"),
            (json!({ "range": "^1", "versions": [1.2] }), "versions must be text"),
            (json!({ "range": "^1", "version": "1.2.3" }), "unknown field `version`"),
            (json!({ "range": "^1", "dialect": "pep440" }), "Use one of: npm, cargo"),
            (json!({ "range": "^1", "dialect": "cargo", "include_prerelease": true }), "only npm has this option"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
