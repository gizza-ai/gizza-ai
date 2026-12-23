//! Exact decimal ohms, and reading a resistance written by a person.
use std::cmp::Ordering;

pub const MAX_VALUE_CHARS: usize = 30;

/// mant x 10^exp, with no trailing zeros in mant. Integers only, so nothing is
/// ever shown with floating-point noise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ohms {
    pub mant: u128,
    pub exp: i32,
}

impl Ohms {
    pub fn new(mut mant: u128, mut exp: i32) -> Self {
        if mant == 0 {
            return Ohms { mant: 0, exp: 0 };
        }
        while mant % 10 == 0 {
            mant /= 10;
            exp += 1;
        }
        Ohms { mant, exp }
    }

    /// Number of significant digits; 1 for zero.
    pub fn digits(self) -> usize {
        self.mant.to_string().len()
    }

    /// value x n / 10^down
    pub fn scaled(self, n: u128, down: i32) -> Self {
        Ohms::new(self.mant * n, self.exp - down)
    }

    /// Plain decimal notation, without a prefix or unit.
    pub fn plain(self) -> String {
        let digits = self.mant.to_string();
        if self.exp >= 0 {
            return digits + &"0".repeat(if self.mant == 0 { 0 } else { self.exp as usize });
        }
        let places = self.exp.unsigned_abs() as usize;
        let digits = format!("{digits:0>width$}", width = places + 1);
        let (whole, fraction) = digits.split_at(digits.len() - places);
        format!("{whole}.{fraction}")
    }

    /// With the prefix people use: 4.7 kΩ, 0.47 Ω, 10 MΩ.
    pub fn pretty(self) -> String {
        let magnitude = self.digits() as i32 + self.exp;
        let (down, unit) = match magnitude {
            10.. => (9, "GΩ"),
            7.. => (6, "MΩ"),
            4.. => (3, "kΩ"),
            _ => (0, "Ω"),
        };
        format!("{} {unit}", Ohms { mant: self.mant, exp: self.exp - down }.plain())
    }
}

impl PartialOrd for Ohms {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Ohms {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.mant == 0 || other.mant == 0 {
            return self.mant.cmp(&other.mant);
        }
        let magnitude = |v: &Ohms| v.digits() as i32 + v.exp;
        // Same magnitude: compare digit by digit, which is text order for digits.
        magnitude(self)
            .cmp(&magnitude(other))
            .then_with(|| self.mant.to_string().cmp(&other.mant.to_string()))
    }
}

fn strip_suffix_ignore_case<'a>(s: &'a str, suffix: &str) -> Option<&'a str> {
    let at = s.len().checked_sub(suffix.len())?;
    s.get(at..)?.eq_ignore_ascii_case(suffix).then(|| &s[..at])
}

const FORMS: &str = "Write it like 4700, 4.7k, 4k7, 0.47, 0R47 or 1M.";

/// Read "4.7k", "4k7", "0R47", "220 ohms", "1 MΩ".
pub fn parse(text: &str) -> Result<Ohms, String> {
    let s = text.trim();
    let length = s.chars().count();
    if length > MAX_VALUE_CHARS {
        return Err(format!("The value is {length} characters long; the limit is {MAX_VALUE_CHARS}. {FORMS}"));
    }
    let bad = |why: &str| Err(format!("Cannot read \"{s}\" as a resistance: {why} {FORMS}"));
    if s.starts_with(['-', '\u{2212}', '\u{2013}']) {
        return bad("a resistance cannot be negative.");
    }
    if s.contains(',') {
        return bad("a comma can be a decimal point or a thousands separator. Use a point for decimals and no thousands separators.");
    }
    if s.contains(['%', '±']) {
        return bad("give the tolerance in the tolerance field, not in the value.");
    }

    let body = s
        .strip_suffix(['Ω', '\u{2126}'])
        .or_else(|| strip_suffix_ignore_case(s, "ohms"))
        .or_else(|| strip_suffix_ignore_case(s, "ohm"))
        .unwrap_or(s)
        .trim_end();
    let split = body.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(body.len());
    let (number, rest) = body.split_at(split);
    let unit = rest.trim();
    // RKM code: the letter stands where the decimal point would be.
    let after = unit.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    let letters = &unit[..unit.len() - after.len()];
    let rkm = !after.is_empty();
    if rkm && !after.bytes().all(|b| b.is_ascii_digit()) {
        return bad(&format!("\"{unit}\" is not a known unit."));
    }
    if rkm && letters.is_empty() {
        return bad("remove the space between the digits.");
    }
    let exp = match letters {
        "" | "R" | "r" => 0,
        "k" | "K" => 3,
        "M" => 6,
        "G" | "g" => 9,
        "m" => return bad("a small m could mean milliohm or megohm. Write 10M for 10 megohms, or 0.01 for 10 milliohms."),
        "e" | "E" => return bad("E could be a power of ten or stand for a decimal point. Write the number out, or use k, M or R."),
        _ if rkm => return bad(&format!("\"{letters}\" is not a known unit.")),
        word => match word.to_ascii_lowercase().as_str() {
            "kil" | "kilo" => 3,
            "meg" | "mega" => 6,
            "gig" | "giga" => 9,
            "milli" => -3,
            _ => return bad(&format!("\"{word}\" is not a known unit.")),
        },
    };
    let (whole, fraction) = match (rkm, number.split_once('.')) {
        (true, Some(_)) => return bad("use either a decimal point or a letter in its place, not both."),
        (true, None) => (number, after),
        (false, Some(parts)) => parts,
        (false, None) => (number, ""),
    };
    if fraction.contains('.') {
        return bad("it has more than one decimal point.");
    }
    if whole.is_empty() && fraction.is_empty() {
        return bad("there is no number.");
    }
    // At most MAX_VALUE_CHARS digits, which always fit in a u128.
    let mant = format!("{whole}{fraction}").parse().map_err(|_| format!("Cannot read \"{s}\" as a resistance. {FORMS}"))?;
    Ok(Ohms::new(mant, exp - fraction.len() as i32))
}
