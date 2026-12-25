//! gizza-ai/dilution-calc: C1 × V1 = C2 × V2 for any missing concentration or volume.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_dilution_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    stock_concentration: String,
    #[serde(default, deserialize_with = "text")]
    stock_volume: String,
    #[serde(default, deserialize_with = "text")]
    final_concentration: String,
    #[serde(default, deserialize_with = "text")]
    final_volume: String,
}

/// Agents often send 5 instead of "5".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text or a number, such as \"500 mL\" or 0.5")),
    }
}

#[derive(Serialize)]
struct Resp {
    solved_for: &'static str,
    result: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    stock_volume: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    solvent_to_add: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    final_volume: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stock_concentration: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    final_concentration: Option<String>,
    dilution_factor: f64,
    parts: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    stock_volume_l: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    solvent_to_add_l: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    final_volume_l: Option<f64>,
    calculation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    preparation: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let input = core::Input {
        stock_concentration: &a.stock_concentration,
        stock_volume: &a.stock_volume,
        final_concentration: &a.final_concentration,
        final_volume: &a.final_volume,
    };
    let d = core::calculate(&input).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        solved_for: d.solved_for,
        result: d.result,
        stock_volume: d.stock_volume,
        solvent_to_add: d.solvent_to_add,
        final_volume: d.final_volume,
        stock_concentration: d.stock_concentration,
        final_concentration: d.final_concentration,
        dilution_factor: d.dilution_factor,
        parts: d.parts,
        stock_volume_l: d.liters.map(|l| l[0]),
        solvent_to_add_l: d.liters.map(|l| l[1]),
        final_volume_l: d.liters.map(|l| l[2]),
        calculation: d.calculation,
        preparation: d.preparation,
        notes: d.notes,
    })
}

