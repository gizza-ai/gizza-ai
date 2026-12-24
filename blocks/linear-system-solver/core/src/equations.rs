//! Reads typed linear equations such as 2x + 3(y - 1) = 8 - z/2.
use crate::number::{number, short};
use crate::{format, System, MAX_SIZE};
use num_rational::BigRational as Q;
use num_traits::{One, Zero};
use std::collections::BTreeMap;

const MAX_DEPTH: usize = 20;
/// Largest numerator and denominator, in bits, while an equation is worked out.
pub const MAX_BITS: u64 = 700;
/// Most work for all equations together, as counted by `Work`: about two seconds
/// in the interpreter of the CLI, the slowest runtime. 30 equations with 30 terms
/// each need less than a tenth of it.
const MAX_WORK: u64 = 5_000_000;

/// constant + the sum of factor * unknown
#[derive(Clone)]
struct Linear {
    constant: Q,
    /// An unknown stays here even if its factor becomes zero.
    factors: BTreeMap<String, Q>,
}

#[derive(Clone, PartialEq)]
enum Token {
    Number(Q, String),
    Name(String),
    Sign(char),
}

struct Lexed {
    /// The flag says that no space stands before the token.
    tokens: Vec<(Token, bool)>,
    scientific: Option<String>,
}

pub fn parse(text: &str) -> Result<System, String> {
    let mut list = split(text)?;
    let mut notes = vec![];
    match numbered(&list)? {
        Numbered::No => {}
        Numbered::Labels(rest) => {
            notes.push("The numbers in front of the equations were read as labels, not as factors.".to_string());
            list = rest;
        }
        Numbered::Factors => notes.push("The numbers in brackets in front of the equations were read as part of the equations, not as equation numbers.".to_string()),
    }
    if list.len() > MAX_SIZE {
        return Err(format!("There are {} equations. At most {MAX_SIZE} are supported.", list.len()));
    }
    let mut unknowns: Vec<String> = vec![];
    let mut sides = vec![];
    let (mut scientific, mut fraction) = (None, None);
    let mut work = Work(0);
    for (i, equation) in list.iter().enumerate() {
        let at = |e: String| format!("Equation {}: {e}", i + 1);
        let equation = equation.replace("==", "=");
        let parts: Vec<&str> = equation.split('=').collect();
        let &[left, right] = &parts[..] else {
            return Err(at(if parts.len() == 1 {
                format!("\"{}\" has no equals sign. Write a whole equation on each line, such as 2x + y = 5.", short(&equation))
            } else {
                "there is more than one equals sign. Write x = y = 3 as two equations, x = y and y = 3.".into()
            }));
        };
        let mut side = |text: &str, name: &str| -> Result<Linear, String> {
            let lexed = lex(text)?;
            if lexed.tokens.is_empty() {
                return Err(format!("the {name} side is empty. Write 0 if it is zero."));
            }
            scientific = scientific.take().or(lexed.scientific);
            let mut parser = Parser { tokens: &lexed.tokens, at: 0, depth: 0, fraction: None, work: &mut work };
            let value = parser.sum()?;
            if parser.at < lexed.tokens.len() {
                return Err("a closing bracket has no opening bracket.".into());
            }
            fraction = fraction.take().or(parser.fraction);
            Ok(value)
        };
        let left = side(left, "left").map_err(at)?;
        let right = side(right, "right").map_err(at)?;
        let all = work.add(left, &right, true).map_err(at)?;
        for name in all.factors.keys() {
            if !unknowns.contains(name) {
                unknowns.push(name.clone());
            }
        }
        if unknowns.len() > MAX_SIZE {
            return Err(format!("There are more than {MAX_SIZE} different unknowns. At most {MAX_SIZE} are supported."));
        }
        sides.push(all);
    }
    if unknowns.is_empty() {
        return Err("There is no unknown in the equations. Use letters such as x, y or x1, x2.".into());
    }
    unknowns.sort_by_key(|n| order(n));
    check_names(&unknowns, scientific.as_deref(), &mut notes)?;
    if let Some(t) = fraction {
        notes.push(format!("\"{t}\" was read as a fraction times the unknown, not as a division by the unknown."));
    }
    // Show decimals if decimals were typed.
    let decimals = text.contains('.');
    let show = |q: &Q| match format::decimal(q, 15) {
        (t, true) if decimals => t,
        _ => q.to_string(),
    };
    let rows: Vec<Vec<Q>> = sides
        .into_iter()
        .map(|s| unknowns.iter().map(|n| s.factors.get(n).cloned().unwrap_or_else(Q::zero)).chain([-s.constant.clone()]).collect())
        .collect();
    let texts = rows.iter().map(|r: &Vec<Q>| r.iter().map(show).collect()).collect();
    Ok(System { unknowns, rows, texts, notes })
}

