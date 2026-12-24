//! gizza-ai/voltage-divider-calc: output voltage, input voltage or a resistor of a
//! resistive voltage divider. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_voltage_divider_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    vin: String,
    #[serde(default, deserialize_with = "text")]
    r1: String,
    #[serde(default, deserialize_with = "text")]
    r2: String,
    #[serde(default, deserialize_with = "text")]
    vout: String,
    #[serde(default, deserialize_with = "text")]
    load: String,
}

/// Agents often send 4700 instead of "4700".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text or a number, such as \"4.7k\" or 4700")),
    }
}

#[derive(Serialize)]
struct Standard {
    series: &'static str,
    ohm: f64,
    vout_v: f64,
    error_percent: f64,
}

#[derive(Serialize)]
struct Resp {
    solved_for: &'static str,
    result: String,
    vin_v: f64,
    r1_ohm: f64,
    r2_ohm: f64,
    vout_v: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    load_ohm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    vout_without_load_v: Option<f64>,
    source_current_a: f64,
    r2_current_a: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    load_current_a: Option<f64>,
    r1_power_w: f64,
    r2_power_w: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    load_power_w: Option<f64>,
    total_power_w: f64,
    output_resistance_ohm: f64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    standard_values: Vec<Standard>,
    calculation: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::calculate(&core::Input { vin: &a.vin, r1: &a.r1, r2: &a.r2, vout: &a.vout, load: &a.load }).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        solved_for: s.solved_for,
        result: s.result,
        vin_v: s.vin,
        r1_ohm: s.r1,
        r2_ohm: s.r2,
        vout_v: s.vout,
        load_ohm: s.load,
        vout_without_load_v: s.vout_without_load,
        source_current_a: s.current,
        r2_current_a: s.r2_current,
        load_current_a: s.load_current,
        r1_power_w: s.r1_power,
        r2_power_w: s.r2_power,
        load_power_w: s.load_power,
        total_power_w: s.total_power,
        output_resistance_ohm: s.output_resistance,
        standard_values: s.standard.iter().map(|s| Standard { series: s.series, ohm: s.ohms, vout_v: s.vout, error_percent: s.error_percent }).collect(),
        calculation: s.calculation,
        notes: s.notes,
    })
}

