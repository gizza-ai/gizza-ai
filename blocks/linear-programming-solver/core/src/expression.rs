//! Works out linear expressions such as 2x + 3(y - 1) - z/2.
use crate::lex::{Kind, Token};
use crate::number::short;
use num_rational::BigRational as Q;
use num_traits::{One, Zero};
use std::collections::BTreeMap;

const MAX_DEPTH: usize = 20;
/// Largest numerator and denominator, in bits, while an expression is worked out.
const MAX_BITS: u64 = 700;
/// Most operations on fractions, for the whole problem. 31 expressions with 20
/// variables each need less than a tenth of it.
const MAX_OPERATIONS: u32 = 40_000;

/// constant + the sum of factor * variable
#[derive(Clone, Default)]
pub struct Linear {
    pub constant: Q,
    /// By the number of the variable. It stays here even if its factor becomes zero.
    pub factors: BTreeMap<usize, Q>,
}

/// What is known about the problem while its parts are read.
#[derive(Default)]
pub struct Names {
    pub list: Vec<String>,
    /// The first text such as 1/2x.
    pub fraction: Option<String>,
    pub operations: u32,
}

impl Names {
    pub fn index(&mut self, name: &str) -> usize {
        self.list.iter().position(|n| n == name).unwrap_or_else(|| {
            self.list.push(name.into());
            self.list.len() - 1
        })
    }
}

pub fn expression(tokens: &[Token], names: &mut Names) -> Result<Linear, String> {
    let mut parser = Parser { tokens, at: 0, depth: 0, names };
    let value = parser.sum()?;
    if parser.at < tokens.len() {
        return Err("a closing bracket has no opening bracket.".into());
    }
    Ok(value)
}

struct Parser<'a> {
    tokens: &'a [Token],
    at: usize,
    depth: usize,
    names: &'a mut Names,
}

impl Parser<'_> {
    fn sign(&self) -> Option<char> {
        match self.tokens.get(self.at)?.kind {
            Kind::Sign(c) => Some(c),
            _ => None,
        }
    }

    fn sum(&mut self) -> Result<Linear, String> {
        let mut total = self.product()?;
        while let Some(c @ ('+' | '-')) = self.sign() {
            self.at += 1;
            let next = self.product()?;
            total = add(total, &next, c == '-', &mut self.names.operations)?;
        }
        Ok(total)
    }

    fn product(&mut self) -> Result<Linear, String> {
        let mut total = self.factor()?;
        loop {
            let operator = match self.tokens.get(self.at).map(|t| &t.kind) {
                Some(Kind::Sign('+' | '-' | ')')) | None => return Ok(total),
                Some(Kind::Sign(c @ ('*' | '/'))) => Some(*c),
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
                    return Err("a division by a variable is not linear.".into());
                }
                if next.constant.is_zero() {
                    return Err("there is a division by zero.".into());
                }
                total = self.scale(total, &next.constant.recip())?;
                continue;
            }
            if operator.is_none() && next.factors.is_empty() {
                return Err("two numbers are multiplied without a sign. Write 2*(3) for a product.".into());
            }
            total = match (total.factors.is_empty(), next.factors.is_empty()) {
                (true, _) => self.scale(next, &total.constant)?,
                (_, true) => self.scale(total, &next.constant)?,
                _ => return Err("a product of variables is not linear.".into()),
            };
        }
    }

    /// What may follow a factor directly: a variable or a bracket after a number.
    fn check_adjacent(&mut self, total: &Linear) -> Result<(), String> {
        let text = |t: &Token| match &t.kind {
            Kind::Number(_, t) => short(t),
            Kind::Name(n) => n.clone(),
            Kind::Sign(c) => c.to_string(),
            _ => String::new(),
        };
        let (previous, next) = (&self.tokens[self.at - 1], &self.tokens[self.at]);
        let pair = format!("{} {}", text(previous), text(next));
        match (&previous.kind, &next.kind) {
            (Kind::Number(..), Kind::Number(..)) => return Err(format!("\"{pair}\" is two numbers without a sign between them. Leave out thousands separators, and write a mixed number such as 1 1/2 as 3/2.")),
            (Kind::Name(n), Kind::Sign('(')) => return Err(format!("\"{n}(\" looks like a function or a product of variables. Only linear expressions are supported.")),
            (_, Kind::Number(..)) => return Err(format!("in \"{pair}\", the number stands after the variable or bracket. Write the factor first, such as 2x, or put a semicolon between two constraints.")),
            (Kind::Name(_), Kind::Name(_)) => return Err(format!("\"{pair}\" has no sign between the names. Write names of several words with an underscore, such as oak_tables, and put a semicolon or a new line between constraints.")),
            _ if !total.factors.is_empty() => return Err(format!("\"{pair}\" has no sign in between. Put a semicolon or a new line between constraints.")),
            _ => {}
        }
        if self.at >= 3 && next.tight && self.tokens[self.at - 2].is_sign('/') {
            if let (Kind::Number(_, d), Kind::Name(n), Kind::Number(_, a)) = (&previous.kind, &next.kind, &self.tokens[self.at - 3].kind) {
                let shown = format!("{}/{}{n}", short(a), short(d));
                self.names.fraction.get_or_insert(shown);
            }
        }
        Ok(())
    }

    fn factor(&mut self) -> Result<Linear, String> {
        let mut negative = false;
        while let Some(c @ ('+' | '-')) = self.sign() {
            negative ^= c == '-';
            self.at += 1;
        }
        let token = self.tokens.get(self.at).map(|t| t.kind.clone());
        self.at += 1;
        let value = match token {
            Some(Kind::Number(q, _)) => Linear { constant: q, factors: BTreeMap::new() },
            Some(Kind::Name(n)) => Linear { constant: Q::zero(), factors: BTreeMap::from([(self.names.index(&n), Q::one())]) },
            Some(Kind::Sign('(')) => {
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
            Some(Kind::Sign(c)) => return Err(format!("a number or variable is missing before \"{c}\".")),
            Some(_) => return Err("there is a comma or colon in the wrong place.".into()),
            None => return Err("a number or variable is missing at the end of an expression.".into()),
        };
        if negative { self.scale(value, &-Q::one()) } else { Ok(value) }
    }

    fn scale(&mut self, mut a: Linear, by: &Q) -> Result<Linear, String> {
        for v in std::iter::once(&mut a.constant).chain(a.factors.values_mut()) {
            *v = check(&*v * by, &mut self.names.operations)?;
        }
        Ok(a)
    }
}

pub fn add(mut a: Linear, b: &Linear, subtract: bool, operations: &mut u32) -> Result<Linear, String> {
    let mut to = |v: &mut Q, by: &Q| {
        *v = check(if subtract { &*v - by } else { &*v + by }, operations)?;
        Ok::<(), String>(())
    };
    to(&mut a.constant, &b.constant)?;
    for (name, v) in &b.factors {
        to(a.factors.entry(*name).or_insert_with(Q::zero), v)?;
    }
    Ok(a)
}

fn check(q: Q, operations: &mut u32) -> Result<Q, String> {
    *operations += 1;
    if *operations > MAX_OPERATIONS {
        return Err("the sums and products are too long to work out. Shorten them, and multiply out brackets that contain many variables.".into());
    }
    if q.numer().bits().max(q.denom().bits()) > MAX_BITS {
        return Err("the numbers become too long to work out exactly. Use fewer different denominators and shorter numbers.".into());
    }
    Ok(q)
}