/// Equations are on lines or separated by semicolons, commas or "and".
fn split(text: &str) -> Result<Vec<String>, String> {
    if let Some(c) = text.chars().find(|c| matches!(c, '<' | '>' | '≤' | '≥' | '≠')) {
        return Err(format!("\"{c}\" is not supported. Enter equations with an equals sign, not inequalities."));
    }
    let mut text = text.trim();
    for (a, b) in [('{', '}'), ('[', ']')] {
        if let Some(inner) = text.strip_prefix(a) {
            text = inner.strip_suffix(b).unwrap_or(inner);
        }
    }
    let text = text.replace(" and ", "\n");
    let mut out = vec![];
    for line in text.split(['\n', ';']).map(str::trim).filter(|l| !l.is_empty()) {
        let line = line.trim_end_matches(',');
        let pieces: Vec<&str> = line.split(',').map(str::trim).collect();
        if pieces.len() > 1 && !pieces.iter().all(|p| p.contains('=')) {
            let around = pieces.iter().position(|p| !p.contains('=')).map_or("", |i| pieces[i]);
            return Err(format!("The comma next to \"{}\" could be a decimal comma, a thousands separator or the end of an equation. Write 1.5 or 1500 without a comma, and put every equation on its own line.", short(around)));
        }
        out.extend(pieces.into_iter().map(str::to_string));
    }
    Ok(out)
}

enum Numbered {
    No,
    /// The equations without their labels.
    Labels(Vec<String>),
    /// Factors in brackets that happen to count up, such as (1)x and (2)x.
    Factors,
}

/// The number at the start of "(1) x", "1) x", "1.) x", "1: x" or "1. x", what
/// follows the number, and the rest.
fn leading_number(text: &str) -> Option<(u32, &'static str, &str)> {
    if let Some((inner, rest)) = text.strip_prefix('(').and_then(|t| t.split_once(')')) {
        let inner = inner.trim();
        return Some((inner.parse().ok().filter(|_| !inner.starts_with('+'))?, "()", rest));
    }
    let after = text.trim_start_matches(|c: char| c.is_ascii_digit());
    let number = text.strip_suffix(after)?.parse().ok()?;
    [".)", ")", ": ", ". "].into_iter().find_map(|sign| Some((number, sign, after.strip_prefix(sign)?)))
}

/// Are the equations numbered 1, 2, 3 or do they start with factors? "1)", "1.)"
/// and "1:" can only be labels. "(1)" is a factor in (1)x and (1)(x + y), but a
/// label or a factor in "(1) x", and "1." can be the decimal number in "1. x".
fn numbered(list: &[String]) -> Result<Numbered, String> {
    let Some(all) = list.iter().map(|t| leading_number(t)).collect::<Option<Vec<_>>>() else { return Ok(Numbered::No) };
    let Some(&(first, sign, _)) = all.first() else { return Ok(Numbered::No) };
    let counts_up = all.len() > 1 && (first..).zip(&all).all(|(n, l)| l.0 == n && l.1 == sign);
    // No equation starts with these, so the number belongs to it.
    let part = |rest: &str| rest.trim_start().is_empty() || rest.trim_start().starts_with(['*', '/', '=']);
    if !counts_up || all.iter().any(|l| part(l.2)) {
        return Ok(Numbered::No);
    }
    let unclear = match sign {
        // (1)2x is not a product that is accepted anywhere else.
        "()" => all.iter().any(|l| l.2.starts_with(|c: char| c.is_whitespace() || c.is_ascii_digit())),
        // With another number such as "2." in an equation, or if they do not start at 1.
        ". " => first != 1 || all.iter().any(|l| trailing_point(l.2)),
        _ => false,
    };
    if unclear {
        let shown = if sign == "()" { format!("({first})") } else { format!("{first}.") };
        return Err(format!("\"{shown}\" before the first equation could be an equation number or a factor, and so could the numbers before the other equations. Leave out equation numbers or write them as {first}) without an opening bracket, and write a factor with a sign, such as {first}*x."));
    }
    if sign == "()" {
        return Ok(Numbered::Factors);
    }
    Ok(Numbered::Labels(all.iter().map(|l| l.2.trim().to_string()).collect()))
}

