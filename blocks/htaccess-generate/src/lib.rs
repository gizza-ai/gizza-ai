//! gizza-ai/htaccess-generate: builds an Apache .htaccess. Thin wrapper: the chat schema is
//! single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_htaccess_generate_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "flag")]
    force_https: bool,
    #[serde(deserialize_with = "flag")]
    behind_proxy: bool,
    #[serde(deserialize_with = "text")]
    host: String,
    #[serde(deserialize_with = "text")]
    domain: String,
    #[serde(deserialize_with = "text")]
    redirects: String,
    #[serde(deserialize_with = "text")]
    redirect_code: String,
    #[serde(deserialize_with = "text")]
    error_pages: String,
    #[serde(deserialize_with = "text")]
    spa_fallback: String,
    #[serde(deserialize_with = "text")]
    cache_media: String,
    #[serde(deserialize_with = "text")]
    cache_code: String,
    #[serde(deserialize_with = "flag")]
    compress: bool,
    #[serde(deserialize_with = "text")]
    block_ips: String,
    #[serde(deserialize_with = "text")]
    allow_ips: String,
    #[serde(deserialize_with = "text")]
    auth_file: String,
    #[serde(deserialize_with = "text")]
    auth_name: String,
    #[serde(deserialize_with = "flag")]
    hide_listings: bool,
}

/// Agents often send a list instead of one text with lines, and 301 instead of "301".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let wrong = || serde::de::Error::custom("this parameter must be a text, with one entry per line for lists, such as \"/old-page /new-page 301\" for redirects, \"404 /404.html\" for error_pages or \"/index.html\" for spa_fallback");
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        Value::Array(items) => {
            let lines: Option<Vec<&str>> = items.iter().map(Value::as_str).collect();
            Ok(lines.ok_or_else(wrong)?.join("\n"))
        }
        _ => Err(wrong()),
    }
}

fn flag<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    match Value::deserialize(d)? {
        Value::Bool(b) => Ok(b),
        Value::Null => Ok(false),
        Value::String(s) if s == "true" => Ok(true),
        Value::String(s) if s == "false" || s.is_empty() => Ok(false),
        _ => Err(serde::de::Error::custom("force_https, behind_proxy, compress and hide_listings must be true or false")),
    }
}

fn run(a: Args) -> Result<core::Htaccess, SkillError> {
    core::generate(&core::Input {
        force_https: a.force_https,
        behind_proxy: a.behind_proxy,
        host: &a.host,
        domain: &a.domain,
        redirects: &a.redirects,
        redirect_code: &a.redirect_code,
        error_pages: &a.error_pages,
        spa_fallback: &a.spa_fallback,
        cache_media: &a.cache_media,
        cache_code: &a.cache_code,
        compress: a.compress,
        block_ips: &a.block_ips,
        allow_ips: &a.allow_ips,
        auth_file: &a.auth_file,
        auth_name: &a.auth_name,
        hide_listings: a.hide_listings,
    })
    .map_err(SkillError::InvalidArgs)
}

