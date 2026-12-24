//! gizza-ai/electron-configuration: ground-state electron configuration of an
//! atom or ion. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_electron_configuration_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "element")]
    element: String,
    #[serde(default, deserialize_with = "charge")]
    charge: String,
    #[serde(default)]
    order: Option<String>,
}

/// Agents often send 26 instead of "26".
fn element<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    text(Value::deserialize(d)?, false)
}

/// A JSON number has no plus sign, so 3 can only mean 3+.
fn charge<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    text(Value::deserialize(d)?, true)
}

fn text<E: serde::de::Error>(value: Value, plus: bool) -> Result<String, E> {
    match value {
        Value::String(s) => Ok(s),
        Value::Null => Ok(String::new()),
        Value::Number(n) => {
            // 3.0 becomes 3
            let v = n.as_f64().unwrap_or(f64::NAN);
            Ok(if plus && v > 0.0 { format!("+{v}") } else { v.to_string() })
        }
        _ => Err(E::custom("element and charge must be text or a number, such as \"Fe\" and \"3+\"")),
    }
}

#[derive(Serialize)]
struct Resp {
    ion: String,
    symbol: &'static str,
    name: &'static str,
    atomic_number: u8,
    charge: i32,
    electrons: u8,
    configuration: String,
    noble_gas_shorthand: String,
    configuration_unicode: String,
    noble_gas_shorthand_unicode: String,
    shells: Vec<u8>,
    subshells: Map<String, Value>,
    unpaired_electrons: u8,
    orbital_diagram: String,
    shell_diagram: String,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let r = core::configure(&a.element, &a.charge, a.order.as_deref().unwrap_or("")).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        ion: core::ion_plain(r.z, r.charge),
        symbol: r.symbol,
        name: r.name,
        atomic_number: r.z,
        charge: r.charge,
        electrons: r.electrons,
        configuration: r.full(false),
        noble_gas_shorthand: r.short(false),
        configuration_unicode: r.full(true),
        noble_gas_shorthand_unicode: r.short(true),
        subshells: r.subshells.iter().map(|s| (s.label(), s.electrons.into())).collect(),
        unpaired_electrons: r.unpaired,
        orbital_diagram: r.orbital_diagram(),
        shell_diagram: r.shell_diagram(),
        shells: r.shells,
        notes: r.notes,
    })
}

