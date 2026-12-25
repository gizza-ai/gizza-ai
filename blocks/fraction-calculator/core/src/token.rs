//! Turns the typed text into tokens.
use crate::{checked, too_big, MAX_NUMBER_DIGITS};
use num_bigint::BigInt;
use num_rational::BigRational as Q;
use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Compare {
    Less,
    LessEqual,
    Equal,
    GreaterEqual,
    Greater,
    Versus,
}

impl Compare {
    pub fn holds(self, order: Ordering) -> Option<bool> {
        Some(match self {
            Compare::Less => order.is_lt(),
            Compare::LessEqual => order.is_le(),
            Compare::Equal => order.is_eq(),
            Compare::GreaterEqual => order.is_ge(),
            Compare::Greater => order.is_gt(),
            Compare::Versus => return None,
        })
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Compare::Less => "<",
            Compare::LessEqual => "<=",
            Compare::Equal => "=",
            Compare::GreaterEqual => ">=",
            Compare::Greater => ">",
            Compare::Versus => "vs",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    /// A number: how to show it, its value and whether it is written as a whole number.
    Number { text: String, value: Q, whole: bool },
    /// A fraction written as one sign, such as ½ or ⁵⁄₈.
    Fraction { top: BigInt, bottom: BigInt },
    Plus,
    Minus,
    Times,
    Of,
    Divide,
    Slash,
    Power,
    Open,
    Close,
    Compare(Compare),
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: Kind,
    pub start: usize,
    pub end: usize,
}

const SINGLE_FRACTIONS: &[(char, u8, u8)] = &[
    ('¼', 1, 4), ('½', 1, 2), ('¾', 3, 4), ('⅐', 1, 7), ('⅑', 1, 9), ('⅒', 1, 10), ('⅓', 1, 3), ('⅔', 2, 3),
    ('⅕', 1, 5), ('⅖', 2, 5), ('⅗', 3, 5), ('⅘', 4, 5), ('⅙', 1, 6), ('⅚', 5, 6), ('⅛', 1, 8), ('⅜', 3, 8),
    ('⅝', 5, 8), ('⅞', 7, 8), ('↉', 0, 3),
];

fn raised(c: char) -> Option<char> {
    "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().zip('0'..='9').find(|(s, _)| *s == c).map(|(_, d)| d)
}

fn lowered(c: char) -> Option<char> {
    "₀₁₂₃₄₅₆₇₈₉".chars().zip('0'..='9').find(|(s, _)| *s == c).map(|(_, d)| d)
}

pub fn integer(digits: &str) -> BigInt {
    digits.parse().unwrap_or_default()
}

/// Part of the input for a message, shortened.
pub fn quote(chars: &[char]) -> String {
    let short: String = chars.iter().take(40).collect();
    let dots = if chars.len() > 40 { "…" } else { "" };
    format!("“{short}{dots}”")
}

/// Characters that may not be visible get their code point only.
fn name(c: char) -> String {
    let code = format!("U+{:04X}", c as u32);
    if c.is_ascii_graphic() {
        format!("“{c}”")
    } else if c.is_control() || c.escape_debug().count() > 1 {
        code
    } else {
        format!("“{c}” ({code})")
    }
}

struct Reader<'a> {
    chars: &'a [char],
    at: usize,
    notes: &'a mut Vec<String>,
}

pub fn tokens(chars: &[char], notes: &mut Vec<String>) -> Result<Vec<Token>, String> {
    let mut r = Reader { chars, at: 0, notes };
    let mut out = Vec::new();
    while let Some(c) = r.peek(0) {
        if c.is_whitespace() {
            r.at += 1;
            continue;
        }
        let start = r.at;
        if raised(c).is_some() || c == '⁻' {
            r.superscript(&mut out)?;
            continue;
        }
        let kind = r.token(c)?;
        out.push(Token { kind, start, end: r.at });
    }
    Ok(out)
}

