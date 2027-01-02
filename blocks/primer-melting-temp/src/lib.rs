//! gizza-ai/primer-melting-temp: melting temperature of a DNA primer by three methods.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_primer_melting_temp_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Value};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    sequence: String,
    #[serde(default, deserialize_with = "number")]
    primer_nanomolar: Option<f64>,
    #[serde(default, deserialize_with = "number")]
    sodium_millimolar: Option<f64>,
    #[serde(default, deserialize_with = "number")]
    magnesium_millimolar: Option<f64>,
    #[serde(default, deserialize_with = "number")]
    dntp_millimolar: Option<f64>,
}

/// Agents often send "50" instead of 50.
fn number<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    let v = match Value::deserialize(d)? {
        Value::Null => return Ok(None),
        Value::String(s) if s.trim().is_empty() => return Ok(None),
        Value::String(s) => s.trim().parse().ok(),
        Value::Number(n) => n.as_f64(),
        _ => None,
    };
    v.map(Some).ok_or_else(|| serde::de::Error::custom("every concentration must be a plain number without a unit, with a point for decimals, such as 50 or 1.5"))
}

#[derive(Serialize)]
struct Resp {
    tm_nearest_neighbor_celsius: Value,
    tm_gc_formula_celsius: Value,
    tm_wallace_celsius: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    tm_nearest_neighbor_primer_in_excess_celsius: Option<Value>,
    sequence: String,
    length: usize,
    gc_percent: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    variants: Option<usize>,
    whole_primer_self_complementary: bool,
    longest_self_complementary_stretch: String,
    self_complementary_bases_at_3_prime_end: usize,
    conditions: String,
    sodium_equivalent_millimolar: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    delta_h_kcal_per_mol: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    delta_s_cal_per_mol_kelvin: Option<f64>,
    methods: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    calculation: Option<String>,
    warnings: Vec<String>,
    checks_passed: Vec<String>,
    notes: Vec<String>,
}

fn span(s: core::Span) -> Value {
    if s.min == s.max {
        json!(s.min)
    } else {
        json!({ "min": s.min, "max": s.max })
    }
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let d = core::Conditions::default();
    let conditions = core::Conditions {
        primer: a.primer_nanomolar.unwrap_or(d.primer),
        sodium: a.sodium_millimolar.unwrap_or(d.sodium),
        magnesium: a.magnesium_millimolar.unwrap_or(d.magnesium),
        dntp: a.dntp_millimolar.unwrap_or(d.dntp),
    };
    let o = core::calculate(&a.sequence, conditions).map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        tm_nearest_neighbor_celsius: span(o.nearest_neighbor),
        tm_gc_formula_celsius: span(o.gc_formula),
        tm_wallace_celsius: span(o.wallace),
        tm_nearest_neighbor_primer_in_excess_celsius: o.excess_differs().then(|| span(o.nearest_neighbor_excess)),
        length: o.length,
        gc_percent: span(o.gc_percent),
        variants: (o.variants > 1).then_some(o.variants),
        whole_primer_self_complementary: o.self_complementary > 0,
        self_complementary_bases_at_3_prime_end: o.stretch_3,
        conditions: o.conditions_text(),
        sodium_equivalent_millimolar: o.sodium_equivalent,
        delta_h_kcal_per_mol: o.thermodynamics.map(|t| t.0),
        delta_s_cal_per_mol_kelvin: o.thermodynamics.map(|t| t.1),
        methods: json!({
            "nearest_neighbor": format!("{}, primer concentration counted as {}", core::report::NN_METHOD, o.concentration_term()),
            "gc_formula": core::report::GC_METHOD,
            "wallace": core::report::WALLACE_METHOD,
        }),
        calculation: o.calculation(),
        longest_self_complementary_stretch: o.stretch,
        sequence: o.sequence,
        warnings: o.warnings,
        checks_passed: o.checks,
        notes: o.notes,
    })
}

