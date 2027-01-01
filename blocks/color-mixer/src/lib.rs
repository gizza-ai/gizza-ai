//! gizza-ai/color-mixer: mix two or more colors by the rules of CSS color-mix(). Thin wrapper:
//! the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_color_mixer_core as core;
use serde::Deserialize;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    colors: String,
    #[serde(default)]
    space: Option<String>,
    #[serde(default)]
    steps: Option<i64>,
}

fn run(a: Args) -> Result<core::Mixed, SkillError> {
    core::mix(&a.colors, a.space.as_deref().unwrap_or(""), a.steps.unwrap_or(0)).map_err(SkillError::InvalidArgs)
}

const COLORS: &str = "2 to 16 colors, separated by commas or line breaks, each with an optional share: \"red 30%, blue 70%\". At most 2000 characters. Colors: hex (#f00, #ff0000, #ff000080), CSS names, transparent, rgb(), hsl(), hwb(), lab(), lch(), oklab(), oklch(), color(srgb ...), color(srgb-linear ...), color(display-p3 ...); components may be none. Not calc(), var(), currentcolor or a nested color-mix(). Shares, as in CSS: percentages from 0% to 100%; colors without one share the rest equally; a sum over 100% is scaled to 100%; a sum below 100% also makes the mix transparent (30% and 30% give alpha 0.6). For a ratio give every color a number without % (\"red 2, blue 1\"): it is read as parts, each 0 to 1000, and a note says so. % and parts cannot be combined. A partly transparent color also counts less, by its alpha. Decimals need a point; hex colors of digits only need the #.";
const SPACE: &str = "The color space to mix in. oklab (default, as in CSS): even, natural-looking steps. srgb: the plain average of the RGB values. srgb-linear: mixes light physically. lab: like oklab, older. oklch, lch, hsl, hwb: mix the hue along the shorter way around the color circle, which keeps mixes vivid; a gray has no hue and does not change it; with three or more colors the order matters. None of them mixes like paint: blue and yellow give a light blue in oklab, not green.";
const STEPS: &str = "Also list this many evenly spaced colors from the first color to the second, both included: 2 to 32, or 0 (default) for none; 1 is an error. Only with exactly two colors. The steps do not use the shares.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("colors").required().describe(COLORS))
        .param(Param::enumv("space", core::SPACES).default("oklab").describe(SPACE))
        .param(Param::integer("steps").min(0.0).max(core::MAX_STEPS as f64).default(0).describe(STEPS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct ColorMixer;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/color-mixer",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Mix two or more colors at given percentages in a CSS color space",
    skill(
        description = "Mix (blend, average) two or more colors at given percentages or ratios, with the same result as CSS color-mix(). Returns the mix as hex, rgb, hsl and oklch, css (the matching color-mix() text; nested for three or more colors), alpha, the colors with the percent used, optional steps between two colors (percent of the second color, hex, css), and notes. A mix outside of sRGB has gamut_mapped true: hex, rgb and hsl are then the closest sRGB color, and oklch is the exact mix; browsers may show a slightly different color. Mixing averages the colors on a screen; it does not simulate paint or add up lights. For tints and shades of one color use color-shades-generator; to convert one color use css-color-converter.",
        parameters = schema_json()
    ),
)]
impl ColorMixer {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "color-mixer", run) {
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
                "colors": { "type": "string", "description": COLORS },
                "space": { "type": "string", "enum": ["oklab", "oklch", "srgb", "srgb-linear", "lab", "lch", "hsl", "hwb"], "default": "oklab", "description": SPACE },
                "steps": { "type": "integer", "minimum": 0, "maximum": 32, "default": 0, "description": STEPS }
            },
            "required": ["colors"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "color-mixer", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    #[test]
    fn response_shape() {
        let r = call(json!({ "colors": "red 1, blue 3", "space": "srgb", "steps": 2 })).unwrap();
        assert_eq!((&r["hex"], &r["rgb"], &r["hsl"]), (&json!("#4000bf"), &json!("rgb(64 0 191)"), &json!("hsl(260 100% 37.5%)")));
        assert_eq!((&r["css"], &r["space"], &r["alpha"], &r["gamut_mapped"]), (&json!("color-mix(in srgb, red 25%, blue)"), &json!("srgb"), &json!(1.0), &json!(false)));
        assert_eq!(r["colors"][1], json!({ "color": "blue", "hex": "#0000ff", "percent": 75.0 }));
        assert_eq!(r["steps"][1], json!({ "percent": 100.0, "hex": "#0000ff", "css": "color-mix(in srgb, red, blue 100%)", "gamut_mapped": false }));
        assert_eq!(r["notes"].as_array().unwrap().len(), 2);
        let r = call(json!({ "colors": "red, blue", "space": null, "steps": null })).unwrap();
        assert_eq!((&r["hex"], &r["steps"], &r["notes"]), (&json!("#8c53a2"), &json!([]), &json!([])));
    }

    /// The limits and examples in the descriptions are those of core.
    #[test]
    fn descriptions_are_true() {
        assert!(COLORS.contains(&format!("2 to {} colors", core::MAX_COLORS)));
        assert!(COLORS.contains(&format!("At most {} characters", core::MAX_CHARS)));
        assert!(STEPS.contains(&format!("2 to {}", core::MAX_STEPS)));
        assert_eq!(call(json!({ "colors": "red 30%, blue 30%" })).unwrap()["alpha"], 0.6);
    }

    #[test]
    fn wrong_types_and_names() {
        assert!(call(json!({})).unwrap_err().contains("missing field `colors`"));
        assert!(call(json!({ "colors": "red, blue", "ratio": "2:1" })).unwrap_err().contains("unknown field `ratio`"));
        assert!(call(json!({ "colors": "red, blue", "space": "cmyk" })).unwrap_err().contains("Use one of oklab"));
        assert!(call(json!({ "colors": "red, blue", "steps": 1 })).unwrap_err().contains("from 2 to 32"));
        assert!(call(json!({ "colors": "red, blue", "steps": 2.5 })).is_err());
    }
}
