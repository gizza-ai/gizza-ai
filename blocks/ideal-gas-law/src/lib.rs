//! gizza-ai/ideal-gas-law: pressure, volume, amount or temperature of an ideal gas.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_ideal_gas_law_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    pressure: String,
    #[serde(default, deserialize_with = "text")]
    volume: String,
    #[serde(default, deserialize_with = "text")]
    amount: String,
    #[serde(default, deserialize_with = "text")]
    temperature: String,
    #[serde(default, deserialize_with = "text")]
    molar_mass: String,
}

/// Agents often send 44.01 instead of "44.01".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text with a unit, such as \"22.4 L\"")),
    }
}

#[derive(Serialize)]
struct Resp {
    solved_for: &'static str,
    result: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    result_in_other_units: Vec<String>,
    pressure_kpa: f64,
    volume_l: f64,
    amount_mol: f64,
    temperature_k: f64,
    molecules: String,
    molar_volume_l_per_mol: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    mass_g: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    molar_mass_g_per_mol: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    formula: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    density_g_per_l: Option<f64>,
    calculation: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::calculate(&core::Input { pressure: &a.pressure, volume: &a.volume, amount: &a.amount, temperature: &a.temperature, molar_mass: &a.molar_mass }).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        solved_for: s.solved_for,
        result: s.result,
        result_in_other_units: s.other_units,
        pressure_kpa: s.kilopascals,
        volume_l: s.liters,
        amount_mol: s.moles,
        temperature_k: s.kelvin,
        molecules: s.molecules,
        molar_volume_l_per_mol: s.molar_volume,
        mass_g: s.grams,
        molar_mass_g_per_mol: s.molar_mass,
        formula: s.formula,
        density_g_per_l: s.density,
        calculation: s.calculation,
        notes: s.notes,
    })
}

