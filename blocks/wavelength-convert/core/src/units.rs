//! The units of a value. SI symbols differ only by case in several places (mHz and MHz, pm and
//! Pm), so another case is accepted only if no other unit has the same letters.

use Kind::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Wavelength,
    Frequency,
    Energy,
    Wavenumber,
}

pub struct Unit {
    pub symbol: &'static str,
    pub kind: Kind,
    /// To m, Hz, J per photon or 1/m.
    pub factor: f64,
}

const fn unit(symbol: &'static str, kind: Kind, factor: f64) -> Unit {
    Unit { symbol, kind, factor }
}

const EV: f64 = crate::E;
const MOL: f64 = crate::N_A;

pub const UNITS: [Unit; 45] = [
    unit("fm", Wavelength, 1e-15),
    unit("pm", Wavelength, 1e-12),
    unit("Å", Wavelength, 1e-10),
    unit("nm", Wavelength, 1e-9),
    unit("µm", Wavelength, 1e-6),
    unit("mm", Wavelength, 1e-3),
    unit("cm", Wavelength, 1e-2),
    unit("m", Wavelength, 1.0),
    unit("km", Wavelength, 1e3),
    unit("Mm", Wavelength, 1e6),
    unit("Pm", Wavelength, 1e15),
    unit("in", Wavelength, 0.0254),
    unit("ft", Wavelength, 0.3048),
    unit("pHz", Frequency, 1e-12),
    unit("nHz", Frequency, 1e-9),
    unit("µHz", Frequency, 1e-6),
    unit("mHz", Frequency, 1e-3),
    unit("Hz", Frequency, 1.0),
    unit("kHz", Frequency, 1e3),
    unit("MHz", Frequency, 1e6),
    unit("GHz", Frequency, 1e9),
    unit("THz", Frequency, 1e12),
    unit("PHz", Frequency, 1e15),
    unit("EHz", Frequency, 1e18),
    unit("peV", Energy, 1e-12 * EV),
    unit("neV", Energy, 1e-9 * EV),
    unit("µeV", Energy, 1e-6 * EV),
    unit("meV", Energy, 1e-3 * EV),
    unit("eV", Energy, EV),
    unit("keV", Energy, 1e3 * EV),
    unit("MeV", Energy, 1e6 * EV),
    unit("GeV", Energy, 1e9 * EV),
    unit("TeV", Energy, 1e12 * EV),
    unit("PeV", Energy, 1e15 * EV),
    unit("J", Energy, 1.0),
    unit("J/mol", Energy, 1.0 / MOL),
    unit("kJ/mol", Energy, 1e3 / MOL),
    unit("kcal/mol", Energy, 4184.0 / MOL),
    unit("cm^-1", Wavenumber, 1e2),
    unit("m^-1", Wavenumber, 1.0),
    unit("mm^-1", Wavenumber, 1e3),
    unit("µm^-1", Wavenumber, 1e6),
    unit("nm^-1", Wavenumber, 1e9),
    unit("s^-1", Frequency, 1.0),
    unit("Å^-1", Wavenumber, 1e10),
];

/// Listed in messages.
pub const SUPPORTED: &str = "fm, pm, Å, nm, µm, mm, cm, m, km, in, ft; Hz, kHz, MHz, GHz, THz, PHz, EHz; meV, eV, keV, MeV, GeV, J, kJ/mol, kcal/mol; cm^-1, m^-1";

const PREFIXES: [(&str, &str); 13] = [
    ("femto", "f"), ("pico", "p"), ("nano", "n"), ("micro", "µ"), ("milli", "m"), ("centi", "c"), ("kilo", "k"),
    ("mega", "M"), ("giga", "G"), ("tera", "T"), ("peta", "P"), ("exa", "E"), ("", ""),
];
const NAMES: [(&str, &str); 19] = [
    ("metres", "m"), ("meters", "m"), ("metre", "m"), ("meter", "m"), ("hertz", "Hz"), ("electronvolts", "eV"), ("electronvolt", "eV"),
    ("joules/mol", "J/mol"), ("joule/mol", "J/mol"), ("joules", "J"), ("joule", "J"), ("angstroms", "Å"), ("angstrom", "Å"), ("ångströms", "Å"), ("ångström", "Å"),
    ("microns", "µm"), ("micron", "µm"), ("inches", "in"), ("feet", "ft"),
];

