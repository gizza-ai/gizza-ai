//! gizza-ai/stoichiometry-calculator: limiting reagent, amounts used and formed,
//! theoretical and percent yield. Thin wrapper: the chat schema is single-sourced
//! from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_stoichiometry_calculator_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    equation: String,
    amounts: String,
    #[serde(default)]
    actual_yield: Option<String>,
    #[serde(default)]
    gas_temperature: Option<String>,
    #[serde(default)]
    gas_pressure: Option<String>,
}

/// The same rounding as in the text of the page.
#[derive(Serialize)]
struct Quantity {
    mol: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    g: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    gas_l: Option<f64>,
}

impl From<core::Quantity> for Quantity {
    fn from(q: core::Quantity) -> Self {
        Quantity { mol: core::round(q.mol), g: q.grams.map(core::round), gas_l: q.liters.map(core::round) }
    }
}

#[derive(Serialize)]
struct Substance {
    formula: String,
    coefficient: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    molar_mass_g_per_mol: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    entered: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    start: Option<Quantity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mol_per_coefficient: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    used: Option<Quantity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    left: Option<Quantity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    formed: Option<Quantity>,
}

#[derive(Serialize)]
struct PercentYield {
    product: String,
    percent: f64,
    actual: Quantity,
    theoretical: Quantity,
}

#[derive(Serialize)]
struct Gas {
    conditions: String,
    molar_volume_l_per_mol: f64,
}

#[derive(Serialize)]
struct Resp {
    balanced_equation: String,
    balanced_as_entered: bool,
    limiting_reagents: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    calculated_from_product: Option<String>,
    reactants: Vec<Substance>,
    products: Vec<Substance>,
    #[serde(skip_serializing_if = "Option::is_none")]
    percent_yield: Option<PercentYield>,
    #[serde(skip_serializing_if = "Option::is_none")]
    gas_volumes: Option<Gas>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::calculate(&core::Input {
        equation: &a.equation,
        amounts: &a.amounts,
        actual_yield: a.actual_yield.as_deref().unwrap_or(""),
        gas_temperature: a.gas_temperature.as_deref().unwrap_or(""),
        gas_pressure: a.gas_pressure.as_deref().unwrap_or(""),
    })
    .map_err(SkillError::InvalidArgs)?;
    let substances = |rows: Vec<core::Row>, reactant: bool| -> Vec<Substance> {
        rows.into_iter()
            .map(|r| {
                let change = Some(r.change.into());
                let (used, formed) = if reactant { (change, None) } else { (None, change) };
                Substance {
                    formula: r.formula,
                    coefficient: r.coefficient,
                    molar_mass_g_per_mol: r.molar_mass.map(core::round),
                    entered: r.given,
                    start: r.start.map(Into::into),
                    mol_per_coefficient: r.per_coefficient.map(core::round),
                    used,
                    left: r.left.map(Into::into),
                    formed,
                }
            })
            .collect()
    };
    Ok(Resp {
        balanced_equation: r.equation,
        balanced_as_entered: r.entered_balanced,
        limiting_reagents: r.reactants.iter().filter(|r| r.limiting).map(|r| r.formula.clone()).collect(),
        calculated_from_product: r.target,
        reactants: substances(r.reactants, true),
        products: substances(r.products, false),
        percent_yield: r.percent_yield.map(|p| PercentYield { product: p.formula, percent: p.percent, actual: p.actual.into(), theoretical: p.theoretical.into() }),
        gas_volumes: r.gas.map(|g| Gas { conditions: g.text, molar_volume_l_per_mol: core::round(g.liters_per_mol) }),
        notes: r.notes,
    })
}