impl Reader<'_> {
    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.at + ahead).copied()
    }

    fn take(&mut self, digit: impl Fn(char) -> Option<char>) -> String {
        let mut out = String::new();
        while let Some(d) = self.peek(0).and_then(&digit) {
            out.push(d);
            self.at += 1;
        }
        out
    }

    fn token(&mut self, c: char) -> Result<Kind, String> {
        if c.is_ascii_digit() || c == '.' {
            return self.number();
        }
        if let Some((_, n, d)) = SINGLE_FRACTIONS.iter().find(|f| f.0 == c) {
            self.at += 1;
            return Ok(Kind::Fraction { top: BigInt::from(*n), bottom: BigInt::from(*d) });
        }
        if c.is_alphabetic() {
            return self.word();
        }
        let two = self.peek(1);
        let (kind, len) = match (c, two) {
            ('*', Some('*')) => (Kind::Power, 2),
            ('<', Some('=')) => (Kind::Compare(Compare::LessEqual), 2),
            ('>', Some('=')) => (Kind::Compare(Compare::GreaterEqual), 2),
            ('=', Some('=')) => (Kind::Compare(Compare::Equal), 2),
            ('≤', _) => (Kind::Compare(Compare::LessEqual), 1),
            ('≥', _) => (Kind::Compare(Compare::GreaterEqual), 1),
            ('<', _) => (Kind::Compare(Compare::Less), 1),
            ('>', _) => (Kind::Compare(Compare::Greater), 1),
            ('=', _) => (Kind::Compare(Compare::Equal), 1),
            ('+', _) => (Kind::Plus, 1),
            ('-' | '\u{2212}' | '\u{2010}' | '\u{2011}' | '\u{2013}', _) => (Kind::Minus, 1),
            ('*' | '×' | '·' | '⋅' | '∙', _) => (Kind::Times, 1),
            ('÷', _) => (Kind::Divide, 1),
            (':', _) => {
                self.note("“:” was read as division.");
                (Kind::Divide, 1)
            }
            ('/' | '\u{2044}' | '\u{2215}', _) => (Kind::Slash, 1),
            ('^', _) => (Kind::Power, 1),
            ('(' | '[' | '{', _) => (Kind::Open, 1),
            (')' | ']' | '}', _) => (Kind::Close, 1),
            ('%', _) => return Err("Percent signs are not supported, because 200 + 10% has two meanings. Write 10% as 10/100.".into()),
            (',' | ';', _) => return Err(format!("“{c}” is not expected here. Enter one calculation, such as 1 1/2 + 2/3, with a point in decimals.")),
            _ => return Err(format!("The character {} is not supported. Use numbers, + - * / ÷ ^ and parentheses.", name(c))),
        };
        self.at += len;
        Ok(kind)
    }

    fn note(&mut self, text: &str) {
        self.notes.push(text.to_string());
    }

    fn word(&mut self) -> Result<Kind, String> {
        let start = self.at;
        while self.peek(0).is_some_and(|c| c.is_alphabetic()) {
            self.at += 1;
        }
        let word: String = self.chars[start..self.at].iter().collect();
        match word.to_lowercase().as_str() {
            "x" => Ok(Kind::Times),
            "of" => Ok(Kind::Of),
            "vs" => Ok(Kind::Compare(Compare::Versus)),
            "and" => Err("“and” is not supported. Write a mixed number with a space, such as 1 1/2.".into()),
            _ => Err(format!("{} is not supported. Use numbers, + - * / ÷ ^ and parentheses; the letter x means times.", quote(&self.chars[start..self.at]))),
        }
    }

    /// ² is a power, but ⁵⁄₈ is a fraction.
    fn superscript(&mut self, out: &mut Vec<Token>) -> Result<(), String> {
        let start = self.at;
        let negative = self.peek(0) == Some('⁻');
        if negative {
            self.at += 1;
        }
        let digits = self.take(raised);
        if digits.is_empty() {
            return Err("“⁻” must be followed by a raised number, as in 2⁻³.".into());
        }
        let slash = self.peek(0);
        let next = self.peek(1);
        let stacked = match slash {
            Some('\u{2044}') => next.is_some_and(|c| lowered(c).is_some() || c.is_ascii_digit()),
            Some('/') => next.is_some_and(|c| lowered(c).is_some()),
            _ => false,
        };
        if stacked && !negative {
            self.at += 1;
            let bottom = self.take(|c| lowered(c).or(c.is_ascii_digit().then_some(c)));
            let kind = Kind::Fraction { top: integer(&digits), bottom: integer(&bottom) };
            out.push(Token { kind, start, end: self.at });
            return Ok(());
        }
        out.push(Token { kind: Kind::Power, start, end: start });
        if negative {
            out.push(Token { kind: Kind::Minus, start, end: start + 1 });
        }
        let value = Q::from_integer(integer(&digits));
        out.push(Token { kind: Kind::Number { text: digits, value, whole: true }, start, end: self.at });
        Ok(())
    }

    fn number(&mut self) -> Result<Kind, String> {
        let start = self.at;
        // A comma or point belongs to the number if a digit follows it.
        while self.peek(0).is_some_and(|c| {
            c.is_ascii_digit() || c == '.' || (c == ',' && self.peek(1).is_some_and(|n| n.is_ascii_digit()))
        }) {
            self.at += 1;
        }
        let raw: String = self.chars[start..self.at].iter().collect();
        let shown = quote(&self.chars[start..self.at]);
        if raw.contains("..") || self.peek(0) == Some('…') {
            return Err(format!("{shown} is not a number. Write a repeating decimal with its repeating digits in parentheses: 0.(3) for 0.333… or 0.1(6) for 0.1666…."));
        }
        let plain = ungroup(&raw, &shown)?;
        let (whole, part) = plain.split_once('.').unwrap_or((plain.as_str(), ""));
        if part.contains('.') || (whole.is_empty() && part.is_empty()) {
            return Err(format!("{shown} is not a number. Use one decimal point and no thousands points, as in 1234.5."));
        }
        if whole.len() + part.len() > MAX_NUMBER_DIGITS as usize {
            return Err(too_big());
        }
        let has_point = plain.contains('.');
        if has_point {
            if let Some(kind) = self.repeating(whole, part)? {
                return Ok(kind);
            }
        }
        if whole == "0" && !has_point && matches!(self.peek(0), Some('x' | 'X')) && self.peek(1).is_some_and(|c| c.is_ascii_hexdigit()) {
            return Err("“0x” starts a hexadecimal number, which is not supported. For a product, write 0 * 10.".into());
        }
        let exponent = self.exponent()?;
        let digits = integer(&format!("{whole}{part}"));
        let shift = exponent.unwrap_or(0) - part.len() as i64;
        let power = BigInt::from(10).pow(shift.unsigned_abs() as u32);
        let value = if shift >= 0 { Q::from_integer(digits * power) } else { Q::new(digits, power) };
        let looks_grouped = has_point && part.len() == 3 && (1..=3).contains(&whole.len()) && !whole.starts_with('0');
        if looks_grouped && exponent.is_none() {
            self.notes.push(format!("{plain} was read as a decimal, not as {whole}{part}."));
        }
        let whole_number = !has_point && exponent.is_none();
        let mut text = if whole.is_empty() { format!("0{plain}") } else { plain.trim_end_matches('.').to_string() };
        if let Some(e) = exponent {
            text += &format!("e{e}");
        }
        Ok(Kind::Number { text, value: checked(value)?, whole: whole_number })
    }

    /// e3, E-4. A letter e without digits is left for the caller.
    fn exponent(&mut self) -> Result<Option<i64>, String> {
        if !matches!(self.peek(0), Some('e' | 'E')) {
            return Ok(None);
        }
        let sign = match self.peek(1) {
            Some('-' | '\u{2212}') => -1,
            Some('+') => 1,
            _ => 0,
        };
        let skip = if sign == 0 { 1 } else { 2 };
        if !self.peek(skip).is_some_and(|c| c.is_ascii_digit()) {
            return Ok(None);
        }
        self.at += skip;
        let digits = self.take(|c| c.is_ascii_digit().then_some(c));
        match digits.parse::<i64>() {
            Ok(e) if e <= i64::from(MAX_NUMBER_DIGITS) => Ok(Some(if sign < 0 { -e } else { e })),
            _ => Err(too_big()),
        }
    }

    /// 0.1(6): the digits in parentheses repeat forever.
    fn repeating(&mut self, whole: &str, part: &str) -> Result<Option<Kind>, String> {
        if self.peek(0) != Some('(') {
            return Ok(None);
        }
        let mut end = 1;
        while self.peek(end).is_some_and(|c| c.is_ascii_digit()) {
            end += 1;
        }
        if end == 1 || self.peek(end) != Some(')') {
            return Ok(None);
        }
        let cycle: String = self.chars[self.at + 1..self.at + end].iter().collect();
        if whole.len() + part.len() + cycle.len() > MAX_NUMBER_DIGITS as usize {
            return Err(too_big());
        }
        self.at += end + 1;
        let all = integer(&format!("{whole}{part}{cycle}"));
        let head = integer(&format!("{whole}{part}"));
        let nines = BigInt::from(10).pow(cycle.len() as u32) - 1;
        let value = checked(Q::new(all - head, nines * BigInt::from(10).pow(part.len() as u32)))?;
        let whole = if whole.is_empty() { "0" } else { whole };
        let text = format!("{whole}.{part}({cycle})");
        self.notes.push(format!("{text} was read as a repeating decimal ({cycle} repeats), not as a product."));
        Ok(Some(Kind::Number { text, value, whole: false }))
    }
}

/// Remove thousands commas if they cannot mean anything else.
fn ungroup(raw: &str, shown: &str) -> Result<String, String> {
    if !raw.contains(',') {
        return Ok(raw.to_string());
    }
    let (whole, part) = raw.split_once('.').map_or((raw, None), |(w, p)| (w, Some(p)));
    let groups: Vec<&str> = whole.split(',').collect();
    let grouped = (1..=3).contains(&groups[0].len()) && !groups[0].starts_with('0') && groups[1..].iter().all(|g| g.len() == 3);
    let sure = groups.len() > 2 || part.is_some_and(|p| !p.is_empty());
    if grouped && sure && !part.is_some_and(|p| p.contains([',', '.'])) {
        return Ok(raw.replace(',', ""));
    }
    if grouped && groups.len() == 2 && part.is_none() {
        let (a, b) = (groups[0], groups[1]);
        return Err(format!("{shown} could be {a}{b} or the decimal {a}.{b}. Write {a}{b} or {a}.{b}."));
    }
    Err(format!("The comma in {shown} is not clear. Write decimals with a point and no thousands separators, as in 1234.5."))
}
