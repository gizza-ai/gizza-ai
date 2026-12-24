//! gizza-ai/keyword-density: density of words, phrases and target keywords in a text or HTML
//! page. Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_keyword_density_core as core;
use serde::Deserialize;
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    text: String,
    keyword: Option<String>,
    min_density: Option<Value>,
    max_density: Option<Value>,
    format: Option<String>,
    language: Option<String>,
    max_phrase: Option<Value>,
    min_count: Option<Value>,
    top: Option<Value>,
}

/// The command line sends what is not a number, such as 3%, as text. Reading it here instead
/// of in serde gives an error with the name of the parameter.
fn number(name: &str, value: Option<Value>, default: f64) -> Result<f64, SkillError> {
    let text = match value {
        None | Some(Value::Null) => return Ok(default),
        Some(Value::String(s)) if s.trim().is_empty() => return Ok(default),
        Some(Value::String(s)) => s,
        Some(other) => other.to_string(),
    };
    core::number(name, &text, default).map_err(SkillError::InvalidArgs)
}

fn run(a: Args) -> Result<core::Analysis, SkillError> {
    let d = core::Options::default();
    let options = core::Options {
        format: a.format.as_deref().unwrap_or(d.format),
        language: a.language.as_deref().unwrap_or(d.language),
        min_density: number("min_density", a.min_density, d.min_density)?,
        max_density: number("max_density", a.max_density, d.max_density)?,
        max_phrase: number("max_phrase", a.max_phrase, d.max_phrase)?,
        min_count: number("min_count", a.min_count, d.min_count)?,
        top: number("top", a.top, d.top)?,
    };
    core::analyze(&a.text, a.keyword.as_deref().unwrap_or(""), &options).map_err(SkillError::InvalidArgs)
}

