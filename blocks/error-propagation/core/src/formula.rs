//! Reads the formula into a flat list of operations and evaluates it, either as a plain
//! number (for the simulation) or with the partial derivative for every variable.
use crate::values::{shorten, Variable};

pub const MAX_CHARS: usize = 1000;
/// Brackets, signs and powers inside each other.
const MAX_DEPTH: usize = 100;
const EPS: f64 = f64::EPSILON;

pub const FUNCTIONS: &str = "sqrt, cbrt, abs, exp, ln, log10, log2, sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, asinh, acosh, atanh";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Func {
    Sqrt, Cbrt, Abs, Exp, Ln, Log10, Log2,
    Sin, Cos, Tan, Asin, Acos, Atan,
    Sinh, Cosh, Tanh, Asinh, Acosh, Atanh,
}

impl Func {
    fn find(name: &str) -> Option<Func> {
        Some(match name {
            "sqrt" | "√" => Func::Sqrt,
            "cbrt" => Func::Cbrt,
            "abs" => Func::Abs,
            "exp" => Func::Exp,
            "ln" => Func::Ln,
            "log10" => Func::Log10,
            "log2" => Func::Log2,
            "sin" => Func::Sin,
            "cos" => Func::Cos,
            "tan" => Func::Tan,
            "asin" | "arcsin" => Func::Asin,
            "acos" | "arccos" => Func::Acos,
            "atan" | "arctan" => Func::Atan,
            "sinh" => Func::Sinh,
            "cosh" => Func::Cosh,
            "tanh" => Func::Tanh,
            "asinh" | "arsinh" => Func::Asinh,
            "acosh" | "arcosh" => Func::Acosh,
            "atanh" | "artanh" => Func::Atanh,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            Func::Sqrt => "sqrt",
            Func::Cbrt => "cbrt",
            Func::Abs => "abs",
            Func::Exp => "exp",
            Func::Ln => "ln",
            Func::Log10 => "log10",
            Func::Log2 => "log2",
            Func::Sin => "sin",
            Func::Cos => "cos",
            Func::Tan => "tan",
            Func::Asin => "asin",
            Func::Acos => "acos",
            Func::Atan => "atan",
            Func::Sinh => "sinh",
            Func::Cosh => "cosh",
            Func::Tanh => "tanh",
            Func::Asinh => "asinh",
            Func::Acosh => "acosh",
            Func::Atanh => "atanh",
        }
    }

    fn takes_angle(self) -> bool {
        matches!(self, Func::Sin | Func::Cos | Func::Tan)
    }

    fn gives_angle(self) -> bool {
        matches!(self, Func::Asin | Func::Acos | Func::Atan)
    }

    /// `unit` is the number of radians in one angle unit.
    fn value(self, a: f64, unit: f64) -> f64 {
        match self {
            Func::Sqrt => a.sqrt(),
            Func::Cbrt => a.cbrt(),
            Func::Abs => a.abs(),
            Func::Exp => a.exp(),
            Func::Ln => a.ln(),
            Func::Log10 => a.log10(),
            Func::Log2 => a.log2(),
            Func::Sin => (a * unit).sin(),
            Func::Cos => (a * unit).cos(),
            Func::Tan => (a * unit).tan(),
            Func::Asin => a.asin() / unit,
            Func::Acos => a.acos() / unit,
            Func::Atan => a.atan() / unit,
            Func::Sinh => a.sinh(),
            Func::Cosh => a.cosh(),
            Func::Tanh => a.tanh(),
            Func::Asinh => a.asinh(),
            Func::Acosh => a.acosh(),
            Func::Atanh => a.atanh(),
        }
    }

    fn slope(self, a: f64, unit: f64) -> f64 {
        match self {
            Func::Sqrt => 0.5 / a.sqrt(),
            Func::Cbrt => 1.0 / (3.0 * a.cbrt().powi(2)),
            Func::Abs => if a == 0.0 { f64::NAN } else { a.signum() },
            Func::Exp => a.exp(),
            Func::Ln => 1.0 / a,
            Func::Log10 => 1.0 / (a * std::f64::consts::LN_10),
            Func::Log2 => 1.0 / (a * std::f64::consts::LN_2),
            Func::Sin => unit * (a * unit).cos(),
            Func::Cos => -unit * (a * unit).sin(),
            Func::Tan => unit / (a * unit).cos().powi(2),
            Func::Asin => 1.0 / (unit * ((1.0 - a) * (1.0 + a)).sqrt()),
            Func::Acos => -1.0 / (unit * ((1.0 - a) * (1.0 + a)).sqrt()),
            Func::Atan => 1.0 / (unit * (1.0 + a * a)),
            Func::Sinh => a.cosh(),
            Func::Cosh => a.sinh(),
            Func::Tanh => a.cosh().powi(-2),
            Func::Asinh => 1.0 / a.hypot(1.0),
            Func::Acosh => 1.0 / ((a - 1.0) * (a + 1.0)).sqrt(),
            Func::Atanh => 1.0 / ((1.0 - a) * (1.0 + a)),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Op {
    Const(f64),
    Var(usize),
    Neg,
    Call(Func),
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Atan2,
}

impl Op {
    fn two(self, a: f64, b: f64, unit: f64) -> f64 {
        match self {
            Op::Add => a + b,
            Op::Sub => a - b,
            Op::Mul => a * b,
            Op::Div => a / b,
            Op::Pow => a.powf(b),
            _ => a.atan2(b) / unit,
        }
    }

    /// The partial derivatives for a and b.
    fn slopes(self, a: f64, b: f64, unit: f64) -> (f64, f64) {
        match self {
            Op::Add => (1.0, 1.0),
            Op::Sub => (1.0, -1.0),
            Op::Mul => (b, a),
            Op::Div => (1.0 / b, -a / b / b),
            Op::Pow => (
                if b == 0.0 { 0.0 } else { b * a.powf(b - 1.0) },
                if a == 0.0 && b > 0.0 { 0.0 } else { a.powf(b) * a.ln() },
            ),
            _ => {
                let r = a.hypot(b);
                (b / r / r / unit, -a / r / r / unit)
            }
        }
    }
}

#[derive(Debug)]
pub struct Formula {
    ops: Vec<Op>,
    /// The name in front of the equals sign.
    pub result: Option<String>,
    /// With every multiplication sign, if some were left out.
    pub read_as: Option<String>,
    pub notes: Vec<String>,
    pub used: Vec<bool>,
}

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Number(f64),
    Name(String),
    /// A power written with raised digits.
    Raised(i32),
    Sign(char),
    End,
}

#[derive(Clone, Debug)]
struct Token {
    kind: Kind,
    text: String,
    spaced: bool,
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

pub fn raised_to_plain(text: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in text.chars() {
        match raised(c) {
            Some(d) => {
                if !inside {
                    out.push('^');
                }
                out.push(d);
                inside = true;
            }
            None => {
                out.push(c);
                inside = false;
            }
        }
    }
    out
}

pub fn starts_name(c: char) -> bool {
    c.is_alphabetic() && c != 'π'
}

pub fn continues_name(c: char) -> bool {
    (c.is_alphanumeric() && c != 'π' && raised(c).is_none()) || matches!(c, '_' | '\'' | '′' | '\u{300}'..='\u{36f}')
}

/// None if the name can be used for a variable, otherwise the reason.
pub fn reserved(name: &str) -> Option<String> {
    (Func::find(name).is_some() || matches!(name, "atan2" | "log")).then(|| format!("\"{name}\" is a function. Use another name for this variable, in the values and in the formula."))
}

fn tokens(text: &str, vars: &[Variable]) -> Result<Vec<Token>, String> {
    let c: Vec<char> = text.chars().collect();
    let defined = |name: &str| vars.iter().any(|v| v.name == name);
    let digit = |i: usize| c.get(i).is_some_and(|c| c.is_ascii_digit());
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
            if c.get(i) == Some(&'.') {
                i += 1;
                while digit(i) {
                    i += 1;
                }
            }
            if c.get(i) == Some(&'.') {
                return Err("Formula: a number has two decimal points. Write 1234.5 without a separator for thousands.".into());
            }
            if matches!(c.get(i), Some('e' | 'E')) {
                let signed = matches!(c.get(i + 1), Some('+' | '-'));
                let first = i + 1 + usize::from(signed);
                if digit(first) {
                    let mantissa: String = c[start..i].iter().collect();
                    // 2e-3 with a variable e, or 2E1 with a variable E1.
                    let mut end = i + 1;
                    while !signed && c.get(end).is_some_and(|c| continues_name(*c)) {
                        end += 1;
                    }
                    let name: String = c[i..end].iter().collect();
                    let mut stop = first;
                    while digit(stop) {
                        stop += 1;
                    }
                    let whole: String = c[start..stop].iter().collect();
                    if defined(&name) {
                        return Err(format!("Formula: \"{whole}\" could be a number with a power of ten, or start with {mantissa} times your variable {name}. Write {mantissa}*{name} for the product, or give the variable another name."));
                    }
                    i = stop;
                }
            }
            let number: String = c[start..i].iter().collect();
            let v: f64 = number.parse().map_err(|_| format!("Formula: \"{}\" is not a number.", shorten(&number)))?;
            if !v.is_finite() || (v != 0.0 && !(1e-300..=1e300).contains(&v)) {
                return Err(format!("Formula: the number {} is outside the range from 1e-300 to 1e300.", shorten(&number)));
            }
            Kind::Number(v)
        } else if ch == 'π' {
            i += 1;
            Kind::Name("pi".into())
        } else if ch == '√' {
            i += 1;
            Kind::Name("√".into())
        } else if starts_name(ch) {
            while c.get(i).is_some_and(|c| continues_name(*c)) {
                i += 1;
            }
            Kind::Name(c[start..i].iter().collect())
        } else if raised(ch).is_some() {
            let mut power = String::new();
            while let Some(d) = c.get(i).copied().and_then(raised) {
                power.push(d);
                i += 1;
            }
            Kind::Raised(power.parse().map_err(|_| "Formula: a raised power could not be read. Write it with ^, such as x^2.".to_string())?)
        } else {
            i += 1;
            Kind::Sign(match ch {
                '+' | '-' | '*' | '/' | '^' | '(' | ')' | ',' => {
                    if ch == '*' && c.get(i) == Some(&'*') {
                        i += 1;
                        '^'
                    } else {
                        ch
                    }
                }
                '−' | '–' => '-',
                '×' | '·' | '⋅' | '∙' => '*',
                '÷' => '/',
                '[' | '{' => '(',
                ']' | '}' => ')',
                '±' => return Err("Formula: the measured values belong in the values, not in the formula. Use a name here, such as x, and write x = 5.1 ± 0.2 in the values.".into()),
                '|' => return Err("Formula: write abs(x) instead of |x|.".into()),
                '%' => return Err("Formula: % is not possible here. Write 0.05 instead of 5%.".into()),
                '=' => return Err("Formula: only one equals sign is possible, with the name of the result in front of it, such as R = V/I.".into()),
                '°' => return Err("Formula: leave out the degree sign and set the angle unit to degrees.".into()),
                ';' => return Err("Formula: only one formula is possible. To separate numbers inside atan2, use a comma.".into()),
                _ => return Err(format!("Formula: the character \"{ch}\" cannot be used. Possible are + - * / ^ ( ), names, numbers and functions.")),
            })
        };
        let text: String = match &kind {
            Kind::Sign(s) => s.to_string(),
            Kind::Raised(n) => format!("^{n}"),
            Kind::Name(n) if n == "√" => "sqrt".into(),
            _ => c[start..i].iter().collect(),
        };
        out.push(Token { kind, text, spaced });
        spaced = false;
    }
    out.push(Token { kind: Kind::End, text: String::new(), spaced });
    Ok(out)
}

struct Parser<'a> {
    tokens: Vec<Token>,
    at: usize,
    depth: usize,
    vars: &'a [Variable],
    ops: Vec<Op>,
    /// The formula again, with every multiplication sign.
    shown: String,
    implicit: bool,
    notes: Vec<String>,
}

pub fn parse(text: &str, vars: &[Variable]) -> Result<Formula, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("Formula: too long. At most {MAX_CHARS} characters are possible."));
    }
    if text.trim().is_empty() {
        return Err("Formula: missing. Enter a formula such as V / I.".into());
    }
    let (result, text) = match text.split_once('=') {
        None => (None, text),
        Some((name, rest)) => {
            let name = name.trim();
            if !(name.chars().next().is_some_and(starts_name) && name.chars().all(continues_name)) {
                return Err(format!("Formula: \"{}\" in front of the equals sign must be one name. Solve the equation for the result first, such as R = V/I.", shorten(name)));
            }
            if vars.iter().any(|v| v.name == name) {
                return Err(format!("Formula: {} is the result, but it also has a line in the values. Remove that line, or use another name for the result.", shorten(name)));
            }
            (Some(name.to_string()), rest)
        }
    };
    let mut p = Parser { tokens: tokens(text, vars)?, at: 0, depth: 0, vars, ops: Vec::new(), shown: String::new(), implicit: false, notes: Vec::new() };
    p.sum()?;
    match p.peek().kind.clone() {
        Kind::End => {}
        Kind::Sign(')') => return Err("Formula: there is a closing bracket without an opening one.".into()),
        Kind::Sign(',') => return Err("Formula: a comma can only separate the two numbers in atan2(y, x). Write decimals with a point (0.5) and leave out thousands separators (1500).".into()),
        _ => return Err(p.unexpected()),
    }
    let mut used = vec![false; vars.len()];
    for op in &p.ops {
        if let Op::Var(i) = op {
            used[*i] = true;
        }
    }
    Ok(Formula { ops: p.ops, result, read_as: p.implicit.then_some(p.shown), notes: p.notes, used })
}

