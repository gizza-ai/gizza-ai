//! Reads an expression. What a person could mean in two ways is an error, or gets a note.
use crate::ast::{Ast, F};
use crate::ex::Q;
use num_bigint::BigInt;
use num_traits::{One, Zero};
use std::rc::Rc;

pub const MAX_CHARS: usize = 500;
/// Brackets, signs and powers inside each other.
pub const MAX_NESTING: usize = 40;
pub const MAX_DIGITS: usize = 30;
const MAX_EXPONENT: i64 = 100;

pub const FUNCTIONS: &str = "sqrt, cbrt, abs, exp, ln, log10, log2, log_b with a base b such as log_3, sin, cos, tan, sec, csc, cot, the hyperbolic sinh, cosh, tanh, sech, csch, coth, and the inverse of each, such as asin or arcsin and asinh";

const GREEK: [&str; 23] = [
    "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu", "nu", "xi", "omicron", "rho", "sigma", "tau", "upsilon", "phi", "chi", "psi", "omega",
];

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Number(Q, bool),
    Name(String),
    /// A power written with raised digits.
    Raised(String),
    Sign(char),
    End,
}

#[derive(Clone, Debug)]
struct Token {
    kind: Kind,
    text: String,
    spaced: bool,
}

/// What a name stands for.
enum Word {
    Var(String),
    Call(F),
    /// log_b
    Log(Ast),
    Pi,
    E,
}

/// Quoted text from the visitor, cut if it is long.
pub fn quote(text: &str) -> String {
    let clean: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    match clean.char_indices().nth(40) {
        Some((i, _)) => format!("“{}…”", clean.get(..i).unwrap_or_default()),
        None => format!("“{clean}”"),
    }
}

fn raised(c: char) -> Option<char> {
    Some(match c {
        '⁰' => '0',
        '¹' => '1',
        '²' => '2',
        '³' => '3',
        '⁴' => '4',
        '⁵' => '5',
        '⁶' => '6',
        '⁷' => '7',
        '⁸' => '8',
        '⁹' => '9',
        '⁻' => '-',
        _ => return None,
    })
}

fn starts_name(c: char) -> bool {
    c.is_alphabetic() && c != 'π' && c != 'ℯ'
}

fn continues_name(c: char) -> bool {
    (c.is_alphanumeric() && c != 'π' && c != 'ℯ' && raised(c).is_none()) || c == '_'
}

/// The names that one of the other fields uses, such as x2 in "x2 = 3".
#[derive(Default, Clone, Debug)]
pub struct Names(pub Vec<String>);

impl Names {
    fn has(&self, name: &str) -> bool {
        self.0.iter().any(|n| n == name)
    }

    /// One of them is a letter with a number, so x1 next to x2 is also a name.
    fn indexed(&self) -> bool {
        self.0.iter().any(|n| indexed(n))
    }
}

fn indexed(name: &str) -> bool {
    let mut cs = name.chars();
    cs.next().is_some_and(char::is_alphabetic) && !cs.as_str().is_empty() && cs.all(|c| c.is_ascii_digit())
}

/// A letter, a Greek name, or one of these with an underscore, such as v_max.
fn plain_name(name: &str) -> bool {
    let single = |s: &str| s.chars().count() == 1 || GREEK.contains(&s.to_lowercase().as_str());
    match name.split_once('_') {
        None => single(name),
        Some((first, rest)) => single(first) && !rest.is_empty() && rest.chars().all(|c| c.is_alphanumeric() || c == '_'),
    }
}

/// Checks a name from the variable field or from the point.
pub fn check_name(name: &str, field: &str) -> Result<(), String> {
    let mut cs = name.chars();
    if !cs.next().is_some_and(starts_name) || !cs.all(continues_name) || name.chars().count() > 30 {
        return Err(format!("{field}: {} is not a name of a variable. Use a letter such as x, or a name such as theta or x_1.", quote(name)));
    }
    if name == "e" || name.to_lowercase() == "pi" {
        return Err(format!("{field}: {name} is a constant here ({}), not a variable. Use another letter for the variable, also in the expression.", if name == "e" { "2.71828..." } else { "3.14159..." }));
    }
    if F::find(&name.to_lowercase()).is_some() || name.to_lowercase() == "log" || name.starts_with("log_") {
        return Err(format!("{field}: {} is a function. Use another name for the variable.", quote(name)));
    }
    Ok(())
}