const EQUATION: &str = "One chemical equation with all reactants and products, formulas only, e.g. \"H2 + O2 -> H2O\". Arrow: ->, =, → or <=>. It does not have to be balanced: it is balanced first, and entered coefficients that do not balance are replaced, with a note. Capital and small letters matter: Co is cobalt, CO is carbon monoxide. Hydrates: CuSO4·5H2O. Ions: SO4^2-, Fe^3+; electrons: e^-. States (s), (l), (g), (aq) are optional; with (g) the gas volume is calculated too. Elements above uranium have no molar mass here and give an error; for Tc, Pm, Po, At, Rn, Fr, Ra and Ac a mass number is used, with a note. The same substance in the same state on both sides is an error. At most 2000 characters and 30 substances.";
const AMOUNTS: &str = "The amounts you have, one substance per line or separated by semicolons, with a formula from the equation and a unit each, e.g. \"10 g H2; 100 g O2\". Forms: a mass (g, mg, µg, kg, t, lb), an amount (mol, mmol, µmol, kmol), a solution as volume and molarity (\"0.5 L of 2 M HCl\", with M, mM or mol/L), a gas volume (\"5 L H2\", or \"5 L HCl gas\" where the formula could also be a solution), or \"excess O2\". A reactant without an amount is assumed to be enough, with a note. To find what is needed for a wanted amount of product, enter only that one product, e.g. \"16 g Mg(OH)2\". Products and reactants together are an error, and so are a number without a unit, a mass of solution, percentages, densities, fractions, names instead of formulas, other extra words, a substance listed twice, \"1,500 g\", which could be 1500 or 1.5, and \"1 500 g\", which could be two numbers: write 1500. \"12,5 g\" is read as 12.5 and \"2 x 10-3 mol\" as 0.002, with a note. Values above 0, from 1e-15 to 1e15 in g, mol, L or mol/L; at most 2000 characters.";
const ACTUAL: &str = "Optional: the amount of one product really obtained, for the percent yield, e.g. \"80 g H2O\". Same forms as in amounts. The formula may be left out if the reaction has only one product. Not a percentage. Needs amounts of reactants. A yield above 100 % is shown with a warning.";
const TEMPERATURE: &str = "Temperature of gas volumes, with unit °C, K or °F, e.g. \"25 °C\". Default 0 °C. From 1 K to 10000 K. Only used for gas volumes.";
const PRESSURE: &str = "Absolute pressure of gas volumes, with unit atm, bar, mbar, hPa, kPa, MPa, Pa, torr, mmHg or psi, e.g. \"750 torr\". Write MPa and mbar with these capitals. Default 1 atm. With 0 °C that is 22.414 L/mol, with 1 bar 22.711 L/mol, and at 25 °C and 1 atm 24.465 L/mol. From 0.000001 to 1000 atm. Gases are treated as ideal. Only used for gas volumes.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("equation").required().describe(EQUATION))
        .param(Param::string("amounts").required().describe(AMOUNTS))
        .param(Param::string("actual_yield").describe(ACTUAL))
        .param(Param::string("gas_temperature").default("0 °C").describe(TEMPERATURE))
        .param(Param::string("gas_pressure").default("1 atm").describe(PRESSURE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct StoichiometryCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/stoichiometry-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Limiting reagent, amounts used and formed, and percent yield of a reaction",
    skill(
        description = "Stoichiometry of a chemical reaction: balances the equation, then calculates from the amounts of one or more reactants the limiting reagent, the moles and grams of every reactant used and left over, the theoretical yield of every product and, with actual_yield, the percent yield. Or, from a wanted amount of one product, what is needed to make it. Amounts can be masses, moles, solution volume with molarity, or gas volumes at a stated temperature and pressure. Returns balanced_equation, limiting_reagents (more than one if they run out together, empty if calculated from a product), and for each substance coefficient, molar mass, start, used, left or formed in mol, g and, for gases, L. Values have 6 significant digits, or more if there are more before the decimal point; the percent yield has two decimals, or three significant digits below 1. notes says how unclear input was read and what was assumed; pass it on. It assumes that the reaction runs to completion: no equilibrium, side reactions, titration curves or non-ideal gases, and it does not predict products.",
        parameters = schema_json()
    ),
)]
impl StoichiometryCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "stoichiometry-calculator", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored = json!({
            "type": "object",
            "properties": {
                "equation": { "type": "string", "description": EQUATION },
                "amounts": { "type": "string", "description": AMOUNTS },
                "actual_yield": { "type": "string", "description": ACTUAL },
                "gas_temperature": { "type": "string", "default": "0 °C", "description": TEMPERATURE },
                "gas_pressure": { "type": "string", "default": "1 atm", "description": PRESSURE }
            },
            "required": ["equation", "amounts"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the description are the ones core enforces.
    #[test]
    fn description_states_the_real_limits() {
        assert!(AMOUNTS.contains(&format!("from {:e} to {:e}", core::MIN_VALUE, core::MAX_VALUE)));
        assert!(AMOUNTS.contains(&format!("{} characters", core::MAX_CHARS)));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "stoichiometry-calculator", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        assert_eq!(
            call(json!({ "equation": "H2 + O2 -> H2O", "amounts": "10 g H2; 100 g O2", "actual_yield": "80 g" })).unwrap(),
            json!({
                "balanced_equation": "2H2 + O2 -> 2H2O",
                "balanced_as_entered": false,
                "limiting_reagents": ["H2"],
                "reactants": [
                    { "formula": "H2", "coefficient": 2, "molar_mass_g_per_mol": 2.016, "entered": "10 g", "start": { "mol": 4.96032, "g": 10.0 },
                      "mol_per_coefficient": 2.48016, "used": { "mol": 4.96032, "g": 10.0 }, "left": { "mol": 0.0, "g": 0.0 } },
                    { "formula": "O2", "coefficient": 1, "molar_mass_g_per_mol": 31.998, "entered": "100 g", "start": { "mol": 3.1252, "g": 100.0 },
                      "mol_per_coefficient": 3.1252, "used": { "mol": 2.48016, "g": 79.3601 }, "left": { "mol": 0.645037, "g": 20.6399 } }
                ],
                "products": [{ "formula": "H2O", "coefficient": 2, "molar_mass_g_per_mol": 18.015, "formed": { "mol": 4.96032, "g": 89.3601 } }],
                "percent_yield": { "product": "H2O", "percent": 89.53, "actual": { "mol": 4.44074, "g": 80.0 }, "theoretical": { "mol": 4.96032, "g": 89.3601 } },
                "notes": []
            })
        );
        let r = call(json!({ "equation": "Zn + HCl -> ZnCl2 + H2(g)", "amounts": "0.5 L of 2 M HCl", "gas_temperature": "25 °C", "gas_pressure": null })).unwrap();
        assert_eq!(r["gas_volumes"], json!({ "conditions": "25 °C and 1 atm", "molar_volume_l_per_mol": 24.4654 }));
        assert_eq!(r["products"][1]["formed"]["gas_l"], 12.2327);
        assert!(call(json!({ "equation": "H2 + O2 -> H2O", "amounts": "1 g H2", "x": 3 })).unwrap_err().contains("unknown field `x`"));
    }
}