const PRESSURE: &str = "Absolute pressure with its unit, such as \"1 atm\", \"101.325 kPa\" or \"14.7 psia\", or \"solve\" to calculate it. Units: Pa, hPa, kPa, MPa, GPa, bar, mbar, atm, mmHg, Torr, inHg, psi, cmH2O, inH2O, kgf/cm2, lbf/ft2 and similar. A number without a unit is an error. For a gauge reading, as on a tire or tank, add g: \"32 psig\", \"2 barg\"; 1 atm is then added, with a note. Plain psi is read as absolute, with a note. \"mpa\" is an error because it could be MPa or mPa, and so is \"at\". STP has two definitions: enter \"1 bar\" or \"1 atm\", with temperature \"0 °C\". In all fields: use a dot for decimals; \"1,500\" is an error because it could be 1500 or 1.5; \"12,5\" is read as 12.5, with a note; 1.5e-3 and 5 x 10^-3 work; no fractions, ranges or spaces inside a number; at most 100 characters; values from 1e-24 to 1e15 in kPa, L, mol, K, g or g/mol.";
const VOLUME: &str = "Volume of the gas with its unit, such as \"22.4 L\" or \"500 mL\", or \"solve\" to calculate it. Units: L, mL, µL or uL, nL, dL, cL, hL, kL, m3, dm3, cm3, mm3, ft3, in3, yd3, US gal, UK gal. A number without a unit is an error, and so are \"gal\" alone (US or UK), \"ML\" and standard volumes such as scf or Nm3, which are amounts of gas.";
const AMOUNT: &str = "Amount of gas, such as \"2 mol\", or \"solve\" to calculate it. Units: mol, mmol, µmol or umol, nmol, pmol, kmol, lbmol, molecules. Or its mass, such as \"5 g\", in g, mg, µg, ng, kg, t or lb; then molar_mass is needed too, or is calculated if all other values are given. A number without a unit is read as mol, with a note, but is an error if molar_mass is given, because it could be grams. \"Mg\" is an error. Do not write the gas here: not \"2 mol O2\".";
const TEMPERATURE: &str = "Temperature with its unit, such as \"25 °C\", \"298.15 K\" or \"77 °F\", or \"solve\" to calculate it. Units: K, °C or C, °F or F, °R or R (Rankine), mK. It must be above absolute zero (-273.15 °C). A number without a unit is an error, also for kelvin.";
const MOLAR_MASS: &str = "Optional. Molar mass of the gas: a number in g/mol, such as \"44.01\", a number with kg/mol, kg/kmol, lb/lbmol or Da, a formula, such as \"CO2\", or \"air\" or a common name such as \"oxygen\", \"helium\", \"methane\" or \"propane\". Needed if the amount is a mass. With it, the result also has the mass and the density. Leave it out, or write \"solve\", to calculate it from a mass and the three other values. Single atoms such as \"O\" or \"N\" are errors: write \"O2\" or \"N2\". Formulas need the right capitals.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("pressure").required().describe(PRESSURE))
        .param(Param::string("volume").required().describe(VOLUME))
        .param(Param::string("amount").required().describe(AMOUNT))
        .param(Param::string("temperature").required().describe(TEMPERATURE))
        .param(Param::string("molar_mass").describe(MOLAR_MASS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct IdealGasLaw;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/ideal-gas-law",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Solve the ideal gas law PV = nRT for pressure, volume, amount or temperature, in any unit",
    skill(
        description = "Solve the ideal gas law, PV = nRT, for the pressure, volume, amount or temperature of a gas. Write \"solve\" for exactly one of these four and give the others with their units. With the amount as a mass and all four given, it calculates the molar mass instead. For the density of a gas, enter volume \"1 L\", amount \"solve\" and the molar_mass. Returns solved_for, result (the answer with its unit), result_in_other_units (such as atm, bar, mmHg, psi and Pa for a pressure), all values as numbers in kPa (absolute), L, mol, K, g, g/mol and g/L with 6 significant digits, the number of molecules, calculation and notes. Read the notes if there are any: they say how an unclear input was read, or that the gas is so dense that the law is inaccurate (below 5 L per mole). It uses R = 8.314462618 J/(mol·K), and does not correct for real gases, check if a substance is a gas at these conditions, or compare two states of a gas in one call.",
        parameters = schema_json()
    ),
)]
impl IdealGasLaw {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "ideal-gas-law", run) {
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
                "pressure": { "type": "string", "description": PRESSURE },
                "volume": { "type": "string", "description": VOLUME },
                "amount": { "type": "string", "description": AMOUNT },
                "temperature": { "type": "string", "description": TEMPERATURE },
                "molar_mass": { "type": "string", "description": MOLAR_MASS }
            },
            "required": ["pressure", "volume", "amount", "temperature"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "ideal-gas-law", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// A call for the amount or volume, with one field replaced.
    fn with(field: &str, text: &str) -> Result<Value, String> {
        let mut body = json!({ "pressure": "1 kPa", "volume": "1 L", "amount": "solve", "temperature": "300 K", "molar_mass": "O2" });
        if field == "amount" {
            body["volume"] = json!("solve");
        }
        body[field] = json!(text);
        call(body)
    }

    /// The limits, units and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(PRESSURE.contains(&format!("at most {} characters; values from {:e} to {:e}", core::MAX_CHARS, core::MIN_VALUE, core::MAX_VALUE)));
        for unit in ["Pa", "hPa", "kPa", "MPa", "GPa", "bar", "mbar", "atm", "mmHg", "Torr", "inHg", "psi", "cmH2O", "inH2O", "kgf/cm2", "lbf/ft2", "psig", "barg", "psia"] {
            let r = with("pressure", &format!("2 {unit}")).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(r["notes"].to_string().contains("read as"), ["psi", "psig", "barg"].contains(&unit), "{unit}");
        }
        for unit in ["L", "mL", "µL", "uL", "nL", "dL", "cL", "hL", "kL", "m3", "dm3", "cm3", "mm3", "ft3", "in3", "yd3", "US gal", "UK gal"] {
            with("volume", &format!("2 {unit}")).unwrap_or_else(|e| panic!("{e}"));
        }
        for unit in ["mol", "mmol", "µmol", "umol", "nmol", "pmol", "kmol", "lbmol", "molecules", "g", "mg", "µg", "ng", "kg", "t", "lb"] {
            let number = if unit == "molecules" { "2e12" } else { "2" };
            with("amount", &format!("{number} {unit}")).unwrap_or_else(|e| panic!("{e}"));
        }
        for unit in ["K", "°C", "C", "°F", "F", "°R", "R", "mK"] {
            with("temperature", &format!("2 {unit}")).unwrap_or_else(|e| panic!("{e}"));
        }
        for text in ["44.01", "0.044 kg/mol", "44 kg/kmol", "44 lb/lbmol", "44 Da", "CO2", "air", "oxygen", "helium", "methane", "propane"] {
            with("molar_mass", text).unwrap_or_else(|e| panic!("{e}"));
        }
        for (field, bad) in [
            ("pressure", "1"), ("pressure", "5 mpa"), ("pressure", "1 at"), ("pressure", "STP"), ("pressure", "1,500 Pa"), ("pressure", "1/2 atm"), ("pressure", "1-2 atm"), ("pressure", "1 500 Pa"), ("pressure", "1e16 kPa"),
            ("volume", "1"), ("volume", "1 gal"), ("volume", "1 ML"), ("volume", "1 scf"), ("volume", "1 Nm3"), ("amount", "1"), ("amount", "1 Mg"), ("amount", "2 mol O2"),
            ("temperature", "300"), ("temperature", "-273.15 °C"), ("molar_mass", "O"), ("molar_mass", "N"), ("molar_mass", "co2"),
        ] {
            let error = with(field, bad).expect_err(bad);
            assert!(error.contains(field), "{bad}: {error}");
        }
    }

    #[test]
    fn response_and_other_json_types() {
        // CODATA 2022: 22.413 969 54 L/mol at 273.15 K and 101.325 kPa.
        assert_eq!(
            call(json!({ "pressure": "1 atm", "volume": "solve", "amount": 1, "temperature": "0 °C" })).unwrap(),
            json!({
                "solved_for": "volume", "result": "22.414 L", "result_in_other_units": ["22414 mL", "0.022414 m³", "0.791542 ft³"],
                "pressure_kpa": 101.325, "volume_l": 22.414, "amount_mol": 1.0, "temperature_k": 273.15, "molecules": "6.02214e23", "molar_volume_l_per_mol": 22.414,
                "calculation": "V = n × R × T ÷ P = 1 mol × 8.314462618 × 273.15 K ÷ 101.325 kPa = 22.414 L, with R = 8.314462618 L·kPa/(mol·K)",
                "notes": ["amount: 1 has no unit and was read as 1 mol. For a mass write 1 g, and enter the molar mass."]
            })
        );
        // OpenStax Chemistry 2e, example 9.12: 42.0 g/mol. Omitted and null are the same as "solve".
        let r = call(json!({ "pressure": "0.984 atm", "volume": "1.00 L", "amount": "1.56 g", "temperature": "50 °C", "molar_mass": null })).unwrap();
        assert_eq!((&r["solved_for"], format!("{:.1}", r["molar_mass_g_per_mol"].as_f64().unwrap())), (&json!("molar_mass"), "42.0".to_string()));
        for (body, message) in [
            (json!({}), "pressure, volume, amount and temperature are empty"),
            (json!({ "pressure": 1, "volume": "1 L", "temperature": "300 K" }), "pressure: 1 has no unit"),
            (json!({ "pressure": "1 atm", "volume": "1 L", "temperature": 298.15 }), "298.15 K"),
            (json!({ "pressure": [1] }), "must be text"),
            (json!({ "pressure": "1 atm", "gas": "O2" }), "unknown field `gas`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