/// "nanometers" to "nm".
fn spelled_out(lower: &str) -> Option<String> {
    match lower {
        "inch" => return Some("in".into()),
        "foot" => return Some("ft".into()),
        _ => {}
    }
    let (base, symbol) = NAMES.iter().find_map(|(name, symbol)| Some((lower.strip_suffix(name)?, symbol)))?;
    let (_, prefix) = PREFIXES.iter().find(|(name, _)| *name == base)?;
    Some(format!("{prefix}{symbol}"))
}

/// Without spaces, brackets and multiplication signs, and with -1 for "per".
fn normal(text: &str) -> String {
    let text = text.replace(" per ", "/").replace("/mole", "/mol");
    let mut s: String = text.chars().filter(|c| !matches!(c, ' ' | '^' | '(' | ')' | '·' | '⋅' | '*')).collect();
    for start in ["1/", "/", "per", "inverse", "reciprocal"] {
        if let Some(rest) = s.strip_prefix(start) {
            s = format!("{rest}-1");
            break;
        }
    }
    if let Some(energy) = s.strip_suffix("mol-1") {
        s = format!("{energy}/mol");
    }
    match s.strip_prefix(['u', 'U']) {
        Some(rest) if !rest.is_empty() => format!("µ{rest}"),
        _ => s,
    }
}

/// `text` is from `clean` and not empty. The error is the end of a message.
pub fn find(text: &str) -> Result<&'static Unit, String> {
    let key = normal(text);
    let plain = |u: &Unit| u.symbol.replace('^', "");
    let exact = |key: &str| UNITS.iter().find(|u| plain(u) == key);
    if let Some(u) = exact(&key) {
        return Ok(u);
    }
    let lower = key.to_lowercase();
    let (name, inverse) = match lower.strip_suffix("-1") {
        Some(name) => (name, "-1"),
        None => (lower.as_str(), ""),
    };
    if let Some(u) = spelled_out(name).and_then(|s| exact(&format!("{s}{inverse}"))) {
        return Ok(u);
    }
    match key.as_str() {
        "A" => return exact("Å").ok_or_else(String::new),
        "NM" | "Nm" => return Err("is not clear: nm is nanometres, NM can be nautical miles and Nm is newton metres. Write nm for nanometres.".into()),
        "M" => return Err("is not clear. Write m for metres or MHz for megahertz.".into()),
        "FM" | "Fm" => return Err("is not clear. Write MHz for the frequency of a radio station, or fm for femtometres.".into()),
        _ => {}
    }
    match lower.as_str() {
        "kj" | "kcal" | "cal" => return Err("has no single reading here. Write kJ/mol or kcal/mol for one mole of photons, or J for one photon.".into()),
        "mj" | "µj" | "nj" | "pj" | "fj" | "aj" => return Err("is not a unit for one photon here. Write the energy of one photon in eV or J, such as 4e-19 J. The energy of a laser pulse is that of many photons and does not give a wavelength.".into()),
        "rad/s" | "rads-1" | "rad/m" | "rad/cm" | "radm-1" | "radcm-1" => return Err("is an angular unit. Divide the number by 2π (6.283185) and write it in Hz, m^-1 or cm^-1.".into()),
        "s" | "ms" | "µs" | "ns" | "ps" | "fs" => return Err("is a time. Enter the frequency, which is 1 divided by the period.".into()),
        "k" | "°c" | "°f" => return Err("is not one of the units here. Write numbers in full: 5k is 5000.".into()),
        "m/s" | "km/s" | "km/h" => return Err("is a speed. Enter a wavelength or a frequency here.".into()),
        _ => {}
    }
    let same: Vec<&Unit> = UNITS.iter().filter(|u| plain(u).to_lowercase() == lower && (u.kind != Wavenumber || u.symbol == "cm^-1")).collect();
    match same.as_slice() {
        [one] => Ok(one),
        [a, b, ..] => Err(format!("could be {} or {}. Capital and small letters matter here.", a.symbol, b.symbol)),
        [] if text.chars().any(|c| c.is_ascii_digit()) => Err("could not be read. Enter one number with one unit, such as 500 nm; no ranges, lists or fractions.".into()),
        [] => Err(format!("is not one of the units here: {SUPPORTED}.")),
    }
}
