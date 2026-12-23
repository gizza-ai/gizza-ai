//! Build-time JSON index of all tool pages, consumed by the in-app tools modal.

use crate::categories::Hub;
use crate::meta::ToolMeta;
use crate::site::SiteConfig;
use serde::Serialize;

#[derive(Serialize)]
struct IndexEntry<'a> {
    slug: &'a str,
    /// The page heading: what a list row calls the tool.
    name: &'a str,
    /// `meta.title` (bare) + `cfg.title_suffix` — see `SiteConfig::title`.
    title: String,
    description: &'a str,
    tags: &'a [String],
    /// Site-relative path of the tool's machine-readable descriptor
    /// (`tool.json` — identity, URLs, CLI example, parameters JSON Schema).
    descriptor: String,
    /// What the tool takes: "text" for a text box, else its file input's
    /// `accept` list. Empty for tools that take only choices or short values.
    #[serde(rename = "in", skip_serializing_if = "str::is_empty")]
    takes: &'a str,
    /// 1-based place in `CHECKED_TOOLS`, for tools on that list.
    #[serde(skip_serializing_if = "Option::is_none")]
    checked: Option<usize>,
}

/// Everyday tools whose answers are checked against independent ones by
/// `scripts/check-everyday-tools.py`, in the order they are shown. A slug goes
/// here only with cases in that script.
const CHECKED_TOOLS: &str = include_str!("../checked-tools.txt");

/// The slugs of [`CHECKED_TOOLS`], in order.
fn checked_slugs() -> impl Iterator<Item = &'static str> {
    CHECKED_TOOLS
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
}

fn takes(m: &ToolMeta) -> &str {
    if let Some(file) = m.inputs.iter().find(|i| i.source == "file") {
        return &file.accept;
    }
    if m.inputs.iter().any(|i| i.source == "field" && i.multiline) {
        "text"
    } else {
        ""
    }
}

/// Serialize `[{slug,name,title,description,tags,descriptor,in?,checked?}]` for every tool, in
/// the given order.
pub fn tools_index_json(cfg: &SiteConfig, metas: &[ToolMeta]) -> String {
    let entries: Vec<IndexEntry> = metas
        .iter()
        .map(|m| IndexEntry {
            slug: &m.slug,
            name: &m.h1,
            title: cfg.title(&m.title),
            description: &m.description,
            tags: &m.tags,
            descriptor: format!("/tools/{}/tool.json", m.slug),
            takes: takes(m),
            checked: checked_slugs().position(|s| s == m.slug).map(|i| i + 1),
        })
        .collect();
    serde_json::to_string(&entries).expect("serialize tools index")
}

#[derive(Serialize)]
struct HubIndexEntry<'a> {
    slug: &'a str,
    title: &'a str,
    description: &'a str,
    count: usize,
}

/// Serialize `[{slug,title,description,count}]` for every category hub —
/// written to `tools/_hubs.json` and consumed by `scripts/gen-seo.sh` to add
/// the hub URLs to the sitemap.
pub fn hubs_json(hubs: &[Hub]) -> String {
    let entries: Vec<HubIndexEntry> = hubs
        .iter()
        .map(|h| HubIndexEntry {
            slug: h.category.slug,
            title: h.category.title,
            description: h.category.blurb,
            count: h.members.len(),
        })
        .collect();
    serde_json::to_string(&entries).expect("serialize hubs index")
}

