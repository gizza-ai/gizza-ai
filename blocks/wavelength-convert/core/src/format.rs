//! Numbers and units for people.

/// The result as JSON has 12 significant digits, which hides floating-point noise.
pub fn round(v: f64) -> f64 {
    format!("{v:.11e}").parse().unwrap_or(v)
}

/// Without zeros at the end; with a power of ten if it is very large or small.
pub fn number(v: f64, digits: usize) -> String {
    let text = format!("{v:.*e}", digits.saturating_sub(1));
    let (mantissa, power) = text.split_once('e').unwrap_or((&text, "0"));
    let power: i32 = power.parse().unwrap_or(0);
    let trim = |s: &str| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s.to_string() };
    if v == 0.0 {
        "0".into()
    } else if (-4..7).contains(&power) {
        let rounded: f64 = text.parse().unwrap_or(v);
        trim(&format!("{rounded:.*}", (digits as i32 - 1 - power).clamp(0, 20) as usize))
    } else {
        format!("{}e{power}", trim(mantissa))
    }
}

type Scale = [(f64, &'static str)];
const LENGTH: &Scale = &[(1e3, "km"), (1.0, "m"), (1e-2, "cm"), (1e-3, "mm"), (1e-6, "µm"), (1e-9, "nm"), (1e-12, "pm"), (1e-15, "fm")];
const FREQUENCY: &Scale = &[(1e18, "EHz"), (1e15, "PHz"), (1e12, "THz"), (1e9, "GHz"), (1e6, "MHz"), (1e3, "kHz"), (1.0, "Hz"), (1e-3, "mHz"), (1e-6, "µHz")];
const ELECTRONVOLT: &Scale = &[(1e15, "PeV"), (1e12, "TeV"), (1e9, "GeV"), (1e6, "MeV"), (1e3, "keV"), (1.0, "eV"), (1e-3, "meV"), (1e-6, "µeV"), (1e-9, "neV"), (1e-12, "peV")];

/// In the unit that gives a number of at least 1.
fn scaled(v: f64, digits: usize, scale: &Scale) -> String {
    let v: f64 = format!("{v:.*e}", digits.saturating_sub(1)).parse().unwrap_or(v);
    let found = scale.iter().find(|(size, _)| round(v / size) >= 1.0).or(scale.last());
    found.map_or(String::new(), |(size, unit)| format!("{} {unit}", number(v / size, digits)))
}

/// Also in nm from 1 nm to 1 mm, otherwise in m.
pub fn length(m: f64, digits: usize) -> String {
    let first = scaled(m, digits, LENGTH);
    let second = if (1e-6..1e-3).contains(&m) { format!("{} nm", number(m * 1e9, digits)) } else { format!("{} m", number(m, digits)) };
    if first == second { first } else { format!("{first} = {second}") }
}

pub fn short_length(m: f64, digits: usize) -> String {
    scaled(m, digits, LENGTH)
}

pub fn frequency(hz: f64, digits: usize) -> String {
    let (first, second) = (short_frequency(hz, digits), format!("{} Hz", number(hz, digits)));
    if first == second { first } else { format!("{first} = {second}") }
}

pub fn short_frequency(hz: f64, digits: usize) -> String {
    scaled(hz, digits, FREQUENCY)
}

pub fn electronvolts(ev: f64, digits: usize) -> String {
    scaled(ev, digits, ELECTRONVOLT)
}
