//! gizza-ai/csp-generate: builds a Content-Security-Policy. Thin wrapper: the chat schema is
//! single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_csp_generate_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "sources")]
    preset: String,
    #[serde(deserialize_with = "sources")]
    default_src: String,
    #[serde(deserialize_with = "sources")]
    script_src: String,
    #[serde(deserialize_with = "sources")]
    style_src: String,
    #[serde(deserialize_with = "sources")]
    img_src: String,
    #[serde(deserialize_with = "sources")]
    font_src: String,
    #[serde(deserialize_with = "sources")]
    connect_src: String,
    #[serde(deserialize_with = "sources")]
    frame_src: String,
    #[serde(deserialize_with = "sources")]
    frame_ancestors: String,
    #[serde(deserialize_with = "sources")]
    form_action: String,
    #[serde(deserialize_with = "lines")]
    directives: String,
    #[serde(deserialize_with = "sources")]
    report_url: String,
    #[serde(deserialize_with = "flag")]
    report_only: bool,
}

/// Agents often send a list instead of one text.
fn text(value: Value, separator: &str) -> Option<String> {
    match value {
        Value::String(s) => Some(s),
        Value::Null => Some(String::new()),
        Value::Array(items) => Some(items.iter().map(Value::as_str).collect::<Option<Vec<&str>>>()?.join(separator)),
        _ => None,
    }
}

fn sources<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    text(Value::deserialize(d)?, " ").ok_or_else(|| serde::de::Error::custom("sources must be one text with spaces between them, such as \"'self' https://cdn.example.com\""))
}

fn lines<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let wrong = || serde::de::Error::custom("directives must be one text with a directive per line, such as \"media-src 'self'\\nobject-src 'none'\"");
    match Value::deserialize(d)? {
        Value::Object(map) => {
            let lines: Option<Vec<String>> = map.into_iter().map(|(name, v)| Some(format!("{name} {}", text(v, " ")?))).collect();
            Ok(lines.ok_or_else(wrong)?.join("\n"))
        }
        other => text(other, "\n").ok_or_else(wrong),
    }
}

fn flag<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    match Value::deserialize(d)? {
        Value::Bool(b) => Ok(b),
        Value::Null => Ok(false),
        Value::String(s) if s == "true" => Ok(true),
        Value::String(s) if s == "false" || s.is_empty() => Ok(false),
        _ => Err(serde::de::Error::custom("report_only must be true or false")),
    }
}

fn run(a: Args) -> Result<core::Output, SkillError> {
    core::generate(&core::Input {
        preset: &a.preset,
        default_src: &a.default_src,
        script_src: &a.script_src,
        style_src: &a.style_src,
        img_src: &a.img_src,
        font_src: &a.font_src,
        connect_src: &a.connect_src,
        frame_src: &a.frame_src,
        frame_ancestors: &a.frame_ancestors,
        form_action: &a.form_action,
        directives: &a.directives,
        report_url: &a.report_url,
        report_only: a.report_only,
    })
    .map_err(SkillError::InvalidArgs)
}

