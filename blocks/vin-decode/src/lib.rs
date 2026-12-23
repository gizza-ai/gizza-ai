//! gizza-ai/vin-decode — decode a vehicle VIN offline. Thin wrapper: the chat
//! schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_vin_decode_core::{decode, year_from_unix, Decoded};
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    vin: String,
}

#[derive(Serialize)]
struct Resp {
    vin: String,
    model_year: Option<u16>,
    /// certain | likely | ambiguous | unconfirmed | none
    model_year_status: &'static str,
    model_year_candidates: Vec<u16>,
    model_year_note: String,
    region: Option<&'static str>,
    country: Option<&'static str>,
    makes: Vec<&'static str>,
    manufacturer: Option<&'static str>,
    vehicle_type: Option<&'static str>,
    check_digit_valid: bool,
    check_digit: char,
    expected_check_digit: char,
    check_digit_note: String,
    wmi: String,
    vds: String,
    vis: String,
    plant_code: char,
    serial_number: String,
    notes: Vec<String>,
}

impl From<Decoded> for Resp {
    fn from(d: Decoded) -> Self {
        Resp {
            vin: d.vin,
            model_year: d.model_year,
            model_year_status: d.model_year_status.as_str(),
            model_year_candidates: d.model_year_candidates,
            model_year_note: d.model_year_note,
            region: d.region,
            country: d.country,
            makes: d.makes,
            manufacturer: d.manufacturer,
            vehicle_type: d.vehicle_type,
            check_digit_valid: d.check_digit_valid,
            check_digit: d.check_digit,
            expected_check_digit: d.expected_check_digit,
            check_digit_note: d.check_digit_note,
            wmi: d.wmi,
            vds: d.vds,
            vis: d.vis,
            plant_code: d.plant_code,
            serial_number: d.serial_number,
            notes: d.notes,
        }
    }
}

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None).param(
        Param::string("vin")
            .required()
            .describe("One 17-character VIN, e.g. \"1HGCM82633A004352\". Lower case, spaces, hyphens, asterisks and a leading \"VIN:\", \"VIN number\" or \"VIN no.\" are accepted; at most 100 characters in total. The letters I, O and Q never occur in a VIN and are rejected with a suggested correction. Partial VINs, several VINs at once and the shorter numbers used before 1981 are not supported."),
    )
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

fn current_year() -> u16 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| year_from_unix(d.as_secs()))
}

#[cfg(target_arch = "wasm32")]
struct VinDecode;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/vin-decode",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Decode a VIN into model year, country, manufacturer and check-digit validity",
    skill(
        description = "Decode a 17-character vehicle identification number (VIN) offline into model year, country, make, manufacturer, vehicle type, plant code and serial number, and check its check digit (49 CFR 565.15). Year codes repeat every 30 years: model_year is set only when model_year_status is \"certain\" or \"likely\"; otherwise it is null and model_year_candidates lists the possible years, with the reason in model_year_note. That is common for heavy vehicles, and for cars with a manufacturer code from outside North America, because only US rules say which 30-year period is meant. A failed check digit means a probable typo for vehicles sold in the US, Canada or China; many makers elsewhere do not use one. The country is where the manufacturer code is registered, which can differ from where the vehicle was built. Years later than next year are left out. The built-in table has about 2,100 manufacturer codes, most complete for the US market. manufacturer is the company that builds the vehicles, mostly under its present name (a 1990s Dodge shows FCA US LLC), and null when a code is missing; makes has several entries when makes share a code and the VIN does not say which it is. It does not return model, trim, engine, recalls, owner or accident history.",
        parameters = schema_json()
    ),
)]
impl VinDecode {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "vin-decode", |a: Args| {
            decode(&a.vin, current_year()).map(Resp::from).map_err(SkillError::InvalidArgs)
        }) {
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
        let authored: serde_json::Value = serde_json::from_str(
            r#"{
                "type": "object",
                "properties": {
                    "vin": { "type": "string", "description": "One 17-character VIN, e.g. \"1HGCM82633A004352\". Lower case, spaces, hyphens, asterisks and a leading \"VIN:\", \"VIN number\" or \"VIN no.\" are accepted; at most 100 characters in total. The letters I, O and Q never occur in a VIN and are rejected with a suggested correction. Partial VINs, several VINs at once and the shorter numbers used before 1981 are not supported." }
                },
                "required": ["vin"],
                "additionalProperties": false
            }"#,
        )
        .unwrap();
        let derived: serde_json::Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    /// The published schema has additionalProperties: false (JSON Schema: other keys are invalid).
    #[test]
    fn unknown_keys_are_rejected() {
        let call = |body: &str| {
            run_skill(body.as_bytes(), "vin-decode", |a: Args| {
                decode(&a.vin, 2026).map(Resp::from).map_err(SkillError::InvalidArgs)
            })
        };
        assert!(call(r#"{"vin":"1HGCM82633A004352"}"#).is_ok());
        let e = call(r#"{"vin":"1HGCM82633A004352","x":1}"#).unwrap_err();
        assert!(matches!(e, SkillError::InvalidArgs(_)));
        assert!(e.to_string().contains("unknown field `x`"), "{e}");
    }

    #[test]
    fn response_has_null_year_when_undecided() {
        let r = Resp::from(decode("1XKYDP9XXGJ000001", 2026).unwrap());
        let v = serde_json::to_value(r).unwrap();
        assert!(v["model_year"].is_null());
        assert_eq!(v["model_year_status"], "ambiguous");
        assert_eq!(v["model_year_candidates"], serde_json::json!([1986, 2016]));
        assert_eq!(v["check_digit"], "X");
    }
}
