//! gizza-ai/sitemap-generate: builds XML sitemaps from a list of addresses. Thin wrapper: the
//! chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{Input, Param, SkillError, ToolDescriptor};
use gizza_ai_sitemap_generate_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(alias = "urls", deserialize_with = "text")]
    url_list: String,
    #[serde(default, deserialize_with = "text")]
    lastmod: String,
    #[serde(default, deserialize_with = "text")]
    changefreq: String,
    #[serde(default, deserialize_with = "text")]
    priority: String,
    #[serde(default, deserialize_with = "text")]
    sitemap_url: String,
    #[serde(default)]
    max_urls: Option<f64>,
}

/// Agents often send a list instead of one text with lines, and 0.8 instead of "0.8".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let wrong = || serde::de::Error::custom("write url_list as a text with one address per line, or as a list of texts such as \"https://example.com/a 2026-01-31 weekly 0.8\"; the other parameters are single texts");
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

fn run(a: Args) -> Result<core::Sitemap, SkillError> {
    let max_urls = match a.max_urls {
        None => core::MAX_URLS_PER_FILE,
        // Core refuses 0.
        Some(n) if n.fract() == 0.0 && n >= 1.0 && n <= core::MAX_URLS_PER_FILE as f64 => n as usize,
        Some(_) => 0,
    };
    core::generate(&core::Input {
        url_list: &a.url_list,
        lastmod: &a.lastmod,
        changefreq: &a.changefreq,
        priority: &a.priority,
        sitemap_url: &a.sitemap_url,
        max_urls,
    })
    .map_err(SkillError::InvalidArgs)
}

/// Like block_utils::run_skill, but it writes the result once, into a buffer of the right
/// size. Several copies of a long sitemap do not fit into the memory of the sandbox.
fn respond(body: Vec<u8>) -> Result<Vec<u8>, SkillError> {
    #[derive(serde::Serialize)]
    struct Reply {
        result: core::Sitemap,
    }
    let args: Args = serde_json::from_slice(&body).map_err(|e| SkillError::InvalidArgs(format!("invalid sitemap-generate args: {e}")))?;
    drop(body);
    let result = run(args)?;
    // JSON escapes line breaks and quotation marks: at most five in a line of about 25 bytes.
    let size: usize = result.files.iter().map(|f| f.bytes + f.bytes / 8 + 200).sum();
    let mut out = Vec::with_capacity(size + 4000);
    serde_json::to_writer(&mut out, &Reply { result }).map_err(|e| SkillError::Serialize(format!("serialize result: {e}")))?;
    Ok(out)
}

