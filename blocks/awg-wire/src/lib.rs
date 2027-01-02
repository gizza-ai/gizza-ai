//! gizza-ai/awg-wire: wire gauge sizes, resistance and voltage drop.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_awg_wire_core as core;
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    wire: String,
    #[serde(default, deserialize_with = "text")]
    metal: String,
    #[serde(default, deserialize_with = "text")]
    temperature: String,
    #[serde(default, deserialize_with = "text")]
    system: String,
    #[serde(default, deserialize_with = "text")]
    length: String,
    #[serde(default, deserialize_with = "text")]
    current: String,
    #[serde(default, deserialize_with = "text")]
    voltage: String,
    #[serde(default, deserialize_with = "text")]
    max_drop: String,
}

/// Agents often send 12 or 12.0 instead of "12".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => {
            let n = n.to_string();
            Ok(n.strip_suffix(".0").map(String::from).unwrap_or(n))
        }
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text or a number, such as \"12 AWG\" or 12")),
    }
}

fn run(a: Args) -> Result<core::Output, SkillError> {
    core::calculate(&core::Input {
        wire: &a.wire,
        metal: &a.metal,
        temperature: &a.temperature,
        system: &a.system,
        length: &a.length,
        current: &a.current,
        voltage: &a.voltage,
        max_drop: &a.max_drop,
    })
    .map_err(SkillError::InvalidArgs)
}

