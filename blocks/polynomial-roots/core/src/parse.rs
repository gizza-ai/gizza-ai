//! Reads a coefficient list or an expression in one variable.
use crate::{MAX_CHARS, MAX_DEGREE};
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Zero};
use std::iter::Peekable;
use std::vec::IntoIter;

pub const MAX_DIGITS: usize = 50;
pub const MAX_EXPONENT: i64 = 150;
/// Largest size of a coefficient while an expression is multiplied out.
const MAX_BITS: u64 = 4000;
/// Largest number of coefficient products while an expression is multiplied out.
const MAX_PRODUCTS: usize = 200_000;
const MAX_NESTING: usize = 50;

/// Coefficients, lowest power first. The last one may be zero.
pub struct Parsed {
    pub coefficients: Vec<Q>,
    pub variable: char,
    pub is_list: bool,
}

pub fn parse(input: &str, lowest_first: bool) -> Result<Parsed, String> {
    if input.chars().count() > MAX_CHARS {
        return Err(format!("The input is longer than {MAX_CHARS} characters."));
    }
    let text = normalize(input)?;
    let text = text.trim();
    if text.is_empty() {
        return Err("Enter the coefficients from the highest power to the constant, such as 1, -6, 11, -6, or a polynomial such as x^3 - 6x^2 + 11x - 6.".into());
    }
    if is_expression(text) {
        return expression(text);
    }
    let mut coefficients = list(text)?;
    if !lowest_first {
        coefficients.reverse();
    }
    if coefficients.len() > MAX_DEGREE + 1 {
        return Err(format!("There are {} coefficients. The highest supported degree is {MAX_DEGREE}, which has {}.", coefficients.len(), MAX_DEGREE + 1));
    }
    Ok(Parsed { coefficients, variable: 'x', is_list: true })
}

/// Replace typographic signs with plain ones and superscript digits with ^.
fn normalize(input: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut raised = false;
    for c in input.chars() {
        let power = "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|s| s == c);
        if let Some(d) = power {
            if !raised {
                out.push('^');
            }
            out.push_str(&d.to_string());
        } else {
            match c {
                '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' => out.push('-'),
                '·' | '×' | '⋅' | '∙' => out.push('*'),
                '⁄' | '∕' | '÷' => out.push('/'),
                '\u{feff}' | '\u{200b}' => {}
                '⁻' => return Err("A power must be a whole number from 0, so negative powers are not possible in a polynomial.".into()),
                _ => out.push(c),
            }
        }
        raised = power.is_some();
    }
    Ok(out.replace("**", "^"))
}

fn is_expression(text: &str) -> bool {
    let c: Vec<char> = text.chars().collect();
    (0..c.len()).any(|i| match c[i] {
        '^' | '(' | ')' | '*' | '=' => true,
        'e' | 'E' => !(i > 0 && (c[i - 1].is_ascii_digit() || c[i - 1] == '.') && has_exponent(&c[i + 1..])),
        other => other.is_alphabetic(),
    })
}

/// True if this continues a number after its e, as in 1e5 or 1e-5.
fn has_exponent(rest: &[char]) -> bool {
    match rest {
        ['+' | '-', d, ..] | [d, ..] => d.is_ascii_digit(),
        [] => false,
    }
}

const SEPARATE: &str = "Put a comma and a space between coefficients, write decimals with a point, and leave out thousands separators.";

fn list(text: &str) -> Result<Vec<Q>, String> {
    let text = text.strip_prefix('[').and_then(|t| t.strip_suffix(']')).unwrap_or(text).trim();
    let separator = [';', ','].into_iter().find(|s| text.contains(*s));
    let tokens: Vec<&str> = match separator {
        Some(s) => text.split(s).map(str::trim).collect(),
        None => text.split_whitespace().collect(),
    };
    // "1,500, 3": the first comma may belong to a number.
    let c: Vec<char> = text.chars().collect();
    let tight = |i: usize| i > 0 && c[i - 1].is_ascii_digit() && c.get(i + 1).is_some_and(char::is_ascii_digit);
    let commas: Vec<usize> = (0..c.len()).filter(|&i| c[i] == ',').collect();
    let first = commas.iter().find(|&&i| tight(i));
    let spaced = commas.iter().any(|&i| c.get(i + 1).is_some_and(|n| n.is_whitespace()) || (i > 0 && c[i - 1].is_whitespace()));
    if let (Some(&i), true) = (first, spaced || separator == Some(';')) {
        let around: String = c[i - 1..=i + 1].iter().collect();
        return Err(format!("The comma in \"{around}\" could separate two coefficients or be part of one number. {SEPARATE}"));
    }
    let mut out = vec![];
    for token in tokens {
        if token.is_empty() {
            return Err("There is an empty place between separators. Write 0 for a power that is missing.".into());
        }
        if token.contains(',') || token.split_whitespace().count() > 1 {
            return Err(format!("\"{}\" is not one number. {SEPARATE}", short(token)));
        }
        if matches!(token, "-" | "+") {
            return Err("A sign stands alone. Write it directly before its number, such as -6.".into());
        }
        let digits = token.trim_start_matches(['+', '-']);
        if digits.len() > 1 && digits.starts_with('0') && digits.chars().all(|c| c.is_ascii_digit()) && digits.contains(|c| c != '0')
            || digits.len() > 1 && digits.chars().all(|c| c == '0')
        {
            return Err(format!("\"{}\" looks like part of a number with thousands separators. {SEPARATE}", short(token)));
        }
        out.push(coefficient(token)?);
    }
    Ok(out)
}

