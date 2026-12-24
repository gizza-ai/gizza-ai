//! gizza-ai/led-resistor-calc: series resistor for one LED or several in series, with the
//! nearest E-series value. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_led_resistor_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    supply: String,
    #[serde(default, deserialize_with = "text")]
    forward_voltage: String,
    #[serde(default, deserialize_with = "text")]
    current: String,
    #[serde(default, deserialize_with = "text")]
    leds: String,
    #[serde(default, deserialize_with = "text")]
    e_series: String,
}

/// Agents often send 12 instead of "12", or "3" instead of 3.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text or a number, such as \"20 mA\" or 12")),
    }
}

#[derive(Serialize)]
struct Standard {
    ohm: f64,
    current_a: f64,
    current_error_percent: f64,
    resistor_power_w: f64,
}

impl From<core::Standard> for Standard {
    fn from(s: core::Standard) -> Self {
        Standard { ohm: s.ohms, current_a: s.current, current_error_percent: s.error_percent, resistor_power_w: s.resistor_power }
    }
}

#[derive(Serialize)]
struct Resp {
    result: String,
    resistance_ohm: f64,
    e_series: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    nearest: Option<Standard>,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_higher: Option<Standard>,
    supply_v: f64,
    forward_voltage_v: f64,
    leds: u32,
    current_a: f64,
    leds_total_voltage_v: f64,
    resistor_voltage_v: f64,
    resistor_power_w: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    resistor_rating_w: Option<f64>,
    power_per_led_w: f64,
    total_power_w: f64,
    efficiency_percent: f64,
    calculation: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::calculate(&core::Input { supply: &a.supply, forward_voltage: &a.forward_voltage, current: &a.current, leds: &a.leds, e_series: &a.e_series }).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        result: s.result,
        resistance_ohm: s.resistance,
        e_series: s.series,
        nearest: s.nearest.map(Into::into),
        next_higher: s.next_higher.map(Into::into),
        supply_v: s.supply,
        forward_voltage_v: s.forward_voltage,
        leds: s.leds,
        current_a: s.current,
        leds_total_voltage_v: s.led_voltage,
        resistor_voltage_v: s.resistor_voltage,
        resistor_power_w: s.resistor_power,
        resistor_rating_w: s.rating,
        power_per_led_w: s.led_power,
        total_power_w: s.total_power,
        efficiency_percent: s.efficiency_percent,
        calculation: s.calculation,
        notes: s.notes,
    })
}

