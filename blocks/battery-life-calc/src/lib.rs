//! gizza-ai/battery-life-calc: runtime of a battery from its capacity and the load, and the
//! reverse. Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_battery_life_calc_core as core;
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    capacity: String,
    #[serde(default, deserialize_with = "text")]
    load: String,
    #[serde(default, deserialize_with = "text")]
    voltage: String,
    #[serde(default, deserialize_with = "text")]
    usable: String,
    #[serde(default, deserialize_with = "text")]
    efficiency: String,
    #[serde(default, deserialize_with = "text")]
    sleep_load: String,
    #[serde(default, deserialize_with = "text")]
    active_share: String,
    #[serde(default, deserialize_with = "text")]
    runtime: String,
}

/// Agents often send 12 instead of "12".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text, such as \"2000 mAh\", or a number")),
    }
}

/// Numbers have 6 significant digits, as in the text. Unknown values are left out.
#[derive(Serialize)]
struct Resp {
    calculated: &'static str,
    result: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    runtime_hours: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    capacity_ah: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    capacity_wh: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    voltage_v: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    usable_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    efficiency_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    average_load_a: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    average_load_w: Option<f64>,
    calculation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    left_for_device: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    caution: Option<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::calculate(&core::Input {
        capacity: &a.capacity,
        load: &a.load,
        voltage: &a.voltage,
        usable: &a.usable,
        efficiency: &a.efficiency,
        sleep_load: &a.sleep_load,
        active_share: &a.active_share,
        runtime: &a.runtime,
    })
    .map_err(|e| SkillError::InvalidArgs(e.message()))?;
    let round = |v: Option<f64>| v.map(core::round);
    Ok(Resp {
        calculated: match r.solved {
            core::Solved::Runtime => "runtime",
            core::Solved::Capacity => "capacity",
            core::Solved::Conversion => "conversion",
            core::Solved::AverageLoad => "average_load",
        },
        result: r.result,
        runtime_hours: round(r.hours),
        capacity_ah: round(r.ah),
        capacity_wh: round(r.wh),
        voltage_v: round(r.volts),
        usable_percent: round(r.usable),
        efficiency_percent: round(r.efficiency),
        average_load_a: round(r.amps),
        average_load_w: round(r.watts),
        calculation: r.calculation,
        left_for_device: r.left,
        caution: r.caution,
        notes: r.notes,
    })
}

