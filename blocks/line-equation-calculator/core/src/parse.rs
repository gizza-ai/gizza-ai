//! Reads numbers, points and linear equations as exact fractions.
//!
//! Every value is a linear expression a*x + b*y + c, so a number is an expression without x and
//! y. Input with two common readings is refused, or gets a note that says which one was used.
use crate::{MAX_CHARS, MAX_DIGITS, MAX_NESTING};
use num_bigint::BigInt;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// Digits allowed while a value is worked out; the result has the stricter MAX_DIGITS.
const MAX_WORK_DIGITS: u32 = 100;

/// a*x + b*y + c
#[derive(Debug, Clone, PartialEq)]
pub struct Linear {
    pub x: Q,
    pub y: Q,
    pub c: Q,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub x: Q,
    pub y: Q,
}

impl Linear {
    fn number(c: Q) -> Self {
        Linear { x: Q::zero(), y: Q::zero(), c }
    }

    fn is_number(&self) -> bool {
        self.x.is_zero() && self.y.is_zero()
    }

    fn map(&self, f: impl Fn(&Q) -> Q) -> Self {
        Linear { x: f(&self.x), y: f(&self.y), c: f(&self.c) }
    }

    fn plus(&self, other: &Self) -> Self {
        Linear { x: &self.x + &other.x, y: &self.y + &other.y, c: &self.c + &other.c }
    }

    fn minus(&self, other: &Self) -> Self {
        self.plus(&other.map(|q| -q))
    }

    fn checked(self, digits: u32) -> Result<Self, String> {
        let limit = BigInt::from(10).pow(digits);
        if [&self.x, &self.y, &self.c].iter().any(|q| q.numer().abs() >= limit || *q.denom() >= limit) {
            return Err(too_long());
        }
        Ok(self)
    }
}

fn too_long() -> String {
    format!("A number is too long. As a fraction, it can have at most {MAX_DIGITS} digits above and {MAX_DIGITS} below the bar.")
}

#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Number { value: Q, whole: bool },
    /// A fraction written as one character, such as ½.
    Vulgar(Q),
    X,
    Y,
    Plus,
    Minus,
    Times,
    Slash,
    Open,
    Close,
    Equals,
}

#[derive(Debug, Clone)]
struct Token {
    kind: Kind,
    start: usize,
    end: usize,
}

const VULGAR: &[(char, u8, u8)] = &[
    ('½', 1, 2), ('⅓', 1, 3), ('⅔', 2, 3), ('¼', 1, 4), ('¾', 3, 4), ('⅕', 1, 5), ('⅖', 2, 5), ('⅗', 3, 5),
    ('⅘', 4, 5), ('⅙', 1, 6), ('⅚', 5, 6), ('⅐', 1, 7), ('⅛', 1, 8), ('⅜', 3, 8), ('⅝', 5, 8), ('⅞', 7, 8),
    ('⅑', 1, 9), ('⅒', 1, 10),
];

/// Part of the input for a message: shortened, without invisible characters.
fn quote(chars: &[char]) -> String {
    let short: String = chars.iter().take(40).map(|&c| if is_invisible(c) { '\u{FFFD}' } else { c }).collect();
    format!("“{}{}”", short.trim(), if chars.len() > 40 { "…" } else { "" })
}

fn is_invisible(c: char) -> bool {
    c.is_control() || (!c.is_ascii() && c.escape_debug().count() > 1)
}

fn is_minus(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2010}'..='\u{2014}')
}

struct Lexer<'a> {
    chars: &'a [char],
    at: usize,
    notes: &'a mut Vec<String>,
}