const PRESET: &str = "What to start from. empty (default): only what you write in the other parameters. strict: the nonce-based strict policy of web.dev, script-src 'nonce-{RANDOM}' 'strict-dynamic'; object-src 'none'; base-uri 'none', best against injected scripts, for pages that a server renders. self-only: default-src, base-uri, form-action and frame-ancestors 'self', for sites that load everything from their own domain. Your sources are added to those of the preset, so with self-only every source list also has 'self'; 'none' replaces the list.";
const DEFAULT_SRC: &str = "Sources for every kind of resource without its own directive, such as 'self'. Written with spaces between sources, not commas. All source parameters take: 'self' (your own site), 'none' (nothing, only alone), * (every site), hosts such as cdn.example.com or *.example.com, addresses such as https://example.com/js/, schemes with a colon such as data: or https:, and keywords such as 'unsafe-inline'. Missing quotes around keywords are added, with a note. A specific directive replaces default-src for its kind and does not add to it. It is no fallback for base-uri, form-action and frame-ancestors. Write hosts with non-ASCII letters in their xn-- form. At most 10000 bytes per parameter.";
const SCRIPT_SRC: &str = "Sources for JavaScript, such as 'self' https://cdn.example.com. Also a nonce, always written as the placeholder 'nonce-{RANDOM}' because it must be new for every response, a hash such as 'sha256-...' in base64, 'strict-dynamic', 'unsafe-eval' or 'wasm-unsafe-eval'. 'unsafe-inline' removes most of the protection and gives a warning.";
const STYLE_SRC: &str = "Sources for stylesheets and inline styles, such as 'self' 'unsafe-inline' https://fonts.googleapis.com.";
const IMG_SRC: &str = "Sources for images, such as 'self' data: https://images.example.com.";
const FONT_SRC: &str = "Sources for fonts, such as 'self' https://fonts.gstatic.com.";
const CONNECT_SRC: &str = "Where scripts may connect with fetch, XMLHttpRequest, WebSocket and EventSource, such as 'self' https://api.example.com wss://live.example.com.";
const FRAME_SRC: &str = "Sites that this page may show in an iframe, such as https://www.youtube.com. For who may embed this page, use frame_ancestors.";
const FRAME_ANCESTORS: &str = "Sites that may embed this page in a frame: 'none', 'self' or sites such as https://partner.example.com, without a path. Protects against clickjacking. Has no fallback, and does not work in a meta tag.";
const FORM_ACTION: &str = "Where forms on the page may send data, such as 'self' https://pay.example.com. Has no fallback.";
const DIRECTIVES: &str = "Other directives, one per line or separated by semicolons: the name and its value, such as \"object-src 'none'\", \"base-uri 'self'\", \"media-src https://media.example.com\", \"worker-src blob:\", \"upgrade-insecure-requests\", \"sandbox allow-scripts\" or \"require-trusted-types-for 'script'\". Also takes script-src-elem, script-src-attr, style-src-elem, style-src-attr, child-src, manifest-src, trusted-types, report-uri and report-to, or a whole existing policy. A directive that is given twice, unknown or obsolete is an error.";
const REPORT_URL: &str = "Optional. One address that receives reports of what was blocked, such as https://example.com/csp-reports or /csp-reports. Writes report-uri, report-to and the header Reporting-Endpoints that report-to needs. The address must start with https:// or /.";
const REPORT_ONLY: &str = "Set to true to write the nginx and Apache lines with Content-Security-Policy-Report-Only, which reports but blocks nothing, to test a policy. There is then no meta tag, because it cannot be report-only. The Report-Only header is in the result either way. It is without sandbox and upgrade-insecure-requests, which browsers ignore there.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::enumv("preset", ["empty", "strict", "self-only"]).default("empty").describe(PRESET))
        .param(Param::string("default_src").describe(DEFAULT_SRC))
        .param(Param::string("script_src").describe(SCRIPT_SRC))
        .param(Param::string("style_src").describe(STYLE_SRC))
        .param(Param::string("img_src").describe(IMG_SRC))
        .param(Param::string("font_src").describe(FONT_SRC))
        .param(Param::string("connect_src").describe(CONNECT_SRC))
        .param(Param::string("frame_src").describe(FRAME_SRC))
        .param(Param::string("frame_ancestors").describe(FRAME_ANCESTORS))
        .param(Param::string("form_action").describe(FORM_ACTION))
        .param(Param::string("directives").describe(DIRECTIVES))
        .param(Param::string("report_url").describe(REPORT_URL))
        .param(Param::boolean("report_only").default(false).describe(REPORT_ONLY))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct CspGenerate;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/csp-generate",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Build a Content-Security-Policy header, with nginx, Apache and meta tag versions",
    skill(
        description = "Build a Content-Security-Policy (CSP) from a preset and the sources that each directive allows. Returns policy (the header value), header, report_only_header, reporting_header (only with report_url), nginx and apache (configuration lines), meta (a meta tag, empty if not possible) and notes. Give at least a preset or one directive. Read the notes: they say how unclear input was read, warn about 'unsafe-inline', * and missing directives, and explain the placeholder {RANDOM}, which must be replaced by a new random nonce for every response. Follows the W3C standard CSP Level 3: keywords get single quotes, hosts none, 'none' stands alone, and commas or semicolons in a source are an error. The meta tag is without frame-ancestors, sandbox and report-uri, which browsers ignore there. If the site already sends another policy, both apply. It does not visit the site or find out which sources it uses. To grade existing headers use http-header-analyzer.",
        parameters = schema_json()
    ),
)]
impl CspGenerate {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "csp-generate", run) {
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
                "preset": { "type": "string", "enum": ["empty", "strict", "self-only"], "default": "empty", "description": PRESET },
                "default_src": { "type": "string", "description": DEFAULT_SRC },
                "script_src": { "type": "string", "description": SCRIPT_SRC },
                "style_src": { "type": "string", "description": STYLE_SRC },
                "img_src": { "type": "string", "description": IMG_SRC },
                "font_src": { "type": "string", "description": FONT_SRC },
                "connect_src": { "type": "string", "description": CONNECT_SRC },
                "frame_src": { "type": "string", "description": FRAME_SRC },
                "frame_ancestors": { "type": "string", "description": FRAME_ANCESTORS },
                "form_action": { "type": "string", "description": FORM_ACTION },
                "directives": { "type": "string", "description": DIRECTIVES },
                "report_url": { "type": "string", "description": REPORT_URL },
                "report_only": { "type": "boolean", "default": false, "description": REPORT_ONLY }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "csp-generate", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// https://web.dev/articles/strict-csp, "Option A: Nonce-based CSP".
    #[test]
    fn response() {
        let r = call(json!({ "preset": "strict" })).unwrap();
        assert_eq!(r["header"], json!("Content-Security-Policy: script-src 'nonce-{RANDOM}' 'strict-dynamic'; object-src 'none'; base-uri 'none'"));
        assert!(r["notes"][0].as_str().unwrap().contains("new random value for every response"));
    }

