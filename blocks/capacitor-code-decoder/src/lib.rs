//! gizza-ai/capacitor-code-decoder: reads the marking on a small capacitor and finds the code
//! for a value. Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_capacitor_code_decoder_core as core;
use serde::Deserialize;
use wafer_sdk::*;

/// The schema asks for text, but 104 or 0.1 often arrives as a number.
#[derive(Deserialize)]
#[serde(untagged)]
enum Marking {
    Text(String),
    Whole(i64),
    Decimal(f64),
}

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    marking: Option<Marking>,
}

fn run(a: Args) -> Result<core::Outcome, SkillError> {
    let marking = match a.marking {
        Some(Marking::Text(text)) => text,
        Some(Marking::Whole(n)) => n.to_string(),
        // {:?} keeps the point of 10.0, which means µF
        Some(Marking::Decimal(n)) => format!("{n:?}"),
        None => String::new(),
    };
    core::calculate(&marking).map_err(SkillError::InvalidArgs)
}

const MARKING: &str = "What is printed on the capacitor, or a value to find its code. Codes: three digits in pF (104 is 100 nF; 100 is 10 pF; last digit 8 is × 0.01 and 9 is × 0.1), with R as the point (4R7 is 4.7 pF), with p, n, u or µ as unit and point (4n7, n47, 100n, u1), the two-character SMD code of EIA-198 (A5; capital and small letters differ), one or two digits in pF (47). One digit, J, K or M and a voltage is the form of film capacitors, in µF: 1J63 is 1 µF ±5% 63 V; .1K63 is 0.1 µF. Values: 100 nF, 0.1 uF, 4700 pF, 1e-7 F; always with the unit. Allowed next to the code: a tolerance letter (B C D F G H J K M N Q S T W Z; K is ±10%, not kilo) or ±10% (below 100% down, at most 250% up), a voltage from 1 V to 100 kV (50V, 1kV, 250VAC, or a code such as 2A in 2A104J, 104J2A), and X7R or C0G, which is only named. Examples: 104K, 2A104J, 104K 50V, 100 nF ±5%. A number with a decimal point and no unit is read as µF (0.1). Refused because they have several readings: four or more digits without a unit (1000), a leading zero (047), R5, 2A alone, 10F and 100F (farads or tolerance F), 10K63 (10 µF or 10 pF), 104N. Several capacitors: separate them with a semicolon, a new line, or a comma and a space; at most 50 and 2000 characters, and one wrong entry fails the whole call. Leave out logos, series names and date codes. Range 0.001 pF to 10,000 F, at most 12 digits. Not for color codes, resistors, or the meaning of X7R and polarity marks.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None).param(Param::string("marking").required().describe(MARKING))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct CapacitorCodeDecoder;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/capacitor-code-decoder",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Decode capacitor codes such as 104K or 2A104J, and find the code for a value",
    skill(
        description = "Read the marking on a small ceramic or film capacitor (104, 472J, 4R7, 4n7, 2A104J, A5) and the reverse: find the codes for a value such as 100 nF. Returns text (one line per capacitor) and capacitors. Each has input, form (three_digit, plain_picofarads, plain_microfarads, decimal_r, letter_multiplier, eia_198 or value), capacitance (text, pf, nf, uf, farads), tolerance (letter, text, lowest and highest, each in all units; null if not printed), voltage (volts, code, current dc or ac if known, source; null if not printed: then do not assume one), dielectric, parts (how each character was read), codes for the same value (three_digit, decimal_r, letter, eia_198, plain; null if the code cannot express the value), nearest_e24 (standard values around it, if it is not one), alternatives (other readings of the same marking) and notes. Show the alternatives and notes: 100 is 10 pF on a ceramic part, but 100 µF if printed on an electrolytic one. Voltage codes are from the tables of Murata and Nichicon; other makers can differ. For resistor bands use resistor-color-code.",
        parameters = schema_json()
    ),
)]
impl CapacitorCodeDecoder {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "capacitor-code-decoder", run) {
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
            "properties": { "marking": { "type": "string", "description": MARKING } },
            "required": ["marking"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "capacitor-code-decoder", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // Murata, part numbering: 1H is 50 V, 102 is 1000 pF, K is ±10%.
        let amount = |text: &str, pf: f64, nf: f64, uf: f64, farads: f64| json!({ "text": text, "pf": pf, "nf": nf, "uf": uf, "farads": farads });
        assert_eq!(
            call(json!({ "marking": "1H102K" })).unwrap(),
            json!({
                "text": "1H102K = 1 nF (1,000 pF, 0.001 µF), ±10%, 900 pF to 1.1 nF, 50 V DC (code 1H)",
                "capacitors": [{
                    "input": "1H102K", "form": "three_digit",
                    "capacitance": amount("1 nF", 1000.0, 1.0, 0.001, 1e-9),
                    "tolerance": { "letter": "K", "text": "±10%", "lowest": amount("900 pF", 900.0, 0.9, 0.0009, 9e-10), "highest": amount("1.1 nF", 1100.0, 1.1, 0.0011, 1.1e-9) },
                    "voltage": { "code": "1H", "volts": 50.0, "current": "dc", "source": "Murata, chip MLCC part numbering" },
                    "dielectric": null,
                    "parts": [
                        { "part": "1H", "meaning": "rated voltage 50 V DC (Murata, chip MLCC part numbering)" },
                        { "part": "10", "meaning": "the first two digits" },
                        { "part": "2", "meaning": "multiplier 100 (2 zeros): 10 × 100 = 1,000 pF" },
                        { "part": "K", "meaning": "tolerance ±10% (not kilo)" }
                    ],
                    "codes": { "three_digit": "102", "decimal_r": null, "letter": ["1n0"], "eia_198": "A3", "plain": null },
                    "nearest_e24": [], "alternatives": [], "notes": []
                }]
            })
        );
    }

