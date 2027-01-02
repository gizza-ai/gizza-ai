//! Reads "1920:1080", "3 to 4", "16x9", "3/4", "3/4:1/2" and "3:4 = 9:x".
//!
//! Text that has two common readings is rejected with a message that shows both, or gets a note.
use crate::{too_long, MAX_CHARS, MAX_NUMBER_DIGITS, MAX_TERMS};
use gizza_ai_fraction_calculator_core::{calculate, Outcome};
use num_bigint::BigInt;
use num_rational::BigRational as Q;
use num_traits::{Signed, Zero};

#[derive(Debug, Clone, PartialEq)]
pub enum Term {
    Known { text: String, value: Q },
    Unknown(String),
}

impl Term {
    pub fn text(&self) -> &str {
        match self {
            Term::Known { text, .. } | Term::Unknown(text) => text,
        }
    }

    pub fn value(&self) -> Option<&Q> {
        match self {
            Term::Known { value, .. } => Some(value),
            Term::Unknown(_) => None,
        }
    }
}

pub struct Input {
    pub left: Vec<Term>,
    pub right: Option<Vec<Term>>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Number,
    Slash,
    /// ":", "to" or "x"
    Sign(&'static str),
    Equals,
    Unknown,
}

#[derive(Debug, Clone)]
struct Token {
    kind: Kind,
    start: usize,
    end: usize,
}

const FRACTION_SIGNS: &str = "¼½¾⅐⅑⅒⅓⅔⅕⅖⅗⅘⅙⅚⅛⅜⅝⅞↉";
const RAISED: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹";
const LOWERED: &str = "₀₁₂₃₄₅₆₇₈₉";
const MINUS: &str = "-\u{2212}\u{2010}\u{2011}\u{2013}";
const COLONS: &str = ":\u{FF1A}\u{2236}";
const SLASHES: &str = "/\u{2044}\u{2215}";
const MONEY: &str = "$€£¥₹₽₩₺₿¢";

pub const EXAMPLES: &str = "Examples: 1920:1080, 4:6:8, 3 to 4, 3/4:1/2, 3:4 = 9:x.";

/// Zero-width characters come along when text is copied.
fn clean(input: &str) -> String {
    input.chars().filter(|c| !matches!(c, '\u{200B}' | '\u{2060}' | '\u{FEFF}')).collect::<String>().trim().to_string()
}

fn quote(text: &str) -> String {
    let short: String = text.chars().take(40).collect();
    let dots = if text.chars().count() > 40 { "…" } else { "" };
    format!("“{short}{dots}”")
}

/// Characters that may not be visible get their code point only.
fn name(c: char) -> String {
    if c.is_ascii_graphic() {
        format!("“{c}”")
    } else if c.is_control() || c.escape_debug().count() > 1 {
        format!("U+{:04X}", c as u32)
    } else {
        format!("“{c}” (U+{:04X})", c as u32)
    }
}

fn starts_number(c: char) -> bool {
    c.is_ascii_digit() || c == '.' || FRACTION_SIGNS.contains(c) || RAISED.contains(c)
}

fn digits_of(n: &BigInt) -> usize {
    n.magnitude().to_string().len()
}

/// One number: whole, decimal, fraction or mixed number. The fraction calculator reads it exactly.
fn number(text: &str, notes: &mut Vec<String>) -> Result<Q, String> {
    if text.contains(char::is_whitespace) && !text.contains(|c| SLASHES.contains(c) || FRACTION_SIGNS.contains(c)) {
        let joined: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        return Err(format!(
            "{} has a space and no sign between the numbers. Write {} for one number, or put “:” between two terms.",
            quote(text), quote(&joined)
        ));
    }
    let too_big = || format!("{} is too long. A number can have at most {MAX_NUMBER_DIGITS} digits, also above and below a fraction bar.", quote(text));
    let solved = calculate(text, None).map_err(|e| {
        // The fraction calculator takes whole calculations, so some of its advice does not fit here.
        if e.starts_with("A number gets too big") {
            too_big()
        } else if e.starts_with("There is no operator") {
            format!("{} is not one number. Write a mixed number as 1 1/2, or put “:” between two terms.", quote(text))
        } else {
            match e.split_once(" if it is one number, or ") {
                Some((start, _)) => format!("{start} if it is one number, or put “:” between two terms."),
                None => e,
            }
        }
    })?;
    let Outcome::Value(v) = solved.outcome else {
        return Err(format!("{} is not a number.", quote(text)));
    };
    let (Ok(top), Ok(bottom)) = (v.numerator.parse::<BigInt>(), v.denominator.parse::<BigInt>()) else {
        return Err(format!("{} is not a number.", quote(text)));
    };
    if digits_of(&top).max(digits_of(&bottom)) > MAX_NUMBER_DIGITS {
        return Err(too_big());
    }
    for note in solved.notes {
        if !notes.contains(&note) {
            notes.push(note);
        }
    }
    Ok(Q::new(top, bottom))
}

/// An amount for `split` or `scale_to`. Also returns the currency sign, if there is one.
pub fn amount(field: &str, input: &str, notes: &mut Vec<String>) -> Result<(Q, Option<char>), String> {
    let text = clean(input);
    if text.chars().count() > MAX_CHARS {
        return Err(too_long(field));
    }
    let signs: Vec<char> = text.chars().filter(|c| MONEY.contains(*c)).collect();
    if signs.len() > 1 {
        return Err(format!("{field} has more than one currency sign. Write one amount, such as $120."));
    }
    // "$120", "-$120", "120 €"
    let plain: String = match signs.first() {
        Some(sign) => {
            let (before, after) = text.split_once(*sign).unwrap_or((&text, ""));
            let (before, after) = (before.trim(), after.trim());
            if !before.is_empty() && !after.is_empty() && !before.chars().all(|c| MINUS.contains(c)) {
                return Err(format!("{field}: {} is not clear. Write the currency sign first or last, as in $120.50.", quote(&text)));
            }
            format!("{before}{after}")
        }
        None => text.clone(),
    };
    if plain.contains('%') {
        return Err(format!("{field}: percent signs are not supported. Write the amount itself, such as 120."));
    }
    let bad = |c: char| {
        !(starts_number(c) || c.is_whitespace() || LOWERED.contains(c) || SLASHES.contains(c) || MINUS.contains(c) || ",()eE+…".contains(c))
    };
    if plain.is_empty() || plain.contains(bad) {
        return Err(format!("{field}: {} is not a number. Write only the number, without a unit or name, such as 120, 99.50 or 3/4.", quote(&text)));
    }
    // One sign at the start and one in an exponent. Anything else would be a calculation.
    let mut last = ' ';
    for (i, c) in plain.chars().enumerate() {
        if (c == '+' || (MINUS.contains(c) && i > 0)) && !matches!(last, 'e' | 'E') {
            return Err(format!("{field}: {} is not one number. Write only the result, such as 120.", quote(&text)));
        }
        last = c;
    }
    Ok((number(&plain, notes).map_err(|e| format!("{field}: {e}"))?, signs.first().copied()))
}

struct Reader {
    chars: Vec<char>,
    tokens: Vec<Token>,
}

pub fn ratio(input: &str) -> Result<Input, String> {
    if input.chars().count() > MAX_CHARS {
        return Err(too_long("ratio"));
    }
    let text = clean(input);
    if text.is_empty() {
        return Err(format!("Enter a ratio or a proportion. {EXAMPLES}"));
    }
    let mut r = Reader { chars: text.chars().collect(), tokens: Vec::new() };
    r.tokenize()?;
    let mut notes = Vec::new();
    let mut sides: Vec<&[Token]> = r.tokens.split(|t| t.kind == Kind::Equals).collect();
    // "6:8 = ?" and "6:8 =" ask for the simplified ratio.
    if sides.len() == 2 && sides[1].iter().all(|t| r.text(t.start, t.end) == "?") && sides[1].len() < 2 {
        sides.pop();
    }
    if sides.len() > 2 {
        return Err("There is more than one “=”. Enter two ratios, such as 3:4 = 9:x.".into());
    }
    let left = r.side(sides[0], &mut notes)?;
    let right = match sides.get(1) {
        Some(tokens) => Some(r.side(tokens, &mut notes)?),
        None => None,
    };
    Ok(Input { left, right, notes })
}

impl Reader {
    fn text(&self, start: usize, end: usize) -> String {
        self.chars[start..end].iter().collect()
    }