const STOCK_CONCENTRATION: &str = "Concentration of the stock solution (C1) with its unit, such as \"5 M\", \"10 mg/mL\", \"5.25%\" or \"50x\", or \"solve\" to calculate it. Units: M, mM, µM or uM, nM, pM, mol/L, mmol/L; N (normality); g/L, mg/mL, µg/mL or ug/mL, ng/µL; %, % (w/v), % (v/v); ppm, ppb; x (times working strength); U/mL; cells/mL, CFU/mL. It can have another unit than the final concentration if both measure the same: mM and M, or %, g/L and ppm (1% is 10 g/L, 1 ppm is 1 mg/L, with a note). M with mg/mL or % needs the molar mass and is an error; so are % by mass (w/w), molality (m), ppt and IU, and % or ppm above the whole. Upper and lower case matter: \"MM\" is an error. Without a unit on both concentrations they are read as the same unit, with a note; without a unit on one of them it is an error. Send \"\" if it is not known and final_concentration is a dilution such as 1:10. In all fields: the value must be above 0; use a dot for decimals; \"1,500\" is an error because it could be 1500 or 1.5; \"12,5\" is read as 12.5, with a note; 1.5e-3 and 5 x 10^-3 work; no ranges, spaces inside a number or names of substances (\"5 M HCl\" is an error); at most 100 characters; numbers from 1e-15 to 1e15.";
const STOCK_VOLUME: &str = "Volume of stock solution to take (V1) with its unit, such as \"10 mL\" or \"50 uL\", or \"solve\" to calculate it. Units: L, mL, µL or uL, nL, dL, cL, m3, dm3, cm3. \"ML\" is an error, and so are gallons, ounces, cups and spoons, which differ between countries. Without a unit the calculated volumes are in the same unit as the entered one, with a note; if both volumes are given, both or none must have a unit.";
const FINAL_CONCENTRATION: &str = "Concentration after the dilution (C2) with its unit, such as \"0.1 M\", or \"solve\" to calculate it. Units as for stock_concentration. It cannot be higher than the stock. Or a dilution without a unit: \"1:10\", \"1/10\" and \"1 in 10\" are read as 1 part of stock in 10 parts in total, with a note; for 1 part of stock plus 10 parts of solvent, as on many product labels, write \"1+10\"; \"10-fold\" also works, but \"10x\" is a concentration. \"1:1\" is an error: write \"1+1\" for equal parts.";
const FINAL_VOLUME: &str = "Total volume after the dilution (V2), stock plus solvent and not the solvent alone, with its unit, such as \"500 mL\", or \"solve\" to calculate it. Units as for stock_volume. It cannot be smaller than the stock volume. \"+90 mL\" is an error, because it could be the added solvent.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("stock_concentration").required().describe(STOCK_CONCENTRATION))
        .param(Param::string("stock_volume").required().describe(STOCK_VOLUME))
        .param(Param::string("final_concentration").required().describe(FINAL_CONCENTRATION))
        .param(Param::string("final_volume").required().describe(FINAL_VOLUME))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct DilutionCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/dilution-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate a dilution (C1V1 = C2V2): stock volume, solvent to add, final volume or a concentration",
    skill(
        description = "Dilute a stock solution: solves C1 × V1 = C2 × V2 for the stock volume, the final volume, the stock concentration or the final concentration. Give three values and write \"solve\" for the fourth. Or give a dilution such as \"1:10\" as final_concentration with one volume. Returns solved_for, result (the answer with its unit), stock_volume, solvent_to_add and final_volume separately (also as numbers in L), both concentrations, dilution_factor, parts (such as 1 part of stock + 9 parts of solvent), calculation, preparation and notes, with 6 significant digits. With only two concentrations or only two volumes the result is the dilution factor. Read the notes if there are any: they say how an unclear value such as 1:10 was read. Volumes are assumed to add up, so fill up to the final volume. It does one dilution, not a series. It does not convert between molar and mass concentrations, does not dissolve solids, and is not for doses of medicines.",
        parameters = schema_json()
    ),
)]
impl DilutionCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "dilution-calc", run) {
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
                "stock_concentration": { "type": "string", "description": STOCK_CONCENTRATION },
                "stock_volume": { "type": "string", "description": STOCK_VOLUME },
                "final_concentration": { "type": "string", "description": FINAL_CONCENTRATION },
                "final_volume": { "type": "string", "description": FINAL_VOLUME }
            },
            "required": ["stock_concentration", "stock_volume", "final_concentration", "final_volume"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "dilution-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits, units and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(STOCK_CONCENTRATION.contains(&format!("at most {} characters; numbers from {:e} to {:e}", core::MAX_CHARS, core::MIN_VALUE, core::MAX_VALUE)));
        for unit in ["M", "mM", "µM", "uM", "nM", "pM", "mol/L", "mmol/L", "N", "g/L", "mg/mL", "µg/mL", "ug/mL", "ng/µL", "%", "% (w/v)", "% (v/v)", "ppm", "ppb", "x", "U/mL", "cells/mL", "CFU/mL", ""] {
            let r = call(json!({ "stock_concentration": format!("1.5e-3 {unit}"), "stock_volume": "solve", "final_concentration": format!("5 x 10^-4 {unit}"), "final_volume": "3 mL" }));
            assert_eq!(r.unwrap_or_else(|e| panic!("{unit}: {e}"))["stock_volume_l"], json!(0.001), "{unit}");
        }
        for (unit, liters) in [("L", 1.0), ("mL", 1e-3), ("µL", 1e-6), ("uL", 1e-6), ("nL", 1e-9), ("dL", 0.1), ("cL", 0.01), ("m3", 1e3), ("dm3", 1.0), ("cm3", 1e-3)] {
            let r = call(json!({ "stock_concentration": "", "stock_volume": format!("1 {unit}"), "final_concentration": "10-fold", "final_volume": "solve" })).unwrap();
            assert_eq!(r["stock_volume_l"], json!(liters), "{unit}");
        }
        for (field, bad) in [
            ("stock_concentration", "5 MM"), ("stock_concentration", "5% w/w"), ("stock_concentration", "5 m"), ("stock_concentration", "5 ppt"), ("stock_concentration", "5 IU/mL"),
            ("stock_concentration", "5 mg/mL"), ("stock_concentration", "5%"), ("stock_concentration", "101%"), ("stock_concentration", "5"), ("stock_concentration", "1,500 mM"),
            ("stock_concentration", "0"), ("stock_concentration", "5 M HCl"), ("final_concentration", "10x"), ("stock_concentration", "1-2 M"), ("stock_concentration", "1 500 mM"), ("stock_concentration", "1e16 M"),
            ("final_concentration", "1:1"), ("final_concentration", "6 M"),
            ("final_volume", "1 ML"), ("final_volume", "1 gallon"), ("final_volume", "1 oz"), ("final_volume", "1 cup"), ("final_volume", "1 tsp"), ("final_volume", "+90 mL"),
        ] {
            let mut body = json!({ "stock_concentration": "5 M", "stock_volume": "solve", "final_concentration": "1 M", "final_volume": "1 L" });
            body[field] = json!(bad);
            assert!(call(body).is_err(), "{bad}");
        }
    }

    #[test]
    fn response_and_other_json_types() {
        // York Region bleach table: 1:10 is 50 mL of bleach + 450 mL of water.
        assert_eq!(
            call(json!({ "stock_concentration": "5.25%", "stock_volume": "solve", "final_concentration": "1:10", "final_volume": "500 mL" })).unwrap(),
            json!({
                "solved_for": "stock_volume", "result": "50 mL",
                "stock_volume": "50 mL", "solvent_to_add": "450 mL", "final_volume": "500 mL",
                "stock_concentration": "5.25%", "final_concentration": "0.525%",
                "dilution_factor": 10.0, "parts": "1 part of stock + 9 parts of solvent",
                "stock_volume_l": 0.05, "solvent_to_add_l": 0.45, "final_volume_l": 0.5,
                "calculation": "stock volume = final volume ÷ dilution factor = 500 mL ÷ 10 = 50 mL",
                "preparation": "Take 50 mL of the stock and fill up to a final volume of 500 mL with solvent. That is about 450 mL of solvent.",
                "notes": ["1:10 was read as 1 part of stock in 10 parts in total (1 + 9), as usual in laboratories. Product labels often mean 1 part of stock plus 10 parts of solvent: for that write 1+10."]
            })
        );
        // Numbers without units, omitted and null.
        let r = call(json!({ "stock_concentration": 5, "final_concentration": 0.1, "final_volume": 100, "stock_volume": null })).unwrap();
        assert_eq!((&r["result"], &r["solvent_to_add"], r.get("stock_volume_l")), (&json!("2"), &json!("98"), None));
        for (body, message) in [
            (json!({}), "Not enough values"),
            (json!({ "stock_volume": [1] }), "must be text or a number"),
            (json!({ "stock_volume": 1, "molar_mass": 1 }), "unknown field `molar_mass`"),
            (json!({ "stock_concentration": "1 M", "final_concentration": "2 M", "final_volume": "1 L" }), "higher than the stock"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