impl Lexer<'_> {
    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.at + ahead).copied()
    }

    fn is_digit(&self, ahead: usize) -> bool {
        self.peek(ahead).is_some_and(|c| c.is_ascii_digit())
    }

    fn run(mut self) -> Result<Vec<Token>, String> {
        let mut out = Vec::new();
        while let Some(c) = self.peek(0) {
            if c.is_whitespace() {
                self.at += 1;
                continue;
            }
            let start = self.at;
            let kind = if c.is_ascii_digit() || (c == '.' && self.is_digit(1)) {
                self.number()?
            } else if c.is_alphabetic() {
                self.letter()?
            } else {
                self.at += 1;
                symbol(c)?
            };
            out.push(Token { kind, start, end: self.at });
        }
        Ok(out)
    }

    /// x, y, and f(x) for y.
    fn letter(&mut self) -> Result<Kind, String> {
        let start = self.at;
        let mut ahead = self.at;
        let mut next = || loop {
            ahead += 1;
            match self.chars.get(ahead) {
                Some(c) if c.is_whitespace() => {}
                other => return other.copied(),
            }
        };
        let of_x = next() == Some('(') && matches!(next(), Some('x' | 'X')) && next() == Some(')');
        match self.chars[start] {
            name @ ('f' | 'F' | 'g' | 'G' | 'h' | 'H' | 'y' | 'Y') if of_x => {
                self.at = ahead + 1;
                // No other letter can be a factor, so only y(x) has a second reading.
                if matches!(name, 'y' | 'Y') {
                    let shown = quote(&self.chars[start..self.at]);
                    self.notes.push(format!("{shown} was read as y, a function of x, not as y times x."));
                }
                return Ok(Kind::Y);
            }
            'x' | 'X' => {
                self.at += 1;
                return Ok(Kind::X);
            }
            'y' | 'Y' => {
                self.at += 1;
                return Ok(Kind::Y);
            }
            _ => {}
        }
        while self.peek(0).is_some_and(|c| c.is_alphabetic()) {
            self.at += 1;
        }
        Err(format!(
            "{} is not supported. Use numbers, + - * / and parentheses, and in an equation the letters x and y. Write roots and constants such as pi as decimals.",
            quote(&self.chars[start..self.at])
        ))
    }

    fn number(&mut self) -> Result<Kind, String> {
        let start = self.at;
        // A comma or point belongs to the number if a digit follows it.
        while self.is_digit(0) || self.peek(0) == Some('.') || (self.peek(0) == Some(',') && self.is_digit(1)) {
            self.at += 1;
        }
        let raw: String = self.chars[start..self.at].iter().collect();
        let shown = quote(&self.chars[start..self.at]);
        if raw.contains("..") || self.peek(0) == Some('…') {
            return Err(format!("{shown} is not an exact number. Write a repeating decimal as a fraction: 1/3 for 0.333…."));
        }
        let plain = self.without_commas(&raw, &shown)?;
        let (whole, part) = plain.split_once('.').unwrap_or((&plain, ""));
        if part.contains('.') {
            return Err(format!("{shown} is not a number. Use one decimal point and no thousands separators, as in 1234.5."));
        }
        let mut shift = -(part.len() as i64);
        let mut has_exponent = false;
        if matches!(self.peek(0), Some('e' | 'E')) {
            let signed = self.peek(1).is_some_and(|c| c == '+' || is_minus(c));
            let first = 1 + usize::from(signed);
            if self.is_digit(first) {
                has_exponent = true;
                let down = self.peek(1).is_some_and(is_minus);
                self.at += first;
                let from = self.at;
                while self.is_digit(0) {
                    self.at += 1;
                }
                let digits: String = self.chars[from..self.at].iter().collect();
                let e = digits.parse::<i64>().ok().filter(|e| *e <= i64::from(MAX_WORK_DIGITS)).ok_or_else(too_long)?;
                shift += if down { -e } else { e };
            }
        }
        let digits: BigInt = format!("0{whole}{part}").parse().map_err(|_| format!("{shown} is not a number."))?;
        let power = BigInt::from(10).pow(shift.unsigned_abs() as u32);
        let value = if shift >= 0 { Q::from_integer(digits * power) } else { Q::new(digits, power) };
        // 0.333, 0.667: probably a rounded fraction.
        let sixes = part.strip_suffix('7').unwrap_or(part);
        let is_rounded = part.len() >= 3 && (part.bytes().all(|b| b == b'3') || sixes.bytes().all(|b| b == b'6'));
        if is_rounded && !has_exponent {
            self.notes.push(format!("{shown} was read as exactly this decimal. If it is a rounded fraction such as 1/3 or 2/3, enter the fraction."));
        } else if !has_exponent && !raw.contains(',') && part.len() == 3 && (1..=3).contains(&whole.len()) && !whole.starts_with('0') {
            self.notes.push(format!("{shown} was read as a decimal, not as {whole}{part}."));
        }
        let whole = !plain.contains('.') && !has_exponent;
        Ok(Kind::Number { value: Linear::number(value).checked(MAX_WORK_DIGITS)?.c, whole })
    }

    /// Thousands commas and decimal commas, if they can mean only one of the two.
    fn without_commas(&mut self, raw: &str, shown: &str) -> Result<String, String> {
        if !raw.contains(',') {
            return Ok(raw.to_string());
        }
        let (whole, part) = raw.split_once('.').map_or((raw, None), |(w, p)| (w, Some(p)));
        let groups: Vec<&str> = whole.split(',').collect();
        let is_grouped = (1..=3).contains(&groups[0].len()) && !groups[0].starts_with('0') && groups[1..].iter().all(|g| g.len() == 3);
        match (groups.as_slice(), part) {
            ([a, b], None) if is_grouped => Err(format!("{shown} could be {a}{b} or the decimal {a}.{b}. Write {a}{b} or {a}.{b}.")),
            ([a, b], None) if !a.is_empty() => {
                self.notes.push(format!("{shown} was read as the decimal {a}.{b}."));
                Ok(format!("{a}.{b}"))
            }
            (_, None) if is_grouped => Ok(raw.replace(',', "")),
            (_, Some(p)) if is_grouped && !p.is_empty() && !p.contains([',', '.']) => Ok(raw.replace(',', "")),
            _ => Err(format!("The comma in {shown} is not clear. Write decimals with a point and no thousands separators, as in 1234.5.")),
        }
    }
}