    fn next_visible(&self, mut at: usize) -> Option<char> {
        while self.chars.get(at).is_some_and(|c| c.is_whitespace()) {
            at += 1;
        }
        self.chars.get(at).copied()
    }

    fn tokenize(&mut self) -> Result<(), String> {
        let mut at = 0;
        while let Some(&c) = self.chars.get(at) {
            if c.is_whitespace() {
                at += 1;
                continue;
            }
            let start = at;
            let next = self.chars.get(at + 1).copied();
            let kind = if starts_number(c) || MINUS.contains(c) {
                at = self.number_end(at)?;
                Kind::Number
            } else if c.is_alphabetic() {
                while self.chars.get(at).is_some_and(|c| c.is_alphabetic()) {
                    at += 1;
                }
                match self.word(start, at)? {
                    Some(kind) => kind,
                    None => continue,
                }
            } else {
                at += 1;
                match c {
                    '=' => Kind::Equals,
                    '\u{2237}' => Kind::Equals,
                    '?' => Kind::Unknown,
                    '×' => Kind::Sign("x"),
                    _ if COLONS.contains(c) && next.is_some_and(|n| COLONS.contains(n)) => {
                        at += 1;
                        Kind::Equals
                    }
                    _ if COLONS.contains(c) => Kind::Sign(":"),
                    _ if SLASHES.contains(c) => Kind::Slash,
                    _ => return Err(self.unsupported(c)),
                }
            };
            self.tokens.push(Token { kind, start, end: at });
        }
        Ok(())
    }