pub struct Parsed {
    pub ast: Ast,
    pub notes: Vec<String>,
    pub decimals: bool,
}

struct Parser<'a> {
    tokens: Vec<Token>,
    at: usize,
    depth: usize,
    bars: usize,
    names: &'a Names,
    /// "Expression" or "Point", in front of every message.
    field: &'a str,
    implicit: bool,
    notes: Vec<String>,
    decimals: bool,
}

/// `field` starts every message. With `value`, 1e-3 is a number.
pub fn parse(text: &str, names: &Names, field: &str, value: bool) -> Result<Parsed, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{field}: too long. At most {MAX_CHARS} characters are possible."));
    }
    let mut p = Parser { tokens: Vec::new(), at: 0, depth: 0, bars: 0, names, field, implicit: false, notes: Vec::new(), decimals: false };
    p.tokens = p.read(text, value)?;
    let ast = p.sum()?;
    match p.peek().kind.clone() {
        Kind::End => {}
        Kind::Sign(')') => return Err(p.err("there is a closing bracket without an opening one.")),
        Kind::Sign(',') => return Err(p.comma()),
        _ => return Err(p.unexpected()),
    }
    if p.implicit {
        p.notes.insert(0, "Multiplication signs were added where none was written.".into());
    }
    Ok(Parsed { ast, notes: p.notes, decimals: p.decimals })
}

