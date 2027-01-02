//! The words of a pan: `two 9-inch round pans, 2 in deep` as tokens.
use crate::number::{lead, simple, starts_number, visible};
use gizza_ai_number_text::shorten;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    In,
    Cm,
    Mm,
}

impl Unit {
    pub fn cm(self) -> f64 {
        match self {
            Unit::In => 2.54,
            Unit::Cm => 1.0,
            Unit::Mm => 0.1,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Unit::In => "in",
            Unit::Cm => "cm",
            Unit::Mm => "mm",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Round,
    Square,
    Rectangular,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Token {
    Number { value: f64, whole: bool },
    /// A number of pans in words
    Count(u32),
    Times,
    Unit(Unit),
    Shape(Shape),
    Springform,
    Deep,
    Comma,
    /// More than one pan, without saying how many
    Plural,
    Dash,
    Other,
}

const COUNTS: [&str; 12] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
pub const MAX_COUNT: u32 = COUNTS.len() as u32;
pub const MAX_CHARS: usize = 100;
pub const EXAMPLES: &str = "Write for example 9x13 in, 9 in round, 20 cm square or two 9 in rounds";

/// The count as a word, for advice.
pub fn count_word(n: u32) -> &'static str {
    COUNTS.get((n as usize).wrapping_sub(1)).unwrap_or(&"two")
}

fn known(word: &str) -> Option<&'static [Token]> {
    use Token::*;
    Some(match word {
        "x" | "by" => &[Times],
        "in" | "inch" | "inches" => &[Unit(self::Unit::In)],
        "cm" | "cms" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => &[Unit(self::Unit::Cm)],
        "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => &[Unit(self::Unit::Mm)],
        "round" | "circle" | "circular" | "diameter" | "dia" | "ø" => &[Shape(self::Shape::Round)],
        "rounds" | "circles" => &[Shape(self::Shape::Round), Plural],
        "square" | "sq" => &[Shape(self::Shape::Square)],
        "squares" => &[Shape(self::Shape::Square), Plural],
        "rectangular" | "rectangle" | "rect" | "oblong" => &[Shape(self::Shape::Rectangular)],
        "rectangles" => &[Shape(self::Shape::Rectangular), Plural],
        "springform" => &[Springform],
        "springforms" => &[Springform, Plural],
        "deep" | "depth" | "high" | "height" | "tall" => &[Deep],
        "pans" | "tins" | "dishes" | "trays" | "layers" | "cakes" | "moulds" | "molds" => &[Plural],
        "pan" | "tin" | "dish" | "tray" | "layer" | "cake" | "mould" | "mold" | "baking" | "sheet" | "metal" | "glass" | "of" | "a" | "an" | "the" => &[Other],
        _ => return None,
    })
}

fn unknown(word: &str) -> String {
    match word {
        "loaf" | "bundt" | "tube" | "muffin" | "muffins" | "cupcake" | "cupcakes" | "pie" | "tart" | "oval" | "heart" | "ring" | "angel" | "hexagon" | "hexagonal" | "ramekin" | "ramekins" | "casserole" | "skillet" => {
            format!("\"{word}\" pans are not covered, because their size does not give their volume. If yours is a plain round or a box with straight sides, write only that, such as 9 in round or 9 x 5 in rectangular")
        }
        "half" | "quarter" | "full" | "jelly" | "roll" => "sheet and jelly roll pans differ by maker. Write the size inside the rim, such as 9x13 in or 13x18 in".into(),
        "radius" => "write the diameter, which is twice the radius, such as 9 in round".into(),
        "and" | "or" | "plus" => "write one size of pan. Several pans of the same size are fine, such as two 9 in rounds".into(),
        "to" | "into" => "write only one pan here, and the other one in the other field".into(),
        "about" | "around" | "approx" | "inside" | "outside" => format!("\"{word}\" is not understood at this place. {EXAMPLES}"),
        "m" | "ft" | "foot" | "feet" => "write the size in inches or cm, such as 9 in round or 23 cm round".into(),
        _ => format!("\"{}\" is not understood. {EXAMPLES}", shorten(word, 30)),
    }
}

pub struct Words {
    pub tokens: Vec<Token>,
    /// Numbers with a decimal comma, as written
    pub commas: Vec<(String, f64)>,
}

pub fn read(text: &str) -> Result<Words, String> {
    let chars: Vec<char> = text.chars().map(simple).collect();
    let (mut tokens, mut commas) = (Vec::new(), Vec::new());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if let Some(found) = lead(&chars[i..]) {
            let found = found?;
            let shown: String = chars[i..i + found.len].iter().collect();
            if found.comma {
                // 9,13 is rather two sides than 9.13.
                if shown.split(',').nth(1).is_some_and(|d| d.len() != 1) {
                    return Err(format!("\"{shown}\" is unclear. Write a decimal point, or x between two sides, such as 9 x 13 in"));
                }
                commas.push((shown, found.value));
            }
            tokens.push(Token::Number { value: found.value, whole: found.whole });
            i += found.len;
            if starts_number(&chars[i..]) {
                return Err(format!("the numbers are unclear. {EXAMPLES}"));
            }
            continue;
        }
        if c.is_alphabetic() {
            let word: String = chars[i..].iter().take_while(|c| c.is_alphabetic()).collect();
            i += word.chars().count();
            let word = word.to_lowercase();
            if let Some(n) = COUNTS.iter().position(|w| *w == word) {
                tokens.push(Token::Count(n as u32 + 1));
            } else {
                let found = known(&word).ok_or_else(|| unknown(&word))?;
                tokens.extend(found);
                // "9 in. round"
                if matches!(found, [Token::Unit(_)]) && chars.get(i) == Some(&'.') {
                    i += 1;
                }
            }
            continue;
        }
        i += 1;
        tokens.push(match c {
            ' ' => continue,
            '"' => Token::Unit(Unit::In),
            '\'' if chars.get(i) == Some(&'\'') => {
                i += 1;
                Token::Unit(Unit::In)
            }
            '*' => Token::Times,
            'ø' | 'Ø' | '⌀' => Token::Shape(Shape::Round),
            ',' | ';' => Token::Comma,
            // " -9 in" is a minus sign, "9-by-13" is not.
            '-' if starts_number(&chars[i..]) && !chars[..i - 1].last().is_some_and(|c| c.is_alphanumeric() || *c == '"') => {
                return Err(format!("a size cannot be negative. {EXAMPLES}"));
            }
            '-' => Token::Dash,
            ':' if tokens.last() == Some(&Token::Deep) => continue,
            '(' | ')' | '[' | ']' => return Err(format!("write one size, without the part in brackets. {EXAMPLES}")),
            '²' => return Err("write the sides or the diameter of the pan, not its area, such as 8 in square".into()),
            '+' | '&' => return Err(unknown("and")),
            c => return Err(format!("\"{c}\" is not understood. {EXAMPLES}")),
        });
    }
    Ok(Words { tokens, commas })
}

