//! gizza-ai/screen-size-calculator: the sides, area and pixel density of a screen.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_screen_size_calculator_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "text")]
    diagonal: String,
    #[serde(default, deserialize_with = "text")]
    aspect_ratio: String,
    #[serde(default, deserialize_with = "text")]
    resolution: String,
    #[serde(default, deserialize_with = "text")]
    width: String,
    #[serde(default, deserialize_with = "text")]
    height: String,
    #[serde(default, deserialize_with = "text")]
    diagonal_2: String,
    #[serde(default, deserialize_with = "text")]
    aspect_ratio_2: String,
    #[serde(default, deserialize_with = "text")]
    resolution_2: String,
}

/// A diagonal can arrive as a bare number.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every argument is one text, such as diagonal \"55 in\", aspect_ratio \"16:9\" or resolution \"3840x2160\"")),
    }
}

#[derive(Serialize)]
struct Screen {
    aspect_ratio: String,
    /// Width divided by height.
    ratio: f64,
    width_in: f64,
    height_in: f64,
    diagonal_in: f64,
    area_sq_in: f64,
    width_cm: f64,
    height_cm: f64,
    diagonal_cm: f64,
    area_sq_cm: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    resolution: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    megapixels: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ppi: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    dot_pitch_mm: Option<f64>,
}

/// Screen 2 compared with screen 1, in percent of screen 1. Above zero: screen 2 has more.
#[derive(Serialize)]
struct Comparison {
    area_percent: f64,
    width_percent: f64,
    height_percent: f64,
    diagonal_percent: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    ppi_percent: Option<f64>,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    screens: Vec<Screen>,
    #[serde(skip_serializing_if = "Option::is_none")]
    screen_2_compared_with_1: Option<Comparison>,
    steps: Vec<String>,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let o = core::calculate(&core::Input {
        diagonal: &a.diagonal,
        aspect_ratio: &a.aspect_ratio,
        resolution: &a.resolution,
        width: &a.width,
        height: &a.height,
        diagonal_2: &a.diagonal_2,
        aspect_ratio_2: &a.aspect_ratio_2,
        resolution_2: &a.resolution_2,
    })
    .map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        summary: o.summary,
        screens: o
            .screens
            .into_iter()
            .map(|s| Screen {
                aspect_ratio: s.ratio,
                ratio: s.ratio_value.value,
                width_in: s.width_in.value,
                height_in: s.height_in.value,
                diagonal_in: s.diagonal_in.value,
                area_sq_in: s.area_sq_in.value,
                width_cm: s.width_cm.value,
                height_cm: s.height_cm.value,
                diagonal_cm: s.diagonal_cm.value,
                area_sq_cm: s.area_sq_cm.value,
                resolution: s.pixels.as_ref().map(|p| format!("{}x{}", p.width, p.height)),
                megapixels: s.pixels.as_ref().map(|p| p.megapixels.value),
                ppi: s.pixels.as_ref().map(|p| p.ppi.value),
                dot_pitch_mm: s.pixels.as_ref().map(|p| p.dot_pitch_mm.value),
            })
            .collect(),
        screen_2_compared_with_1: o.comparison.map(|c| Comparison {
            area_percent: c.area.value,
            width_percent: c.width.value,
            height_percent: c.height.value,
            diagonal_percent: c.diagonal.value,
            ppi_percent: c.ppi.map(|p| p.value),
        }),
        steps: o.steps,
        notes: o.notes,
    })
}