const ELEMENT: &str = "One atom or ion: a symbol (Fe), an English name (iron), or an atomic number from 1 to 118 (26). The charge can be included: Fe^3+, Fe3+, Fe+3, Fe(III), iron(III), chloride, ferric, or 26 3+ with a space. Capitals matter for CO, CN, NO, NH, HF, HO, HS and PO, which are rejected because they are also molecules: cobalt is Co. A digit before the sign is the charge: O2- is one oxygen atom with charge 2-. Hg2 2+ is rejected as a molecular ion. C-14 and 14C are read as isotopes, which have the same configuration; with a charge write Fe-56 3+. Rejected as unclear: H-1 (write H^- or H), Fe II with a space (write Fe(II), or Fe^+ for the spectrum), Fe3 without a sign, 26+. Molecules, compounds and lists are not supported. Positive ions: every charge up to the bare nucleus, but for elements 104 to 118 only those that NIST lists. Negative ions: up to 4- for p-block elements as far as the next noble gas, only 1- for hydrogen, alkali, alkaline earth and transition metals; none for elements that bind no extra electron (noble gases, Be, Mg, Mn, Zn, Cd, Hg; N- is given with a note), for cerium to lutetium, or from francium on. At most 60 characters.";
const CHARGE: &str = "Charge of the ion, if it is not in element: 3+, +3, 2- or -2. A number without a sign is positive. Leave empty or use 0 for a neutral atom. If element also has a charge, both must be equal.";
const ORDER: &str = "Order of the subshells. shell (default) sorts by shell, [Ar] 3d6 4s2, as NIST does. filling uses the Madelung (Aufbau) order, [Ar] 4s2 3d6, as many textbooks do. The electrons are the same.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("element").required().describe(ELEMENT))
        .param(Param::string("charge").describe(CHARGE))
        .param(Param::enumv("order", ["shell", "filling"]).default("shell").describe(ORDER))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct ElectronConfiguration;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/electron-configuration",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Electron configuration, noble-gas shorthand and shell diagram of an atom or ion",
    skill(
        description = "Ground-state electron configuration of any element (1 to 118) or of an ion of one atom. Returns the full configuration and the noble-gas shorthand (plain and with superscripts), electrons per shell and per subshell, unpaired electrons by Hund's rule for each subshell, and text diagrams of shells (K, L, M for n = 1, 2, 3) and orbitals. Atoms and positive ions agree with the NIST Atomic Spectra Database, including exceptions such as Cr, Cu, Pd, La and Lr; negative ions with charge 1- agree with a 2022 review of atomic negative ions, except N-, which is not stable and follows the filling order (see notes). Charges 2- to 4- also only follow the filling order. For some ions NIST differs from the textbook rule that outer s and p electrons leave first, then d, then f (V+, Co+, Ni+, Y+, La+, Lu+); notes then gives the textbook result too. notes also gives the ground term if its spin is lower than the unpaired electrons suggest (Ce, Sc-, Y-, some highly charged ions). Atoms from element 104 on are calculated or predicted, not measured. notes also says how unclear input was read. Valence electrons are not counted, because the definition differs for transition metals; use shells and subshells. Excited states and molecules are not supported.",
        parameters = schema_json()
    ),
)]
impl ElectronConfiguration {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "electron-configuration", run) {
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
                "element": { "type": "string", "description": ELEMENT },
                "charge": { "type": "string", "description": CHARGE },
                "order": { "type": "string", "enum": ["shell", "filling"], "default": "shell", "description": ORDER }
            },
            "required": ["element"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
        assert!(ELEMENT.contains(&format!("At most {} characters", core::MAX_CHARS)));
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "electron-configuration", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        // NIST Atomic Spectra Database, Fe IV: [Ar].3d5
        assert_eq!(
            call(json!({ "element": "Fe", "charge": 3 })).unwrap(),
            json!({
                "ion": "Fe^3+", "symbol": "Fe", "name": "iron", "atomic_number": 26, "charge": 3, "electrons": 23,
                "configuration": "1s2 2s2 2p6 3s2 3p6 3d5",
                "noble_gas_shorthand": "[Ar] 3d5",
                "configuration_unicode": "1s² 2s² 2p⁶ 3s² 3p⁶ 3d⁵",
                "noble_gas_shorthand_unicode": "[Ar] 3d⁵",
                "shells": [2, 8, 13],
                "subshells": { "1s": 2, "2s": 2, "2p": 6, "3s": 2, "3p": 6, "3d": 5 },
                "unpaired_electrons": 5,
                "orbital_diagram": "3d [↑ ][↑ ][↑ ][↑ ][↑ ]",
                "shell_diagram": "K  2 ●●\nL  8 ●●●●●●●●\nM 13 ●●●●●●●●●●●●●",
                "notes": []
            })
        );
    }

    #[test]
    fn lenient_types_and_errors() {
        assert_eq!(call(json!({ "element": 26 })).unwrap()["noble_gas_shorthand"], "[Ar] 3d6 4s2");
        assert_eq!(call(json!({ "element": 8.0, "charge": -2.0, "order": null })).unwrap()["ion"], "O^2-");
        assert_eq!(call(json!({ "element": "H", "charge": "+" })).unwrap()["configuration"], "");
        assert!(call(json!({ "element": "Fe", "charge": 2.5 })).unwrap_err().contains("not a whole number"));
        assert!(call(json!({ "element": "Fe", "ion": 3 })).unwrap_err().contains("unknown field `ion`"));
        assert!(call(json!({})).unwrap_err().contains("Enter an element"));
        assert!(call(json!({ "element": ["Fe"] })).is_err());
    }
}