fn symbol(c: char) -> Result<Kind, String> {
    if let Some((_, n, d)) = VULGAR.iter().find(|v| v.0 == c) {
        return Ok(Kind::Vulgar(Q::new(BigInt::from(*n), BigInt::from(*d))));
    }
    Ok(match c {
        '+' => Kind::Plus,
        c if is_minus(c) => Kind::Minus,
        '*' | '×' | '·' | '⋅' | '∙' => Kind::Times,
        '/' | '÷' | '\u{2044}' | '\u{2215}' => Kind::Slash,
        '(' | '[' | '{' => Kind::Open,
        ')' | ']' | '}' => Kind::Close,
        '=' => Kind::Equals,
        '%' => return Err("Percent signs are not supported. A slope of 50% is 0.5 or 1/2.".into()),
        '°' => return Err("Enter the slope as a number, rise divided by run, not as an angle. A slope of 1 is 45 degrees.".into()),
        '^' | '²' | '³' => return Err("Powers are not supported. In the equation of a straight line, x and y have no exponent.".into()),
        '<' | '>' | '≤' | '≥' | '≠' => return Err("Inequalities are not supported. Enter an equation with one = sign.".into()),
        ',' | ';' => return Err(format!("“{c}” is not expected here. Enter one value or one equation, with a point in decimals.")),
        ':' => return Err("“:” is not supported. Write a ratio as a fraction, such as 3/4.".into()),
        c if is_invisible(c) => return Err(format!("The invisible character U+{:04X} is not supported. Delete it or type the value again.", c as u32)),
        c => return Err(format!("The character “{c}” is not supported. Use numbers, + - * / and parentheses, and in an equation x, y and =.")),
    })
}

/// The tokens of a value or an equation.
fn tokens(chars: &[char], notes: &mut Vec<String>) -> Result<Vec<Token>, String> {
    let tokens = Lexer { chars, at: 0, notes }.run()?;
    refuse_points(chars, &tokens)?;
    Ok(tokens)
}

