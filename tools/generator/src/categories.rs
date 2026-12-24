//! Fixed category taxonomy for the `/tools/` namespace: every tool page is
//! assigned to one or more categories by tag / slug-keyword rules, and each
//! category gets a hub page at `/tools/<category-slug>/`.
//!
//! Categories are matched IN ORDER — a tool's first match is its PRIMARY
//! category (used for related-tool tie-breaking and hub ordering). A tool that
//! matches nothing falls back to the last category (`utilities`), so every
//! tool always lands in at least one category.
//!
//! Hubs live under the same `/tools/<slug>/` namespace as tool pages, so the
//! generator must fail the build on a category-slug/block-slug collision
//! (see [`check_slug_collisions`]).

use crate::meta::ToolMeta;

pub struct Category {
    pub slug: &'static str,
    pub title: &'static str,
    pub blurb: &'static str,
    /// Exact-match tags (compared lowercased/trimmed).
    tags: &'static [&'static str],
    /// Slug keywords: a plain word matches one hyphen-separated slug segment;
    /// a keyword containing '-' matches as a substring of the whole slug
    /// (e.g. "data-uri" → data-uri-encode without also grabbing parse-uri).
    slug_words: &'static [&'static str],
}

/// The full taxonomy, in match order (first match = primary category).
/// `utilities` is last and rule-less: it only catches the fallback.
pub const CATEGORIES: &[Category] = &[
    Category {
        slug: "audio",
        title: "Audio tools",
        blurb: "Convert, trim, normalize and edit audio right in your browser — \
                MP3, WAV, OGG and more. Nothing is uploaded.",
        tags: &["audio"],
        slug_words: &[
            "audio", "waveform", "midi", "fft", "clipping", "peak", "spectral", "wav", "guitar",
            "tempo", "chord", "drum",
        ],
    },
    Category {
        slug: "video",
        title: "Video tools",
        blurb: "Compress, trim, resize, convert and subtitle video locally — \
                powered by in-browser FFmpeg, no upload required.",
        tags: &["video", "ffmpeg", "subtitle", "srt", "vtt", "webvtt", "subrip"],
        slug_words: &["video", "gif", "srt", "subtitle", "ffmpeg"],
    },
    Category {
        slug: "image",
        title: "Image & design tools",
        blurb: "Convert, resize, compress and recolor images and SVGs — plus \
                color palettes, gradients and contrast checks.",
        tags: &["image", "photo", "svg", "png", "webp"],
        slug_words: &[
            "image", "photo", "svg", "color", "gradient", "mindmap", "vignette", "slider",
            "levels", "mesh", "grayscale", "stl", "gltf", "barcode", "pareto", "radar",
            "treemap",
        ],
    },
    Category {
        slug: "data",
        title: "Data tools",
        blurb: "CSV, JSON, YAML, XML and friends — convert, query, diff, \
                format and clean structured data.",
        tags: &["csv", "json", "yaml", "xml", "toml", "avro", "json query", "html table generator"],
        slug_words: &[
            "csv", "json", "jq", "jsonpath", "jsonata", "yaml", "xml", "xpath", "avro", "toml",
            "plist", "protobuf", "bencode", "opml", "serialize", "unserialize", "gpx", "tcx",
            "geojson", "camt053", "mt940", "qif", "ofx", "iban", "ini", "vcard", "takeout",
            "telegram", "whatsapp", "bank", "statement", "budget", "cluster", "reshape",
            "validator", "validate", "schema", "survey", "tabulator", "sampler", "imputer",
            "missing", "value", "report", "rebalancer", "numeric", "random", "monte", "regression",
            "currency", "spending", "categorizer", "order", "amazon", "hl7", "fit", "bson", "bin",
            "clusterer", "format", "converter", "feature", "pruner", "fastq", "fasta", "vcf",
            "dna", "tsv", "genomic", "geofence", "location", "portfolio", "allocation", "funnel",
            "conversion", "beancount", "net", "worth", "subscription", "cohort", "churn",
            "retention", "drift", "downsample", "timeseries", "drawdown", "ledger", "likert",
            "mattermost", "ndjson", "npy", "pca", "principal", "twitter", "returns", "gap",
            "json5", "canonicalize", "dropper", "decompose",
        ],
    },
    Category {
        slug: "documents",
        title: "Document tools",
        blurb: "Markdown, LaTeX, citations, slides and resumes — write, \
                convert and format documents.",
        tags: &["markdown", "latex", "bibliography", "citation", "pdf", "epub"],
        slug_words: &[
            "markdown", "latex", "bibtex", "citation", "resume", "slides", "document", "toc",
            "pdf", "epub", "mail", "merge", "file", "files", "prompt", "filetype", "invoice",
            "worklog", "job", "posting", "archive", "tar",
        ],
    },
    Category {
        slug: "security",
        title: "Security & crypto tools",
        blurb: "Hashes, ciphers, JWTs, passwords, keys and threat-intel \
                helpers — everything runs offline in your browser.",
        tags: &[
            "cryptography", "crypto", "cipher", "hash", "checksum", "digest", "password", "2fa",
            "otp", "threat intelligence", "malware analysis", "key derivation", "kdf",
            "json web token", "jws", "security", "privacy", "stream cipher", "block cipher",
            "legacy cipher", "cryptanalysis",
        ],
        slug_words: &[
            "hash", "hashes", "cipher", "encrypt", "decrypt", "jwt", "jwk", "password", "totp",
            "hotp", "otp", "otpauth", "pgp", "rsa", "ecdsa", "sm2", "sm4", "hmac", "cmac",
            "pbkdf2", "scrypt", "argon2", "hkdf", "evp", "bcrypt", "keccak", "sha1", "sha256",
            "sha3", "xor", "fernet", "bip39", "ja3", "ja4", "ioc", "ssh", "pem", "asn1", "luhn",
            "token", "safelink", "aes", "des", "passphrase", "diceware", "privacy", "pii",
            "anonymizer", "hd-key", "aws", "sigv4", "signer", "bitcoin", "bot", "traffic",
            "secret", "scanner", "keypair", "keygen", "qr", "secp256k1", "checksum", "amcache",
            "cyberchef", "pkcs12", "registry", "hive", "sbom", "shellbags", "usnjrnl", "xpub",
            "dkim", "webhook-signature",
        ],
    },
    Category {
        slug: "encoding",
        title: "Encoding tools",
        blurb: "Base64, hex, URL encoding, Unicode and other codecs — encode \
                and decode any format.",
        tags: &["encoding", "url encode", "morse code"],
        slug_words: &[
            "base32", "base58", "base62", "base85", "base64", "bech32", "hex", "binary", "codec",
            "unicode", "charset", "morse", "encoder", "encode", "byte", "lz", "data-uri",
            "decoder", "ieee754",
        ],
    },
    Category {
        slug: "network",
        title: "Network & web tools",
        blurb: "IPs, CIDRs, DNS, URLs, HTTP and email — parse, build and \
                analyze network and web data.",
        tags: &["network", "dns", "http", "url", "ipv4", "ipv6", "query string"],
        slug_words: &[
            "ip", "ipv4", "ipv6", "cidr", "dns", "tcp", "udp", "tls", "http", "websocket", "url",
            "urls", "uri", "mac", "ethernet", "grpc", "magnet", "email", "eml", "domains", "link",
            "header", "query", "har", "curl", "contact", "phone", "calendar", "freebusy", "nmap",
            "address", "domain", "wireguard", "network-config", "cookie", "cookieless", "contacts",
            "mbox", "visitor", "port",
        ],
    },
    Category {
        slug: "time",
        title: "Date & time tools",
        blurb: "Timestamps, timezones, durations and cron schedules — convert \
                and calculate dates and times.",
        tags: &["time", "date", "timezone", "unix timestamp", "datetime", "cron expression"],
        slug_words: &[
            "date", "dates", "datetime", "time", "clock", "timezone", "timestamp", "cron",
            "seconds", "age", "hms", "ics", "period", "deadline", "countdown",
        ],
    },
    Category {
        slug: "math",
        title: "Math & statistics tools",
        blurb: "Calculators, science formulas, statistics, unit conversion and number \
                crunching — instant results, no spreadsheet needed.",
        tags: &[
            "math", "maths", "statistics", "standard deviation", "technical analysis",
            "trading indicator", "moving average", "z-score", "algebra", "boolean algebra",
            "physics", "chemistry", "electronics", "genetics",
        ],
        slug_words: &[
            "calculator", "stats", "average", "sum", "percentage", "geometry", "matrix", "graph",
            "product", "chi", "distribution", "math", "unit", "outlier", "normalize", "debt",
            "egfr", "calc", "round", "nearest", "capita", "cumulative", "gpa", "grade", "rent",
            "salary", "amortization", "financial", "fraction", "combinations", "permutations",
            "logit", "vector", "calorie", "heart", "ideal-weight", "growth-percentile",
            "break-even", "haversine", "one-rep-max", "running-pace", "prime",
            "significant-figures",
        ],
    },
    Category {
        slug: "text",
        title: "Text tools",
        blurb: "Sort, dedupe, clean, count, split and transform text and \
                lists — the plain-text Swiss army knife.",
        tags: &["text", "word counter", "text tool", "nlp", "text analysis"],
        slug_words: &[
            "text", "line", "lines", "word", "words", "case", "whitespace", "quotes", "slugify",
            "truncate", "wrap", "unwrap", "split", "join", "sort", "dedupe", "duplicate",
            "replace", "censor", "substring", "string", "list", "todo", "task", "emoji",
            "readability", "summarize", "keywords", "chars", "tweet", "cleaner", "diff",
            "frequency", "count", "ansi", "spell", "action", "item", "extractor", "deduplicator",
            "dedup", "fuzzy", "name", "empty", "tokenizer", "stemmer", "prose", "sentence", "pad",
            "stream-editor", "cefr", "romanizer", "accent",
        ],
    },
    Category {
        slug: "developer",
        title: "Developer tools",
        blurb: "Formatters, minifiers, regex, SQL, UUIDs, mock data and other \
                coding helpers — all client-side.",
        tags: &[
            "developer", "template engine", "seo", "page weight", "web performance", "regex",
            "html", "css", "javascript", "sql",
        ],
        slug_words: &[
            "regex", "sql", "css", "js", "javascript", "html", "uuid", "mock", "fake", "jinja2",
            "template", "typescript", "flask", "session", "php", "seo", "sitemap", "form",
            "syntax", "autoprefixer", "playground", "tree", "gzip", "dotenv", "env", "configmap",
            "log", "postman", "code", "formatter", "tabs", "spaces", "swagger", "api", "search",
            "index", "enum", "glob", "filter", "pairwise", "test", "syslog", "patch", "trie",
            "compose", "diagram", "mermaid", "dot", "docker", "ipynb", "license", "lua",
            "minifier", "linter", "console", "shell", "swagger2", "openapi", "mv-script",
            "release", "shadcn", "k8s", "kubernetes", "helm", "stack-trace", "docstring",
            "brotli", "zstd",
        ],
    },
    Category {
        slug: "utilities",
        title: "Utilities",
        blurb: "Handy everyday tools that don't fit a single box — validators, \
                formatters and more.",
        tags: &[],
        slug_words: &[],
    },
];