fn short(token: &str) -> String {
    let start: String = token.chars().take(30).collect();
    if start.len() < token.len() { start + "..." } else { start }
}

/// A number or a fraction of two numbers, with an optional sign.
fn coefficient(token: &str) -> Result<Q, String> {
    let bad = || format!("\"{}\" is not a number. Use numbers such as -6, 0.25, 1/3 or 2e-5.", short(token));
    let (negative, rest) = match token.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, token.strip_prefix('+').unwrap_or(token)),
    };
    let mut parts = rest.split('/');
    let mut value = number(parts.next().unwrap_or(""))?.ok_or_else(bad)?;
    if let Some(d) = parts.next() {
        let d = number(d)?.ok_or_else(bad)?;
        if d.is_zero() {
            return Err(format!("\"{}\" divides by zero.", short(token)));
        }
        value /= d;
    }
    if parts.next().is_some() {
        return Err(bad());
    }
    Ok(if negative { -value } else { value })
}

/// An unsigned decimal number, exactly. None if it is not one.
fn number(text: &str) -> Result<Option<Q>, String> {
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((m, e)) => (m, Some(e)),
        None => (text, None),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let plain = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if !plain(whole) || !plain(fraction) || whole.len() + fraction.len() == 0 {
        return Ok(None);
    }
    let power = match exponent {
        None => 0,
        Some(e) => {
            let digits = e.strip_prefix(['+', '-']).unwrap_or(e);
            if digits.is_empty() || !plain(digits) {
                return Ok(None);
            }
            e.parse::<i64>().unwrap_or(i64::MAX)
        }
    };
    let joined = format!("{whole}{fraction}");
    let digits = joined.trim_start_matches('0');
    if digits.is_empty() {
        return Ok(Some(Q::zero()));
    }
    if digits.trim_end_matches('0').len() > MAX_DIGITS {
        return Err(format!("\"{}\" has more than {MAX_DIGITS} significant digits.", short(text)));
    }
    let shift = power.saturating_sub(fraction.len() as i64);
    if shift.saturating_add(digits.len() as i64).abs() > MAX_EXPONENT {
        return Err(format!("\"{}\" is too large or too small. Numbers can go from 1e-{MAX_EXPONENT} to 1e{MAX_EXPONENT}.", short(text)));
    }
    let m = digits.parse::<BigInt>().unwrap_or_default();
    let scale = BigInt::from(10).pow(shift.unsigned_abs() as u32);
    Ok(Some(if shift < 0 { Q::new(m, scale) } else { Q::from(m * scale) }))
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(Q),
    Variable,
    Sign(char),
}

fn expression(text: &str) -> Result<Parsed, String> {
    // "f(x) =" and "y =" only name the polynomial.
    let mut text = text;
    if let Some((left, right)) = text.split_once('=') {
        let name: Vec<char> = left.chars().filter(|c| !c.is_whitespace()).collect();
        let named = match name[..] {
            [f, '(', v, ')'] => f.is_alphabetic() && v.is_alphabetic() && f != v,
            ['y'] => right.contains(|c: char| c.is_alphabetic() && c != 'y'),
            _ => false,
        };
        if named {
            text = right;
        }
    }
    let (tokens, variable) = tokenize(text)?;
    let mut p = Parser { tokens: tokens.into_iter().peekable(), depth: 0, products: 0 };
    let mut value = p.sum()?;
    if p.accept('=') {
        value = add(value, p.sum()?, true)?;
    }
    match p.tokens.next() {
        None => {}
        Some(Token::Sign('=')) => return Err("There is more than one equals sign.".into()),
        Some(Token::Sign(')')) => return Err("A closing bracket has no opening bracket.".into()),
        Some(Token::Sign('^')) => return Err("A power of a power needs brackets, such as (x^2)^3.".into()),
        Some(_) => return Err("Two parts of the expression have no operator between them. Write x^2 for a power and 2*3 for a product.".into()),
    }
    Ok(Parsed { coefficients: value, variable: variable.unwrap_or('x'), is_list: false })
}