    fn unsupported(&self, c: char) -> String {
        match c {
            '%' => "Percent signs are not supported. Write the numbers only: 40:60, or n:90 = 75:100 for 75% of 90.".into(),
            ',' | ';' => format!("“{c}” is not expected here. Put “:” between terms and a point in decimals, as in 1.5:2:4."),
            '(' | ')' => "Parentheses are only for the repeating digits of a decimal, as in 0.1(6). Write 3/4:1/2 without parentheses.".into(),
            '÷' | '*' | '+' | '^' | '·' => format!("“{c}” is not a ratio sign. Put “:” between the terms. {EXAMPLES}"),
            _ if MONEY.contains(c) => "Leave out currency signs in the ratio, as in 1.50:2.25. An amount such as $120 goes into split.".into(),
            _ => format!("The character {} is not supported. {EXAMPLES}", name(c)),
        }
    }

    /// Where the number that starts at `at` ends. A space belongs to it if more digits follow, as
    /// in 1 1/2; a slash is a separate token, except in ⁵⁄₈.
    fn number_end(&self, mut at: usize) -> Result<usize, String> {
        let get = |i: usize| self.chars.get(i).copied();
        let digit = |i: usize| get(i).is_some_and(|c| c.is_ascii_digit());
        if get(at).is_some_and(|c| MINUS.contains(c)) {
            at += 1;
            while get(at).is_some_and(char::is_whitespace) {
                at += 1;
            }
            if !get(at).is_some_and(starts_number) {
                return Err("A minus sign must be followed by a number, as in -4:6.".into());
            }
        }
        let start = at;
        while let Some(c) = get(at) {
            let raised_before = at > start && RAISED.contains(self.chars[at - 1]);
            if starts_number(c) || LOWERED.contains(c) || c == '…' || (c == ',' && digit(at + 1)) || (SLASHES.contains(c) && raised_before) {
                at += 1;
            } else if matches!(c, 'e' | 'E') && at > start && (digit(at + 1) || (get(at + 1).is_some_and(|s| s == '+' || MINUS.contains(s)) && digit(at + 2))) {
                at += 2;
            } else if c == '(' && at > start && self.chars[start..at].contains(&'.') {
                let mut end = at + 1;
                while digit(end) {
                    end += 1;
                }
                if end == at + 1 || get(end) != Some(')') {
                    return Err(self.unsupported('('));
                }
                at = end + 1;
            } else if c.is_whitespace() && self.next_visible(at).is_some_and(starts_number) {
                while get(at).is_some_and(char::is_whitespace) {
                    at += 1;
                }
            } else {
                break;
            }
        }
        Ok(at)
    }