    /// What the description promises is what core does.
    #[test]
    fn description_is_true() {
        assert!(MARKING.contains(&format!("at most {} and {} characters", core::MAX_ITEMS, core::MAX_CHARS)));
        let pf = |t: &str| call(json!({ "marking": t })).unwrap_or_else(|e| panic!("{e}"))["capacitors"][0]["capacitance"]["pf"].as_f64().unwrap();
        for (text, want) in [
            ("104", 1e5), ("100", 10.0), ("4R7", 4.7), ("4n7", 4700.0), ("n47", 470.0), ("100n", 1e5), ("u1", 1e5), ("A5", 1e5), ("47", 47.0), ("100 nF", 1e5),
            ("0.1 uF", 1e5), ("4700 pF", 4700.0), ("1e-7 F", 1e5), ("104K", 1e5), ("2A104J", 1e5), ("104J2A", 1e5), ("104K 50V", 1e5), ("104 1kV", 1e5),
            ("104 250VAC", 1e5), ("100 nF ±5%", 1e5), ("104 X7R", 1e5), ("0.1", 1e5), ("108", 0.1), ("109", 1.0), ("1J63", 1e6), (".1K63", 1e5), ("104 100kV", 1e5), ("104 +250-10%", 1e5),
        ] {
            assert_eq!(pf(text), want, "{text}");
        }
        for letter in ["B", "C", "D", "F", "G", "H", "J", "K", "M", "N", "Q", "S", "T", "W", "Z"] {
            assert!(call(json!({ "marking": format!("4.7 pF {letter}") })).is_ok(), "{letter}");
        }
        for wrong in ["1000", "047", "R5", "2A", "10F", "100F", "10K63", "104N", "104; wrong"] {
            assert!(call(json!({ "marking": wrong })).is_err(), "{wrong}");
        }
    }

    #[test]
    fn marking_as_a_number() {
        assert_eq!(call(json!({ "marking": 104 })).unwrap()["capacitors"][0]["capacitance"]["nf"], 100.0);
        assert_eq!(call(json!({ "marking": 0.1 })).unwrap()["capacitors"][0]["capacitance"]["nf"], 100.0);
        assert_eq!(call(json!({ "marking": 10.0 })).unwrap()["capacitors"][0]["capacitance"]["uf"], 10.0);
        assert!(call(json!({ "marking": -104 })).unwrap_err().contains("negative"));
    }

    #[test]
    fn wrong_arguments() {
        assert!(call(json!({})).unwrap_err().contains("Enter the marking"));
        assert!(call(json!({ "marking": "104", "code": "104" })).unwrap_err().contains("unknown field `code`"));
    }
}
