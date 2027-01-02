//! Reads a mix ratio and a volume. A short list of forms; the rest is refused.
use gizza_ai_number_text::{plain, read, shorten, Number};

use crate::report::show;
use crate::Kind;

const MAX_CHARS: usize = 100;
/// Parts of fuel to 1 part of oil.
const MIN_RATIO: f64 = 8.0;
const MAX_RATIO: f64 = 200.0;
/// 1 mL to 10,000 L.
const MIN_ML: f64 = 1.0;
const MAX_ML: f64 = 10_000_000.0;

const RATIO_FORMS: &str = "Write the parts of fuel to 1 part of oil, for example 50:1 or 40:1, or the oil as a percentage of the fuel, for example 2%.";
const AMOUNT_FORMS: &str = "Write one number and its unit, for example 5 L, 100 mL, 1 US gal, 2.6 US fl oz, 1 imp gal or 4 imp fl oz.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Country {
    Us,
    Imperial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Litre,
    Ml,
    Gal(Country),
    FlOz(Country),
}

impl Unit {
    /// Exact factors: NIST SP 811, appendix B.
    pub const fn ml(self) -> f64 {
        match self {
            Unit::Litre => 1000.0,
            Unit::Ml => 1.0,
            Unit::Gal(Country::Us) => 3785.411784,
            Unit::FlOz(Country::Us) => 29.5735295625,
            Unit::Gal(Country::Imperial) => 4546.09,
            Unit::FlOz(Country::Imperial) => 28.4130625,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Unit::Litre => "L",
            Unit::Ml => "mL",
            Unit::Gal(Country::Us) => "US gal",
            Unit::FlOz(Country::Us) => "US fl oz",
            Unit::Gal(Country::Imperial) => "imp gal",
            Unit::FlOz(Country::Imperial) => "imp fl oz",
        }
    }

    /// The small and the large unit that belong together.
    pub const fn family(self) -> (Unit, Unit) {
        match self {
            Unit::Litre | Unit::Ml => (Unit::Ml, Unit::Litre),
            Unit::Gal(c) | Unit::FlOz(c) => (Unit::FlOz(c), Unit::Gal(c)),
        }
    }