const URL_LIST: &str = "Full addresses, one per line, each with https:// or http://. After the address, a line can have its own lastmod, changefreq and priority in any order, separated by spaces, tabs, commas or semicolons: \"https://example.com/a 2026-01-31 weekly 0.8\". A CSV with the header url,lastmod,changefreq,priority works too. Put an address with a space, comma or semicolon in double quotes. All addresses must have the same scheme, domain and port (www.example.com and example.com differ), otherwise the lines are reported as an error. Non-ASCII letters are percent-encoded, existing escapes are kept, repeated addresses and # parts are left out, each with a note. Lines starting with # are skipped. Enter & as it is, not as &amp;. At most 100000 addresses, 5000000 bytes, fewer than 2048 characters per address after encoding, and 10000000 bytes for all files together.";
const LASTMOD: &str = "Optional. The day the pages last changed, for lines without their own: 2026-01-31, or with time and zone 2026-01-31T14:30:00+01:00 (or Z). Not today's date unless the pages changed today: Google stops trusting wrong dates. Only a year, 01/31/2026 or a time without zone is an error.";
const CHANGEFREQ: &str = "Optional. How often the pages change, for lines without their own value. none (default) leaves it out. Google ignores it.";
const PRIORITY: &str = "Optional. From 0.0 to 1.0, such as 0.8, at most 4 decimals, for lines without their own value. It compares pages of the same site; without it search engines assume 0.5. Google ignores it.";
const SITEMAP_URL: &str = "Optional. The full address the sitemap will have, such as https://example.com/sitemap.xml (default: sitemap.xml in the root of the site), or a folder with / at the end. It gives the files their names and the index its addresses. Same scheme and domain as the pages. The name must end with .xml; files are not compressed.";
const MAX_URLS: &str = "Addresses per file, 1 to 50000 (default 50000, the limit of the protocol). A longer list is split into sitemap-1.xml, sitemap-2.xml and so on, plus sitemap.xml as the index; at most 1000 files. No file reaches the protocol's 52428800 bytes.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("url_list").required().describe(URL_LIST))
        .param(Param::string("lastmod").describe(LASTMOD))
        .param(Param::enumv("changefreq", ["none", "always", "hourly", "daily", "weekly", "monthly", "yearly", "never"]).default("none").describe(CHANGEFREQ))
        .param(Param::string("priority").describe(PRIORITY))
        .param(Param::string("sitemap_url").describe(SITEMAP_URL))
        .param(Param::integer("max_urls").default(50_000).min(1.0).max(50_000.0).describe(MAX_URLS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct SitemapGenerate;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/sitemap-generate",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Build an XML sitemap from a list of URLs, split with an index when it is long",
    skill(
        description = "Build a valid XML sitemap (sitemaps.org protocol 0.9) from a list of URLs, with optional lastmod, changefreq and priority per URL or for all. Returns files, each with name, kind (sitemap or index), entries, bytes and xml, the complete text to save; url_count; and notes: read them, they say how unclear input was read and what was left out. A list over 50,000 URLs becomes several sitemaps plus an index. Wrong lines are an error that names each line; nothing is dropped without a note. It does not visit the site: it finds no pages and does not check that the URLs work.",
        parameters = schema_json()
    ),
)]
impl SitemapGenerate {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match respond(body) {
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
                "url_list": { "type": "string", "description": URL_LIST },
                "lastmod": { "type": "string", "description": LASTMOD },
                "changefreq": { "type": "string", "enum": ["none", "always", "hourly", "daily", "weekly", "monthly", "yearly", "never"], "default": "none", "description": CHANGEFREQ },
                "priority": { "type": "string", "description": PRIORITY },
                "sitemap_url": { "type": "string", "description": SITEMAP_URL },
                "max_urls": { "type": "integer", "default": 50000, "minimum": 1, "maximum": 50000, "description": MAX_URLS }
            },
            "required": ["url_list"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
        assert_eq!(derived["properties"]["changefreq"]["enum"].as_array().unwrap()[1..], core::FREQUENCIES);
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = respond(body.to_string().into_bytes()).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The sample of Google's page "Build and submit a sitemap"
    /// (developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap).
    #[test]
    fn response() {
        let xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n  <url>\n    <loc>https://www.example.com/foo.html</loc>\n    <lastmod>2022-06-04</lastmod>\n  </url>\n</urlset>\n";
        let r = call(json!({ "url_list": "https://www.example.com/foo.html 2022-06-04" })).unwrap();
        assert_eq!(r, json!({ "url_count": 1, "files": [{ "name": "sitemap.xml", "kind": "sitemap", "entries": 1, "bytes": xml.len(), "xml": xml }], "notes": [] }));
    }

    #[test]
    fn numbers_lists_and_null() {
        let r = call(json!({ "urls": ["https://example.com/", "https://example.com/a 0.3"], "priority": 0.8, "lastmod": null, "max_urls": 1 })).unwrap();
        assert_eq!(r["files"].as_array().unwrap().len(), 3);
        assert!(r["files"][1]["xml"].as_str().unwrap().contains("<priority>0.8</priority>"));
        assert!(r["files"][2]["xml"].as_str().unwrap().contains("<priority>0.3</priority>"));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_URLS, core::MAX_BYTES, core::MAX_LOC), (100_000, 5_000_000, 2047));
        assert_eq!((core::MAX_URLS_PER_FILE, core::MAX_FILE, core::MAX_FILES, core::MAX_OUTPUT), (50_000, 52_428_800, 1000, 10_000_000));
        let url = "https://example.com/a";
        for ok in [
            json!({ "url_list": "https://example.com/a 2026-01-31 weekly 0.8" }),
            json!({ "url_list": "url,lastmod,changefreq,priority\nhttps://example.com/a,2026-01-31,weekly,0.8" }),
            json!({ "url_list": "\"https://example.com/a b,c;d\"" }),
            json!({ "url_list": url, "lastmod": "2026-01-31T14:30:00+01:00" }),
            json!({ "url_list": url, "changefreq": "none", "priority": "0.0" }),
            json!({ "url_list": url, "sitemap_url": "https://example.com/maps/" }),
            json!({ "url_list": url, "max_urls": 50000 }),
        ] {
            assert!(call(ok.clone()).is_ok(), "{ok}: {:?}", call(ok.clone()));
        }
        for bad in [
            json!({ "url_list": "https://example.com/\nhttps://www.example.com/" }),
            json!({ "url_list": "https://example.com/?a=1&amp;b=2" }),
            json!({ "url_list": url, "lastmod": "2026" }),
            json!({ "url_list": url, "lastmod": "01/31/2026" }),
            json!({ "url_list": url, "lastmod": "2026-01-31T14:30:00" }),
            json!({ "url_list": url, "priority": 1.5 }),
            json!({ "url_list": url, "sitemap_url": "https://example.com/sitemap.xml.gz" }),
            json!({ "url_list": url, "max_urls": 0 }),
            json!({ "url_list": url, "max_urls": 1.5 }),
            json!({ "url_list": url, "max_urls": 50001 }),
        ] {
            assert!(call(bad.clone()).is_err(), "{bad}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "url_list"),
            (json!({ "url_list": "https://example.com/", "frequency": "daily" }), "unknown field `frequency`"),
            (json!({ "url_list": [{ "loc": "https://example.com/" }] }), "one address per line"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