const FORCE_HTTPS: &str = "Redirect http:// to https://, keeping the path and query. HTTPS must already work. If a CDN or load balancer handles HTTPS, also set behind_proxy, or the redirect goes in circles.";
const BEHIND_PROXY: &str = "Set to true if a proxy, load balancer or CDN such as Cloudflare handles HTTPS and talks to Apache over http. force_https and host then read the header X-Forwarded-Proto that it must send; without that header nothing is redirected. IP rules then see the proxy's address unless the server uses mod_remoteip.";
const HOST: &str = "One name for the site: www redirects example.com to www.example.com, non-www the other way, keep (default) changes nothing. Combined with force_https in one redirect.";
const DOMAIN: &str = "Optional, such as \"example.com\" (www. in front is ignored). Limits host to this domain and its www name. Without it, host applies to every host name that the folder serves, so www is also added to shop.example.com. Also used to find redirects that go in circles. Write names with non-ASCII letters in their xn-- form.";
const REDIRECTS: &str = "One redirect per line: old address, space, new address, and optionally 301 or 302, such as \"/old-page /new-page\" or \"/blog/* https://blog.example.com/* 302\". A plain path matches only itself, with or without a final slash, not pages below it. /old/* matches the folder and everything below it; end the new address with /* too to keep the rest of the path, or without to send all to one page (then no # in it). \"/* https://new.example/*\" moves a whole site; / alone is the home page and is an error for a target on another site, where /$ means home page only. \"/page.php?id=5 /new\" matches exactly that query. Spaces: quotes around the address, or %20. No regular expressions, no directives. The most specific address wins, in any order. Redirects that go in circles are an error. Comments after a space and # are left out. At most 500 lines, 50000 bytes, 2000 bytes per address.";
const REDIRECT_CODE: &str = "301 (permanent, default) or 302 (temporary) for force_https, host and all redirects without their own code. Browsers remember a 301, so test with 302 first.";
const ERROR_PAGES: &str = "One per line: one or more error codes and a page on this site, such as \"404 /404.html\" or \"500,502,503 /error.html\". Only pages, no texts. A full address on another site also works, but then visitors get a redirect instead of the error code; it is an error for 401. Codes are those that Apache accepts from 400 to 511. At most 50 lines, 50000 bytes.";
const SPA_FALLBACK: &str = "For single-page apps (React, Vue, Angular) and front controllers: the file that answers every address without a file of its own, such as \"/index.html\" or \"/app/index.html\". It must exist. Empty for none. At most 2000 bytes.";
const CACHE_MEDIA: &str = "How long browsers keep images, fonts, audio and video: off (default), 1-hour, 1-day, 1-week, 1-month, 6-months or 1-year. HTML is then always checked again.";
const CACHE_CODE: &str = "How long browsers keep CSS and JavaScript: same values, default off. For long times change the file name with each version. HTML is then always checked again.";
const COMPRESS: &str = "Send HTML, CSS, JavaScript, JSON, XML, plain text and SVG compressed with gzip (mod_deflate).";
const BLOCK_IPS: &str = "Addresses to keep out, separated by lines, spaces or commas: 203.0.113.7, 2001:db8::1, networks such as 203.0.113.0/24 or 203.0.113.0/255.255.255.0, or a beginning such as 203.0.113 or 203.0.113.* (with a note). No ranges with a dash, host names or countries. At most 500, 50000 bytes.";
const ALLOW_IPS: &str = "If given, only these addresses get in, all others get error 403. Written and limited like block_ips. An address in both lists is an error; block_ips can take addresses out of an allowed network.";
const AUTH_FILE: &str = "Ask for a user name and password (basic authentication): the full path of an existing password file on the server's disk, such as \"/home/user/.htpasswd\" or \"C:/Apache/.htpasswd\", made with Apache's htpasswd program. A relative path or a web address is an error. Never send the content of the file. Together with IP rules, visitors need both. At most 2000 bytes.";
const AUTH_NAME: &str = "Text that names the protected area in the login window, only with auth_file. Default \"Restricted area\". At most 100 characters, without double quotes or backslashes.";
const HIDE_LISTINGS: &str = "Refuse the list of files that Apache may show for a folder without an index page (Options -Indexes). If the host does not allow Options in .htaccess, the site answers with error 500; then leave it off.";

