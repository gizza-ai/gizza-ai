//! gizza-ai/decibel-calc: decibels to ratios, levels and back.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_decibel_calc_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    expression: String,
    #[serde(default, deserialize_with = "text")]
    kind: String,
    #[serde(default, deserialize_with = "text")]
    combine: String,
    #[serde(default, deserialize_with = "text")]
    impedance: String,
}

/// Agents often send 50 instead of "50".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => {
            let n = n.to_string();
            Ok(n.strip_suffix(".0").map(String::from).unwrap_or(n))
        }
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text, such as \"30 dBm in W\"")),
    }
}

fn run(a: Args) -> Result<core::Output, SkillError> {
    core::calculate(&core::Input { expression: &a.expression, kind: &a.kind, combine: &a.combine, impedance: &a.impedance }).map_err(SkillError::InvalidArgs)
}

const EXPRESSION: &str = "What to calculate, always with units. Ratio to dB: \"ratio 2 power\", \"ratio 0.5 voltage\", \"10 W / 2 W\", \"5 V / 1 V\". dB to ratio: \"3 dB power\", \"6 dB voltage\". Levels and values: \"30 dBm in W\", \"2 V in dBu\", \"94 dB SPL in Pa\", \"0 dBm in V at 50 ohm\". Separate sources: \"80 dB + 85 dB\" (86.19 dB), \"90 dB - 85 dB\", \"10 x 80 dB\" (ten equal sources). Gains in a chain: \"-10 dBm + 20 dB - 3 dB\", \"2 V + 6 dB\"; write a loss with a minus sign. Free-field distance rule for a point source, an idealisation: \"100 dB SPL at 1 m to 8 m\". Units: dB, dBm (1 mW), dBW (1 W), dBV (1 V), dBu (0.7746 V; not the dBµV/m that broadcasters also call dBu), dBmV, dBuV, dB SPL (20 µPa, in air), and W, V, Pa, A with prefixes (A only for ratios and gains). Case matters: mW is milli, MW mega; \"mw\" and \"dBv\" are errors. Volts are RMS; Vpp is an error. Explained but not converted: dBFS, dBA, dBi, dBc. Errors: a number without a unit (\"5\", \"gain 20\"), a percentage, a ratio, power or voltage of 0 or below. 1,500 is 1500 and 3,5 is 3.5, both with a note; separate several levels with + or ; and not with a bare comma. \"80 dB SPL + 85 dB\" is an error because the plain dB could be a second sound or a gain (plain dB above 20 added to dB SPL). Limits: 2000 characters, 100 terms, 1 to 1,000,000,000 equal sources, decibels from -3000 to 3000, other values from 1e-300 to 1e300.";
const KIND: &str = "What a ratio or plain dB refers to. power: 10 × log10 (power, intensity). field: 20 × log10 (voltage, current, sound pressure). auto: taken from the words or units in the expression; if they do not tell, as in \"ratio 2\" or \"3 dB\", both results are given. Units such as dBm or V already decide it, and a kind that contradicts them is an error. A voltage gain in dB equals the power gain only at equal impedances. Default auto.";
const COMBINE: &str = "How several decibel values combine. levels: levels of separate, unrelated (incoherent) sources, whose powers add, so 80 dB + 80 dB is 83.01 dB; a level can only be subtracted from a higher one. gains: amplifiers, cables and filters in a chain, whose decibels add, so 20 dB - 3 dB is 17 dB; for two absolute levels such as 30 dBm - 27 dBm it gives their difference, 3 dB. auto: both results for plain dB and for the difference of two absolute levels; levels for a sum such as 30 dBm + 27 dBm; gains for one absolute level with plain dB. Not used for a single value. Default auto.";
const IMPEDANCE: &str = "Impedance in ohm that links power and voltage, such as \"50\" (radio), \"75\" (video, cable TV) or \"600\" (older audio lines), from 0.001 to 1,000,000,000, taken as purely resistive. Needed for dBm, dBW or W to V, dBV or dBu and back: it is never assumed, and without it that conversion is an error. It can also be in the expression: \"at 50 ohm\". Default empty.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("expression").required().describe(EXPRESSION))
        .param(Param::enumv("kind", ["auto", "power", "field"]).default("auto").describe(KIND))
        .param(Param::enumv("combine", ["auto", "levels", "gains"]).default("auto").describe(COMBINE))
        .param(Param::string("impedance").describe(IMPEDANCE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct DecibelCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/decibel-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert decibels to power or voltage ratios, dBm, dBW, dBV, dBu and dB SPL to watts, volts and pascals, and combine levels",
    skill(
        description = "Decibel calculator. Converts a ratio to dB and back (10 × log10 for power, 20 × log10 for voltage, current and sound pressure), absolute levels to values and back (dBm and dBW to watts, dBV and dBu to volts, dB SPL to pascals), and dBm to volts in a stated impedance. Combines the levels of separate sources (80 dB + 85 dB is 86.19 dB, ten equal sources add 10 dB) and adds gains in a chain (-10 dBm + 20 dB - 3 dB is 7 dBm). The answer has the value, the same value in related units, the formula with numbers, and whether power or field was used. When the input has two meanings, answers contains both, each with its reading: report both or ask. Not for loudness in phon or sone, A-weighting of spectra, or antenna link budgets.",
        parameters = schema_json()
    ),
)]
impl DecibelCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "decibel-calc", run) {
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
                "expression": { "type": "string", "description": EXPRESSION },
                "kind": { "type": "string", "enum": ["auto", "power", "field"], "default": "auto", "description": KIND },
                "combine": { "type": "string", "enum": ["auto", "levels", "gains"], "default": "auto", "description": COMBINE },
                "impedance": { "type": "string", "description": IMPEDANCE }
            },
            "required": ["expression"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "decibel-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Every quoted example in the description works, or fails where it says so.
    #[test]
    fn descriptions_are_true() {
        let errors = ["mw", "dBv", "5", "gain 20", "80 dB SPL + 85 dB"];
        let mut seen = 0;
        for (i, example) in EXPRESSION.split('"').enumerate().filter(|(i, _)| i % 2 == 1) {
            let text = if ["mw", "dBv"].contains(&example) { format!("1 {example}") } else { example.to_string() };
            let r = call(json!({ "expression": text }));
            assert_eq!(r.is_err(), errors.contains(&example), "{i} {example}: {r:?}");
            seen += 1;
        }
        assert!(seen > 20);
        assert!(EXPRESSION.contains(&format!("{} characters, {} terms", core::MAX_CHARS, core::MAX_TERMS)));
        for (z, fine) in [("0.001", true), ("0.0009", false), ("1000000000", true), ("1000000001", false)] {
            assert_eq!(call(json!({ "expression": "0 dBm in V", "impedance": z })).is_ok(), fine, "{z}");
        }
        for (e, fine) in [
            ("3000 dB", true),
            ("3001 dB", false),
            ("-3000 dB", true),
            ("ratio 1e300", true),
            ("ratio 1e301", false),
            ("ratio 1e-300", true),
            ("ratio 1e-301", false),
            ("1000000000 x 1 dB", true),
            ("1000000001 x 1 dB", false),
        ] {
            assert_eq!(call(json!({ "expression": e, "kind": if e.contains("000 dB") { "field" } else { "auto" } })).is_ok(), fine, "{e}");
        }
    }

    #[test]
    fn response_and_other_json_types() {
        // 0 dBm in 50 ohm: √(1 mW × 50 Ω) = 0.2236 V, as on Wikipedia, "dBm".
        let r = call(json!({ "expression": "0 dBm in V", "impedance": 50 })).unwrap();
        assert_eq!((&r["answers"][0]["value"], &r["answers"][0]["unit"]), (&json!(0.22360679775), &json!("V")));
        let r = call(json!({ "expression": "80 dB + 85 dB", "combine": "levels", "impedance": null })).unwrap();
        assert_eq!(r["answers"].as_array().unwrap().len(), 1);
        assert_eq!(r["result"], json!("80 dB + 85 dB = 86.1933 dB as levels of separate sources. Kind: power quantity, 10 × log10."));
        for (body, message) in [
            (json!({}), "Enter a value or an expression"),
            (json!({ "expression": 2 }), "2 has no unit"),
            (json!({ "expression": ["3 dB"] }), "must be text"),
            (json!({ "expression": "3 dB", "mode": "x" }), "unknown field `mode`"),
            (json!({ "expression": "3 dB", "kind": "volt" }), "Use auto, power or field"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
