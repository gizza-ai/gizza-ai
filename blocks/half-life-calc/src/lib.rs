//! gizza-ai/half-life-calc: exponential decay with a half-life, for any missing value.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_half_life_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    start_amount: String,
    #[serde(default, deserialize_with = "text")]
    remaining_amount: String,
    #[serde(default, deserialize_with = "text")]
    elapsed_time: String,
    #[serde(default, deserialize_with = "text")]
    half_life: String,
}

/// Agents often send 5 instead of "5".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text or a number, such as \"80 mg\" or 0.5")),
    }
}

#[derive(Serialize)]
struct Resp {
    solved_for: &'static str,
    result: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<f64>,
    #[serde(skip_serializing_if = "String::is_empty")]
    unit: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    start_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    remaining_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    decayed_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    percent_remaining: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    percent_decayed: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fraction_remaining: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    elapsed_time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    elapsed_seconds: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    number_of_half_lives: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    half_life: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    half_life_seconds: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    decay_constant: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    decay_constant_per_second: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mean_lifetime: Option<String>,
    calculation: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let input = core::Input { start_amount: &a.start_amount, remaining_amount: &a.remaining_amount, elapsed_time: &a.elapsed_time, half_life: &a.half_life };
    let d = core::calculate(&input).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        solved_for: d.solved_for,
        result: d.result,
        value: d.value,
        unit: d.unit,
        start_amount: d.start_amount,
        remaining_amount: d.remaining_amount,
        decayed_amount: d.decayed_amount,
        percent_remaining: d.percent_remaining,
        percent_decayed: d.percent_decayed,
        fraction_remaining: d.fraction_remaining,
        elapsed_time: d.elapsed_time,
        elapsed_seconds: d.elapsed_seconds,
        number_of_half_lives: d.number_of_half_lives,
        half_life: d.half_life,
        half_life_seconds: d.half_life_seconds,
        decay_constant: d.decay_constant,
        decay_constant_per_second: d.decay_constant_per_second,
        mean_lifetime: d.mean_lifetime,
        calculation: d.calculation,
        notes: d.notes,
    })
}

