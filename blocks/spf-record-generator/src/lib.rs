//! gizza-ai/spf-record-generator: builds an SPF record from the senders of a domain, without DNS.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_spf_record_generator_core as core;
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
    use_a: String,
    #[serde(deserialize_with = "text")]
    use_mx: String,
    #[serde(deserialize_with = "text")]
    ip_addresses: String,
    #[serde(deserialize_with = "text")]
    hosts: String,
    #[serde(deserialize_with = "text")]
    google_workspace: String,
    #[serde(deserialize_with = "text")]
    microsoft_365: String,
    #[serde(deserialize_with = "text")]
    includes: String,
    #[serde(deserialize_with = "text")]
    redirect: String,
    #[serde(deserialize_with = "text")]
    ending: String,
    #[serde(deserialize_with = "text")]
    mode: String,
    #[serde(deserialize_with = "text")]
    existing_record: String,
}

/// Agents also send ["192.0.2.1"] instead of a text, and "true" instead of true.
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
    plain(Value::deserialize(d)?).ok_or_else(|| serde::de::Error::custom("every parameter must be text, true or false"))
}

fn run(a: Args) -> Result<core::Output, SkillError> {
    let input = core::Input {
        domain: &a.domain,
        use_a: &a.use_a,
        use_mx: &a.use_mx,
        ip_addresses: &a.ip_addresses,
        hosts: &a.hosts,
        google_workspace: &a.google_workspace,
        microsoft_365: &a.microsoft_365,
        includes: &a.includes,
        redirect: &a.redirect,
        ending: &a.ending,
        mode: &a.mode,
        existing_record: &a.existing_record,
    };
    core::generate(&input, false).map_err(SkillError::InvalidArgs)
}