const SEQUENCE: &str = "One DNA primer of 8 to 60 bases, such as \"GTAAAACGACGGCCAGT\", without a name. It is read from 5' to 3', in upper or lower case; end marks as in 5'-ACGT...-3' are fine, and a primer marked 3'-...-5' is turned around, with a note. Spaces are left out, with a note, but parts of more than 12 bases or several lines are an error, because they could be two primers. A FASTA name on the first line is left out. For a primer with a tail, enter only the part that binds to the template: lower case bases are counted too. Degenerate bases (R, Y, S, W, K, M, B, D, H, V, N) give a range from the lowest to the highest value, for up to 4096 variants. U (RNA), I (inosine), modifications such as /5Phos/ and numbers are errors.";
const PRIMER: &str = "Total concentration of the primer strands in nM, 1 to 100000. A PCR often has 200 to 500 nM of each primer. 0.25 µM is 250: values below 1 are an error. The nearest-neighbor formula uses a quarter of it (C ÷ 4), as Primer3 does, or all of it for a self-complementary primer. The GC formula and the Wallace rule do not use it.";
const SODIUM: &str = "Na+ in mM, 1 to 1000. Add K+, and half of the Tris, because they count the same: a buffer with 50 mM KCl is 50. 0.05 M is 50: values below 1 are an error, except 0 for a buffer that only has Mg2+. The Wallace rule does not use the salts.";
const MAGNESIUM: &str = "Total Mg2+ in mM, 0 or 0.01 to 100. PCR buffers often have 1.5 to 2, which raises the Tm by several degrees. It is counted as Na+: 120 × √(Mg2+ − dNTPs), in mM.";
const DNTP: &str = "All four dNTPs together in mM, 0 or 0.01 to 20: 0.2 mM of each is 0.8. They bind Mg2+ and only matter if there is Mg2+.";