    /// The imperial unit with the same name.
    pub const fn imperial(self) -> Option<Unit> {
        match self {
            Unit::Gal(Country::Us) => Some(Unit::Gal(Country::Imperial)),
            Unit::FlOz(Country::Us) => Some(Unit::FlOz(Country::Imperial)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Ratio {
    pub parts: f64,
    pub label: String,
    /// How a percentage became a ratio.
    pub step: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Amount {
    /// In its own unit.
    pub value: f64,
    /// The number without the unit.
    pub text: String,
    pub unit: Unit,
    /// Litres need no country.
    pub country_given: bool,
    /// Written as "oz" and not as "fl oz".
    pub ounce: bool,
}

impl Amount {
    pub fn shown(&self) -> String {
        format!("{} {}", gizza_ai_number_text::group(&self.text), self.unit.label())
    }
}

/// Takes off harmless wrapping, each kind once: quotes around the value, one mark at the end,
/// the name of the field in front. "about" goes too, with a note.
/// The second result is the name that was taken off.
fn clean(field: &str, text: &str, notes: &mut Vec<String>) -> Result<(String, Option<String>), String> {
    let (names, forms): (&[&str], &str) = match field {
        "ratio" => (&["ratio", "mix ratio", "mixing ratio", "fuel mix ratio"], RATIO_FORMS),
        _ => (&["amount", "fuel", "petrol", "gasoline", "gas", "oil", "mix", "finished mix"], AMOUNT_FORMS),
    };
    let original = text.trim();
    if original.is_empty() {
        return Err(format!("{field} is missing. {forms}"));
    }
    if original.chars().count() > MAX_CHARS {
        return Err(format!("{field}: the text is longer than {MAX_CHARS} characters. {forms}"));
    }
    let mut s = original;
    let (mut quotes, mut mark, mut name) = (false, false, None);
    loop {
        let before = s;
        if !quotes {
            for (open, close) in [("\"", "\""), ("'", "'"), ("“", "”"), ("„", "“"), ("«", "»"), ("`", "`")] {
                if let Some(inner) = s.strip_prefix(open).and_then(|r| r.strip_suffix(close)) {
                    s = inner.trim();
                    quotes = true;
                    break;
                }
            }
        }
        if !mark {
            if let Some(inner) = s.strip_suffix(['.', ',', '?']) {
                s = inner.trim_end();
                mark = true;
            }
        }
        if name.is_none() {
            if let Some((left, right)) = s.split_once(':') {
                let left = left.trim().to_lowercase();
                if names.contains(&left.as_str()) {
                    s = right.trim();
                    name = Some(left);
                }
            }
        }
        if s == before {
            break;
        }
    }
    for word in ["about ", "approx. ", "approx ", "~"] {
        if let Some(rest) = s.get(..word.len()).filter(|w| w.eq_ignore_ascii_case(word)).and_then(|_| s.get(word.len()..)) {
            s = rest.trim();
            if !s.is_empty() {
                notes.push(format!("\"{}\" was left out: the result is for exactly {s}.", word.trim()));
            }
            break;
        }
    }
    if s.is_empty() {
        return Err(format!("{field}: there is no value in \"{}\". {forms}", shorten(original, 40)));
    }
    Ok((s.to_string(), name))
}

fn is_minus(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}')
}

/// Digits with points and commas only, so without spaces, fractions, signs and exponents.
/// None as well for a comma in an unusual place: "2000,000" could be 2000 or 2 million.
fn number(s: &str) -> Option<(f64, Number)> {
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') {
        return None;
    }
    let n = read(s).ok()?;
    if let Some((whole, decimals)) = s.split_once(',') {
        let one_mark = !decimals.contains([',', '.']) && !whole.contains('.');
        let zero = whole.bytes().all(|b| b == b'0');
        if one_mark && !zero && decimals.len() >= 3 && n.alternative.is_none() {
            return None;
        }
    }
    Some((n.to_f64().ok()?, n))
}

pub fn kind(text: &str) -> Result<Kind, String> {
    match text.trim().to_lowercase().as_str() {
        "" | "fuel" => Ok(Kind::Fuel),
        "oil" => Ok(Kind::Oil),
        "mix" => Ok(Kind::Mix),
        _ => Err(format!("amount_is: \"{}\" is not one of fuel, oil and mix. Write fuel if the amount is the petrol, oil if it is the oil, and mix if it is the finished mix.", shorten(text.trim(), 40))),
    }
}

pub fn ratio(text: &str, notes: &mut Vec<String>) -> Result<Ratio, String> {
    let (s, _) = clean("ratio", text, notes)?;
    let shown = shorten(&s, 40);
    let wrong = || format!("ratio: \"{shown}\" could not be read as one mix ratio. {RATIO_FORMS}");
    let lower = s.to_lowercase();

    if let Some(percent) = lower.strip_suffix('%').or_else(|| lower.strip_suffix("percent")) {
        let (p, n) = number(percent.trim_end()).ok_or_else(wrong)?;
        let parts = 100.0 / p;
        if !(MIN_RATIO..=MAX_RATIO).contains(&parts) {
            return Err(format!("ratio: \"{shown}\" was read as {}% oil and is outside the limits, 0.5% to 12.5% of the fuel (200:1 to 8:1). Write for example 2%, which is 50:1.", n.plain));
        }
        let p = plain(p, 12);
        let r = show(parts);
        notes.push(format!("{p}% was read as oil as a share of the fuel, which is {}:1. That is the usual meaning for two-stroke mix, not {p}% of the finished mix.", r.text));
        return Ok(Ratio { step: Some(format!("ratio = 100 ÷ {p} {} {}:1", r.sign(parts), r.text)), label: format!("{}:1", r.text), parts });
    }

    let sides = lower.replace("to", ":");
    let sides: Vec<&str> = sides.split([':', '∶', '：']).map(str::trim).collect();
    let (a, b) = match sides[..] {
        [one] => {
            let (v, _) = number(one).ok_or_else(wrong)?;
            // 10 can be 10:1 or 10%, and 50.1 or 501 can be 50:1 with a typing error.
            if v.fract() != 0.0 || v <= 12.5 || v > MAX_RATIO {
                return Err(format!("ratio: \"{shown}\" has no \":1\" and no \"%\", so it is not clear what it means. {RATIO_FORMS}"));
            }
            let v_text = plain(v, 12);
            notes.push(format!("{v_text} was read as {v_text}:1, so {v_text} parts of fuel to 1 part of oil."));
            (v, 1.0)
        }
        [a, b] => (number(a).ok_or_else(wrong)?.0, number(b).ok_or_else(wrong)?.0),
        _ => return Err(wrong()),
    };
    let turned = a == 1.0 && b > 1.0;
    let parts = match (turned, b == 1.0) {
        (true, _) => b,
        (_, true) => a,
        _ => return Err(format!("ratio: in \"{shown}\" neither side is 1. {RATIO_FORMS}")),
    };
    let label = format!("{}:1", plain(parts, 12));
    if !(MIN_RATIO..=MAX_RATIO).contains(&parts) {
        return Err(format!("ratio: \"{shown}\" was read as {label} and is outside the limits, 8:1 to 200:1. Two-stroke engines use ratios such as 50:1, 40:1, 32:1 or 25:1."));
    }
    if turned {
        notes.push(format!("1:{0} was read as 1 part of oil to {0} parts of fuel, the same as {label}.", plain(parts, 12)));
    }
    Ok(Ratio { parts, label, step: None })
}

/// What an amount is of, if it says so: "5 L of petrol".
fn substance(words: &str) -> Option<Kind> {
    Some(match words {
        "fuel" | "petrol" | "gasoline" | "gas" => Kind::Fuel,
        "oil" => Kind::Oil,
        "mix" | "finished mix" | "fuel mix" => Kind::Mix,
        _ => return None,
    })
}

/// The unit, and if its country was given, and if it was a bare "oz".
fn unit(words: &[&str]) -> Option<(Unit, bool, bool)> {
    let country = |w: &str| match w {
        "us" | "(us)" => Some(Country::Us),
        "imp" | "(imp)" | "imperial" | "(imperial)" | "uk" | "(uk)" => Some(Country::Imperial),
        _ => None,
    };
    let (given, name) = match words {
        [first, rest @ ..] if !rest.is_empty() && !first.starts_with('(') && country(first).is_some() => (country(first), rest),
        [rest @ .., last] if !rest.is_empty() && country(last).is_some() => (country(last), rest),
        _ => (None, words),
    };
    let c = given.unwrap_or(Country::Us);
    let (unit, ounce) = match name.join(" ").as_str() {
        "l" | "liter" | "liters" | "litre" | "litres" | "ltr" => (Unit::Litre, false),
        "ml" | "milliliter" | "milliliters" | "millilitre" | "millilitres" | "cc" => (Unit::Ml, false),
        "gal" | "gals" | "gallon" | "gallons" => (Unit::Gal(c), false),
        "fl oz" | "floz" | "fluid ounce" | "fluid ounces" => (Unit::FlOz(c), false),
        "oz" | "ounce" | "ounces" => (Unit::FlOz(c), true),
        _ => return None,
    };
    let metric = matches!(unit, Unit::Litre | Unit::Ml);
    // There is no "US litre".
    (!metric || given.is_none()).then_some((unit, metric || given.is_some(), ounce))
}

pub fn amount(text: &str, kind: Kind, notes: &mut Vec<String>) -> Result<Amount, String> {
    let (s, name) = clean("amount", text, notes)?;
    let shown = shorten(&s, 40);
    let wrong = || format!("amount: \"{shown}\" could not be read as one volume. {AMOUNT_FORMS}");
    if s.contains(['/', '½', '¼', '¾', '⅓', '⅔']) {
        return Err(format!("amount: \"{shown}\" has a fraction or a slash. Write a decimal number and one unit, for example 2.5 US gal."));
    }
    let end = s.rfind(|c: char| c.is_ascii_digit()).ok_or_else(wrong)? + 1;
    let (digits, rest) = s.split_at(end);
    if let Some(positive) = digits.strip_prefix(is_minus) {
        if number(positive.trim()).is_some() {
            return Err(format!("amount: \"{shown}\" is below zero. {AMOUNT_FORMS}"));
        }
    }
    let (value, parsed) = number(digits).ok_or_else(|| {
        if digits.contains(',') && digits.chars().all(|c| c.is_ascii_digit() || c == ',' || c == '.') {
            return format!("amount: in \"{shown}\" it is not clear if the comma is a decimal mark or separates thousands. Write the number with a decimal point and without separators, for example 2000 mL or 2.5 L.");
        }
        wrong()
    })?;

    // "2.5-gallon", "fl. oz." and "imp.gal"
    let rest = rest.trim();
    let rest = rest.strip_prefix(is_minus).filter(|r| r.starts_with(char::is_alphabetic)).unwrap_or(rest);
    let rest = rest.to_lowercase().replace("u.s.", "us").replace('.', " ").replace('(', " (").replace("( ", "(").replace(" )", ")");
    let words: Vec<&str> = rest.split_whitespace().collect();
    if words.is_empty() {
        return Err(format!("amount: \"{shown}\" has no unit. Write {0} L, {0} mL, {0} US gal or {0} imp gal, whichever it is.", plain(value, 12)));
    }
    // The unit, then perhaps "of petrol". The longest unit that fits.
    let found = (1..=words.len().min(4)).rev().find_map(|n| {
        let after = &words[n..];
        let after = after.strip_prefix(&["of"]).filter(|a| !a.is_empty()).unwrap_or(after);
        let of = if after.is_empty() { None } else { Some(substance(&after.join(" "))?) };
        unit(&words[..n]).map(|u| (u, of))
    });
    let ((unit, country_given, ounce), of) = found.ok_or_else(wrong)?;
    for said in [name.as_deref().and_then(substance), of].into_iter().flatten() {
        if said != kind {
            return Err(format!("amount: \"{}\" says {}, but amount_is is {}. Set amount_is to {}, or leave the word out.", shorten(text.trim(), 40), said.name(), kind.name(), said.name()));
        }
    }
    let ml = value * unit.ml();
    if value == 0.0 {
        return Err(format!("amount: the volume must be above zero. {AMOUNT_FORMS}"));
    }
    let good = |ml: f64| (MIN_ML..=MAX_ML).contains(&ml);
    let text = plain(value, 12);
    if !good(ml) {
        return Err(format!("amount: \"{shown}\" was read as {text} {} and is outside the limits, 1 mL to 10,000 L. {AMOUNT_FORMS}", unit.label()));
    }
    // 1.500 and 1,500: say so only if the other reading is possible too.
    let other = parsed.alternative.as_deref().and_then(|a| a.parse::<f64>().ok());
    if let (Some(other), Some(note)) = (other, parsed.note) {
        if good(other * unit.ml()) {
            notes.push(note);
        }
    }
    Ok(Amount { value, text, unit, country_given, ounce })
}
