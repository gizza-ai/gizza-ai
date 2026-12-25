//! gizza-ai/note-frequency-converter: note names, MIDI numbers and frequencies. Thin wrapper: the
//! chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_note_frequency_converter_core as core;
use serde::Deserialize;
use wafer_sdk::*;

#[derive(Deserialize, Default)]
enum MiddleC {
    C3,
    #[default]
    C4,
    C5,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "lowercase")]
enum Spelling {
    #[default]
    Sharps,
    Flats,
}

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    input: String,
    #[serde(default)]
    a4: Option<f64>,
    #[serde(default)]
    middle_c: Option<MiddleC>,
    #[serde(default)]
    spelling: Option<Spelling>,
}

fn run(a: Args) -> Result<core::Output, SkillError> {
    let options = core::Options {
        a4: a.a4.unwrap_or(440.0),
        middle_c: match a.middle_c.unwrap_or_default() {
            MiddleC::C3 => 3,
            MiddleC::C4 => 4,
            MiddleC::C5 => 5,
        },
        flats: matches!(a.spelling, Some(Spelling::Flats)),
    };
    core::convert(&a.input, &options).map_err(SkillError::InvalidArgs)
}

const INPUT: &str = "One or more notes, frequencies or MIDI numbers, separated by commas, spaces or new lines; the kinds can be mixed: \"A4, Bb3, 442.5 Hz, MIDI 60\". Notes need an octave: letter A-G, optional # ## b bb, octave number (F#3, E#4, Cb4, C-1). The octave changes at C, so Cb4 is B3 and B#3 is C4. B is the English B; German H is refused. Frequencies are 1 to 100000 Hz, in Hz or kHz; a number without a unit is read as Hz, so write \"MIDI 60\" for MIDI number 60 (0 to 127). Cents can follow any entry with a sign: \"A4 +20 cents\" (at most 1200). Use a point for decimals, no thousands separators, and a space after commas between numbers: 1,500 and 1 500 are refused as unclear. No ranges, no chords. At most 500 entries and 10000 characters.";
const A4: &str = "Tuning reference: frequency in Hz of the A above middle C (MIDI 69), 300 to 600. Default 440 (ISO 16). Others in use: 442 or 443 (many orchestras), 432, 415 (baroque). For middle C = 256 Hz use 430.539. With middle_c C3 or C5 this same A is called A3 or A5.";
const MIDDLE_C: &str = "Octave number of middle C (MIDI 60), for reading and writing note names. C4 (default) is scientific pitch notation. Use C3 if the names come from Yamaha gear or a program that calls MIDI 60 C3, and C5 for programs that start at C0 = MIDI 0.";
const SPELLING: &str = "Names for black keys found from a frequency or MIDI number: sharps (default, C#4) or flats (Db4). The other name is in same_as. A note you enter keeps its own name.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("input").required().describe(INPUT))
        .param(Param::number("a4").default(440.0).min(core::A4_MIN).max(core::A4_MAX).describe(A4))
        .param(Param::enumv("middle_c", ["C4", "C3", "C5"]).default("C4").describe(MIDDLE_C))
        .param(Param::enumv("spelling", ["sharps", "flats"]).default("sharps").describe(SPELLING))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct NoteFrequencyConverter;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/note-frequency-converter",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert note names and MIDI numbers to Hz, and Hz to the nearest note with cents, at any A4 tuning",
    skill(
        description = "Convert musical notes to frequencies and frequencies to the nearest note. Twelve-tone equal temperament: f = a4 x 2^((n - 69) / 12), where n is the MIDI number. Takes note names in scientific pitch notation (A4, F#3, Bb2), frequencies in Hz or kHz and MIDI numbers, one or up to 500 at a time. Returns summary, a4_hz, middle_c, results and notes. Each result has input (as it was read), frequency_hz, note (the nearest), same_as (the other name of a black key or of names such as E#4, else null), midi (null outside 0 to 127), cents (from the nearest note to the frequency, -50 to 50: positive is sharp, negative is flat) and note_frequency_hz (the nearest note itself). notes say how unclear input was read, such as 60 as 60 Hz and not as MIDI note 60. No other temperaments, chords or audio; for scales and chords use scale-chord-finder.",
        parameters = schema_json()
    ),
)]
impl NoteFrequencyConverter {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "note-frequency-converter", run) {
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
                "input": { "type": "string", "description": INPUT },
                "a4": { "type": "number", "minimum": 300, "maximum": 600, "default": 440.0, "description": A4 },
                "middle_c": { "type": "string", "enum": ["C4", "C3", "C5"], "default": "C4", "description": MIDDLE_C },
                "spelling": { "type": "string", "enum": ["sharps", "flats"], "default": "sharps", "description": SPELLING }
            },
            "required": ["input"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "note-frequency-converter", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// 440 to 442 Hz is 7.85 cents (1200 x log2(442 / 440), as in published tuning tables).
    #[test]
    fn response() {
        assert_eq!(call(json!({ "input": "442" })).unwrap(), json!({
            "summary": "442 Hz is nearest to A4, 7.85 cents sharp",
            "a4_hz": 440.0, "middle_c": "C4",
            "results": [{
                "input": "442 Hz", "frequency_hz": 442.0, "note": "A4", "same_as": null, "midi": 69,
                "cents": 7.85, "note_frequency_hz": 440.0
            }],
            "notes": []
        }));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_ENTRIES, core::MAX_CENTS), (10_000, 500, 1200.0));
        assert_eq!((core::HZ_MIN, core::HZ_MAX), (1.0, 100_000.0));
        let midi = |body: Value| -> Vec<Value> {
            call(body).unwrap()["results"].as_array().unwrap().iter().map(|r| r["midi"].clone()).collect()
        };
        assert_eq!(midi(json!({ "input": "A4, Bb3, 442.5 Hz, MIDI 60" })), [69, 58, 69, 60]);
        assert_eq!(midi(json!({ "input": "F#3 E#4 Cb4 B3 B#3 C4 C-1" })), [54, 65, 59, 59, 60, 60, 0]);
        assert_eq!(midi(json!({ "input": "C3", "middle_c": "C3" })), [60]);
        assert_eq!(midi(json!({ "input": "C0", "middle_c": "C5" })), [0]);
        let c = call(json!({ "input": "C4", "a4": 430.539 })).unwrap();
        assert!((c["results"][0]["frequency_hz"].as_f64().unwrap() - 256.0).abs() < 0.0005);
        for (spelling, note, other) in [("sharps", "C#4", "Db4"), ("flats", "Db4", "C#4")] {
            let r = call(json!({ "input": "MIDI 61", "spelling": spelling })).unwrap()["results"][0].clone();
            assert_eq!((&r["note"], &r["same_as"]), (&json!(note), &json!(other)));
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "The input is empty"),
            (json!({ "input": "A4", "a4": 44 }), "a4 must be from 300 to 600 Hz"),
            (json!({ "input": "A4", "middle_c": "C6" }), "unknown variant `C6`"),
            (json!({ "input": "A4", "tuning": 432 }), "unknown field `tuning`"),
            (json!({ "input": "1,500" }), "more than one way"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