impl Parser<'_> {
    fn peek(&self) -> &Token {
        &self.tokens[self.at]
    }

    fn sign(&self, c: char) -> bool {
        self.peek().kind == Kind::Sign(c)
    }

    fn next(&mut self) -> Token {
        let t = self.tokens[self.at].clone();
        if t.kind != Kind::End {
            self.at += 1;
        }
        self.shown += &match t.kind {
            Kind::Sign('+') => " + ".to_string(),
            Kind::Sign('-') => " - ".to_string(),
            Kind::Sign(',') => ", ".to_string(),
            _ => t.text.clone(),
        };
        t
    }

    fn unexpected(&self) -> String {
        let t = self.peek();
        let before = self.at.checked_sub(1).map(|i| self.tokens[i].text.clone()).unwrap_or_default();
        match t.kind {
            Kind::End if before.is_empty() => "Formula: missing. Enter a formula such as V / I.".into(),
            Kind::End => format!("Formula: something is missing after \"{}\".", shorten(&before)),
            Kind::Number(_) if !before.is_empty() => format!("Formula: \"{} {}\" is not clear. Put an operator such as * or ^ between them.", shorten(&before), shorten(&t.text)),
            _ if before.is_empty() => format!("Formula: it cannot start with \"{}\".", shorten(&t.text)),
            _ => format!("Formula: \"{}\" is not possible after \"{}\".", shorten(&t.text), shorten(&before)),
        }
    }

    fn deeper(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(format!("Formula: more than {MAX_DEPTH} levels of brackets, signs or powers are not possible."));
        }
        Ok(())
    }

    fn sum(&mut self) -> Result<(), String> {
        self.product()?;
        loop {
            let op = match self.peek().kind {
                Kind::Sign('+') => Op::Add,
                Kind::Sign('-') => Op::Sub,
                _ => return Ok(()),
            };
            self.next();
            self.product()?;
            self.ops.push(op);
        }
    }

    fn product(&mut self) -> Result<(), String> {
        let first = self.at;
        self.signed()?;
        let mut divided = false;
        loop {
            match self.peek().kind {
                Kind::Sign(c @ ('*' | '/')) => {
                    divided = c == '/';
                    self.next();
                    self.signed()?;
                    self.ops.push(if divided { Op::Div } else { Op::Mul });
                }
                Kind::Name(_) | Kind::Sign('(') => {
                    let text = |r: std::ops::Range<usize>| shorten(&self.tokens[r].iter().map(|t| t.text.as_str()).collect::<String>());
                    let next = &self.peek().text;
                    if divided {
                        return Err(format!("Formula: the multiplication sign before \"{next}\" is missing, and after a division that has two readings: a/2b could be (a/2)*b or a/(2*b). Write one of these with brackets."));
                    }
                    let power = self.at >= 2 && self.tokens[self.at - 2].kind == Kind::Sign('^') && matches!(self.tokens[self.at - 1].kind, Kind::Number(_));
                    if power && !self.peek().spaced {
                        let n = &self.tokens[self.at - 1].text;
                        return Err(format!("Formula: \"{}\" is not clear. Write ^{n}*{next} or ^({n}*{next}).", text(self.at - 2..self.at + 1)));
                    }
                    if let (Kind::Number(_), Kind::Sign('(')) = (&self.tokens[self.at - 1].kind, &self.peek().kind) {
                        if let (Some(Kind::Number(_)), Some(Kind::Sign(')'))) = (self.tokens.get(self.at + 1).map(|t| &t.kind), self.tokens.get(self.at + 2).map(|t| &t.kind)) {
                            return Err(format!("Formula: \"{}\" could be a product or a number with its uncertainty. Write * for a product. A number with an uncertainty needs a name here and a line in the values.", text(self.at - 1..self.at + 3)));
                        }
                    }
                    self.implicit = true;
                    self.shown.push('*');
                    self.signed()?;
                    self.ops.push(Op::Mul);
                }
                Kind::Number(_) if self.at > first => return Err(self.unexpected()),
                _ => return Ok(()),
            }
        }
    }

    fn signed(&mut self) -> Result<(), String> {
        let minus = self.sign('-');
        if !minus && !self.sign('+') {
            return self.power();
        }
        self.deeper()?;
        self.at += 1;
        self.shown.push(if minus { '-' } else { '+' });
        self.signed()?;
        self.depth -= 1;
        if minus {
            self.ops.push(Op::Neg);
        }
        Ok(())
    }

    fn power(&mut self) -> Result<(), String> {
        self.primary()?;
        if let Kind::Raised(n) = self.peek().kind {
            self.next();
            self.ops.extend([Op::Const(n.into()), Op::Pow]);
            if matches!(self.peek().kind, Kind::Raised(_) | Kind::Sign('^')) {
                return Err("Formula: a power of a power needs brackets, such as (x^2)^3.".into());
            }
            return Ok(());
        }
        if !self.sign('^') {
            return Ok(());
        }
        self.next();
        let start = self.at;
        self.deeper()?;
        self.signed()?;
        self.depth -= 1;
        self.ops.push(Op::Pow);
        if self.tokens[start..self.at].iter().any(|t| t.kind == Kind::Sign('^')) && !matches!(self.tokens[start].kind, Kind::Sign('(')) {
            let note = "a^b^c is read as a^(b^c).".to_string();
            if !self.notes.contains(&note) {
                self.notes.push(note);
            }
        }
        if self.at == start + 1 && self.tokens[start].text == "1" && self.sign('/') {
            if let Some(Token { kind: Kind::Number(_), text, .. }) = self.tokens.get(self.at + 1) {
                return Err(format!("Formula: \"^1/{text}\" could be ^(1/{text}), a root, or a division by {text}. Write it with brackets."));
            }
        }
        Ok(())
    }

    fn primary(&mut self) -> Result<(), String> {
        match self.peek().kind.clone() {
            Kind::Number(v) => {
                self.next();
                self.ops.push(Op::Const(v));
                Ok(())
            }
            Kind::Sign('(') => {
                self.next();
                self.deeper()?;
                self.sum()?;
                self.depth -= 1;
                self.close()
            }
            Kind::Name(name) => self.name(&name),
            _ => Err(self.unexpected()),
        }
    }

    fn close(&mut self) -> Result<(), String> {
        match self.peek().kind {
            Kind::Sign(')') => {
                self.next();
                Ok(())
            }
            Kind::End => Err("Formula: a closing bracket is missing.".into()),
            Kind::Sign(',') => Err("Formula: a comma can only separate the two numbers in atan2(y, x). Write decimals with a point (0.5) and leave out thousands separators (1500).".into()),
            _ => Err(self.unexpected()),
        }
    }

    fn name(&mut self, name: &str) -> Result<(), String> {
        if let Some(i) = self.vars.iter().position(|v| v.name == name) {
            self.next();
            self.ops.push(Op::Var(i));
            return Ok(());
        }
        let constant = match name {
            "pi" => Some(std::f64::consts::PI),
            "e" => {
                let note = "e in the formula is 2.71828..., the base of the natural logarithm. For another e, such as the elementary charge, add a line for it to the values.".to_string();
                if !self.notes.contains(&note) {
                    self.notes.push(note);
                }
                Some(std::f64::consts::E)
            }
            _ => None,
        };
        if let Some(v) = constant {
            self.next();
            self.ops.push(Op::Const(v));
            return Ok(());
        }
        if name == "log" {
            return Err("Formula: log has two meanings. Write ln(x) for the natural logarithm or log10(x) for base 10.".into());
        }
        let function = Func::find(name);
        if function.is_none() && name != "atan2" {
            return Err(self.unknown(name));
        }
        let label = function.map_or("atan2", Func::name);
        self.next();
        if !self.sign('(') {
            return Err(match self.peek().kind {
                Kind::Raised(-1) => format!("Formula: {label}⁻¹ is not clear. Write a{label}(x) for the inverse function or 1/{label}(x)."),
                Kind::Sign('^') | Kind::Raised(_) => format!("Formula: write the power behind the brackets: {label}(x)^2 instead of {label}^2(x)."),
                _ => format!("Formula: {label} needs brackets, such as {label}(x)."),
            });
        }
        self.next();
        self.deeper()?;
        self.sum()?;
        match function {
            Some(f) => {
                if self.sign(',') {
                    return Err(format!("Formula: {label} takes one number. Write decimals with a point (0.5), not with a comma."));
                }
                self.ops.push(Op::Call(f));
            }
            None => {
                if !self.sign(',') {
                    return Err("Formula: atan2 needs two numbers, such as atan2(y, x).".into());
                }
                self.next();
                self.sum()?;
                if self.sign(',') {
                    return Err("Formula: atan2 takes two numbers, y and x. Write decimals with a point (0.5), not with a comma.".into());
                }
                self.ops.push(Op::Atan2);
            }
        }
        self.depth -= 1;
        self.close()
    }

    fn unknown(&self, name: &str) -> String {
        let shown = shorten(name);
        let lower = name.to_lowercase();
        if let Some(v) = self.vars.iter().find(|v| v.name.to_lowercase() == lower) {
            return format!("Formula: {shown} has no value, but {} has. Capital and small letters are different; use the same name in both places.", v.name);
        }
        if Func::find(&lower).is_some() {
            return format!("Formula: write {lower} in small letters.");
        }
        // xy, 2 pi r written as pir, x2
        let mut parts: Vec<&str> = Vec::new();
        let mut rest = name;
        while !rest.is_empty() {
            let known = self.vars.iter().map(|v| v.name.as_str()).chain(["pi"]).filter(|n| rest.starts_with(n)).max_by_key(|n| n.len());
            let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            let len = match known {
                Some(n) => n.len(),
                None if digits > 0 && !parts.is_empty() => digits,
                None => break,
            };
            let (part, after) = rest.split_at(len);
            parts.push(part);
            rest = after;
        }
        if rest.is_empty() {
            return format!("Formula: {shown} has no value. For a product, write {}. Otherwise add a line for {shown} to the values.", shorten(&parts.join("*")));
        }
        let call = matches!(self.tokens.get(self.at + 1).map(|t| &t.kind), Some(Kind::Sign('(')));
        if call {
            return format!("Formula: {shown} is not a known function or a name in the values. Functions: {FUNCTIONS}.");
        }
        format!("Formula: {shown} has no value. Add a line such as {shown} = 5.1 ± 0.2 to the values. For a product of two variables, write a*b.")
    }
}

