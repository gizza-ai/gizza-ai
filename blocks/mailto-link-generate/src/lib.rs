//! gizza-ai/mailto-link-generate: a mailto: link from recipients, subject and body. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_mailto_link_generate_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    to: String,
    #[serde(deserialize_with = "text")]
    cc: String,
    #[serde(deserialize_with = "text")]
    bcc: String,
    #[serde(deserialize_with = "text")]
    subject: String,
    #[serde(deserialize_with = "text")]
    body: String,
    #[serde(deserialize_with = "text")]
    link_text: String,
}

/// null counts as absent, and a subject such as 2027 may arrive as a number.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text. Several addresses go into one text with commas: \"a@example.com, b@example.com\"")),
    }
}

fn run(a: Args) -> Result<core::Link, SkillError> {
    core::generate(&core::Input { to: &a.to, cc: &a.cc, bcc: &a.bcc, subject: &a.subject, body: &a.body, link_text: &a.link_text }).map_err(SkillError::InvalidArgs)
}

const TO: &str = "Recipients as plain text, not percent-encoded, separated by commas: \"jane@example.com, bob@example.com\". Semicolons work too, with a note. May be empty: the sender then fills in the recipient. Names are accepted but left out of the link, with a note, because the standard allows only addresses; a name with a comma needs double quotes: \"Doe, Jane\" <jane@example.com>. A plus sign (jane+news@example.com) is kept. A domain such as münchen.example is written in its ASCII form (xn--...). An address that is repeated, also between to, cc and bcc, is used once, with a note. Refused: line breaks, two addresses without a comma, invalid addresses. It is not checked whether an address exists.";
const CC: &str = "Copy recipients, written like to.";
const BCC: &str = "Blind copy recipients, written like to. Not secret in a link: everyone who has the link can read them.";
const SUBJECT: &str = "Subject as plain text on one line; do not percent-encode it (\"Hello%20World\" would be shown as such, with a note). Line breaks and tabs are refused.";
const BODY: &str = "Message as plain text, not percent-encoded. Real line breaks are kept (as %0D%0A in the link); a backslash followed by n is not a line break and stays as typed, with a note. HTML tags are shown as typed, because a mailto link cannot hold formatting or attachments. Keep the link short: above 2000 characters a note warns that some browsers and email programs may cut or ignore it, and above 32000 it is an error. In a link a space takes 3 characters, a line break or an accented letter 6, an emoji 12 or more.";
const LINK_TEXT: &str = "Text to click on in the HTML and Markdown versions, on one line; HTML and Markdown signs in it are shown as typed. Default: the address if to has exactly one, otherwise \"Send email\".";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("to").describe(TO))
        .param(Param::string("cc").describe(CC))
        .param(Param::string("bcc").describe(BCC))
        .param(Param::string("subject").describe(SUBJECT))
        .param(Param::string("body").describe(BODY))
        .param(Param::string("link_text").describe(LINK_TEXT))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct MailtoLinkGenerate;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/mailto-link-generate",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Build a mailto: link with recipients, cc, bcc, subject and body, correctly encoded",
    skill(
        description = "Build a mailto: link that opens a new email with recipients, cc, bcc, subject and body filled in, encoded as RFC 6068 requires. Give at least one of to, cc, bcc, subject or body, all as plain text. Returns uri (the link), html (an <a> element, ready to paste), markdown, length (characters in uri), to, cc and bcc (the addresses as they were read: check them) and notes. Use uri, html and markdown unchanged; encoding them again breaks them. Tell the user about notes that matter: they say how unclear input was read, and warn about long links. Nothing is sent: whoever clicks the link sees the message in their own email program and sends it from there. A link cannot set the sender, attach files or format text, and it does nothing on a device without an email program. The addresses can be read by anyone, also by spam robots; to hide a single address on a web page use email-obfuscator.",
        parameters = schema_json()
    ),
)]
impl MailtoLinkGenerate {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "mailto-link-generate", run) {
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
                "to": { "type": "string", "description": TO },
                "cc": { "type": "string", "description": CC },
                "bcc": { "type": "string", "description": BCC },
                "subject": { "type": "string", "description": SUBJECT },
                "body": { "type": "string", "description": BODY },
                "link_text": { "type": "string", "description": LINK_TEXT }
            },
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
        let bytes = run_skill(body.to_string().as_bytes(), "mailto-link-generate", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The link and the anchor are from RFC 6068 section 6.1.
    #[test]
    fn response() {
        let r = call(json!({ "to": "joe@an.example", "cc": "bob@an.example", "body": "hello", "link_text": "Greet", "subject": null })).unwrap();
        assert_eq!(r, json!({
            "uri": "mailto:joe@an.example?cc=bob@an.example&body=hello",
            "html": "<a href=\"mailto:joe@an.example?cc=bob@an.example&amp;body=hello\">Greet</a>",
            "markdown": "[Greet](mailto:joe@an.example?cc=bob@an.example&body=hello)",
            "length": 50,
            "to": ["joe@an.example"],
            "cc": ["bob@an.example"],
            "bcc": [],
            "notes": []
        }));
        assert_eq!(call(json!({ "subject": 2027 })).unwrap()["uri"], "mailto:?subject=2027");
    }

    /// What the descriptions promise; the readings themselves are tested in core.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_LINK, core::LONG_LINK, core::DEFAULT_TEXT), (32000, 2000, "Send email"));
        let r = call(json!({ "to": "\"Doe, Jane\" <jane+news@example.com>; bob@münchen.example" })).unwrap();
        // Python: "münchen".encode("punycode") is b"mnchen-3ya".
        assert_eq!(r["uri"], "mailto:jane+news@example.com,bob@xn--mnchen-3ya.example");
        assert_eq!(r["notes"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "Nothing to put in the link"),
            (json!({ "to": ["a@example.com"] }), "commas"),
            (json!({ "to": "a@example.com", "from": "b@example.com" }), "unknown field `from`"),
            (json!({ "to": "a@example.com", "subject": "Hi\r\nBcc: b@example.com" }), "line break"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
