//! Unit tables, and how a typed unit is matched with them.

pub type Units = &'static [(&'static str, f64)];

/// kPa in one standard atmosphere.
pub const ATM: f64 = 101.325;
pub const PSI: f64 = 6.894757293168361;
pub const MMHG: f64 = 0.133322387415;
pub const CUBIC_FOOT: f64 = 28.316846592;
pub const AVOGADRO: f64 = 6.02214076e23;

/// In kPa.
pub const PRESSURE: Units = &[
    ("kPa", 1.0), ("Pa", 1e-3), ("hPa", 0.1), ("MPa", 1e3), ("GPa", 1e6), ("mPa", 1e-6),
    ("bar", 100.0), ("mbar", 0.1), ("µbar", 1e-4), ("dbar", 10.0), ("atm", ATM),
    ("Torr", ATM / 760.0), ("mTorr", ATM / 760e3), ("mmHg", MMHG), ("cmHg", MMHG * 10.0), ("inHg", 3.386389),
    ("psi", PSI), ("lb/in2", PSI), ("lbf/in2", PSI), ("ksi", PSI * 1e3), ("lb/ft2", PSI / 144.0), ("lbf/ft2", PSI / 144.0), ("psf", PSI / 144.0),
    ("cmH2O", 0.0980665), ("mmH2O", 0.00980665), ("inH2O", 0.24908891), ("kgf/cm2", 98.0665), ("kg/cm2", 98.0665),
    ("N/m2", 1e-3), ("kN/m2", 1.0), ("dyn/cm2", 1e-4),
    ("pascal", 1e-3), ("pascals", 1e-3), ("hectopascal", 0.1), ("hectopascals", 0.1), ("kilopascal", 1.0), ("kilopascals", 1.0),
    ("megapascal", 1e3), ("megapascals", 1e3), ("bars", 100.0), ("millibar", 0.1), ("millibars", 0.1), ("atmosphere", ATM), ("atmospheres", ATM),
];

/// In L.
pub const VOLUME: Units = &[
    ("L", 1.0), ("mL", 1e-3), ("µL", 1e-6), ("nL", 1e-9), ("dL", 0.1), ("cL", 0.01), ("hL", 100.0), ("kL", 1e3),
    ("m3", 1e3), ("dm3", 1.0), ("cm3", 1e-3), ("cc", 1e-3), ("ccm", 1e-3), ("mm3", 1e-6),
    ("ft3", CUBIC_FOOT), ("in3", 0.016387064), ("yd3", CUBIC_FOOT * 27.0), ("cuft", CUBIC_FOOT), ("cuin", 0.016387064), ("cuyd", CUBIC_FOOT * 27.0),
    ("USgal", 3.785411784), ("USgallon", 3.785411784), ("USgallons", 3.785411784), ("UKgal", 4.54609), ("UKgallon", 4.54609), ("UKgallons", 4.54609),
    ("liter", 1.0), ("liters", 1.0), ("litre", 1.0), ("litres", 1.0),
    ("milliliter", 1e-3), ("milliliters", 1e-3), ("millilitre", 1e-3), ("millilitres", 1e-3),
    ("cubicmeter", 1e3), ("cubicmeters", 1e3), ("cubicmetre", 1e3), ("cubicmetres", 1e3), ("cubiccentimeters", 1e-3), ("cubiccentimetres", 1e-3),
    ("cubicfoot", CUBIC_FOOT), ("cubicfeet", CUBIC_FOOT), ("cubicinch", 0.016387064), ("cubicinches", 0.016387064),
];

/// In mol.
pub const AMOUNT: Units = &[
    ("mol", 1.0), ("mmol", 1e-3), ("µmol", 1e-6), ("nmol", 1e-9), ("pmol", 1e-12), ("kmol", 1e3),
    ("mole", 1.0), ("moles", 1.0), ("mols", 1.0),
    ("lbmol", 453.59237), ("lb-mol", 453.59237), ("lbmole", 453.59237), ("lbmoles", 453.59237), ("lb-mole", 453.59237), ("lb-moles", 453.59237),
    ("molecules", 1.0 / AVOGADRO), ("molecule", 1.0 / AVOGADRO), ("particles", 1.0 / AVOGADRO),
];

