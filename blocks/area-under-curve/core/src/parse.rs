//! Reads a formula. What a person could mean in two ways is an error, or gets a note.
use crate::ast::{Ast, F};
use crate::lex::{tokens, Kind, Token, GREEK};
use gizza_ai_number_text::shorten;

pub const MAX_CHARS: usize = 500;
pub const MAX_NESTING: usize = 40;
pub const MAX_POWER: i32 = 100;

pub const FUNCTIONS: &str = "sqrt, cbrt, abs or |x|, exp, ln, log10, log2, log_3 (any base), sin, cos, tan, sec, csc, cot, asin, acos, atan, sinh, cosh, tanh, sech, csch, coth, asinh, acosh, atanh";

#[derive(Debug)]
pub struct Parsed {
    pub ast: Ast,
    /// Name of the variable; `x` if there is none.
    pub var: String,
    pub notes: Vec<String>,
}

/// Text of the visitor in a message.
pub fn quote(text: &str) -> String {
    let clean: String = text.trim().chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    format!("“{}”", shorten(&clean, 40))
}

/// What a name stands for.
enum Word {
    Var,
    Call(F),
    Log,
    Pi,
    E,
}

struct Parser {
    t: Vec<Token>,
    i: usize,
    depth: usize,
    /// Open absolute value bars at this bracket level.
    bars: usize,
    var: Option<String>,
    notes: Vec<String>,
}

impl Parser {
    fn now(&self) -> &Token {
        &self.t[self.i.min(self.t.len() - 1)]
    }

    fn next(&self) -> &Token {
        &self.t[(self.i + 1).min(self.t.len() - 1)]
    }

    fn is(&self, c: char) -> bool {
        self.now().kind == Kind::Sign(c)
    }

    fn eat(&mut self, c: char) -> bool {
        let yes = self.is(c);
        self.i += yes as usize;
        yes
    }

    fn note(&mut self, text: String) {
        if !self.notes.contains(&text) {
            self.notes.push(text);
        }
    }

    fn deeper(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > MAX_NESTING {
            return Err(format!("The formula has more than {MAX_NESTING} brackets, signs or powers inside each other. Simplify it."));
        }
        Ok(())
    }