const SUPPLY: &str = "DC supply voltage, such as \"12 V\". Units: V, mV or kV; without a unit it is V. 3V3 is 3.3 V. From 0.1 V to 1000 V, above the forward voltage of all LEDs in series together. For a supply that varies, enter the highest voltage, such as 14.5 V in a car. AC (\"12 VAC\") is an error. In supply, forward_voltage and current: use a dot for decimals; \"1,500\" is an error because it could be 1500 or 1.5; \"2,1\" is read as 2.1, with a note; 2e-2 and 2 x 10^-2 work; no ranges, tolerances, percentages, fractions, calculations, zero, minus signs or spaces inside a number; at most 100 characters.";
const FORWARD: &str = "Forward voltage of ONE LED at the wanted current, from its datasheet, such as \"2.1 V\". Not the sum for several LEDs. Same units as supply, from 0.1 V to 1000 V. A colour such as \"red\" is an error. If there is no datasheet, estimate: red 2 V, orange, yellow or simple green 2.1 V, bright green 3 V, blue or white 3.2 V, infrared 1.2 V. For LEDs of different types in series, enter the sum here and leave leds at 1.";
const CURRENT: &str = "Current you want through the LED, such as \"20 mA\". Units: mA, A, µA or uA. Without a unit it is mA, with a note; below 1 without a unit is an error, because 0.02 could be amps. From 1 µA to 10 A. Small LEDs are often rated for 20 mA and are bright enough at 5 to 10 mA. For a power in W, divide it by the forward voltage first.";
const LEDS: &str = "How many equal LEDs are in series with this one resistor, a whole number from 1 to 100. Not LEDs in parallel: give each parallel LED or string its own resistor and calculate one string.";
const E_SERIES: &str = "Series of standard resistor values for nearest and next_higher: E12 (±10%), E24 (±5%), E48 (±2%) or E96 (±1%). Standard values are given from 0.1 Ω to 10 MΩ.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("supply").required().describe(SUPPLY))
        .param(Param::string("forward_voltage").required().describe(FORWARD))
        .param(Param::string("current").required().describe(CURRENT))
        .param(Param::integer("leds").default(1).min(1.0).max(100.0).describe(LEDS))
        .param(Param::enumv("e_series", core::NAMES).default("E24").describe(E_SERIES))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct LedResistorCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/led-resistor-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the series resistor for an LED, with the nearest E-series value, real current and power",
    skill(
        description = "Calculate the series (current-limiting) resistor for one LED or several equal LEDs in series on a DC supply: R = (supply - leds × forward_voltage) ÷ current. Returns result (short text), resistance_ohm (calculated) and two standard values of the chosen E-series: nearest (nearest in ohms; it can be lower than calculated, which gives more current than wanted) and next_higher (the lowest value that does not exceed the wanted current, the safer choice), which are the same if the nearest value is not lower. Each has the current it gives, its error and the power in the resistor. Also the voltages, the power in the resistor, per LED and in total, efficiency_percent (the part of the power that reaches the LEDs), resistor_rating_w (the smallest common power rating of at least twice the power; missing above 10 W), calculation and notes. All values are in V, A, Ω and W with 6 significant digits. Read the notes if there are any: they say how an unclear input was read, that too little voltage is left for the resistor to keep the current steady, that the resistor gets hot (over 1 W) or that the supply is dangerous (over 60 V). It does not do AC or mains, LEDs in parallel on one resistor, LED driver circuits, or the current for a given resistor.",
        parameters = schema_json()
    ),
)]
impl LedResistorCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "led-resistor-calc", run) {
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
                "supply": { "type": "string", "description": SUPPLY },
                "forward_voltage": { "type": "string", "description": FORWARD },
                "current": { "type": "string", "description": CURRENT },
                "leds": { "type": "integer", "default": 1, "minimum": 1, "maximum": 100, "description": LEDS },
                "e_series": { "type": "string", "enum": ["E12", "E24", "E48", "E96"], "default": "E24", "description": E_SERIES }
            },
            "required": ["supply", "forward_voltage", "current"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "led-resistor-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::VOLTS, core::AMPS, core::MAX_LEDS, core::MAX_CHARS), ((0.1, 1000.0), (1e-6, 10.0), 100, 100));
        assert_eq!((core::STANDARD_RANGE, core::RATING_FACTOR, core::HOT, core::DANGER), ((0.1, 1e7), 2.0, 1.0, 60.0));
        let supply = |v: &str| call(json!({ "supply": v, "forward_voltage": "0.1", "current": "20 mA" })).map(|r| r["supply_v"].as_f64().unwrap());
        for (text, value) in [("12 V", 12.0), ("500 mV", 0.5), ("1 kV", 1000.0), ("12", 12.0), ("3V3", 3.3), ("14.5 V", 14.5), ("2,1", 2.1)] {
            assert_eq!(supply(text).unwrap(), value, "{text}");
        }
        for bad in ["12 VAC", "1,500", "1-2", "5 V ±5%", "50%", "1/2", "1+1", "0", "-5", "1 500", "1001"] {
            assert!(supply(bad).is_err(), "{bad}");
        }
        let current = |v: Value| call(json!({ "supply": 12, "forward_voltage": "2.1 V", "current": v })).map(|r| r["current_a"].as_f64().unwrap());
        for (value, amps) in [(json!("20 mA"), 0.02), (json!("0.02 A"), 0.02), (json!("1 µA"), 1e-6), (json!("1 uA"), 1e-6), (json!(20), 0.02), (json!("2e-2 A"), 0.02), (json!("2 x 10^-2 A"), 0.02), (json!("10 A"), 10.0)] {
            assert_eq!(current(value.clone()).unwrap(), amps, "{value}");
        }
        for bad in [json!(0.02), json!("1 W"), json!("11 A")] {
            assert!(current(bad.clone()).is_err(), "{bad}");
        }
        assert!(call(json!({ "supply": 5, "forward_voltage": "red", "current": "20 mA" })).unwrap_err().contains("2 V"));
    }

    #[test]
    fn response_and_other_json_types() {
        // 350 Ω, next E12 value 390 Ω, 17.95 mA, 126 mW, LED share 22.2%:
        // https://www.firgelliauto.com/blogs/engineering-calculators/led-calculator. The values
        // for 330 Ω by hand: 7 ÷ 330 = 21.2121 mA, 49 ÷ 330 = 0.148485 W, 350 ÷ 330 = 1.0606.
        assert_eq!(
            call(json!({ "supply": "9 V", "forward_voltage": "2 V", "current": "20 mA", "e_series": "E12" })).unwrap(),
            json!({
                "result": "350 Ω (nearest E12 value: 330 Ω; next higher: 390 Ω)",
                "resistance_ohm": 350.0, "e_series": "E12",
                "nearest": { "ohm": 330.0, "current_a": 0.0212121, "current_error_percent": 6.06, "resistor_power_w": 0.148485 },
                "next_higher": { "ohm": 390.0, "current_a": 0.0179487, "current_error_percent": -10.26, "resistor_power_w": 0.125641 },
                "supply_v": 9.0, "forward_voltage_v": 2.0, "leds": 1, "current_a": 0.02,
                "leds_total_voltage_v": 2.0, "resistor_voltage_v": 7.0,
                "resistor_power_w": 0.14, "resistor_rating_w": 0.5, "power_per_led_w": 0.04, "total_power_w": 0.18,
                "efficiency_percent": 22.2222,
                "calculation": "R = (supply − forward voltage) ÷ current = (9 V − 2 V) ÷ 20 mA = 350 Ω"
            })
        );
        // Three LEDs of 1.8 V on 9 V: 180 Ω, https://lastminuteengineers.com/led-series-resistor-calculator/
        for leds in [json!(3), json!("3"), json!(3.0)] {
            let r = call(json!({ "supply": 9, "forward_voltage": 1.8, "current": 20, "leds": leds, "e_series": null })).unwrap();
            assert_eq!((&r["resistance_ohm"], &r["leds"], &r["e_series"], &r["nearest"]["ohm"]), (&json!(180.0), &json!(3), &json!("E24"), &json!(180.0)));
        }
        for (body, message) in [
            (json!({}), "supply is missing"),
            (json!({ "supply": 12, "forward_voltage": 2 }), "current is missing"),
            (json!({ "supply": [5] }), "must be text or a number"),
            (json!({ "supply": 12, "forward_voltage": 2, "current": "20 mA", "leds": 101 }), "from 1 to 100"),
            (json!({ "supply": 12, "forward_voltage": 2, "current": "20 mA", "e_series": "E6" }), "E12, E24, E48 or E96"),
            (json!({ "supply": 12, "forward_voltage": 2, "current": "20 mA", "colour": "red" }), "unknown field `colour`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
