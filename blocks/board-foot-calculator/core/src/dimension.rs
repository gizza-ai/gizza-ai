//! Reads one dimension: a number or a fraction, with or without its unit.
use gizza_ai_number_text::{plain, read};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    In,
    Ft,
    Mm,
    Cm,
    M,
    /// A total length of boards, not the length of one.
    LinearFt,
}

impl Unit {
    pub const fn inches(self) -> f64 {
        match self {
            Unit::In => 1.0,
            Unit::Ft | Unit::LinearFt => 12.0,
            Unit::Mm => 1.0 / 25.4,
            Unit::Cm => 1.0 / 2.54,
            Unit::M => 100.0 / 2.54,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Unit::In => "in",
            Unit::Ft => "ft",
            Unit::Mm => "mm",
            Unit::Cm => "cm",
            Unit::M => "m",
            Unit::LinearFt => "lf",
        }
    }

    pub const fn metric(self) -> bool {
        matches!(self, Unit::Mm | Unit::Cm | Unit::M)
    }
}

/// Longer names first, so that the longest one that fits is taken.
const UNITS: [(&str, Unit); 29] = [
    ("linear feet", Unit::LinearFt),
    ("linear foot", Unit::LinearFt),
    ("lineal feet", Unit::LinearFt),
    ("linear ft", Unit::LinearFt),
    ("millimeters", Unit::Mm),
    ("millimetres", Unit::Mm),
    ("centimeters", Unit::Cm),
    ("centimetres", Unit::Cm),
    ("millimeter", Unit::Mm),
    ("millimetre", Unit::Mm),
    ("centimeter", Unit::Cm),
    ("centimetre", Unit::Cm),
    ("lin ft", Unit::LinearFt),
    ("meters", Unit::M),
    ("metres", Unit::M),
    ("inches", Unit::In),
    ("meter", Unit::M),
    ("metre", Unit::M),
    ("inch", Unit::In),
    ("feet", Unit::Ft),
    ("foot", Unit::Ft),
    ("lf", Unit::LinearFt),
    ("ft", Unit::Ft),
    ("in", Unit::In),
    ("mm", Unit::Mm),
    ("cm", Unit::Cm),
    ("m", Unit::M),
    ("\"", Unit::In),
    ("'", Unit::Ft),
];

/// A unit at the start, and what comes after it. A point after a word belongs to it.
pub fn unit(s: &str) -> Option<(Unit, &str)> {
    UNITS.iter().find_map(|(name, unit)| {
        let head = s.get(..name.len())?;
        let rest = s.get(name.len()..)?;
        if !head.eq_ignore_ascii_case(name) {
            return None;
        }
        if name.starts_with(char::is_alphabetic) {
            if rest.starts_with(char::is_alphanumeric) {
                return None;
            }
            return Some((*unit, rest.strip_prefix('.').unwrap_or(rest)));
        }
        Some((*unit, rest))
    })
}

#[derive(Clone, Debug)]
pub struct Dimension {
    /// The number in its own unit.
    pub value: f64,
    /// Without a unit: None.
    pub unit: Option<Unit>,
    /// As it is shown, without the unit: "1.5", "5/4", "8 ft 6".
    pub text: String,
    /// 5/4 or 8/4, always inches.
    pub quarters: bool,
    /// The whole number of 3 3/4.
    pub mixed: Option<u32>,
    /// The other number that 2.400 can mean, in the same unit.
    pub thousands: Option<f64>,
    /// The inches of 8 ft 6 in.
    extra_inches: f64,
}

impl Dimension {
    pub fn inches(&self, if_bare: Unit) -> f64 {
        self.value * self.unit.unwrap_or(if_bare).inches() + self.extra_inches
    }

    pub fn shown(&self, if_bare: Unit) -> String {
        let label = if self.extra_inches > 0.0 { "in" } else { self.unit.unwrap_or(if_bare).label() };
        format!("{} {label}", self.text)
    }
}

struct Figure {
    value: f64,
    text: String,
    quarters: bool,
    mixed: Option<u32>,
}

/// Digits with at most points and commas at the start.
fn run(s: &str) -> (&str, &str) {
    let end = s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).unwrap_or(s.len());
    s.split_at(end)
}

