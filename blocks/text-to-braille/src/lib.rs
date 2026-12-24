//! gizza-ai/text-to-braille: print to uncontracted (Grade 1) Unified English Braille. Thin
//! wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_text_to_braille_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(deserialize_with = "text")]
    text: String,
    #[serde(default)]
    format: Option<String>,
    #[serde(default)]
    capitals: Option<bool>,
    #[serde(default)]
    cells_per_line: Option<f64>,
}

/// A text such as 2027 may arrive as a number.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        _ => Err(serde::de::Error::custom("text must be a string")),
    }
}

fn run(a: Args) -> Result<core::Braille, SkillError> {
    let translate = || {
        let width = a.cells_per_line.unwrap_or(0.0);
        if width.fract() != 0.0 || !(0.0..=core::MAX_WIDTH as f64).contains(&width) {
            return Err(format!("cells_per_line is {width}. Use a whole number from {} to {}, or 0 to keep the lines of the text.", core::MIN_WIDTH, core::MAX_WIDTH));
        }
        let format = core::Format::parse(a.format.as_deref().unwrap_or(""))?;
        core::translate(&a.text, core::Options { format, capitals: a.capitals.unwrap_or(true), width: width as usize })
    };
    translate().map_err(SkillError::InvalidArgs)
}

const TEXT: &str = "Text to translate, at most 20000 characters. Letters A to Z with accents, Greek letters, digits, punctuation, currency and common math signs. Other scripts (Cyrillic, Chinese, Arabic) and text that is already braille are an error. Line breaks are kept; several spaces become one. Print is followed as typed: - is a hyphen (for a minus sign use −), x is a letter (for times use ×), 1/2 has a slash (½ is a fraction), and 4 500 000 with normal spaces is three numbers (with commas or no-break spaces it is one). An emoji or other symbol without a braille sign gets a placeholder and a note; at most 7 different ones, and at most 3 different accents without a sign.";
const FORMAT: &str = "unicode (default): braille characters such as ⠓⠊, to read or paste. brf: the same cells as Braille ASCII (,HELLO), the text of a .brf file for embossers; it has no page breaks. dots: dot numbers, cells joined by hyphens, words separated by spaces (6-125-24).";
const CAPITALS: &str = "true (default) writes the signs for capital letters: ⠠ before a letter, ⠠⠠ before a word, ⠠⠠⠠ and ⠠⠄ around three or more words. false leaves them all out, so that Hello and hello are the same.";
const WIDTH: &str = "Fold lines between words so that none is longer than this number of cells: 20 to 100. Embossers often use 40. 0 (default) keeps the lines of the text. A word longer than a line is divided, with ⠐ at the end of the line and a note.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("text").required().describe(TEXT))
        .param(Param::enumv("format", ["unicode", "brf", "dots"]).default("unicode").describe(FORMAT))
        .param(Param::boolean("capitals").default(true).describe(CAPITALS))
        .param(Param::integer("cells_per_line").default(0).min(0.0).max(core::MAX_WIDTH as f64).describe(WIDTH))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct TextToBraille;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/text-to-braille",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Translate text into Grade 1 (uncontracted) Unified English Braille",
    skill(
        description = "Translate text into uncontracted (Grade 1) Unified English Braille (UEB), as Unicode braille, BRF for embossers, or dot numbers. Follows the Rules of UEB, third edition 2024: capital signs for letters, words and passages, number signs, opening and closing quotation marks, accents, currency and common math signs. Returns braille (use it unchanged), signs (what the extra cells such as ⠠ and ⠼ mean) and notes. Read the notes and tell the user about any that matter: they say how unclear input was read and which symbols have only a placeholder. Not supported: Grade 2 (contracted) braille, braille back to text, the braille codes of other languages, music, and Nemeth math. Accented words in an English text are fine, but a whole text in French or German needs the code of that language. Have signs and labels for the public checked by a braille reader before they are made.",
        parameters = schema_json()
    ),
)]
impl TextToBraille {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "text-to-braille", run) {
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
                "format": { "type": "string", "enum": ["unicode", "brf", "dots"], "default": "unicode", "description": FORMAT },
                "capitals": { "type": "boolean", "default": true, "description": CAPITALS },
                "cells_per_line": { "type": "integer", "minimum": 0, "maximum": 100, "default": 0, "description": WIDTH }
            },
            "required": ["text"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "text-to-braille", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Cells: liblouis 3.33.0, table en-ueb-g1.ctb.
    #[test]
    fn response() {
        let r = call(json!({ "text": "Hello World 123" })).unwrap();
        assert_eq!(r["braille"], "⠠⠓⠑⠇⠇⠕ ⠠⠺⠕⠗⠇⠙ ⠼⠁⠃⠉");
        assert_eq!(r["signs"].as_array().unwrap().len(), 2);
        assert!(r.get("notes").is_none());
        let r = call(json!({ "text": "Hello World 123", "format": "brf", "capitals": false, "cells_per_line": 20.0 })).unwrap();
        assert_eq!(r["braille"], "HELLO WORLD #ABC");
        assert_eq!(call(json!({ "text": 2027 })).unwrap()["braille"], "⠼⠃⠚⠃⠛");
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MIN_WIDTH, core::MAX_WIDTH), (20_000, 20, 100));
        let cells = |body: Value| call(body).unwrap()["braille"].as_str().unwrap().to_string();
        assert_eq!(cells(json!({ "text": "Hi", "format": "dots" })), "6-125-24");
        assert_eq!(cells(json!({ "text": "Hello", "format": "brf" })), ",HELLO");
        assert_eq!(cells(json!({ "text": "hi" })), "⠓⠊");
        assert_eq!(cells(json!({ "text": "4,500,000" })).matches('⠼').count(), 1);
        assert_eq!(cells(json!({ "text": "4 500 000" })).matches('⠼').count(), 3);
        assert!(call(json!({ "text": "ok 😀" })).unwrap()["notes"][0].as_str().unwrap().contains("😀"));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "missing field `text`"),
            (json!({ "text": "" }), "Enter the text"),
            (json!({ "text": "a", "grade": 2 }), "unknown field `grade`"),
            (json!({ "text": "a", "format": "svg" }), "unicode, brf or dots"),
            (json!({ "text": "a", "cells_per_line": 40.5 }), "whole number from 20 to 100"),
            (json!({ "text": "a", "cells_per_line": -1 }), "whole number from 20 to 100"),
            (json!({ "text": "a", "cells_per_line": 10 }), "Use 20 to 100"),
            (json!({ "text": "日本" }), "Other scripts"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