    /// None for "is" in "is to".
    fn word(&self, start: usize, end: usize) -> Result<Option<Kind>, String> {
        let word = self.text(start, end);
        let last = self.tokens.last().map(|t| &t.kind);
        let after_term = matches!(last, Some(Kind::Number | Kind::Unknown));
        let shown = quote(&word);
        Ok(Some(match word.to_lowercase().as_str() {
            "to" => Kind::Sign("to"),
            "as" => Kind::Equals,
            "is" => return Ok(None),
            "x" if after_term && self.next_visible(end).is_some_and(|c| starts_number(c) || c == '?' || c.is_alphabetic() || MINUS.contains(c)) => Kind::Sign("x"),
            "in" | "of" | "out" | "per" | "and" => {
                return Err(format!(
                    "{shown} can mean two things: 1 in 4 is a part of a whole, which is 1:3 as parts and 1:4 as part to whole. Write the ratio you mean with “:”."
                ))
            }
            _ if after_term && last == Some(&Kind::Number) => {
                return Err(format!(
                    "{shown} after a number is not supported. Convert all terms to the same unit and leave the unit out, as in 300:500. An unknown stands alone: 3:4 = 9:x."
                ))
            }
            _ if end - start == 1 => Kind::Unknown,
            _ => return Err(format!("{shown} is not supported. {EXAMPLES}")),
        }))
    }

    fn side(&self, tokens: &[Token], notes: &mut Vec<String>) -> Result<Vec<Term>, String> {
        let (Some(first), Some(last)) = (tokens.first(), tokens.last()) else {
            return Err("There is no ratio on one side of “=”. Write two ratios, such as 3:4 = 9:x.".into());
        };
        let typed = self.text(first.start, last.end);
        let shown = quote(&typed);
        let mut signs = tokens.iter().filter_map(|t| match t.kind {
            Kind::Sign(s) => Some(s),
            _ => None,
        });
        let Some(sign) = signs.next() else {
            return self.slash_side(tokens, &typed, notes);
        };
        if let Some(other) = signs.find(|s| *s != sign) {
            return Err(format!("{shown} mixes “{sign}” and “{other}”. Use one sign between all terms, as in 2:3:4."));
        }
        let groups: Vec<&[Token]> = tokens.split(|t| matches!(t.kind, Kind::Sign(_))).collect();
        if groups.len() > MAX_TERMS {
            return Err(format!("A ratio can have at most {MAX_TERMS} terms. This one has {}.", groups.len()));
        }
        let terms: Vec<Term> = groups.iter().map(|g| self.term(g, &shown, notes)).collect::<Result<_, _>>()?;
        if sign == "x" {
            notes.push(format!("“x” between two numbers was read as the ratio sign: {shown} is {}.", spoken(&terms)));
        }
        Ok(terms)
    }