/// Markdown catalog of every tool — the `text/markdown` twin of the `/tools/`
/// landing page, for LLMs and AI agents. Built from the same `metas` as the
/// HTML landing + `_index.json` (one source of truth, no drift).
pub fn tools_catalog_md(cfg: &SiteConfig, metas: &[ToolMeta]) -> String {
    let catalog_name = if cfg.brand_name.is_empty() {
        "Tools".to_string()
    } else {
        format!("{} tools", cfg.brand_name)
    };
    let brand_prefix = if cfg.brand_name.is_empty() {
        String::new()
    } else {
        format!("{} ", cfg.brand_name)
    };
    let mut s = format!(
        "# {catalog_name}\n\n> Every {brand_prefix}tool — free, private, browser-local utilities. \
         No sign-up, nothing uploaded. The few tools that fetch a URL say so on their page.\n\n",
    );
    for m in metas {
        s.push_str(&format!(
            "- [{}]({}): {}\n",
            m.h1,
            cfg.url_or_rel(&format!("/tools/{}/", m.slug)),
            m.description
        ));
    }
    s.push_str(&format!(
        "\nMachine-readable catalog: <{}>. \
         Run any tool headlessly with `gizza tool <slug>` (see the CLI README).\n",
        cfg.url_or_rel("/tools/_index.json")
    ));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc() -> ToolMeta {
        ToolMeta::from_toml(
            r#"
slug          = "calculator"
title         = "Free Online Calculator"
description   = "Evaluate expressions instantly."
tags          = ["math", "arithmetic"]
h1            = "Free Online Calculator"
hero_subtitle = "Type a math expression."
wasm          = "gizza_ai_calculator_web"
export        = "evaluate"
live          = false
output_label  = "Result"
format        = "number"

[[input]]
name        = "expr"
label       = "Expression"
placeholder = "2 + 2 * 3"
source      = "field"
"#,
        )
        .unwrap()
    }

    #[test]
    fn index_has_slug_title_description() {
        // Bare `meta.title` + `cfg.title_suffix` (Task 3) round-trips to the
        // historical suffixed title.
        let json = tools_index_json(&branded(), &[calc()]);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.is_array());
        assert_eq!(v[0]["slug"], "calculator");
        assert_eq!(v[0]["title"], "Free Online Calculator — gizza.ai");
        assert_eq!(v[0]["description"], "Evaluate expressions instantly.");
        assert_eq!(v[0]["tags"][0], "math");
        assert_eq!(v[0]["tags"][1], "arithmetic");
        assert_eq!(
            v[0]["descriptor"], "/tools/calculator/tool.json",
            "entry links the machine-readable descriptor"
        );
    }

    #[test]
    fn index_has_name_input_and_checked_place() {
        let mut lines = calc();
        lines.slug = "lines".into();
        lines.inputs[0].multiline = true;
        let mut photo = calc();
        photo.slug = "photo".into();
        photo.inputs[0].source = "file".into();
        photo.inputs[0].accept = "image/*".into();
        let json = tools_index_json(&branded(), &[calc(), lines, photo]);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v[0]["name"], "Free Online Calculator");
        assert!(v[0].get("in").is_none(), "a one-line field takes no pasted content");
        assert_eq!(v[1]["in"], "text");
        assert_eq!(v[2]["in"], "image/*");
        assert!(v[0]["checked"].as_u64().is_some_and(|n| n >= 1));
        assert!(v[1].get("checked").is_none());
    }

    #[test]
    fn checked_tools_exist_and_are_listed_once() {
        let blocks = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../blocks");
        let mut seen = std::collections::HashSet::new();
        for slug in checked_slugs() {
            assert!(seen.insert(slug), "{slug} is listed twice");
            assert!(blocks.join(slug).join("page/meta.toml").is_file(), "{slug} has no page");
        }
    }

    #[test]
    fn default_config_renders_bare_unsuffixed_title() {
        let json = tools_index_json(&SiteConfig::default(), &[calc()]);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v[0]["title"], "Free Online Calculator", "unsuffixed generic title");
    }

    #[test]
    fn tags_default_to_empty_array_when_absent() {
        // A tool meta without a `tags` line still serializes `tags: []`.
        let m = ToolMeta::from_toml(
            "slug=\"x\"\ntitle=\"X\"\ndescription=\"d\"\nh1=\"h\"\nhero_subtitle=\"s\"\nwasm=\"w\"\nexport=\"e\"\noutput_label=\"o\"\nformat=\"text\"\n",
        )
        .unwrap();
        let v: serde_json::Value = serde_json::from_str(&tools_index_json(&SiteConfig::default(), &[m])).unwrap();
        assert!(v[0]["tags"].is_array());
        assert_eq!(v[0]["tags"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn empty_metas_is_empty_array() {
        assert_eq!(tools_index_json(&SiteConfig::default(), &[]), "[]");
    }

    #[test]
    fn hubs_json_has_slug_title_description_count() {
        let metas = vec![calc()];
        let hubs = crate::categories::build_hubs(&metas);
        let v: serde_json::Value = serde_json::from_str(&hubs_json(&hubs)).unwrap();
        assert!(v.is_array());
        // calc() is tagged "math" → exactly one hub, the math category
        assert_eq!(v.as_array().unwrap().len(), 1);
        assert_eq!(v[0]["slug"], "math");
        assert_eq!(v[0]["title"], "Math & statistics tools");
        assert!(v[0]["description"].as_str().unwrap().contains("Calculators"));
        assert_eq!(v[0]["count"], 1);
    }

    fn branded() -> SiteConfig {
        SiteConfig {
            base_url: "https://gizza.ai".into(),
            brand_name: "gizza.ai".into(),
            title_suffix: " — gizza.ai".into(),
            ..Default::default()
        }
    }

    #[test]
    fn catalog_md_lists_tools_from_metas() {
        let md = tools_catalog_md(&branded(), &[calc()]);
        assert!(md.starts_with("# gizza.ai tools"));
        assert!(md.contains("[Free Online Calculator](https://gizza.ai/tools/calculator/)"));
        assert!(md.contains("Evaluate expressions instantly."));
        assert!(md.contains("https://gizza.ai/tools/_index.json"));
    }

    #[test]
    fn catalog_md_default_config_is_generic() {
        let md = tools_catalog_md(&SiteConfig::default(), &[calc()]);
        assert!(md.starts_with("# Tools"));
        assert!(md.contains("[Free Online Calculator](/tools/calculator/)"));
        assert!(md.contains("/tools/_index.json"));
        assert!(!md.contains("gizza.ai"), "no brand leaks into a generic render");
    }
}
