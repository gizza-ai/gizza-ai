//! gizza-ai/dmarc-record-generator: builds a DMARC record from choices, without DNS.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_dmarc_record_generator_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    domain: String,
    #[serde(deserialize_with = "text")]
    policy: String,
    #[serde(deserialize_with = "text")]
    subdomain_policy: String,
    #[serde(deserialize_with = "text")]
    nonexistent_subdomain_policy: String,
    #[serde(deserialize_with = "text")]
    aggregate_reports: String,
    #[serde(deserialize_with = "text")]
    failure_reports: String,
    #[serde(deserialize_with = "text")]
    dkim_alignment: String,
    #[serde(deserialize_with = "text")]
    spf_alignment: String,
    #[serde(deserialize_with = "text")]
    failure_options: String,
    #[serde(deserialize_with = "text")]
    test_mode: String,
    #[serde(deserialize_with = "text")]
    percentage: String,
}

/// Agents also send 1 instead of "1", and ["a@example.com"] instead of a text.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    fn plain(v: Value) -> Option<String> {
        match v {
            Value::String(s) => Some(s),
            Value::Number(n) => Some(n.to_string()),
            Value::Bool(b) => Some(b.to_string()),
            Value::Null => Some(String::new()),
            Value::Array(list) => list.into_iter().map(|v| if v.is_array() { None } else { plain(v) }).collect::<Option<Vec<_>>>().map(|l| l.join("\n")),
            Value::Object(_) => None,
        }
    }
    plain(Value::deserialize(d)?).ok_or_else(|| serde::de::Error::custom("every parameter must be text, a number, true or false"))
}

fn run(a: Args) -> Result<core::Output, SkillError> {
    core::generate(&core::Input {
        domain: &a.domain,
        policy: &a.policy,
        subdomain_policy: &a.subdomain_policy,
        nonexistent_subdomain_policy: &a.nonexistent_subdomain_policy,
        aggregate_reports: &a.aggregate_reports,
        failure_reports: &a.failure_reports,
        dkim_alignment: &a.dkim_alignment,
        spf_alignment: &a.spf_alignment,
        failure_options: &a.failure_options,
        test_mode: &a.test_mode,
        percentage: &a.percentage,
    })
    .map_err(SkillError::InvalidArgs)
}