/// A category together with its member tools, ready for hub rendering.
pub struct Hub<'a> {
    pub category: &'static Category,
    pub members: Vec<&'a ToolMeta>,
}

impl Category {
    fn matches(&self, meta: &ToolMeta) -> bool {
        let tag_hit = meta
            .tags
            .iter()
            .any(|t| self.tags.contains(&t.trim().to_lowercase().as_str()));
        // Keywords match whole hyphen-separated slug segments: a plain word
        // must equal one segment, and a hyphenated keyword must equal a run
        // of adjacent segments (so "stack-trace" matches stack-trace-analyzer
        // but not haystack-tracer).
        let segments: Vec<&str> = meta.slug.split('-').collect();
        tag_hit
            || self.slug_words.iter().any(|kw| {
                let parts: Vec<&str> = kw.split('-').collect();
                segments.windows(parts.len()).any(|w| w == parts.as_slice())
            })
    }
}

/// Every category the tool belongs to, in taxonomy order — never empty
/// (falls back to the last, rule-less `utilities` category).
pub fn categories_for(meta: &ToolMeta) -> Vec<&'static Category> {
    let matched: Vec<&'static Category> =
        CATEGORIES.iter().filter(|c| c.matches(meta)).collect();
    if matched.is_empty() {
        vec![CATEGORIES.last().expect("taxonomy is non-empty")]
    } else {
        matched
    }
}

