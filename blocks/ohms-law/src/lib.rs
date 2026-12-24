//! gizza-ai/ohms-law: voltage, current, resistance and power from any two of them.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_ohms_law_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    voltage: String,
    #[serde(default, deserialize_with = "text")]
    current: String,
    #[serde(default, deserialize_with = "text")]
    resistance: String,
    #[serde(default, deserialize_with = "text")]
    power: String,
}

/// Agents often send 330 instead of "330".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text or a number, such as \"4.7k\" or 4700")),
    }
}

#[derive(Serialize)]
struct Resp {
    solved_for: [&'static str; 2],
    result: String,
    voltage_v: f64,
    current_a: f64,
    resistance_ohm: f64,
    power_w: f64,
    calculation: [String; 2],
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::calculate(&core::Input { voltage: &a.voltage, current: &a.current, resistance: &a.resistance, power: &a.power }).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        solved_for: s.solved_for,
        result: s.result,
        voltage_v: s.voltage,
        current_a: s.current,
        resistance_ohm: s.resistance,
        power_w: s.power,
        calculation: s.calculation,
        notes: s.notes,
    })
}

const VOLTAGE: &str = "Voltage across the resistor, such as \"12 V\", or \"solve\" to calculate it. Give exactly two of voltage, current, resistance and power, and \"solve\" for the other two. Units: V, mV, µV or uV, kV; without a unit it is V; 3V3 is 3.3 V. \"500m\" and \"500 MV\" are errors: write \"500 mV\" (or \"500 megavolt\"). \"230 VAC\" and \"230 Vrms\" are read as RMS, with a note; peak and peak-to-peak values are errors. A minus sign only gives the direction; voltage and current must have the same sign. A voltage together with 0 A, 0 W or 0 Ω is an error (open or short circuit). In all fields: a dot is always the decimal point, so \"1.500\" is 1.5; \"1,500\" is an error because it could be 1500 or 1.5; \"1,234.5\" is 1234.5; \"12,5\" is read as 12.5, with a note; 1.5e-3 and 5 x 10^3 work; no ranges, percentages, tolerances, calculations or spaces inside a number; 0, or a size from 1e-15 to 1e15 in the base unit; at most 100 characters.";
const CURRENT: &str = "Current through the resistor, such as \"20 mA\", or \"solve\" to calculate it. Units: A, mA, µA or uA, kA; without a unit it is A, from 10 with a note, because 20 could be meant as 20 mA. \"20m\" and \"20 MA\" are errors: write \"20 mA\" (or \"20 megaamp\"). For AC enter the RMS value. mAh is the charge of a battery, not a current.";
const RESISTANCE: &str = "Resistance, such as \"330\" or \"4.7k\", or \"solve\" to calculate it. Units: Ω, ohm or R, mΩ, k for kΩ, M for MΩ, G for GΩ; without a unit it is Ω; 4k7 is 4.7 kΩ. \"10m\" is an error, because it could be megohms or milliohms; \"10 mΩ\" is read as milliohms, with a note. \"4E7\" is an error too, because older markings use E for the decimal point. Never negative. 0 does not work with a voltage or a power. It is taken as constant, although it changes with temperature. Only for resistors and loads that act like one, not for motors, capacitors, inductors, a power factor, LEDs or other semiconductors. Combine several resistors into one value first.";
const POWER: &str = "Power that the resistor turns into heat, such as \"60 W\" or \"1/4 W\", or \"solve\" to calculate it. Units: W, mW, µW or uW, kW, MW; without a unit it is W. \"5 MW\" is read as megawatts, with a note. Horsepower, BTU/h, VA and energy (Wh, J) are errors that say how to convert. Never negative. With power and resistance given, voltage and current are returned as positive, with a note. It is not checked whether a part, wire or fuse can stand the power or current.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("voltage").required().describe(VOLTAGE))
        .param(Param::string("current").required().describe(CURRENT))
        .param(Param::string("resistance").required().describe(RESISTANCE))
        .param(Param::string("power").required().describe(POWER))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct OhmsLaw;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/ohms-law",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Solve Ohm's law and electrical power: enter any two of voltage, current, resistance and power",
    skill(
        description = "Solve Ohm's law (V = I × R) and electrical power (P = V × I) from any two of voltage, current, resistance and power. Give exactly two and write \"solve\" for the other two. Returns solved_for, result (both answers with units), voltage_v, current_a, resistance_ohm and power_w with 6 significant digits, calculation (the two formulas with numbers) and, if there are any, notes that say how an unclear input was read. For resistors and loads that act like one (heaters, filament lamps at their working point), with DC or with RMS values for AC. It does not do motors, capacitors, inductors or a power factor, LEDs and other semiconductors, or resistance that changes with temperature. Open circuits (a voltage without current) and short circuits (a voltage over 0 Ω) are errors, because the answer would be infinite.",
        parameters = schema_json()
    ),
)]
impl OhmsLaw {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "ohms-law", run) {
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
                "voltage": { "type": "string", "description": VOLTAGE },
                "current": { "type": "string", "description": CURRENT },
                "resistance": { "type": "string", "description": RESISTANCE },
                "power": { "type": "string", "description": POWER }
            },
            "required": ["voltage", "current", "resistance", "power"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "ohms-law", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits and examples in the descriptions are the real ones. `None` is an error;
    /// the flag says whether there is a note.
    #[test]
    fn descriptions_are_true() {
        assert!(VOLTAGE.contains(&format!("at most {} characters", core::MAX_CHARS)));
        assert_eq!((core::MIN, core::MAX, core::NOTE_AMPS), (1e-15, 1e15, 10.0));
        let cases: [(&str, &str, &[(&str, Option<(f64, bool)>)]); 4] = [
            ("voltage", "voltage_v", &[
                ("12 V", Some((12.0, false))), ("500 mV", Some((0.5, false))), ("1 µV", Some((1e-6, false))), ("1 uV", Some((1e-6, false))), ("1 kV", Some((1e3, false))), ("12", Some((12.0, false))), ("3V3", Some((3.3, false))),
                ("500m", None), ("500 MV", None), ("500 megavolt", Some((5e8, false))), ("230 VAC", Some((230.0, true))), ("230 Vrms", Some((230.0, true))), ("10 Vpp", None), ("10 Vpk", None), ("1.500", Some((1.5, false))), ("1,500", None), ("1,234.5", Some((1234.5, false))),
                ("12,5", Some((12.5, true))), ("1.5e-3", Some((1.5e-3, false))), ("5 x 10^3", Some((5e3, false))), ("1-2", None), ("50%", None), ("1±1", None), ("1+1", None), ("1 500", None), ("1e-15", Some((1e-15, false))), ("9e-16", None), ("1e15", Some((1e15, false))), ("1.1e15", None),
            ]),
            ("current", "current_a", &[
                ("20 mA", Some((0.02, false))), ("1 A", Some((1.0, false))), ("1 µA", Some((1e-6, false))), ("1 uA", Some((1e-6, false))), ("1 kA", Some((1e3, false))), ("9.9", Some((9.9, false))), ("10", Some((10.0, true))), ("20m", None), ("20 MA", None), ("20 megaamp", Some((2e7, false))), ("2000 mAh", None),
            ]),
            ("resistance", "resistance_ohm", &[
                ("330", Some((330.0, false))), ("4.7k", Some((4700.0, false))), ("1 Ω", Some((1.0, false))), ("1 ohm", Some((1.0, false))), ("1R", Some((1.0, false))), ("1 kΩ", Some((1e3, false))), ("1M", Some((1e6, false))), ("1 MΩ", Some((1e6, false))), ("1G", Some((1e9, false))), ("1 GΩ", Some((1e9, false))),
                ("4k7", Some((4700.0, false))), ("10m", None), ("10 mΩ", Some((0.01, true))), ("4E7", None), ("-1", None), ("0", None),
            ]),
            ("power", "power_w", &[
                ("60 W", Some((60.0, false))), ("1/4 W", Some((0.25, false))), ("1 mW", Some((1e-3, false))), ("1 µW", Some((1e-6, false))), ("1 uW", Some((1e-6, false))), ("1 kW", Some((1e3, false))), ("5 MW", Some((5e6, true))), ("5", Some((5.0, false))), ("1 hp", None), ("1 BTU/h", None), ("1 VA", None), ("1 Wh", None), ("1 J", None), ("-1", None),
            ]),
        ];
        for (name, key, values) in cases {
            for (value, expected) in values {
                let other = if name == "voltage" { "resistance" } else { "voltage" };
                let found = call(json!({ name: value, other: 1 })).ok().map(|r| (r[key].as_f64().unwrap(), r["notes"].is_array()));
                assert_eq!(found, *expected, "{name} {value}");
            }
        }
        // 0 Ω with a current, and the direction with power and resistance.
        assert_eq!(call(json!({ "resistance": 0, "current": 5 })).unwrap()["voltage_v"], json!(0.0));
        assert!(call(json!({ "resistance": 4, "power": 36 })).unwrap()["notes"][0].as_str().unwrap().contains("positive"));
        assert!(call(json!({ "voltage": -12, "current": 2 })).is_err());
    }

    #[test]
    fn response_and_other_json_types() {
        // Pearson, Ohm's law calculator, example 1: 12 V and 24 Ω give 0.5 A and 6 W.
        let expected = json!({
            "solved_for": ["current", "power"], "result": "Current: 500 mA, Power: 6 W",
            "voltage_v": 12.0, "current_a": 0.5, "resistance_ohm": 24.0, "power_w": 6.0,
            "calculation": ["I = V ÷ R = 12 V ÷ 24 Ω = 500 mA", "P = V² ÷ R = (12 V)² ÷ 24 Ω = 6 W"]
        });
        assert_eq!(call(json!({ "voltage": "12 V", "current": "solve", "resistance": "24", "power": "solve" })).unwrap(), expected);
        // Omitted, null and blank are the same as "solve".
        assert_eq!(call(json!({ "voltage": 12, "resistance": 24.0, "power": null, "current": " " })).unwrap(), expected);
        for (body, message) in [
            (json!({}), "Enter two of voltage"),
            (json!({ "voltage": 5 }), "Only voltage is given"),
            (json!({ "voltage": 5, "current": 1, "resistance": 5 }), "3 values are given"),
            (json!({ "voltage": [5], "current": 1 }), "must be text or a number"),
            (json!({ "voltage": 5, "current": 1, "unit": "A" }), "unknown field `unit`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
