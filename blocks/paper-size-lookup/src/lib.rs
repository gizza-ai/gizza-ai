//! gizza-ai/paper-size-lookup: paper sizes by name or by their sides. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_paper_size_lookup_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    paper: String,
    #[serde(deserialize_with = "text")]
    dpi: String,
}

/// A JSON number has one reading. Four decimals keep 1.234 from looking like 1,234.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.as_f64().map_or_else(|| n.to_string(), |v| if v.fract() == 0.0 { v.to_string() } else { format!("{v:.4}") })),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("dpi must be a number, for example 300")),
    }
}

fn run(a: Args) -> Result<core::Lookup, SkillError> {
    core::lookup(&a.paper, &a.dpi).map_err(SkillError::InvalidArgs)
}

const PAPER: &str = "One paper size, as a name or as two sides; at most 200 characters. Names: ISO A0 to A10, B0 to B10, C0 to C10, DL, Letter, Legal, Tabloid, Ledger (Tabloid and Ledger are the same sheet). \"a4\", \"DIN A4\", \"ISO A4\", \"US Letter\" and \"C5 envelope\" also work. Add landscape to turn it: \"A4 landscape\". Sides: width x height with a unit (mm, cm, m, in, pt = 1/72 in, or px): \"210 x 297 mm\", \"8.5 x 11 in\", \"8½ x 11\", \"2480 x 3508 px\". The result gives the nearest name and the difference; the order of the sides is kept, so \"11 x 8.5 in\" is Letter in landscape. Without a unit it works only if exactly one unit gives a named size (\"8.5x11\", \"210x297\"), with a note; otherwise it is an error. Each side from 10 mm to 5000 mm, or 10 to 200000 whole pixels. B sizes are ISO B: the larger JIS B sizes (Japan) are not included and \"JIS B5\" is an error. Also not included: Executive, photo sizes, RA/SRA, 2A0 and 4A0, margins and bleed.";
const DPI: &str = "Pixels per inch for width_px and height_px, from 1 to 10000, for example 300 (print) or 96 (CSS). Without it, a name or a size in mm, cm, m, in or pt uses 300 and a note says so; pixels_by_dpi always has 72, 96, 150, 200, 300 and 600 too. For sides in px there is no default: without a DPI, the result lists what the pixels are at each of those six.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("paper").required().describe(PAPER))
        .param(Param::number("dpi").min(core::MIN_DPI).max(core::MAX_DPI).describe(DPI))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct PaperSizeLookup;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/paper-size-lookup",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Look up ISO A, B, C, DL and US paper sizes in mm, inches, points and pixels, or find the name of a size",
    skill(
        description = "Paper sizes. Give a name (A4, B5, C4, DL, Letter, Legal, Tabloid) to get width and height in mm, inches, points and pixels at a DPI, the area and the aspect ratio. Or give two sides (\"210 x 297 mm\", \"8.5 x 11 in\", \"2480 x 3508 px\") to get the nearest named size and the difference. Returns summary, read_as, size (the named size, turned like the input; width first), match for sides (exact; rounded = equal after rounding if that is at most 0.5% off, or at most 1 px or 1 pt and 2% off; within_tolerance = within the 1.5 to 3 mm that ISO 216 allows, A and B only; nearest = not a named size), given (your own sides in all units, if they are not exactly the named size), nearest (three names, by the sum of both differences in mm; difference = yours minus the named size), and notes: read them, they say how unclear input was read. Pixels without dpi return readings, one per common DPI, instead of size. Pixels and points are rounded to whole numbers; width_pt_exact is not. Covers ISO 216 A and B, ISO 269 C and DL, and US Letter, Legal and Tabloid/Ledger; not JIS B, Executive, photo sizes, margins or bleed.",
        parameters = schema_json()
    ),
)]
impl PaperSizeLookup {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "paper-size-lookup", run) {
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
                "paper": { "type": "string", "description": PAPER },
                "dpi": { "type": "number", "minimum": 1, "maximum": 10000, "description": DPI }
            },
            "required": ["paper"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "paper-size-lookup", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    #[test]
    fn response() {
        for dpi in [json!(300), json!(300.0), json!("300"), json!("300 dpi"), json!(null)] {
            let r = call(json!({ "paper": "DIN A4", "dpi": dpi })).unwrap();
            let s = &r["size"];
            assert_eq!((&s["width_mm"], &s["height_in"], &s["width_px"], &s["height_pt"], &r["match"]), (&json!(210.0), &json!(11.69), &json!(2480), &json!(842), &json!("name")));
        }
        // 210 / 25.4 x 1.234 = 10.2
        assert_eq!(call(json!({ "paper": "A4", "dpi": 1.234 })).unwrap()["size"]["width_px"], 10);
        let r = call(json!({ "paper": "2480 x 3508 px" })).unwrap();
        assert_eq!((r.get("size"), r.get("match"), &r["readings"][4]["nearest"]["name"], &r["readings"][4]["match"]), (None, None, &json!("A4"), &json!("rounded")));
    }

    /// What the descriptions promise.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MIN_MM, core::MAX_MM, core::MIN_PX, core::MAX_PX, core::MIN_DPI, core::MAX_DPI), (200, 10.0, 5000.0, 10.0, 200_000.0, 1.0, 10_000.0));
        assert_eq!(core::COMMON_DPI, [72.0, 96.0, 150.0, 200.0, 300.0, 600.0]);
        for paper in ["a4", "DIN A4", "ISO A4", "US Letter", "C5 envelope", "A4 landscape", "210 x 297 mm", "8.5 x 11 in", "8½ x 11", "2480 x 3508 px", "11 x 8.5 in", "8.5x11", "210x297", "10 x 5000 mm", "10 x 200000 px"] {
            assert!(call(json!({ "paper": paper })).is_ok(), "{paper}");
        }
        for paper in ["JIS B5", "Executive", "4 x 6", "RA4", "SRA3", "2A0", "4A0", "9.9 x 5000 mm", "9 x 20 px"] {
            assert!(call(json!({ "paper": paper })).is_err(), "{paper}");
        }
    }

    /// manifest.json is generated, and the page and the catalog read it. An edit of a text here
    /// without `scripts/sync-tool-manifest.py paper-size-lookup` afterwards left the old text there.
    #[test]
    fn manifest_is_in_sync() {
        let manifest: Value = serde_json::from_str(include_str!("../manifest.json")).unwrap();
        // The attribute exists only in the WASM build, so its texts are read from this file.
        let source = include_str!("lib.rs");
        let attribute = &source[source.find("#[wafer_block(").unwrap()..source.find("impl PaperSizeLookup").unwrap()];
        let literal = |key: &str| -> String {
            let line = attribute.lines().find_map(|l| l.trim().strip_prefix(key)?.strip_prefix(" = ")).unwrap();
            serde_json::from_str(line.trim_end_matches(',')).unwrap()
        };
        let advice = "run scripts/sync-tool-manifest.py paper-size-lookup";
        assert_eq!(manifest["tool"]["description"], literal("description"), "{advice}");
        assert_eq!(manifest["summary"], literal("summary"), "{advice}");
        assert_eq!(manifest["tool"]["parameters"], serde_json::from_str::<Value>(&schema_json()).unwrap(), "{advice}");
    }

    /// The limits of "rounded" in the description, worked out by hand from 8.5 x 11 in and from
    /// DL = 110 x 220 and C10 = 28 x 40 mm (ISO 269): 8.5 to 9 in is 5.9% off; 216 to 215.9 mm is 0.05%; at 300 DPI
    /// A4 is 2480.3 x 3507.9 px; at 25.4 DPI 1 px = 1 mm, and 1 of 28 mm is 3.6%.
    #[test]
    fn rounded_is_as_described() {
        for (paper, dpi, matched) in [
            ("216 x 279 mm", 300.0, "rounded"),
            ("9 x 11 in", 300.0, "nearest"),
            ("2480 x 3507 px", 300.0, "rounded"),
            ("110 x 221 px", 25.4, "rounded"),
            ("110 x 222 px", 25.4, "nearest"),
            ("29 x 40 px", 25.4, "nearest"),
        ] {
            assert_eq!(call(json!({ "paper": paper, "dpi": dpi })).unwrap()["match"], matched, "{paper}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "missing"),
            (json!({ "paper": "A4", "dpi": 0 }), "DPI: \"0\""),
            (json!({ "paper": "A4", "dpi": 10001 }), "from 1 to 10000"),
            (json!({ "paper": "A4", "dpi": [300] }), "must be a number"),
            (json!({ "size": "A4" }), "unknown field `size`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
