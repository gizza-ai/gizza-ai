//! gizza-ai/chmod-calculator: Unix file permissions in octal and letters. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_chmod_calculator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    mode: String,
    #[serde(deserialize_with = "text")]
    change: String,
    #[serde(deserialize_with = "text")]
    file_type: String,
    #[serde(deserialize_with = "text")]
    umask: String,
}

/// Text, or a JSON number: 755 is read by its digits.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s),
        // 755.0 is written as 755.
        Value::Number(n) => Ok(n.as_i64().map_or_else(|| n.as_f64().unwrap_or(f64::NAN).to_string(), |i| i.to_string())),
        _ => Err(serde::de::Error::custom("mode, change, file_type and umask must be text, such as \"755\"")),
    }
}

fn run(a: Args) -> Result<core::Permissions, SkillError> {
    core::convert(&core::Input { mode: &a.mode, change: &a.change, file_type: &a.file_type, umask: &a.umask }).map_err(SkillError::InvalidArgs)
}

const MODE: &str = "The permissions, or the starting permissions if change is set. Send text. Octal: \"754\", \"0754\", \"4755\" or \"0o754\"; one or two digits get zeros in front as in chmod, so \"75\" is 075, not 750. Letters: \"rwxr-xr--\" (nine), or ten characters as in ls, \"-rwxr-xr--\", where the first one is the file type; one line of ls -l may be pasted. st_mode with the file type: \"100644\". Symbolic if it sets u, g and o completely: \"u=rwx,g=rx,o=r\". Always read as octal: a decimal number such as 493 (octal 755) is an error if it has an 8 or 9, and otherwise wrong, so convert it first. Errors: thousands separators, several modes, hexadecimal, binary. At most 1000 characters, or 200 in the symbolic form.";
const CHANGE: &str = "Optional change to apply to mode, as chmod takes it: \"u+x,go-w\", \"a=rX\", \"g=u\", \"+x\" or an octal mode \"755\". Clauses are separated by commas and applied in order: classes u (owner), g (group), o (others) or a (all), then +, - or =, then r, w, x, X (execute only for a directory or if some execute bit is set at that moment), s (setuid, setgid) or t (sticky). A clause without a class, such as \"+w\", is filtered by umask, so it is not the same as \"a+w\". \"g=r-x\" sets r and then removes x; write \"g=rx\". At most 200 characters.";
const FILE_TYPE: &str = "auto (default), file or directory. auto takes the type from an ls string or st_mode, and otherwise calculates for a file, with a note if a directory gives another result. It matters for X, for setuid and setgid (GNU chmod keeps them on a directory unless the change names them), and for what each bit means.";
const UMASK: &str = "Umask in octal, \"000\" to \"777\", only used for clauses without u, g, o or a, such as \"+w\". If it is missing, 022 is assumed and a note says so.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("mode").required().describe(MODE))
        .param(Param::string("change").describe(CHANGE))
        .param(Param::enumv("file_type", core::FILE_TYPES).default("auto").describe(FILE_TYPE))
        .param(Param::string("umask").describe(UMASK))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct ChmodCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/chmod-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert Unix file permissions between octal (754) and rwxr-xr--, explain each bit and apply changes such as u+x,go-w",
    skill(
        description = "Convert Unix file permissions between octal (754) and letters (rwxr-xr--), including setuid, setgid and sticky, explain every bit, and calculate what a chmod change such as u+x,go-w makes of a starting mode. Follows POSIX and GNU coreutils; it calculates only and touches no files. Returns octal, octal_four_digits, symbolic, ls (ten characters as in ls -l), assignment (u=rwx,g=rx,o=r), command, file_type, change (from_octal, from_symbolic and one step per action, if change is set), classes (digit, sum and letters for owner, group, others), bits (all twelve, each with set and meaning) and notes. The main values are those after the change. Read the notes: they say how unclear input was read, which umask was assumed, and what is risky.",
        parameters = schema_json()
    ),
)]
impl ChmodCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "chmod-calculator", run) {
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
                "mode": { "type": "string", "description": MODE },
                "change": { "type": "string", "description": CHANGE },
                "file_type": { "type": "string", "enum": ["auto", "file", "directory"], "default": "auto", "description": FILE_TYPE },
                "umask": { "type": "string", "description": UMASK }
            },
            "required": ["mode"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "chmod-calculator", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    fn octal(body: Value) -> String {
        call(body).unwrap()["octal"].as_str().unwrap().to_string()
    }

    #[test]
    fn response_shape() {
        let r = call(json!({ "mode": "644", "change": "u+x" })).unwrap();
        assert_eq!((&r["octal"], &r["octal_four_digits"], &r["symbolic"], &r["ls"]), (&json!("744"), &json!("0744"), &json!("rwxr--r--"), &json!("-rwxr--r--")));
        assert_eq!((&r["assignment"], &r["command"], &r["file_type"]), (&json!("u=rwx,g=r,o=r"), &json!("chmod 744 FILE"), &json!("not given")));
        assert_eq!(
            r["change"],
            json!({ "from_octal": "644", "from_symbolic": "rw-r--r--", "steps": [{ "action": "u+x", "octal": "744", "symbolic": "rwxr--r--", "effect": "adds owner execute" }] })
        );
        assert_eq!(r["classes"][0], json!({ "class": "owner", "digit": 7, "sum": "4 + 2 + 1", "letters": "rwx" }));
        assert_eq!(r["bits"].as_array().unwrap().len(), 12);
        assert_eq!((&r["bits"][3]["octal"], &r["bits"][3]["name"], &r["bits"][3]["set"]), (&json!("0400"), &json!("owner read"), &json!(true)));
        assert!(call(json!({ "mode": "644" })).unwrap().get("change").is_none());
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        for (mode, value) in [("754", "754"), ("0754", "754"), ("4755", "4755"), ("0o754", "754"), ("75", "075"), ("rwxr-xr--", "754"), ("-rwxr-xr--", "754"), ("100644", "644"), ("u=rwx,g=rx,o=r", "754")] {
            assert!(MODE.contains(&format!("\"{mode}\"")), "{mode}");
            assert_eq!(octal(json!({ "mode": mode })), value);
        }
        for change in ["u+x,go-w", "a=rX", "g=u", "+x", "755", "+w", "a+w", "g=r-x", "g=rx"] {
            assert!(CHANGE.contains(&format!("\"{change}\"")), "{change}");
            call(json!({ "mode": "644", "change": change })).unwrap();
        }
        assert_ne!(octal(json!({ "mode": "644", "change": "+w" })), octal(json!({ "mode": "644", "change": "a+w" })));
        assert_ne!(octal(json!({ "mode": "640", "change": "g=r-x" })), octal(json!({ "mode": "640", "change": "g=rx" })));
        assert!(call(json!({ "mode": "493" })).unwrap_err().contains("755 in octal"));
        assert_eq!((core::MAX_MODE_CHARS, core::MAX_CHANGE_CHARS, core::DEFAULT_UMASK), (1000, 200, 0o022));
        for umask in ["000", "777"] {
            call(json!({ "mode": "644", "change": "+w", "umask": umask })).unwrap();
        }
    }

    #[test]
    fn other_json_types_and_unknown_keys() {
        assert_eq!(octal(json!({ "mode": 755 })), "755");
        assert_eq!(octal(json!({ "mode": 755.0, "change": null })), "755");
        assert_eq!(octal(json!({ "mode": 0, "change": "+rwx", "umask": 77 })), "700");
        assert!(call(json!({ "mode": 75.5 })).unwrap_err().contains("separator"));
        assert!(call(json!({ "mode": [7, 5, 5] })).unwrap_err().contains("must be text"));
        assert!(call(json!({ "mode": "755", "octal": 1 })).unwrap_err().contains("unknown field `octal`"));
        assert!(call(json!({})).unwrap_err().contains("Enter a mode"));
    }
}