fn descriptor() -> ToolDescriptor {
    let d = core::Conditions::default();
    ToolDescriptor::new(Input::None)
        .param(Param::string("sequence").required().describe(SEQUENCE))
        .param(Param::number("primer_nanomolar").default(d.primer).min(core::PRIMER.0).max(core::PRIMER.1).describe(PRIMER))
        .param(Param::number("sodium_millimolar").default(d.sodium).min(0.0).max(core::SODIUM.1).describe(SODIUM))
        .param(Param::number("magnesium_millimolar").default(d.magnesium).min(0.0).max(core::MAGNESIUM.1).describe(MAGNESIUM))
        .param(Param::number("dntp_millimolar").default(d.dntp).min(0.0).max(core::DNTP.1).describe(DNTP))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct PrimerMeltingTemp;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/primer-melting-temp",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the melting temperature (Tm) of a DNA primer by nearest neighbor, GC formula and Wallace rule",
    skill(
        description = "Melting temperature (Tm) in °C of a DNA primer of 8 to 60 bases by three methods, with its length, GC percent and a warning for self-complementary primers. Use tm_nearest_neighbor_celsius as the answer: it is the best estimate, from the SantaLucia 1998 table with its salt correction (the defaults 50 nM primer and 50 mM Na+ give the same as Biopython's Tm_NN and Primer3 with its SantaLucia table and salt correction). tm_gc_formula_celsius (81.5 + 0.41 × %GC − 675 ÷ length + 16.6 × log10[Na+]) is a rough value for 14 bases or more, and tm_wallace_celsius (2 × (A+T) + 4 × (G+C)) a rough value for up to about 20 bases. Always give the method and the conditions with a Tm: calculators differ by several degrees with other salt, concentration or tables. tm_nearest_neighbor_primer_in_excess_celsius is for a primer in large excess over its target (C instead of C ÷ 4). With degenerate bases the values are {min, max} over all variants. Also returns sequence (5' to 3'), length, gc_percent, whole_primer_self_complementary (true if any variant is), longest_self_complementary_stretch, conditions, ΔH and ΔS at 1 M Na+, methods, calculation, warnings (length outside 18 to 30, GC outside 40 to 60%, self-complementary stretches of 6 bases or of 4 at the 3' end), checks_passed and notes; read the warnings and notes. One primer per call. It is for perfectly matched DNA: no mismatches, RNA, DMSO or formamide, no hairpin or primer dimer energies, and no annealing temperature, which depends on the polymerase.",
        parameters = schema_json()
    ),
)]
impl PrimerMeltingTemp {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "primer-melting-temp", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored = json!({
            "type": "object",
            "properties": {
                "sequence": { "type": "string", "description": SEQUENCE },
                "primer_nanomolar": { "type": "number", "default": 50.0, "minimum": 1, "maximum": 100000, "description": PRIMER },
                "sodium_millimolar": { "type": "number", "default": 50.0, "minimum": 0, "maximum": 1000, "description": SODIUM },
                "magnesium_millimolar": { "type": "number", "default": 0.0, "minimum": 0, "maximum": 100, "description": MAGNESIUM },
                "dntp_millimolar": { "type": "number", "default": 0.0, "minimum": 0, "maximum": 20, "description": DNTP }
            },
            "required": ["sequence"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "primer-melting-temp", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(SEQUENCE.contains(&format!("{} to {} bases", core::MIN_BASES, core::MAX_BASES)));
        assert!(SEQUENCE.contains(&format!("up to {} variants", core::MAX_VARIANTS)));
        assert!(PRIMER.contains(&format!("in nM, {} to {}.", core::PRIMER.0, core::PRIMER.1)));
        assert!(SODIUM.contains(&format!("in mM, {} to {}.", core::SODIUM.0, core::SODIUM.1)));
        assert!(MAGNESIUM.contains(&format!("0 or {} to {}.", core::MAGNESIUM.0, core::MAGNESIUM.1)));
        assert!(DNTP.contains(&format!("0 or {} to {}:", core::DNTP.0, core::DNTP.1)));
    }

    #[test]
    fn response_and_other_json_types() {
        // Biopython 1.89: Tm_NN(dnac1=125, dnac2=125, Na=50, Mg=1.5, dNTPs=0.8) = 56.8772,
        // Tm_GC(valueset=3) = 49.8423, Tm_Wallace = 52; with dnac1=250, dnac2=0: 59.1382.
        let r = call(json!({ "sequence": "GTAAAACGACGGCCAGT", "primer_nanomolar": "250", "magnesium_millimolar": 1.5, "dntp_millimolar": 0.8, "sodium_millimolar": null })).unwrap();
        assert_eq!(r["tm_nearest_neighbor_celsius"], json!(56.9));
        assert_eq!(r["tm_gc_formula_celsius"], json!(49.8));
        assert_eq!(r["tm_wallace_celsius"], json!(52.0));
        assert_eq!(r["tm_nearest_neighbor_primer_in_excess_celsius"], json!(59.1));
        assert_eq!((&r["gc_percent"], &r["length"], &r["whole_primer_self_complementary"]), (&json!(52.9), &json!(17), &json!(false)));
        assert_eq!(r["conditions"], json!("250 nM primer, 50 mM Na+, 1.5 mM Mg2+, 0.8 mM dNTPs (together like 150.4 mM Na+)"));
        assert_eq!(r.get("variants"), None);

        // A self-complementary primer has no second reading, a degenerate one has ranges.
        let r = call(json!({ "sequence": "CGCGAATTCGCG" })).unwrap();
        assert_eq!((r.get("tm_nearest_neighbor_primer_in_excess_celsius"), &r["whole_primer_self_complementary"]), (None, &json!(true)));
        let r = call(json!({ "sequence": "AGAGTTTGATCMTGGCTCAG" })).unwrap();
        assert_eq!((&r["variants"], &r["gc_percent"]), (&json!(2), &json!({ "min": 45.0, "max": 50.0 })));
        assert_eq!(r.get("calculation"), None);

        for (body, message) in [
            (json!({}), "missing field `sequence`"),
            (json!({ "sequence": "GTAAAACGACGGCCAGT", "sodium_millimolar": "50 mM" }), "plain number without a unit"),
            (json!({ "sequence": "GTAAAACGACGGCCAGT", "primer_nanomolar": "1,500" }), "plain number without a unit"),
            (json!({ "sequence": "GTAAAACGACGGCCAGT", "primer_nanomolar": [1] }), "plain number without a unit"),
            (json!({ "sequence": "GTAAAACGACGGCCAGT", "salt": 50 }), "unknown field `salt`"),
            (json!({ "sequence": "GTAAAACGACGGCCAGT", "primer_nanomolar": 0.25 }), "enter 250"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