fn small(s: &str) -> Option<u32> {
    (!s.is_empty() && s.len() <= 4 && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten()
}

/// "3/4" at the start, with what comes after it.
fn fraction(s: &str) -> Option<((u32, u32), &str)> {
    let special = [('½', (1, 2)), ('¼', (1, 4)), ('¾', (3, 4)), ('⅛', (1, 8)), ('⅜', (3, 8)), ('⅝', (5, 8)), ('⅞', (7, 8))];
    for (c, f) in special {
        if let Some(rest) = s.strip_prefix(c) {
            return Some((f, rest));
        }
    }
    let (top, rest) = run(s);
    let (bottom, rest) = run(rest.trim_start().strip_prefix(['/', '⁄'])?.trim_start());
    Some(((small(top)?, small(bottom)?), rest))
}

fn decimal(s: &str) -> Result<(f64, String), String> {
    if s.len() > 15 {
        return Err("a number has more than 15 digits".into());
    }
    let n = read(s).ok().filter(|_| !s.ends_with(['.', ','])).ok_or_else(|| format!("\"{s}\" is not a number"))?;
    let comma = s.split_once(',').is_some_and(|(_, d)| d.len() > 2);
    if comma {
        return Err(format!("the comma in \"{s}\" can be a decimal mark or separate thousands. Write the number without separators and with a decimal point, such as 1.5 or 2400"));
    }
    let v = n.to_f64().map_err(|e| e.trim_end_matches('.').to_string())?;
    Ok((v, plain(v, 12)))
}

/// A number, "3/4", "1 1/2", "1-1/2" or "1½" at the start, with what comes after it.
fn figure(s: &str) -> Result<(Figure, &str), String> {
    let (head, rest) = run(s);
    let single = |(a, b): (u32, u32)| -> Result<Figure, String> {
        if a == 0 || !matches!(b, 2 | 4 | 8 | 16 | 32 | 64) {
            return Err(format!("the fraction {a}/{b} is not one of halves, quarters, 8ths, 16ths, 32nds or 64ths. Write a decimal number, such as 0.75"));
        }
        let quarters = b == 4 && a >= 4;
        if a >= b && !(quarters && a <= 24) {
            return Err(format!("the fraction {a}/{b} is 1 or more. Only quarters for a thickness are written like that, from 4/4 to 24/4. Write a mixed number such as 1 1/2"));
        }
        Ok(Figure { value: f64::from(a) / f64::from(b), text: format!("{a}/{b}"), quarters, mixed: None })
    };
    if let Some((f, rest)) = fraction(s) {
        return Ok((single(f)?, rest));
    }
    if head.is_empty() {
        return Err(if s.starts_with('-') { "a size must be above zero".into() } else { format!("\"{s}\" does not start with a number") });
    }
    let after = rest.trim_start();
    let after = after.strip_prefix('-').unwrap_or(after);
    if let (Some(whole), Some((f, rest))) = (small(head), fraction(after)) {
        let f = single(f)?;
        if f.quarters {
            return Err(format!("\"{head} {}\" can be a quantity and a thickness in quarters. Write for example 10 pcs 5/4 x 6 x 8", f.text));
        }
        let value = f64::from(whole) + f.value;
        return Ok((Figure { value, text: plain(value, 12), quarters: false, mixed: Some(whole) }, rest));
    }
    let (value, text) = decimal(head)?;
    Ok((Figure { value, text, quarters: false, mixed: None }, rest))
}

/// The whole text must be one dimension.
pub fn dimension(s: &str) -> Result<Dimension, String> {
    let s = s.trim();
    let (f, rest) = figure(s)?;
    let rest = rest.trim();
    let done = |unit| Dimension { value: f.value, unit, text: f.text.clone(), quarters: f.quarters, mixed: f.mixed, thousands: None, extra_inches: 0.0 };
    if rest.is_empty() {
        return Ok(done(None));
    }
    if rest.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(format!("\"{s}\" has two numbers next to each other. If one of them is a quantity, write it as in 10 pcs 1x6x8"));
    }
    // 3/4-inch
    let word = rest.strip_prefix('-').filter(|r| r.starts_with(char::is_alphabetic)).unwrap_or(rest);
    let (u, after) = unit(word).ok_or_else(|| format!("\"{rest}\" after the number in \"{s}\" is not a unit. Use in, ft, mm, cm or m, and leave out other words"))?;
    let after = after.trim();
    // 2.400 mm is 2.4 or 2400, and so are 1.500 linear feet. The caller knows if 2400 is possible.
    let thousands = match u {
        Unit::Mm | Unit::Cm | Unit::LinearFt => read(run(s).0).ok().and_then(|n| n.alternative).and_then(|a| a.parse::<f64>().ok()),
        _ => None,
    };
    let done = |unit| Dimension { thousands, ..done(unit) };
    if f.quarters && u != Unit::In {
        return Err(format!("\"{s}\": quarters such as {} are a thickness in inches", f.text));
    }
    if after.is_empty() {
        return Ok(done(Some(u)));
    }
    // 8 ft 6 in, 8'6" and 8'-6"
    if u == Unit::Ft && f.value.fract() == 0.0 {
        if let Ok((i, tail)) = figure(after.strip_prefix('-').unwrap_or(after).trim_start()) {
            if let Some((Unit::In, "")) = unit(tail.trim()) {
                if i.value == 0.0 {
                    return Ok(done(Some(Unit::Ft)));
                }
                if i.value < 12.0 && !i.quarters {
                    return Ok(Dimension { text: format!("{} ft {}", f.text, i.text), extra_inches: i.value, ..done(Some(Unit::Ft)) });
                }
                return Err(format!("\"{s}\" has 12 or more inches after the feet"));
            }
        }
        if after.starts_with(char::is_alphabetic) {
            return Err(format!("leave out \"{after}\" after the size in \"{s}\""));
        }
        return Err(format!("\"{s}\" could not be read as feet and inches. Write for example 8 ft 6 in or 8'6\""));
    }
    Err(format!("\"{s}\" has more than one size or other words in it"))
}