    #[test]
    fn other_types() {
        for directives in [json!({ "media-src": ["https:", "blob:"], "object-src": "'none'" }), json!(["media-src https: blob:", "object-src 'none'"]), json!("object-src none; media-src https: blob:")] {
            let r = call(json!({ "img_src": ["'self'", "data:"], "directives": directives, "report_only": "false", "script_src": null })).unwrap();
            assert_eq!(r["policy"], json!("img-src 'self' data:; media-src https: blob:; object-src 'none'"));
        }
        for (body, message) in [
            (json!({}), "Choose the preset"),
            (json!({ "script-src": "'self'" }), "unknown field `script-src`"),
            (json!({ "report_only": "yes" }), "must be true or false"),
            (json!({ "script_src": { "self": true } }), "one text with spaces"),
            (json!({ "directives": 5 }), "a directive per line"),
            (json!({ "preset": "nonce" }), "not one of strict, self-only, empty"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!(core::MAX_BYTES, 10_000);
        for ok in [
            json!({ "default_src": "'self' cdn.example.com *.example.com https://example.com/js/ data: https: 'unsafe-inline'" }),
            json!({ "default_src": "*" }),
            json!({ "script_src": "'self' https://cdn.example.com 'strict-dynamic' 'unsafe-eval' 'wasm-unsafe-eval' 'nonce-{RANDOM}'" }),
            json!({ "style_src": "'self' 'unsafe-inline' https://fonts.googleapis.com" }),
            json!({ "connect_src": "'self' https://api.example.com wss://live.example.com" }),
            json!({ "frame_ancestors": "https://partner.example.com" }),
            json!({ "report_url": "/csp-reports", "preset": "strict" }),
            json!({ "directives": "object-src 'none'\nbase-uri 'self'\nmedia-src https://media.example.com\nworker-src blob:\nupgrade-insecure-requests\nsandbox allow-scripts\nrequire-trusted-types-for 'script'" }),
            json!({ "directives": "script-src-elem 'self'; script-src-attr 'none'; style-src-elem 'self'; style-src-attr 'none'; child-src 'self'; manifest-src 'self'; trusted-types x; report-uri /r; report-to r" }),
        ] {
            assert!(call(ok.clone()).is_ok(), "{ok}: {:?}", call(ok.clone()));
        }
        for bad in [
            json!({ "default_src": "'none' https://example.com" }),
            json!({ "default_src": "https://a.example, https://b.example" }),
            json!({ "default_src": "'self'; img-src *" }),
            json!({ "default_src": "münchen.example" }),
            json!({ "frame_ancestors": "https://partner.example.com/page" }),
            json!({ "directives": "img-src *", "img_src": "*" }),
            json!({ "directives": "image-src *" }),
            json!({ "directives": "block-all-mixed-content" }),
            json!({ "report_url": "http://example.com/r", "preset": "strict" }),
        ] {
            assert!(call(bad.clone()).is_err(), "{bad}");
        }
    }
}
