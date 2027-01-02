//! gizza-ai/datamatrix-generator: text, bytes or GS1 data as a Data Matrix ECC 200 image.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
#[cfg(target_arch = "wasm32")]
use gizza_ai_block_utils::build_media_envelope;
use gizza_ai_block_utils::{Input, Param, SkillError, SkillResultExt, ToolDescriptor};
use gizza_ai_datamatrix_generator_core::{
    generate, Options, AUTO_SIZES, CHARSETS, FORMATS, INPUT_TYPES, MAX_MODULE_SIZE, MAX_QUIET_ZONE, SIZES,
};
use serde::Deserialize;
use wafer_sdk::*;

const MAX_OUTPUT_BYTES: usize = 8 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(default)]
struct Args {
    data: String,
    input_type: String,
    charset: String,
    size: String,
    format: String,
    module_size: u32,
    quiet_zone: u32,
    dark_color: String,
    light_color: String,
}

impl Default for Args {
    fn default() -> Self {
        let o = Options::default();
        Self {
            data: String::new(),
            input_type: o.input_type,
            charset: o.charset,
            size: o.size,
            format: o.format,
            module_size: o.module_size,
            quiet_zone: o.quiet_zone,
            dark_color: o.dark_color,
            light_color: o.light_color,
        }
    }
}

fn descriptor() -> ToolDescriptor {
    const AUTO: usize = AUTO_SIZES.len();
    let sizes: [String; AUTO + SIZES.len()] = std::array::from_fn(|i| match AUTO_SIZES.get(i) {
        Some(auto) => auto.to_string(),
        None => format!("{}x{}", SIZES[i - AUTO].0, SIZES[i - AUTO].1),
    });
    ToolDescriptor::new(Input::None)
        .param(Param::string("data").required().describe(
            "What to encode, exactly as given: spaces and line breaks count, and several lines go into one symbol. Example: SN-2024-00042. For GS1 write (01)09521234543213(17)261231(10)ABC123 and set input_type gs1. At most 3116 digits, 2335 letters and digits (letters of one case) or 1556 bytes; mixed text holds less.",
        ))
        .param(Param::enumv("input_type", INPUT_TYPES).default("auto").describe(
            "How to read data. auto (default): as text, but data that looks like GS1, such as (01)..., is refused until you choose. text: as text, brackets and backslashes included. gs1: GS1 DataMatrix; brackets are not encoded, FNC1 is put at the start and where a separator is needed; Application Identifiers, lengths, characters, check digits and dates are checked, but not which identifiers must be used together; write a bracket inside a value as \\( or \\). hex: bytes such as 48 65 6C or 48656C, also for control characters.",
        ))
        .param(Param::enumv("charset", CHARSETS).default("auto").describe(
            "Only for text with characters outside ASCII. auto (default): Latin-1 without ECI if all characters exist there (é, ü, ß), otherwise UTF-8 with ECI 26. latin1: Latin-1 or an error. utf8_eci: UTF-8 with ECI 26, which states the charset, but some scanners do not support ECI. utf8: UTF-8 without ECI; scanners that follow the standard read it as Latin-1. The result says which was written.",
        ))
        .param(Param::enumv("size", sizes.each_ref().map(String::as_str)).default("square").describe(
            "Symbol size. square (default): the smallest square that fits. rectangle: the smallest rectangle that fits, up to 16x48 (98 digits, 72 letters or 47 bytes). smallest: the one of both with the smaller area. Or a fixed size as rows x columns, such as 16x16 or 8x18; if the data does not fit, the error names the size needed. Some scanners expect another form of 144x144 than the one in ISO/IEC 16022 that is used here.",
        ))
        .param(Param::enumv("format", FORMATS).default("svg").describe("Image format: svg (default, sharp at any print size) or png."))
        .param(Param::integer("module_size").default(10).min(1.0).max(f64::from(MAX_MODULE_SIZE)).describe(
            "Width of one module (the smallest square) in pixels, 1 to 40, default 10. Use at least 4 to 5 printer dots per module.",
        ))
        .param(Param::integer("quiet_zone").default(2).min(0.0).max(f64::from(MAX_QUIET_ZONE)).describe(
            "Empty margin on all sides in modules, 0 to 10, default 2. The standard requires at least 1.",
        ))
        .param(Param::string("dark_color").default("#000000").describe("Colour of the modules as #rgb or #rrggbb, default #000000. Keep it much darker than the background."))
        .param(Param::string("light_color").default("#ffffff").describe("Colour of the background as #rgb or #rrggbb, or transparent. Default #ffffff."))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/datamatrix-generator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Make a Data Matrix (ECC 200) barcode as SVG or PNG from text, bytes or GS1 data",
    skill(
        description = "Make one Data Matrix ECC 200 barcode (ISO/IEC 16022), the small square or rectangular 2D code on electronics, parts, medicine and industrial labels, as an SVG or PNG image. Encodes text, hex bytes or GS1 element strings such as (01)09521234543213(10)ABC123 as GS1 DataMatrix. Picks the smallest symbol or uses a fixed size from 10x10 to 144x144 or 8x18 to 16x48. Returns the image and says the symbol size, what was written and in which charset, the encodation schemes used, and the capacity left. Not for QR codes, 1D barcodes, rectangular extension (DMRE) sizes or structured append.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run(&body) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn run(body: &[u8]) -> Result<Vec<u8>, SkillError> {
    let a: Args = serde_json::from_slice(body).invalid_args("datamatrix-generator")?;
    let options = Options {
        input_type: a.input_type,
        charset: a.charset,
        size: a.size,
        format: a.format,
        module_size: a.module_size,
        quiet_zone: a.quiet_zone,
        dark_color: a.dark_color,
        light_color: a.light_color,
    };
    let o = generate(&a.data, &options).map_err(SkillError::InvalidArgs)?;
    build_media_envelope(&o.image, o.mime, o.filename.to_string(), o.report, MAX_OUTPUT_BYTES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_matches_the_defaults_and_limits_of_the_core() {
        let s: serde_json::Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(s["required"], serde_json::json!(["data"]));
        assert_eq!(s["additionalProperties"], false);
        let p = &s["properties"];
        let o = Options::default();
        for (name, want) in [
            ("input_type", serde_json::json!(o.input_type)),
            ("charset", serde_json::json!(o.charset)),
            ("size", serde_json::json!(o.size)),
            ("format", serde_json::json!(o.format)),
            ("module_size", serde_json::json!(o.module_size)),
            ("quiet_zone", serde_json::json!(o.quiet_zone)),
            ("dark_color", serde_json::json!(o.dark_color)),
            ("light_color", serde_json::json!(o.light_color)),
        ] {
            assert_eq!(p[name]["default"], want, "{name}");
        }
        assert_eq!(p["size"]["enum"].as_array().unwrap().len(), 33);
        assert_eq!(p["module_size"]["maximum"], 40);
        assert_eq!(p["quiet_zone"]["maximum"], 10);
        assert!(p.as_object().unwrap().values().all(|v| v["description"].as_str().is_some_and(|d| !d.is_empty())));
    }
}