/// A number with what rounding inside the calculation can have changed, and the partial
/// derivatives in the same form.
pub struct Exact {
    pub value: f64,
    pub error: f64,
    pub slopes: Vec<(f64, f64)>,
}

/// How a slope changes when its argument moves by its rounding error.
fn slope_error(at: impl Fn(f64) -> f64, a: f64, error: f64) -> f64 {
    let d = at(a);
    let change = (at(a + error) - at(a - error)).abs();
    4.0 * EPS * d.abs() + if error > 0.0 && change.is_finite() { change } else { 0.0 }
}

impl Formula {
    pub fn trig(&self) -> Option<&'static str> {
        self.ops.iter().find_map(|op| match op {
            Op::Call(f) if f.takes_angle() || f.gives_angle() => Some(f.name()),
            Op::Atan2 => Some("atan2"),
            _ => None,
        })
    }

    /// Without explanations; not a number where the formula has no value.
    pub fn value(&self, x: &[f64], unit: f64, stack: &mut Vec<f64>) -> f64 {
        stack.clear();
        for op in &self.ops {
            let v = match *op {
                Op::Const(v) => v,
                Op::Var(i) => x[i],
                Op::Neg => -stack.pop().unwrap_or(f64::NAN),
                Op::Call(f) => f.value(stack.pop().unwrap_or(f64::NAN), unit),
                _ => {
                    let b = stack.pop().unwrap_or(f64::NAN);
                    op.two(stack.pop().unwrap_or(f64::NAN), b, unit)
                }
            };
            stack.push(v);
        }
        stack.pop().unwrap_or(f64::NAN)
    }

    /// With the partial derivatives for every variable that has an uncertainty in `u`; the
    /// others are constants. `angle` gets the first argument of sin, cos or tan.
    pub fn derive(&self, x: &[f64], u: &[f64], unit: f64, angle: &mut Option<(&'static str, f64)>) -> Result<Exact, String> {
        let n = x.len();
        let literal = |v: f64| Exact { value: v, error: if v.fract() == 0.0 && v.abs() < 1e15 { 0.0 } else { v.abs() * EPS / 2.0 }, slopes: vec![(0.0, 0.0); n] };
        let mut stack: Vec<Exact> = Vec::new();
        // A step gave 0 only because its result is below the smallest possible number.
        let mut tiny = false;
        for op in &self.ops {
            let out = match *op {
                Op::Const(v) => literal(v),
                Op::Var(i) => {
                    let mut v = literal(x[i]);
                    v.slopes[i] = (f64::from(u8::from(u[i] > 0.0)), 0.0);
                    v
                }
                Op::Neg => {
                    let mut a = stack.pop().ok_or("Formula: empty")?;
                    a.value = -a.value;
                    a.slopes.iter_mut().for_each(|s| s.0 = -s.0);
                    a
                }
                Op::Call(f) => {
                    let a = stack.pop().ok_or("Formula: empty")?;
                    if f.takes_angle() && angle.is_none() {
                        *angle = Some((f.name(), a.value));
                    }
                    let out = call(f, a, unit)?;
                    tiny |= f == Func::Exp && out.value == 0.0;
                    out
                }
                _ => {
                    let b = stack.pop().ok_or("Formula: empty")?;
                    let a = stack.pop().ok_or("Formula: empty")?;
                    let nonzero = a.value != 0.0 && (b.value != 0.0 || *op == Op::Pow);
                    let out = combine(*op, a, b, unit)?;
                    tiny |= nonzero && out.value == 0.0 && matches!(op, Op::Mul | Op::Div | Op::Pow);
                    out
                }
            };
            if !out.value.is_finite() || out.slopes.iter().any(|s| !s.0.is_finite()) {
                return Err("Formula: a number in the calculation is too large. Use larger units, so that the values are closer to 1.".into());
            }
            stack.push(out);
        }
        let out = stack.pop().ok_or("Formula: empty")?;
        if tiny && out.value == 0.0 {
            return Err("Formula: a number in the calculation is too small. Use smaller units, so that the values are closer to 1.".into());
        }
        Ok(out)
    }
}

