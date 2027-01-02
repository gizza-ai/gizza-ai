//! gizza-ai/empirical-formula: empirical and molecular formula from a composition.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_empirical_formula_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    composition: String,
    #[serde(default, deserialize_with = "text")]
    molar_mass: String,
    #[serde(default)]
    tolerance: Option<f64>,
}

/// Agents often send 180.16 instead of "180.16".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("molar_mass must be text or a number, such as \"180.16\"")),
    }
}

#[derive(Serialize)]
struct Element {
    symbol: &'static str,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    mass_g: Option<f64>,
    mass_percent: f64,
    moles: f64,
    ratio: f64,
    ratio_times_multiplier: f64,
    atoms: u64,
    formula_mass_percent: f64,
}

#[derive(Serialize)]
struct Resp {
    empirical_formula: String,
    empirical_formula_in_order_entered: String,
    empirical_formula_mass_g_per_mol: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    molecular_formula: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    molecular_formula_in_order_entered: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    molecular_formula_mass_g_per_mol: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    molar_mass_divided_by_empirical_mass: Option<f64>,
    certain: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    other_possible_formulas: Vec<String>,
    multiplier: u64,
    elements: Vec<Element>,
    largest_difference_percentage_points: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    percent_sum: Option<f64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn round(x: f64, digits: usize) -> f64 {
    format!("{x:.*e}", digits - 1).parse().unwrap_or(x)
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let o = core::calculate(&a.composition, &a.molar_mass, a.tolerance.unwrap_or(core::DEFAULT_TOLERANCE)).map_err(SkillError::InvalidArgs)?;
    let m = o.molecular;
    Ok(Resp {
        empirical_formula: o.formula,
        empirical_formula_in_order_entered: o.formula_as_entered,
        empirical_formula_mass_g_per_mol: round(o.mass, 7),
        molecular_formula: m.as_ref().map(|m| m.formula.clone()),
        molecular_formula_in_order_entered: m.as_ref().map(|m| m.formula_as_entered.clone()),
        molecular_formula_mass_g_per_mol: m.as_ref().map(|m| round(m.mass, 7)),
        molar_mass_divided_by_empirical_mass: m.as_ref().map(|m| round(m.exact_multiple, 5)),
        certain: o.certain,
        other_possible_formulas: o.alternatives,
        multiplier: o.multiplier,
        elements: o
            .rows
            .into_iter()
            .map(|r| Element {
                symbol: r.symbol,
                name: r.name,
                mass_g: r.mass.map(|m| round(m, 10)),
                mass_percent: round(r.percent, 6),
                moles: round(r.moles, 5),
                ratio: round(r.ratio, 5),
                ratio_times_multiplier: round(r.scaled, 5),
                atoms: r.atoms,
                formula_mass_percent: round(r.formula_percent, 6),
            })
            .collect(),
        largest_difference_percentage_points: round(o.largest_difference, 2),
        percent_sum: o.percent_sum.map(|s| round(s, 8)),
        notes: o.notes,
    })
}

const COMPOSITION: &str = "Every element with its percentage by mass or its mass, such as \"C 40.0%, H 6.71%, O 53.28%\" or \"Fe 34.97 g, O 15.03 g\". The number may also come first (\"40.0% C\"), and English names work. Use % for all elements, or mass units for all: g, mg, µg or ug, ng, kg. Give all known digits, because they decide which formulas are possible; zeros at the end count too: 1.50 g is more exact than 1.5 g, and 4e1 g has only one digit. Percentages must add up to 100: from 0.5 off there is a note, from 1 off it is an error, because an element may be missing. If the remainder is one known element, write for example \"C 24.3%, H 4.1%, Cl rest\"; oxygen is never assumed. Numbers without a unit are read as percent if they add up to 100 (within 1), otherwise they are an error. Symbols need the right capitals: \"Co\" is cobalt; \"CO\" is an error, because it could be cobalt or carbon and oxygen. Use a dot for decimals: \"40,0\" is read as 40.0 with a note, and \"1,500\" is an error, because it could be 1500 or 1.5. An element with 0 is left out, with a note. Errors: formulas such as CO2, H2O or O2 (for combustion analysis, first calculate the masses of C, H and O), amounts in mol, atomic percent, ranges, negative numbers, an element entered twice, elements above uranium, single isotopes such as D, deuterium, T or C-13. Never replace deuterium by hydrogen with the same amount, because the formula would be wrong; the error says how to convert it. At most 20 elements and 2000 characters; masses from 1e-12 g to 1e12 g.";
const MOLAR_MASS: &str = "Molar mass of the compound for the molecular formula: one number in g/mol from 1 to 1000000, such as \"180.16\", or in kg/mol, Da or kDa; \"about 240\" is possible. Send \"\" if it is unknown; then only the empirical formula is calculated. It must be within 5 % of a whole multiple of the empirical formula mass, otherwise there is no molecular formula and a note says why. A large multiple needs an accurate molar mass: for H2O with 18 kg/mol the closest multiple, 999, is returned, but certain is false. The number is taken as exact to half a unit of its last digit, but never better than 0.2 %; zeros at the end count as digits: 1000000 means 998000 to 1002000, but 1e6 means 500000 to 1500000, and 18 kg/mol 17500 to 18500. It also decides between empirical formulas if the composition allows several. No formulas or ranges. If a mass and an amount are given, divide them first: 40.57 g for 0.25 mol is 162.3.";
const TOLERANCE: &str = "Largest error expected in the percentages, in percentage points, from 0.1 to 5. The default of 0.4 suits textbook problems and laboratory analyses. Formulas that differ by more are rejected, unless the numbers have so few digits that rounding explains it (up to 1.5 points). Among the formulas within the tolerance, simple ones are preferred, but a larger one wins if it agrees with clearly more of the digits or with the molar mass; if several are likely, certain is false. A larger tolerance prefers simpler formulas. Use 1 to 3 for school experiments, such as burning magnesium: 2.43 g Mg and 1.50 g O give MgO only with 2.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("composition").required().describe(COMPOSITION))
        .param(Param::string("molar_mass").describe(MOLAR_MASS))
        .param(Param::number("tolerance").default(core::DEFAULT_TOLERANCE).min(core::MIN_TOLERANCE).max(core::MAX_TOLERANCE).describe(TOLERANCE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct EmpiricalFormula;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/empirical-formula",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Find the empirical and molecular formula of a compound from percentages or masses",
    skill(
        description = "Find the empirical formula of a compound from the percentages by mass or the masses of its elements, and the molecular formula if the molar mass is given. Mole ratios such as 1.5, 1.33 or 1.25 are multiplied to whole numbers, not rounded. Returns empirical_formula in Hill order (C, H, then alphabetical, so sodium chloride is ClNa) and also in the order entered (NaCl), molecular_formula, certain, other_possible_formulas, and for each element moles, ratio to the smallest, ratio_times_multiplier, atoms, and the percentage entered (scaled to a sum of 100) next to that of the formula. If certain is false, tell the user: other formulas are possible within the digits entered or the tolerance (other_possible_formulas names up to 5), or the molar mass does not fit or is too rough; notes say which. The molar mass settles most of these cases, so ask for it. Data that fit no formula with up to 250 atoms, or too many formulas, are an error that shows the ratios and, if there are any, the closest formulas. It gives numbers of atoms only: no names, structures, charges, or water of crystallization written separately. If certain is true, measured data can still give a wrong formula in rare cases, most often for hydrocarbons, so give the molar mass if it is known. It uses standard atomic weights: single isotopes, such as deuterium in heavy water, are an error that says how to convert their mass.",
        parameters = schema_json()
    ),
)]
impl EmpiricalFormula {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "empirical-formula", run) {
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
                "composition": { "type": "string", "description": COMPOSITION },
                "molar_mass": { "type": "string", "description": MOLAR_MASS },
                "tolerance": { "type": "number", "default": 0.4, "minimum": 0.1, "maximum": 5, "description": TOLERANCE }
            },
            "required": ["composition"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "empirical-formula", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(COMPOSITION.contains(&format!("At most {} elements and {} characters; masses from {:e} g to {:e} g", core::MAX_ELEMENTS, core::MAX_CHARS, core::MIN_MASS, core::MAX_MASS)));
        assert!(COMPOSITION.contains(&format!("from {} off there is a note, from {} off", core::SUM_OK, core::SUM_NOTED)));
        assert!(MOLAR_MASS.contains(&format!("from {} to {}", core::MIN_MOLAR_MASS, core::MAX_MOLAR_MASS)));
        assert!(MOLAR_MASS.contains(&format!("within {} % of", core::MAX_MASS_ERROR * 100.0)));
        assert!(TOLERANCE.contains(&format!("from {} to {}. The default of {}", core::MIN_TOLERANCE, core::MAX_TOLERANCE, core::DEFAULT_TOLERANCE)));
        assert!(TOLERANCE.contains(&format!("up to {} points", core::MAX_ROUNDING)));
        assert_eq!(core::MAX_RIVALS, 5, "in the description of the tool");
        let water = call(json!({ "composition": "H 11.19%, O 88.81%", "molar_mass": "18 kg/mol" })).unwrap();
        assert_eq!((&water["molecular_formula"], &water["certain"]), (&json!("H1998O999"), &json!(false)));
        for (mass, range) in [("1000000", "33238 to 33371"), ("1e6", "16653 to 49956")] {
            let r = call(json!({ "composition": "C 40.0%, H 6.71%, O 53.28%", "molar_mass": mass })).unwrap();
            assert!(r["notes"][0].as_str().unwrap().contains(range), "{r}");
        }
        let formula = |c: &str| call(json!({ "composition": c })).map(|r| r["empirical_formula"].as_str().unwrap().to_string());
        for (text, expected) in [
            ("C 40.0%, H 6.71%, O 53.28%", "CH2O"), ("Fe 34.97 g, O 15.03 g", "Fe2O3"), ("40.0% C, 6.71% H, 53.28% O", "CH2O"),
            ("carbon 40.0%, hydrogen 6.71%, oxygen 53.28%", "CH2O"), ("C 24.3%, H 4.1%, Cl rest", "CH2Cl"), ("C 40,0%, H 6,71%, O 53,28%", "CH2O"),
        ] {
            assert_eq!(formula(text).unwrap(), expected, "{text}");
        }
        for unit in ["g", "mg", "µg", "ug", "ng", "kg"] {
            assert_eq!(formula(&format!("Fe 34.97 {unit}, O 15.03 {unit}")).unwrap(), "Fe2O3", "{unit}");
        }
        for bad in ["CO2 1 g, H2O 1 g", "O2 1 g", "C 1 mol", "C 50 at%, H 50 at%", "C 1-2 g", "C -1 g", "C 1 g, C 1 g", "Pu 1 g", "CO 1 g", "Fe 1,500 mg", "C 40.0%, H 6.71%", "Fe 34.97, O 15.03", "D 20.11%, O 79.89%", "deuterium 1 g", "T 1 g", "C-13 1 g"] {
            assert!(formula(bad).is_err(), "{bad}");
        }
        for (mass, molecular) in [(json!("180.16"), Some("C6H12O6")), (json!(180.16), Some("C6H12O6")), (json!("0.18016 kg/mol"), Some("C6H12O6")), (json!("180.16 Da"), Some("C6H12O6")), (json!("0.18016 kDa"), Some("C6H12O6")), (json!("about 180"), Some("C6H12O6")), (json!(""), None), (json!(null), None)] {
            let r = call(json!({ "composition": "C 40.0%, H 6.71%, O 53.28%", "molar_mass": mass })).unwrap();
            assert_eq!(r.get("molecular_formula").and_then(Value::as_str), molecular, "{mass}");
        }
        let burnt = |t: f64| call(json!({ "composition": "Mg 2.43 g, O 1.50 g", "tolerance": t }));
        assert!(burnt(0.4).is_err() && burnt(1.0).is_err());
        assert_eq!(burnt(2.0).unwrap()["empirical_formula"], "MgO");
        for t in [0.09, 5.1, -1.0] {
            assert!(burnt(t).unwrap_err().contains("tolerance must be from 0.1 to 5"));
        }
        assert_eq!(call(json!({ "composition": "Na 39.34%, Cl 60.66%" })).unwrap()["empirical_formula_in_order_entered"], "NaCl");
    }

