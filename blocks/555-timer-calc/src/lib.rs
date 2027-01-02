//! gizza-ai/555-timer-calc: frequency, duty cycle or pulse width of a 555 timer, and the
//! resistors for a wanted result. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_555_timer_calc_core as core;
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    mode: String,
    #[serde(default, deserialize_with = "text")]
    c: String,
    #[serde(default, deserialize_with = "text")]
    r1: String,
    #[serde(default, deserialize_with = "text")]
    r2: String,
    #[serde(default, deserialize_with = "text")]
    frequency: String,
    #[serde(default, deserialize_with = "text")]
    duty: String,
    #[serde(default, deserialize_with = "text")]
    pulse_width: String,
    #[serde(default, deserialize_with = "text")]
    e_series: String,
    #[serde(default, deserialize_with = "text")]
    r_tolerance: String,
    #[serde(default, deserialize_with = "text")]
    c_tolerance: String,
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

/// Oscillator values, or only the pulse width in monostable mode.
#[derive(Serialize, Default)]
#[serde(default)]
struct Timing {
    #[serde(skip_serializing_if = "Option::is_none")]
    frequency_hz: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    duty_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    period_s: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    time_high_s: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    time_low_s: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pulse_width_s: Option<f64>,
}

#[derive(Serialize)]
struct Standard {
    e_series: &'static str,
    r1_ohm: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    r2_ohm: Option<f64>,
    #[serde(flatten)]
    timing: Timing,
    error_percent: f64,
}

#[derive(Serialize)]
struct Spread {
    r_tolerance_percent: f64,
    c_tolerance_percent: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    frequency_hz: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    duty_percent: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pulse_width_s: Option<[f64; 2]>,
}

#[derive(Serialize)]
struct Resp {
    result: String,
    mode: &'static str,
    r1_ohm: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    r2_ohm: Option<f64>,
    c_farad: f64,
    #[serde(flatten)]
    timing: Timing,
    #[serde(skip_serializing_if = "Option::is_none")]
    standard: Option<Standard>,
    #[serde(skip_serializing_if = "Option::is_none")]
    spread: Option<Spread>,
    datasheet_constant_result: String,
    calculation: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::calculate(&core::Input {
        mode: &a.mode,
        r1: &a.r1,
        r2: &a.r2,
        c: &a.c,
        frequency: &a.frequency,
        duty: &a.duty,
        pulse_width: &a.pulse_width,
        e_series: &a.e_series,
        r_tolerance: &a.r_tolerance,
        c_tolerance: &a.c_tolerance,
    })
    .map_err(SkillError::InvalidArgs)?;
    let round = core::Solution::round;
    let one_shot = s.mode == core::Mode::Monostable;
    let timing = |t: core::Timing| {
        if one_shot {
            return Timing { pulse_width_s: Some(round(t.high)), ..Timing::default() };
        }
        Timing {
            frequency_hz: Some(round(t.frequency())),
            duty_percent: Some(round(t.duty())),
            period_s: Some(round(t.period())),
            time_high_s: Some(round(t.high)),
            time_low_s: Some(round(t.low)),
            pulse_width_s: None,
        }
    };
    let pair = |used: bool, (low, high): (f64, f64)| used.then(|| [round(low), round(high)]);
    Ok(Resp {
        result: s.result(),
        mode: s.mode.name(),
        r1_ohm: s.round_part(s.parts.r1),
        r2_ohm: (!one_shot).then(|| s.round_part(s.parts.r2)),
        c_farad: s.parts.c,
        timing: timing(s.timing),
        standard: s.standard.map(|n| Standard { e_series: n.series, r1_ohm: n.parts.r1, r2_ohm: (!one_shot).then_some(n.parts.r2), timing: timing(n.timing), error_percent: (n.error_percent * 100.0).round() / 100.0 }),
        spread: s.spread.map(|w| Spread { r_tolerance_percent: w.r_tolerance, c_tolerance_percent: w.c_tolerance, frequency_hz: pair(!one_shot, w.frequency), duty_percent: pair(!one_shot, w.duty), pulse_width_s: pair(one_shot, w.pulse_width) }),
        datasheet_constant_result: s.datasheet_text(),
        calculation: s.calculation(),
        notes: s.notes,
    })
}

