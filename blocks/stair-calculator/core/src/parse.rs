//! Reads one length with its unit, as an exact fraction of a millimetre.
use gizza_ai_number_text::{read, shorten};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Zero};

pub type Rat = BigRational;

/// Characters per field.
pub const MAX_CHARS: usize = 60;
/// Digits after the point.
pub const MAX_DECIMALS: usize = 6;

pub fn int(n: i64) -> Rat {
    Rat::from_integer(BigInt::from(n))
}

pub fn ratio(n: i64, d: i64) -> Rat {
    Rat::new(BigInt::from(n), BigInt::from(d))
}

/// 1 in = 25.4 mm exactly (international yard and pound agreement, 1959).
pub fn inch() -> Rat {
    ratio(127, 5)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Metre,
    Centimetre,
    Millimetre,
    Foot,
    Inch,
}
use Unit::*;

impl Unit {
    fn symbol(self) -> &'static str {
        match self {
            Metre => "m",
            Centimetre => "cm",
            Millimetre => "mm",
            Foot => "ft",
            Inch => "in",
        }
    }

    fn mm(self) -> Rat {
        match self {
            Metre => int(1000),
            Centimetre => int(10),
            Millimetre => int(1),
            Foot => inch() * int(12),
            Inch => inch(),
        }
    }

    fn is_metric(self) -> bool {
        !matches!(self, Foot | Inch)
    }

    fn from_word(word: &str) -> Option<Unit> {
        Some(match word {
            "m" | "meter" | "meters" | "metre" | "metres" => Metre,
            "cm" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => Centimetre,
            "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => Millimetre,
            "ft" | "foot" | "feet" => Foot,
            "in" | "inch" | "inches" => Inch,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug)]
pub struct Length {
    pub mm: Rat,
    pub metric: bool,
}

#[derive(Clone, Debug)]
enum Token {
    Number(String),
    /// Numerator, denominator: not zero, and smaller than 1.
    Fraction(i64, i64),
    /// True if it is a word, not a mark.
    Unit(Unit, bool),
    Dash,
    /// A comma or "and".
    And,
}

/// A token, and whether a space is in front of it.
type Spaced = (Token, bool);

fn is_dash(c: char) -> bool {
    matches!(c, '-' | '\u{2010}' | '\u{2011}' | '\u{2012}' | '\u{2013}' | '\u{2014}' | '\u{2212}' | '\u{fe63}' | '\u{ff0d}')
}

fn is_hidden(c: char) -> bool {
    matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}' | '\u{2066}'..='\u{2069}')
}

fn is_slash(c: char) -> bool {
    matches!(c, '/' | '\u{2044}' | '\u{2215}')
}

fn vulgar(c: char) -> Option<(i64, i64)> {
    Some(match c {
        '½' => (1, 2),
        '¼' => (1, 4),
        '¾' => (3, 4),
        '⅛' => (1, 8),
        '⅜' => (3, 8),
        '⅝' => (5, 8),
        '⅞' => (7, 8),
        _ => return None,
    })
}

/// One field: its name for messages, an example for its errors, and the text.
struct Field<'a> {
    name: &'a str,
    example: &'a str,
    shown: String,
}

