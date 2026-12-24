//! gizza-ai/ph-calc: pH, pOH, [H+] and [OH-] from any one of them, or from the
//! concentration of a strong or weak acid or base.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives
//! in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_ph_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    from: String,
    #[serde(default, deserialize_with = "text")]
    value: String,
    #[serde(default, deserialize_with = "text")]
    constant: String,
    #[serde(default, deserialize_with = "text")]
    ions: String,
}

/// Agents often send 7.4 instead of "7.4".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text or a number, such as \"0.1 M\" or 7.4")),
    }
}

#[derive(Serialize)]
struct Resp {
    result: String,
    ph: f64,
    poh: f64,
    h_molar: f64,
    oh_molar: f64,
    solution: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    percent_ionized: Option<f64>,
    given: String,
    calculation: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::calculate(&core::Input { from: &a.from, value: &a.value, constant: &a.constant, ions: &a.ions }).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        result: s.result,
        ph: s.ph,
        poh: s.poh,
        h_molar: s.h,
        oh_molar: s.oh,
        solution: s.character,
        percent_ionized: s.percent_ionized,
        given: s.given,
        calculation: s.calculation,
        notes: s.notes,
    })
}

const FROM: &str = "What value is: ph, poh, h for [H+] (hydronium), oh for [OH-] (hydroxide), or the concentration of a strong_acid, strong_base, weak_acid or weak_base. [H+] and the concentration of an acid differ: a weak acid releases only part of its H+. Strong acids: HCl, HBr, HI, HNO3, HClO4. Strong bases: NaOH, KOH, LiOH, Ca(OH)2, Ba(OH)2. Weak acids: acetic, formic, HF, carbonic. Weak base: ammonia. One acid or base alone in water: no buffers, mixtures or titrations.";
const VALUE: &str = "The known value. For ph and poh a number from -1.5 to 15.5, such as \"7.4\"; numbers with an exponent or below 0.1 (other than 0) are errors, because they could be a concentration, unless written \"pH 0.05\". For the others a concentration, such as \"0.1 M\", \"2.5e-4\" or \"25 mM\". Units: M or mol/L, mM or mmol/L, µM or uM, nM, pM; without a unit it is M, from 1 with a note. For h and oh, 1 to 14 without a unit is an error, because it could be a pH: write \"2 M\". Range: h and oh 3.2e-16 to 31 M, acids and bases 1e-15 to 30 M, never 0. Errors: \"5 m\", \"5 MM\", \"0.1 N\", percent, g/L, and names or formulas such as \"0.1 M HCl\". In value and constant: a dot is the decimal point; \"1,500\" is an error because it could be 1500 or 1.5; \"7,4\" is read as 7.4, with a note; 1.5e-3, 1.5 x 10^-3 and 1.5 x 10-3 work, but not 10-3; no ranges, fractions or spaces inside a number; at most 100 characters.";
const CONSTANT: &str = "Only for weak_acid and weak_base, where it is needed: the ionization constant at 25 °C with its name, such as \"Ka 1.8e-5\", \"pKa 4.76\", \"Kb 1.8e-5\" or \"pKb 4.75\". For everything else leave it out or write \"none\"; another value is an error. Without a name, a number below 0.1 is read as Ka (or Kb for a base), and for a weak acid a number from 1 as pKa, both with a note. From 0.1 to below 1 it is an error, and for a weak base from 1 too, because tables often list the pKa of the conjugate acid. Write \"pKa 9.25\" for that, and it is converted, as is Kb for an acid. Ka or Kb from 1e-20 to 1 (pK 0 to 20). Substance names are not known. For acids with several steps enter the first constant; later steps are ignored.";
const IONS: &str = "Only for strong_acid and strong_base: H+ or OH- per formula unit. 1 (default) for HCl or NaOH, 2 for Ca(OH)2, Ba(OH)2 or H2SO4. With 2 for an acid, both H+ are counted as fully released; the real pH of sulfuric acid is up to 0.3 higher, and a note says so. Leave it at 1 for everything else.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::enumv("from", core::IDS).required().describe(FROM))
        .param(Param::string("value").required().describe(VALUE))
        .param(Param::string("constant").default("none").describe(CONSTANT))
        .param(Param::integer("ions").default(1).min(1.0).max(2.0).describe(IONS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct PhCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/ph-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate pH, pOH, [H+] and [OH-] from any one of them, or from a strong or weak acid or base",
    skill(
        description = "Calculate pH, pOH, [H+] and [OH-] of a solution in water at 25 °C (pH + pOH = 14). Start from any one of them, or from the concentration of a strong acid, strong base, weak acid (with Ka or pKa) or weak base (with Kb or pKb). Weak acids and bases are solved exactly, without the 5% shortcut, and the H+ and OH- of water itself count for very dilute acids and bases. Returns result (all four in one line), ph and poh with 3 decimals, h_molar and oh_molar in mol/L with 4 significant digits, solution (acidic, neutral or basic), percent_ionized for weak ones, given, calculation (the steps) and, if there are any, notes that say how an unclear input was read. It uses concentrations, not activities, so from about 1 M a measured pH can differ clearly. It does not do buffers, mixtures, titrations, later steps of polyprotic acids, or other temperatures, and does not check whether that much of a substance dissolves.",
        parameters = schema_json()
    ),
)]
impl PhCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "ph-calc", run) {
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
                "from": { "type": "string", "enum": ["ph", "poh", "h", "oh", "strong_acid", "strong_base", "weak_acid", "weak_base"], "description": FROM },
                "value": { "type": "string", "description": VALUE },
                "constant": { "type": "string", "default": "none", "description": CONSTANT },
                "ions": { "type": "integer", "default": 1, "minimum": 1, "maximum": 2, "description": IONS }
            },
            "required": ["from", "value"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "ph-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits and examples in the descriptions are the real ones. `None` is an error;
    /// the flag says whether there is a note.
    #[test]
    fn descriptions_are_true() {
        assert!(VALUE.contains(&format!("at most {} characters", core::MAX_CHARS)));
        assert_eq!((core::MIN_PH, core::MAX_PH, core::MIN_ION, core::MAX_ION), (-1.5, 15.5, 3.2e-16, 31.0));
        assert_eq!((core::MIN_CONC, core::MAX_CONC, core::MIN_K, core::MAX_K), (1e-15, 30.0, 1e-20, 1.0));
        let cases: [(&str, &str, &str, Option<bool>); 47] = [
            ("ph", "7.4", "none", Some(false)), ("ph", "0", "none", Some(true)), ("ph", "0.1", "none", Some(false)), ("ph", "0.05", "none", None), ("ph", "pH 0.05", "none", Some(false)), ("ph", "1e0", "none", None),
            ("ph", "-1.5", "none", Some(true)), ("ph", "15.5", "none", Some(true)), ("ph", "15.51", "none", None), ("ph", "7,4", "none", Some(true)), ("ph", "7.4", "pKa 4.76", None),
            ("h", "0.1 M", "none", Some(false)), ("h", "2.5e-4", "none", Some(false)), ("h", "25 mM", "none", Some(false)), ("h", "2", "none", None), ("h", "14", "none", None), ("h", "2 M", "none", Some(true)), ("oh", "0.99", "none", Some(false)), ("h", "3.2e-16", "none", Some(true)), ("h", "31 M", "none", Some(true)), ("h", "32 M", "none", None),
            ("strong_acid", "0.99", "none", Some(false)), ("strong_acid", "1 mmol/L", "none", Some(false)), ("strong_acid", "1", "none", Some(true)), ("strong_acid", "0", "none", None), ("strong_acid", "5 m", "none", None), ("strong_acid", "5 MM", "none", None), ("strong_acid", "0.1 N", "none", None), ("strong_acid", "5%", "none", None), ("strong_acid", "5 g/L", "none", None), ("strong_acid", "0.1 M HCl", "none", None),
            ("strong_acid", "1,500 mM", "none", None), ("strong_acid", "1.5 x 10^-3", "none", Some(false)), ("strong_acid", "1.5 x 10-3", "none", Some(false)), ("strong_acid", "10-3", "none", None), ("strong_acid", "30 M", "none", Some(true)), ("strong_acid", "30.1 M", "none", None),
            ("weak_acid", "0.1", "Ka 1.8e-5", Some(false)), ("weak_acid", "0.1", "pKa 4.76", Some(false)), ("weak_acid", "0.1", "1.8e-5", Some(true)), ("weak_acid", "0.1", "4.76", Some(true)), ("weak_acid", "0.1", "0.1", None), ("weak_acid", "0.1", "none", None),
            ("weak_base", "0.1", "pKb 4.75", Some(false)), ("weak_base", "0.1", "9.25", None), ("weak_base", "0.1", "pKa 9.25", Some(true)), ("weak_acid", "0.1", "acetic acid", None),
        ];
        for (from, value, constant, expected) in cases {
            let found = call(json!({ "from": from, "value": value, "constant": constant })).ok().map(|r| r["notes"].is_array());
            assert_eq!(found, expected, "{from} {value} {constant}");
        }
    }

    #[test]
    fn response_and_other_json_types() {
        // albert.io/blog/ph-calculator: 0.10 M acetic acid, Ka 1.8e-5: x = 1.33 × 10⁻³, pH 2.88.
        let expected = json!({
            "result": "pH 2.875, pOH 11.125, [H+] 1.333 × 10⁻³ M, [OH-] 7.504 × 10⁻¹² M (acidic)",
            "ph": 2.875, "poh": 11.125, "h_molar": 0.001333, "oh_molar": 7.504e-12, "solution": "acidic", "percent_ionized": 1.333,
            "given": "weak acid, 0.1 M, Ka 1.8 × 10⁻⁵ (pKa 4.745)",
            "calculation": [
                "Ka = x² ÷ (C − x), with C = 0.1 M and x = [H+]",
                "x = (−Ka + √(Ka² + 4 × Ka × C)) ÷ 2 = 1.333 × 10⁻³ M",
                "pH = −log10([H+]) = 2.875",
                "pOH = 14 − pH = 11.125",
                "[OH-] = 10⁻¹⁴ ÷ [H+] = 7.504 × 10⁻¹² M"
            ]
        });
        assert_eq!(call(json!({ "from": "weak_acid", "value": 0.1, "constant": "Ka 1.8e-5" })).unwrap(), expected);
        assert_eq!(call(json!({ "from": "weak_acid", "value": "0.10 M", "constant": "Ka 1.8e-5", "ions": 1 })).unwrap(), expected);
        // The same page: 0.025 M Ba(OH)2 gives 0.050 M OH-.
        for ions in [json!(2), json!("2"), json!(2.0)] {
            assert_eq!(call(json!({ "from": "strong_base", "value": 0.025, "constant": null, "ions": ions })).unwrap()["oh_molar"], json!(0.05));
        }
        assert_eq!(call(json!({ "from": "ph", "value": 7 })).unwrap()["h_molar"], json!(1e-7));
        for (body, message) in [
            (json!({}), "from must be one of"),
            (json!({ "from": "ph" }), "value is empty"),
            (json!({ "from": "weak_acid", "value": 0.1 }), "needs its Ka or pKa"),
            (json!({ "from": "strong_acid", "value": 0.1, "ions": 3 }), "ions: \"3\" is not possible"),
            (json!({ "from": "ph", "value": [7] }), "must be text or a number"),
            (json!({ "from": "ph", "value": 7, "temperature": 37 }), "unknown field `temperature`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
