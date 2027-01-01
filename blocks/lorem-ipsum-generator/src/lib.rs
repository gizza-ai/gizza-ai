//! gizza-ai/lorem-ipsum-generator: placeholder text by paragraphs, sentences, words or
//! characters. Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_lorem_ipsum_generator_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    count: i64,
    #[serde(default)]
    unit: Option<String>,
    #[serde(default)]
    start: Option<String>,
    #[serde(default)]
    format: Option<String>,
    #[serde(default)]
    seed: Option<i64>,
}

#[derive(Serialize)]
struct Resp {
    text: String,
    words: usize,
    sentences: usize,
    paragraphs: usize,
    characters: usize,
    characters_without_spaces: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    characters_with_tags: Option<usize>,
    seed: i64,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let text = |o: &Option<String>| o.clone().unwrap_or_default();
    let seed = a.seed.unwrap_or(core::DEFAULT_SEED);
    let g = core::generate(a.count, &text(&a.unit), &text(&a.start), &text(&a.format), seed).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        text: g.text,
        words: g.counts.words,
        sentences: g.counts.sentences,
        paragraphs: g.counts.paragraphs,
        characters: g.counts.characters,
        characters_without_spaces: g.counts.characters_without_spaces,
        characters_with_tags: g.characters_with_tags,
        seed,
        notes: g.notes,
    })
}

const COUNT: &str = "How many of the unit to make, as a whole number in digits only (1500, not 1,500). Limits per request: 200 paragraphs, 1000 sentences, 10000 words, or 2 to 100000 characters. Zero, negative numbers and more than the limit are an error.";
const UNIT: &str = "What count counts; there is no default. paragraphs: 4 to 7 sentences each. sentences: 6 to 14 words each, in one paragraph; those of the standard passage have up to 19. words: exactly that many, in one paragraph; the last sentence is shortened if needed, and a note says so. characters: exactly that many, in one paragraph, with spaces and punctuation but without HTML tags; it always ends with a whole word and a full stop, and a note says if the ending was fitted for that.";
const START: &str = "How the text begins. passage (default): the whole standard passage, from \"Lorem ipsum dolor sit amet\" to \"id est laborum.\" (69 words, 4 sentences), then random text; a shorter request gives the first part of it, and with paragraphs the passage is the first paragraph. opening: only \"Lorem ipsum dolor sit amet, consectetur adipiscing elit.\", then random text. random: no classic text. Fewer than 8 characters may be too short to begin with \"Lorem\"; a note says so.";
const FORMAT: &str = "plain (default): a blank line between paragraphs. html: each paragraph in <p>...</p> on its own line. markdown: the same text as plain, because Markdown also separates paragraphs with a blank line. The words are the same in every format.";
const SEED: &str = "Picks the random text: the same request with the same seed always gives the same text, here and on the web page. Whole number from 0 to 4294967295, default 1. Change it to get other text; 0 is a seed like any other. It does not change the classic text, so one paragraph with start=passage is the same for every seed.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::integer("count").required().min(1.0).max(100_000.0).describe(COUNT))
        .param(Param::enumv("unit", core::UNITS).required().describe(UNIT))
        .param(Param::enumv("start", core::STARTS).default("passage").describe(START))
        .param(Param::enumv("format", core::FORMATS).default("plain").describe(FORMAT))
        .param(Param::integer("seed").min(0.0).max(core::MAX_SEED as f64).default(core::DEFAULT_SEED).describe(SEED))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct LoremIpsumGenerator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/lorem-ipsum-generator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Generate lorem ipsum placeholder text by paragraphs, sentences, words or characters",
    skill(
        description = "Generate lorem ipsum placeholder (dummy, filler) text: an exact number of paragraphs, sentences, words or characters, as plain text, HTML paragraphs or Markdown. By default it begins with the standard passage, word for word; the rest is random Latin words from the passage and from Cicero, without meaning. The same request with the same seed always gives the same text. Returns text, the real counts (words, sentences, paragraphs, characters with spaces and with the blank lines between paragraphs, characters_without_spaces), characters_with_tags for HTML, seed, and notes. The counts are for the text without HTML tags. Only paragraphs gives more than one paragraph. For names, addresses and other test records use fake-data-generator.",
        parameters = schema_json()
    ),
)]
impl LoremIpsumGenerator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "lorem-ipsum-generator", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored = json!({
            "type": "object",
            "properties": {
                "count": { "type": "integer", "minimum": 1, "maximum": 100000, "description": COUNT },
                "unit": { "type": "string", "enum": ["paragraphs", "sentences", "words", "characters"], "description": UNIT },
                "start": { "type": "string", "enum": ["passage", "opening", "random"], "default": "passage", "description": START },
                "format": { "type": "string", "enum": ["plain", "html", "markdown"], "default": "plain", "description": FORMAT },
                "seed": { "type": "integer", "minimum": 0, "maximum": 4294967295u32, "default": 1, "description": SEED }
            },
            "required": ["count", "unit"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "lorem-ipsum-generator", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        let r = call(json!({ "count": 5, "unit": "words", "format": "html" })).unwrap();
        assert_eq!(r["text"], "<p>Lorem ipsum dolor sit amet.</p>");
        assert_eq!(
            (&r["words"], &r["sentences"], &r["paragraphs"], &r["characters"], &r["characters_without_spaces"], &r["characters_with_tags"], &r["seed"]),
            (&json!(5), &json!(1), &json!(1), &json!(27), &json!(23), &json!(34), &json!(1))
        );
        let r = call(json!({ "count": 2, "unit": "paragraphs", "start": null, "format": null, "seed": null })).unwrap();
        assert_eq!((r.get("characters_with_tags"), &r["notes"], &r["paragraphs"]), (None, &json!([]), &json!(2)));
    }

    /// The limits in the descriptions are those of core.
    #[test]
    fn descriptions_are_true() {
        for (unit, limit) in core::UNITS.into_iter().zip(core::LIMITS) {
            assert!(COUNT.contains(&format!("{limit} {unit}")), "{unit}");
            assert!(call(json!({ "count": limit + 1, "unit": unit })).is_err());
        }
        assert!(COUNT.contains(&format!("or {} to", core::MIN_CHARACTERS)));
        assert!(SEED.contains(&core::MAX_SEED.to_string()));
    }

    #[test]
    fn wrong_types_and_names() {
        assert!(call(json!({ "unit": "words" })).unwrap_err().contains("missing field `count`"));
        assert!(call(json!({ "count": 5 })).unwrap_err().contains("5 of what?"));
        assert!(call(json!({ "count": 5, "units": "words" })).unwrap_err().contains("unknown field `units`"));
        assert!(call(json!({ "count": 2.5, "unit": "words" })).is_err());
        assert!(call(json!({ "count": "1,500", "unit": "words" })).is_err());
    }
}