fn moves(a: &Exact) -> bool {
    a.slopes.iter().any(|s| s.0 != 0.0)
}

fn call(f: Func, a: Exact, unit: f64) -> Result<Exact, String> {
    let name = f.name();
    let x = a.value;
    let shown = crate::format::show(x, 6);
    let outside = |range: &str| Err(format!("Formula: {name}({shown}) has no value. The number in {name} must be {range}."));
    match f {
        Func::Sqrt if x < 0.0 => return outside("0 or more"),
        Func::Ln | Func::Log10 | Func::Log2 if x <= 0.0 => return outside("above 0"),
        Func::Asin | Func::Acos if x.abs() > 1.0 => return outside("from -1 to 1"),
        Func::Acosh if x < 1.0 => return outside("1 or more"),
        Func::Atanh if x.abs() >= 1.0 => return outside("between -1 and 1"),
        Func::Tan if (x * unit).cos().abs() <= 4.0 * (a.error * unit + EPS * (x * unit).abs()) => return outside("away from a quarter turn, where the tangent is infinite"),
        _ => {}
    }
    let mut value = f.value(x, unit);
    let slope = f.slope(x, unit);
    if !moves(&a) {
        let known = if slope.is_finite() { slope.abs() * a.error } else { 0.0 };
        let error = known + 2.0 * EPS * value.abs();
        let zero = f.takes_angle() && value.abs() <= 2.0 * (error + EPS * (x * slope).abs());
        return Ok(Exact { value: if zero { 0.0 } else { value }, error, slopes: a.slopes });
    }
    if !slope.is_finite() && value.is_finite() {
        return Err(format!("Formula: {name} has no usable slope at {shown}, so the uncertainty cannot be calculated from partial derivatives there. Use a value a little away from {shown}, or estimate the range of the result by hand."));
    }
    let mut error = slope.abs() * a.error + 2.0 * EPS * value.abs();
    if f.takes_angle() {
        // The rounding of pi: sin(180 degrees) is 0.
        error += EPS * (x * unit * slope / unit).abs();
        if value.abs() <= 2.0 * error {
            value = 0.0;
        }
    }
    let wobble = slope_error(|x| f.slope(x, unit), x, a.error.max(if f.takes_angle() { EPS * x.abs() } else { 0.0 }));
    let slopes = a.slopes.iter().map(|(g, e)| (slope * g, slope.abs() * e + wobble * g.abs())).collect();
    Ok(Exact { value, error, slopes })
}

