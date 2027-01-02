//! gizza-ai/ffmi-calculator: fat-free mass index and lean body mass.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_ffmi_calculator_core as core;
use serde::{Deserialize, Serialize};
use serde_json::Number;
use wafer_sdk::*;

/// Agents may send 15 instead of "15%".
#[derive(Deserialize)]
#[serde(untagged, expecting = "every parameter must be text or a number, such as \"80 kg\" or 15")]
enum Field {
    Text(String),
    Number(Number),
    Null(()),
}

impl Default for Field {
    fn default() -> Self {
        Field::Null(())
    }
}

impl Field {
    fn into_text(self) -> String {
        match self {
            Field::Text(s) => s,
            Field::Number(n) => n.to_string(),
            Field::Null(()) => String::new(),
        }
    }
}

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    weight: Field,
    #[serde(default)]
    height: Field,
    #[serde(default)]
    body_fat: Field,
    #[serde(default)]
    sex: Field,
}

#[derive(Serialize)]
struct Nearby {
    body_fat_percent: f64,
    ffmi: f64,
    normalized_ffmi: f64,
}

#[derive(Serialize)]
struct Calculated {
    ffmi: f64,
    normalized_ffmi: f64,
    normalizing_factor: f64,
    lean_mass_kg: f64,
    lean_mass_lb: f64,
    fat_mass_kg: f64,
    fat_mass_lb: f64,
    body_fat_percent: f64,
    if_body_fat_is_3_points_off: Vec<Nearby>,
}