const TEXT: &str = "The text, or the HTML source of a page, at most 500000 characters. Not a web address: pages are not fetched, so get the page first (for example with web-fetch) and pass its HTML or text. In HTML only the visible text counts. Left out are comments, alt texts and other attributes, and everything inside script, style, title, textarea, iframe, noscript, noembed, noframes, template, canvas, video, audio, datalist, svg and math elements, and object elements with a data attribute. If the closing tag of such an element is missing, the text after it can be lost, with a note. Text hidden by CSS does count, and so do menus and footers, with a note. Capitals are ignored. Hyphens separate words (\"long-tail\" is 2 words); \"don't\", \"1,500\", \"C++\" and \"C#\" are 1 word; + and # after longer words are ignored (\"Disney+\" is \"disney\"), except in names such as \"Notepad++\". Web addresses in the text are left out. Chinese, Japanese, Thai, Lao, Khmer and Burmese need spaces between the words.";
const KEYWORD: &str = "Target keyword or phrase to rate as under-optimized, within the range or over-optimized, such as \"running shoes\". Up to 10, separated by commas, semicolons or line breaks (\"2024,2025\" is 2 keywords, but \"1,500\" and a number with a comma that is in the text are 1; use semicolons to separate such numbers), with at most 10 words each and 1000 characters in total. Put a phrase with a comma in double quotes: \"\\\"New York, NY\\\"\"; in a list, a quotation mark without a partner is an error, except for inches as in 27\". Only the exact words in this order count, without punctuation other than hyphens and similar signs between them. Plurals, accents and spellings such as \"ecommerce\" for \"e-commerce\" are listed as other_forms and not counted; add them as keywords of their own if needed. Leave empty to get only the tables.";
const MIN: &str = "Lowest density in percent that is not under-optimized, from 0 to 100 (0.5 means 0.5%). The default range of 0.5 to 3 is a rule of thumb of SEO tools; Google publishes no number.";
const MAX: &str = "Highest density in percent that is not over-optimized, from 0.01 to 100 (3 means 3%, 0.03 means 0.03%). A single use is never flagged as over.";
const FORMAT: &str = "How to read text: auto (default) takes it as HTML if it starts with an HTML tag, has a closing tag such as </p>, or has a <br> right after a word, otherwise as plain text, with a note if it has other tags or codes such as &rarr;. A lone <title>, <script> or other tag whose content is left out does not make it HTML. text counts the letters of tags and codes as words; html reads them as a browser does. read_as in the result says which was used.";
const LANGUAGE: &str = "Language of the stop words (the, of, and) that are left out of the tables: single stop words, and phrases that start or end with one. They still count as words of the text, and a target keyword can contain them. With french and italian, l'eau is 2 words, but aujourd'hui is 1. none shows every word.";
const MAX_PHRASE: &str = "Longest phrase for the tables in words, from 1 to 5. The default 3 gives tables of single words, 2-word and 3-word phrases. Phrases do not cross punctuation or empty lines.";
const MIN_COUNT: &str = "Leave out of the tables what is used fewer times than this, from 1 to 1000.";
const TOP: &str = "Rows per table, from 1 to 100, most used first.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("text").required().describe(TEXT))
        .param(Param::string("keyword").default("").describe(KEYWORD))
        .param(Param::number("min_density").default(0.5).min(0.0).max(100.0).describe(MIN))
        .param(Param::number("max_density").default(3.0).min(0.01).max(100.0).describe(MAX))
        .param(Param::enumv("format", core::FORMATS).default("auto").describe(FORMAT))
        .param(Param::enumv("language", core::LANGUAGES).default("english").describe(LANGUAGE))
        .param(Param::integer("max_phrase").default(3).min(1.0).max(core::MAX_PHRASE as f64).describe(MAX_PHRASE))
        .param(Param::integer("min_count").default(2).min(1.0).max(core::MAX_MIN_COUNT as f64).describe(MIN_COUNT))
        .param(Param::integer("top").default(10).min(1.0).max(core::MAX_TOP as f64).describe(TOP))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct KeywordDensity;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/keyword-density",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Keyword and phrase density of a text or page, with under/over-optimization flags",
    skill(
        description = "Analyze the keyword density of a text or HTML page: how often a target keyword or phrase is used, whether that is under-optimized, within the range or over-optimized (default range 0.5% to 3%, a rule of thumb, not a Google limit), and tables of the most used words and phrases. density_percent is uses ÷ all words × 100, stop words included, also for phrases; share_of_words_percent multiplies by the words in the phrase. Per keyword it returns count, status (not_found, under, within, over), uses_in_range (lowest and highest number of uses within the range at this length, or null), first_word_position, for HTML in_title, in_meta_description and in_h1, other_forms that were not counted (plurals, spellings), and notes on how unclear input was read. Below 100 words the percentages say little, and a note says so. Counts words only: it does not judge quality, synonyms or ranking. It does not fetch pages; pass the text or HTML.",
        parameters = schema_json()
    ),
)]
impl KeywordDensity {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "keyword-density", run) {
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
                "text": { "type": "string", "description": TEXT },
                "keyword": { "type": "string", "default": "", "description": KEYWORD },
                "min_density": { "type": "number", "default": 0.5, "minimum": 0, "maximum": 100, "description": MIN },
                "max_density": { "type": "number", "default": 3.0, "minimum": 0.01, "maximum": 100, "description": MAX },
                "format": { "type": "string", "enum": ["auto", "text", "html"], "default": "auto", "description": FORMAT },
                "language": { "type": "string", "enum": ["english", "spanish", "french", "german", "italian", "portuguese", "dutch", "russian", "none"], "default": "english", "description": LANGUAGE },
                "max_phrase": { "type": "integer", "default": 3, "minimum": 1, "maximum": 5, "description": MAX_PHRASE },
                "min_count": { "type": "integer", "default": 2, "minimum": 1, "maximum": 1000, "description": MIN_COUNT },
                "top": { "type": "integer", "default": 10, "minimum": 1, "maximum": 100, "description": TOP }
            },
            "required": ["text"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "keyword-density", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The examples and limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(TEXT.contains(&format!("at most {} characters", core::MAX_CHARS)));
        assert!(KEYWORD.contains(&format!("Up to {},", core::MAX_KEYWORDS)));
        assert!(KEYWORD.contains(&format!("at most {} words each and {} characters", core::MAX_KEYWORD_WORDS, core::MAX_KEYWORD_CHARS)));
        for (text, words) in [("long-tail", 2), ("don't", 1), ("1,500", 1), ("C++", 1), ("C#", 1), ("x https://example.com/a-b", 1), ("<p>x<!-- y --><script>z</script></p>", 1)] {
            assert_eq!(call(json!({ "text": text })).unwrap()["total_words"], words, "{text}");
        }
        // The page and the description name every element that is left out.
        let page = include_str!("../page/content.md");
        for name in core::left_out() {
            let data = if name == "object" { " data='x'" } else { "" };
            assert_eq!(call(json!({ "text": format!("<p>one <{name}{data}>two</{name}></p>") })).unwrap()["total_words"], 1, "{name}");
            let word = |c: char| !c.is_ascii_alphabetic();
            let list = |text: &str, from: &str| text.split(from).nth(1).unwrap().split('.').next().unwrap().split(word).any(|w| w == name);
            assert!(list(TEXT, "everything inside") && list(page, "everything inside"), "{name}");
        }
        for (text, words) in [("Disney+ disney", 1), ("Notepad++ notepad", 2)] {
            assert_eq!(call(json!({ "text": text })).unwrap()["different_words"], words, "{text}");
        }
        for (keyword, keywords) in [("2024,2025", 2), ("1,500", 1), ("1,5", 1), ("1;500", 2)] {
            assert_eq!(call(json!({ "text": "1,5 kg", "keyword": keyword })).unwrap()["keywords"].as_array().unwrap().len(), keywords, "{keyword}");
        }
        for (text, kind) in [("<h5>a", "html"), ("a</p>", "html"), ("a<br>b", "html"), ("a <br> b", "text"), ("<title> a", "text"), ("a &rarr;", "text")] {
            assert_eq!(call(json!({ "text": text })).unwrap()["read_as"], kind, "{text}");
        }
        assert_eq!(call(json!({ "text": "Aujourd'hui", "language": "french" })).unwrap()["total_words"], 1);
        assert_eq!(call(json!({ "text": "a", "max_density": "5%", "top": "" })).unwrap()["max_density_percent"], 5.0);
        let r = call(json!({ "text": "In New York, NY.", "keyword": "\"New York, NY\"" })).unwrap();
        assert_eq!(r["keywords"][0]["count"], 1);
        let r = call(json!({ "text": "Ecommerce", "keyword": "e-commerce" })).unwrap();
        assert_eq!((&r["keywords"][0]["count"], &r["keywords"][0]["other_forms"][0]["text"]), (&json!(0), &json!("ecommerce")));
        assert_eq!(call(json!({ "text": "l'eau", "language": "french" })).unwrap()["total_words"], 2);
        assert!(call(json!({ "text": "https://example.com" })).unwrap_err().contains("not fetched"));
    }

    /// 10 uses in 500 words are 2% (worked example of abacktools.com).
    #[test]
    fn response() {
        let text = format!("{}{}", "seo filler. ".repeat(10), "filler. ".repeat(480));
        let expected = json!({
            "summary": "\"SEO\": 2% (10 uses in 500 words), within 0.5% to 3%",
            "read_as": "text", "total_words": 500, "different_words": 2, "min_density_percent": 0.5, "max_density_percent": 3.0,
            "keywords": [{
                "keyword": "SEO", "count": 10, "density_percent": 2.0, "share_of_words_percent": 2.0, "status": "within",
                "uses_in_range": [3, 15], "first_word_position": 1,
                "notes": ["Capitals are ignored: \"seo\", without capitals, is 10 of the 10 uses."]
            }],
            "tables": [
                { "words": 1, "found": 2, "terms": [{ "term": "filler", "count": 490, "density_percent": 98.0 }] },
                { "words": 2, "found": 1, "terms": [{ "term": "seo filler", "count": 10, "density_percent": 2.0 }] }
            ]
        });
        assert_eq!(call(json!({ "text": text, "keyword": "SEO", "max_phrase": 2, "top": 1, "language": null })).unwrap(), expected);
    }

    #[test]
    fn wrong_arguments() {
        for (body, message) in [
            (json!({}), "text is empty"),
            (json!({ "text": "a", "top": 101 }), "from 1 to 100"),
            (json!({ "text": "a", "min_density": 5 }), "larger than max_density"),
            // The command line sends what is not a number as text.
            (json!({ "text": "a", "max_density": "abc" }), "max_density must be a percentage such as 3 or 3%, with a dot for decimals. Got \"abc\"."),
            (json!({ "text": "a", "top": "2.5" }), "top must be a whole number from 1 to 100"),
            (json!({ "text": "a", "min_count": "two" }), "min_count must be a whole number such as 2. Got \"two\"."),
            (json!({ "text": "a", "max_phrase": true }), "max_phrase must be a whole number such as 3. Got \"true\"."),
            (json!({ "text": "a", "url": "x" }), "unknown field `url`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