fn combine(op: Op, a: Exact, b: Exact, unit: f64) -> Result<Exact, String> {
    let (x, y) = (a.value, b.value);
    match op {
        Op::Div if y == 0.0 || y.abs() <= 2.0 * b.error => return Err("Formula: it divides by zero at these values.".into()),
        Op::Pow if y < 0.0 && x.abs() <= 2.0 * a.error => return Err("Formula: it divides by zero at these values.".into()),
        Op::Pow if x == 0.0 && y <= 0.0 => return Err("Formula: zero to the power of zero has no value.".into()),
        Op::Pow if x < 0.0 && y.fract() != 0.0 => return Err(format!("Formula: a negative number ({}) to the power of {} has no real value. For a cube root, use cbrt(x).", crate::format::show(x, 6), crate::format::show(y, 6))),
        Op::Pow if x < 0.0 && moves(&b) => return Err("Formula: a negative number to an uncertain power has no real value for most powers. Make the power exact, without ± in the values.".into()),
        Op::Atan2 if x == 0.0 && y == 0.0 => return Err("Formula: atan2(0, 0) has no value.".into()),
        _ => {}
    }
    let value = op.two(x, y, unit);
    let (mut p, mut q) = op.slopes(x, y, unit);
    // A slope that nothing depends on may be infinite, as in 0^0.5 with an exact 0.
    if !moves(&a) && !p.is_finite() {
        p = 0.0;
    }
    if !moves(&b) && !q.is_finite() {
        q = 0.0;
    }
    if value.is_finite() && !p.is_finite() && x == 0.0 {
        return Err("Formula: a root has no usable slope at 0, so the uncertainty cannot be calculated from partial derivatives there. Use a value a little away from 0, or estimate the range of the result by hand.".into());
    }
    let error = p.abs() * a.error + q.abs() * b.error + EPS * value.abs();
    let bend = |of_a: bool| {
        let slope = |x: f64, y: f64| if of_a { op.slopes(x, y, unit).0 } else { op.slopes(x, y, unit).1 };
        if matches!(op, Op::Add | Op::Sub) { 0.0 } else { slope_error(|x| slope(x, y), x, a.error) + slope_error(|y| slope(x, y), y, b.error) }
    };
    let (bp, bq) = (if moves(&a) { bend(true) } else { 0.0 }, if moves(&b) { bend(false) } else { 0.0 });
    let slopes = a.slopes.iter().zip(&b.slopes).map(|((g, ge), (h, he))| {
        let (s, t) = (p * g, q * h);
        (s + t, p.abs() * ge + q.abs() * he + bp * g.abs() + bq * h.abs() + EPS * (s.abs() + t.abs()))
    }).collect();
    Ok(Exact { value, error, slopes })
}