/// True if a number ends with a point, such as "2." in "x + 2. y".
fn trailing_point(text: &str) -> bool {
    let c: Vec<char> = text.chars().collect();
    (1..c.len()).any(|i| c[i] == '.' && c[i - 1].is_ascii_digit() && !c.get(i + 1).is_some_and(char::is_ascii_digit))
}

/// Sorts x2 before x10.
fn order(name: &str) -> (String, usize, String) {
    let digits = name.trim_start_matches(|c: char| !c.is_ascii_digit());
    let letter = name.strip_suffix(digits).unwrap_or(name);
    (letter.to_lowercase(), digits.parse().map_or(0, |n: usize| n + 1), name.to_string())
}

fn check_names(names: &[String], scientific: Option<&str>, notes: &mut Vec<String>) -> Result<(), String> {
    for (i, a) in names.iter().enumerate() {
        if let Some(b) = names[i + 1..].iter().find(|b| a.to_lowercase() == b.to_lowercase()) {
            return Err(format!("Both \"{a}\" and \"{b}\" are used. Write an unknown the same way everywhere, or use different letters."));
        }
        let base = a.trim_end_matches(|c: char| c.is_ascii_digit());
        if base != a && names.iter().any(|n| n == base) {
            notes.push(format!("\"{base}\" and \"{a}\" were read as two different unknowns; {a} is not a power or multiple of {base}."));
        }
    }
    if let Some(t) = scientific {
        // With d or f as an unknown, 2e+3f is more likely 2e + 3f.
        if names.iter().any(|n| n.starts_with(['e', 'E']) || matches!(n.as_str(), "d" | "f" | "D" | "F")) {
            return Err(format!("\"{t}\" could be a number in scientific notation or contain the unknown e. Write the number without an exponent, or put spaces around the sign, as in 2e - 5."));
        }
        notes.push(format!("\"{t}\" was read as a number in scientific notation, not as an unknown e."));
    }
    for (name, constant) in [("e", "the number 2.718"), ("i", "the imaginary unit")] {
        if names.iter().any(|n| n == name) {
            notes.push(format!("\"{name}\" was read as an unknown, not as {constant}."));
        }
    }
    Ok(())
}