    fn word(&mut self, name: &str) -> Result<Word, String> {
        let low = name.to_lowercase();
        if name == "π" || low == "pi" {
            return Ok(Word::Pi);
        }
        if name == "e" {
            return Ok(Word::E);
        }
        if name == "E" {
            return Err("E has no meaning here. Write e for 2.71828..., or use another letter for the variable.".into());
        }
        if let Some(f) = F::find(name) {
            return Ok(Word::Call(f));
        }
        if low == "log" {
            return Ok(Word::Log);
        }
        let shown = quote(name);
        if let Some(digits) = low.strip_prefix("log").filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())) {
            return Err(format!("{shown} is not clear. Write the base behind an underscore: log_{digits}(x)."));
        }
        if matches!(low.as_str(), "inf" | "infinity" | "oo") {
            return Err("Infinity can only be a limit of the integral, not a part of a formula.".into());
        }
        let symbol = name.chars().next().unwrap_or('x');
        let greek = GREEK.iter().any(|(g, n)| *g == name || *n == low) || matches!(symbol, 'ϕ' | 'ϑ');
        let single = name.chars().count() == 1 || name.chars().nth(1) == Some('_') && name.chars().count() > 2;
        if single || greek {
            return match &self.var {
                Some(v) if v != name => Err(format!("There are two different letters, {v} and {name}. Only one variable is possible: write numbers for the others{}.", if v.to_lowercase() == low { ", and do not mix capitals and small letters" } else { "" })),
                _ => {
                    self.var = Some(name.into());
                    Ok(Word::Var)
                }
            };
        }
        // Where could the visitor have forgotten something?
        let begin = F::all_names().filter(|f| low.starts_with(f)).max_by_key(|f| f.len());
        let end = F::all_names().filter(|f| low.ends_with(f)).max_by_key(|f| f.len());
        Err(match (begin, end) {
            (Some(f), _) => format!("{shown} is not clear. Write the argument in brackets, such as {f}(x)."),
            (_, Some(f)) => {
                let rest = name.get(..name.len() - f.len()).unwrap_or("x");
                format!("{shown} is not clear. For a product write a multiplication sign: {rest}*{f}(...).")
            }
            _ if name.len() == 2 && name.is_ascii() => format!("{shown} could be a product or one name. Write a multiplication sign: {}*{}. Only one variable is possible.", &name[..1], &name[1..]),
            _ => format!("{shown} is not known. The functions are {FUNCTIONS}. For a product write a multiplication sign, such as x*y."),
        })
    }

    fn sum(&mut self) -> Result<Ast, String> {
        let mut left = self.product()?;
        loop {
            if self.eat('+') {
                left = Ast::Add(left.into(), self.product()?.into());
            } else if self.eat('-') {
                left = Ast::Sub(left.into(), self.product()?.into());
            } else {
                return Ok(left);
            }
        }
    }

    /// Does an operand start here, so that it is multiplied without a sign?
    fn operand_follows(&self) -> bool {
        match self.now().kind {
            Kind::Num | Kind::Name | Kind::Sign('(') | Kind::Sign('√') => true,
            Kind::Sign('|') => self.bars == 0,
            _ => false,
        }
    }

    fn product(&mut self) -> Result<Ast, String> {
        if self.is('-') || self.is('+') {
            self.deeper()?;
            let minus = self.is('-');
            self.i += 1;
            let power = matches!(self.now().kind, Kind::Num | Kind::Name) && matches!(self.next().kind, Kind::Sign('^') | Kind::Raised);
            let inner = self.product()?;
            self.depth -= 1;
            if minus && power {
                let mut first = &inner;
                while let Ast::Mul(a, _) | Ast::Div(a, _) = first {
                    first = a;
                }
                if let Ast::Pow(a, b) = first {
                    if **a == Ast::X || matches!(**a, Ast::Num(..)) {
                        let v = self.var.clone().unwrap_or("x".into());
                        let p = first.text(&v);
                        let both = Ast::Pow(Ast::Neg(a.clone()).into(), b.clone()).text(&v);
                        self.note(format!("-{p} was read as -({p}). If you mean the power of a negative number, write {both}."));
                    }
                }
            }
            return Ok(if minus { Ast::Neg(inner.into()) } else { inner });
        }
        let mut left = self.power()?;
        let mut divided = false;
        loop {
            if self.eat('*') {
                left = Ast::Mul(left.into(), self.factor()?.into());
                divided = false;
            } else if self.eat('/') {
                left = Ast::Div(left.into(), self.factor()?.into());
                divided = true;
            } else if self.operand_follows() {
                let last = self.t[self.i - 1].clone();
                let t = self.now().clone();
                if t.kind == Kind::Num {
                    return Err(match last.kind {
                        Kind::Num => format!("There is no sign between {} and {}. Write +, -, * or / there.", last.text, t.text),
                        _ => format!("{} could be a product or a power. Write for example x*{1} or x^{1}.", quote(&format!("{}{}{}", last.text, if t.spaced { " " } else { "" }, t.text)), t.text),
                    });
                }
                if divided {
                    let mut all = left.clone();
                    let mut divisor = String::new();
                    if let Ast::Div(_, b) = &mut all {
                        divisor = b.text(self.var.as_deref().unwrap_or("x"));
                    }
                    return Err(format!("After a division it is not clear what belongs to the divisor: “/{divisor}{}{}...”. Write a bracket: 1/(2x) or (1/2)x.", if t.spaced { " " } else { "" }, t.text));
                }
                if last.kind == Kind::Name && last.text == "e" && t.kind == Kind::Sign('(') {
                    return Err("“e(...)” is not clear. Write exp(...) for a power of e, or e*(...) for a product.".into());
                }
                left = Ast::Mul(left.into(), self.power()?.into());
            } else {
                return Ok(left);
            }
        }
    }

    /// After * or /, where a sign is possible: 2*-x.
    fn factor(&mut self) -> Result<Ast, String> {
        if self.is('-') || self.is('+') {
            self.deeper()?;
            let minus = self.is('-');
            self.i += 1;
            let a = self.factor()?;
            self.depth -= 1;
            return Ok(if minus { Ast::Neg(a.into()) } else { a });
        }
        self.power()
    }

    fn raised(&self) -> Result<Ast, String> {
        let plain: String = self.now().text.chars().filter_map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹⁻".chars().position(|d| d == c)).map(|i| char::from(b"0123456789-"[i])).collect();
        let digits = plain.strip_prefix('-').unwrap_or(&plain);
        let n = digits.parse::<u32>().ok().filter(|n| *n <= 9999).ok_or_else(|| format!("The power {} could not be read. Write for example x^2.", quote(&self.now().text)))?;
        let num = Ast::Num(n as f64, n.to_string());
        Ok(if plain.len() > digits.len() { Ast::Neg(num.into()) } else { num })
    }

    fn power(&mut self) -> Result<Ast, String> {
        let base = self.atom()?;
        if self.now().kind == Kind::Raised {
            let p = self.raised()?;
            self.i += 1;
            if self.is('^') || self.now().kind == Kind::Raised {
                return Err("There are two powers after each other. Write brackets, such as (x^2)^3.".into());
            }
            return Ok(Ast::Pow(base.into(), p.into()));
        }
        if !self.eat('^') {
            return Ok(base);
        }
        let bracket = self.is('(');
        let exponent = self.exponent()?;
        let v = self.var.clone().unwrap_or("x".into());
        if !bracket || self.t[self.i - 1].kind != Kind::Sign(')') {
            let t = self.now().clone();
            let shown = |a: &Ast| a.text(&v);
            if self.operand_follows() && !t.spaced {
                return Err(format!("“{}^{}{}...” is not clear: where does the power end? Write a bracket, such as e^(2x) or (e^2)*x.", shown(&base), shown(&exponent), t.text));
            }
            if t.kind == Kind::Sign('/') {
                let next = self.next().text.clone();
                if matches!(exponent, Ast::Neg(_)) || exponent.fraction() == Some((1, 1)) {
                    return Err(format!("“{0}^{1}/{2}” is not clear: where does the power end? Write {0}^({1}/{2}) or ({0}^({1}))/{2}.", shown(&base), shown(&exponent), if next == "(" { "(...)".into() } else { next }));
                }
                let p = Ast::Pow(base.clone().into(), exponent.clone().into()).text(&v);
                self.note(format!("{p}/... was read as ({p})/.... If the division belongs to the power, write it in brackets, such as x^(3/2)."));
            }
        }
        Ok(Ast::Pow(base.into(), exponent.into()))
    }

    fn exponent(&mut self) -> Result<Ast, String> {
        self.deeper()?;
        let out = if self.is('-') || self.is('+') {
            let minus = self.is('-');
            self.i += 1;
            let a = self.exponent()?;
            if minus { Ast::Neg(a.into()) } else { a }
        } else {
            let a = self.atom()?;
            if self.now().kind == Kind::Raised || self.is('^') {
                let b = if self.eat('^') {
                    self.exponent()?
                } else {
                    let b = self.raised()?;
                    self.i += 1;
                    b
                };
                let p = Ast::Pow(a.into(), b.into());
                let v = self.var.clone().unwrap_or("x".into());
                self.note(format!("A power of a power was read from the right: the exponent is {}.", p.text(&v)));
                p
            } else {
                a
            }
        };
        self.depth -= 1;
        Ok(out)
    }

    /// From an opening bracket to the closing one.
    fn bracket(&mut self) -> Result<Ast, String> {
        self.i += 1;
        self.deeper()?;
        if self.is(')') {
            return Err("There is an empty pair of brackets.".into());
        }
        let bars = std::mem::take(&mut self.bars);
        let a = self.sum()?;
        self.bars = bars;
        if !self.eat(')') {
            return Err(self.surprise("A closing bracket is missing"));
        }
        self.depth -= 1;
        Ok(a)
    }

    fn surprise(&self, what: &str) -> String {
        match &self.now().kind {
            Kind::End => format!("{what} at the end of the formula."),
            _ => format!("{what} before {}.", quote(&self.now().text)),
        }
    }

    fn atom(&mut self) -> Result<Ast, String> {
        let t = self.now().clone();
        match t.kind {
            Kind::Num => {
                self.i += 1;
                let text = t.text.replace('−', "-").replace('E', "e").replace("e+", "e");
                let v: f64 = text.parse().map_err(|_| format!("{} could not be read as a number.", quote(&text)))?;
                let zero = !text.split('e').next().unwrap_or("").bytes().any(|b| (b'1'..=b'9').contains(&b));
                if !zero && !(1e-100..=1e100).contains(&v) {
                    return Err(format!("The number {} is out of range. The smallest is 1e-{MAX_POWER}, the largest 1e{MAX_POWER}.", quote(&text)));
                }
                if let Some((w, f)) = text.split_once('.') {
                    if f.len() == 3 && f.bytes().all(|b| b.is_ascii_digit()) && (1..=3).contains(&w.len()) && !w.starts_with('0') {
                        self.note(format!("The point in {text} was read as the decimal mark, not as a separator for thousands ({w}{f})."));
                    }
                }
                if text.contains('e') {
                    self.note(format!("{text} was read as a power of ten, not as a product with e."));
                }
                let text = match text.strip_prefix('.') {
                    Some(rest) => format!("0.{rest}"),
                    None => text.trim_end_matches('.').to_string(),
                };
                Ok(Ast::Num(v, text))
            }
            Kind::Name => {
                let word = self.word(&t.text)?;
                self.i += 1;
                match word {
                    Word::Var => Ok(Ast::X),
                    Word::Pi => Ok(Ast::Pi),
                    Word::E => Ok(Ast::E),
                    Word::Call(f) => self.call(f),
                    Word::Log => self.log(),
                }
            }
            Kind::Sign('(') => self.bracket(),
            Kind::Sign('|') if self.bars == 0 => self.bar(),
            Kind::Sign('√') => {
                self.i += 1;
                let a = match self.now().kind {
                    Kind::Sign('(') => self.bracket()?,
                    Kind::Num | Kind::Name => {
                        let a = self.atom()?;
                        if (self.operand_follows() && !self.now().spaced) || self.is('^') || self.now().kind == Kind::Raised {
                            return Err("It is not clear where the root ends. Write brackets, such as √(2x).".into());
                        }
                        a
                    }
                    _ => return Err(self.surprise("The argument of the root is missing")),
                };
                Ok(Ast::Call(F::Sqrt, a.into()))
            }
            Kind::Raised => Err(format!("The power {} has nothing in front of it.", quote(&t.text))),
            Kind::End => Err("Something is missing at the end of the formula.".into()),
            Kind::Sign(_) => Err(self.surprise("Something is missing")),
        }
    }

    fn bar(&mut self) -> Result<Ast, String> {
        self.i += 1;
        self.deeper()?;
        self.bars += 1;
        let a = self.sum()?;
        self.bars -= 1;
        if !self.eat('|') {
            return Err(self.surprise("The second | of an absolute value is missing"));
        }
        self.depth -= 1;
        Ok(Ast::Call(F::Abs, a.into()))
    }

    fn log(&mut self) -> Result<Ast, String> {
        if !self.eat('_') {
            return Err("“log” could be the natural logarithm or base 10. Write ln(x), log10(x), or log_3(x) for another base.".into());
        }
        let base = match self.now().kind {
            Kind::Num => self.atom()?,
            Kind::Sign('(') => self.bracket()?,
            Kind::Name if self.now().text == "e" => self.atom()?,
            _ => return Err("The base of the logarithm is missing. Write for example log_3(x) or log_(1/2)(x).".into()),
        };
        if !self.is('(') {
            return Err("Write the argument of the logarithm in brackets, such as log_3(x).".into());
        }
        if base.has_x() {
            return Err("The base of a logarithm must be a number.".into());
        }
        Ok(Ast::Log(base.into(), self.bracket()?.into()))
    }

    fn call(&mut self, f: F) -> Result<Ast, String> {
        let name = f.name();
        // sin^2(x)
        let mut power = None;
        if self.now().kind == Kind::Raised {
            power = Some(self.raised()?);
            self.i += 1;
        } else if self.eat('^') {
            let a = self.exponent()?;
            power = Some(a);
        }
        if let Some(p) = &power {
            if !p.fraction().is_some_and(|(n, q)| q == 1 && n > 0) {
                return Err(if p.fraction() == Some((-1, 1)) {
                    format!("{name}^-1 could be the inverse function or 1/{name}(x). Write {} or 1/{name}(x).", if f.uses_angles() && !name.starts_with('a') { format!("a{name}(x)") } else { "the inverse function by its name".into() })
                } else {
                    format!("Write the power behind the brackets: {name}(x)^(...).")
                });
            }
        }
        let arg = match self.now().kind {
            Kind::Sign('(') => self.bracket()?,
            Kind::Sign('|') if self.bars == 0 => self.bar()?,
            // sin x, sin 2x: only if nothing else can belong to it
            Kind::Num | Kind::Name if self.now().spaced || power.is_some() => {
                let unclear = || format!("It is not clear where the argument of {name} ends. Write it in brackets, such as {name}(2x).");
                let mut a = self.atom()?;
                if matches!(a, Ast::Num(..)) && self.now().kind == Kind::Name {
                    let b = self.atom()?;
                    a = Ast::Mul(a.into(), b.into());
                }
                let simple = |a: &Ast| matches!(a, Ast::Num(..) | Ast::X | Ast::Pi | Ast::E);
                let fine = match &a {
                    Ast::Mul(p, q) => simple(p) && simple(q),
                    a => simple(a),
                };
                if !fine || !matches!(self.now().kind, Kind::End | Kind::Sign('+' | '-' | ')' | '|')) {
                    return Err(unclear());
                }
                let v = self.var.clone().unwrap_or("x".into());
                self.note(format!("{name} without brackets was read as {name}({}).", a.text(&v)));
                a
            }
            _ => return Err(format!("Write the argument of {name} in brackets, such as {name}(x).")),
        };
        let call = Ast::Call(f, arg.into());
        Ok(match power {
            Some(p) => {
                let v = self.var.clone().unwrap_or("x".into());
                self.note(format!("{name}^{0}(...) was read as ({name}(...))^{0}.", p.text(&v)));
                Ast::Pow(call.into(), p.into())
            }
            None => call,
        })
    }
}