#[derive(Serialize)]
struct Estimate {
    sex: &'static str,
    formula: String,
    lean_mass_kg: Option<f64>,
    lean_mass_lb: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    no_value_because: Option<String>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Basis {
    Calculated(Calculated),
    Estimated { lean_mass_estimates: Vec<Estimate> },
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    /// "body_fat" or "estimate".
    method: &'static str,
    #[serde(flatten)]
    basis: Basis,
    weight_kg: f64,
    height_cm: f64,
    bmi: f64,
    sex: &'static str,
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let [weight, height, body_fat, sex] = [a.weight, a.height, a.body_fat, a.sex].map(Field::into_text);
    let r = core::calculate(&core::Input { weight: &weight, height: &height, body_fat: &body_fat, sex: &sex }).map_err(SkillError::InvalidArgs)?;
    let kg = core::round2;
    let lb = |v: f64| core::round2(v / core::KG_PER_LB);
    let summary = r.summary();
    let (method, basis) = match r.basis {
        core::Basis::BodyFat(f) => (
            "body_fat",
            Basis::Calculated(Calculated {
                ffmi: kg(f.ffmi),
                normalized_ffmi: kg(f.normalized),
                normalizing_factor: core::NORMALIZING_FACTOR,
                lean_mass_kg: kg(f.lean_kg),
                lean_mass_lb: lb(f.lean_kg),
                fat_mass_kg: kg(f.fat_kg),
                fat_mass_lb: lb(f.fat_kg),
                body_fat_percent: core::tidy(f.body_fat),
                if_body_fat_is_3_points_off: f.nearby.iter().map(|n| Nearby { body_fat_percent: core::tidy(n.body_fat), ffmi: kg(n.ffmi), normalized_ffmi: kg(n.normalized) }).collect(),
            }),
        ),
        core::Basis::Estimates(all) => (
            "estimate",
            Basis::Estimated {
                lean_mass_estimates: all
                    .into_iter()
                    .map(|e| {
                        let lean = e.lean_kg.as_ref().ok().copied();
                        Estimate { sex: e.sex.key(), formula: format!("{} ({})", e.formula.name(), e.formula.year()), lean_mass_kg: lean.map(kg), lean_mass_lb: lean.map(lb), no_value_because: e.lean_kg.err() }
                    })
                    .collect(),
            },
        ),
    };
    Ok(Resp { summary, method, basis, weight_kg: kg(r.weight_kg), height_cm: kg(r.height_cm), bmi: kg(r.bmi), sex: r.sex.map_or(core::Sex::KEYS[0], core::Sex::key), notes: r.notes })
}

const WEIGHT: &str = "Body weight of an adult with its unit, kg or lb: \"80 kg\" or \"176 lb\". A number without a unit is an error. From 30 to 350 kg (67 to 771 lb). Not in stone (1 stone is 14 lb). A weight and height with a BMI under 10 or over 100 are an error. \"80,5 kg\" is read as 80.5, with a note. At most 100 characters.";
const HEIGHT: &str = "Height of an adult with its unit: \"180 cm\", \"1.80 m\", \"71 in\" or \"5 ft 11 in\" (also 5'11\"). A number without a unit is an error, and so are feet with decimals such as \"5.11 ft\", because it could mean 5 ft 11 in. From 120 to 230 cm (4 ft 0 in to 7 ft 6 in). At most 100 characters.";
const BODY_FAT: &str = "Body-fat percentage, such as \"15%\" or 15, from 2 to 70. Not a fraction: 0.15 is an error. With it the tool calculates lean mass, FFMI and normalized FFMI, as good as this figure is: at 80 kg and 180 cm, 3 points of body fat move the FFMI by about 0.7. Leave it out to get estimates of the lean mass from weight, height and sex instead, without FFMI. At most 100 characters.";
const SEX: &str = "male or female. Used for the estimates without body_fat, because the three formulas differ by sex; if it is left out, you get the estimates for both. With body_fat it changes no number, only the note about the often quoted limit of 25, which comes from male athletes.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("weight").required().describe(WEIGHT))
        .param(Param::string("height").required().describe(HEIGHT))
        .param(Param::string("body_fat").describe(BODY_FAT))
        .param(Param::enumv("sex", core::Sex::KEYS).default("unspecified").describe(SEX))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct FfmiCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/ffmi-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Calculate fat-free mass index (FFMI) and lean body mass from weight, height and body fat, or estimate lean mass without body fat",
    skill(
        description = "Fat-free mass index (FFMI) and lean body mass of an adult. With body_fat: lean mass = weight × (1 − body fat), FFMI = lean mass in kg ÷ height in m squared, normalized FFMI = FFMI + 6.3 × (1.8 − height in m), with the factor 6.3 of Kouri et al. 1995 (many websites use 6.1), and the FFMI for 3 points less and more body fat. Without body_fat: the lean mass estimated from weight, height and sex (both sexes if none is given) by the formulas of Boer (1984), James (1976) and Hume (1966), and no FFMI, because such an estimate does not see how muscular someone is. James has no value above a BMI of 42.97 for men and 36.15 for women, where that formula turns down, and no formula has a value where it would leave less than 2% body fat. Returns summary, method (body_fat or estimate), the results in kg and lb, weight_kg, height_cm, bmi, sex and notes. The often quoted FFMI limit of 25 is from one sample of 157 male athletes; the tool gives no limit for women and does not judge steroid use. Not for children, diagnosis or drug doses. It does not measure body fat: body-fat-calc estimates that from a tape measure.",
        parameters = schema_json()
    ),
)]
impl FfmiCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "ffmi-calculator", run) {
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
                "weight": { "type": "string", "description": WEIGHT },
                "height": { "type": "string", "description": HEIGHT },
                "body_fat": { "type": "string", "description": BODY_FAT },
                "sex": { "type": "string", "enum": ["unspecified", "male", "female"], "default": "unspecified", "description": SEX }
            },
            "required": ["weight", "height"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(WEIGHT.contains(&format!("BMI under {} or over {}", core::BMI.min, core::BMI.max)));
        for (text, range, unit) in [(WEIGHT, core::WEIGHT, " kg"), (HEIGHT, core::HEIGHT, " cm"), (BODY_FAT, core::BODY_FAT, "")] {
            assert!(text.to_lowercase().contains(&format!("from {} to {}{unit}", range.min, range.max)), "{text}");
            assert!(text.contains(&format!("At most {} characters", core::MAX_CHARS)));
        }
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "ffmi-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// Expected values: see the sources in core/src/tests.rs.
    #[test]
    fn response() {
        let r = call(json!({ "weight": "90 kg", "height": "190 cm", "body_fat": 12 })).unwrap();
        assert_eq!((&r["ffmi"], &r["normalized_ffmi"], &r["lean_mass_kg"], &r["method"]), (&json!(21.94), &json!(21.31), &json!(79.2), &json!("body_fat")));
        assert!(r.get("lean_mass_estimates").is_none());
        let r = call(json!({ "weight": "80 kg", "height": "180 cm", "body_fat": null, "sex": "male" })).unwrap();
        let all: Vec<&Value> = r["lean_mass_estimates"].as_array().unwrap().iter().map(|e| &e["lean_mass_kg"]).collect();
        assert_eq!(all, [&json!(61.42), &json!(62.72), &json!(57.79)]);
        assert!(r.get("ffmi").is_none());
        let r = call(json!({ "weight": "80 kg", "height": "180 cm" })).unwrap();
        let all: Vec<&Value> = r["lean_mass_estimates"].as_array().unwrap().iter().map(|e| &e["sex"]).collect();
        assert_eq!(all, ["male", "male", "male", "female", "female", "female"]);
        let r = call(json!({ "weight": "150 kg", "height": "180 cm", "sex": "male" })).unwrap();
        assert_eq!(r["lean_mass_estimates"][1]["lean_mass_kg"], Value::Null);
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "Missing: weight"),
            (json!({ "weight": 80, "height": "180 cm", "body_fat": 15 }), "Write 80 kg or 80 lb"),
            (json!({ "weight": "80 kg", "height": "180 cm", "body_fat": 0.15 }), "write 15%"),
            (json!({ "weight": ["80 kg"], "height": "180 cm" }), "must be text or a number"),
            (json!({ "weight": "80 kg", "height": "180 cm", "age": 30 }), "unknown field `age`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