impl Parser<'_> {
    fn err(&self, text: &str) -> String {
        format!("{}: {text}", self.field)
    }

    fn comma(&self) -> String {
        self.err("a comma is not possible here. Write decimals with a point (0.5), leave out thousands separators (1500), and give every function one number: log_2(x) instead of log(x, 2).")
    }

    fn note(&mut self, text: String) {
        if !self.notes.contains(&text) {
            self.notes.push(text);
        }
    }

    fn read(&mut self, text: &str, value: bool) -> Result<Vec<Token>, String> {
        let c: Vec<char> = text.chars().collect();
        let digit = |i: usize| c.get(i).is_some_and(char::is_ascii_digit);
        let mut out: Vec<Token> = Vec::new();
        let (mut i, mut spaced) = (0, false);
        while i < c.len() {
            let start = i;
            let ch = c[i];
            if ch.is_whitespace() {
                (i, spaced) = (i + 1, true);
                continue;
            }
            let kind = if ch.is_ascii_digit() || (ch == '.' && digit(i + 1)) {
                while digit(i) {
                    i += 1;
                }
                let whole: String = c[start..i].iter().collect();
                let mut part = String::new();
                if c.get(i) == Some(&'.') {
                    self.decimals = true;
                    i += 1;
                    while digit(i) {
                        part.push(c[i]);
                        i += 1;
                    }
                }
                let shown: String = c[start..i].iter().collect();
                if c.get(i) == Some(&'.') {
                    return Err(self.err("a number has two decimal points. Write 1234.5 without a separator for thousands."));
                }
                if c.get(i) == Some(&',') && digit(i + 1) {
                    let after: String = c[i + 1..].iter().take_while(|c| c.is_ascii_digit()).take(MAX_DIGITS).collect();
                    let point = format!("{whole}.{after}");
                    return Err(if after.len() == 3 && part.is_empty() && whole.len() <= 3 && whole != "0" {
                        self.err(&format!("{} could be {whole}{after} or {point}. Write one of these, without a comma.", quote(&format!("{shown},{after}"))))
                    } else {
                        self.err(&format!("{} has a comma. Write decimals with a point, such as {}, and leave out thousands separators.", quote(&format!("{shown},{after}")), if part.is_empty() { point.as_str() } else { "1234.5" }))
                    });
                }
                if part.len() == 3 && part.ends_with('0') && (1..=3).contains(&whole.len()) && !whole.starts_with('0') {
                    self.note(format!("{shown} is read as a decimal, not as {whole}{part}."));
                }
                let mut exponent = 0;
                if matches!(c.get(i), Some('e' | 'E')) {
                    let signed = matches!(c.get(i + 1), Some('+' | '-' | '−'));
                    let first = i + 1 + usize::from(signed);
                    if digit(first) {
                        let digits: String = c[first..].iter().take_while(|c| c.is_ascii_digit()).take(MAX_DIGITS).collect();
                        let (letter, sign) = (c[i], if signed { c[i + 1] } else { ' ' });
                        let sign = if sign == '−' { '-' } else { sign };
                        if signed && !value {
                            let power = if sign == '-' { format!("(-{digits})") } else { digits.clone() };
                            let power = if power.starts_with('(') { power } else { format!("({power})") };
                            return Err(self.err(&format!("{} could be {shown}*10^{power} or {shown}*{letter} {sign} {digits}. Write one of these.", quote(&format!("{shown}{letter}{sign}{digits}")))));
                        }
                        exponent = digits.parse::<i64>().unwrap_or(i64::MAX).saturating_mul(if sign == '-' { -1 } else { 1 });
                        if exponent.abs() > MAX_EXPONENT {
                            return Err(self.err(&format!("a power of ten in a number can be at most {MAX_EXPONENT}.")));
                        }
                        i = first + digits.len();
                        if !value {
                            self.note(format!("{shown}{letter}{digits} is read as {shown}*10^{digits}, not as a product with {letter}."));
                        }
                        self.decimals = true;
                    }
                }
                let digits = format!("{whole}{part}");
                if digits.trim_start_matches('0').len() > MAX_DIGITS || part.len() > MAX_EXPONENT as usize {
                    return Err(self.err(&format!("a number can have at most {MAX_DIGITS} digits.")));
                }
                let n: BigInt = digits.parse().unwrap_or_else(|_| BigInt::zero());
                let shift = exponent - part.len() as i64;
                let ten = num_traits::pow(BigInt::from(10), shift.unsigned_abs() as usize);
                let q = if shift < 0 { Q::new(n, ten) } else { Q::from_integer(n * ten) };
                Kind::Number(q, !part.is_empty() || exponent != 0)
            } else if ch == 'π' || ch == 'ℯ' {
                i += 1;
                Kind::Name(if ch == 'π' { "pi" } else { "e" }.into())
            } else if ch == '√' || ch == '∛' {
                i += 1;
                Kind::Name(if ch == '√' { "sqrt" } else { "cbrt" }.into())
            } else if starts_name(ch) {
                while c.get(i).is_some_and(|c| continues_name(*c)) {
                    i += 1;
                }
                // U+00B5 and U+03BC look the same.
                Kind::Name(c[start..i].iter().map(|c| if *c == 'µ' { 'μ' } else { *c }).collect())
            } else if raised(ch).is_some() {
                let mut power = String::new();
                while let Some(d) = c.get(i).copied().and_then(raised) {
                    power.push(d);
                    i += 1;
                }
                let plain = power.strip_prefix('-').unwrap_or(&power);
                if plain.is_empty() || plain.contains('-') || plain.len() > 6 {
                    return Err(self.err("a raised power could not be read. Write it with ^, such as x^2 or x^(-1)."));
                }
                Kind::Raised(power)
            } else {
                i += 1;
                Kind::Sign(match ch {
                    '*' if c.get(i) == Some(&'*') => {
                        i += 1;
                        '^'
                    }
                    '+' | '-' | '*' | '/' | '^' | '(' | ')' | ',' | '|' => ch,
                    '−' | '–' => '-',
                    '×' | '·' | '⋅' | '∙' => '*',
                    '÷' | '∕' | '⁄' => '/',
                    '[' | '{' => '(',
                    ']' | '}' => ')',
                    '\\' => return Err(self.err("LaTeX is not supported. Write (a)/(b), sqrt(x), sin(x) and x^(2) without backslashes.")),
                    '%' => return Err(self.err("% is not possible. Write 0.05 instead of 5%.")),
                    '°' => return Err(self.err("degrees are not possible, because the rules for derivatives need radians. Write 30° as pi/6, or sin(x°) as sin(pi*x/180).")),
                    '!' => return Err(self.err("factorials are not possible.")),
                    '\'' | '′' | '’' => return Err(self.err("a prime (') is not possible. Enter only the function itself; for the second derivative set the order to 2.")),
                    ';' => return Err(self.err("only one expression is possible.")),
                    '<' | '>' | '≤' | '≥' | '≠' => return Err(self.err("comparisons are not possible, only one formula.")),
                    '=' => return Err(self.err("an equals sign is not possible here.")),
                    '∂' | '∫' | '∑' => return Err(self.err(&format!("{ch} is not possible. Enter only the function to differentiate and set the variable."))),
                    _ => return Err(self.err(&format!("the character {} cannot be used. Possible are + - * / ^ ( ) | |, numbers, letters and functions.", quote(&ch.to_string())))),
                })
            };
            let text: String = match &kind {
                Kind::Sign(s) => s.to_string(),
                Kind::Raised(n) => format!("^{n}"),
                Kind::Name(n) => n.clone(),
                _ => c[start..i].iter().collect(),
            };
            out.push(Token { kind, text, spaced });
            spaced = false;
        }
        out.push(Token { kind: Kind::End, text: String::new(), spaced });
        Ok(out)
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.at]
    }

    fn sign(&self, c: char) -> bool {
        self.peek().kind == Kind::Sign(c)
    }

    fn step(&mut self) {
        if self.at + 1 < self.tokens.len() {
            self.at += 1;
        }
    }

    /// The text of some tokens, for messages.
    fn shown(&self, from: usize, to: usize) -> String {
        quote(&self.tokens[from.min(to)..to.min(self.tokens.len())].iter().map(|t| if t.spaced { format!(" {}", t.text) } else { t.text.clone() }).collect::<String>().trim().to_string())
    }

    fn unexpected(&self) -> String {
        let t = self.peek();
        let before = self.at.checked_sub(1).map(|i| self.tokens[i].clone());
        let Some(before) = before else {
            return match t.kind {
                Kind::End => self.err("missing. Enter a function such as x^3 * sin(x)."),
                _ => self.err(&format!("it cannot start with {}.", quote(&t.text))),
            };
        };
        match (&before.kind, &t.kind) {
            (_, Kind::End) => self.err(&format!("something is missing after {}.", quote(&before.text))),
            (_, Kind::Number(..)) if !matches!(before.kind, Kind::Sign('+' | '-' | '*' | '/' | '^' | '(')) => {
                self.err(&format!("{} is not clear. Put an operator such as * or ^ between them, and write numbers without spaces.", quote(&format!("{} {}", before.text, t.text))))
            }
            _ => self.err(&format!("{} is not possible after {}.", quote(&t.text), quote(&before.text))),
        }
    }

    fn deeper(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > MAX_NESTING {
            return Err(self.err(&format!("more than {MAX_NESTING} levels of brackets, signs or powers are not possible.")));
        }
        Ok(())
    }

    fn sum(&mut self) -> Result<Ast, String> {
        let first = self.product()?;
        let mut parts = vec![(false, first)];
        loop {
            let minus = match self.peek().kind {
                Kind::Sign('+') => false,
                Kind::Sign('-') => true,
                _ => break,
            };
            self.step();
            parts.push((minus, self.product()?));
        }
        Ok(if parts.len() == 1 { parts.remove(0).1 } else { Ast::Sum(parts) })
    }

    /// The meaning of the name at `at`, without errors.
    fn is_function(&self, at: usize) -> bool {
        matches!(self.tokens.get(at).map(|t| &t.kind), Some(Kind::Name(n)) if !self.names.has(n) && matches!(self.word(n), Ok(Word::Call(_) | Word::Log(_))))
    }

    fn product(&mut self) -> Result<Ast, String> {
        let first = self.signed()?;
        let mut parts = vec![(false, first)];
        let mut divided = false;
        loop {
            let t = self.peek().clone();
            match t.kind {
                Kind::Sign(c @ ('*' | '/')) => {
                    divided = c == '/';
                    let start = self.at;
                    self.step();
                    let f = self.signed()?;
                    if divided {
                        self.fraction_power(start)?;
                    }
                    parts.push((divided, f));
                }
                Kind::Name(_) | Kind::Sign('(') | Kind::Sign('|') if t.kind != Kind::Sign('|') || self.bars == 0 => {
                    let next = &t.text;
                    if divided {
                        return Err(self.err(&format!("the multiplication sign before {} is missing, and after a division that has two readings: a/2b could be (a/2)*b or a/(2*b). Write one of these with brackets.", quote(next))));
                    }
                    let before = &self.tokens[self.at - 1];
                    if before.kind == Kind::Sign('|') {
                        return Err(self.err(&format!("put * between | and {}, or write abs(x) instead of |x|.", quote(next))));
                    }
                    // e^2x, e^-2x
                    let minus = self.at >= 2 && self.tokens[self.at - 2].kind == Kind::Sign('-');
                    let caret = self.at.checked_sub(if minus { 3 } else { 2 });
                    let power = caret.is_some_and(|i| self.tokens[i].kind == Kind::Sign('^'));
                    if power && matches!(before.kind, Kind::Number(..)) && !t.spaced && t.kind != Kind::Sign('(') {
                        let n = format!("{}{}", if minus { "-" } else { "" }, before.text);
                        let base = caret.and_then(|i| i.checked_sub(1)).map(|i| self.tokens[i].text.clone()).filter(|b| b != ")").unwrap_or_else(|| "(...)".into());
                        let first = if minus { format!("({n})") } else { n.clone() };
                        return Err(self.err(&format!("{} is not clear. Write {base}^({n}*{next}) or {base}^{first}*{next}.", self.shown(caret.map_or(0, |i| i.saturating_sub(1)), self.at + 1))));
                    }
                    // 2x has only one meaning.
                    self.implicit |= !matches!(before.kind, Kind::Number(..));
                    let f = self.signed()?;
                    parts.push((false, f));
                }
                Kind::Number(..) => return Err(self.unexpected()),
                _ => break,
            }
        }
        Ok(if parts.len() == 1 { parts.remove(0).1 } else { Ast::Prod(parts) })
    }

    /// x^1/2 and x^2/3, where the slash is token `slash`.
    fn fraction_power(&mut self, slash: usize) -> Result<(), String> {
        let number = |i: usize| match self.tokens.get(i).map(|t| &t.kind) {
            Some(Kind::Number(q, false)) => Some(q.clone()),
            _ => None,
        };
        let (Some(q), Some(d)) = (slash.checked_sub(1).and_then(number), number(slash + 1)) else { return Ok(()) };
        let minus = slash >= 2 && self.tokens[slash - 2].kind == Kind::Sign('-');
        let caret = slash.checked_sub(if minus { 3 } else { 2 });
        if !caret.is_some_and(|i| self.tokens[i].kind == Kind::Sign('^')) {
            return Ok(());
        }
        let power = format!("{}{}/{}", if minus { "-" } else { "" }, self.tokens[slash - 1].text, self.tokens[slash + 1].text);
        let whole = self.shown(caret.map_or(0, |i| i.saturating_sub(1)), slash + 2);
        if q.is_one() {
            return Err(self.err(&format!("{whole} could be a power of {power}, which is a root, or a division. Write ^({power}) for the root.")));
        }
        // Nobody writes t^2/2 for t^1.
        if d.is_zero() || (&q / &d).is_integer() {
            return Ok(());
        }
        self.note(format!("{whole} is read as a division after the power. For the power {power}, write ^({power})."));
        Ok(())
    }

    fn signed(&mut self) -> Result<Ast, String> {
        let minus = self.sign('-');
        if !minus && !self.sign('+') {
            return self.power();
        }
        self.deeper()?;
        let start = self.at;
        self.step();
        let a = self.signed()?;
        self.depth -= 1;
        if !minus {
            return Ok(a);
        }
        let opens = start == 0 || matches!(self.tokens[start - 1].kind, Kind::Sign('('));
        if opens && matches!(a, Ast::Pow(..)) && self.tokens[start..self.at].iter().any(|t| matches!(t.kind, Kind::Sign('^') | Kind::Raised(_))) && !matches!(self.tokens[start + 1].kind, Kind::Sign('(')) {
            let shown = Ast::Neg(Box::new(a.clone())).text();
            if shown.chars().count() <= 60 {
                let inner = shown.strip_prefix('-').unwrap_or(&shown).to_string();
                self.note(format!("{shown} is read as -({inner}): the power comes before the minus sign."));
            }
        }
        Ok(Ast::Neg(Box::new(a)))
    }

    fn power(&mut self) -> Result<Ast, String> {
        let base = self.primary()?;
        if let Kind::Raised(n) = self.peek().kind.clone() {
            self.step();
            if matches!(self.peek().kind, Kind::Raised(_) | Kind::Sign('^')) {
                return Err(self.err("a power of a power needs brackets, such as (x^2)^3 or x^(2^3)."));
            }
            return Ok(Ast::Pow(Box::new(base), Box::new(raised_number(&n))));
        }
        if !self.sign('^') {
            return Ok(base);
        }
        self.step();
        let start = self.at;
        self.deeper()?;
        let x = self.signed()?;
        self.depth -= 1;
        let mut inner = &x;
        while let Ast::Neg(a) = inner {
            inner = a;
        }
        if matches!(inner, Ast::Pow(..)) && !self.tokens[start..self.at].iter().all(|t| !matches!(t.kind, Kind::Sign('^') | Kind::Raised(_))) && !matches!(self.tokens[start].kind, Kind::Sign('(')) {
            self.note("a^b^c is read as a^(b^c), not as (a^b)^c.".into());
        }
        Ok(Ast::Pow(Box::new(base), Box::new(x)))
    }

    fn primary(&mut self) -> Result<Ast, String> {
        match self.peek().kind.clone() {
            Kind::Number(q, decimal) => {
                self.step();
                Ok(Ast::Num(q, decimal))
            }
            Kind::Sign('(') => {
                self.step();
                let outer = std::mem::take(&mut self.bars);
                self.deeper()?;
                let a = self.sum()?;
                self.depth -= 1;
                self.bars = outer;
                self.close()?;
                Ok(a)
            }
            Kind::Sign('|') => {
                self.step();
                self.bars += 1;
                self.deeper()?;
                let a = self.sum()?;
                self.depth -= 1;
                self.bars -= 1;
                if !self.sign('|') {
                    return Err(if self.peek().kind == Kind::End { self.err("a closing | is missing.") } else { self.unexpected() });
                }
                self.step();
                Ok(Ast::Call(F::Abs, Box::new(a)))
            }
            Kind::Name(name) => self.name(&name),
            _ => Err(self.unexpected()),
        }
    }

    fn close(&mut self) -> Result<(), String> {
        match self.peek().kind {
            Kind::Sign(')') => {
                self.step();
                Ok(())
            }
            Kind::End => Err(self.err("a closing bracket is missing.")),
            Kind::Sign(',') => Err(self.comma()),
            _ => Err(self.unexpected()),
        }
    }

    fn word(&self, name: &str) -> Result<Word, String> {
        if self.names.has(name) {
            return Ok(Word::Var(name.into()));
        }
        let lower = name.to_lowercase();
        if name.chars().count() > 1 {
            if let Some(f) = F::find(&lower) {
                return Ok(Word::Call(f));
            }
        }
        match (name, lower.as_str()) {
            ("e", _) => return Ok(Word::E),
            (_, "pi") => return Ok(Word::Pi),
            (_, "log") => return Err(self.err("log has two meanings. Write ln(x) for the natural logarithm, log10(x) for base 10, or log_b(x) for a base b, such as log_2(x).")),
            (_, "lg") => return Err(self.err("lg has two meanings. Write log10(x) or log2(x).")),
            (_, "tg" | "ctg" | "sgn" | "sign" | "floor" | "ceil" | "max" | "min" | "mod" | "gamma(" | "erf" | "atan2" | "root" | "sen") => {
                return Err(self.err(&format!("{name} is not a known function. Possible are {FUNCTIONS}.{}", if lower == "root" { " For a root, write x^(1/3)." } else { "" })));
            }
            _ => {}
        }
        if let Some(base) = lower.strip_prefix("log_") {
            if !base.is_empty() && base.len() <= 9 && base.chars().all(|c| c.is_ascii_digit()) {
                let q = Q::from_integer(base.parse().unwrap_or_else(|_| BigInt::zero()));
                if q <= Q::one() {
                    return Err(self.err("the base of a logarithm must be above 0 and not 1."));
                }
                return Ok(Word::Log(Ast::Num(q, false)));
            }
            if base == "e" {
                return Ok(Word::Call(F::Ln));
            }
            let own = name.get(4..).unwrap_or_default();
            if own.chars().count() == 1 && own.chars().all(starts_name) {
                return Ok(Word::Log(Ast::Var(own.into())));
            }
            return Err(self.err(&format!("the base in {} could not be read. Write a number or one letter, such as log_2(x) or log_b(x), or ln(x)/ln(base).", quote(name))));
        }
        if plain_name(name) || (indexed(name) && self.names.indexed()) {
            return Ok(Word::Var(name.into()));
        }
        Err(self.unknown(name))
    }

    /// xy, x2, xsin, sinx, ex
    fn unknown(&self, name: &str) -> String {
        let shown = quote(name);
        if indexed(name) {
            let (letter, digits) = name.split_at(name.chars().next().map_or(0, char::len_utf8));
            return self.err(&format!("{shown} is not clear. Write {letter}^{digits} for a power, {digits}*{letter} for a product, or {letter}_{digits} for a name."));
        }
        let functions = || (0..name.len()).filter(|i| name.is_char_boundary(*i)).collect::<Vec<_>>();
        // The longest function at the end (xsin) or at the start (sinx).
        for i in functions() {
            let (first, last) = name.split_at(i);
            if i > 0 && last.len() > 1 && F::find(last).is_some() && first.chars().count() <= 2 {
                return self.err(&format!("{shown} is not clear. Write {}*{last}(...) with a multiplication sign.", first.chars().map(String::from).collect::<Vec<_>>().join("*")));
            }
        }
        for i in functions().into_iter().rev() {
            let (first, last) = name.split_at(i);
            if first.len() > 1 && F::find(first).is_some() {
                return self.err(&format!("{shown} is not a known name. Write the function with brackets, such as {first}({last})."));
            }
        }
        let cs: Vec<char> = name.chars().collect();
        if cs.len() == 2 && cs[0] == 'e' {
            return self.err(&format!("{shown} is not clear. Write e^{0} for a power or e*{0} for a product.", cs[1]));
        }
        if cs.len() <= 4 && cs.iter().all(|c| c.is_alphabetic()) {
            let after = self.at > 0 && self.tokens[self.at - 1].kind == Kind::Sign('^');
            let product = cs.iter().map(char::to_string).collect::<Vec<_>>().join("*");
            let name = format!("{}_{}", cs[0], cs[1..].iter().collect::<String>());
            return self.err(&format!("{shown} is not clear. For a product, write {}. For one variable with a long name, write {name}.", if after { format!("({product})") } else { product }));
        }
        self.err(&format!("{shown} is not a known function or variable. Variables are single letters, Greek names such as theta, or names with an underscore such as v_max; put * between two variables. Functions are {FUNCTIONS}."))
    }

    fn name(&mut self, name: &str) -> Result<Ast, String> {
        let word = self.word(name)?;
        let at = self.at;
        self.step();
        let open = self.sign('(');
        let (function, base) = match word {
            Word::Pi => return Ok(Ast::Pi),
            Word::E => {
                if open {
                    return Err(self.err("“e(” is not clear. Write e^(x) for a power or e*(x) for a product."));
                }
                return Ok(Ast::E);
            }
            Word::Var(v) => {
                if open {
                    self.not_a_call(&v)?;
                }
                if v == "E" {
                    self.note("E is read as a variable. For 2.71828..., write e.".into());
                }
                if v == "i" {
                    self.note("i is read as a variable, not as the square root of -1.".into());
                }
                return Ok(Ast::Var(Rc::from(v)));
            }
            Word::Call(f) => (f, None),
            Word::Log(b) => (F::Ln, Some(b)),
        };
        let label = name.to_lowercase();
        if let Some(rest) = label.strip_prefix('a').filter(|r| F::find(r).is_some()) {
            self.note(format!("{label} is the inverse of {rest}, not a times {rest}."));
        }
        // sin^2(x)
        let mut power = None;
        match self.peek().kind.clone() {
            Kind::Raised(n) => {
                if n.starts_with('-') {
                    return Err(self.inverse(&label));
                }
                power = Some(raised_number(&n));
                self.step();
            }
            Kind::Sign('^') => {
                let next = self.tokens.get(self.at + 1).map(|t| t.kind.clone());
                let after = self.tokens.get(self.at + 2).map(|t| t.kind.clone());
                match next {
                    Some(Kind::Number(q, false)) if q.is_integer() && !q.is_zero() && !matches!(after, Some(Kind::Sign('/' | '^'))) => {
                        power = Some(Ast::Num(q, false));
                        self.step();
                        self.step();
                    }
                    Some(Kind::Sign('-' | '(')) if self.tokens[self.at + 1..].iter().take(3).any(|t| t.kind == Kind::Sign('-')) => return Err(self.inverse(&label)),
                    _ => return Err(self.err(&format!("write the power behind the brackets: {label}(x)^2 instead of {label}^2(x)."))),
                }
            }
            _ => {}
        }
        let u = if self.sign('(') {
            self.step();
            let outer = std::mem::take(&mut self.bars);
            self.deeper()?;
            if self.sign(')') {
                return Err(self.err(&format!("the brackets after {label} are empty. Write for example {label}(x).")));
            }
            let u = self.sum()?;
            self.depth -= 1;
            self.bars = outer;
            self.close()?;
            u
        } else {
            self.bare_argument(&label, power.is_some())?
        };
        let call = Ast::Call(function, Box::new(u));
        let call = match base {
            None => call,
            Some(b) => Ast::Prod(vec![(false, call), (true, Ast::Call(F::Ln, Box::new(b)))]),
        };
        if let Some(p) = power {
            let text = self.shown(at, self.at);
            let out = Ast::Pow(Box::new(call), Box::new(p));
            self.note(format!("{text} is read as {}.", out.text()));
            return Ok(out);
        }
        Ok(call)
    }

    fn inverse(&self, label: &str) -> String {
        self.err(&match label.strip_prefix('a') {
            Some(_) => format!("a negative power after {label} is not clear. Write 1/{label}(x)."),
            None if F::find(&format!("a{label}")).is_some() => format!("{label}^-1 is not clear. Write a{label}(x) for the inverse function or 1/{label}(x)."),
            None => format!("a negative power after {label} is not clear. Write 1/{label}(x)."),
        })
    }

    /// sin x and sin 2x, but nothing longer.
    fn bare_argument(&mut self, label: &str, powered: bool) -> Result<Ast, String> {
        let start = self.at;
        let mut parts = Vec::new();
        if let Kind::Number(q, d) = self.peek().kind.clone() {
            parts.push((false, Ast::Num(q, d)));
            self.step();
        }
        if let Kind::Name(n) = self.peek().kind.clone() {
            if !self.is_function(self.at) {
                parts.push((false, match self.word(&n)? {
                    Word::Pi => Ast::Pi,
                    Word::E => Ast::E,
                    Word::Var(v) => Ast::Var(Rc::from(v)),
                    _ => return Err(self.unexpected()),
                }));
                self.step();
            }
        }
        let clear = match &self.peek().kind {
            Kind::End | Kind::Sign('+' | '-' | ')' | '*' | ',') => true,
            Kind::Sign('|') => self.bars > 0,
            Kind::Name(_) => self.is_function(self.at),
            _ => false,
        };
        if parts.is_empty() || !clear || (parts.len() == 2 && matches!(label, "sqrt" | "cbrt")) {
            return Err(self.err(&format!("{label} needs brackets around its argument, such as {label}(2*x).")));
        }
        let u = if parts.len() == 1 { parts.remove(0).1 } else { Ast::Prod(parts) };
        let text = u.text();
        let shown = self.shown(start, self.at);
        // The note for sin^2 x says it all, and sqrt x has only one meaning.
        if !powered && !matches!(label, "sqrt" | "cbrt") {
            self.note(format!("{label} {} is read as {label}({text}).", shown.trim_matches(['“', '”'])));
        }
        Ok(u)
    }

    /// f(x) is a function and x(x + 1) a product.
    fn not_a_call(&self, name: &str) -> Result<(), String> {
        let mut inside = self.tokens[self.at + 1..].iter();
        let only_name = matches!((inside.next().map(|t| &t.kind), inside.next().map(|t| &t.kind)), (Some(Kind::Name(n)), Some(Kind::Sign(')' | ','))) if self.names.has(n) || plain_name(n));
        if only_name || matches!(name, "f" | "g" | "h" | "F" | "G" | "H") {
            return Err(self.err(&format!("{name}(...) could be an unknown function or a product. For the product, write {name}*(...). For a function, write out its formula.")));
        }
        Ok(())
    }
}

fn raised_number(n: &str) -> Ast {
    let q = Q::from_integer(n.parse().unwrap_or_else(|_| BigInt::one()));
    if q < Q::zero() { Ast::Neg(Box::new(Ast::Num(-q, false))) } else { Ast::Num(q, false) }
}
