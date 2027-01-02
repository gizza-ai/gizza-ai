//! gizza-ai/wavelength-convert: wavelength, frequency, photon energy and wavenumber of light, and
//! wavelength and frequency of sound. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_wavelength_convert_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    value: String,
    #[serde(deserialize_with = "text")]
    wave: String,
    #[serde(deserialize_with = "text")]
    refractive_index: String,
    #[serde(deserialize_with = "text")]
    wavelength_in: String,
    #[serde(deserialize_with = "text")]
    sound_speed: String,
    #[serde(deserialize_with = "text")]
    air_temperature: String,
}

/// Agents often send 1.333 instead of "1.333".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(n.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be text, such as \"500 nm\"")),
    }
}

fn run(a: Args) -> Result<core::Conversion, SkillError> {
    let input = core::Input {
        value: &a.value,
        wave: &a.wave,
        refractive_index: &a.refractive_index,
        wavelength_in: &a.wavelength_in,
        sound_speed: &a.sound_speed,
        air_temperature: &a.air_temperature,
    };
    core::convert(&input, &core::PARAMETERS).map_err(SkillError::InvalidArgs)
}

const VALUE: &str = "One number above 0 with its unit: \"500 nm\", \"600 THz\", \"2.5 eV\", \"20000 cm^-1\". The unit is required and decides what is converted. Wavelength: fm, pm, Å, nm, µm (or um), mm, cm, m, km, in, ft. Frequency: Hz to EHz. For light also photon energy (meV, eV, keV, MeV, GeV; J for one photon; kJ/mol or kcal/mol for one mole of photons) and wavenumber 1/λ (cm^-1, m^-1; not 2π/λ). Capital and small letters matter: mHz is millihertz and MHz megahertz; \"mhz\", \"mev\", \"MM\", \"NM\" and \"M\" are errors. Powers of ten: 6e14 or 6 x 10^14, from -99 to 99. \"1,500 nm\" is read as 1500 and \"1.550 nm\" as 1.55, with a note. No ranges or lists. The frequency must be from 1e-6 to 1e30 Hz for light and from 1e-6 to 1e13 Hz for sound.";
const WAVE: &str = "light: every electromagnetic wave, from radio to gamma rays. sound: only wavelength and frequency, because sound has no photon energy. No default, because 440 Hz can be either.";
const REFRACTIVE_INDEX: &str = "Only for light in a medium: its refractive index n at this wavelength, as a number from 0.9 to 100, such as \"1.333\" for water or \"1.52\" for window glass. Adds the wavelength and speed in the medium; frequency and photon energy stay the same. Leave it out for vacuum. For air (n about 1.0003) the difference matters only from the fourth digit. Not the velocity factor of a cable: enter 1 divided by it. Not used for sound, with a note.";
const WAVELENGTH_IN: &str = "Where the wavelength in value is measured, for light with a refractive_index: vacuum or medium. Then required, with no default. Light is usually named by its wavelength in vacuum: \"500 nm light in water\" is 500 nm in vacuum. Not used for a frequency, an energy, a wavenumber (always 1 divided by the wavelength in vacuum) or sound.";
const SOUND_SPEED: &str = "Only for sound; not used for light, with a note. The speed of sound in the material, with its unit: \"1540 m/s\". Units: m/s, km/s, km/h, ft/s, mph. From 10 to 50000 m/s. Use it for everything except air. Not together with air_temperature.";
const AIR_TEMPERATURE: &str = "Only for sound in air; not used for light, with a note. The temperature with its unit, \"20 °C\", \"68 °F\" or \"293.15 K\", from -60 to 100 °C. The speed is then 343.2 m/s x sqrt(T / 293.15 K), for dry air (ISO 9613-1). Humid air is up to about 0.6% faster at 30 °C. If sound_speed and air_temperature are both left out, dry air at 20 °C is used, with a note.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("value").required().describe(VALUE))
        .param(Param::enumv("wave", core::WAVES).required().describe(WAVE))
        .param(Param::string("refractive_index").describe(REFRACTIVE_INDEX))
        .param(Param::enumv("wavelength_in", core::WAVELENGTH_IN).describe(WAVELENGTH_IN))
        .param(Param::string("sound_speed").describe(SOUND_SPEED))
        .param(Param::string("air_temperature").describe(AIR_TEMPERATURE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct WavelengthConvert;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/wavelength-convert",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Convert wavelength, frequency, photon energy and wavenumber of light, and wavelength and frequency of sound",
    skill(
        description = "Convert between wavelength, frequency, photon energy (eV, J, kJ/mol) and wavenumber of light and other electromagnetic waves, or between wavelength and frequency of sound. Pass value with its unit, such as \"500 nm\", and wave: light or sound. Every other quantity comes back at once. Light: frequency_hz, vacuum_wavelength_m and _nm, photon_energy_ev, photon_energy_j, photon_energy_kj_per_mol, wavenumber_per_cm, region (such as visible light (green), named after ISO 21348:2007, which has overlapping ranges), and in_medium with the wavelength and speed there if you pass refractive_index. Sound: frequency_hz, wavelength_m, speed_m_per_s and speed_from; always tell the user which speed was used. Results have 12 significant digits and use the exact SI values of c, h, e and the Avogadro constant; do not quote more digits than the input justifies. Read notes: they say how unclear input was read. Not for the de Broglie wavelength of electrons or other particles, and not for the energy of a whole laser pulse.",
        parameters = schema_json()
    ),
)]
impl WavelengthConvert {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "wavelength-convert", run) {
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
                "value": { "type": "string", "description": VALUE },
                "wave": { "type": "string", "enum": ["light", "sound"], "description": WAVE },
                "refractive_index": { "type": "string", "description": REFRACTIVE_INDEX },
                "wavelength_in": { "type": "string", "enum": ["vacuum", "medium"], "description": WAVELENGTH_IN },
                "sound_speed": { "type": "string", "description": SOUND_SPEED },
                "air_temperature": { "type": "string", "description": AIR_TEMPERATURE }
            },
            "required": ["value", "wave"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "wavelength-convert", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// 1 m^-1 is 1.239841984e-6 eV (NIST), so 500 nm is 2.479683968 eV.
    #[test]
    fn response() {
        let r = call(json!({ "value": "500 nm", "wave": "light" })).unwrap();
        assert!((r["photon_energy_ev"].as_f64().unwrap() - 2.479683968).abs() < 2e-9);
        assert_eq!((&r["frequency_hz"], &r["wavenumber_per_cm"], &r["vacuum_wavelength_nm"]), (&json!(599584916000000.0), &json!(20000.0), &json!(500.0)));
        assert_eq!((&r["wave"], &r["input"], &r["region"], &r["notes"], r.get("in_medium")), (&json!("light"), &json!("500 nm in vacuum"), &json!("visible light (green)"), &json!([]), None));
        let r = call(json!({ "value": "440 Hz", "wave": "sound", "air_temperature": "20 °C" })).unwrap();
        assert_eq!((&r["wavelength_m"], &r["speed_m_per_s"], &r["speed_from"], r.get("photon_energy_ev")), (&json!(0.78), &json!(343.2), &json!("dry air at 20 °C"), None));
    }

    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::INDEX_RANGE, core::SPEED_RANGE, core::TEMPERATURE_RANGE), ((0.9, 100.0), (10.0, 50_000.0), (-60.0, 100.0)));
        assert_eq!((core::LIGHT_RANGE, core::SOUND_RANGE, core::MAX_EXPONENT), ((1e-6, 1e30), (1e-6, 1e13), 99));
        // Numbers instead of text.
        let r = call(json!({ "value": "500 nm", "wave": "light", "refractive_index": 1.333, "wavelength_in": "vacuum", "sound_speed": null })).unwrap();
        assert_eq!(r["in_medium"], json!({ "refractive_index": 1.333, "wavelength_m": 3.75093773443e-7, "wavelength_nm": 375.093773443, "speed_m_per_s": 224900568.642 }));
        assert_eq!(r["notes"], json!([]));
        for unit in ["fm", "pm", "Å", "nm", "µm", "um", "mm", "cm", "m", "km", "in", "ft", "Hz", "kHz", "MHz", "GHz", "THz", "PHz", "EHz", "meV", "eV", "keV", "MeV", "GeV", "kJ/mol", "kcal/mol", "cm^-1", "m^-1"] {
            assert!(call(json!({ "value": format!("5 {unit}"), "wave": "light" })).is_ok(), "{unit}");
        }
        for (body, message) in [
            (json!({ "value": 500, "wave": "light" }), "which unit does 500 have"),
            (json!({ "value": "500 nm" }), "light or sound"),
            (json!({ "value": "500 nm", "wave": "water" }), "wave must be light or sound"),
            (json!({ "value": "500 nm", "wave": "light", "refractive_index": 1.5 }), "wavelength_in: is 500 nm the wavelength in vacuum"),
            (json!({ "value": "2 eV", "wave": "sound" }), "sound has no photons"),
            (json!({ "value": ["500 nm"], "wave": "light" }), "every parameter must be text"),
            (json!({ "value": "500 nm", "wave": "light", "n": 1.5 }), "unknown field `n`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