const CAPACITY: &str = "Battery capacity with its unit, such as \"2000 mAh\", \"100 Ah\" or \"37 Wh\". Units: mAh, Ah, mWh, Wh, kWh, in small or capital letters; \"MAH\" is mAh, with a note, but \"MWh\" is an error. A number without a unit is an error. From 0.001 mAh to 1,000,000 Ah, or 0.001 mWh to 1,000 kWh. Write \"solve\" to calculate it from load and runtime, or to get only an average load. The mAh of a power bank are usually counted at 3.7 V, not at its 5 V output. In all fields: one value of at most 100 characters, no ranges or calculations, no spaces inside a number; \"10,000\" is read as 10000 and \"10.000\" as 10, each with a note, so best write 10000.";
const LOAD: &str = "What the device draws, with its unit, such as \"50 mA\", \"20 uA\" or \"60 W\". Units: µA (or uA), mA, A, µW, mW, W, kW; \"MA\" is mA, with a note, but \"MW\" is an error. A current is the one drawn from the battery. For a device behind a voltage converter, such as at the 5 V output of a power bank, enter its power in W. \"5V 2A\" is an error: write \"10 W\". Above 0, from 0.001 µA to 1,000,000 A or 0.001 µW to 1,000 kW. With sleep_load and active_share, it is the load while the device is active. Write \"none\" to convert capacity between mAh and Wh with voltage.";
const VOLTAGE: &str = "Battery voltage in V, such as \"3.7 V\" or \"12 V\"; the V can be left out. Needed when the capacity is in mAh or Ah and the load in W, or the capacity in Wh and the load in mA or A, or for a conversion between mAh and Wh. It is never assumed. The voltage of the battery, not of the mains or of a USB output. From 0.1 V to 1,500 V; mV works too.";
const USABLE: &str = "Part of the capacity that is used, in percent (the depth of discharge), such as \"50%\" for a battery that must not go below half. From 1% to 100%, and 100% if empty. 0.5 is read as 50%, with a note; a bare 1 is an error.";
const EFFICIENCY: &str = "Efficiency of the converter or inverter between battery and device, in percent, such as \"85%\". From 1% to 100%, and 100% if empty. 0.85 is read as 85%, with a note; a bare 1 is an error.";
const SLEEP: &str = "Optional, together with active_share, for a device that sleeps most of the time: the load while it sleeps, such as \"10 uA\", or 0 if it is off then. Same units as load.";
const ACTIVE: &str = "Optional, together with sleep_load: the part of the time in which the device is active, in percent from 0 to 100, such as \"1%\". It is active time ÷ whole cycle × 100: 0.6 s in every 60 s is 1%. Between 0 and 1 the percent sign is needed: \"0.5%\", as 0.5 could be 50%. A bare 1 is 1%, with a note.";
const RUNTIME: &str = "Wanted runtime, to calculate the capacity; then write \"solve\" for capacity. Such as \"24 h\", \"90 min\", \"8 h 30 min\", \"30 days\" or \"6 months\". Units: s, min, h, days, weeks, months, years (365.25 days). \"8:30\", \"6 m\" and a number without a unit are errors. From 1 second to 100 years.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("capacity").required().describe(CAPACITY))
        .param(Param::string("load").required().describe(LOAD))
        .param(Param::string("voltage").describe(VOLTAGE))
        .param(Param::string("runtime").describe(RUNTIME))
        .param(Param::string("usable").default("100%").describe(USABLE))
        .param(Param::string("efficiency").default("100%").describe(EFFICIENCY))
        .param(Param::string("sleep_load").describe(SLEEP))
        .param(Param::string("active_share").describe(ACTIVE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct BatteryLifeCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/battery-life-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Estimate battery runtime from capacity and load, or the capacity for a runtime, and convert mAh to Wh",
    skill(
        description = "Battery runtime: hours = capacity × usable × efficiency ÷ load. What is calculated follows from the fields that are given. capacity and load: the runtime. capacity \"solve\", load and runtime: the capacity needed. capacity, load \"none\" and voltage: the conversion between mAh and Wh (Wh = Ah × V). capacity \"solve\", load, sleep_load and active_share: the average load; with a capacity, the runtime at that average. Returns calculated, result (the answer with its unit), runtime_hours, capacity_ah, capacity_wh, average_load_a and average_load_w as far as they are known, with 6 significant digits, the calculation, left_for_device (for a conversion with usable or efficiency below 100%), a caution and notes. Read the notes if there are any: they say how an unclear input was read, that the mAh of a power bank count at 3.7 V (from 5,000 mAh), that a voltage looks like the mains, or that a runtime above 10 years is limited by self-discharge. It is an estimate: the real runtime is shorter at high currents, in the cold and with an old battery. Not included: Peukert's law, self-discharge, charging time, cells in series or parallel, airline limits.",
        parameters = schema_json()
    ),
)]
impl BatteryLifeCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "battery-life-calc", run) {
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
                "capacity": { "type": "string", "description": CAPACITY },
                "load": { "type": "string", "description": LOAD },
                "voltage": { "type": "string", "description": VOLTAGE },
                "usable": { "type": "string", "default": "100%", "description": USABLE },
                "efficiency": { "type": "string", "default": "100%", "description": EFFICIENCY },
                "sleep_load": { "type": "string", "description": SLEEP },
                "active_share": { "type": "string", "description": ACTIVE },
                "runtime": { "type": "string", "description": RUNTIME }
            },
            "required": ["capacity", "load"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "battery-life-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::CAPACITY_RANGE, core::LOAD_RANGE, core::VOLTAGE_RANGE), ((1e-6, 1e6), (1e-9, 1e6), (0.1, 1500.0)));
        assert_eq!((core::MAX_CHARS, core::MIN_SHARE, core::YEAR_HOURS, core::RUNTIME_RANGE), (100, 1.0, 365.25 * 24.0, (1.0 / 3600.0, 876600.0)));
        assert_eq!((core::LONG_YEARS, core::POWER_BANK_MAH), (10.0, 5000.0));
        let fine = |field: &str, text: &str| {
            let mut body = json!({ "capacity": "1 Ah", "load": "1 A", "voltage": 1 });
            if field == "runtime" {
                body.as_object_mut().unwrap().remove("capacity");
            }
            if field == "sleep_load" {
                body["active_share"] = json!("50%");
            }
            if field == "active_share" {
                body["sleep_load"] = json!("1 mA");
            }
            body[field] = json!(text);
            call(body).is_ok()
        };
        for (field, good, bad) in [
            ("capacity", &["2000 mAh", "100 Ah", "37 Wh", "5 mWh", "5 kWh", "5 MAH", "0.001 mAh", "1000000 Ah", "0.001 mWh", "1,000 kWh"][..], &["2000", "5 MWh", "0.0009 mAh", "1000001 Ah", "1 000 mAh", "1-2 Ah"][..]),
            ("load", &["50 mA", "20 uA", "20 µA", "60 W", "1 µW", "1 mW", "1 kW", "5 MA", "0.001 µA", "1000000 A", "0.001 µW", "1000 kW"], &["5V 2A", "5 MW", "0", "0.0009 µA", "1001 kW"]),
            ("voltage", &["3.7 V", "12 V", "12", "0.1 V", "1500 V", "500 mV"], &["0.09", "1501"]),
            ("usable", &["50%", "1%", "100%", "0.5"], &["1", "0.9%", "101"]),
            ("efficiency", &["85%", "0.85", "85"], &["1", "0"]),
            ("sleep_load", &["10 uA", "0", "1 mW"], &["10"]),
            ("active_share", &["1%", "0.5%", "0", "100", "1"], &["0.5", "101%"]),
            ("runtime", &["24 h", "90 min", "8 h 30 min", "30 days", "6 months", "1 s", "2 weeks", "100 years"], &["8:30", "6 m", "30", "101 years"]),
        ] {
            for text in good {
                assert!(fine(field, text), "{field} {text}");
            }
            for text in bad {
                assert!(!fine(field, text), "{field} {text}");
            }
        }
    }

    #[test]
    fn response_and_other_json_types() {
        // From the task, and by hand: 100 Ah × 12 V × 50% × 85% ÷ 60 W = 8.5 h
        assert_eq!(
            call(json!({ "capacity": "100 Ah", "voltage": 12, "load": "60 W", "usable": 50, "efficiency": "85%" })).unwrap(),
            json!({
                "calculated": "runtime", "result": "8.5 h (8 h 30 min)", "runtime_hours": 8.5,
                "capacity_ah": 100.0, "capacity_wh": 1200.0, "voltage_v": 12.0, "usable_percent": 50.0, "efficiency_percent": 85.0,
                "average_load_a": 5.0, "average_load_w": 60.0,
                "calculation": "1,200 Wh × 50% × 85% ÷ 60 W = 8.5 h", "caution": core::CAUTION
            })
        );
        let r = call(json!({ "load": "80 mA", "sleep_load": "10 uA", "active_share": "1%", "capacity": "solve" })).unwrap();
        assert_eq!((&r["calculated"], &r["average_load_a"], &r["usable_percent"]), (&json!("average_load"), &json!(0.0008099), &Value::Null));
        for (body, message) in [
            (json!({}), "Fill in capacity and load"),
            (json!({ "capacity": null, "load": "1 A" }), "Add capacity"),
            (json!({ "capacity": 2000, "load": "50 mA" }), "has no unit"),
            (json!({ "capacity": "2000 mAh", "load": "5 W" }), "battery voltage is needed"),
            (json!({ "capacity": ["2 Ah"] }), "must be text"),
            (json!({ "capacity": "2 Ah", "current": "1 A" }), "unknown field `current`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
