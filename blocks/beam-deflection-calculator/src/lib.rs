//! gizza-ai/beam-deflection-calculator: deflection, moment, shear and reactions
//! of single-span beams. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_beam_deflection_calculator_core as core;
use gizza_ai_block_utils::{build_media_envelope, Input, Param, SkillError, SkillResultExt, ToolDescriptor};
use serde::{Deserialize, Deserializer};
use wafer_sdk::*;

/// The picture is under 30 kB.
const MAX_OUTPUT_BYTES: usize = 200_000;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    span: String,
    #[serde(default, deserialize_with = "text")]
    loads: String,
    #[serde(default, deserialize_with = "text")]
    support: String,
    #[serde(default, deserialize_with = "text")]
    elastic_modulus: String,
    #[serde(default, deserialize_with = "text")]
    section: String,
    #[serde(default, deserialize_with = "text")]
    depth: String,
    #[serde(default, deserialize_with = "text")]
    overhang: String,
    #[serde(default, deserialize_with = "text")]
    limit: String,
    #[serde(default, deserialize_with = "text")]
    position: String,
    #[serde(default, deserialize_with = "text")]
    units: String,
}

/// Agents often send 6 instead of "6".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde_json::Value;
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        other => Err(serde::de::Error::custom(format!("expected a number or text such as \"6 m\", not {}", if other.is_boolean() { "true or false" } else { "a list or an object" }))),
    }
}