/// Takes off `f(x) =` and `y =`. Gives the variable, if it was named.
fn without_name(text: &str) -> (&str, Option<String>) {
    let Some((left, right)) = text.split_once('=') else { return (text, None) };
    let l: String = left.chars().filter(|c| !c.is_whitespace()).collect();
    if l == "y" || l == "Y" {
        return (right, None);
    }
    let inner = l.strip_suffix(')').and_then(|l| l.split_once('(')).filter(|(f, v)| f.chars().count() == 1 && f.chars().all(char::is_alphabetic) && !v.is_empty() && v.chars().all(char::is_alphanumeric));
    match inner {
        Some((_, v)) => (right, Some(v.to_string())),
        None => (text, None),
    }
}

pub fn parse(text: &str) -> Result<Parsed, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("The formula is longer than {MAX_CHARS} characters."));
    }
    let (body, named) = without_name(text);
    let mut t = tokens(body)?;
    if t.len() == 1 {
        return Err("There is no function. Write for example x^2.".into());
    }
    let mut notes = Vec::new();
    let mut differential = None;
    // x^2 dx
    if t.len() > 2 {
        let d = t[t.len() - 2].clone();
        if d.kind == Kind::Name && d.text.chars().count() == 2 && d.text.starts_with('d') {
            differential = d.text.get(1..).map(str::to_string);
            t.remove(t.len() - 2);
            notes.push(format!("“{}” at the end was left out: it only names the variable.", d.text));
        }
    }
    let mut p = Parser { t, i: 0, depth: 0, bars: 0, var: None, notes };
    let ast = p.sum()?;
    match p.now().kind {
        Kind::End => {}
        Kind::Sign(')') => return Err("There is a closing bracket without an opening one.".into()),
        Kind::Sign('_') => return Err("The sign _ is only possible in log_3(x) and in names such as x_1.".into()),
        _ => return Err(p.surprise("Something is wrong")),
    }
    for v in [named, differential].into_iter().flatten() {
        match &p.var {
            Some(u) if *u != v => return Err(format!("The variable is called {v} in one place and {u} in the formula. Use the same letter.")),
            _ => p.var = Some(v),
        }
    }
    Ok(Parsed { ast, var: p.var.unwrap_or("x".into()), notes: p.notes })
}
