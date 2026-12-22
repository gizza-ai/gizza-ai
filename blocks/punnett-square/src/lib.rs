//! gizza-ai/punnett-square: offspring of a genetic cross. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{build_media_envelope, Input, Param, SkillError, SkillResultExt, ToolDescriptor};
use gizza_ai_punnett_square_core as core;
use serde::Deserialize;
use wafer_sdk::*;

/// The largest picture, with 256 squares, is about 60 kB.
const MAX_OUTPUT_BYTES: usize = 300_000;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    parent1: String,
    parent2: String,
    #[serde(default)]
    traits: Option<String>,
    #[serde(default)]
    dominance: Option<String>,
    #[serde(default)]
    format: Option<String>,
}

const PARENT1: &str = "Genotype of one parent, with two alleles per gene and 1 to 4 genes, e.g. \"Aa\" or \"AaBb\" (a capital letter is the dominant allele). Alleles that both show: one gene letter with a capital letter for each allele, \"CRCW\" (also \"HbAHbS\"). A gene on the X chromosome: \"XHXh\" for the mother, \"XHY\" or \"XhY\" for the father; at most one such gene. ABO blood group: \"IAIA\" or \"IAi\" for A, \"IBIB\" or \"IBi\" for B, \"IAIB\" for AB, \"ii\" for O; a blood group letter alone, or AO, is rejected. Capital and small letters matter, spaces do not, and superscripts such as X^H work. + for the wild type is not supported: write Ww. Gametes such as ABab are rejected: write AaBb. Genes are assumed to be inherited independently; linked genes, epistasis, genotypes that do not survive and genes on the Y chromosome are not calculated. At most 100 characters.";
const PARENT2: &str = "Genotype of the other parent, with the same genes and letters as parent1, e.g. \"aabb\" for \"AaBb\". The genes can be in another order. For a gene on the X chromosome one parent must be the mother (two X) and the other the father (X and Y), in either order. At most 100 characters.";
const TRAITS: &str = "Optional names for the phenotypes: an allele, = and a name, separated by commas, e.g. \"B=black, b=brown\" or \"XH=healthy, Xh=hemophilia\". To give a mixed genotype its own look, name it with both letters: \"RR=red, Rr=pink, rr=white\" or \"CR=red, CRCW=pink, CW=white\"; this also works for one gene of several. Genotypes with the same name count as one phenotype. Without names, A_ means AA or Aa. Blood groups are named automatically and cannot be renamed. At most 1000 characters, 40 per name.";
const DOMINANCE: &str = "auto (default): Aa looks like AA unless traits names Aa; in CRCW both alleles show. complete: Aa looks like AA; an error for genotypes such as CRCW, which do not say which allele is dominant. incomplete or codominant: Aa differs from AA and aa for every gene; both give the same numbers. ABO blood groups always follow their own rule.";
const FORMAT: &str = "Format of the text: text (default, aligned columns), markdown, or csv (phenotypes and genotypes with counts and percentages, without the square and the ratios). The SVG picture is the same for all of them; it uses colors for up to 8 phenotypes.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("parent1").required().describe(PARENT1))
        .param(Param::string("parent2").required().describe(PARENT2))
        .param(Param::string("traits").describe(TRAITS))
        .param(Param::enumv("dominance", ["auto", "complete", "incomplete", "codominant"]).default("auto").describe(DOMINANCE))
        .param(Param::enumv("format", ["text", "markdown", "csv"]).default("text").describe(FORMAT))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

fn run(body: &[u8]) -> Result<Vec<u8>, SkillError> {
    let a: Args = serde_json::from_slice(body).invalid_args("punnett-square")?;
    let text = |v: &Option<String>| v.clone().unwrap_or_default();
    let calculate = || {
        let format = core::format(&text(&a.format))?;
        let cross = core::cross(&a.parent1, &a.parent2, core::dominance(&text(&a.dominance))?, &text(&a.traits))?;
        Ok((cross.svg(), cross.report(format)))
    };
    let (svg, report) = calculate().map_err(SkillError::InvalidArgs)?;
    build_media_envelope(svg.as_bytes(), "image/svg+xml", "punnett-square.svg".into(), report, MAX_OUTPUT_BYTES)
}

