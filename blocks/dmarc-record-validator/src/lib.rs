//! gizza-ai/dmarc-record-validator: checks the text of a DMARC record, without DNS.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_dmarc_record_validator_core as core;
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    record: String,
    #[serde(default)]
    domain: Option<String>,
}

fn run(a: Args) -> Result<core::Report, SkillError> {
    core::check(&a.record, a.domain.as_deref().unwrap_or("")).map_err(SkillError::InvalidArgs)
}

const RECORD: &str = "Text of one DMARC record, such as v=DMARC1; p=reject; rua=mailto:dmarc@example.com. Not a domain name: DNS is not queried, so look up the TXT record at _dmarc.<domain> first. Also accepts the record in quotes, a line from a zone file, dig or nslookup (_dmarc.example.com. 300 IN TXT \"v=DMARC1; p=none\"), and several quoted parts, which are joined without a space as DNS does. A name in front is checked: it must start with _dmarc, or be a report authorization such as example.com._report._dmarc.example.net. Refused: two DMARC records, a second quoted line that could be part of the record, a line break that is not next to a semicolon or comma, and any other text around the record. Read with a finding: other quoted TXT records (left out), \\; (read as ;), a line break next to a semicolon or comma (a space), a zone file line without quotes, tag names in capitals. Not valid: pct outside 0 to 100, or with a percent sign or decimals; a repeated tag; ;; ; addresses without mailto:. A warning starts at more than 255 characters without quotes or in one quoted part. International domain names must be in xn-- form. At most 10,000 characters; at most 50 tags, 50 findings and 20 report addresses are listed.";
const DOMAIN: &str = "Optional: the domain that the record is for, such as example.com. Used to name the place to publish the record, and to find report addresses at another organization, which need a DNS record at the receiving domain; its exact name is given. Without DNS this is judged by the names: if one is inside the other (example.com and mail.example.com) they count as one organization; if they only share a parent (a.example.com and b.example.com, or one.co.uk and two.co.uk) the result is unclear. Not needed if the record has its full name in front; a different name is an error. A domain in xn-- form, not an email or web address.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("record").required().describe(RECORD))
        .param(Param::string("domain").describe(DOMAIN))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct DmarcRecordValidator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/dmarc-record-validator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Validate the text of a DMARC record: tags, policy, percentage and report addresses, by RFC 9989",
    skill(
        description = "Validate the text of a DMARC TXT record by RFC 9989 (May 2026), which replaced RFC 7489: v=DMARC1 first and in capitals, the tags p, sp, np, rua, ruf, adkim, aspf, fo, t and psd, separators, repeated and unknown tags, and report addresses. The dropped tags pct, rf and ri are checked by RFC 7489, and reported as ignored by newer receivers. Returns valid (false if the record breaks the format, is at the wrong name, or receivers would ignore it), summary, findings (error, warning or info, each with a fix), effect (status applied, treated_as_none, no_dmarc, unclear or report_authorization, and the policy requested and applied for the domain, its subdomains and subdomains that do not exist, after defaults and t=y), tags (each explained, with defaults), report_addresses (own, external, unclear or unknown, with the DNS record that an external one needs) and publish_at. A missing p is an error without a usable rua address, and a warning with one, because receivers then assume p=none. It does not query DNS: it cannot say whether a domain publishes this record, whether there is a second one at the same name, or whether an external address is authorized. It does not check SPF or DKIM.",
        parameters = schema_json()
    ),
)]
impl DmarcRecordValidator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "dmarc-record-validator", run) {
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
                "domain": { "type": "string", "description": DOMAIN }
            },
            "required": ["record"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "dmarc-record-validator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_RECORD_CHARS, core::MAX_LISTED_TAGS, core::MAX_LISTED_FINDINGS, core::MAX_LISTED_ADDRESSES, core::MAX_STRING), (10_000, 50, 50, 20, 255));
        for (record, valid) in [
            ("v=DMARC1; p=reject; rua=mailto:dmarc@example.com", Some(true)),
            ("_dmarc.example.com. 300 IN TXT \"v=DMARC1; p=none\"", Some(true)),
            ("example.com._report._dmarc.example.net. TXT \"v=DMARC1;\"", Some(true)),
            ("v=DMARC1\\; p=none", Some(true)),
            ("v=DMARC1; P=none", Some(true)),
            ("_dmarc IN TXT v=DMARC1; p=none", Some(true)),
            ("example.com. TXT \"v=DMARC1; p=none\"", Some(false)),
            ("v=DMARC1; p=none;; sp=none", Some(false)),
            ("v=DMARC1; p=none; pct=50%", Some(false)),
            ("v=DMARC1; p=none; rua=a@m\u{fc}nchen.de", Some(false)),
            ("example.com", None),
            ("v=DMARC1; p=none\nv=DMARC1; p=none", None),
            ("v=DMARC1; p=none\nsp=none", None),
        ] {
            assert_eq!(call(json!({ "record": record })).ok().map(|r| r["valid"] == json!(true)), valid, "{record}");
        }
    }

    #[test]
    fn response() {
        // RFC 9989: np falls back to sp, and t=y lowers every policy by one level.
        let r = call(json!({ "record": "v=DMARC1; p=reject; sp=quarantine; t=y; rua=mailto:a@example.net", "domain": "example.com" })).unwrap();
        assert_eq!(r["effect"]["domain"], json!({ "requested": "reject", "applied": "quarantine", "from": "p" }));
        assert_eq!(r["effect"]["nonexistent_subdomains"], json!({ "requested": "quarantine", "applied": "none", "from": "sp" }));
        assert_eq!(r["report_addresses"], json!([{ "tag": "rua", "address": "mailto:a@example.net", "destination": "external", "authorization_record": "example.com._report._dmarc.example.net" }]));
        assert_eq!(r["publish_at"], json!("_dmarc.example.com"));
        assert_eq!(call(json!({ "record": "v=DMARC1; p=x", "domain": null })).unwrap()["findings"][0]["severity"], json!("error"));
        for (body, message) in [(json!({}), "record"), (json!({ "record": "v=DMARC1; p=none", "host": "x" }), "unknown field `host`"), (json!({ "record": "" }), "Enter a DMARC record")] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
