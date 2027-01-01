//! gizza-ai/http-status-explainer: what an HTTP status code means and whether to retry. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_http_status_explainer_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    query: String,
}

/// A code may arrive as the number 404; null counts as absent.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("query must be text, such as \"404\". Several codes go into one text with commas: \"404, 503\"")),
    }
}

fn run(a: Args) -> Result<core::Reply, SkillError> {
    core::lookup(&a.query).map_err(SkillError::InvalidArgs)
}

const QUERY: &str = "What to explain: a code (\"404\"), a name, also an older one (\"too many requests\", \"Payload Too Large\"), or a status line (\"HTTP/1.1 503\", \"404 Not Found\"). If number and name do not agree, the number counts and a note says so. Several at once: separate them with commas or line breaks, at most 50 entries and 5000 characters; a code that is repeated is explained once. For a list of codes without explanations: a class (\"4xx\"), a range (\"520-526\"), a vendor (\"nginx\", \"cloudflare\", \"aws\", \"shopify\"), or leave it empty for all codes. A copied response with headers works too: only its status lines are read. A word that fits several codes (\"timeout\") gives an error that names them. An entry that cannot be read gets its own error and the others are still answered; if none can be read, the call fails.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None).param(Param::string("query").describe(QUERY))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct HttpStatusExplainer;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/http-status-explainer",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Explain an HTTP status code: meaning, usual causes, headers and whether to try again",
    skill(
        description = "Explain HTTP status codes: name, meaning, usual causes, whether to send the request again, the headers that go with the code, cache rule and defining standard. Built in: the 64 codes of the IANA registry as of 2026-12-08 (registry_updated) and 30 unofficial codes of nginx, Cloudflare, AWS, Shopify, Microsoft and others. Returns answers (one per code) and, for a class, range, vendor or empty query, list (code, name, registration, retry, used_by). registration is registered, temporary, reserved (no meaning, 306 and 418), obsolete, unofficial (see used_by), unassigned (no known meaning) or invalid (600 to 999); treated_as is the code that a client must assume if it does not know this one. retry is yes (any method), if_idempotent (GET, HEAD, OPTIONS, TRACE, PUT, DELETE; POST and PATCH only if the server recognizes repeats), after_change (the same request will fail again), no, not_needed or redirect (go to the Location address); retry_advice says how. cacheable is by_default, only_if_allowed or never. Tell the user about input_notes (how unclear input was read) and also_used_for (the same number has another meaning with another vendor). The causes are the usual ones, not a diagnosis: the tool does not contact any server and does not know the reason for a particular error.",
        parameters = schema_json()
    ),
)]
impl HttpStatusExplainer {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "http-status-explainer", run) {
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
            "properties": { "query": { "type": "string", "description": QUERY } },
            "additionalProperties": false
        });
        let mut derived: Value = serde_json::from_str(&schema_json()).unwrap();
        // Nothing is required; whether that is written as an empty list does not matter.
        if derived["required"] == json!([]) {
            derived.as_object_mut().unwrap().remove("required");
        }
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "http-status-explainer", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Name, header rule, cache rule and section: RFC 9110 sections 15.1 and 15.5.6.
    #[test]
    fn response() {
        let r = call(json!({ "query": "405" })).unwrap();
        assert_eq!(r["registry_updated"], "2026-12-08");
        assert!(r.get("list").is_none());
        let a = &r["answers"][0];
        assert_eq!((&a["code"], &a["name"], &a["class"], &a["registration"]), (&json!(405), &json!("Method Not Allowed"), &json!("4xx Client Error"), &json!("registered")));
        assert_eq!((&a["retry"], &a["cacheable"]), (&json!("after_change"), &json!("by_default")));
        assert_eq!((&a["headers"][0]["name"], &a["headers"][0]["sent_in"]), (&json!("Allow"), &json!("response")));
        assert_eq!(a["reference"], json!({ "title": "RFC 9110, section 15.5.6", "url": "https://www.rfc-editor.org/rfc/rfc9110#section-15.5.6" }));
        for body in [json!({ "query": 405 }), json!({ "query": "Method not allowed" })] {
            assert_eq!(call(body).unwrap()["answers"][0]["code"], 405);
        }
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_ENTRIES, core::MAX_CHARS, core::REGISTRY_UPDATED), (50, 5000, "2026-12-08"));
        for body in [json!({}), json!({ "query": "" }), json!({ "query": null })] {
            let r = call(body).unwrap();
            let list = r["list"].as_array().unwrap();
            let unofficial = list.iter().filter(|i| i["registration"] == "unofficial").count();
            assert_eq!((list.len() - unofficial, unofficial), (64, 30));
            assert!(r.get("answers").is_none());
            assert!(list.iter().all(|i| (i["registration"] == "unofficial") == i.get("used_by").is_some()));
        }
        let reserved: Vec<Value> = call(json!({})).unwrap()["list"].as_array().unwrap().iter().filter(|i| i["registration"] == "reserved").map(|i| i["code"].clone()).collect();
        assert_eq!(reserved, [306, 418]);
        let r = call(json!({ "query": "HTTP/1.1 503, Payload Too Large, too many requests, 599-600, 700, 471" })).unwrap();
        let found: Vec<&Value> = r["answers"].as_array().unwrap().iter().map(|a| &a["code"]).collect();
        assert_eq!(found, [503, 413, 429, 700, 471]);
        assert_eq!((&r["answers"][0]["retry"], &r["answers"][3]["registration"], &r["answers"][4]["treated_as"]["code"]), (&json!("if_idempotent"), &json!("invalid"), &json!(400)));
        for vendor in ["nginx", "cloudflare", "aws", "shopify"] {
            assert!(call(json!({ "query": vendor })).unwrap()["list"].as_array().unwrap().len() > 2, "{vendor}");
        }
    }

    /// The slowest inputs that are accepted; the file is also the list for the time limit check.
    /// Expected: 404 is "Not Found" (RFC 9110 section 15.5.5), "Legal Reasons" occurs only in the
    /// name of 451 (IANA registry; RFC 7725 section 3). The other 49 entries are not in the registry.
    #[test]
    fn slowest_inputs_are_accepted() {
        let inputs: Vec<Value> = serde_json::from_str(include_str!("../core/src/testdata/worst.json")).unwrap();
        let expected = [(404, "Not Found", 49), (404, "Not Found", 49), (404, "Not Found", 49), (404, "Not Found", 0), (451, "Unavailable For Legal Reasons", 0)];
        assert_eq!(inputs.len(), expected.len());
        for (i, (input, (code, name, unreadable))) in inputs.into_iter().zip(expected).enumerate() {
            let r = call(input).unwrap_or_else(|e| panic!("input {i} is refused: {e}"));
            let answers = r["answers"].as_array().unwrap();
            assert_eq!((&answers[0]["code"], &answers[0]["name"]), (&json!(code), &json!(name)), "input {i}");
            assert_eq!(answers.len(), 1 + unreadable, "input {i}");
            assert!(answers[1..].iter().all(|a| a.get("error").is_some() && a.get("code").is_none()), "input {i}");
        }
    }

    /// The rejected input of the review: 50 entries, none a name in the IANA registry, so the call
    /// fails. With one real code among them it is answered.
    #[test]
    fn only_unreadable_entries_are_refused() {
        let entry = |i: u8| format!("requst entity tooo larje valeus of thingz unknwon names heer abcdefgh{}", char::from(b'a' + i % 26));
        let entries: Vec<String> = (0..50).map(entry).collect();
        let error = call(json!({ "query": entries.join(",") })).unwrap_err();
        assert!(error.contains("is not a known name"), "{error}");
        let r = call(json!({ "query": format!("404,{}", entries[1..].join(",")) })).unwrap();
        assert_eq!((&r["answers"][0]["name"], r["answers"].as_array().unwrap().len()), (&json!("Not Found"), 50));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({ "query": [404] }), "with commas"),
            (json!({ "code": 404 }), "unknown field `code`"),
            (json!({ "query": "timeout" }), "408 Request Timeout"),
            (json!({ "query": -404 }), "negative"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