const WIRE: &str = "One wire. A gauge from 40 (thin) to 4/0 (thick): \"12\", \"12 AWG\", \"1/0\" (the same as \"0\", not 1), \"4/0\", \"0000\" or \"-3\". Or a diameter with its unit (mm, µm, in, mil): \"2.05 mm\", \"0.081 in\". Or an area (mm², kcmil or MCM, cmil): \"2.5 mm2\", \"250 kcmil\", at most 2000 kcmil (1013.4 mm²); the thinnest diameter is 0.0754 mm. Or \"find\" for the smallest wire that keeps the voltage drop within max_drop; that needs length, current and voltage. A whole number without a unit is a gauge, so write \"10 mm2\" for a metric cable. \"2.5 mm\" is read as the diameter, with a note, although people often call a 2.5 mm² cable that. \"2.5\", \"12/2\" and \"AWG-3\" are errors that say what to write. Diameters are for one bare, solid wire: stranded wire of the same gauge is larger overall. Not for SWG: enter that diameter in mm. At most 100 characters, as for every parameter.";
const METAL: &str = "Metal of the wire. Resistivity at 20 °C: copper 1.7241e-8 Ω·m (annealed, 100% IACS), aluminium 2.8264e-8 Ω·m (61% IACS). Default copper.";
const TEMPERATURE: &str = "Temperature of the metal, not of the air, such as \"20\", \"75 °C\" or \"167 °F\". Without a unit it is °C. From -50 to 200 °C. Default 20. Use 75 for a fully loaded wire: copper then has 22% more resistance.";
const SYSTEM: &str = "Kind of circuit for the voltage drop. dc and single-phase: two conductors, drop = 2 × I × R × one-way length. three-phase: balanced, drop between two lines = √3 × I × R × one-way length. Only resistance, with power factor 1. Default dc.";
const LENGTH: &str = "One-way length from the source to the load with its unit, such as \"30 m\" or \"100 ft\". Not the length there and back: the way back is added here. A number without a unit is an error, because feet and metres differ by a factor of 3.3. Units: m, ft, yd, km, mi, cm, mm, in; from 1 cm to 1000 km. Leave it out if you only need the wire data.";
const CURRENT: &str = "Current of the load, such as \"15 A\" or \"350 mA\". Without a unit it is A. For AC the RMS value. From 1 µA to 100 kA. Power in watts is an error that says how to convert it. It is not checked whether the wire can carry this current safely.";
const VOLTAGE: &str = "Supply voltage, such as \"12 V\", \"230 V\" or \"0.4 kV\", needed for the percentage and the smallest size. Without a unit it is V. For three-phase the voltage between two lines, such as 400 V or 480 V. \"120/240 V\" is an error: enter the one that the load is connected to. \"230 VAC\" with system dc is an error too. From 1 mV to 1000 kV.";
const MAX_DROP: &str = "Largest allowed voltage drop in percent of the supply voltage, such as \"3\" or \"3%\", from 0.01% to 50%. Default 3. A number below 1 needs the percent sign, because 0.03 could also mean 3%. Only used with length, current and voltage.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("wire").required().describe(WIRE))
        .param(Param::enumv("metal", ["copper", "aluminium"]).default("copper").describe(METAL))
        .param(Param::string("temperature").default("20").describe(TEMPERATURE))
        .param(Param::enumv("system", ["dc", "single-phase", "three-phase"]).default("dc").describe(SYSTEM))
        .param(Param::string("length").describe(LENGTH))
        .param(Param::string("current").describe(CURRENT))
        .param(Param::string("voltage").describe(VOLTAGE))
        .param(Param::string("max_drop").default("3").describe(MAX_DROP))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct AwgWire;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/awg-wire",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Look up an AWG wire gauge: diameter, area, resistance and voltage drop, or the gauge for a diameter or area",
    skill(
        description = "Look up American Wire Gauge (AWG) sizes and calculate voltage drop. Give a gauge (40 to 4/0), a diameter or an area (mm², kcmil, circular mils), and get the diameter in mm and inches, the area, the resistance per km and per 1000 ft at a temperature, and the nearest metric size (IEC 60228, nearest and not equal). For a diameter or area it also gives the nearest, next thicker and next thinner gauge. With length, current and voltage it adds the voltage drop in volts and percent, the power lost, the smallest size within the allowed drop and the longest run. With wire \"find\" it looks for that smallest size. A larger gauge number is a thinner wire. Values are calculated for solid, round copper or aluminium wire from the ASTM B258 formula, so handbook tables can differ in the last digit. Not included: the safe current (ampacity), which depends on insulation, bundling, ambient temperature and the electrical code, such as NEC table 310.16. A small voltage drop is not a safety rating; tell the user so. Also not included: reactance, skin effect, power factor and fuse sizes.",
        parameters = schema_json()
    ),
)]
impl AwgWire {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "awg-wire", run) {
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
                "wire": { "type": "string", "description": WIRE },
                "metal": { "type": "string", "enum": ["copper", "aluminium"], "default": "copper", "description": METAL },
                "temperature": { "type": "string", "default": "20", "description": TEMPERATURE },
                "system": { "type": "string", "enum": ["dc", "single-phase", "three-phase"], "default": "dc", "description": SYSTEM },
                "length": { "type": "string", "description": LENGTH },
                "current": { "type": "string", "description": CURRENT },
                "voltage": { "type": "string", "description": VOLTAGE },
                "max_drop": { "type": "string", "default": "3", "description": MAX_DROP }
            },
            "required": ["wire"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "awg-wire", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The examples and limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(WIRE.contains(&format!("At most {} characters", core::MAX_CHARS)));
        let base = json!({ "wire": "12", "system": "dc", "length": "30 m", "current": "15", "voltage": "120" });
        for (name, good, bad) in [
            (
                "wire",
                &["12", "12 AWG", "1/0", "0", "4/0", "0000", "-3", "2.05 mm", "0.081 in", "127 µm", "81 mil", "2.5 mm2", "250 kcmil", "250 MCM", "6530 cmil", "find", "10 mm2", "2000 kcmil", "1013.4 mm²", "0.0755 mm"][..],
                &["2.5", "12/2", "AWG-3", "41", "2001 kcmil", "1014 mm²", "0.0753 mm", "12 SWG"][..],
            ),
            ("temperature", &["20", "75 °C", "167 °F", "-50", "200"], &["-51", "201"]),
            ("length", &["30 m", "100 ft", "1 yd", "1 km", "1 mi", "1 cm", "10 mm", "1 in", "1000 km"], &["30", "9 mm", "1001 km"]),
            ("current", &["15 A", "350 mA", "15", "1 µA", "100 kA"], &["100 W", "0.9 µA", "101 kA"]),
            ("voltage", &["12 V", "230 V", "0.4 kV", "1 mV", "1000 kV"], &["120/240 V", "230 VAC", "0.9 mV", "1001 kV"]),
            ("max_drop", &["3", "3%", "0.01%", "50"], &["0.03", "0.009%", "51"]),
        ] {
            for (values, fine) in [(good, true), (bad, false)] {
                for value in values {
                    let mut body = base.clone();
                    body[name] = json!(value);
                    assert_eq!(call(body.clone()).is_ok(), fine, "{name} {value}: {:?}", call(body));
                }
            }
        }
        // 22% more resistance at 75 °C.
        let ohm = |t: &str| call(json!({ "wire": 12, "temperature": t })).unwrap()["ohm_per_km"].as_f64().unwrap();
        assert_eq!((ohm("75") / ohm("20") * 100.0).round(), 122.0);
    }

    #[test]
    fn response_and_other_json_types() {
        // Sizes: RapidTables chart. Drop: reference script, see core/src/tests.rs.
        let r = call(json!({ "wire": 12.0, "system": "single-phase", "length": "100 ft", "current": 15, "voltage": 120, "max_drop": 3 })).unwrap();
        assert_eq!((&r["size"], &r["diameter_mm"], &r["area_mm2"], &r["ohm_per_km"]), (&json!("AWG 12"), &json!(2.0525), &json!(3.3088), &json!(5.2107)));
        assert_eq!((&r["run"]["voltage_drop_v"], &r["run"]["voltage_drop_percent"]), (&json!(4.7647), &json!(3.971)));
        assert_eq!(r["run"]["smallest_size"], json!({ "size": "AWG 10", "drop_percent": 2.497 }));
        assert_eq!(
            r["result"],
            json!("AWG 12 copper wire at 20 °C: 2.0525 mm diameter, 3.3088 mm², 5.2107 Ω/km (1.5882 Ω per 1000 ft). Voltage drop: 4.7647 V (3.971% of 120 V). Smallest size within 3%: AWG 10.")
        );
        assert!(r["warning"].as_str().unwrap().contains("not a safety rating"));
        assert!(call(json!({ "wire": "12" })).unwrap()["warning"].as_str().unwrap().contains("ampacity"));
        assert_eq!(call(json!({ "wire": -3, "metal": "aluminum", "length": null })).unwrap()["size"], json!("AWG 4/0"));
        for (body, message) in [
            (json!({}), "also needs: length, current, voltage"),
            (json!({ "wire": 2.5 }), "2.5 mm²"),
            (json!({ "wire": ["12"] }), "must be text or a number"),
            (json!({ "wire": "12", "gauge": 1 }), "unknown field `gauge`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