#[cfg(target_arch = "wasm32")]
struct PunnettSquare;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/punnett-square",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Make a Punnett square with genotype and phenotype ratios for 1 to 4 genes",
    skill(
        description = "Make the Punnett square for a genetic cross of two parents with 1 to 4 genes. Handles complete, incomplete and codominant inheritance, one gene on the X chromosome, and ABO blood groups. Returns text with the phenotype and genotype ratios, the exact chance of each phenotype and genotype (for an X-linked gene also within daughters and within sons), and the square, plus an SVG picture of it. Genes are assumed to be inherited independently: linked genes, epistasis, lethal genotypes and genes on the Y chromosome are not calculated. If only a phenotype is known (such as tall, or blood group A), run it once for each genotype that fits. Chances are per child, not a promise for a family.",
        parameters = schema_json()
    ),
)]
impl PunnettSquare {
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
                "parent1": { "type": "string", "description": PARENT1 },
                "parent2": { "type": "string", "description": PARENT2 },
                "traits": { "type": "string", "description": TRAITS },
                "dominance": { "type": "string", "enum": ["auto", "complete", "incomplete", "codominant"], "default": "auto", "description": DOMINANCE },
                "format": { "type": "string", "enum": ["text", "markdown", "csv"], "default": "text", "description": FORMAT }
            },
            "required": ["parent1", "parent2"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run(body.to_string().as_bytes()).map_err(|e| e.to_string())?;
        Ok(serde_json::from_slice(&bytes).unwrap())
    }

    /// The limits and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(PARENT1.contains(&format!("1 to {} genes", core::MAX_GENES)));
        assert!(PARENT1.contains(&format!("At most {} characters", core::MAX_GENOTYPE_CHARS)));
        assert!(PARENT2.contains(&format!("At most {} characters", core::MAX_GENOTYPE_CHARS)));
        assert!(TRAITS.contains(&format!("At most {} characters, {} per name", core::MAX_TRAITS_CHARS, core::MAX_TRAIT_NAME)));
        for (a, b, traits) in [
            ("AaBb", "aabb", ""),
            ("HbAHbS", "HbAHbA", ""),
            ("X^HX^h", "XhY", "XH=healthy, Xh=hemophilia"),
            ("Bb", "Bb", "B=black, b=brown"),
            ("Rr", "rr", "RR=red, Rr=pink, rr=white"),
            ("CRCW", "CRCW", "CR=red, CRCW=pink, CW=white"),
            ("IAIA", "ii", ""),
            ("IBIB", "IAIB", ""),
        ] {
            assert!(PARENT1.contains(a) || a == "Bb" || a == "Rr" || a == "X^HX^h", "{a}");
            call(json!({ "parent1": a, "parent2": b, "traits": traits })).unwrap();
        }
        for (rejected, fix) in [("ABab", "AaBb"), ("AO", "IAi"), ("w+w", "Ww")] {
            assert!(call(json!({ "parent1": rejected, "parent2": "Aa" })).unwrap_err().contains(fix));
        }
    }

    #[test]
    fn response_shape_and_errors() {
        // OpenStax Biology 2e, 12.2: Yy x Yy gives 3 yellow to 1 green.
        let r = call(json!({ "parent1": "Yy", "parent2": "Yy", "traits": "Y=yellow, y=green", "dominance": null })).unwrap();
        assert!(r["_for_llm"].as_str().unwrap().starts_with("Yy × Yy\nPhenotype ratio: 3:1\nGenotype ratio: 1:2:1\n"));
        assert_eq!((&r["_for_ui"]["mime"], &r["_for_ui"]["filename"]), (&json!("image/svg+xml"), &json!("punnett-square.svg")));
        assert!(call(json!({ "parent1": "Yy" })).unwrap_err().contains("missing field `parent2`"));
        assert!(call(json!({ "parent1": "Yy", "parent2": "Yy", "mother": "Yy" })).unwrap_err().contains("unknown field `mother`"));
        let name = "\u{767d}".repeat(core::MAX_TRAIT_NAME);
        assert!(call(json!({ "parent1": "AaXHXhBbCc", "parent2": "AaXHYBbCc", "traits": format!("A={name}, B={name}, C={name}"), "format": "csv" })).is_ok());
    }
}