fn tokenize(text: &str) -> Result<(Vec<Token>, Option<char>), String> {
    let c: Vec<char> = text.chars().collect();
    let (mut out, mut variable, mut i) = (vec![], None, 0);
    while i < c.len() {
        let start = i;
        if c[i].is_ascii_digit() || c[i] == '.' {
            while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.') {
                i += 1;
            }
            if i < c.len() && matches!(c[i], 'e' | 'E') && has_exponent(&c[i + 1..]) {
                i += 2;
                while i < c.len() && c[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let word: String = c[start..i].iter().collect();
            out.push(Token::Number(number(&word)?.ok_or_else(|| format!("\"{}\" is not a number.", short(&word)))?));
            continue;
        }
        i += 1;
        if c[start].is_whitespace() {
            continue;
        }
        if c[start].is_alphabetic() {
            while i < c.len() && c[i].is_alphabetic() {
                i += 1;
            }
            let word: String = c[start..i].iter().collect();
            if i - start > 1 {
                return Err(format!("\"{}\" is not supported. Use one variable, such as x, and numbers such as 0.25 or 1/3.", short(&word)));
            }
            match c[start] {
                'i' | 'j' => return Err("Complex coefficients are not supported. For a variable, use another letter than i or j, such as x.".into()),
                'e' | 'E' => return Err("The letter e could be Euler's number or a variable. Write the number as a decimal, or use another letter, such as x.".into()),
                v if variable.is_some_and(|w| w != v) => {
                    return Err(format!("There are two variables, {} and {v}. Use only one.", variable.unwrap_or('x')));
                }
                v => variable = Some(v),
            }
            out.push(Token::Variable);
            continue;
        }
        out.push(Token::Sign(match c[start] {
            '[' | '{' => '(',
            ']' | '}' => ')',
            s @ ('+' | '-' | '*' | '/' | '^' | '(' | ')' | '=') => s,
            ',' | ';' => return Err("An expression cannot contain commas. Write decimals with a point, or enter only the coefficients, such as 1, -6, 11, -6.".into()),
            other => return Err(format!("\"{other}\" is not expected in a polynomial.")),
        }));
    }
    Ok((out, variable))
}

struct Parser {
    tokens: Peekable<IntoIter<Token>>,
    depth: usize,
    products: usize,
}

impl Parser {
    fn accept(&mut self, sign: char) -> bool {
        self.tokens.next_if_eq(&Token::Sign(sign)).is_some()
    }

    fn sum(&mut self) -> Result<Vec<Q>, String> {
        let mut total = vec![];
        let mut minus = false;
        loop {
            let part = self.product()?;
            total = add(total, part, minus)?;
            if self.accept('+') {
                minus = false;
            } else if self.accept('-') {
                minus = true;
            } else {
                return Ok(total);
            }
        }
    }

    fn product(&mut self) -> Result<Vec<Q>, String> {
        let mut value = self.signed()?;
        let mut divided = false;
        loop {
            if self.accept('*') {
                let factor = self.signed()?;
                value = self.multiply(&value, &factor)?;
                divided = false;
            } else if self.accept('/') {
                let by = self.signed()?;
                if by.len() > 1 {
                    return Err("Dividing by the variable does not give a polynomial. Multiply both sides by the denominator first.".into());
                }
                let Some(d) = by.first().filter(|d| !d.is_zero()) else {
                    return Err("The expression divides by zero.".into());
                };
                value.iter_mut().for_each(|c| *c /= d);
                divided = true;
            } else if matches!(self.tokens.peek(), Some(Token::Variable | Token::Sign('('))) {
                let factor = self.power()?;
                if divided && factor.len() < 2 {
                    return Err("It is not clear what belongs to the denominator. Write the product with *, such as 1/2*(3).".into());
                }
                value = self.multiply(&value, &factor)?;
            } else {
                return Ok(value);
            }
        }
    }

    fn signed(&mut self) -> Result<Vec<Q>, String> {
        let mut minus = false;
        loop {
            if self.accept('-') {
                minus = !minus;
            } else if !self.accept('+') {
                break;
            }
        }
        let value = self.power()?;
        Ok(if minus { value.into_iter().map(|c| -c).collect() } else { value })
    }

    fn power(&mut self) -> Result<Vec<Q>, String> {
        let base = match self.tokens.next() {
            Some(Token::Number(n)) => trimmed(vec![n]),
            Some(Token::Variable) => vec![Q::zero(), Q::one()],
            Some(Token::Sign('(')) => {
                self.depth += 1;
                if self.depth > MAX_NESTING {
                    return Err(format!("There are more than {MAX_NESTING} brackets inside each other."));
                }
                let inner = self.sum()?;
                if !self.accept(')') {
                    return Err("An opening bracket has no closing bracket, or an operator is missing inside it.".into());
                }
                self.depth -= 1;
                inner
            }
            Some(Token::Sign(s)) => return Err(format!("A number or variable is missing before \"{s}\".")),
            None => return Err("The expression ends too early. A number or variable is missing.".into()),
        };
        if !self.accept('^') {
            return Ok(base);
        }
        let grouped = self.accept('(');
        let whole = match self.tokens.next() {
            Some(Token::Number(n)) if n.is_integer() => Some(n.to_integer()),
            _ => None,
        };
        let Some(n) = whole.filter(|_| !grouped || self.accept(')')) else {
            return Err("A power must be a whole number from 0, such as x^2.".into());
        };
        if n > BigInt::from(MAX_DEGREE) {
            return Err(format!("The power {} is too high. The highest supported degree is {MAX_DEGREE}.", short(&n.to_string())));
        }
        let n: usize = n.try_into().unwrap_or(0);
        // A power of a single term, such as x or 2x^3, only needs the power of its number.
        let shift = base.iter().take_while(|c| c.is_zero()).count();
        let single = base.len() == shift + 1;
        let factor = if single { &base[shift..] } else { &base[..] };
        let mut value = vec![Q::one()];
        for _ in 0..if factor == [Q::one()] { 0 } else { n } {
            value = self.multiply(&value, factor)?;
        }
        if single && shift > 0 {
            if shift * n > MAX_DEGREE {
                return Err(format!("The degree is too high. The highest supported degree is {MAX_DEGREE}."));
            }
            value.splice(0..0, vec![Q::zero(); shift * n]);
        }
        Ok(value)
    }

    fn multiply(&mut self, a: &[Q], b: &[Q]) -> Result<Vec<Q>, String> {
        if a.is_empty() || b.is_empty() {
            return Ok(vec![]);
        }
        if a.len() + b.len() - 2 > MAX_DEGREE {
            return Err(format!("The degree is too high. The highest supported degree is {MAX_DEGREE}."));
        }
        self.products += a.len() * b.len();
        if self.products > MAX_PRODUCTS {
            return Err("The expression has too many products. Enter the coefficients or a simpler form.".into());
        }
        // Whole numbers over one denominator are much faster to multiply than fractions.
        let whole = |p: &[Q]| -> (Vec<BigInt>, BigInt) {
            let d = p.iter().fold(BigInt::one(), |l, q| l.lcm(q.denom()));
            (p.iter().map(|q| q.numer() * (&d / q.denom())).collect(), d)
        };
        let ((a, da), (b, db)) = (whole(a), whole(b));
        let mut out = vec![BigInt::zero(); a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate().filter(|(_, x)| !x.is_zero()) {
            for (j, y) in b.iter().enumerate() {
                out[i + j] += x * y;
            }
        }
        let d = da * db;
        checked(out.into_iter().map(|c| Q::new(c, d.clone())).collect())
    }
}

fn trimmed(mut p: Vec<Q>) -> Vec<Q> {
    while p.last().is_some_and(Zero::is_zero) {
        p.pop();
    }
    p
}

fn checked(p: Vec<Q>) -> Result<Vec<Q>, String> {
    if p.iter().any(|c| c.numer().bits().max(c.denom().bits()) > MAX_BITS) {
        return Err("The multiplied-out coefficients are too large. Use smaller numbers or powers.".into());
    }
    Ok(trimmed(p))
}

fn add(mut a: Vec<Q>, b: Vec<Q>, minus: bool) -> Result<Vec<Q>, String> {
    if a.len() < b.len() {
        a.resize(b.len(), Q::zero());
    }
    for (x, y) in a.iter_mut().zip(b) {
        if minus {
            *x -= y;
        } else {
            *x += y;
        }
    }
    checked(a)
}