fn lex(text: &str) -> Result<Lexed, String> {
    let c: Vec<char> = text.chars().collect();
    let (mut tokens, mut scientific) = (vec![], None);
    let digit = |i: usize| c.get(i).is_some_and(char::is_ascii_digit);
    let mut i = 0;
    let mut tight = false;
    while i < c.len() {
        let start = i;
        match c[i] {
            ch if ch.is_whitespace() => {
                i += 1;
                tight = false;
                continue;
            }
            ch if ch.is_ascii_digit() || (ch == '.' && digit(i + 1)) => {
                while digit(i) {
                    i += 1;
                }
                if c.get(i) == Some(&'.') {
                    i += 1;
                    while digit(i) {
                        i += 1;
                    }
                }
                if matches!(c.get(i), Some('e' | 'E')) {
                    let sign = usize::from(matches!(c.get(i + 1), Some('+' | '-')));
                    if digit(i + 1 + sign) {
                        i += 1 + sign;
                        while digit(i) {
                            i += 1;
                        }
                        scientific = scientific.or(Some(c[start..i].iter().take(30).collect()));
                    }
                }
                let t: String = c[start..i].iter().collect();
                let hint = |e: String| if t.contains(['e', 'E']) { format!("{e} If e is an unknown, put spaces around the sign, as in 2e + 3.") } else { e };
                let value = number(&t).map_err(hint)?.ok_or_else(|| format!("\"{}\" is not a number.", short(&t)))?;
                tokens.push((Token::Number(value, t), tight));
            }
            'π' => return Err("constants such as π are not supported. Write the number, such as 3.14159.".into()),
            ch if ch.is_alphabetic() => {
                i += 1;
                if c.get(i) == Some(&'_') && (digit(i + 1) || c.get(i + 1).is_some_and(|c| c.is_alphabetic())) {
                    i += 1;
                    if !digit(i) {
                        return Err("an unknown can have only digits as an index, such as x_1.".into());
                    }
                }
                let index = i;
                while digit(i) {
                    i += 1;
                }
                if i - index > 6 {
                    return Err(format!("the index of \"{}\" is too long.", short(&c[start..i].iter().collect::<String>())));
                }
                if c.get(i).is_some_and(|c| c.is_alphabetic()) {
                    let word: String = c[start..].iter().take_while(|c| c.is_alphanumeric()).collect();
                    return Err(match word.as_str() {
                        "sin" | "cos" | "tan" | "log" | "ln" | "exp" | "sqrt" | "abs" => format!("functions such as {word} are not supported in a linear equation."),
                        _ => format!("\"{}\" could be one name or a product of unknowns. Name every unknown with one letter, with an index if needed, such as x, y or x1.", short(&word)),
                    });
                }
                let name = c[start..=start].iter().chain(&c[index..i]).collect();
                tokens.push((Token::Name(name), tight));
            }
            ch @ ('+' | '-' | '*' | '/' | '(' | ')') => {
                i += 1;
                tokens.push((Token::Sign(ch), tight));
            }
            '^' | '²' | '³' => return Err("powers are not supported. A linear equation has no x², and a number such as 10^3 must be written as 1000.".into()),
            '[' | ']' | '{' | '}' => return Err("use round brackets ( ) inside equations.".into()),
            '.' => return Err("a point must be part of a number, such as 0.5. Write a product as 2*x or 2x.".into()),
            ch => return Err(format!("\"{ch}\" is not supported. Use numbers, single letters, + - * / and round brackets.")),
        }
        tight = true;
    }
    Ok(Lexed { tokens, scientific })
}

struct Parser<'a> {
    tokens: &'a [(Token, bool)],
    at: usize,
    depth: usize,
    /// The first text such as 1/2x.
    fraction: Option<String>,
    work: &'a mut Work,
}