/// In g.
pub const MASS: Units = &[
    ("g", 1.0), ("mg", 1e-3), ("µg", 1e-6), ("mcg", 1e-6), ("ng", 1e-9), ("kg", 1e3), ("t", 1e6), ("lb", 453.59237), ("lbs", 453.59237),
    ("gram", 1.0), ("grams", 1.0), ("milligram", 1e-3), ("milligrams", 1e-3), ("kilogram", 1e3), ("kilograms", 1e3), ("pound", 453.59237), ("pounds", 453.59237),
];

/// In g/mol.
pub const MOLAR_MASS: Units = &[
    ("g/mol", 1.0), ("gmol-1", 1.0), ("kg/kmol", 1.0), ("lb/lbmol", 1.0), ("lb/lb-mol", 1.0), ("kg/mol", 1e3), ("kgmol-1", 1e3), ("mg/mmol", 1.0),
    ("Da", 1.0), ("kDa", 1e3), ("u", 1.0), ("amu", 1.0),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scale {
    Kelvin,
    Millikelvin,
    Celsius,
    Fahrenheit,
    Rankine,
}

#[derive(Debug, PartialEq)]
pub enum Match {
    Found(f64),
    /// The capitals do not fit, and another unit could be meant.
    Unclear(Vec<&'static str>),
    Unknown,
}

/// Subscripts and superscripts as ordinary digits.
pub fn plain_digit(c: char) -> char {
    let digit = |start: u32| char::from_digit(c as u32 - start, 10).unwrap_or(c);
    match c {
        '\u{2080}'..='\u{2089}' => digit(0x2080),
        '\u{2070}' | '\u{2074}'..='\u{2079}' => digit(0x2070),
        '¹' => '1',
        '²' => '2',
        '³' => '3',
        '\u{207b}' | '\u{2212}' | '\u{2013}' => '-',
        '\u{207a}' => '+',
        _ => c,
    }
}

/// One spelling for each unit: "cu ft" is "cuft", "um³" is "µm3", "kgf / cm^2" is "kgf/cm2".
pub fn tidy(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_whitespace() && !matches!(c, '·' | '\u{22c5}' | '^' | '.')).map(plain_digit).collect();
    let s = s.replace('\u{3bc}', "µ");
    match s.strip_prefix('u') {
        Some(rest) if ["mol", "g", "L", "l", "bar"].iter().any(|u| rest.starts_with(u)) => format!("µ{rest}"),
        _ => s,
    }
}

/// "kpa" and "ATM" are clear. "ML", "Mg" and "mpa" are not: M is mega, m is milli.
pub fn find(units: Units, typed: &str) -> Match {
    if let Some((_, f)) = units.iter().find(|(n, _)| *n == typed) {
        return Match::Found(*f);
    }
    let close: Vec<_> = units.iter().filter(|(n, _)| n.to_lowercase() == typed.to_lowercase()).collect();
    let Some((first, factor)) = close.first() else {
        return Match::Unknown;
    };
    let is_prefix = |n: &str| n.strip_prefix(['m', 'M']).is_some_and(|rest| units.iter().any(|(u, _)| *u == rest));
    if close.len() > 1 || (is_prefix(first) && first.chars().next() != typed.chars().next()) {
        return Match::Unclear(close.iter().map(|(n, _)| *n).collect());
    }
    Match::Found(*factor)
}

/// None if the text is no temperature unit.
pub fn scale(unit: &str) -> Option<Scale> {
    let s: String = unit.chars().filter(|c| !c.is_whitespace() && !matches!(c, '°' | 'º' | '˚' | '.')).collect();
    let s = s.replace('\u{2103}', "C").replace('\u{2109}', "F").replace('\u{212a}', "K");
    if s == "mK" || s == "mk" {
        return Some(Scale::Millikelvin);
    }
    let s = s.to_lowercase();
    let s = ["degrees", "degree", "deg"].iter().find_map(|d| s.strip_prefix(d)).unwrap_or(&s);
    match s {
        "k" | "kelvin" | "kelvins" => Some(Scale::Kelvin),
        "c" | "celsius" | "centigrade" => Some(Scale::Celsius),
        "f" | "fahrenheit" => Some(Scale::Fahrenheit),
        "r" | "ra" | "rankine" => Some(Scale::Rankine),
        _ => None,
    }
}
