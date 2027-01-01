//! Wavelength, frequency, photon energy and wavenumber of light, and wavelength and frequency of
//! sound.
mod format;
mod number;
mod regions;
#[cfg(test)]
mod tests;
mod units;

use format::{electronvolts, frequency, length, number, round, short_frequency, short_length};
pub use number::{MAX_CHARS, MAX_EXPONENT};
use number::{clean, read, shorten};
pub use regions::SOURCE;
use serde::Serialize;
use units::Kind;

// Exact in the SI since 2019; https://physics.nist.gov/cuu/Constants/
/// Speed of light in vacuum, m/s.
pub const C: f64 = 299_792_458.0;
/// Planck constant, J s.
pub const H: f64 = 6.626_070_15e-34;
/// Elementary charge, C. Also the number of joules in an electronvolt.
pub const E: f64 = 1.602_176_634e-19;
/// Avogadro constant, 1/mol.
pub const N_A: f64 = 6.022_140_76e23;

pub const WAVES: [&str; 2] = ["light", "sound"];
pub const WAVELENGTH_IN: [&str; 2] = ["vacuum", "medium"];
pub const INDEX_RANGE: (f64, f64) = (0.9, 100.0);
/// m/s
pub const SPEED_RANGE: (f64, f64) = (10.0, 50_000.0);
/// °C
pub const TEMPERATURE_RANGE: (f64, f64) = (-60.0, 100.0);
/// Hz
pub const LIGHT_RANGE: (f64, f64) = (1e-6, 1e30);
/// Hz
pub const SOUND_RANGE: (f64, f64) = (1e-6, 1e13);