const DOMAIN: &str = "The domain of the email addresses, such as example.com for jane@example.com. Give it if you know it: it goes into name and zone_line, and the tool can then find terms that name the domain itself. Without it the name is @, or the one in front of existing_record. One domain only. The record counts for this exact name: a subdomain that sends mail needs its own. Capital letters and a dot at the end are fine; a web address or an email address is reduced to its domain, with a note. International names are changed to their xn-- form, with a note. At most 253 characters.";
const USE_A: &str = "true if the server behind the domain itself (its A and AAAA records, often the website) sends mail. Adds a. Default false. Costs 1 DNS lookup.";
const USE_MX: &str = "true if the servers that receive mail for the domain (its MX records) also send it. Adds mx. Default false. Not needed for Google Workspace or Microsoft 365, which have their own include. Costs 1 DNS lookup.";
const IPS: &str = "IPv4 and IPv6 addresses or networks that send mail, such as 192.0.2.10, 198.51.100.0/24, 2001:db8::/32. Separate them with commas, spaces or line breaks. They need no DNS lookup. An address without a prefix length is one single address. If the address is inside a network, as in 192.0.2.5/24, the whole network 192.0.2.0/24 is written, with a note. ip4: and ip6: in front are optional and corrected if they do not fit. Errors: ranges with a hyphen, network masks, incomplete addresses, ports, IPv4 addresses in IPv6 form, and /0. Private addresses give a warning. At most 5000 characters.";
const HOSTS: &str = "Names of your own servers whose addresses send mail, such as mail.example.com. Adds a:mail.example.com. Not for mail providers, which belong into includes. Separate them with commas, spaces or line breaks. Each costs 1 DNS lookup. At most 5000 characters.";
const GOOGLE: &str = "true if the domain sends with Google Workspace. Adds include:_spf.google.com, the name as of January 2027; check the provider's current documentation. Default false.";
const MICROSOFT: &str = "true if the domain sends with Microsoft 365 (Exchange Online). Adds include:spf.protection.outlook.com, the name as of January 2027; check the provider's current documentation. The clouds for US government and China have other names, which belong into includes. Default false.";
const INCLUDES: &str = "Domains that other mail providers name for SPF in their documentation, such as _spf.example.net; include: in front is optional. Do not guess them from the name of the provider: if the domain has no SPF record, the check fails with permerror. Separate them with commas, spaces or line breaks. Each costs 1 DNS lookup plus those inside its own record. Macros such as %{i} are passed on untested, with a note. At most 5000 characters.";
const REDIRECT: &str = "Rarely needed: the domain whose SPF record decides if no sender here matches, such as _spf.example.net. It takes the place of the ending, so leave ending on auto: together with any other ending it is an error, because receivers ignore a redirect next to all. For a mail provider use includes.";
const ENDING: &str = "What receivers hear about all other servers. auto (default): keeps the ending of existing_record, otherwise ~all; none if there is a redirect. softfail (~all): suspicious, but usually delivered; the safe start. fail (-all): may be refused; use it when DMARC reports have shown for some weeks that all your own mail passes. neutral (?all): no protection. allow_everyone (+all): every server in the world may send as the domain; almost never right. pass and +all are refused.";
const MODE: &str = "sends_mail (default): the record lists the senders. no_mail: for a domain that never sends mail; the record is v=spf1 -all. All senders, redirect and existing_record must then be empty or false, and ending auto or fail.";
const EXISTING: &str = "The SPF record that the domain has now, to add senders to it: the text from v=spf1 on, or a line from a zone file or dig. Not a domain name, because DNS is not queried. Its terms keep their order and their signs, new senders are added behind them, and doubles are removed, so the result replaces the old record. Several records of the same domain, one per line, are merged into one. ptr, exists, mx:domain and exp= can only come from here. Errors: a record that is not valid, a term after all, include= with an equals sign, +all without another ending. At most 10,000 characters.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::boolean("google_workspace").default(false).describe(GOOGLE))
        .param(Param::boolean("microsoft_365").default(false).describe(MICROSOFT))
        .param(Param::string("includes").describe(INCLUDES))
        .param(Param::boolean("use_mx").default(false).describe(USE_MX))
        .param(Param::boolean("use_a").default(false).describe(USE_A))
        .param(Param::string("ip_addresses").describe(IPS))
        .param(Param::string("hosts").describe(HOSTS))
        .param(Param::string("domain").describe(DOMAIN))
        .param(Param::enumv("ending", core::ENDINGS).default("auto").describe(ENDING))
        .param(Param::string("existing_record").describe(EXISTING))
        .param(Param::string("redirect").describe(REDIRECT))
        .param(Param::enumv("mode", core::MODES).default("sends_mail").describe(MODE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct SpfRecordGenerator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/spf-record-generator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Build an SPF TXT record from the servers and mail providers of a domain, or add senders to an existing one",
    skill(
        description = "Build the one SPF TXT record of a domain by RFC 7208, or add senders to the record it has (existing_record). Example: {\"domain\": \"example.com\", \"google_workspace\": true, \"ip_addresses\": \"192.0.2.10\"} gives v=spf1 ip4:192.0.2.10 include:_spf.google.com ~all. Give at least one sender, a redirect or an existing record, or set mode to no_mail. Returns summary; name, type, value and zone_line of the record (TTL 3600, split into quoted strings of at most 255 characters); where_to_publish; length; lookups (count of the terms that need a DNS lookup, limit 10, and complete: false if an include or redirect can add more, so the count is then a minimum); warnings and notes: read them; and terms (each explained). Every record passes the rules of spf-record-validator. A record with more than 10 lookups or more than 30 terms (not counting v=spf1 and the ending) is an error. Warnings start at 8 lookups, at 3 terms with a or mx (empty answers for IPv6 senders), and at more than 450 characters for name and value together. A domain may have only one SPF record: always ask for the current one and merge it. It does not query DNS: it does not see the current record, does not check whether names exist, and does not replace includes by addresses. It does not build DKIM or DMARC records.",
        parameters = schema_json()
    ),
)]
impl SpfRecordGenerator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "spf-record-generator", run) {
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
        let switch = |d: &str| json!({ "type": "boolean", "default": false, "description": d });
        let list = |d: &str| json!({ "type": "string", "description": d });
        let authored = json!({
            "type": "object",
            "properties": {
                "domain": list(DOMAIN),
                "use_mx": switch(USE_MX),
                "use_a": switch(USE_A),
                "google_workspace": switch(GOOGLE),
                "microsoft_365": switch(MICROSOFT),
                "includes": list(INCLUDES),
                "ip_addresses": list(IPS),
                "hosts": list(HOSTS),
                "ending": { "type": "string", "enum": ["auto", "softfail", "fail", "neutral", "allow_everyone"], "default": "auto", "description": ENDING },
                "existing_record": list(EXISTING),
                "redirect": list(REDIRECT),
                "mode": { "type": "string", "enum": ["sends_mail", "no_mail"], "default": "sends_mail", "description": MODE }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "spf-record-generator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    #[test]
    fn response() {
        let r = call(json!({ "domain": "example.com", "google_workspace": true, "ip_addresses": ["192.0.2.10"], "redirect": null })).unwrap();
        assert_eq!((&r["name"], &r["type"]), (&json!("example.com"), &json!("TXT")));
        assert_eq!(r["value"], json!("v=spf1 ip4:192.0.2.10 include:_spf.google.com ~all"));
        assert_eq!(r["zone_line"], json!("example.com. 3600 IN TXT \"v=spf1 ip4:192.0.2.10 include:_spf.google.com ~all\""));
        assert_eq!(r["length"], json!(50));
        assert_eq!((&r["lookups"]["count"], &r["lookups"]["limit"], &r["lookups"]["complete"]), (&json!(1), &json!(10), &json!(false)));
        assert_eq!(r["terms"][1], json!({ "term": "ip4:192.0.2.10", "meaning": "pass for 192.0.2.10", "lookups": 0 }));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_TERMS, core::MAX_LIST_CHARS, core::MAX_RECORD_CHARS, core::MAX_NAME, core::TTL), (30, 5000, 10_000, 253, 3600));
        assert_eq!((core::MAX_LOOKUPS, core::CLOSE_LOOKUPS, core::MAX_STRING, core::MAX_COMFORTABLE), (10, 8, 255, 450));
        for (body, value) in [
            (json!({ "domain": "example.com", "ip_addresses": "192.0.2.10, 198.51.100.0/24, 2001:db8::/32" }), "v=spf1 ip4:192.0.2.10 ip4:198.51.100.0/24 ip6:2001:db8::/32 ~all"),
            (json!({ "domain": "example.com", "ip_addresses": "192.0.2.5/24", "hosts": "mail.example.com" }), "v=spf1 ip4:192.0.2.0/24 a:mail.example.com ~all"),
            (json!({ "domain": "example.com", "includes": "_spf.example.net", "use_mx": "true", "existing_record": "v=spf1 a -all" }), "v=spf1 a mx include:_spf.example.net -all"),
            (json!({ "domain": "example.com", "redirect": "_spf.example.net" }), "v=spf1 redirect=_spf.example.net"),
            (json!({ "domain": "example.com", "mode": "no_mail" }), "v=spf1 -all"),
        ] {
            assert_eq!(call(body).unwrap()["value"], json!(value));
        }
        for (body, message) in [
            (json!({}), "No sender was given"),
            (json!({ "domain": "example.com" }), "No sender was given"),
            (json!({ "domain": {} }), "must be text"),
            (json!({ "domain": "example.com", "mx": true }), "unknown field `mx`"),
            (json!({ "domain": "example.com", "use_mx": true, "ending": "+all" }), "is refused"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
