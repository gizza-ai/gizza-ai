//! gizza-ai/chem-equation-balancer: smallest whole-number coefficients of a
//! chemical equation. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_chem_equation_balancer_core as core;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    equation: String,
    #[serde(default)]
    medium: Option<String>,
}

#[derive(Serialize)]
struct Item {
    formula: String,
    coefficient: u64,
}

#[derive(Serialize)]
struct Resp {
    equation: String,
    equation_unicode: String,
    reactants: Vec<Item>,
    products: Vec<Item>,
    atoms_per_side: Map<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    charge_per_side: Option<i64>,
    already_balanced: bool,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let b = core::balance(&a.equation, a.medium.as_deref().unwrap_or("")).map_err(SkillError::InvalidArgs)?;
    let items = |list: Vec<core::Item>| {
        list.into_iter().map(|i| Item { formula: i.formula, coefficient: i.coefficient }).collect()
    };
    // 4, not 4.0; only formulas such as CaSO4·0.5H2O can give a fraction
    let count = |n: f64| if n.fract() == 0.0 { Value::from(n as u64) } else { Value::from(n) };
    Ok(Resp {
        equation: b.equation,
        equation_unicode: b.pretty,
        reactants: items(b.reactants),
        products: items(b.products),
        atoms_per_side: b.atoms.into_iter().map(|(e, n)| (e.to_string(), count(n))).collect(),
        charge_per_side: b.charge,
        already_balanced: b.already_balanced,
        notes: b.notes,
    })
}

const EQUATION: &str = "One equation with all reactants and products, e.g. \"Fe + O2 -> Fe2O3\". Arrow: ->, =, → or <=>. Capital and small letters matter: Co is cobalt, CO is carbon monoxide. Write groups in brackets, Ca(OH)2, and hydrates with a dot, CuSO4·5H2O or CuSO4.5H2O. Write charges with ^: SO4^2-, Fe^3+, Na^+; the electron is e^-. SO42-, Fe3+ and NO3- are understood too, but where the last digit could be a subscript or a charge, as in O2- or VO2+, it is decided by which reading balances, else rejected. Put spaces around the plus between substances when there are charges. States (s), (l), (g), (aq) are kept. Coefficients already there are only checked, not needed; fractions such as 1/2 are fine, and a missing one counts as 1. Leave out ions that are the same on both sides. For equations with up to 12 substances, the error for a missing O2, H2O, H+, OH- or e- shows the completed equation. Not supported: Ph, Et and other abbreviations, fractional subscripts, isotope numbers (D and T work). At most 2000 characters, 30 substances and 1000000 atoms of an element per formula.";
const MEDIUM: &str = "as-written (default) uses only the substances in the equation. acidic adds H2O and H+ on whichever side needs them, basic adds H2O and OH-; use these for ionic redox equations given without them, such as MnO4^- + Fe^2+ -> Mn^2+ + Fe^3+. Electrons are never added: for a half-reaction write e^- in the equation.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("equation").required().describe(EQUATION))
        .param(Param::enumv("medium", ["as-written", "acidic", "basic"]).default("as-written").describe(MEDIUM))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct ChemEquationBalancer;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/chem-equation-balancer",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Balance a chemical equation, including ions, redox and half-reactions",
    skill(
        description = "Balance a chemical equation: finds the smallest whole-number stoichiometric coefficients by exact linear algebra on atoms and charge. Handles molecular and ionic equations, redox (optionally adding H2O with H+ or OH-), half-reactions with electrons, hydrates and states of matter. Returns equation (plain text, charges as ^2-), equation_unicode, the coefficient of each reactant and product, atoms_per_side and charge_per_side as a check, and already_balanced, which says whether the equation was balanced exactly as entered (a missing coefficient counts as 1), so it can also check an answer. If the equation cannot be balanced, the error says why and, where possible, what to add. If it combines independent reactions, so that no single answer exists (C + O2 -> CO + CO2), the error lists the simplest ones. It checks only atoms and charge, not whether a reaction happens, and does not predict products.",
        parameters = schema_json()
    ),
)]
impl ChemEquationBalancer {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "chem-equation-balancer", run) {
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
                "equation": { "type": "string", "description": EQUATION },
                "medium": { "type": "string", "enum": ["as-written", "acidic", "basic"], "default": "as-written", "description": MEDIUM }
            },
            "required": ["equation"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the description are the ones core enforces.
    #[test]
    fn description_states_the_real_limits() {
        let limits = format!("{} characters, {} substances and {} atoms", core::MAX_CHARS, core::MAX_SUBSTANCES, core::MAX_ATOMS);
        assert!(EQUATION.contains(&limits));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "chem-equation-balancer", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // OpenStax Chemistry 2e, 4.1: 2C2H6 + 7O2 -> 6H2O + 4CO2
        assert_eq!(
            call(json!({ "equation": "C2H6 + O2 -> H2O + CO2" })).unwrap(),
            json!({
                "equation": "2C2H6 + 7O2 -> 6H2O + 4CO2",
                "equation_unicode": "2C₂H₆ + 7O₂ → 6H₂O + 4CO₂",
                "reactants": [{ "formula": "C2H6", "coefficient": 2 }, { "formula": "O2", "coefficient": 7 }],
                "products": [{ "formula": "H2O", "coefficient": 6 }, { "formula": "CO2", "coefficient": 4 }],
                "atoms_per_side": { "C": 4, "H": 12, "O": 14 },
                "already_balanced": false,
                "notes": []
            })
        );
        let r = call(json!({ "equation": "MnO4- + Br- -> MnO2 + BrO3-", "medium": "basic" })).unwrap();
        assert_eq!(r["charge_per_side"], -3);
        assert!(call(json!({ "equation": "H2 + O2 -> H2O", "ph": 3 })).unwrap_err().contains("unknown field `ph`"));
        assert!(call(json!({ "equation": "H2 + O2 -> H2O", "medium": null })).is_ok());
    }
}