/// (0,5) is the usual way to write a point, so in such a group a comma is not a decimal comma. In
/// a calculation such as (3,5 - 2)/3 or 2(x - 1,5) it is.
fn refuse_points(chars: &[char], tokens: &[Token]) -> Result<(), String> {
    let is_sign = |t: &Token| matches!(t.kind, Kind::Plus | Kind::Minus);
    let mut open = Vec::new();
    for (last, token) in tokens.iter().enumerate() {
        if token.kind == Kind::Open {
            open.push(last);
        }
        let Some(first) = (token.kind == Kind::Close).then(|| open.pop()).flatten() else { continue };
        // What is in this group, but not in a group inside it.
        let mut depth = 0;
        let own: Vec<&Token> = tokens[first + 1..last]
            .iter()
            .filter(|t| {
                depth -= i32::from(t.kind == Kind::Close);
                let is_own = depth == 0;
                depth += i32::from(t.kind == Kind::Open);
                is_own
            })
            .collect();
        let commas = own.iter().flat_map(|t| &chars[t.start..t.end]).filter(|c| **c == ',').count();
        let has_letter = tokens[first..last].iter().any(|t| matches!(t.kind, Kind::X | Kind::Y));
        let is_calculation = own.iter().skip_while(|t| is_sign(t)).any(|t| is_sign(t) || t.kind == Kind::Times);
        let is_everything = tokens[..first].iter().chain(&tokens[last + 1..]).all(|t| is_sign(t) || matches!(t.kind, Kind::Open | Kind::Close));
        if commas == 1 && !has_letter && (is_everything || !is_calculation) {
            let shown = quote(&chars[tokens[first].start..token.end]);
            return Err(format!("{shown} could be a point or a number with a comma. Enter one number, with a point in decimals, as in 1234.5."));
        }
    }
    Ok(())
}