const SPAN: &str = "Length between the supports; for a cantilever its length. A number with m, cm, mm, ft, in or yd, or \"5 ft 6 in\". Without a unit it is m (ft if units is imperial). From 0.001 mm to 1000 m. In all fields, use a dot for decimals and no thousands separators: 1,500 is an error because it could be 1.5. At most 60 characters per field, 1000 in loads.";
const LOADS: &str = "One to 20 loads, separated by semicolons. The unit decides the kind. Point load: \"10 kN at 2 m\" (N, kN, MN, lb, kip, or kg as a weight). Uniform load: \"5 kN/m\" for the whole beam or \"5 kN/m from 1 m to 3 m\" (N/m, kN/m, N/mm, lb/ft, lb/in, kip/ft, plf, klf). Linearly varying load: \"0 to 6 kN/m\" (left value, right value), also with from ... to. Moment: \"4 kNm clockwise at 2 m\" (N·m, kN·m, lb-ft, kip-ft, lb-in). A unit is required. Loads act down; add \"up\" for an upward load, minus signs are refused. Positions are measured from the left end, which is the fixed end of a cantilever and of a propped cantilever, and use the unit of span if they have none, but a number that fits the beam in mm or cm and in m, or in inches and in feet, is refused; also accepted: midspan, L/3, \"1 m from the free end\". A point load without a position goes to midspan, or to the free end of a cantilever. Loads per area (kN/m2, psf) must first be multiplied by the width carried. Add self-weight as a uniform load.";
const SUPPORT: &str = "How the beam is held. simply-supported (default): a pin and a roller, free to rotate; can have an overhang. cantilever: fixed at 0, free at the other end. fixed-fixed: both ends fixed. propped-cantilever: fixed at 0, on a roller at the other end. For a beam fixed on the right, mirror the positions.";
const MODULUS: &str = "Elastic (Young's) modulus E, with a unit: GPa, MPa, N/mm2, Pa, psi or ksi, e.g. \"200 GPa\" or \"29000 ksi\"; or steel (200 GPa, or 29000 ksi with imperial units; Eurocode 3 uses 210 GPa) or aluminum (70 GPa or 10100 ksi). From 0.1 MPa to 2000 GPa. Without E or section, the result has the reactions, shear and moment, and the deflection as a number to divide by EI.";
const SECTION: &str = "Cross-section: the second moment of area I about the bending axis with a unit, e.g. \"8196 cm4\", \"285 in4\" or \"82e6 mm4\", or a shape: \"rectangle 50 x 200 mm\" (width x depth, depth is vertical), \"round 40 mm\" (solid, diameter), \"square 50 mm\" (solid), \"tube 60 x 3 mm\" (outside diameter x wall) or \"box 100 x 200 x 5 mm\" (width x depth x wall, sharp corners). Standard profile names such as W12x35 or IPE 300 are not built in: look up I and enter it. Lumber sizes are used as real sizes: a 2x10 is really 1.5 x 9.25 in.";
const DEPTH: &str = "Overall depth of the section with a unit, e.g. \"300 mm\", to also get the bending stress if section is a second moment of area. The bending axis is assumed at half the depth. Leave it empty if section is a shape. At most 100 m.";
const OVERHANG: &str = "How far the beam extends past the right support, default 0; only for simply-supported. It adds to span, and positions on it are larger than span. At most 10 times the span. A uniform load without from ... to also covers the overhang.";
const LIMIT: &str = "Optional allowed deflection to check: \"L/360\" (or 360), where L is the span, or the length of the cantilever or overhang; or a length such as \"10 mm\". Some building codes use twice the length for cantilevers.";
const POSITION: &str = "Optional position for which to also give the deflection, moment, shear and slope, e.g. \"2 m\", \"midspan\" or \"L/4\"; same format as the positions in loads.";
const UNITS: &str = "Units of the result. auto (default): the system of span. metric: m, kN, kN·m, mm and MPa. imperial: ft, lb or kip, in and psi or ksi. Also sets the unit of a span without a unit: ft for imperial, otherwise m.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("span").required().describe(SPAN))
        .param(Param::string("loads").required().describe(LOADS))
        .param(Param::enumv("support", ["simply-supported", "cantilever", "fixed-fixed", "propped-cantilever"]).default("simply-supported").describe(SUPPORT))
        .param(Param::string("elastic_modulus").describe(MODULUS))
        .param(Param::string("section").describe(SECTION))
        .param(Param::string("depth").describe(DEPTH))
        .param(Param::string("overhang").default("0").describe(OVERHANG))
        .param(Param::string("limit").describe(LIMIT))
        .param(Param::string("position").describe(POSITION))
        .param(Param::enumv("units", ["auto", "metric", "imperial"]).default("auto").describe(UNITS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

fn run(body: &[u8]) -> Result<Vec<u8>, SkillError> {
    let a: Args = serde_json::from_slice(body).invalid_args("beam-deflection-calculator")?;
    let s = core::solve(&core::Input {
        support: &a.support,
        span: &a.span,
        loads: &a.loads,
        elastic_modulus: &a.elastic_modulus,
        section: &a.section,
        depth: &a.depth,
        overhang: &a.overhang,
        limit: &a.limit,
        position: &a.position,
        units: &a.units,
    })
    .map_err(SkillError::InvalidArgs)?;
    build_media_envelope(s.svg().as_bytes(), "image/svg+xml", "beam-diagrams.svg".into(), s.report(), MAX_OUTPUT_BYTES)
}

#[cfg(target_arch = "wasm32")]
struct BeamDeflectionCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/beam-deflection-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate beam deflection, bending moment, shear and reactions, with diagrams",
    skill(
        description = "Calculate a single-span beam under one or more loads: largest deflection, bending moment and shear with their positions, support reactions, end slopes and bending stress, and optionally the values at one position and a check against a deflection limit such as L/360. Supports: simply supported (also with an overhang), cantilever, fixed at both ends, propped cantilever. Loads: point loads, uniform and linearly varying loads on all or part of the beam, and moments, in any combination, metric or imperial. Exact Euler-Bernoulli formulas for a beam of constant section: linear elastic, small deflections, no shear deformation, no self-weight. Not for beams on three or more supports, frames or buckling, and it does not check the strength of the material; a structural engineer has to verify real structures. Returns text with numbers to 6 significant digits, and an SVG picture with the shear, moment and deflection diagrams. Read the notes at the end of the text if there are any: they say how doubtful input was read.",
        parameters = schema_json()
    ),
)]
impl BeamDeflectionCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run(&body) {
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
                "span": { "type": "string", "description": SPAN },
                "loads": { "type": "string", "description": LOADS },
                "support": { "type": "string", "enum": ["simply-supported", "cantilever", "fixed-fixed", "propped-cantilever"], "default": "simply-supported", "description": SUPPORT },
                "elastic_modulus": { "type": "string", "description": MODULUS },
                "section": { "type": "string", "description": SECTION },
                "depth": { "type": "string", "description": DEPTH },
                "overhang": { "type": "string", "default": "0", "description": OVERHANG },
                "limit": { "type": "string", "description": LIMIT },
                "position": { "type": "string", "description": POSITION },
                "units": { "type": "string", "enum": ["auto", "metric", "imperial"], "default": "auto", "description": UNITS }
            },
            "required": ["span", "loads"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<String, String> {
        let bytes = run(body.to_string().as_bytes()).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!((&v["_for_ui"]["mime"], &v["_for_ui"]["filename"]), (&json!("image/svg+xml"), &json!("beam-diagrams.svg")));
        Ok(v["_for_llm"].as_str().unwrap().to_string())
    }

    /// The limits, units and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(SPAN.contains(&format!("{} characters per field, {} in loads", core::MAX_CHARS, core::MAX_LOAD_CHARS)));
        assert!(SPAN.contains(&format!("to {} m", core::MAX_SPAN)));
        assert!(LOADS.contains(&format!("to {} loads", core::MAX_LOADS)));
        assert!(OVERHANG.contains(&format!("At most {} times", core::MAX_OVERHANG)));
        for unit in ["m", "cm", "mm", "ft", "in", "yd"] {
            assert!(SPAN.contains(unit) && call(json!({ "span": format!("5 {unit}"), "loads": "1 kN" })).is_ok(), "{unit}");
        }
        for load in ["10 kN at 2 m", "5 kN/m", "5 kN/m from 1 m to 3 m", "0 to 6 kN/m", "4 kNm clockwise at 2 m", "3 kN at midspan", "3 kN at L/3"] {
            call(json!({ "span": "5 ft 6 in", "loads": load.replace("2 m", "1 m").replace("3 m", "1.5 m") })).unwrap();
        }
        for unit in ["N", "kN", "MN", "lb", "kip", "kg", "N/m", "kN/m", "N/mm", "lb/ft", "lb/in", "kip/ft", "plf", "klf", "N·m", "kN·m", "lb-ft", "kip-ft", "lb-in"] {
            assert!(LOADS.contains(unit), "{unit}");
            let at = if unit.ends_with("·m") || unit.contains("-") { " clockwise at 1 m" } else { "" };
            call(json!({ "span": "3 m", "loads": format!("2 {unit}{at}") })).unwrap();
        }
        call(json!({ "span": 3, "loads": "2 kN at 1 m from the free end", "support": "cantilever" })).unwrap();
        for e in ["200 GPa", "29000 ksi", "200000 N/mm2", "200000 MPa", "200e9 Pa", "29e6 psi", "steel", "aluminum"] {
            call(json!({ "span": "3 m", "loads": "2 kN", "elastic_modulus": e, "section": "8196 cm4" })).unwrap();
        }
        for s in ["8196 cm4", "285 in4", "82e6 mm4", "rectangle 50 x 200 mm", "round 40 mm", "square 50 mm", "tube 60 x 3 mm", "box 100 x 200 x 5 mm"] {
            assert!(SECTION.contains(s), "{s}");
            assert!(call(json!({ "span": "3 m", "loads": "2 kN", "section": s, "elastic_modulus": "steel" })).unwrap().contains("(span/"), "{s}");
        }
        for (field, bad) in [("span", "1,500"), ("loads", "10"), ("loads", "-10 kN"), ("loads", "3 kN/m2"), ("loads", "30 psf"), ("section", "W12x35"), ("section", "IPE 300"), ("elastic_modulus", "200"), ("overhang", "61 m")] {
            let mut body = json!({ "span": "6 m", "loads": "2 kN at 1 m", "section": "285 in4", "elastic_modulus": "steel" });
            body[field] = json!(bad);
            assert!(call(body).is_err(), "{field} {bad}");
        }
    }

    // beam-calculator.github.io (2026-12-24): 6 m, 5 kN/m, 210 GPa, 8500 cm⁴ give 4.73 mm.
    #[test]
    fn response_and_other_json_types() {
        let r = call(json!({ "span": 6, "loads": "5 kN/m", "elastic_modulus": "210 GPa", "section": "8500 cm^4", "limit": 360, "depth": null })).unwrap();
        assert!(r.starts_with("Largest deflection: 4.72689 mm down, at 3 m (span/1269)\n"), "{r}");
        assert!(call(json!({ "span": 6 })).unwrap_err().contains("loads is missing"));
        assert!(call(json!({})).unwrap_err().contains("span is missing"));
        assert!(call(json!({ "span": [6], "loads": "5 kN" })).unwrap_err().contains("expected a number or text"));
        assert!(call(json!({ "span": 6, "loads": "5 kN", "length": 3 })).unwrap_err().contains("unknown field `length`"));
        assert!(call(json!({ "span": 6, "loads": 5 })).unwrap_err().contains("has no unit"));
        assert!(call(json!({ "span": 6, "loads": "5 kN", "support": "hinged" })).unwrap_err().contains("must be simply-supported"));
    }

    #[test]
    fn largest_picture_fits() {
        let loads: Vec<String> = (0..core::MAX_LOADS).map(|i| format!("{} to 9 kN/m from {} to 7.6", i, 0.123 * i as f64)).collect();
        call(json!({ "span": "7 m", "overhang": "1.7 m", "loads": loads.join(";") })).unwrap();
    }
}
