//! gizza-ai/robots-generate: builds a robots.txt. Thin wrapper: the chat schema is
//! single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_robots_generate_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    disallow: String,
    #[serde(deserialize_with = "text")]
    allow: String,
    #[serde(deserialize_with = "text")]
    sitemaps: String,
    #[serde(deserialize_with = "text")]
    user_agent: String,
    #[serde(deserialize_with = "text")]
    crawl_delay: String,
    #[serde(deserialize_with = "text")]
    block_crawlers: String,
    #[serde(deserialize_with = "text")]
    groups: String,
}

/// Agents often send a list instead of one text with lines, and 10 instead of "10".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let wrong = || serde::de::Error::custom("every parameter must be a text with one entry per line, or a list of texts; write groups as robots.txt lines such as \"User-agent: Googlebot\\nDisallow: /drafts/\"");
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

fn run(a: Args) -> Result<core::Robots, SkillError> {
    core::generate(&core::Input {
        disallow: &a.disallow,
        allow: &a.allow,
        sitemaps: &a.sitemaps,
        user_agent: &a.user_agent,
        crawl_delay: &a.crawl_delay,
        block_crawlers: &a.block_crawlers,
        groups: &a.groups,
    })
    .map_err(SkillError::InvalidArgs)
}

const DISALLOW: &str = "Paths that the crawlers in user_agent must not visit, one per line, such as \"/admin/\". / blocks the whole site, /$ only the home page. A path covers every address that starts with it: /admin also blocks /admin.html, /admin/ only the folder. * stands for any characters and $ at the end for the end of the address: \"/*.pdf$\", \"/*?sort=\". No regular expressions. Upper and lower case differ. A name without a slash is read from the root (admin is /admin, with a note). Full addresses of one site are cut to their path. Spaces and non-ASCII letters are percent-encoded. Comments after # are left out. Empty blocks nothing. At most 1000 paths, 50000 bytes, 2000 characters per path.";
const ALLOW: &str = "Exceptions from disallow, one path per line, such as \"/admin/help/\". Written and limited like disallow. The longest matching path decides, for equal length allow. Without disallow it changes nothing: to open only some paths, put / in disallow and the paths here. The same path in both is an error.";
const SITEMAPS: &str = "Full addresses of sitemaps, one per line, such as \"https://example.com/sitemap.xml\". /sitemap.xml or example.com/sitemap.xml is an error, because the standard form needs https:// or http:// and the domain. Write domains with non-ASCII letters in their xn-- form. They count for all crawlers. At most 1000 addresses, 50000 bytes, 2000 characters per address.";
const USER_AGENT: &str = "Crawlers that disallow, allow and crawl_delay are for: * (default) for all, or names separated by commas or lines, such as \"Googlebot, bingbot\". Use the name from the crawler's documentation (Googlebot, not Google), without version. No * inside a name. Upper and lower case do not matter. At most 1000 names, 100 characters each, 50000 bytes.";
const CRAWL_DELAY: &str = "Optional. Seconds between two requests for the crawlers in user_agent, a whole number from 1 to 3600, such as 10. Empty or 0 for none. Not part of the standard: Google ignores it.";
const BLOCK_CRAWLERS: &str = "Optional. Names of crawlers to keep off the whole site, separated by commas or lines, such as \"GPTBot, CCBot\". Written and limited like user_agent, but not *. There is no built-in list of bots: name each one. Do not also give them rules in groups.";
const GROUPS: &str = "Optional. More groups with other rules, written as in a robots.txt: \"User-agent: Googlebot\" and on the next lines \"Disallow: /drafts/\", \"Allow: /drafts/public/\" or \"Crawl-delay: 10\". A whole robots.txt can be pasted, also with Sitemap lines; comments are left out. Other fields, such as Noindex, Host or Clean-param, are an error. A crawler with its own group ignores the rules for *, so repeat those it should follow. Each crawler can be in one group only, counting user_agent and block_crawlers. If this has a group for *, leave disallow, allow and crawl_delay empty. At most 1000 lines, 50000 bytes.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("disallow").describe(DISALLOW))
        .param(Param::string("allow").describe(ALLOW))
        .param(Param::string("sitemaps").describe(SITEMAPS))
        .param(Param::string("user_agent").default("*").describe(USER_AGENT))
        .param(Param::string("crawl_delay").describe(CRAWL_DELAY))
        .param(Param::string("block_crawlers").describe(BLOCK_CRAWLERS))
        .param(Param::string("groups").describe(GROUPS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct RobotsGenerate;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/robots-generate",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Build a robots.txt from disallow and allow paths, crawler groups and sitemaps",
    skill(
        description = "Build a valid robots.txt (RFC 9309) from paths to disallow and allow, crawler names, more groups per crawler, crawlers to block entirely and sitemap addresses. Returns robots_txt, the complete file to save as robots.txt at the root of the site, and notes: read them, they say how unclear input was read and what the rules do not cover. Without any input it returns a file that allows everything. It makes a new file and does not fetch or test an existing one; the file can have at most 500 KiB. robots.txt is a request to crawlers, not protection, and a blocked page can still appear in search results: use noindex or a login for that.",
        parameters = schema_json()
    ),
)]
impl RobotsGenerate {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "robots-generate", run) {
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
                "disallow": { "type": "string", "description": DISALLOW },
                "allow": { "type": "string", "description": ALLOW },
                "sitemaps": { "type": "string", "description": SITEMAPS },
                "user_agent": { "type": "string", "default": "*", "description": USER_AGENT },
                "crawl_delay": { "type": "string", "description": CRAWL_DELAY },
                "block_crawlers": { "type": "string", "description": BLOCK_CRAWLERS },
                "groups": { "type": "string", "description": GROUPS }
            },
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "robots-generate", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The first example of Google's guide "Create and submit a robots.txt file"
    /// (developers.google.com/search/docs/crawling-indexing/robots/create-robots-txt).
    #[test]
    fn response() {
        let r = call(json!({ "user_agent": "Googlebot", "disallow": ["/nogooglebot/"], "groups": "User-agent: *\nAllow: /", "sitemaps": "https://www.example.com/sitemap.xml" })).unwrap();
        assert_eq!(r, json!({ "robots_txt": "User-agent: Googlebot\nDisallow: /nogooglebot/\n\nUser-agent: *\nAllow: /\n\nSitemap: https://www.example.com/sitemap.xml\n", "notes": [] }));
    }

    #[test]
    fn numbers_lists_and_null() {
        let r = call(json!({ "disallow": ["/a/", "/b/"], "crawl_delay": 10, "allow": null })).unwrap();
        assert_eq!(r["robots_txt"], json!("User-agent: *\nDisallow: /a/\nDisallow: /b/\nCrawl-delay: 10\n"));
        assert_eq!(call(json!({})).unwrap()["robots_txt"], json!("User-agent: *\nDisallow:\n"));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_ENTRIES, core::MAX_BYTES, core::MAX_PATH, core::MAX_NAME), (1000, 50_000, 2000, 100));
        assert_eq!((core::MAX_DELAY, core::MAX_FILE), (3600, 512_000));
        for ok in [
            json!({ "disallow": "/admin/\n/$\n/*.pdf$\n/*?sort=\nadmin # comment" }),
            json!({ "disallow": "/admin/", "allow": "/admin/help/" }),
            json!({ "user_agent": "Googlebot, bingbot", "block_crawlers": "GPTBot, CCBot" }),
            json!({ "groups": "User-agent: Googlebot\nDisallow: /drafts/\nAllow: /drafts/public/\nCrawl-delay: 10\nSitemap: https://example.com/sitemap.xml" }),
            json!({ "crawl_delay": 3600 }),
            json!({ "crawl_delay": 0 }),
        ] {
            assert!(call(ok.clone()).is_ok(), "{ok}: {:?}", call(ok.clone()));
        }
        for bad in [
            json!({ "disallow": "/a", "allow": "/a" }),
            json!({ "sitemaps": "/sitemap.xml" }),
            json!({ "sitemaps": "example.com/sitemap.xml" }),
            json!({ "user_agent": "Google" }),
            json!({ "user_agent": "Google*" }),
            json!({ "block_crawlers": "*" }),
            json!({ "block_crawlers": "GPTBot", "groups": "User-agent: gptbot\nDisallow: /a" }),
            json!({ "disallow": "/a", "groups": "User-agent: *\nDisallow: /b" }),
            json!({ "groups": "User-agent: a\nNoindex: /b" }),
            json!({ "groups": "User-agent: a\nHost: example.com" }),
            json!({ "groups": "User-agent: a\nClean-param: ref /a" }),
            json!({ "crawl_delay": 3601 }),
            json!({ "crawl_delay": 1.5 }),
        ] {
            assert!(call(bad.clone()).is_err(), "{bad}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({ "sitemap": "https://example.com/sitemap.xml" }), "unknown field `sitemap`"),
            (json!({ "groups": [{ "user_agent": "GPTBot" }] }), "write groups as robots.txt lines"),
            (json!({ "disallow": true }), "one entry per line"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