const DIAGONAL: &str = "Diagonal of the picture, one number with its unit: \"55 in\", \"55\\\"\", \"55-inch\", \"139 cm\" or \"1397 mm\". Without a unit a number below 100 is read as inches, with a note; from 100 up, or if another size is in cm or mm, a number without a unit is an error. From 0.1 to 2000 inches. No fractions (write 15.5 in), feet or meters. Give the diagonal, or width and/or height. If a side is given as well, it must fit the diagonal within 1%, otherwise it is an error.";
const ASPECT_RATIO: &str = "Aspect ratio, width first: \"16:9\", \"16:10\", \"19.5:9\", \"2.39:1\", or \"9:16\" for an upright screen. One number such as 1.78 is an error: write 1.78:1. Left empty, the ratio comes from the resolution, or is 16:9 with a note if there is none. 21:9 is a trade name: most such monitors are 64:27 or 43:18, so give the resolution. With a resolution its own ratio is used, with a note; if the two differ by more than 3% it is an error. At most 10:1.";
const RESOLUTION: &str = "Resolution in pixels, width first: \"2560x1440\", or \"1179x2556\" for an upright phone. Adds PPI and dot pitch, assuming square pixels, and gives the aspect ratio. \"4K\" or \"UHD\" is read as 3840x2160, \"1080p\" or \"Full HD\" as 1920x1080 and \"8K\" as 7680x4320, with a note. 2K, 1440p, QHD, 720p, 2160p and 5K are errors because each is used for more than one resolution: write the pixels. 16 to 100000 per side, at most 10:1.";
const WIDTH: &str = "Width of the picture, to find the diagonal: \"121.8 cm\" or \"47.94 in\", same forms, units and limits as diagonal. With aspect_ratio or resolution (or 16:9 if both are empty), or together with height and without those two.";
const HEIGHT: &str = "Height of the picture, to find the diagonal: \"68.5 cm\" or \"26.96 in\", same forms, units and limits as diagonal. With aspect_ratio or resolution (or 16:9 if both are empty), or together with width and without those two.";
const DIAGONAL_2: &str = "Diagonal of a second screen, to compare it with the first: \"65 in\". Same forms, units and limits as diagonal.";
const ASPECT_RATIO_2: &str = "Aspect ratio of the second screen, as in aspect_ratio. Needs diagonal_2. If this and resolution_2 are empty, 16:9 is used, with a note, if the first screen is 16:9 too; otherwise it is an error.";
const RESOLUTION_2: &str = "Resolution of the second screen, as in resolution. Needs diagonal_2.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("diagonal").describe(DIAGONAL))
        .param(Param::string("aspect_ratio").describe(ASPECT_RATIO))
        .param(Param::string("resolution").describe(RESOLUTION))
        .param(Param::string("width").describe(WIDTH))
        .param(Param::string("height").describe(HEIGHT))
        .param(Param::string("diagonal_2").describe(DIAGONAL_2))
        .param(Param::string("aspect_ratio_2").describe(ASPECT_RATIO_2))
        .param(Param::string("resolution_2").describe(RESOLUTION_2))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/screen-size-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate the width, height, area and PPI of a screen from its diagonal, and compare two screens.",
    skill(
        description = "Calculate the width, height and area of a TV, monitor, laptop or phone screen in inches and centimeters from its diagonal and aspect ratio or resolution; with a resolution also the pixel density (PPI) and dot pitch. Also the reverse: width or height to diagonal. Example: diagonal=\"55 in\" aspect_ratio=\"16:9\" gives 47.94 x 26.96 in (121.8 x 68.5 cm), 1292.6 sq in. Example: diagonal=\"27 in\" resolution=\"2560x1440\" gives 108.79 PPI and a dot pitch of 0.2335 mm. Compare two screens with diagonal_2: diagonal=\"55 in\" diagonal_2=\"65 in\" gives 39.7% more area; the percentages are screen 2 relative to screen 1. Give the resolution if it is known: it is more exact than a trade name such as 21:9. Show the notes: they say when 16:9 or inches were assumed. Makers round the diagonal, so the PPI in a data sheet can differ a little. It is the picture only, without bezel and stand, and gives no viewing distance. For a ratio or pixels without a physical size use aspect-ratio-calc.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "screen-size-calculator", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn call(body: Value) -> Result<Value, String> {
        let args: Args = serde_json::from_value(body).map_err(|e| e.to_string())?;
        run(args).map(|r| serde_json::to_value(r).unwrap()).map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn schema() {
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(schema["additionalProperties"], json!(false));
        let p = schema["properties"].as_object().unwrap();
        assert_eq!(p.len(), 8);
        for (name, v) in p {
            assert_eq!(v["type"], "string", "{name}");
            assert!(v["description"].as_str().unwrap().len() > 50, "{name}");
        }
    }

    // The examples in the descriptions; values from Python, see core/src/tests.rs.
    #[test]
    fn described_examples() {
        let r = call(json!({ "diagonal": "55 in", "aspect_ratio": "16:9", "resolution": null, "width": "" })).unwrap();
        assert_eq!(
            r["screens"],
            json!([{ "aspect_ratio": "16:9", "ratio": 1.778, "width_in": 47.94, "height_in": 26.96, "diagonal_in": 55.0, "area_sq_in": 1292.6, "width_cm": 121.8, "height_cm": 68.5, "diagonal_cm": 139.7, "area_sq_cm": 8339.2 }])
        );
        let r = call(json!({ "diagonal": 27, "resolution": "2560x1440" })).unwrap();
        let s = &r["screens"][0];
        assert_eq!((&s["ppi"], &s["dot_pitch_mm"], &s["resolution"]), (&json!(108.79), &json!(0.2335), &json!("2560x1440")));
        let r = call(json!({ "diagonal": "55 in", "diagonal_2": "65 in" })).unwrap();
        assert_eq!(r["screen_2_compared_with_1"], json!({ "area_percent": 39.7, "width_percent": 18.2, "height_percent": 18.2, "diagonal_percent": 18.2 }));
        for d in ["55\"", "55-inch", "139 cm", "1397 mm"] {
            assert!(call(json!({ "diagonal": d })).is_ok(), "{d}");
        }
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "size of the screen is missing"),
            (json!({ "diagonal": ["55"] }), "every argument is one text"),
            (json!({ "size": "55" }), "unknown field `size`"),
            (json!({ "diagonal": 139 }), "139 cm, 139 mm or 139 in"),
            (json!({ "diagonal": 55, "aspect_ratio": 1.78 }), "one number"),
            (json!({ "diagonal": 27, "resolution": "1440p" }), "2560x1440 or 3440x1440"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