const MODE: &str = "Circuit. astable: the standard oscillator with R1 (supply to pin 7), R2 (pin 7 to pins 2 and 6) and C; its duty cycle is always above 50%. astable_diode: the same with a diode across R2 that carries the charging current, for any duty cycle, also 50% and less; approximate, because the diode voltage is left out. monostable: one pulse per trigger, with one resistor (r1) and C.";
const C: &str = "Timing capacitor, always needed, such as \"100n\", \"0.1 uF\" or \"10 µF\". Units: pF, nF, µF, uF or F; 4n7 is 4.7 nF. From 1 pF to 10,000 µF. A value without a unit is an error, except below 0.0001, which is read as farads (1e-7 is 100 nF). mF and MFD are an error, because they can be microfarads or millifarads. Printed codes such as 104 are an error that tells the value. In all value fields: \"1,500\" is read as 1500, with a note; only one value per field, without a tolerance, voltage, range or calculation; at most 100 characters.";
const R1: &str = "To calculate the frequency and duty cycle: R1, such as \"4.7k\", \"4k7\", \"470 ohm\" or \"1M\". In monostable mode this is the only resistor. Without a unit it is Ω. M is mega; a small m is an error. From 1 Ω to 100 MΩ. Below 1 kΩ, or with a timing resistance (R1 + R2, or the larger one with a diode) above 3.4 MΩ, the result has a warning. Write \"solve\" to calculate the resistors from frequency and duty or from pulse_width. In every field except c and the lists, \"solve\", \"none\" and \"?\" mean that it is not given.";
const R2: &str = "To calculate the frequency and duty cycle: R2, in the same forms as r1. Needed together with r1 in the two astable modes. Write \"solve\" to calculate it, and \"none\" in monostable mode, which has only one resistor.";
const FREQUENCY: &str = "To calculate R1 and R2: the wanted frequency, such as \"50 Hz\" or \"1.5 kHz\". Needs duty and c, with r1 and r2 as \"solve\". Without a unit it is Hz. A time such as \"20 ms\" is read as the period, with a note. From 0.00001 Hz to 1 MHz; above 100 kHz the result has a warning. Astable modes only.";
const DUTY: &str = "To calculate R1 and R2: the wanted duty cycle, which is the time high divided by the period, such as \"60%\". Without % a number from 1 is a percentage; below 1 it is an error, because 0.6 could be 60%. From 0.1% to 99.9%, and above 50% in the mode astable. Astable modes only.";
const PULSE: &str = "To calculate the resistor in monostable mode: the wanted pulse width, such as \"10 ms\" or \"5 min\". Needs c, with r1 as \"solve\" and r2 as \"none\". Units: µs, us, ms, s, min or h; without a unit it is seconds, with a note; \"5m\" is an error. From 1 µs to 1,000,000 s; below 10 µs the result has a warning.";
const SERIES: &str = "Series for the nearest standard resistors: E12 or E24. Nearest in ohms, each resistor by itself; of two equally near values the higher one. Only used when resistors are calculated.";
const R_TOL: &str = "Tolerance of the resistors in percent, such as \"5%\", to get the lowest and highest result. From 0% to 50%, the same in both directions. Below 1 it needs the % sign. Left out: no range, or ±0% if only c_tolerance is given.";
const C_TOL: &str = "Tolerance of the capacitor in percent, such as \"10%\", to get the lowest and highest result. Same rules as r_tolerance. Electrolytic capacitors are often ±20%.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("c").required().describe(C))
        .param(Param::enumv("mode", core::MODES).default("astable").describe(MODE))
        .param(Param::string("r1").required().describe(R1))
        .param(Param::string("r2").required().describe(R2))
        .param(Param::string("frequency").describe(FREQUENCY))
        .param(Param::string("duty").describe(DUTY))
        .param(Param::string("pulse_width").describe(PULSE))
        .param(Param::enumv("e_series", core::SERIES).default("E24").describe(SERIES))
        .param(Param::string("r_tolerance").describe(R_TOL))
        .param(Param::string("c_tolerance").describe(C_TOL))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Timer555Calc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/555-timer-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate 555 timer frequency, duty cycle and pulse width from R and C, or the resistors for a wanted result",
    skill(
        description = "Calculate a 555 timer (NE555, LM555) in astable or monostable mode, in both directions. Give c with r1 and r2 to get the frequency, duty cycle, period, time high and time low; c with frequency and duty, and \"solve\" for r1 and r2, to get R1 and R2; in monostable mode c with r1 to get the pulse width, or c with pulse_width and \"solve\" for r1 to get the resistor; r2 is then \"none\". Exact formulas: time high = ln 2 × (R1 + R2) × C, time low = ln 2 × R2 × C, with a diode across R2 time high = ln 2 × R1 × C, monostable pulse = ln 3 × R1 × C; datasheet_constant_result has the value with the rounded 1.44 or 1.1, which differs by 0.19% or 0.13% (for the standard resistors if resistors are calculated). Returns result (short text), the parts in Ω and F, and the timing in Hz, s and percent with 6 significant digits. If resistors are calculated, r1_ohm, r2_ohm and the timing beside them are exact, and standard has the nearest E12 or E24 resistors, what they really give, and error_percent of the frequency or pulse width; tell the user both. With a tolerance, spread has the [lowest, highest] result of the circuit that would be built (the standard values if there are any), without the error of the timer itself. Always read the notes: they say how an unclear input was read and warn when values are outside the ranges of the datasheet (R below 1 kΩ, too large resistors, C below 1 nF or above 100 µF, above 100 kHz, pulses below 10 µs, the diode voltage). It does not do special limits of CMOS versions, modulation with the control pin, or simulation.",
        parameters = schema_json()
    ),
)]
impl Timer555Calc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "555-timer-calc", run) {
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
                "mode": { "type": "string", "enum": ["astable", "astable_diode", "monostable"], "default": "astable", "description": MODE },
                "c": { "type": "string", "description": C },
                "r1": { "type": "string", "description": R1 },
                "r2": { "type": "string", "description": R2 },
                "frequency": { "type": "string", "description": FREQUENCY },
                "duty": { "type": "string", "description": DUTY },
                "pulse_width": { "type": "string", "description": PULSE },
                "e_series": { "type": "string", "enum": ["E12", "E24"], "default": "E24", "description": SERIES },
                "r_tolerance": { "type": "string", "description": R_TOL },
                "c_tolerance": { "type": "string", "description": C_TOL }
            },
            "required": ["c", "r1", "r2"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "555-timer-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits in the descriptions are the real ones; the examples in them are read.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::OHMS, core::FARADS, core::HERTZ), ((1.0, 1e8), (1e-12, 1e-2), (1e-5, 1e6)));
        assert_eq!((core::SECONDS, core::DUTY, core::TOLERANCE, core::MAX_CHARS, core::BARE_FARADS), ((1e-6, 1e6), (0.1, 99.9), (0.0, 50.0), 100, 1e-4));
        assert_eq!((core::LOW_OHMS, core::HIGH_OHMS.0, core::GRAPH_FARADS, core::HIGH_HERTZ, core::SHORT_PULSE), (1e3, 3.4e6, (1e-9, 1e-4), 1e5, 1e-5));
        for c in ["100n", "0.1 uF", "10 µF", "4n7", "1e-7"] {
            assert!(call(json!({ "mode": "monostable", "r1": "10k", "c": c })).is_ok(), "{c}");
        }
        for r in ["4.7k", "4k7", "470 ohm", "1M"] {
            assert!(call(json!({ "r1": r, "r2": r, "c": "1u" })).is_ok(), "{r}");
        }
        for c in ["100", "10 mF", "10 MFD", "104", "100n 50V"] {
            assert!(call(json!({ "mode": "monostable", "r1": "10k", "c": c })).is_err(), "{c}");
        }
    }

    /// 8.2 kΩ, 68 kΩ and 10 nF: 1 kHz +0.048%, 52.8%; Wikipedia, "555 timer IC", table of
    /// astable examples. The other digits by hand: ln 2 × 76.2e3 × 1e-8 = 528.178 µs,
    /// ln 2 × 68e3 × 1e-8 = 471.340 µs.
    #[test]
    fn response_forward_and_other_json_types() {
        assert_eq!(
            call(json!({ "r1": 8200, "r2": "68k", "c": 1e-8, "r_tolerance": 5, "mode": null })).unwrap(),
            json!({
                "result": "frequency 1.00048 kHz, duty cycle 52.8433%",
                "mode": "astable", "r1_ohm": 8200.0, "r2_ohm": 68000.0, "c_farad": 1e-8,
                "frequency_hz": 1000.48, "duty_percent": 52.8433, "period_s": 0.000999518, "time_high_s": 0.000528178, "time_low_s": 0.00047134,
                "spread": { "r_tolerance_percent": 5.0, "c_tolerance_percent": 0.0, "frequency_hz": [952.84, 1053.14], "duty_percent": [52.5865, 53.1239] },
                "datasheet_constant_result": "998.613 Hz with the rounded 1.44 of the datasheets (0.19% lower)",
                "calculation": "f = 1 ÷ (ln 2 × (R1 + 2 × R2) × C) = 1 ÷ (0.693147 × (8.2 kΩ + 2 × 68 kΩ) × 10 nF) = 1.00048 kHz",
                "notes": ["C: \"1e-8\" has no unit and was read as farads: 10 nF (0.01 µF)."]
            })
        );
    }

    /// 91 kΩ and 1 µF give 100 ms −0.026%; Wikipedia, same article, monostable examples.
    /// Exact: 0.1 ÷ (1.0986123 × 1e-6) = 91023.9 Ω.
    #[test]
    fn response_reverse() {
        let r = call(json!({ "mode": "monostable", "pulse_width": "100 ms", "c": "1 µF" })).unwrap();
        assert_eq!(r["r1_ohm"], json!(91023.9));
        assert_eq!(r["standard"], json!({ "e_series": "E24", "r1_ohm": 91000.0, "pulse_width_s": 0.0999737, "error_percent": -0.03 }));
        assert_eq!(r["result"], json!("R1 = 91.0239 kΩ; nearest E24: R1 = 91 kΩ, which gives pulse width 99.9737 ms"));
        assert!(r.get("frequency_hz").is_none() && r.get("r2_ohm").is_none() && r.get("spread").is_none() && r.get("notes").is_none());
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "Enter R1 and R2"),
            (json!({ "r1": [5] }), "must be text or a number"),
            (json!({ "r1": "1k", "r2": "1k" }), "C is missing"),
            (json!({ "c": "1u", "duty": 0.5, "frequency": 100 }), "two meanings"),
            (json!({ "c": "1u", "duty": 50, "frequency": 100 }), "astable_diode"),
            (json!({ "c": "1u", "vcc": 5 }), "unknown field `vcc`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