const START_AMOUNT: &str = "Amount at the beginning (N0) with its unit, such as \"80 mg\", \"100%\", \"13.6 dpm/g\" or \"1e6 atoms\". Write \"solve\" to calculate it, or if it is not known and only percentages matter. Any unit of an amount, concentration or activity works. Different units are converted within mass (kg, g, mg, µg or ug or mcg, ng, pg, lb, oz), moles (mol, mmol), activity (Bq to PBq, pCi to MCi, dpm), mass per volume (such as mg/L and ng/mL), molar concentration (mol/L or M, mmol/L or mM) and volume (L, mL); any other unit has to be the same text in both amounts. Upper and lower case matter. No names of substances, pH or dB. In all fields: the value must be above 0 (only the elapsed time can be 0); use a dot for decimals; \"5,730\" is read as 5730 and \"2,5\" as 2.5, both with a note, and an error if the two forms are mixed; 1.5e-3 and 5 x 10^-3 work; no ranges or spaces inside a number; at most 100 characters; numbers from 1e-30 to 1e30. A calculated start amount above 1e300 is an error.";
const REMAINING_AMOUNT: &str = "Amount that is left after the elapsed time (N), not the amount that has decayed. Write it with the same kind of unit as the start amount, such as \"20 mg\", or as a share of the start amount: \"25%\" or \"1/4\" means that this share is left, with a note; \"75% decayed\" means that 25% is left. Write \"solve\" to calculate it. It cannot be larger than the start amount, and not 0, which a decay never reaches. A number without a unit next to a start amount with a unit is an error, because 25 could be 25 mg or 25%. Without a start amount, a number below 1 such as 0.25 is read as a fraction, with a note. If the start amount is a percentage below 100%, a percentage here is on the same scale and not a share of it, with a note.";
const ELAPSED_TIME: &str = "Time between the two amounts (t) with its unit, such as \"24 h\", \"15 years\", \"1 h 30 min\" or \"3 half-lives\". Write \"solve\" to calculate it. Units: s, min, h, days, weeks, months, years, decades, centuries, thousand years (kyr, ka), million years (Myr, Ma), billion years (Gyr, Ga), ms, µs or us, ns, ps, fs. It can have another unit than the half-life: a year is counted as 365.25 days and a month as 30.4375 days. \"m\" is an error, because it could be minutes or months. No dates and no \"1:30\". Without a unit on both times they are read in the same unit, with a note; without a unit on one of them it is an error.";
const HALF_LIFE: &str = "Half-life (T) with its unit, such as \"8 h\", \"5730 years\" or \"4.5 billion years\", in the units of elapsed_time. Write \"solve\" to calculate it. The tool has no table of nuclides or drugs, so look the half-life up. Instead of it you can enter a decay constant, such as \"0.132 per year\" or \"0.132 /y\", or a mean lifetime, such as \"mean 8267 years\", both with a note. A loss in percent per time (\"5% per year\") is an error.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("start_amount").required().describe(START_AMOUNT))
        .param(Param::string("remaining_amount").required().describe(REMAINING_AMOUNT))
        .param(Param::string("elapsed_time").required().describe(ELAPSED_TIME))
        .param(Param::string("half_life").required().describe(HALF_LIFE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct HalfLifeCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/half-life-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate exponential decay: remaining amount, start amount, elapsed time or half-life",
    skill(
        description = "Exponential decay with a half-life, N = N0 × (1/2)^(t ÷ T), for radioactive decay, radiocarbon dating and the elimination of a drug. Give three of start_amount, remaining_amount, elapsed_time and half_life and write \"solve\" for the fourth, which is calculated. More than one can be \"solve\": a remaining amount of \"25%\" and a half-life give the elapsed time, the elapsed time and the half-life alone give the percentage that remains, the two amounts alone the number of half-lives, and the half-life alone the decay constant and the mean lifetime. Returns solved_for, result (the answer with its unit), value and unit, and what is known of start_amount, remaining_amount, decayed_amount, percent_remaining, percent_decayed, fraction_remaining, elapsed_time, number_of_half_lives, half_life, decay_constant (ln 2 ÷ T), mean_lifetime (T ÷ ln 2), seconds, calculation and notes, with 6 significant digits. Read the notes if there are any: they say how an unclear value was read. Remainders below 1e-300 are given as \"less than 1e-300\", without value. A year is 365.25 days. It assumes one constant half-life and a single start amount: no decay chains, no repeated doses, no calibration of radiocarbon ages, no growth. It has no table of half-lives. It is not medical advice.",
        parameters = schema_json()
    ),
)]
impl HalfLifeCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "half-life-calc", run) {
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
                "start_amount": { "type": "string", "description": START_AMOUNT },
                "remaining_amount": { "type": "string", "description": REMAINING_AMOUNT },
                "elapsed_time": { "type": "string", "description": ELAPSED_TIME },
                "half_life": { "type": "string", "description": HALF_LIFE }
            },
            "required": ["start_amount", "remaining_amount", "elapsed_time", "half_life"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "half-life-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits, units and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(START_AMOUNT.contains(&format!("at most {} characters; numbers from {:e} to {:e}", core::MAX_CHARS, core::MIN_VALUE, core::MAX_VALUE)));
        assert!(START_AMOUNT.contains(&format!("above {:e} is an error", core::LARGEST)));
        for (unit, seconds) in [
            ("s", 1.0), ("min", 60.0), ("h", 3600.0), ("days", 86400.0), ("weeks", 604800.0), ("months", 2629800.0), ("years", 31557600.0), ("decades", 315576000.0), ("centuries", 3155760000.0),
            ("thousand years", 3.15576e10), ("kyr", 3.15576e10), ("ka", 3.15576e10), ("million years", 3.15576e13), ("Myr", 3.15576e13), ("Ma", 3.15576e13), ("billion years", 3.15576e16), ("Gyr", 3.15576e16), ("Ga", 3.15576e16),
            ("ms", 1e-3), ("µs", 1e-6), ("us", 1e-6), ("ns", 1e-9), ("ps", 1e-12), ("fs", 1e-15),
        ] {
            let r = call(json!({ "half_life": format!("1 {unit}") })).unwrap_or_else(|e| panic!("{unit}: {e}"));
            assert_eq!(r["half_life_seconds"], json!(seconds), "{unit}");
        }
        for (start, rest) in [
            ("1 kg", "500 g"), ("1 g", "500 mg"), ("1 mg", "500 µg"), ("1 mg", "500 ug"), ("1 mg", "500 mcg"), ("1 ug", "500 ng"), ("1 ng", "500 pg"), ("1 lb", "8 oz"), ("1 mol", "500 mmol"),
            ("1 PBq", "500 TBq"), ("1 kBq", "500 Bq"), ("1 nCi", "500 pCi"), ("1 MCi", "500 kCi"), ("2 Bq", "60 dpm"), ("1 mg/L", "500 ng/mL"), ("1 mmol/L", "0.5 mM"), ("1 M", "500 mmol/L"), ("1 mol/L", "500 mM"), ("1 L", "500 mL"), ("1e6 atoms", "5e5 atoms"), ("13.6 dpm/g", "6.8 dpm/g"),
        ] {
            let r = call(json!({ "start_amount": start, "remaining_amount": rest })).unwrap_or_else(|e| panic!("{start}: {e}"));
            assert_eq!(r["value"], json!(1.0), "{start}, {rest}");
        }
        for (field, bad) in [
            ("start_amount", "5 pH"), ("start_amount", "5 dB"), ("start_amount", "0 g"), ("start_amount", "1-2 g"), ("start_amount", "1 500 g"), ("start_amount", "1e31 g"),
            ("elapsed_time", "5 m"), ("elapsed_time", "1:30"), ("elapsed_time", "2026-01-01"), ("elapsed_time", "5"),
            ("half_life", "5% per year"), ("half_life", "0 h"), ("half_life", "5"),
        ] {
            let mut body = json!({ "start_amount": "80 mg", "elapsed_time": "5 h", "half_life": "2 h" });
            body[field] = json!(bad);
            assert!(call(body).is_err(), "{bad}");
        }
        for text in ["0.132 per year", "0.132 /y", "mean 8267 years"] {
            assert!(call(json!({ "half_life": text })).unwrap()["notes"][0].as_str().unwrap().contains("was read as"), "{text}");
        }
    }

    #[test]
    fn response_and_other_json_types() {
        // Two half-lives leave a quarter. ln 2 ÷ 5730 = 1.20968e-4 and 5730 ÷ ln 2 = 8266.64 (bc -l).
        assert_eq!(
            call(json!({ "remaining_amount": "25% left", "half_life": "5730 years" })).unwrap(),
            json!({
                "solved_for": "elapsed_time", "result": "11460 years", "value": 11460.0, "unit": "years",
                "percent_remaining": "25%", "percent_decayed": "75%", "fraction_remaining": 0.25,
                "elapsed_time": "11460 years", "elapsed_seconds": 361650000000.0, "number_of_half_lives": 2.0,
                "half_life": "5730 years", "half_life_seconds": 180825000000.0,
                "decay_constant": "0.000120968 per year (3.83325e-12 per second)", "decay_constant_per_second": 3.83325e-12,
                "mean_lifetime": "8266.64 years",
                "calculation": "elapsed time = half-life × log2(start amount ÷ remaining amount) = 5730 years × log2(100% ÷ 25%) = 5730 years × 2 = 11460 years",
                "notes": ["A year was counted as 365.25 days."]
            })
        );
        // Numbers without units, "solve" and null.
        let r = call(json!({ "start_amount": 80, "remaining_amount": "solve", "elapsed_time": 6.0, "half_life": 2 })).unwrap();
        assert_eq!((&r["value"], r.get("unit"), r.get("elapsed_seconds")), (&json!(10.0), None, None));
        let r = call(json!({ "start_amount": 1e20, "remaining_amount": null, "elapsed_time": "2 h", "half_life": "2 h" })).unwrap();
        assert_eq!(r["value"], json!(5e19));
        let r = call(json!({ "start_amount": "1 g", "elapsed_time": "1 year", "half_life": "1 s" })).unwrap();
        assert_eq!((&r["result"], r.get("value")), (&json!("less than 1e-300 g"), None));
        for (body, message) in [
            (json!({}), "Not enough values"),
            (json!({ "half_life": [1] }), "must be text or a number"),
            (json!({ "half_life": 1, "nuclide": "C-14" }), "unknown field `nuclide`"),
            (json!({ "start_amount": "1 g", "remaining_amount": "2 g", "half_life": "1 h" }), "larger than the start amount"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