struct Parser<'a> {
    chars: &'a [char],
    tokens: &'a [Token],
    at: usize,
    depth: usize,
    notes: &'a mut Vec<String>,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Kind> {
        self.tokens.get(self.at).map(|t| &t.kind)
    }

    /// The text of the tokens from `first` up to the current one.
    fn text(&self, first: usize) -> String {
        let end = self.at.min(self.tokens.len());
        match (self.tokens.get(first), end.checked_sub(1).and_then(|i| self.tokens.get(i))) {
            (Some(a), Some(b)) if a.start < b.end => quote(&self.chars[a.start..b.end]),
            _ => "it".into(),
        }
    }

    fn whole(mut self) -> Result<Linear, String> {
        let value = self.sum()?;
        match self.peek() {
            None => Ok(value),
            Some(Kind::Close) => Err("A closing parenthesis has no opening one.".into()),
            Some(_) => Err("Enter one equation with one = sign.".into()),
        }
    }

    fn sum(&mut self) -> Result<Linear, String> {
        let mut total = self.term()?;
        loop {
            let is_minus = match self.peek() {
                Some(Kind::Plus) => false,
                Some(Kind::Minus) => true,
                _ => return Ok(total),
            };
            self.at += 1;
            let next = self.term()?;
            total = if is_minus { total.minus(&next) } else { total.plus(&next) }.checked(MAX_WORK_DIGITS)?;
        }
    }

    /// Skips signs; true if the value after them changes its sign.
    fn signs(&mut self) -> bool {
        let mut negative = false;
        while let Some(Kind::Plus | Kind::Minus) = self.peek() {
            negative ^= self.peek() == Some(&Kind::Minus);
            self.at += 1;
        }
        negative
    }

    fn term(&mut self) -> Result<Linear, String> {
        let negative = self.signs();
        let first = self.at;
        // After 1/2 or 1 1/2 it is not clear what a factor without a sign belongs to.
        let (mut value, mut after_fraction) = self.factor()?;
        loop {
            match self.peek() {
                Some(Kind::Times) => {
                    self.at += 1;
                    let minus = self.signs();
                    let (factor, is_mixed) = self.factor()?;
                    value = product(&value, &factor)?;
                    if minus {
                        value = value.map(|q| -q);
                    }
                    after_fraction = is_mixed;
                }
                Some(Kind::Slash) => {
                    if after_fraction {
                        return Err(format!("A second division after {} is not clear. Use parentheses, such as (1/2)/3 or 1/(2/3).", self.text(first)));
                    }
                    self.at += 1;
                    let minus = self.signs();
                    let (divisor, is_mixed) = self.factor()?;
                    if is_mixed {
                        return Err(format!("{} is not clear. Put the mixed number in parentheses.", self.text(first)));
                    }
                    if !divisor.is_number() {
                        return Err("There is a division by x or y. Multiply it out first: y - 2 = 3(x - 1) instead of (y - 2)/(x - 1) = 3.".into());
                    }
                    if divisor.c.is_zero() {
                        return Err(format!("{} divides by zero.", self.text(first)));
                    }
                    let by = if minus { -divisor.c } else { divisor.c };
                    value = value.map(|q| q / &by);
                    after_fraction = true;
                }
                Some(Kind::X | Kind::Y | Kind::Open) => {
                    let before = self.text(first);
                    let next = self.at;
                    let (factor, _) = self.factor()?;
                    if after_fraction {
                        let all = self.text(first);
                        if !value.is_number() || factor.is_number() {
                            return Err(format!("{all} is not clear. Use * and parentheses, such as (1/2)*4 or 1/(2*4)."));
                        }
                        self.notes.push(format!("{all} was read as {before} times {}.", self.text(next)));
                        after_fraction = false;
                    }
                    value = product(&value, &factor)?;
                }
                Some(Kind::Number { .. } | Kind::Vulgar(_)) => {
                    self.at += 1;
                    return Err(format!("In {}, a sign is missing between two values. Write a product as 3x or 3*4, a number without spaces, and a mixed number as 1 1/2.", self.text(first)));
                }
                _ => break,
            }
            value = value.checked(MAX_WORK_DIGITS)?;
        }
        Ok(if negative { value.map(|q| -q) } else { value })
    }

    /// A number, x, y or a group, and whether it is a mixed number such as 1 1/2.
    fn factor(&mut self) -> Result<(Linear, bool), String> {
        let first = self.at;
        let Some(kind) = self.peek().cloned() else {
            return Err(if first == 0 { "A value is missing.".into() } else { format!("Something is missing after {}.", self.text(first - 1)) });
        };
        self.at += 1;
        let one = Q::one;
        Ok(match kind {
            Kind::X => (Linear { x: one(), y: Q::zero(), c: Q::zero() }, false),
            Kind::Y => (Linear { x: Q::zero(), y: one(), c: Q::zero() }, false),
            Kind::Vulgar(value) => (Linear::number(value), false),
            Kind::Number { value, whole } => {
                let rest: Vec<&Kind> = self.tokens[self.at..].iter().take(3).map(|t| &t.kind).collect();
                match rest.as_slice() {
                    [Kind::Vulgar(part), ..] if whole => {
                        let value = value + part;
                        self.at += 1;
                        (Linear::number(value), false)
                    }
                    [Kind::Number { value: n, whole: true }, Kind::Slash, Kind::Number { value: d, whole: true }] if whole && n < d => {
                        let value = value + n / d;
                        self.at += 3;
                        self.notes.push(format!("{} was read as a mixed number.", self.text(first)));
                        (Linear::number(value), true)
                    }
                    _ => (Linear::number(value), false),
                }
            }
            Kind::Open => {
                self.depth += 1;
                if self.depth > MAX_NESTING {
                    return Err(format!("Parentheses can be nested at most {MAX_NESTING} deep."));
                }
                let value = self.sum()?;
                match self.peek() {
                    Some(Kind::Close) => self.at += 1,
                    _ => return Err("A closing parenthesis is missing.".into()),
                }
                self.depth -= 1;
                (value, false)
            }
            Kind::Equals => return Err("A value is missing before the = sign.".into()),
            Kind::Close if first == 0 => return Err("A closing parenthesis has no opening one.".into()),
            _ => return Err(format!("A value is missing in {}.", self.text(first.saturating_sub(1)))),
        })
    }
}

fn product(a: &Linear, b: &Linear) -> Result<Linear, String> {
    match (a.is_number(), b.is_number()) {
        (true, _) => Ok(b.map(|q| q * &a.c)),
        (_, true) => Ok(a.map(|q| q * &b.c)),
        _ => Err("This is not a straight line: x or y is multiplied by x or y.".into()),
    }
}