/// Takes off what is harmless: quotes, the field's own name with a colon, one mark at the end,
/// and "about", which gets a note.
pub fn tidy(text: &str, names: &[&str], notes: &mut Vec<String>) -> String {
    let clean: String = visible(text).chars().map(|c| if c.is_whitespace() { ' ' } else { c }).collect();
    let mut rest = unquote(clean.trim());
    rest = rest.strip_suffix(['.', ',', '?']).unwrap_or(rest).trim_end();
    if let Some((name, after)) = rest.split_once(':') {
        if names.iter().any(|n| n.eq_ignore_ascii_case(name.trim())) {
            rest = unquote(after.trim());
        }
    }
    for word in ["about ", "around ", "approximately ", "approx. ", "approx ", "ca. ", "~"] {
        if rest.get(..word.len()).is_some_and(|start| start.eq_ignore_ascii_case(word)) {
            rest = rest[word.len()..].trim_start();
            notes.push(format!("\"{}\" was left out: the calculation is for exactly {}.", word.trim(), shorten(rest, 40)));
            break;
        }
    }
    rest.to_string()
}

fn unquote(text: &str) -> &str {
    for (open, close) in [('"', '"'), ('\'', '\''), ('“', '”'), ('`', '`')] {
        if let Some(inner) = text.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
            return inner.trim();
        }
    }
    text
}