fn descriptor() -> ToolDescriptor {
    const TIMES: [&str; 7] = ["off", "1-hour", "1-day", "1-week", "1-month", "6-months", "1-year"];
    ToolDescriptor::new(Input::None)
        .param(Param::boolean("force_https").default(false).describe(FORCE_HTTPS))
        .param(Param::boolean("behind_proxy").default(false).describe(BEHIND_PROXY))
        .param(Param::enumv("host", ["keep", "www", "non-www"]).default("keep").describe(HOST))
        .param(Param::string("domain").describe(DOMAIN))
        .param(Param::string("redirects").describe(REDIRECTS))
        .param(Param::enumv("redirect_code", ["301", "302"]).default("301").describe(REDIRECT_CODE))
        .param(Param::string("error_pages").describe(ERROR_PAGES))
        .param(Param::string("spa_fallback").describe(SPA_FALLBACK))
        .param(Param::enumv("cache_media", TIMES).default("off").describe(CACHE_MEDIA))
        .param(Param::enumv("cache_code", TIMES).default("off").describe(CACHE_CODE))
        .param(Param::boolean("compress").default(false).describe(COMPRESS))
        .param(Param::string("block_ips").describe(BLOCK_IPS))
        .param(Param::string("allow_ips").describe(ALLOW_IPS))
        .param(Param::string("auth_file").describe(AUTH_FILE))
        .param(Param::string("auth_name").describe(AUTH_NAME))
        .param(Param::boolean("hide_listings").default(false).describe(HIDE_LISTINGS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct HtaccessGenerate;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/htaccess-generate",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Build an Apache .htaccess: HTTPS, www, redirects, error pages, caching, gzip, access",
    skill(
        description = "Build an .htaccess file for the Apache web server, version 2.4: force HTTPS, www or non-www, redirects (301 or 302), error pages, a fallback for single-page apps, browser caching, gzip, blocked or allowed IP addresses, and a login with an existing password file. All options are optional and off by default. Returns htaccess, the text to save as .htaccess in the root folder of the website (or, with only access rules, error pages, caching or gzip, in the folder they are for), and notes: read them, they say how unclear input was read and what to check first. Access rules use Require (Apache 2.4), not the Order and Deny of 2.2. The server must allow .htaccess (AllowOverride) and have mod_rewrite for HTTPS and www. nginx and IIS do not read this file. It does not contact or test the site, and does not edit an existing .htaccess: add the result to it, above the WordPress block if there is one.",
        parameters = schema_json()
    ),
)]
impl HtaccessGenerate {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "htaccess-generate", run) {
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
        let times = json!(["off", "1-hour", "1-day", "1-week", "1-month", "6-months", "1-year"]);
        let authored = json!({
            "type": "object",
            "properties": {
                "force_https": { "type": "boolean", "default": false, "description": FORCE_HTTPS },
                "behind_proxy": { "type": "boolean", "default": false, "description": BEHIND_PROXY },
                "host": { "type": "string", "enum": ["keep", "www", "non-www"], "default": "keep", "description": HOST },
                "domain": { "type": "string", "description": DOMAIN },
                "redirects": { "type": "string", "description": REDIRECTS },
                "redirect_code": { "type": "string", "enum": ["301", "302"], "default": "301", "description": REDIRECT_CODE },
                "error_pages": { "type": "string", "description": ERROR_PAGES },
                "spa_fallback": { "type": "string", "description": SPA_FALLBACK },
                "cache_media": { "type": "string", "enum": times, "default": "off", "description": CACHE_MEDIA },
                "cache_code": { "type": "string", "enum": times, "default": "off", "description": CACHE_CODE },
                "compress": { "type": "boolean", "default": false, "description": COMPRESS },
                "block_ips": { "type": "string", "description": BLOCK_IPS },
                "allow_ips": { "type": "string", "description": ALLOW_IPS },
                "auth_file": { "type": "string", "description": AUTH_FILE },
                "auth_name": { "type": "string", "description": AUTH_NAME },
                "hide_listings": { "type": "boolean", "default": false, "description": HIDE_LISTINGS }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "htaccess-generate", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The Require example of howto/access.html in the Apache 2.4 documentation, other address.
    #[test]
    fn response() {
        let r = call(json!({ "block_ips": ["203.0.113.7"] })).unwrap();
        assert_eq!(
            r["htaccess"],
            json!("# For Apache 2.4 (not 2.2). Save as .htaccess in the folder that it is for.\n\n# Who can get in\n<RequireAll>\n    Require all granted\n    Require not ip 203.0.113.7\n</RequireAll>\n")
        );
        assert!(r["notes"][0].as_str().unwrap().contains("Apache 2.4"));
    }

    #[test]
    fn other_types() {
        let r = call(json!({ "redirect_code": 302, "redirects": ["/a.html /b", "/c.html /d 301"], "force_https": "false", "domain": null })).unwrap();
        assert!(r["htaccess"].as_str().unwrap().ends_with("\nRedirectMatch 302 \"^/a\\.html/?$\" \"/b\"\nRedirectMatch 301 \"^/c\\.html/?$\" \"/d\"\n"));
        assert_eq!(call(json!({})).unwrap()["notes"], json!(["No option is turned on, so this file does nothing yet."]));
        for (body, message) in [
            (json!({ "https": true }), "unknown field `https`"),
            (json!({ "force_https": "yes" }), "must be true or false"),
            (json!({ "spa_fallback": true }), "\"/index.html\" for spa_fallback"),
            (json!({ "redirects": [{ "from": "/a", "to": "/b" }] }), "\"/old-page /new-page 301\""),
            (json!({ "error_pages": { "404": "/404.html" } }), "\"404 /404.html\""),
            (json!({ "cache_media": "2-days" }), "1-week"),
            (json!({ "host": "example.com" }), "Write a domain name in domain"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_REDIRECTS, core::MAX_IPS, core::MAX_ERROR_LINES), (500, 500, 50));
        assert_eq!((core::MAX_BYTES, core::MAX_ADDRESS, core::MAX_REALM), (50_000, 2000, 100));
        for ok in [
            json!({ "redirects": "/old-page /new-page\n/blog/* https://blog.example.com/* 302\n/page.php?id=5 /new" }),
            json!({ "redirects": "/* https://new.example/*" }),
            json!({ "redirects": "/$ https://new.example/" }),
            json!({ "error_pages": "404 /404.html\n500,502,503 /error.html" }),
            json!({ "block_ips": "203.0.113.7, 2001:db8::1 203.0.113.0/24\n198.51.100.0/255.255.255.0 192.0.2 192.0.2.*" }),
            json!({ "allow_ips": "203.0.113.0/24", "block_ips": "203.0.113.7" }),
            json!({ "auth_file": "C:/Apache/.htpasswd" }),
        ] {
            assert!(call(ok.clone()).is_ok(), "{ok}: {:?}", call(ok.clone()));
        }
        for bad in [
            json!({ "redirects": "/ https://new.example/" }),
            json!({ "redirects": "/a /b\n/b /a" }),
            json!({ "redirects": "^/a$ /b" }),
            json!({ "redirects": "Redirect 301 /a /b" }),
            json!({ "error_pages": "404 Not here" }),
            json!({ "error_pages": "401 https://example.com/login" }),
            json!({ "block_ips": "203.0.113.1-203.0.113.9" }),
            json!({ "block_ips": "example.com" }),
            json!({ "block_ips": "203.0.113.7", "allow_ips": "203.0.113.7" }),
            json!({ "auth_file": ".htpasswd" }),
            json!({ "auth_file": "https://example.com/.htpasswd" }),
            json!({ "auth_file": "/a/b", "auth_name": "a\"b" }),
            json!({ "auth_name": "Staff" }),
        ] {
            assert!(call(bad.clone()).is_err(), "{bad}");
        }
    }
}