/// The characters of a field, if it is not too long.
fn characters(text: &str) -> Result<Vec<char>, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("At most {MAX_CHARS} characters are allowed."));
    }
    Ok(text.chars().collect())
}

fn evaluate(chars: &[char], tokens: &[Token], notes: &mut Vec<String>) -> Result<Linear, String> {
    Parser { chars, tokens, at: 0, depth: 0, notes }.whole()
}

fn number_from(chars: &[char], notes: &mut Vec<String>) -> Result<Q, String> {
    let tokens = tokens(chars, notes)?;
    if tokens.iter().any(|t| matches!(t.kind, Kind::X | Kind::Y | Kind::Equals)) {
        return Err(format!("{} is not a number. An equation with x and y belongs in \"equation\".", quote(chars)));
    }
    Ok(evaluate(chars, &tokens, notes)?.checked(MAX_DIGITS)?.c)
}

pub fn number(text: &str, notes: &mut Vec<String>) -> Result<Q, String> {
    number_from(&characters(text)?, notes)
}

/// A slope; None if it is undefined, as for a vertical line.
pub fn slope(text: &str, notes: &mut Vec<String>) -> Result<Option<Q>, String> {
    match text.trim().to_lowercase().as_str() {
        "undefined" | "vertical" | "infinite" | "infinity" | "inf" | "∞" => return Ok(None),
        "horizontal" => return Ok(Some(Q::zero())),
        "none" | "no" | "no slope" => {
            return Err("“No slope” can mean two things. Enter 0 for a horizontal line or undefined for a vertical line.".into())
        }
        _ => {}
    }
    number(text, notes).map(Some).map_err(|e| if e.contains("divides by zero") { e + " For a vertical line, enter undefined." } else { e })
}

/// The equation as a*x + b*y + c = 0.
pub fn equation(text: &str, notes: &mut Vec<String>) -> Result<Linear, String> {
    let chars = characters(text)?;
    let tokens = tokens(&chars, notes)?;
    let mut functions = tokens.iter().filter(|t| t.kind == Kind::Y).map(|t| chars[t.start]).filter(|c| !matches!(c, 'y' | 'Y'));
    if let Some(f) = functions.next() {
        if let Some(g) = functions.find(|g| *g != f) {
            return Err(format!("The equation has two functions, {f}(x) and {g}(x). Only one can be the y of a line."));
        }
    }
    let has = |kind: Kind| tokens.iter().any(|t| t.kind == kind);
    let (has_x, has_y) = (has(Kind::X), has(Kind::Y));
    let Some(middle) = tokens.iter().position(|t| t.kind == Kind::Equals) else {
        let value = evaluate(&chars, &tokens, notes)?;
        if has_y || !has_x {
            return Err("The equation needs an = sign and x or y, as in y = 2x + 1, 3x - 2y = 6 or x = 4.".into());
        }
        notes.push(format!("There is no = sign, so {} was read as the right side of y = ….", quote(&chars)));
        return Linear { x: Q::zero(), y: Q::one(), c: Q::zero() }.minus(&value).checked(MAX_DIGITS);
    };
    if middle + 1 == tokens.len() {
        return Err("A value is missing after the = sign.".into());
    }
    let left = evaluate(&chars, &tokens[..middle], notes)?;
    let right = evaluate(&chars, &tokens[middle + 1..], notes)?;
    if !has_x && !has_y {
        return Err("The equation needs x or y, as in y = 2x + 1, 3x - 2y = 6 or x = 4.".into());
    }
    let is_just_x = middle == 1 && tokens[0].kind == Kind::X;
    if !has_y && !is_just_x {
        notes.push("The equation has no y, so it was read as a vertical line.".into());
    }
    left.minus(&right).checked(MAX_DIGITS)
}

/// The parts of `chars` between separators outside parentheses.
fn split(chars: &[char], is_separator: impl Fn(char) -> bool) -> Vec<&[char]> {
    let mut depth = 0i32;
    chars
        .split(|&c| {
            depth += i32::from(matches!(c, '(' | '[' | '{')) - i32::from(matches!(c, ')' | ']' | '}'));
            depth <= 0 && is_separator(c)
        })
        .collect()
}

