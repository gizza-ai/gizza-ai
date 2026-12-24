//! gizza-ai/mime-type-lookup: file extension to content type and back. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_mime_type_lookup_core as core;
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    query: String,
}

fn run(a: Args) -> Result<Vec<core::Answer>, SkillError> {
    core::lookup(&a.query).map_err(SkillError::InvalidArgs)
}

const QUERY: &str = "A file extension (\"jpg\" or \".jpg\"), a file name, path or URL (\"report.final.pdf\"; only the last extension counts, nothing is opened or fetched), or a content type (\"image/jpeg\", also with parameters: they are ignored). \"image/*\" lists every type of a group that has an extension; groups with more than 200 (application/*) are not listed. Upper and lower case are the same. Several at once: one per line, or separated by commas; at most 100 entries and 10000 characters in total. Put a file name that contains a comma, semicolon or spaces in double quotes, or it may be read as a list (a note says so). An unknown entry gets an error with suggestions; the others are still answered. If no entry is found, the whole call fails with the errors of the first five.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None).param(Param::string("query").required().describe(QUERY))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct MimeTypeLookup;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/mime-type-lookup",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Look up the MIME content type of a file extension, or the extensions of a content type",
    skill(
        description = "Look up the MIME content type (media type) for a file extension or file name, or the usual file extensions for a content type, from a built-in table of about 1,900 extensions and 3,100 types (IANA registry of 2026-12-23, mime-db, Debian). Returns a list with one item per entry: input, content_type, extension (the usual one; missing if there is none), format, iana (registered, obsolete or unregistered), and where they apply extensions, preferred_type (use this instead of the type asked for), other_types for the same extension (same_format true: another name; false: another format or use), matching_types, notes and error. Read the notes: .ts, .key, .stl and others have two meanings, and the note says which one content_type is. It goes by the name only and does not look into files, so do not use it to decide whether a file is safe.",
        parameters = schema_json()
    ),
)]
impl MimeTypeLookup {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "mime-type-lookup", run) {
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
            "properties": { "query": { "type": "string", "description": QUERY } },
            "required": ["query"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "mime-type-lookup", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Types from the MDN table "Common media types"; statuses from the IANA registry.
    #[test]
    fn response() {
        let r = call(json!({ "query": "a.PDF, image/jpg, zzz9" })).unwrap();
        assert_eq!(r[0], json!({ "input": "a.PDF", "content_type": "application/pdf", "extension": "pdf", "format": "PDF document", "iana": "registered" }));
        assert_eq!((&r[1]["extension"], &r[1]["preferred_type"], &r[1]["iana"]), (&json!("jpg"), &json!("image/jpeg"), &json!("unregistered")));
        assert!(r[2]["error"].as_str().unwrap().contains("zzz9") && r[2].get("content_type").is_none());
        let r = call(json!({ "query": ".ts" })).unwrap();
        assert_eq!(r[0]["other_types"][0], json!({ "content_type": "text/typescript", "format": "TypeScript source", "iana": "unregistered", "same_format": false }));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_ENTRIES, core::MAX_CHARS, core::MAX_LISTED), (100, 10_000, 200));
        assert_eq!(call(json!({ "query": "report.final.pdf" })).unwrap()[0]["content_type"], "application/pdf");
        assert!(call(json!({ "query": "image/*" })).unwrap()[0]["matching_types"].as_array().unwrap().len() > 80);
        assert!(call(json!({ "query": "application/*" })).unwrap()[0].get("matching_types").is_none());
        assert_eq!(call(json!({ "query": "\"a, b.pdf\"" })).unwrap().as_array().unwrap().len(), 1);
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "missing field `query`"),
            (json!({ "query": "" }), "Enter a file extension"),
            (json!({ "query": "jpg", "direction": "type" }), "unknown field `direction`"),
            (json!({ "query": "jpge" }), "Did you mean .jpeg"),
            (json!({ "query": "jpge, zzz9" }), "\"zzz9\" is not a known extension"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
