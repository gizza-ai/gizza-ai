//! gizza-ai/molarity-calc: molarity, mass, volume or molar mass of a solution.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_molarity_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    molarity: String,
    #[serde(default, deserialize_with = "text")]
    mass: String,
    #[serde(default, deserialize_with = "text")]
    volume: String,
    #[serde(default, deserialize_with = "text")]
    molar_mass: String,
}

/// Agents often send 58.44 instead of "58.44".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text or a number, such as \"500 mL\" or 58.44")),
    }
}

#[derive(Serialize)]
struct Resp {
    solved_for: &'static str,
    result: String,
    molarity_mol_per_l: f64,
    amount_mol: f64,
    volume_l: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    mass_g: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    molar_mass_g_per_mol: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    formula: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mass_concentration_g_per_l: Option<f64>,
    calculation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    preparation: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::calculate(&core::Input { molarity: &a.molarity, mass: &a.mass, volume: &a.volume, molar_mass: &a.molar_mass }).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        solved_for: s.solved_for,
        result: s.result,
        molarity_mol_per_l: s.molarity,
        amount_mol: s.moles,
        volume_l: s.liters,
        mass_g: s.grams,
        molar_mass_g_per_mol: s.molar_mass,
        formula: s.formula,
        mass_concentration_g_per_l: s.mass_concentration,
        calculation: s.calculation,
        preparation: s.preparation,
        notes: s.notes,
    })
}

