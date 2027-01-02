//! Units, reference levels, and what to say about decibel units without a fixed reference.
use gizza_ai_number_text::shorten;

/// Power quantities take 10 × log10, field quantities 20 × log10.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Power,
    Field,
}

impl Kind {
    pub fn factor(self) -> f64 {
        match self {
            Kind::Power => 10.0,
            Kind::Field => 20.0,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Kind::Power => "power",
            Kind::Field => "field",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dim {
    Power,
    Voltage,
    Pressure,
    Current,
}

impl Dim {
    pub fn kind(self) -> Kind {
        if self == Dim::Power { Kind::Power } else { Kind::Field }
    }
    pub fn symbol(self) -> &'static str {
        match self {
            Dim::Power => "P",
            Dim::Voltage => "V",
            Dim::Pressure => "p",
            Dim::Current => "I",
        }
    }
    pub fn base(self) -> Linear {
        let name = match self {
            Dim::Power => "W",
            Dim::Voltage => "V",
            Dim::Pressure => "Pa",
            Dim::Current => "A",
        };
        Linear { dim: self, factor: 1.0, name: name.into() }
    }
    pub fn name(self) -> &'static str {
        match self {
            Dim::Power => "a power",
            Dim::Voltage => "a voltage",
            Dim::Pressure => "a sound pressure",
            Dim::Current => "a current",
        }
    }
}

/// A level with a fixed reference.
#[derive(Debug, PartialEq)]
pub struct Level {
    pub name: &'static str,
    pub dim: Dim,
    /// In W, V or Pa.
    pub reference: f64,
    pub reference_text: &'static str,
}

/// √0.6 V: the voltage of 1 mW in 600 Ω.
const DBU: f64 = 0.774_596_669_241_483_4;

pub static DBM: Level = Level { name: "dBm", dim: Dim::Power, reference: 1e-3, reference_text: "1 mW" };
pub static DBW: Level = Level { name: "dBW", dim: Dim::Power, reference: 1.0, reference_text: "1 W" };
pub static DBV: Level = Level { name: "dBV", dim: Dim::Voltage, reference: 1.0, reference_text: "1 V" };
pub static DBU_LEVEL: Level = Level { name: "dBu", dim: Dim::Voltage, reference: DBU, reference_text: "0.774597 V" };
pub static DBMV: Level = Level { name: "dBmV", dim: Dim::Voltage, reference: 1e-3, reference_text: "1 mV" };
pub static DBUV: Level = Level { name: "dBµV", dim: Dim::Voltage, reference: 1e-6, reference_text: "1 µV" };
pub static SPL: Level = Level { name: "dB SPL", dim: Dim::Pressure, reference: 2e-5, reference_text: "20 µPa" };
pub static LEVELS: [&Level; 7] = [&DBM, &DBW, &DBV, &DBU_LEVEL, &DBMV, &DBUV, &SPL];

#[derive(Clone, Debug, PartialEq)]
pub struct Linear {
    pub dim: Dim,
    /// Size in W, V, Pa or A.
    pub factor: f64,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Unit {
    Db,
    Level(&'static Level),
    Linear(Linear),
    Ohm(f64),
    Metre(f64),
}

impl Unit {
    pub fn name(&self) -> &str {
        match self {
            Unit::Db => "dB",
            Unit::Level(l) => l.name,
            Unit::Linear(l) => &l.name,
            Unit::Ohm(_) => "Ω",
            Unit::Metre(_) => "m",
        }
    }
}

const PREFIXES: [(&str, f64); 12] = [
    ("", 1.0),
    ("f", 1e-15),
    ("p", 1e-12),
    ("n", 1e-9),
    ("µ", 1e-6),
    ("μ", 1e-6), // Greek mu
    ("u", 1e-6),
    ("m", 1e-3),
    ("k", 1e3),
    ("M", 1e6),
    ("G", 1e9),
    ("T", 1e12),
];

fn prefix(text: &str) -> Option<(&'static str, f64)> {
    let (name, factor) = PREFIXES.iter().find(|(p, _)| *p == text)?;
    Some((if matches!(*name, "u" | "μ") { "µ" } else { name }, *factor))
}

/// Strips an English unit name or a symbol from the end: ("m", power) for mW.
fn split_base(word: &str, lower: bool) -> Option<(&str, Dim)> {
    let symbols = if lower {
        [("pa", Dim::Pressure), ("w", Dim::Power), ("v", Dim::Voltage), ("a", Dim::Current)]
    } else {
        [("Pa", Dim::Pressure), ("W", Dim::Power), ("V", Dim::Voltage), ("A", Dim::Current)]
    };
    symbols.iter().find_map(|(s, d)| word.strip_suffix(s).map(|p| (p, *d)))
}

fn linear(dim: Dim, prefix: (&str, f64)) -> Unit {
    Unit::Linear(Linear { dim, factor: prefix.1, name: format!("{}{}", prefix.0, dim.base().name) })
}

fn quantity(word: &str) -> Option<Result<Unit, String>> {
    let lower = word.to_lowercase();
    if ["vpp", "vp", "vpk", "vpeak", "vptp"].iter().any(|s| lower.ends_with(s)) {
        return Some(Err(format!("\"{word}\" is a peak voltage, but dBV, dBu and dBm use RMS. For a sine wave, divide peak by 1.41421 or peak-to-peak by 2.82843 and enter the result in V.")));
    }
    // Names: milliwatts, volt
    for (name, dim) in [("watt", Dim::Power), ("volt", Dim::Voltage), ("pascal", Dim::Pressure), ("amp", Dim::Current), ("ampere", Dim::Current)] {
        let Some(before) = lower.strip_suffix('s').unwrap_or(&lower).strip_suffix(name) else { continue };
        let symbol = match before {
            "" => "",
            "pico" => "p",
            "nano" => "n",
            "micro" => "µ",
            "milli" => "m",
            "kilo" => "k",
            "mega" => "M",
            "giga" => "G",
            _ => continue,
        };
        return prefix(symbol).map(|p| Ok(linear(dim, p)));
    }
    let bare = word.strip_suffix("rms").or_else(|| word.strip_suffix("RMS")).unwrap_or(word);
    if bare == "hPa" {
        return Some(Ok(linear(Dim::Pressure, ("h", 100.0))));
    }
    if let Some((p, dim)) = split_base(bare, false) {
        if let Some(p) = prefix(p) {
            return Some(Ok(linear(dim, p)));
        }
    }
    let low = bare.to_lowercase();
    let (p, dim) = split_base(&low, true)?;
    if p == "m" {
        let base = dim.base().name;
        return Some(Err(format!("\"{word}\" could mean m{base} (milli) or M{base} (mega), a factor of a billion. Write one of them exactly like that.")));
    }
    let p = prefix(p).or_else(|| ["g", "t"].contains(&p).then(|| prefix(&p.to_uppercase())).flatten())?;
    Some(Ok(linear(dim, p)))
}

/// The part after "dB", without brackets and spaces.
fn decibel(word: &str, after: &str) -> Result<Unit, String> {
    let rest: String = after.chars().filter(|c| !matches!(c, '(' | ')' | ' ' | '_')).collect();
    let level = |l: &'static Level| Ok(Unit::Level(l));
    match rest.as_str() {
        "" => return Ok(Unit::Db),
        "m" | "M" | "mW" => return level(&DBM),
        "W" | "w" => return level(&DBW),
        "V" if word.starts_with("dB") => return level(&DBV),
        "V" | "v" => return Err(format!("\"{word}\" is unclear: dBV is relative to 1 V, and dBv is an old name for dBu, relative to 0.7746 V. Write dBV or dBu exactly like that.")),
        "u" | "U" => return level(&DBU_LEVEL),
        "mV" => return level(&DBMV),
        "uV" | "µV" | "μV" => return level(&DBUV),
        "µ" | "μ" => return Err(format!("\"{word}\" is unclear. Write dBu (relative to 0.7746 V) or dBuV (relative to 1 µV).")),
        _ => {}
    }
    let why = match rest.to_lowercase().as_str() {
        "spl" => return level(&SPL),
        "a" => "dBA is a sound level weighted by frequency (A-weighting). It has no pascal value without the spectrum. To combine the dBA levels of several sources, enter them as plain dB, such as 80 dB + 85 dB: the result is in dBA again.",
        "c" => "dBc is relative to a carrier, and dBC is a frequency-weighted sound level. Neither has a fixed value in watts or pascals. Differences and sums can be entered as plain dB.",
        "b" | "z" | "g" | "d" => "This is a weighted sound level, a radar reflectivity or an antenna gain, depending on the field, and has no fixed electrical or sound reference. Enter plain dB for ratios and for combining levels.",
        "fs" | "tp" | "fstp" | "ov" => "dBFS is relative to the full scale of a digital system. Which voltage or sound pressure that is depends on the converter, so it cannot be converted here. A difference between two dBFS values is plain dB.",
        "i" => "dBi is the gain of an antenna relative to an ideal isotropic antenna, not a power. In a chain of gains enter it as plain dB.",
        "hl" | "sl" => "Hearing levels are relative to a hearing threshold that changes with frequency, so they have no single pascal value.",
        "pwl" | "swl" | "sil" => "Sound power and intensity levels are not converted here, only sound pressure levels (dB SPL). Combine them as plain dB.",
        _ => return Err(format!("\"{}\" is not a decibel unit of this tool. It knows dB, dBm, dBW, dBV, dBu, dBmV, dBuV and dB SPL.", shorten(word, 30))),
    };
    Err(format!("\"{word}\" cannot be converted. {why}"))
}

/// One unit as written. Case matters where it changes the meaning.
pub fn lookup(word: &str) -> Result<Unit, String> {
    let lower = word.to_lowercase();
    if matches!(lower.as_str(), "decibel" | "decibels") {
        return Ok(Unit::Db);
    }
    if lower.starts_with("db") {
        if let Some(rest) = word.get(2..) {
            return decibel(word, rest);
        }
    }
    for name in ["ohms", "ohm", "Ω", "\u{2126}"] {
        let before = match word.strip_suffix(name) {
            Some(b) => b,
            None if lower == name => "",
            None => continue,
        };
        let factor = match before {
            "" => 1.0,
            "m" => 1e-3,
            "k" | "K" | "kilo" => 1e3,
            "M" | "mega" => 1e6,
            _ => continue,
        };
        return Ok(Unit::Ohm(factor));
    }
    let metre = match lower.as_str() {
        "m" | "metre" | "metres" | "meter" | "meters" => Some(1.0),
        "cm" => Some(0.01),
        "mm" => Some(0.001),
        "km" => Some(1000.0),
        "ft" | "feet" | "foot" => Some(0.3048),
        "yd" => Some(0.9144),
        "mi" => Some(1609.344),
        _ => None,
    };
    if let Some(m) = metre.filter(|_| word != "M") {
        return Ok(Unit::Metre(m));
    }
    match lower.as_str() {
        "np" | "neper" | "nepers" => return Err("Nepers are not supported. 1 Np is 8.68589 dB, so enter the value in dB.".into()),
        "va" | "var" => return Err(format!("\"{word}\" is apparent or reactive power. Enter the real power in W.")),
        _ => {}
    }
    quantity(word).unwrap_or_else(|| {
        Err(format!("\"{}\" is not known here. Units: dB, dBm, dBW, dBV, dBu, dBmV, dBuV, dB SPL, W, V, Pa, A (with prefixes such as mW, uV) and ohm. Examples: 30 dBm in W; ratio 2 power; 80 dB + 85 dB.", shorten(word, 30)))
    })
}

/// "dB re 20 µPa"
pub fn by_reference(dim: Dim, si: f64) -> Result<Unit, String> {
    LEVELS
        .iter()
        .find(|l| l.dim == dim && (l.reference / si - 1.0).abs() < 1e-3)
        .map(|l| Unit::Level(l))
        .ok_or_else(|| "That reference is not supported. Known references: 1 mW (dBm), 1 W (dBW), 1 V (dBV), 0.7746 V (dBu), 1 mV, 1 µV and 20 µPa (sound in air; levels in water use 1 µPa and are 26.02 dB higher for the same pressure).".into())
}