/// The tool's primary category: its first match in taxonomy order.
pub fn primary_category(meta: &ToolMeta) -> &'static Category {
    categories_for(meta)[0]
}

/// Group tools into hubs, in taxonomy order, keeping only non-empty
/// categories. Member order preserves the input (slug-sorted) order, so hub
/// pages and `_hubs.json` are deterministic.
pub fn build_hubs(metas: &[ToolMeta]) -> Vec<Hub<'_>> {
    CATEGORIES
        .iter()
        .map(|category| Hub {
            category,
            members: metas
                .iter()
                .filter(|m| categories_for(m).iter().any(|c| c.slug == category.slug))
                .collect(),
        })
        .filter(|hub| !hub.members.is_empty())
        .collect()
}

/// Hubs and tool pages share the `/tools/<slug>/` namespace: a category slug
/// that equals any block slug would silently overwrite (or be overwritten by)
/// that tool's page, so the build must fail loudly instead.
pub fn check_slug_collisions<'a, I>(block_slugs: I) -> Result<(), String>
where
    I: IntoIterator<Item = &'a str>,
{
    for slug in block_slugs {
        if CATEGORIES.iter().any(|c| c.slug == slug) {
            return Err(format!(
                "category slug '{slug}' collides with block '{slug}' — hub pages and tool \
                 pages share the /tools/ namespace; rename the category in categories.rs"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(slug: &str, tags: &[&str]) -> ToolMeta {
        let tags_toml = tags
            .iter()
            .map(|t| format!("\"{t}\""))
            .collect::<Vec<_>>()
            .join(", ");
        ToolMeta::from_toml(&format!(
            r#"
slug          = "{slug}"
title         = "t"
description   = "d"
tags          = [{tags_toml}]
h1            = "h"
hero_subtitle = "s"
wasm          = "w"
export        = "run"
output_label  = "o"
format        = "text"
"#
        ))
        .unwrap()
    }

    #[test]
    fn assigns_by_tag_and_by_slug_word() {
        // tag rule: "audio" tag → audio, even without an audio slug word
        let m = tool("waveform-image", &["audio", "png"]);
        let cats: Vec<&str> = categories_for(&m).iter().map(|c| c.slug).collect();
        assert_eq!(cats[0], "audio", "audio tag wins as primary (taxonomy order)");
        assert!(cats.contains(&"image"), "slug word 'image' adds image membership");

        // slug-word rule: hyphen-separated word match, not substring
        let m = tool("image-resize", &[]);
        assert_eq!(primary_category(&m).slug, "image");
    }

    #[test]
    fn hyphenated_keyword_matches_adjacent_segments_only() {
        // "data-uri" (hyphenated) matches data-uri-encode as adjacent segments…
        let m = tool("data-uri-encode", &[]);
        assert_eq!(primary_category(&m).slug, "encoding");
        // …while plain "uri" must NOT pull parse-uri into encoding: it lands
        // in network via its own word rule.
        let m = tool("parse-uri", &[]);
        assert_eq!(primary_category(&m).slug, "network");
        // …and a hyphenated keyword never matches inside a longer word
        let m = tool("haystack-tracer", &[]);
        assert!(!categories_for(&m).iter().any(|c| c.slug == "developer"));
        let m = tool("mywebhook-signatures", &[]);
        assert!(!categories_for(&m).iter().any(|c| c.slug == "security"));
    }

    #[test]
    fn multi_membership_keeps_taxonomy_order_and_first_is_primary() {
        // "extract-audio-from-video": audio (first) + video — primary is audio.
        let m = tool("extract-audio-from-video", &["audio", "video"]);
        let cats: Vec<&str> = categories_for(&m).iter().map(|c| c.slug).collect();
        assert_eq!(cats, vec!["audio", "video"]);
        assert_eq!(primary_category(&m).slug, "audio");
    }

    #[test]
    fn unmatched_tool_falls_back_to_utilities() {
        // a synthetic slug no rule can ever claim (real ex-examples like
        // iban-validator keep gaining keywords as the fallback guard tightens)
        let m = tool("frobnicate-gadget", &["frobnication", "gadgetry"]);
        let cats = categories_for(&m);
        assert_eq!(cats.len(), 1);
        assert_eq!(cats[0].slug, "utilities");
    }

    #[test]
    fn tag_matching_is_case_insensitive_and_trimmed() {
        let m = tool("some-tool", &[" Audio "]);
        assert_eq!(primary_category(&m).slug, "audio");
    }

    #[test]
    fn assignment_is_deterministic() {
        let m = tool("hash-text", &["hash", "hex", "base64", "cryptography"]);
        let a: Vec<&str> = categories_for(&m).iter().map(|c| c.slug).collect();
        let b: Vec<&str> = categories_for(&m).iter().map(|c| c.slug).collect();
        assert_eq!(a, b);
        assert_eq!(a[0], "security", "hash tools are security-primary");
    }

    #[test]
    fn build_hubs_groups_in_taxonomy_order_and_drops_empty() {
        let metas = vec![
            tool("audio-convert", &["audio"]),
            tool("video-trim", &["video"]),
            tool("frobnicate-gadget", &[]),
        ];
        let hubs = build_hubs(&metas);
        let slugs: Vec<&str> = hubs.iter().map(|h| h.category.slug).collect();
        assert_eq!(slugs, vec!["audio", "video", "utilities"]);
        assert_eq!(hubs[0].members[0].slug, "audio-convert");
    }

    #[test]
    fn category_slug_collision_fails_the_build() {
        // simulated collision: a block named after a category slug
        let err = check_slug_collisions(["calculator", "audio"]).unwrap_err();
        assert!(err.contains("'audio'"), "collision names the offending slug: {err}");
        assert!(err.contains("/tools/"), "explains the shared namespace: {err}");
        // no collision → ok
        check_slug_collisions(["calculator", "hash-text"]).unwrap();
    }

    #[test]
    fn category_slugs_are_unique() {
        let mut slugs: Vec<&str> = CATEGORIES.iter().map(|c| c.slug).collect();
        slugs.sort_unstable();
        slugs.dedup();
        assert_eq!(slugs.len(), CATEGORIES.len(), "duplicate category slug");
    }

    #[test]
    fn webhook_signature_keyword_does_not_claim_every_webhook_tool() {
        // only signing/verification tools are security; a generic webhook tool
        // must not be pulled into the security hub by a bare "webhook" word
        let m = tool("webhook-signature-generator", &[]);
        assert_eq!(primary_category(&m).slug, "security");
        // not merely non-primary: security must not appear at all
        let m = tool("webhook-payload-viewer", &[]);
        assert!(
            !categories_for(&m).iter().any(|c| c.slug == "security"),
            "a generic webhook tool must not join the security hub"
        );
    }

    /// The real tool population, or `None` in a crate-only checkout where
    /// blocks/ is absent (the real-population tests then skip).
    fn real_metas() -> Option<Vec<ToolMeta>> {
        let blocks = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../blocks");
        if !blocks.is_dir() {
            return None;
        }
        let metas = crate::collect_tool_metas(&blocks).expect("collect metas");
        assert!(!metas.is_empty());
        Some(metas.into_iter().map(|(_, m)| m).collect())
    }

    /// Pins the full category list of real tools whose placement is easy to
    /// break with an over-broad slug word (e.g. "weight", "ratio", "chart",
    /// "decompress" were all rejected for re-homing these). A pinned tool
    /// that is renamed or removed fails the test, so the pin is updated
    /// deliberately instead of silently checking nothing.
    #[test]
    fn real_population_pins_sensitive_categories() {
        let Some(metas) = real_metas() else { return };
        let expected: &[(&str, &[&str])] = &[
            // must not drift into math / data via generic words
            ("page-weight-analyzer", &["developer"]),
            ("boxplot-chart", &["math"]),
            ("histogram-chart", &["math"]),
            ("pareto-chart", &["image"]),
            ("radar-chart", &["image"]),
            ("video-aspect-ratio-fix", &["video"]),
            ("aspect-ratio-validator", &["data"]),
            ("lznt1-decompress", &["security"]),
            // rescued from the utilities fallback by this taxonomy
            ("accent-stripper", &["text"]),
            ("child-growth-percentile", &["math"]),
            ("ideal-gas-law", &["math"]),
            ("ohms-law", &["math"]),
            ("running-pace", &["math"]),
            ("ieee754-float-inspector", &["encoding"]),
            ("dna-reverse-complement", &["data"]),
            ("docstring-stub-generator", &["developer"]),
            ("k8s-manifest-scaffold", &["developer"]),
            ("stack-trace-analyzer", &["developer"]),
            ("brotli-decompress", &["developer"]),
            ("zstd-decompress", &["developer"]),
            ("webhook-signature-generator", &["security"]),
        ];
        let mut mismatches = Vec::new();
        for (slug, want) in expected {
            let Some(m) = metas.iter().find(|m| m.slug == *slug) else {
                mismatches.push(format!("{slug}: pinned tool not found in blocks/ — update the pin"));
                continue;
            };
            let got: Vec<&str> = categories_for(m).iter().map(|c| c.slug).collect();
            if got != *want {
                mismatches.push(format!("{slug}: expected {want:?}, got {got:?}"));
            }
        }
        assert!(mismatches.is_empty(), "category drift:\n{}", mismatches.join("\n"));
    }

    /// Guard on the REAL tool population (skipped when blocks/ is absent,
    /// e.g. in a crate-only checkout): every tool must land somewhere, and
    /// the `utilities` fallback must stay small — a growing fallback means
    /// the match rules need new keywords, not that tools are uncategorizable.
    #[test]
    fn real_population_fallback_stays_small() {
        let Some(metas) = real_metas() else { return };
        let hubs = build_hubs(&metas);
        for hub in &hubs {
            eprintln!("{:<12} {:>3} tools", hub.category.slug, hub.members.len());
        }
        let fallback_members: Vec<&str> = hubs
            .iter()
            .find(|h| h.category.slug == "utilities")
            .map_or_else(Vec::new, |h| h.members.iter().map(|m| m.slug.as_str()).collect());
        let fallback = fallback_members.len();
        eprintln!("fallback (utilities): {fallback} — {fallback_members:?}");
        assert!(
            fallback <= 20,
            "{fallback} tools fell through to the utilities fallback — tighten the \
             category match rules in categories.rs"
        );
    }
}