impl Field<'_> {
    fn error(&self, problem: &str) -> String {
        format!("{}: {problem} Write {}.", self.name, self.example)
    }

    fn unclear(&self) -> String {
        self.error(&format!("\"{}\" could not be read as one length.", self.shown))
    }

    fn fraction(&self, n: &str, d: &str) -> Result<Token, String> {
        let part = |s: &str| s.parse::<i64>().ok().filter(|v| (1..=9999).contains(v));
        let (Some(top), Some(bottom)) = (part(n), part(d)) else {
            return Err(self.error(&format!("the fraction {}/{} could not be read. Use whole numbers from 1 to 9999.", shorten(n, 12), shorten(d, 12))));
        };
        if top >= bottom {
            return Err(self.error(&format!(
                "the fraction {n}/{d} is not less than 1. If a space is missing, put it between the whole number and the fraction, as in 7 3/4. Otherwise write it as a decimal number."
            )));
        }
        Ok(Token::Fraction(top, bottom))
    }

    fn tokens(&self, text: &str, notes: &mut Vec<String>) -> Result<Vec<Spaced>, String> {
        let chars: Vec<char> = text.chars().collect();
        let mut out: Vec<Spaced> = Vec::new();
        let mut spaced = false;
        let mut i = 0;
        let run = |from: usize, want: &dyn Fn(char) -> bool| chars[from..].iter().take_while(|c| want(**c)).count() + from;
        while i < chars.len() {
            let c = chars[i];
            let start = i;
            i += 1;
            if c.is_whitespace() {
                spaced = true;
                continue;
            }
            let token = if c.is_ascii_digit() || (c == '.' && chars.get(i).is_some_and(char::is_ascii_digit)) {
                i = run(start, &|c| c.is_ascii_digit() || matches!(c, '.' | ','));
                // In "9 ft 2, " the comma is not part of the number.
                while matches!(chars[i - 1], ',' | '.') {
                    i -= 1;
                }
                let number: String = chars[start..i].iter().collect();
                let slash = run(i, &char::is_whitespace);
                if chars.get(slash).copied().is_some_and(is_slash) {
                    let from = run(slash + 1, &char::is_whitespace);
                    i = run(from, &|c| c.is_ascii_digit());
                    let below: String = chars[from..i].iter().collect();
                    if chars.get(i).copied().is_some_and(is_slash) {
                        return Err(self.unclear());
                    }
                    self.fraction(&number, &below)?
                } else {
                    Token::Number(number)
                }
            } else if let Some((n, d)) = vulgar(c) {
                Token::Fraction(n, d)
            } else if matches!(c, '\'' | '′' | '’' | '‘' | '´' | '`' | 'ʹ' | 'ʼ' | '＇') {
                // Two single marks are an inch mark.
                if chars.get(i) == Some(&c) {
                    i += 1;
                    Token::Unit(Inch, false)
                } else {
                    Token::Unit(Foot, false)
                }
            } else if matches!(c, '"' | '″' | '”' | '“' | '„' | 'ʺ' | '＂') {
                Token::Unit(Inch, false)
            } else if is_dash(c) {
                Token::Dash
            } else if matches!(c, ',' | '&') {
                Token::And
            } else if c.is_alphabetic() {
                i = run(start, &char::is_alphabetic);
                let word: String = chars[start..i].iter().collect();
                let lower = word.to_lowercase();
                if lower == "and" {
                    Token::And
                } else if let Some(unit) = Unit::from_word(&lower) {
                    if chars.get(i) == Some(&'.') {
                        i += 1;
                    }
                    if unit.is_metric() && matches!(word.as_str(), "M" | "Mm" | "mM" | "Cm" | "cM") {
                        notes.push(format!("{}: \"{word}\" was read as {lower}.", self.name));
                    }
                    Token::Unit(unit, true)
                } else {
                    return Err(self.error(&format!("\"{}\" is not a unit this tool knows. Use mm, cm, m, ft or in, and no other words.", shorten(&word, 20))));
                }
            } else {
                return Err(self.error(&format!("\"{c}\" cannot be used here. This field takes one length, without a calculation or a second value.")));
            };
            out.push((token, spaced));
            spaced = false;
        }
        Ok(out)
    }

    /// A decimal number. A text with two readings is refused, or noted where one of them
    /// cannot be meant.
    fn decimal(&self, text: &str, unit: Unit, notes: &mut Vec<String>) -> Result<Rat, String> {
        let number = read(text).map_err(|_| self.error(&format!("\"{}\" could not be read as a number.", shorten(text, 30))))?;
        let (whole, decimals) = number.plain.split_once('.').unwrap_or((&number.plain, ""));
        if decimals.len() > MAX_DECIMALS {
            return Err(self.error(&format!("\"{}\" has more than {MAX_DECIMALS} decimals. Round it.", shorten(text, 30))));
        }
        let symbol = unit.symbol();
        let one_comma = text.matches(',').count() == 1 && !text.contains('.');
        if let Some(other) = &number.alternative {
            match (one_comma, unit) {
                (true, Millimetre) | (false, Metre | Centimetre) => {
                    notes.push(format!("{}: {text} {symbol} was read as {} {symbol}, not as {other} {symbol}.", self.name, number.plain));
                }
                // 7.714 in is a decimal number for everybody who uses inches.
                (false, Foot | Inch) => {}
                _ => {
                    return Err(format!(
                        "{}: \"{text}\" can mean {} or {other}. Write {} {symbol} or {other} {symbol}.",
                        self.name,
                        number.plain,
                        // 2.700 would be refused again
                        if decimals.is_empty() { whole.to_string() } else { format!("{whole}.{}", if decimals.trim_end_matches('0').is_empty() { "0" } else { decimals.trim_end_matches('0') }) }
                    ));
                }
            }
        } else if one_comma && decimals.len() >= 3 {
            return Err(self.error(&format!("the comma in \"{}\" can be a decimal mark or a misplaced thousands separator. Use a point for decimals and no thousands separators.", shorten(text, 30))));
        }
        let digits: BigInt = format!("{whole}{decimals}").parse().map_err(|_| self.unclear())?;
        if unit == Foot {
            if let Some(inches) = decimals.parse::<u32>().ok().filter(|n| (1..=11).contains(n) && !decimals.starts_with('0')) {
                notes.push(format!("{}: {text} ft is a decimal number of feet. For {whole} feet {inches} inches write {whole}' {inches}\".", self.name));
            }
        }
        Ok(Rat::new(digits, BigInt::from(10).pow(decimals.len() as u32)))
    }

    /// The numbers in front of one unit: `3`, `3.5`, `3/4`, `7 3/4`, `7-3/4` or `2 700`.
    fn value(&self, parts: &[Spaced], unit: Unit, notes: &mut Vec<String>) -> Result<Rat, String> {
        match parts {
            [(Token::Number(n), _)] => self.decimal(n, unit, notes),
            [(Token::Fraction(n, d), _)] => Ok(ratio(*n, *d)),
            [(Token::Number(whole), _), (Token::Fraction(n, d), _)] | [(Token::Number(whole), _), (Token::Dash, false), (Token::Fraction(n, d), false)] => {
                if !whole.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(self.error(&format!("{} {n}/{d} has a point or comma and a fraction. Use one of them.", shorten(whole, 20))));
                }
                Ok(self.decimal(whole, unit, notes)? + ratio(*n, *d))
            }
            _ => {
                let numbers: Option<Vec<&str>> = parts.iter().map(|(t, _)| if let Token::Number(n) = t { Some(n.as_str()) } else { None }).collect();
                let joined = numbers.filter(|n| !n.is_empty()).map(|n| n.join(" "));
                match joined.and_then(|j| read(&j).ok().map(|n| (j, n))) {
                    Some((joined, n)) if unit.is_metric() && n.alternative.is_none() => {
                        notes.push(format!("{}: \"{joined}\" was read as one number, {}.", self.name, n.plain));
                        self.decimal(&n.plain, unit, notes)
                    }
                    _ if parts.iter().any(|(t, _)| matches!(t, Token::Dash)) => {
                        Err(self.error(&format!("the hyphen in \"{}\" is not clear: it can be a range, or feet and inches. Give one length, with a unit after each number.", self.shown)))
                    }
                    _ => Err(self.error(&format!("\"{}\" has more than one number in front of {}. Put a unit after each number, such as 9 ft 2 in.", self.shown, unit.symbol()))),
                }
            }
        }
    }
}