    fn term(&self, group: &[Token], side: &str, notes: &mut Vec<String>) -> Result<Term, String> {
        let (Some(first), Some(last)) = (group.first(), group.last()) else {
            return Err(format!("A term is missing in {side}. Write a number on both sides of each ratio sign, as in 3:4."));
        };
        let text = self.text(first.start, last.end);
        let kinds: Vec<&Kind> = group.iter().map(|t| &t.kind).collect();
        match kinds[..] {
            [Kind::Unknown] => return Ok(Term::Unknown(text)),
            [Kind::Number] => {}
            [Kind::Number, Kind::Slash, Kind::Number] => {
                if self.chars.get(last.start).is_some_and(|c| MINUS.contains(*c)) {
                    return Err(format!("Put the minus sign in front of the fraction: {} is written -1/2, not 1/-2.", quote(&text)));
                }
            }
            _ => return Err(unclear(&text, &kinds)),
        }
        let value = number(&text, notes)?;
        Ok(Term::Known { text, value })
    }

    /// Without another ratio sign, one slash is the ratio sign: 3/4 is 3 to 4.
    fn slash_side(&self, tokens: &[Token], typed: &str, notes: &mut Vec<String>) -> Result<Vec<Term>, String> {
        let shown = quote(typed);
        let kinds: Vec<&Kind> = tokens.iter().map(|t| &t.kind).collect();
        let slashes = kinds.iter().filter(|k| ***k == Kind::Slash).count();
        if slashes == 0 {
            return Err(match kinds[..] {
                [Kind::Unknown] => format!("{shown} alone is not a ratio. Write {typed}:1 = 3:4 for the value of 3 ÷ 4, or an unknown term as in 3:4 = 9:{typed}."),
                [_] => format!("{shown} is one term. A ratio needs at least two, such as {typed}:1. {EXAMPLES}", typed = short(typed)),
                _ => unclear(typed, &kinds),
            });
        }
        if slashes > 1 {
            return Err(format!("{shown} has more than one “/”, so it is not clear which one is the ratio sign. Use “:” between terms, as in 1/2:3/4 or 1:2:3."));
        }
        let [a, Token { kind: Kind::Slash, .. }, b] = tokens else {
            return Err(unclear(typed, &kinds));
        };
        let (left, right) = (self.text(a.start, a.end), self.text(b.start, b.end));
        if left.trim_start_matches(|c| MINUS.contains(c)).trim().contains(char::is_whitespace) {
            return Err(format!("{shown} looks like one mixed number. As a ratio, write {typed}:1, with “:” between terms.", typed = short(typed)));
        }
        let shown_text = format!("{left}:{right}");
        let terms = vec![self.term(std::slice::from_ref(a), &shown, notes)?, self.term(std::slice::from_ref(b), &shown, notes)?];
        if terms[1].value().is_some_and(Zero::is_zero) {
            return Err(format!("{shown} divides by 0. If you mean a ratio with a zero, write {}.", short(&shown_text)));
        }
        let mut note = format!("“/” was read as the ratio sign: {shown} is {}.", spoken(&terms));
        // 3 of 4 leaves 1, so the parts are 3:1.
        if let (Some(a), Some(b)) = (terms[0].value(), terms[1].value()) {
            if a.is_positive() && a < b && a.is_integer() && b.is_integer() && self.tokens.len() == 3 {
                note += &format!(" If you mean {a} out of {b} equal parts, the ratio of the parts is {a}:{}.", b - a);
            }
        }
        notes.push(note);
        Ok(terms)
    }
}

fn short(text: &str) -> String {
    quote(text).trim_matches(['“', '”']).to_string()
}

fn spoken(terms: &[Term]) -> String {
    let all: Vec<String> = terms.iter().map(|t| short(t.text())).collect();
    all.join(" to ")
}

fn unclear(text: &str, kinds: &[&Kind]) -> String {
    let shown = quote(text);
    if kinds.iter().filter(|k| ***k == Kind::Slash).count() > 1 {
        return format!("{shown} has more than one “/”. Write one fraction for each term, as in 1/2:3/4, or “:” between all terms, as in 1:2:3.");
    }
    if kinds.contains(&&Kind::Unknown) {
        return format!("{shown} is not clear. An unknown must be a whole term, without a number next to it, as in 3:4 = 9:x.");
    }
    format!("{shown} has no ratio sign between two numbers, or a fraction is not complete. {EXAMPLES}")
}
