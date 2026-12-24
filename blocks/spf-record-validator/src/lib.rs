//! gizza-ai/spf-record-validator: checks the text of an SPF record, without DNS.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_spf_record_validator_core as core;
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    record: String,
    #[serde(default)]
    included_records: Option<String>,
}

fn run(a: Args) -> Result<core::Report, SkillError> {
    core::check(&a.record, a.included_records.as_deref().unwrap_or("")).map_err(SkillError::InvalidArgs)
}

const RECORD: &str = "Text of one SPF record, such as v=spf1 include:_spf.example.com ip4:192.0.2.0/24 ~all. Not a domain name: DNS is not queried, so look up the TXT record first. Also accepts the record in quotes, a zone file or dig line (example.com. 300 IN TXT \"v=spf1 -all\"), and several quoted parts, which are joined without a space as DNS does. Other quoted TXT records in the input are left out, with a note. Errors: two SPF records, a record wrapped over several lines without quotes, and any other text around it. Read as written, with a finding: include=example.com (an unknown modifier, which receivers ignore), a comma inside a domain, ip4:192.0.2.5/24 (the whole network), a zone line without quotes. Warnings start at 8 lookups, more than 450 characters, more than 255 characters without quotes, + ranges larger than /12 (IPv4) or /20 (IPv6), and private addresses. A single quoted part over 255 characters is an error. Counting stops at 100 lookups, and at most 100 terms and 50 findings are listed. International domain names must be in xn-- form. At most 10,000 characters.";
const INCLUDED: &str = "Optional: the SPF records behind include and redirect, to count their DNS lookups too. One per line: the domain, a space and its record, such as _spf.example.com v=spf1 a mx ~all, or lines from dig. Records inside those records can be added the same way. Without them the count is only a minimum, and lookups.not_followed lists the missing domains. Names with macros such as %{d} cannot be followed. At most 50,000 characters.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("record").required().describe(RECORD))
        .param(Param::string("included_records").describe(INCLUDED))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct SpfRecordValidator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/spf-record-validator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Validate the text of an SPF record: syntax, qualifiers, risky settings and the limit of 10 DNS lookups",
    skill(
        description = "Validate the text of an SPF record against RFC 7208: syntax of every mechanism and modifier, qualifiers, risky settings (+all, ?all, ptr, no all, private or very large address ranges), terms that are never reached, length, and the limit of 10 DNS lookups. Returns valid (false if receivers would return permerror or ignore the record), summary, findings (error, warning or info, each with a fix), lookups (count, limit, complete, not_followed, status), other_senders (the result for senders that nothing matches, permerror if not valid) and terms (each term explained, with its lookups). include, a, mx, ptr, exists and redirect count as one lookup each, plus the lookups inside included records if you give those in included_records; otherwise, or if a term cannot be read, lookups.complete is false and the real number can be higher. Terms after all, and redirect next to all, are not counted, because receivers skip them. It does not query DNS: it cannot say whether a domain has this record, whether the names in it exist, or whether more than 2 lookups come back empty, which also fails. It does not test a sender address, and does not check DKIM or DMARC.",
        parameters = schema_json()
    ),
)]
impl SpfRecordValidator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "spf-record-validator", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::*;

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored = json!({
            "type": "object",
            "properties": {
                "record": { "type": "string", "description": RECORD },
                "included_records": { "type": "string", "description": INCLUDED }
            },
            "required": ["record"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "spf-record-validator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_RECORD_CHARS, core::MAX_INCLUDED_CHARS), (10_000, 50_000));
        assert_eq!((core::MAX_LOOKUPS, core::CLOSE_LOOKUPS, core::COUNT_CAP, core::MAX_LISTED_TERMS, core::MAX_LISTED_FINDINGS), (10, 8, 100, 100, 50));
        assert_eq!((core::MAX_COMFORTABLE, core::MAX_STRING), (450, 255));
        for (record, valid) in [
            ("v=spf1 include=example.com include:a.example.com,b.example.com ip4:192.0.2.5/24 -all", Some(true)),
            ("example.com. IN TXT v=spf1 -all", Some(true)),
            ("v=spf1 a:m\u{fc}nchen.de -all", Some(false)),
            ("v=spf1 include:_spf.example.com ip4:192.0.2.0/24 ~all", Some(true)),
            ("example.com. 300 IN TXT \"v=spf1 -all\"", Some(true)),
            ("\"v=spf1 -all\"", Some(true)),
            ("example.com", None),
            ("v=spf1 -all\nv=spf1 mx -all", None),
            ("v=spf1 mx\n-all", None),
        ] {
            assert_eq!(call(json!({ "record": record })).ok().map(|r| r["valid"] == json!(true)), valid, "{record}");
        }
    }

    #[test]
    fn response() {
        // By hand: include (1) with a and mx inside (2), and mx (1).
        let r = call(json!({ "record": "v=spf1 include:_spf.example.com mx ~all", "included_records": "_spf.example.com v=spf1 a mx ~all" })).unwrap();
        assert_eq!(r["lookups"], json!({ "count": 4, "limit": 10, "in_record": 2, "complete": true, "not_followed": [], "status": "within_limit" }));
        assert_eq!(r["summary"], json!("Valid SPF record. DNS lookups: 4 of 10. Other senders: softfail (~all)."));
        assert_eq!(r["terms"][0], json!({ "term": "include:_spf.example.com", "meaning": "pass for senders that pass the SPF record of _spf.example.com", "lookups": 3, "lookups_complete": true, "used": true }));
        assert_eq!(call(json!({ "record": "v=spf1 a:x", "included_records": null })).unwrap()["findings"][0]["severity"], json!("error"));
        for (body, message) in [(json!({}), "record"), (json!({ "record": "v=spf1 -all", "domain": "x" }), "unknown field `domain`"), (json!({ "record": "" }), "Enter an SPF record")] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