const VIN: &str = "Input voltage from ground (0 V), such as \"12 V\", or \"solve\" to calculate it. Units: V, mV, µV or uV, kV; without a unit it is V. 3V3 is 3.3 V. It can be negative, but not 0; from 1 µV to 1000 kV. \"500m\" and \"500 MV\" are errors: write \"500 mV\". For AC, enter the number in V without VAC, Vrms or Vpp, and vout of the same kind; the powers are only right with RMS values. In all fields: use a dot for decimals; \"1,500\" is an error because it could be 1500 or 1.5; \"12,5\" is read as 12.5, with a note; 1.5e-3 and 5 x 10^3 work; no fractions, ranges, percentages, calculations or spaces inside a number; at most 100 characters.";
const R1: &str = "Resistance of R1, the top resistor, between input and output, such as \"10k\", or \"solve\" to calculate it. Units: Ω, ohm or R, k for kΩ, M for MΩ, G for GΩ; 4k7 is 4.7 kΩ. Without a unit it is Ω, below 1000 with a note, because 10 could be meant as 10k. A small m is an error (\"10m\", \"10 mΩ\"), because it could be megohms or milliohms: write \"10M\" or \"10 milliohm\". \"4E7\" is an error too, because older markings use E for the decimal point. Above 0, from 0.001 Ω to 1000 GΩ. Leave out the tolerance.";
const R2: &str = "Resistance of R2, the bottom resistor, between output and ground, such as \"20k\", or \"solve\" to calculate it. The output voltage is the one across R2. Same units and limits as r1.";
const VOUT: &str = "Output voltage across R2, from ground, such as \"3.3 V\", or \"solve\" to calculate it. With a load, it is the voltage while the load is connected. It must be between 0 V and vin and have the same sign. Same units as vin. Not a percentage of vin.";
const LOAD: &str = "Optional. Resistance of what is connected to the output, in parallel with R2, such as \"100k\" for the input of a meter. Leave it out, or write \"none\", if nothing or only a very high resistance is connected. Same units and limits as r1. It cannot be calculated. A current such as \"10 mA\" is an error: enter vout divided by the current, such as 330 for 3.3 V and 10 mA.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("vin").required().describe(VIN))
        .param(Param::string("r1").required().describe(R1))
        .param(Param::string("r2").required().describe(R2))
        .param(Param::string("vout").required().describe(VOUT))
        .param(Param::string("load").describe(LOAD))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct VoltageDividerCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/voltage-divider-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Solve a resistive voltage divider for the output voltage, a missing resistor or the input voltage",
    skill(
        description = "Solve a voltage divider of two resistors, Vout = Vin × R2 ÷ (R1 + R2), for the output voltage, R1, R2 or the input voltage. R1 is the top resistor (input to output), R2 the bottom one (output to ground). Write \"solve\" for exactly one of vin, r1, r2 and vout. An optional load in parallel with R2 is taken into account. Returns solved_for, result (the answer with its unit), all values in V, Ω, A and W with 6 significant digits (currents without a sign), output_resistance_ohm (R1 and R2 in parallel), calculation and notes. If a resistor is calculated and is from 1 Ω to 10 MΩ, standard_values has the best E24 and E96 value with the output voltage and the error it gives. Read the notes if there are any: they say how an unclear input was read, that a resistor gets more than 1/4 W, or that the load lowers the output by more than 10%. If both resistors are unknown, choose one, such as 10k for r2. It does not do capacitive or inductive dividers, more than two resistors, resistor tolerances, or a divider between two supply voltages.",
        parameters = schema_json()
    ),
)]
impl VoltageDividerCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "voltage-divider-calc", run) {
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
                "vin": { "type": "string", "description": VIN },
                "r1": { "type": "string", "description": R1 },
                "r2": { "type": "string", "description": R2 },
                "vout": { "type": "string", "description": VOUT },
                "load": { "type": "string", "description": LOAD }
            },
            "required": ["vin", "r1", "r2", "vout"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "voltage-divider-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(VIN.contains(&format!("at most {} characters", core::MAX_CHARS)));
        assert_eq!((core::MIN_VOLTS, core::MAX_VOLTS, core::MIN_OHMS, core::MAX_OHMS), (1e-6, 1e6, 0.001, 1e12));
        assert_eq!((core::NOTE_OHMS, core::STANDARD_RANGE, core::COMMON_RATING, core::NOTE_DROP), (1000.0, (1.0, 1e7), 0.25, 0.1));
        let vin = |v: Value| call(json!({ "vin": v, "r1": "1k", "r2": "1k", "vout": "solve" })).map(|r| r["vin_v"].as_f64().unwrap());
        for (text, value) in [("12 V", 12.0), ("500 mV", 0.5), ("1 µV", 1e-6), ("1 uV", 1e-6), ("1000 kV", 1e6), ("12", 12.0), ("3V3", 3.3), ("-5", -5.0), ("12,5", 12.5), ("1.5e-3", 1.5e-3), ("5 x 10^3", 5000.0)] {
            assert_eq!(vin(json!(text)).unwrap(), value, "{text}");
        }
        for bad in ["500m", "500 MV", "12 VAC", "12 Vrms", "12 Vpp", "1,500", "1/2", "1-2", "50%", "1+1", "1 500", "0", "0.9 µV", "1001 kV"] {
            assert!(vin(json!(bad)).is_err(), "{bad}");
        }
        let r1 = |v: Value| call(json!({ "vin": 5, "r1": v, "r2": "1k", "vout": "solve" })).map(|r| r["r1_ohm"].as_f64().unwrap());
        for (text, value) in [("10k", 1e4), ("1 Ω", 1.0), ("1 ohm", 1.0), ("1R", 1.0), ("1 kΩ", 1e3), ("1M", 1e6), ("1 MΩ", 1e6), ("1G", 1e9), ("1 GΩ", 1e9), ("4k7", 4700.0), ("10M", 1e7), ("10 milliohm", 0.01), ("0.001 Ω", 0.001), ("1000 GΩ", 1e12)] {
            assert_eq!(r1(json!(text)).unwrap(), value, "{text}");
        }
        for bad in ["10m", "10 mΩ", "4E7", "0", "-1k", "10k 5%", "0.0009", "1001G"] {
            assert!(r1(json!(bad)).is_err(), "{bad}");
        }
        for (load, fine) in [(json!("100k"), true), (json!("none"), true), (json!(330), true), (json!("solve"), false), (json!("10 mA"), false)] {
            assert_eq!(call(json!({ "vin": 5, "r1": "1k", "r2": "1k", "vout": "solve", "load": load })).is_ok(), fine, "{load}");
        }
    }

    #[test]
    fn response_and_other_json_types() {
        // Printed on https://www.pearson.com/channels/calculators/voltage-divider-calculator:
        // 5 V, 10 kΩ and 20 kΩ give 3.33 V, 0.167 mA and 0.83 mW.
        assert_eq!(
            call(json!({ "vin": 5, "r1": 10000, "r2": "20k", "vout": "solve" })).unwrap(),
            json!({
                "solved_for": "vout", "result": "3.33333 V",
                "vin_v": 5.0, "r1_ohm": 10000.0, "r2_ohm": 20000.0, "vout_v": 3.33333,
                "source_current_a": 0.000166667, "r2_current_a": 0.000166667,
                "r1_power_w": 0.000277778, "r2_power_w": 0.000555556, "total_power_w": 0.000833333,
                "output_resistance_ohm": 6666.67,
                "calculation": "Vout = Vin × R2 ÷ (R1 + R2) = 5 V × 20 kΩ ÷ (10 kΩ + 20 kΩ) = 3.33333 V"
            })
        );
        // Omitted and null are the same as "solve". Also from there: 1.667 V with a load of 1 kΩ.
        let r = call(json!({ "vin": 5, "r1": "1k", "r2": "1k", "vout": null, "load": 1000.0 })).unwrap();
        assert_eq!((&r["vout_v"], &r["vout_without_load_v"], &r["load_ohm"], &r["load_current_a"]), (&json!(1.66667), &json!(2.5), &json!(1000.0), &json!(0.00166667)));
        let r = call(json!({ "vin": 12, "r1": "10k", "vout": 3.3 })).unwrap();
        assert_eq!((&r["result"], &r["standard_values"][0]), (&json!("3.7931 kΩ"), &json!({ "series": "E24", "ohm": 3900.0, "vout_v": 3.36691, "error_percent": 2.03 })));
        for (body, message) in [
            (json!({}), "vin, r1, r2, vout are empty"),
            (json!({ "vin": 5, "vout": 3.3 }), "r2 = 10k needs r1 = 5.15152 kΩ"),
            (json!({ "vin": [5], "r1": 1 }), "must be text or a number"),
            (json!({ "vin": 5, "r1": 1, "r2": 1, "tolerance": 5 }), "unknown field `tolerance`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
