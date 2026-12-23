//! The color table of IEC 60062:2016, as printed in Wikipedia, "Electronic color
//! code" (read on 2026-12-22).

#[derive(Debug, PartialEq)]
pub struct Color {
    pub name: &'static str,
    /// Two-letter code of IEC 60757.
    code: &'static str,
    /// Only for the picture; the standard does not define exact shades.
    pub css: &'static str,
    pub digit: Option<u8>,
    /// Multiplier as a power of ten.
    pub power: Option<i32>,
    /// Tolerance in hundredths of a percent.
    pub tolerance: Option<u32>,
    /// Temperature coefficient in ppm/K.
    pub tempco: Option<u32>,
}

const fn color(
    (name, code, css): (&'static str, &'static str, &'static str),
    digit: Option<u8>,
    power: i32,
    tolerance: Option<u32>,
    tempco: Option<u32>,
) -> Color {
    Color { name, code, css, digit, power: Some(power), tolerance, tempco }
}

pub static COLORS: [Color; 13] = [
    color(("black", "BK", "#111111"), Some(0), 0, None, Some(250)),
    color(("brown", "BN", "#7b3f00"), Some(1), 1, Some(100), Some(100)),
    color(("red", "RD", "#d7191c"), Some(2), 2, Some(200), Some(50)),
    color(("orange", "OG", "#ff8c00"), Some(3), 3, Some(5), Some(15)),
    color(("yellow", "YE", "#ffe119"), Some(4), 4, Some(2), Some(25)),
    color(("green", "GN", "#1a9641"), Some(5), 5, Some(50), Some(20)),
    color(("blue", "BU", "#1f4fd8"), Some(6), 6, Some(25), Some(10)),
    color(("violet", "VT", "#8e24aa"), Some(7), 7, Some(10), Some(5)),
    color(("grey", "GY", "#808080"), Some(8), 8, Some(1), Some(1)),
    color(("white", "WH", "#ffffff"), Some(9), 9, None, None),
    color(("gold", "GD", "#c9a227"), None, -1, Some(500), None),
    color(("silver", "SR", "#c8ccd0"), None, -2, Some(1000), None),
    color(("pink", "PK", "#ff8fc0"), None, -3, None, None),
];

pub fn named(name: &str) -> Option<&'static Color> {
    let name = match name.to_ascii_lowercase().as_str() {
        "gray" => "grey".into(),
        "purple" => "violet".into(),
        other => other.to_string(),
    };
    COLORS.iter().find(|c| c.name == name || c.code.eq_ignore_ascii_case(&name))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    Digit,
    Multiplier,
    Tolerance,
    Tempco,
}

impl Role {
    /// The job of each band on a resistor with this many bands (3 to 6).
    pub fn layout(bands: usize) -> &'static [Role] {
        use Role::*;
        match bands {
            3 => &[Digit, Digit, Multiplier],
            4 => &[Digit, Digit, Multiplier, Tolerance],
            5 => &[Digit, Digit, Digit, Multiplier, Tolerance],
            _ => &[Digit, Digit, Digit, Multiplier, Tolerance, Tempco],
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Role::Digit => "digit",
            Role::Multiplier => "multiplier",
            Role::Tolerance => "tolerance",
            Role::Tempco => "temperature coefficient",
        }
    }

    /// What a color means in this position, or None if it cannot be there.
    pub fn meaning(self, c: &Color) -> Option<String> {
        match self {
            Role::Digit => c.digit.map(|d| d.to_string()),
            Role::Multiplier => c.power.map(|p| match p {
                ..=-1 => format!("×{}", crate::number::Ohms::new(1, p).plain()),
                0..=2 => format!("×{}", 10u32.pow(p as u32)),
                _ => format!("×{}{}", 10u32.pow(p as u32 % 3), ["k", "M", "G"][p as usize / 3 - 1]),
            }),
            Role::Tolerance => c.tolerance.map(|t| format!("±{}%", percent(t))),
            Role::Tempco => c.tempco.map(|t| format!("{t} ppm/K")),
        }
    }
}

/// Hundredths of a percent as a percentage: 25 is "0.25".
pub fn percent(hundredths: u32) -> String {
    crate::number::Ohms::new(hundredths.into(), -2).plain()
}