const MOLARITY: &str = "Molarity with its unit, such as \"0.5 M\", \"10 mM\" or \"250 uM\", or \"solve\" to calculate it. Units: M, mM, µM or uM, nM, pM, fM, mol/L, mmol/L, µmol/L, mol/m3 and similar. Upper and lower case matter: \"MM\" is an error, and so is \"m\", which is molality. Without a unit it is M, with a note; from 20 up a number without a unit is an error, because it could be mM. Normality (N), percent and mol/kg are errors. For a mass concentration such as 5 mg/mL, enter mass \"5 mg\", volume \"1 mL\" and molarity \"solve\". In all fields: the value must be above 0; use a dot for decimals; \"1,500\" is an error because it could be 1500 or 1.5; \"12,5\" is read as 12.5, with a note; 1.5e-3 and 5 x 10^-3 work; no fractions, ranges or spaces inside a number; at most 100 characters; values from 1e-30 to 1e15 in M, g, mol, L or g/mol.";
const MASS: &str = "Mass of the dissolved substance with its unit, such as \"14.6 g\" or \"250 mg\", or \"solve\" to calculate it. Units: g, mg, µg or ug, ng, pg, kg. Or the amount in mol, mmol, µmol, nmol or pmol, such as \"0.25 mol\"; then the molar mass is not needed. Without a unit it is g, with a note. \"Mg\" and \"gr\" are errors. The purity of the substance is not considered: divide a calculated mass by the purity, such as 0.98.";
const VOLUME: &str = "Final volume of the solution, not of the solvent added, with its unit, such as \"500 mL\", or \"solve\" to calculate it. Units: L, mL, µL or uL, nL, dL, cL, m3, dm3, cm3. Without a unit it is L, with a note; from 10 up a number without a unit is an error, because it could be mL. \"ML\" is an error, and so are gallons and other units that differ between the US and the UK.";
const MOLAR_MASS: &str = "Molar mass (molecular weight) of the substance: a number in g/mol, such as \"58.44\", a number with kg/mol, Da or kDa, such as \"66.5 kDa\", or a chemical formula, such as \"NaCl\", \"Ca(OH)2\" or \"CuSO4.5H2O\" with its water of crystallization. Use the form that is weighed: a hydrate is heavier than the anhydrous salt. Write \"solve\" to calculate it from the three other values, with the mass in g. Send \"\" if the mass is given in mol, or if only the amount in mol is wanted. Formulas need the right capitals: CO is carbon monoxide, Co is cobalt; \"CUSO4\" is an error, and so is \"H20\" with a zero. Names and abbreviations such as Tris, charges, fractions such as 0.5H2O and elements above uranium are errors; enter the number for those.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("molarity").required().describe(MOLARITY))
        .param(Param::string("mass").required().describe(MASS))
        .param(Param::string("volume").required().describe(VOLUME))
        .param(Param::string("molar_mass").required().describe(MOLAR_MASS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct MolarityCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/molarity-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the molarity, mass, volume or molar mass of a solution from the other values",
    skill(
        description = "Calculate the molarity of a solution, the mass to weigh, the volume, or the molar mass from the other values (mass = molarity × volume × molar mass). Write \"solve\" for exactly one of the parameters. The molar mass can be a number or a chemical formula. Returns solved_for, result (the answer with its unit), all values as numbers in mol/L, mol, L, g, g/mol and g/L with 6 significant digits, formula (how the formula was read, as numbers of atoms), calculation, preparation and notes. Check formula against the substance that was meant, and read the notes if there are any: they say how numbers without a unit were read, or that a value looks impossible. It does not check solubility, purity or density, does not calculate dilutions of a stock solution, and does not know substances by name.",
        parameters = schema_json()
    ),
)]
impl MolarityCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "molarity-calc", run) {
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
                "molarity": { "type": "string", "description": MOLARITY },
                "mass": { "type": "string", "description": MASS },
                "volume": { "type": "string", "description": VOLUME },
                "molar_mass": { "type": "string", "description": MOLAR_MASS }
            },
            "required": ["molarity", "mass", "volume", "molar_mass"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "molarity-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(MOLARITY.contains(&format!("at most {} characters; values from {:e} to {:e}", core::MAX_CHARS, core::MIN_VALUE, core::MAX_VALUE)));
        assert!(MOLARITY.contains(&format!("from {} up", core::ASK_MOLARITY)));
        assert!(VOLUME.contains(&format!("from {} up", core::ASK_VOLUME)));
        let c = |v: Value| call(json!({ "molarity": v, "mass": "solve", "volume": "1 L", "molar_mass": 100 })).map(|r| r["molarity_mol_per_l"].as_f64().unwrap());
        for (text, value) in [
            ("0.5 M", 0.5), ("10 mM", 0.01), ("250 uM", 2.5e-4), ("1 µM", 1e-6), ("1 nM", 1e-9), ("1 pM", 1e-12), ("1 fM", 1e-15), ("1 mol/L", 1.0),
            ("1 mmol/L", 1e-3), ("1 µmol/L", 1e-6), ("1 mol/m3", 1e-3), ("12,5 mM", 0.0125), ("1.5e-3 M", 1.5e-3), ("5 x 10^-3 M", 5e-3), ("19.9", 19.9),
        ] {
            assert_eq!(c(json!(text)).unwrap(), value, "{text}");
        }
        for bad in ["5 MM", "5 m", "20", "5 N", "5 %", "5 mol/kg", "5 mg/mL", "1,500 mM", "0", "-1 M", "1/2 M", "1-2 M", "1 500 mM", "1e-31 M", "1e16 M"] {
            assert!(c(json!(bad)).is_err(), "{bad}");
        }
        for (unit, grams) in [("g", 1.0), ("mg", 1e-3), ("µg", 1e-6), ("ug", 1e-6), ("ng", 1e-9), ("pg", 1e-12), ("kg", 1e3), ("mol", 100.0), ("mmol", 0.1), ("µmol", 1e-4), ("nmol", 1e-7), ("pmol", 1e-10), ("", 1.0)] {
            let r = call(json!({ "molarity": "solve", "mass": format!("1 {unit}"), "volume": "1 L", "molar_mass": 100 })).unwrap();
            assert_eq!(r["mass_g"], json!(grams), "{unit}");
        }
        for (unit, liters) in [("L", 1.0), ("mL", 1e-3), ("µL", 1e-6), ("uL", 1e-6), ("nL", 1e-9), ("dL", 0.1), ("cL", 0.01), ("m3", 1e3), ("dm3", 1.0), ("cm3", 1e-3), ("", 1.0)] {
            let r = call(json!({ "molarity": "1 M", "mass": "solve", "volume": format!("1 {unit}"), "molar_mass": "" })).unwrap();
            assert_eq!(r["volume_l"], json!(liters), "{unit}");
        }
        for (mm, value) in [("58.44", 58.44), ("66.5 kDa", 66500.0), ("18 Da", 18.0), ("0.05844 kg/mol", 58.44), ("Ca(OH)2", 74.092), ("CuSO4.5H2O", 249.677)] {
            let r = call(json!({ "molarity": "1 mM", "mass": "solve", "volume": "1 L", "molar_mass": mm })).unwrap();
            assert_eq!(r["molar_mass_g_per_mol"], json!(value), "{mm}");
        }
        for (field, bad) in [("mass", "1 Mg"), ("mass", "1 gr"), ("volume", "10"), ("volume", "1 ML"), ("volume", "1 gallon"), ("molar_mass", "CUSO4"), ("molar_mass", "H20"), ("molar_mass", "Tris"), ("molar_mass", "CaSO4.0.5H2O"), ("molar_mass", "Pu"), ("molar_mass", "Na+")] {
            let mut body = json!({ "molarity": "solve", "mass": "1 g", "volume": "1 L", "molar_mass": "NaCl" });
            body[field] = json!(bad);
            assert!(call(body).unwrap_err().contains(field), "{bad}");
        }
    }

    #[test]
    fn response_and_other_json_types() {
        // OpenStax Chemistry 2e, example 3.17: 77.4 g.
        assert_eq!(
            call(json!({ "molarity": 5.3, "mass": "solve", "volume": "0.250 L", "molar_mass": 58.44 })).unwrap(),
            json!({
                "solved_for": "mass", "result": "77.433 g",
                "molarity_mol_per_l": 5.3, "amount_mol": 1.325, "volume_l": 0.25, "mass_g": 77.433, "molar_mass_g_per_mol": 58.44,
                "mass_concentration_g_per_l": 309.732,
                "calculation": "mass = molarity × volume × molar mass = 5.3 mol/L × 0.25 L × 58.44 g/mol = 77.433 g",
                "preparation": "Dissolve 77.433 g in less solvent than you need, then fill up to 250 mL of solution.",
                "notes": ["molarity: 5.3 has no unit and was read as 5.3 M (mol/L). For millimolar write 5.3 mM."]
            })
        );
        // Omitted and null are the same as "solve".
        let r = call(json!({ "mass": "0.133 mol", "volume": "355 mL", "molar_mass": null })).unwrap();
        assert_eq!((&r["solved_for"], &r["molarity_mol_per_l"], r.get("mass_g")), (&json!("molarity"), &json!(0.374648), None));
        // serde_json writes small numbers as 1e-6.
        assert_eq!(call(json!({ "molarity": 0.000001, "volume": 1, "molar_mass": 100 })).unwrap()["mass_g"], json!(0.0001));
        for (body, message) in [
            (json!({}), "molarity, mass and volume are empty"),
            (json!({ "molarity": "1 M", "volume": 250, "molar_mass": 58.44 }), "milliliters or liters"),
            (json!({ "molarity": [1], "volume": 1 }), "must be text or a number"),
            (json!({ "molarity": 1, "volume": 1, "purity": 1 }), "unknown field `purity`"),
            (json!({ "mass": 5, "volume": 1 }), "molar mass is missing"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