const DOMAIN: &str = "The domain of the email addresses, such as example.com for jane@example.com. One domain only, not an email or web address. The record goes to _dmarc.<domain>. Normally this is the main domain, whose record also covers its subdomains; enter a subdomain such as news.example.com (or www.example.com) only if it needs its own record, and a note then says what that covers. Capital letters, a dot at the end and a leading _dmarc. are fine. International names are changed to their xn-- form, with a note; for names with the letter \u{df} the note also gives the other domain that old software reads. At most 253 characters, including _dmarc.";
const POLICY: &str = "What receivers are asked to do with mail that fails DMARC. none (default): only monitor; the right first step. quarantine: put it in the spam folder. reject: refuse it. Move up one step at a time; see rollout in the result.";
const SUBDOMAIN: &str = "Policy for subdomains that exist (tag sp). inherit (default) leaves the tag out, so that policy counts for them too. Ignored by receivers if domain is itself a subdomain, with a warning.";
const NONEXISTENT: &str = "Policy for subdomains that do not exist in DNS (tag np, new in RFC 9989; older receivers ignore it). inherit (default) leaves the tag out, so that subdomain_policy counts, or else policy. reject is safe here once all your sending subdomains have DNS records. Ignored by receivers if domain is itself a subdomain, with a warning.";
const AGGREGATE: &str = "Email addresses for aggregate reports (tag rua): daily statistics in XML about who sends mail as your domain. At most 10, with commas or line breaks between them, at most 5000 characters. With or without mailto:, which is added. Strongly recommended: without one you do not see what fails, and the policy none does nothing. An address at another organization needs a DNS record there, which is in authorization_records. Characters such as ! are percent-encoded. A comma inside an address must be written as %2C with mailto: in front (mailto:a%2Cb@example.com); a percent code without mailto: is an error, because it has two readings. Size limits such as !10m are an error, because RFC 9989 dropped them.";
const FAILURE: &str = "Email addresses for failure reports about single messages (tag ruf), written like aggregate_reports, at most 10. Most receivers never send them, and they can contain private data. Usually left empty.";
const DKIM: &str = "How the DKIM domain (d=) must match the domain in the From address (tag adkim). relaxed (default): another subdomain of the same organization is enough. strict: exactly the same domain. The default is not written into the record.";
const SPF: &str = "How the SPF domain (the Return-Path) must match the domain in the From address (tag aspf). relaxed (default): another subdomain of the same organization is enough. strict: exactly the same domain, which often breaks newsletter services. The default is not written into the record.";
const OPTIONS: &str = "When to send failure reports (tag fo). 0 (default): if neither SPF nor DKIM gives an aligned pass. 1: if one of them gives none. d: if a DKIM signature fails. s: if SPF fails. Combine them with colons, as in 1:d:s; 0 and 1 exclude each other. Left out, with a warning, if there is no address in failure_reports. The default is not written into the record.";
const TEST: &str = "true writes t=y (new in RFC 9989): receivers are asked to act one level lower, so reject becomes quarantine and quarantine becomes none. Older receivers ignore it and apply the full policy, unless percentage is 0. Default false.";
const PERCENTAGE: &str = "Only for older receivers: writes the pct tag of RFC 7489 with this whole number, 0 to 100. 1 is one percent. Leave it out normally: RFC 9989 dropped pct, and newer receivers ignore it and apply the policy to all mail that fails, so it is no safe way to start slowly. Useful with test_mode: 0 tells older receivers nearly the same.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("domain").required().describe(DOMAIN))
        .param(Param::enumv("policy", core::POLICIES).default("none").describe(POLICY))
        .param(Param::string("aggregate_reports").describe(AGGREGATE))
        .param(Param::enumv("subdomain_policy", core::SUB_POLICIES).default("inherit").describe(SUBDOMAIN))
        .param(Param::enumv("nonexistent_subdomain_policy", core::SUB_POLICIES).default("inherit").describe(NONEXISTENT))
        .param(Param::enumv("dkim_alignment", core::ALIGNMENTS).default("relaxed").describe(DKIM))
        .param(Param::enumv("spf_alignment", core::ALIGNMENTS).default("relaxed").describe(SPF))
        .param(Param::string("failure_reports").describe(FAILURE))
        .param(Param::enumv("failure_options", core::FAILURE_OPTIONS).default("0").describe(OPTIONS))
        .param(Param::boolean("test_mode").default(false).describe(TEST))
        .param(Param::integer("percentage").min(0.0).max(100.0).describe(PERCENTAGE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct DmarcRecordGenerator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/dmarc-record-generator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Build a DMARC TXT record from a policy, report addresses and alignment options, by RFC 9989",
    skill(
        description = "Build the DMARC TXT record of a domain by RFC 9989 (May 2026), which replaced RFC 7489. Example: {\"domain\": \"example.com\", \"policy\": \"none\", \"aggregate_reports\": \"dmarc@example.com\"} gives v=DMARC1; p=none; rua=mailto:dmarc@example.com at _dmarc.example.com. Returns summary (policy for the domain and its subdomains after test mode); name, type, value and zone_line of the record (TTL 3600, long values split into quoted strings); where_to_publish; authorization_records (the TXT records that other organizations must publish before they get the reports, judged by the Public Suffix List, so one user of github.io is not the same owner as another); warnings and notes: read them; tags (each explained, with the defaults that are not written); and rollout (the records for none, quarantine and reject, with what to look for in the reports before each step). The older tag pct is only written if percentage is given; rf, ri and psd are never written. It does not query DNS: it does not see the current record, and does not check whether addresses work or whether SPF and DKIM are set up, without which DMARC does nothing.",
        parameters = schema_json()
    ),
)]
impl DmarcRecordGenerator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "dmarc-record-generator", run) {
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
        let policies = json!(["inherit", "none", "quarantine", "reject"]);
        let authored = json!({
            "type": "object",
            "properties": {
                "domain": { "type": "string", "description": DOMAIN },
                "policy": { "type": "string", "enum": ["none", "quarantine", "reject"], "default": "none", "description": POLICY },
                "aggregate_reports": { "type": "string", "description": AGGREGATE },
                "subdomain_policy": { "type": "string", "enum": policies, "default": "inherit", "description": SUBDOMAIN },
                "nonexistent_subdomain_policy": { "type": "string", "enum": policies, "default": "inherit", "description": NONEXISTENT },
                "dkim_alignment": { "type": "string", "enum": ["relaxed", "strict"], "default": "relaxed", "description": DKIM },
                "spf_alignment": { "type": "string", "enum": ["relaxed", "strict"], "default": "relaxed", "description": SPF },
                "failure_reports": { "type": "string", "description": FAILURE },
                "failure_options": { "type": "string", "enum": ["0", "1", "d", "s", "d:s", "0:d", "0:s", "0:d:s", "1:d", "1:s", "1:d:s"], "default": "0", "description": OPTIONS },
                "test_mode": { "type": "boolean", "default": false, "description": TEST },
                "percentage": { "type": "integer", "minimum": 0, "maximum": 100, "description": PERCENTAGE }
            },
            "required": ["domain"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "dmarc-record-generator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// RFC 9989, appendix B.2.1 and B.2.3.
    #[test]
    fn response() {
        let r = call(json!({ "domain": "example.com", "aggregate_reports": ["dmarc-feedback@example.com"], "failure_reports": "auth-reports@thirdparty.example.net", "failure_options": 0, "percentage": null })).unwrap();
        assert_eq!((&r["name"], &r["type"]), (&json!("_dmarc.example.com"), &json!("TXT")));
        assert_eq!(r["value"], json!("v=DMARC1; p=none; rua=mailto:dmarc-feedback@example.com; ruf=mailto:auth-reports@thirdparty.example.net"));
        assert_eq!(r["authorization_records"][0]["name"], json!("example.com._report._dmarc.thirdparty.example.net"));
        assert_eq!(r["authorization_records"][0]["value"], json!("v=DMARC1;"));
        assert_eq!(r["rollout"].as_array().unwrap().len(), 3);
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_ADDRESSES, core::MAX_LIST_CHARS, core::MAX_NAME, core::TTL), (10, 5000, 253, 3600));
        for (body, value) in [
            (json!({ "domain": "example.com", "policy": "none", "aggregate_reports": "dmarc@example.com" }), "v=DMARC1; p=none; rua=mailto:dmarc@example.com"),
            (json!({ "domain": "_dmarc.Example.COM." }), "v=DMARC1; p=none"),
            (json!({ "domain": "example.com", "test_mode": true, "policy": "reject", "percentage": 0 }), "v=DMARC1; p=reject; t=y; pct=0"),
            (json!({ "domain": "example.com", "aggregate_reports": "mailto:a%2Cb@example.com" }), "v=DMARC1; p=none; rua=mailto:a%2Cb@example.com"),
        ] {
            assert_eq!(call(body).unwrap()["value"], json!(value));
        }
        for (body, message) in [
            (json!({}), "nothing was entered"),
            (json!({ "domain": {} }), "must be text"),
            (json!({ "domain": "example.com", "p": "none" }), "unknown field `p`"),
            (json!({ "domain": "example.com", "percentage": 0.5 }), "write 50"),
            (json!({ "domain": "example.com", "aggregate_reports": "a@example.com!10m" }), "dropped these limits"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