impl Parser<'_> {
    fn sign(&self) -> Option<char> {
        match self.tokens.get(self.at) {
            Some((Token::Sign(c), _)) => Some(*c),
            _ => None,
        }
    }

    fn sum(&mut self) -> Result<Linear, String> {
        let mut total = self.product()?;
        while let Some(c @ ('+' | '-')) = self.sign() {
            self.at += 1;
            let next = self.product()?;
            total = self.work.add(total, &next, c == '-')?;
        }
        Ok(total)
    }

    fn product(&mut self) -> Result<Linear, String> {
        let mut total = self.factor()?;
        loop {
            let operator = match self.tokens.get(self.at) {
                Some((Token::Sign('+' | '-' | ')'), _)) | None => return Ok(total),
                Some((Token::Sign(c @ ('*' | '/')), _)) => Some(*c),
                Some(_) => None,
            };
            if operator.is_none() {
                self.check_adjacent(&total)?;
            } else {
                self.at += 1;
            }
            let next = self.factor()?;
            if operator == Some('/') {
                if !next.factors.is_empty() {
                    return Err("a division by an unknown is not linear.".into());
                }
                if next.constant.is_zero() {
                    return Err("there is a division by zero.".into());
                }
                total = self.work.scale(total, &next.constant.recip())?;
                continue;
            }
            if operator.is_none() && next.factors.is_empty() {
                return Err("two numbers are multiplied without a sign, which could also be a label. Write 2*(3) for a product, and leave out equation numbers such as (1).".into());
            }
            total = match (total.factors.is_empty(), next.factors.is_empty()) {
                (true, _) => self.work.scale(next, &total.constant)?,
                (_, true) => self.work.scale(total, &next.constant)?,
                _ => return Err("a product of unknowns is not linear.".into()),
            };
        }
    }

    /// What may follow a factor directly: an unknown or a bracket after a number.
    fn check_adjacent(&mut self, total: &Linear) -> Result<(), String> {
        let text = |t: &Token| match t {
            Token::Number(_, t) => short(t),
            Token::Name(n) => n.clone(),
            Token::Sign(c) => c.to_string(),
        };
        let (previous, next) = (&self.tokens[self.at - 1].0, &self.tokens[self.at]);
        let pair = format!("{} {}", text(previous), text(&next.0));
        match (previous, &next.0) {
            (Token::Number(..), Token::Number(..)) => return Err(format!("\"{pair}\" is two numbers without a sign between them. Leave out thousands separators, and write a mixed number such as 1 1/2 as 3/2.")),
            (_, Token::Number(..)) => return Err(format!("in \"{pair}\", the number stands after the unknown or bracket. Write the factor first, such as 2x, or use *.")),
            _ if !total.factors.is_empty() => return Err(format!("\"{pair}\" has no sign in between, and a product with an unknown on the left is not linear or unclear. Write a factor first, such as 2x, or use *.")),
            _ => {}
        }
        let divided = self.at >= 3 && matches!(self.tokens[self.at - 2].0, Token::Sign('/'));
        if let (Token::Number(_, d), Token::Name(n), true, true, Token::Number(_, a)) = (previous, &next.0, next.1, divided, &self.tokens[self.at.saturating_sub(3)].0) {
            self.fraction = self.fraction.take().or(Some(format!("{}/{}{n}", short(a), short(d))));
        }
        Ok(())
    }

    fn factor(&mut self) -> Result<Linear, String> {
        let mut negative = false;
        while let Some(c @ ('+' | '-')) = self.sign() {
            negative ^= c == '-';
            self.at += 1;
        }
        let token = self.tokens.get(self.at).map(|t| t.0.clone());
        self.at += 1;
        let value = match token {
            Some(Token::Number(q, _)) => Linear { constant: q, factors: BTreeMap::new() },
            Some(Token::Name(n)) => Linear { constant: Q::zero(), factors: BTreeMap::from([(n, Q::one())]) },
            Some(Token::Sign('(')) => {
                self.depth += 1;
                if self.depth > MAX_DEPTH {
                    return Err(format!("there are more than {MAX_DEPTH} levels of brackets."));
                }
                let inner = self.sum()?;
                if self.sign() != Some(')') {
                    return Err("a bracket is not closed.".into());
                }
                self.at += 1;
                self.depth -= 1;
                inner
            }
            Some(Token::Sign(c)) => return Err(format!("a number or unknown is missing before \"{c}\".")),
            None => return Err("a number or unknown is missing at the end of a side.".into()),
        };
        if negative { self.work.scale(value, &-Q::one()) } else { Ok(value) }
    }
}

fn check(q: Q) -> Result<Q, String> {
    if q.numer().bits().max(q.denom().bits()) > MAX_BITS {
        return Err("the numbers become too long to work out exactly. Use fewer different denominators and shorter numbers.".into());
    }
    Ok(q)
}

/// Counts the work of all calculations, so that long chains of factors and nested
/// brackets end with an error and not after minutes.
struct Work(u64);

impl Work {
    /// Before an operation on two fractions. The time grows with their length.
    fn count(&mut self, a: &Q, b: &Q) -> Result<(), String> {
        let bits = [a.numer(), a.denom(), b.numer(), b.denom()].iter().map(|v| v.bits()).sum::<u64>();
        self.0 += 50 + bits + bits * bits / 2_000;
        if self.0 > MAX_WORK {
            return Err("the equations are too long to work out. Shorten long sums and products, and multiply out brackets that contain many unknowns.".into());
        }
        Ok(())
    }

    fn scale(&mut self, mut a: Linear, by: &Q) -> Result<Linear, String> {
        for v in std::iter::once(&mut a.constant).chain(a.factors.values_mut()) {
            self.count(v, by)?;
            *v = check(&*v * by)?;
        }
        Ok(a)
    }

    fn add(&mut self, mut a: Linear, b: &Linear, subtract: bool) -> Result<Linear, String> {
        let mut to = |v: &mut Q, by: &Q| {
            self.count(v, by)?;
            *v = check(if subtract { &*v - by } else { &*v + by })?;
            Ok::<(), String>(())
        };
        to(&mut a.constant, &b.constant)?;
        for (name, v) in &b.factors {
            to(a.factors.entry(name.clone()).or_insert_with(Q::zero), v)?;
        }
        Ok(a)
    }
}