/// `name` and `example` are for the messages. The length is more than 0.
pub fn length(name: &str, example: &str, original: &str, notes: &mut Vec<String>) -> Result<Length, String> {
    let text: String = original.chars().filter(|c| !is_hidden(*c)).collect();
    let text = text.trim();
    let field = Field { name, example, shown: shorten(text, 30) };
    if text.chars().count() > MAX_CHARS {
        return Err(field.error(&format!("the text is longer than {MAX_CHARS} characters. Give one length.")));
    }
    if text.contains(['\n', '\r', '\t', ';']) {
        return Err(field.error("there is more than one value. Give one length."));
    }
    let text = text.strip_prefix('+').unwrap_or(text);
    if text.starts_with(is_dash) {
        return Err(field.error(&format!("\"{}\" is negative. A length must be more than 0.", field.shown)));
    }
    let mut groups: Vec<(Vec<Spaced>, Option<(Unit, bool)>)> = Vec::new();
    let mut parts: Vec<Spaced> = Vec::new();
    let mut separator = false;
    for (token, spaced) in field.tokens(text, notes)? {
        match token {
            Token::Unit(unit, word) => {
                // 108-inch
                if parts.len() > 1 && matches!(parts.last(), Some((Token::Dash, false))) && !spaced {
                    parts.pop();
                }
                if parts.is_empty() {
                    return Err(field.error(&format!("there is no number in front of {}.", unit.symbol())));
                }
                groups.push((std::mem::take(&mut parts), Some((unit, word))));
                separator = false;
            }
            // 9'-2" and 9 ft, 2 in
            Token::Dash | Token::And if parts.is_empty() => {
                if separator || groups.is_empty() {
                    return Err(field.unclear());
                }
                separator = true;
            }
            Token::And => return Err(field.unclear()),
            token => parts.push((token, spaced)),
        }
    }
    if separator && parts.is_empty() {
        return Err(field.unclear());
    }
    if !parts.is_empty() {
        match groups.last() {
            None => {
                let value = field.value(&parts, Foot, &mut Vec::new());
                return Err(if value.is_ok() {
                    format!("{name}: \"{}\" has no unit. Add mm, cm, m, ft or in. Write {example}.", field.shown)
                } else {
                    field.unclear()
                });
            }
            Some((_, Some((Foot, word)))) if !(*word && !parts[0].1 && !separator) => {
                notes.push(format!("{name}: the number after the feet has no unit and was read as inches."));
                groups.push((parts, Some((Inch, false))));
            }
            Some((_, unit)) => {
                let unit = unit.map_or("", |u| u.0.symbol());
                return Err(field.error(&format!("in \"{}\" the last number, after {unit}, has no unit. Give one length, with a unit after each number.", field.shown)));
            }
        }
    }
    let mut total = Rat::zero();
    let mut before: Option<(Unit, bool)> = None;
    for (parts, unit) in &groups {
        let Some((unit, _)) = *unit else { return Err(field.unclear()) };
        let value = field.value(parts, unit, notes)?;
        if let Some((larger, whole)) = before {
            if larger.is_metric() != unit.is_metric() {
                return Err(field.error("feet or inches and metric units are mixed. Use one of the two."));
            }
            if larger.mm() <= unit.mm() {
                return Err(field.error("there is more than one length, or a smaller unit comes first. Give one length."));
            }
            if !whole {
                return Err(field.error(&format!("the number of {} has a fraction or decimals, and a smaller unit follows. Use one of the two.", larger.symbol())));
            }
            if &value * unit.mm() >= larger.mm() {
                return Err(field.error(&format!("the {} after the {} are 1 {} or more. Check the numbers.", unit.symbol(), larger.symbol(), larger.symbol())));
            }
        }
        before = Some((unit, value.denom().is_one()));
        total += value * unit.mm();
    }
    let Some((unit, _)) = before else { return Err(field.error("the field is empty.")) };
    if total.is_zero() {
        return Err(field.error("the length must be more than 0."));
    }
    Ok(Length { mm: total, metric: unit.is_metric() })
}