/// Every field as it was typed; empty if it was left out.
#[derive(Clone, Copy, Default)]
pub struct Input<'a> {
    pub value: &'a str,
    pub wave: &'a str,
    pub refractive_index: &'a str,
    pub wavelength_in: &'a str,
    pub sound_speed: &'a str,
    pub air_temperature: &'a str,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Medium {
    pub refractive_index: f64,
    pub wavelength_m: f64,
    pub wavelength_nm: f64,
    /// Phase velocity.
    pub speed_m_per_s: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Light {
    pub frequency_hz: f64,
    pub vacuum_wavelength_m: f64,
    pub vacuum_wavelength_nm: f64,
    pub photon_energy_ev: f64,
    pub photon_energy_j: f64,
    pub photon_energy_kj_per_mol: f64,
    /// 1 / vacuum wavelength.
    pub wavenumber_per_cm: f64,
    pub region: String,
    pub region_source: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_medium: Option<Medium>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Sound {
    pub frequency_hz: f64,
    pub wavelength_m: f64,
    pub speed_m_per_s: f64,
    /// Where the speed comes from.
    pub speed_from: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Values {
    Light(Light),
    Sound(Sound),
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Conversion {
    pub summary: String,
    pub wave: &'static str,
    /// The value as it was read.
    pub input: String,
    #[serde(flatten)]
    pub values: Values,
    pub notes: Vec<String>,
}

/// What the fields are called where the result is shown, in the order of `Input`.
pub type Names = [&'static str; 6];
const FIELDS: Names = ["value", "wave", "refractive_index", "wavelength_in", "sound_speed", "air_temperature"];
/// The names of the parameters.
pub const PARAMETERS: Names = FIELDS;

pub fn convert(input: &Input, names: &Names) -> Result<Conversion, String> {
    let named = |text: String| FIELDS.iter().zip(names).fold(text, |t, (field, name)| t.replace(&format!("<{field}>"), name));
    let mut result = calculate(input).map_err(named)?;
    result.notes = result.notes.into_iter().map(named).collect();
    Ok(result)
}

fn choice(field: &str, text: &str, options: &[&'static str]) -> Result<Option<&'static str>, String> {
    let text = text.trim().to_lowercase();
    if text.is_empty() {
        return Ok(None);
    }
    options.iter().copied().find(|o| *o == text).map(Some).ok_or_else(|| format!("{field} must be {}.", options.join(" or ")))
}

fn in_range(hz: f64, (min, max): (f64, f64), shown: &str) -> Result<(), String> {
    // The limits themselves are possible in every unit.
    if !(min..=max).contains(&round(hz)) {
        return Err(format!("<value>: \"{shown}\" is outside the limits. The frequency must be from {} to {} Hz, and this is {} Hz. Check the unit and the power of ten.", number(min, 3), number(max, 3), number(hz, 3)));
    }
    Ok(())
}

fn calculate(input: &Input) -> Result<Conversion, String> {
    let mut notes = Vec::new();
    let wave = choice("<wave>", input.wave, &WAVES)?.ok_or("<wave>: is this light or sound? Choose light for every electromagnetic wave, from radio to gamma rays, or sound.")?;
    let light = wave == "light";
    let text = clean("<value>", input.value)?;
    let shown = shorten(input.value.trim());
    let examples = if light { "500 nm, 600 THz, 2.5 eV or 20000 cm^-1" } else { "440 Hz or 0.78 m" };
    if text.is_empty() {
        return Err(format!("Missing: <value>. Enter a number with its unit, such as {examples}."));
    }
    let (value, unit) = read("<value>", &shown, &text, false, &mut notes)?;
    if unit.trim().is_empty() {
        return Err(format!("<value>: which unit does {shown} have? Write it after the number, such as {examples}."));
    }
    let unit = units::find(unit.trim()).map_err(|e| format!("<value>: the unit in \"{shown}\" {e}"))?;
    if value <= 0.0 {
        return Err(format!("<value> must be above 0, not {shown}."));
    }
    // 15 digits: every decimal number that a 64-bit float can hold comes back as it was typed.
    let given = format!("{} {}", number(value, 15), unit.symbol);
    match unit.symbol {
        "Å" if !text.contains('Å') && text.ends_with('A') => notes.push("<value>: A was read as Å (ångström, 0.1 nm).".into()),
        "mHz" if !text.to_lowercase().contains("milli") => notes.push("<value>: mHz was read as millihertz. Megahertz is MHz.".into()),
        "Mm" if !text.to_lowercase().contains("mega") => notes.push("<value>: Mm was read as megametres (1000 km). Millimetres are mm.".into()),
        "meV" if !text.to_lowercase().contains("milli") => notes.push("<value>: meV was read as millielectronvolts. Megaelectronvolts are MeV.".into()),
        s if unit.kind == Kind::Wavenumber && s != "cm^-1" => notes.push("<value>: the wavenumber was read as 1/λ, not as 2π/λ. For 2π/λ, divide the number by 6.283185.".into()),
        _ => {}
    }
    let si = value * unit.factor;
    let blank = |text: &str| text.trim().is_empty();

    if !light {
        if !blank(input.refractive_index) {
            notes.push("<refractive_index> was not used, because it is only for light.".into());
        }
        let (speed, speed_from) = speed_of_sound(input, &mut notes)?;
        let hz = match unit.kind {
            Kind::Frequency => si,
            Kind::Wavelength => speed / si,
            Kind::Energy => return Err(format!("<value>: \"{shown}\" is a photon energy, and sound has no photons. Enter a frequency or a wavelength, or choose light in <wave>.")),
            Kind::Wavenumber => return Err(format!("<value>: \"{shown}\" is a wavenumber, which is only converted for light. Enter a frequency or a wavelength for sound.")),
        };
        in_range(hz, SOUND_RANGE, &shown)?;
        if hz > 1e9 {
            notes.push("Sound above 1 GHz is very unusual. Check the unit, or choose light in <wave>.".into());
        }
        let m = speed / hz;
        let of = format!("sound at {} m/s", number(speed, 5));
        let summary = if unit.kind == Kind::Frequency {
            format!("{given}, {of}: the wavelength is {}.", short_length(m, 5))
        } else {
            format!("{given}, {of}: the frequency is {}.", short_frequency(hz, 5))
        };
        let values = Values::Sound(Sound { frequency_hz: round(hz), wavelength_m: round(m), speed_m_per_s: round(speed), speed_from });
        return Ok(Conversion { summary, wave, input: given, values, notes });
    }

    for (field, text) in [("<sound_speed>", input.sound_speed), ("<air_temperature>", input.air_temperature)] {
        if !blank(text) {
            notes.push(format!("{field} was not used, because it is only for sound. For sound, choose it in <wave>."));
        }
    }
    // An index of 1 is the vacuum.
    let index = refractive_index(input.refractive_index, &mut notes)?.filter(|n| *n != 1.0);
    let measured = choice("<wavelength_in>", input.wavelength_in, &WAVELENGTH_IN)?;
    let mut reading = "";
    let vacuum = match unit.kind {
        Kind::Wavelength => match (index, measured) {
            (None, Some("medium")) if blank(input.refractive_index) => return Err("Missing: <refractive_index>. It is needed for a wavelength in a medium.".into()),
            (None, _) => {
                reading = " in vacuum";
                si
            }
            (Some(n), None) => {
                return Err(format!("<wavelength_in>: is {given} the wavelength in vacuum or inside the medium with n = {}? Choose vacuum or medium. Light is usually named by its wavelength in vacuum.", number(n, 15)));
            }
            (Some(n), Some("medium")) => {
                reading = " in the medium";
                si * n
            }
            (Some(_), Some(_)) => {
                reading = " in vacuum";
                si
            }
        },
        _ if measured == Some("medium") && unit.kind == Kind::Wavenumber => {
            notes.push("<value>: the wavenumber was read as that in vacuum. <wavelength_in> is only used for a wavelength.".into());
            1.0 / si
        }
        Kind::Frequency => C / si,
        Kind::Energy => H * C / si,
        Kind::Wavenumber => 1.0 / si,
    };
    let hz = if unit.kind == Kind::Frequency { si } else { C / vacuum };
    in_range(hz, LIGHT_RANGE, &shown)?;
    if unit.kind == Kind::Frequency && (20.0..=20_000.0).contains(&hz) {
        notes.push(format!("{given} was read as an electromagnetic wave. For a sound that can be heard, choose sound in <wave>."));
    }
    let joules = H * hz;
    let values = Light {
        frequency_hz: round(hz),
        vacuum_wavelength_m: round(vacuum),
        vacuum_wavelength_nm: round(vacuum * 1e9),
        photon_energy_ev: round(joules / E),
        photon_energy_j: round(joules),
        photon_energy_kj_per_mol: round(joules * N_A / 1e3),
        wavenumber_per_cm: round(1.0 / vacuum / 1e2),
        region: regions::name(round(vacuum * 1e9)),
        region_source: SOURCE,
        in_medium: index.map(|n| Medium { refractive_index: n, wavelength_m: round(vacuum / n), wavelength_nm: round(vacuum * 1e9 / n), speed_m_per_s: round(C / n) }),
    };
    let mut parts = Vec::new();
    if reading != " in vacuum" {
        parts.push(format!("{} in vacuum", short_length(vacuum, 7)));
    }
    if let Some(m) = values.in_medium.as_ref().filter(|_| reading != " in the medium") {
        parts.push(format!("{} in the medium", short_length(m.wavelength_m, 7)));
    }
    if unit.kind != Kind::Frequency {
        parts.push(short_frequency(hz, 7));
    }
    if unit.kind != Kind::Energy {
        parts.push(format!("{} per photon", electronvolts(values.photon_energy_ev, 7)));
    }
    let summary = format!("{given}{reading} is {}: {}.", parts.join(", "), values.region);
    Ok(Conversion { summary, wave, input: format!("{given}{reading}"), values: Values::Light(values), notes })
}

/// None: vacuum.
fn refractive_index(text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let field = "<refractive_index>";
    let shown = shorten(text.trim());
    let text = clean(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let (n, rest) = read(field, &shown, &text, true, notes)?;
    if !rest.trim().is_empty() {
        return Err(format!("{field}: \"{shown}\" could not be read. Enter only the number, such as 1.333 for water."));
    }
    let (min, max) = INDEX_RANGE;
    let as_factor = |n: f64| number(1.0 / n, 5);
    if !(min..=max).contains(&n) {
        let hint = if n > 0.0 && n < min { format!(" If {shown} is the velocity factor of a cable, enter 1/{shown} = {}.", as_factor(n)) } else { String::new() };
        return Err(format!("{field} must be from {min} to {max}, not {shown}.{hint}"));
    }
    if n < 1.0 {
        notes.push(format!("An index below 1 is right for X-rays, but not for visible light in glass or water. If {shown} is the velocity factor of a cable, enter {} instead.", as_factor(n)));
    }
    Ok(Some(n))
}

/// In m/s, and where it comes from.
fn speed_of_sound(input: &Input, notes: &mut Vec<String>) -> Result<(f64, String), String> {
    let speed = clean("<sound_speed>", input.sound_speed)?;
    let temperature = clean("<air_temperature>", input.air_temperature)?;
    match (speed.is_empty(), temperature.is_empty()) {
        (false, false) => Err("Enter <sound_speed> or <air_temperature>, not both: the temperature is only used to calculate the speed in air.".into()),
        (false, true) => {
            let field = "<sound_speed>";
            let shown = shorten(input.sound_speed.trim());
            let (v, unit) = read(field, &shown, &speed, false, notes)?;
            let unit: String = unit.to_lowercase().replace(" per ", "/").chars().filter(|c| !matches!(c, ' ' | '^' | '·' | '⋅')).collect();
            let factor = match unit.as_str() {
                "m/s" | "ms-1" | "meters/second" | "metres/second" => 1.0,
                "km/s" | "kms-1" => 1e3,
                "km/h" | "kmh" | "kph" | "kmh-1" => 1.0 / 3.6,
                "ft/s" | "fps" | "fts-1" | "feet/second" => 0.3048,
                "mph" | "mi/h" | "miles/hour" => 0.44704,
                "" => return Err(format!("{field}: which unit does {shown} have? Write it after the number, such as 343 m/s or 1125 ft/s.")),
                _ => return Err(format!("{field}: the unit in \"{shown}\" is not one of these: m/s, km/s, km/h, ft/s, mph.")),
            };
            let (min, max) = SPEED_RANGE;
            let v = round(v * factor);
            if !(min..=max).contains(&v) {
                return Err(format!("{field} must be from {min} to {max} m/s, not {shown}."));
            }
            Ok((v, "given".into()))
        }
        (true, given) => {
            let celsius = if given {
                notes.push("No speed or temperature was given, so dry air at 20 °C was used. Enter <sound_speed> for other materials: sound is much faster in water and in solids.".into());
                20.0
            } else {
                celsius(&temperature, &shorten(input.air_temperature.trim()), notes)?
            };
            // ISO 9613-1
            let v = 343.2 * ((celsius + 273.15) / 293.15).sqrt();
            Ok((v, format!("dry air at {} °C", number(celsius, 6))))
        }
    }
}

fn celsius(text: &str, shown: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let field = "<air_temperature>";
    let (v, unit) = read(field, shown, text, true, notes)?;
    let unit = unit.to_lowercase().replace(['°', 'º', ' '], "").replace("degrees", "").replace("degree", "").replace("deg", "");
    let celsius = match unit.as_str() {
        "c" | "℃" | "celsius" => v,
        "f" | "℉" | "fahrenheit" => (v - 32.0) / 1.8,
        "k" | "kelvin" | "kelvins" => v - 273.15,
        "" => return Err(format!("{field}: is {shown} in °C, °F or K? Write the unit after the number, such as 20 °C or 68 °F.")),
        _ => return Err(format!("{field}: the unit in \"{shown}\" is not one of these: °C, °F, K.")),
    };
    // Removes the noise of 293.15 K - 273.15.
    let celsius = (celsius * 1e6).round() / 1e6 + 0.0;
    let (min, max) = TEMPERATURE_RANGE;
    if !(min..=max).contains(&celsius) {
        return Err(format!("{field} must be from {min} to {max} °C, not {shown}. Outside these limits, enter <sound_speed>."));
    }
    Ok(celsius)
}

impl Conversion {
    /// For the page.
    pub fn report(&self) -> String {
        let mut rows: Vec<(&str, String)> = Vec::new();
        let mut source = String::new();
        match &self.values {
            Values::Light(l) => {
                rows.push(("Wavelength in vacuum", length(l.vacuum_wavelength_m, 7)));
                if let Some(m) = &l.in_medium {
                    rows.push(("Wavelength in medium", length(m.wavelength_m, 7)));
                }
                rows.push(("Frequency", frequency(l.frequency_hz, 7)));
                rows.push(("Photon energy", format!("{} = {} J", electronvolts(l.photon_energy_ev, 7), number(l.photon_energy_j, 7))));
                rows.push(("Energy per mole", format!("{} kJ/mol = {} kcal/mol", number(l.photon_energy_kj_per_mol, 7), number(l.photon_energy_kj_per_mol / 4.184, 7))));
                rows.push(("Wavenumber (1/λ)", format!("{} cm^-1 = {} m^-1", number(l.wavenumber_per_cm, 7), number(l.wavenumber_per_cm * 100.0, 7))));
                if let Some(m) = &l.in_medium {
                    rows.push(("Speed in medium", format!("{} m/s (n = {})", number(m.speed_m_per_s, 7), number(m.refractive_index, 15))));
                }
                rows.push(("Region", l.region.clone()));
                source = format!("\nRegion names: {}, by wavelength in vacuum.\n", l.region_source);
                if l.in_medium.is_some() {
                    source += "Frequency, photon energy and region do not change in the medium. The wavenumber is that in vacuum.\n";
                }
            }
            Values::Sound(s) => {
                rows.push(("Wavelength", length(s.wavelength_m, 5)));
                rows.push(("Frequency", frequency(s.frequency_hz, 5)));
                rows.push(("Speed of sound", format!("{} m/s ({})", number(s.speed_m_per_s, 5), s.speed_from)));
            }
        }
        let mut out = format!("{}\n\n", self.summary);
        for (name, value) in rows {
            out += &format!("{name:<22}{value}\n");
        }
        out += &source;
        if !self.notes.is_empty() {
            out += "\nPlease check:\n";
            for note in &self.notes {
                out += &format!("- {note}\n");
            }
        }
        out.trim_end().to_string()
    }
}