    #[test]
    fn response() {
        // OpenStax Chemistry 2e, example 3.11: Fe2O3.
        assert_eq!(
            call(json!({ "composition": "Fe 34.97 g, O 15.03 g" })).unwrap(),
            json!({
                "empirical_formula": "Fe2O3", "empirical_formula_in_order_entered": "Fe2O3", "empirical_formula_mass_g_per_mol": 159.687,
                "certain": true, "multiplier": 2,
                "elements": [
                    { "symbol": "Fe", "name": "iron", "mass_g": 34.97, "mass_percent": 69.94, "moles": 0.6262, "ratio": 1.0, "ratio_times_multiplier": 2.0, "atoms": 2, "formula_mass_percent": 69.9431 },
                    { "symbol": "O", "name": "oxygen", "mass_g": 15.03, "mass_percent": 30.06, "moles": 0.93943, "ratio": 1.5002, "ratio_times_multiplier": 3.0004, "atoms": 3, "formula_mass_percent": 30.0569 }
                ],
                "largest_difference_percentage_points": 0.0031
            })
        );
        for (body, message) in [
            (json!({}), "Enter each element"),
            (json!({ "composition": "C 1 g", "molar_mass": [1] }), "must be text or a number"),
            (json!({ "composition": "C 1 g", "unit": "g" }), "unknown field `unit`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