fn words(chars: &[char]) -> Vec<&[char]> {
    split(chars, char::is_whitespace).into_iter().filter(|p| !p.is_empty()).collect()
}

fn trim(mut chars: &[char]) -> &[char] {
    while let [first, rest @ ..] = chars {
        if !first.is_whitespace() {
            break;
        }
        chars = rest;
    }
    while let [rest @ .., last] = chars {
        if !last.is_whitespace() {
            break;
        }
        chars = rest;
    }
    chars
}

/// The contents of the groups if the text is only groups in parentheses, such as (1, 2) (4, 3).
fn groups(chars: &[char]) -> Option<Vec<&[char]>> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0, 0);
    for (i, &c) in chars.iter().enumerate() {
        match c {
            '(' | '[' | '{' => {
                depth += 1;
                if depth == 1 {
                    start = i + 1;
                }
            }
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    out.push(&chars[start..i]);
                } else if depth < 0 {
                    return None;
                }
            }
            c if depth == 0 && !c.is_whitespace() && !matches!(c, ',' | ';') => return None,
            _ => {}
        }
    }
    let is_point = |g: &&[char]| split(g, |c| matches!(c, ',' | ';')).len() > 1 || words(g).len() == 2;
    (depth == 0 && !out.is_empty() && out.iter().all(is_point)).then_some(out)
}

/// One point, or two if both are in parentheses.
pub fn points(text: &str, notes: &mut Vec<String>) -> Result<Vec<Point>, String> {
    let all = characters(text)?;
    match groups(&all) {
        Some(g) if g.len() > 2 => Err(format!("{} points were found. A line needs two; to fit a line to more points, use a regression tool.", g.len())),
        Some(g) => g.into_iter().map(|p| point(p, notes)).collect(),
        None => Ok(vec![point(&all, notes)?]),
    }
}

fn point(chars: &[char], notes: &mut Vec<String>) -> Result<Point, String> {
    const HOW: &str = "Write a point as two numbers, such as (1, 2)";
    let chars = trim(chars);
    let shown = quote(chars);
    if chars.contains(&'=') {
        return Err(format!("{shown} is not a point. {HOW}. An equation belongs in \"equation\"."));
    }
    let mut parts = split(chars, |c| c == ';');
    if parts.len() == 1 {
        parts = split(chars, |c| c == ',');
        if parts.len() > 2 {
            return Err(format!("{shown} has {} commas, so it is not clear where x ends. {HOW}, with a point in decimals, or with a semicolon: (1,5; 2,5).", parts.len() - 1));
        }
        if let [a, b] = parts.as_slice() {
            // (1,500) and 1,234.5 could also be one number with a thousands comma: one to three
            // digits before the comma, which do not belong to a decimal, and three after it.
            let before = a.iter().rev().take_while(|c| c.is_ascii_digit()).count();
            let after = b.iter().take_while(|c| c.is_ascii_digit()).count();
            let (rest, whole) = a.split_at(a.len() - before);
            let is_whole = !matches!(rest.last(), Some('.' | 'e' | 'E'));
            if (1..=3).contains(&before) && whole[0] != '0' && is_whole && after == 3 {
                notes.push(format!("{shown} was read as a point with x and y, not as one number with a thousands comma."));
            }
        }
    }
    if parts.len() == 1 {
        parts = words(chars);
        if parts.len() == 2 && parts[1].contains(&'/') && !parts[0].contains(&'/') {
            return Err(format!("{shown} could be a point or a mixed number. {HOW}, with a comma."));
        }
    }
    let [x, y] = parts.as_slice() else {
        return Err(match parts.len() {
            0 | 1 => format!("{shown} is not a point with x and y. {HOW}."),
            n => format!("{shown} has {n} parts. {HOW}, with a comma between them."),
        });
    };
    if trim(x).is_empty() || trim(y).is_empty() {
        return Err(format!("x or y is missing in {shown}. {HOW}."));
    }
    let mut value = |part: &[char]| number_from(trim(part), notes).map_err(|e| if e.contains("is not supported. Use") { format!("{e} {HOW}.") } else { e });
    Ok(Point { x: value(x)?, y: value(y)? })
}
