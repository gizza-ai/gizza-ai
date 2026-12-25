//! Reads and evaluates the expression in one pass, and records the steps.
//!
//! A fraction bar "/" between plain numbers binds tighter than ÷, so 1/2 ÷ 3/4 divides two
//! fractions. Where "/" alone would leave the grouping open, the input is rejected.
use crate::token::{integer, quote, tokens, Compare, Kind, Token};
use crate::{checked, exact, format, too_big, MAX_CHARS, MAX_NESTING, MAX_NUMBER_DIGITS, MAX_STEPS, MAX_STEP_DIGITS};
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, ToPrimitive, Zero};

pub struct Parsed {
    pub left: Q,
    pub right: Option<(Compare, Q)>,
    pub read_as: String,
    pub steps: Vec<String>,
    pub notes: Vec<String>,
}

/// What an operand looks like. Decides where parentheses are shown and what is ambiguous.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    Number,
    /// In parentheses already.
    Group,
    Mixed,
    /// ½ or a/b
    Fraction,
    Negative,
    Power { spaced: bool },
    /// a × b ÷ c, which runs from left to right and needs no parentheses.
    Chain,
    Other,
}

#[derive(Debug, Clone)]
struct Part {
    value: Q,
    text: String,
    shape: Shape,
    /// The shape without a sign.
    inner: Shape,
    start: usize,
    end: usize,
}

impl Part {
    /// The text as an operand of × ÷ / or a sign.
    fn wrapped(&self) -> String {
        match self.shape {
            Shape::Number | Shape::Group => self.text.clone(),
            _ => format!("({})", self.text),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Times,
    Of,
    Divide,
    Slash { spaced: bool },
}

struct Parser<'a> {
    chars: &'a [char],
    tokens: Vec<Token>,
    at: usize,
    depth: usize,
    steps: Vec<String>,
    long_steps: bool,
    more_steps: bool,
    notes: Vec<String>,
}

pub fn run(input: &str) -> Result<Parsed, String> {
    if input.chars().count() > MAX_CHARS {
        return Err(format!("The input is longer than {MAX_CHARS} characters."));
    }
    // Zero-width characters come along when text is copied.
    let clean: String = input.chars().filter(|c| !matches!(c, '\u{200B}' | '\u{2060}' | '\u{FEFF}')).collect();
    let text = clean.trim();
    // "=1/2+1/3" from a spreadsheet, "1/2 + 1/3 = ?" from a worksheet.
    let text = text.strip_prefix('=').unwrap_or(text);
    let text = text.trim_end_matches(|c: char| c == '?' || c.is_whitespace());
    let text = text.strip_suffix('=').unwrap_or(text).trim();
    if text.is_empty() {
        return Err("Enter a calculation, such as 1 1/2 + 2/3, or one fraction to simplify, such as 18/24.".into());
    }
    if text.contains(['\n', '\r']) {
        return Err("Enter one calculation on one line.".into());
    }
    let chars: Vec<char> = text.chars().collect();
    let mut notes = Vec::new();
    let tokens = tokens(&chars, &mut notes)?;
    let mut p = Parser { chars: &chars, tokens, at: 0, depth: 0, steps: Vec::new(), long_steps: false, more_steps: false, notes };

    let left = p.sum()?;
    let mut read_as = left.text.clone();
    let mut right = None;
    if let Some(Kind::Compare(typed)) = p.kind(0) {
        let typed = *typed;
        p.at += 1;
        let part = p.sum()?;
        read_as = format!("{} {} {}", left.text, typed.symbol(), part.text);
        p.compare_step(&left.value, &part.value);
        right = Some((typed, part.value));
    }
    match p.kind(0) {
        None => {}
        Some(Kind::Compare(_)) => return Err("Compare two values at a time, such as 3/4 > 5/7.".into()),
        Some(Kind::Close) => return Err("There is a closing parenthesis without an opening one.".into()),
        Some(_) => return Err(p.missing_operator()),
    }
    if p.long_steps {
        p.notes.push(format!("Steps with numbers of more than {MAX_STEP_DIGITS} digits are left out."));
    }
    if p.more_steps {
        p.notes.push(format!("Only the first {MAX_STEPS} steps are shown."));
    }
    let mut notes: Vec<String> = Vec::new();
    for note in p.notes {
        if !notes.contains(&note) {
            notes.push(note);
        }
    }
    Ok(Parsed { left: left.value, right, read_as, steps: p.steps, notes })
}

impl Parser<'_> {
    fn kind(&self, ahead: usize) -> Option<&Kind> {
        self.tokens.get(self.at + ahead).map(|t| &t.kind)
    }

    /// Whether there is a space before the token.
    fn gap(&self, ahead: usize) -> bool {
        let i = self.at + ahead;
        i > 0 && self.tokens.get(i).is_some_and(|t| t.start > self.tokens[i - 1].end)
    }

    fn typed(&self, start: usize, end: usize) -> String {
        quote(&self.chars[start..end])
    }

    fn missing_operator(&self) -> String {
        let (a, b) = (&self.tokens[self.at - 1], &self.tokens[self.at]);
        if let (Kind::Number { text: x, .. }, Kind::Number { text: y, .. }) = (&a.kind, &b.kind) {
            return format!(
                "There is no operator between {} and {}. Write one number without spaces, a mixed number such as 1 3/4, or put + - * or ÷ between them.",
                quote(&x.chars().collect::<Vec<_>>()),
                quote(&y.chars().collect::<Vec<_>>())
            );
        }
        format!(
            "There is no operator before {}. Write * to multiply, as in 2 * (3/4), or a space for a mixed number, as in 2 3/4.",
            self.typed(b.start, self.chars.len())
        )
    }

    // ---- grammar ----

    fn sum(&mut self) -> Result<Part, String> {
        let mut left = self.product()?;
        loop {
            let minus = match self.kind(0) {
                Some(Kind::Plus) => false,
                Some(Kind::Minus) => true,
                _ => return Ok(left),
            };
            let tight = !self.gap(1);
            self.at += 1;
            let right = self.product()?;
            let one = Q::one();
            if minus && tight && left.shape == Shape::Number && left.value.is_integer() && left.value.is_positive()
                && right.shape == Shape::Fraction && right.value.is_positive() && right.value < one
            {
                self.notes.push(format!("{}-{} was read as a subtraction. For the mixed number, write {} {} with a space.", left.text, right.text, left.text, right.text));
            }
            let value = checked(if minus { exact::add(&left.value, &-&right.value) } else { exact::add(&left.value, &right.value) })?;
            self.sum_step(&left.value, &right.value, minus);
            let shown = if right.shape == Shape::Negative { right.wrapped() } else { right.text };
            left = Part {
                value,
                text: format!("{} {} {shown}", left.text, if minus { '-' } else { '+' }),
                shape: Shape::Other, inner: Shape::Other,
                start: left.start,
                end: right.end,
            };
        }
    }

    /// Operands joined by × ÷ : of /. Operands joined by "/" form a fraction first.
    fn product(&mut self) -> Result<Part, String> {
        let mut parts = vec![self.signed()?];
        let mut ops = Vec::new();
        loop {
            let op = match self.kind(0) {
                Some(Kind::Times) => {
                    self.no_variable()?;
                    Op::Times
                }
                Some(Kind::Of) => Op::Of,
                Some(Kind::Divide) => Op::Divide,
                Some(Kind::Slash) => Op::Slash { spaced: self.gap(0) || self.gap(1) },
                Some(Kind::Number { .. } | Kind::Fraction { .. } | Kind::Open) => return Err(self.missing_operator()),
                _ => break,
            };
            self.at += 1;
            ops.push(op);
            parts.push(self.signed()?);
        }
        if ops.contains(&Op::Of) && ops.contains(&Op::Divide) {
            return Err("“of” next to a division can be read in two ways. Put parentheses around the part that comes first, as in 6 ÷ (1/2 of 3).".into());
        }
        let mut result: Option<Part> = None;
        let mut before = Op::Times;
        let mut i = 0;
        while i < parts.len() {
            let mut end = i;
            while matches!(ops.get(end), Some(Op::Slash { .. })) {
                end += 1;
            }
            let unit = self.bar(&parts[i..=end], &ops[i..end], result.is_some() && before == Op::Divide)?;
            result = Some(match result {
                None => unit,
                Some(left) => self.multiply(left, unit, before)?,
            });
            before = ops.get(end).copied().unwrap_or(Op::Times);
            i = end + 1;
        }
        result.ok_or_else(|| "A number is missing.".into())
    }

    /// "3x - 1" must not become 3 × (-1).
    fn no_variable(&self) -> Result<(), String> {
        let letter = self.chars[self.tokens[self.at].start].is_alphabetic();
        if letter && matches!(self.kind(1), Some(Kind::Plus | Kind::Minus)) {
            return Err("The letter x means times here, not a variable. To multiply by a negative number, use * as in 3 * (-1/2).".into());
        }
        Ok(())
    }

    /// One operand, or operands joined by "/".
    fn bar(&mut self, parts: &[Part], ops: &[Op], after_divide: bool) -> Result<Part, String> {
        let spaced: Vec<bool> = ops.iter().map(|o| matches!(o, Op::Slash { spaced: true })).collect();
        let first = &parts[0];
        if ops.is_empty() {
            return Ok(first.clone());
        }
        let (start, end) = (first.start, parts[parts.len() - 1].end);
        let typed = self.typed(start, end);
        let t: Vec<String> = parts.iter().map(|p| p.text.clone()).collect();
        if after_divide && (spaced[0] || parts.iter().any(|p| p.inner != Shape::Number)) {
            return Err(format!("{typed} after a division can be read in two ways. Put parentheses around it, or around the division before it."));
        }
        // 2/3^2, 16^1/2
        for (i, part) in parts.iter().enumerate() {
            let tight = (i > 0 && !spaced[i - 1]) || spaced.get(i) == Some(&false);
            if let Shape::Power { spaced: loose } = part.inner {
                if tight || loose {
                    return Err(format!("{typed} can be read in two ways, because it is not clear if the power belongs to the whole fraction. Add parentheses: (2/3)^2 or 2/(3^2), 16^(1/2) or (16^1)/2."));
                }
            }
            if part.inner == Shape::Mixed && tight {
                return Err(if i > 0 {
                    format!("{typed} can be read in two ways. Put an operator between the fractions, or parentheses around the mixed number, as in 1/(2 1/3).")
                } else {
                    format!("{typed} can be read in two ways. Put parentheses around the mixed number, as in (1 1/2)/3, or use ÷.")
                });
            }
        }
        // Only "1/3 / 5" is clear: the spaces agree with the order from left to right.
        let clear = parts.len() == 2 || (parts.len() == 3 && !spaced[0] && spaced[1]);
        if !clear {
            let readings = match t.as_slice() {
                [a, b, c] => format!("({a}/{b}) ÷ {c} or {a} ÷ ({b}/{c})"),
                [a, b, c, d] => format!("({a}/{b}) ÷ ({c}/{d}) or (({a}/{b}) ÷ {c}) ÷ {d}"),
                _ => "different groups".into(),
            };
            let readings = if readings.chars().count() > 200 { "different groups".into() } else { readings };
            return Err(format!("{typed} can be read in different ways, such as {readings}. Use ÷ between fractions, or add parentheses."));
        }
        let mut left = first.clone();
        for right in &parts[1..] {
            left = self.fraction(&left, right)?;
        }
        Ok(left)
    }

    fn fraction(&mut self, left: &Part, right: &Part) -> Result<Part, String> {
        if right.value.is_zero() {
            return Err(self.zero(right, "The denominator"));
        }
        let value = checked(exact::multiply(&left.value, &right.value.recip()))?;
        let simple = left.inner == Shape::Number && right.shape == Shape::Number;
        let text = if simple { format!("{}/{}", left.text, right.text) } else { format!("{}/{}", left.wrapped(), right.wrapped()) };
        if simple && left.value.is_integer() && right.value.is_integer() {
            let lowest = format::fraction(&value);
            if lowest != text {
                self.step(format!("{text} = {lowest}"));
            }
        } else {
            self.divide_step(&left.value, &right.value);
        }
        let shape = if simple { Shape::Fraction } else { Shape::Other };
        Ok(Part { value, text, shape, inner: shape, start: left.start, end: right.end })
    }

    fn zero(&self, part: &Part, what: &str) -> String {
        let typed = self.typed(part.start, part.end);
        if part.shape == Shape::Number {
            format!("{what} is 0. Dividing by zero is not possible.")
        } else {
            format!("{what} {typed} is 0. Dividing by zero is not possible.")
        }
    }

    fn multiply(&mut self, left: Part, right: Part, op: Op) -> Result<Part, String> {
        let (value, sign) = if op == Op::Divide {
            if right.value.is_zero() {
                return Err(self.zero(&right, "The divisor"));
            }
            self.divide_step(&left.value, &right.value);
            (exact::multiply(&left.value, &right.value.recip()), '÷')
        } else {
            self.times_step(&left.value, &right.value);
            (exact::multiply(&left.value, &right.value), '×')
        };
        let shown = if left.shape == Shape::Chain { left.text.clone() } else { left.wrapped() };
        Ok(Part {
            value: checked(value)?,
            text: format!("{shown} {sign} {}", right.wrapped()),
            shape: Shape::Chain, inner: Shape::Chain,
            start: left.start,
            end: right.end,
        })
    }

    fn signed(&mut self) -> Result<Part, String> {
        let start = self.tokens.get(self.at).map_or(self.chars.len(), |t| t.start);
        let mut negative = false;
        let mut sign = false;
        while let Some(kind @ (Kind::Minus | Kind::Plus)) = self.kind(0) {
            negative ^= *kind == Kind::Minus;
            sign = true;
            self.at += 1;
        }
        let part = self.power()?;
        if !sign || !negative {
            return Ok(Part { start, ..part });
        }
        if let Shape::Power { .. } = part.shape {
            self.notes.push(format!("-{} was read as -({}). To raise a negative number to a power, put it in parentheses, as in (-2)^2.", part.text, part.text));
        }
        let text = format!("-{}", part.wrapped());
        Ok(Part { value: -part.value, text, shape: Shape::Negative, inner: part.inner, start, end: part.end })
    }

    fn power(&mut self) -> Result<Part, String> {
        let base = self.primary()?;
        if self.kind(0) != Some(&Kind::Power) {
            return Ok(base);
        }
        let spaced = self.gap(0) || self.gap(1);
        self.at += 1;
        if matches!(base.shape, Shape::Mixed | Shape::Fraction) {
            return Err(format!("It is not clear what the power belongs to. Put the fraction in parentheses: ({})^2.", base.text));
        }
        let start = self.tokens.get(self.at).map_or(self.chars.len(), |t| t.start);
        let mut negative = false;
        while let Some(kind @ (Kind::Minus | Kind::Plus)) = self.kind(0) {
            negative ^= *kind == Kind::Minus;
            self.at += 1;
        }
        let mut exponent = self.primary()?;
        if matches!(exponent.shape, Shape::Mixed | Shape::Fraction) {
            return Err(format!("Put the exponent {} in parentheses.", self.typed(start, exponent.end)));
        }
        if self.kind(0) == Some(&Kind::Power) {
            return Err("Two powers in a row can be read in two ways. Add parentheses: (2^3)^2 or 2^(3^2).".into());
        }
        if negative {
            exponent = Part { value: -exponent.value, text: format!("-{}", exponent.text), ..exponent };
        }
        let value = self.raise(&base.value, &exponent.value)?;
        let text = format!("{}^{}", base.wrapped(), exponent.text);
        self.step(format!("{}^{} = {}", shown(&base.value), shown(&exponent.value), format::fraction(&value)));
        Ok(Part { value, text, shape: Shape::Power { spaced }, inner: Shape::Power { spaced }, start: base.start, end: exponent.end })
    }

    fn raise(&self, base: &Q, exponent: &Q) -> Result<Q, String> {
        if base.is_zero() {
            return if exponent.is_positive() {
                Ok(Q::zero())
            } else if exponent.is_zero() {
                Err("0^0 has no agreed value.".into())
            } else {
                Err("0 with a negative exponent is a division by zero.".into())
            };
        }
        let mut base = base.clone();
        let typed = if short(&base) == "…" { "This power".into() } else { format!("{}^({})", shown(&base), short(exponent)) };
        if !exponent.is_integer() {
            if base.is_negative() {
                return Err("A negative number cannot be raised to a power that is not whole.".into());
            }
            base = root(&base, exponent.denom()).ok_or_else(|| {
                format!("{typed} is not a fraction, so it has no exact result here.")
            })?;
        }
        if base.is_one() {
            return Ok(base);
        }
        let n = exponent.numer();
        if (-&base).is_one() {
            return Ok(if n.is_even() { -base } else { base });
        }
        let size = base.numer().bits().max(base.denom().bits()) - 1;
        // 10 bits hold a little more than 3 digits.
        let count = n.abs().to_u32().filter(|e| u64::from(*e) * size <= u64::from(MAX_NUMBER_DIGITS) * 10 / 3).ok_or_else(too_big)?;
        let (top, bottom) = (base.numer().pow(count), base.denom().pow(count));
        checked(if n.is_negative() { Q::new(bottom, top) } else { Q::new(top, bottom) })
    }

    fn primary(&mut self) -> Result<Part, String> {
        let Some(token) = self.tokens.get(self.at).cloned() else {
            return Err("The input ends where a number is expected.".into());
        };
        self.at += 1;
        let (start, end) = (token.start, token.end);
        match token.kind {
            Kind::Number { text, value, whole } => {
                if whole {
                    if let Some(part) = self.mixed(&text, &value, start)? {
                        return Ok(part);
                    }
                } else {
                    self.step(format!("{text} = {}", format::fraction(&value)));
                }
                // 007 is shown as 7.
                let text = if whole { value.to_string() } else { text };
                Ok(Part { value, text, shape: Shape::Number, inner: Shape::Number, start, end })
            }
            Kind::Fraction { top, bottom } => {
                let text = format!("{top}/{bottom}");
                if bottom.is_zero() {
                    return Err("The denominator is 0. Dividing by zero is not possible.".into());
                }
                let value = checked(Q::new(top, bottom))?;
                Ok(Part { value, text, shape: Shape::Fraction, inner: Shape::Fraction, start, end })
            }
            Kind::Open => {
                self.depth += 1;
                if self.depth > MAX_NESTING {
                    return Err(format!("Parentheses can be nested {MAX_NESTING} deep at most."));
                }
                if self.kind(0) == Some(&Kind::Close) {
                    return Err("There is nothing between the parentheses.".into());
                }
                let inner = self.sum()?;
                match self.kind(0) {
                    Some(Kind::Close) => {}
                    None => return Err("A closing parenthesis is missing.".into()),
                    Some(Kind::Compare(_)) => return Err("A comparison cannot be inside parentheses.".into()),
                    Some(_) => return Err(self.missing_operator()),
                }
                let end = self.tokens[self.at].end;
                self.at += 1;
                self.depth -= 1;
                let text = if matches!(inner.shape, Shape::Number | Shape::Group) { inner.text } else { format!("({})", inner.text) };
                Ok(Part { value: inner.value, text, shape: Shape::Group, inner: Shape::Group, start, end })
            }
            _ => Err(format!("A number is expected before {}.", self.typed(start, self.chars.len()))),
        }
    }

    /// The rest of a mixed number, if the whole number just read starts one.
    fn mixed(&mut self, whole: &str, value: &Q, start: usize) -> Result<Option<Part>, String> {
        let (top, bottom, used) = match (self.kind(0), self.kind(1), self.kind(2)) {
            (Some(Kind::Fraction { top, bottom }), ..) => (top.clone(), bottom.clone(), 1),
            (Some(Kind::Number { text: a, whole: true, .. }), Some(Kind::Slash), Some(Kind::Number { text: b, whole: true, .. })) => {
                if self.gap(1) || self.gap(2) {
                    let (a, b) = (integer(a), integer(b));
                    return Err(format!("Write the mixed number without spaces around the fraction bar, as in {whole} {a}/{b}, or put an operator after {whole}."));
                }
                (integer(a), integer(b), 3)
            }
            _ => return Ok(None),
        };
        if bottom.is_zero() {
            return Err("The denominator is 0. Dividing by zero is not possible.".into());
        }
        let first = self.tokens[self.at].start;
        if used == 3 && self.chars[first] == '0' {
            let digits: String = self.chars[first..self.tokens[self.at].end].iter().collect();
            return Err(format!("{whole} {digits}/{bottom} is not a mixed number. Write {whole}{digits}/{bottom} without a space if it is one number."));
        }
        if top >= bottom {
            return Err(format!(
                "{whole} {top}/{bottom} is not a mixed number, because {top}/{bottom} is not less than 1. Write {whole}{top}/{bottom} if it is one number, or {whole} + {top}/{bottom}."
            ));
        }
        // 1 125/1000 could be 1125/1000 with a space as thousands separator.
        let digits = self.tokens[self.at].end - self.tokens[self.at].start;
        if used == 3 && digits == 3 && whole.len() <= 3 {
            self.notes.push(format!("{whole} {top}/{bottom} was read as a mixed number, not as {whole}{top}/{bottom}."));
        }
        let end = self.tokens[self.at + used - 1].end;
        self.at += used;
        let sum = checked(value + Q::new(top.clone(), bottom.clone()))?;
        let text = format!("{} {top}/{bottom}", value.numer());
        if !value.is_zero() {
            self.step(format!("{text} = {}", format::fraction(&sum)));
        }
        Ok(Some(Part { value: sum, text, shape: Shape::Mixed, inner: Shape::Mixed, start, end }))
    }

    // ---- steps ----

    fn step(&mut self, text: String) {
        let longest = text.split(|c: char| !c.is_ascii_digit()).map(str::len).max().unwrap_or(0);
        if longest > MAX_STEP_DIGITS {
            self.long_steps = true;
        } else if self.steps.len() >= MAX_STEPS {
            self.more_steps = true;
        } else {
            self.steps.push(text);
        }
    }

    /// Skip building a step that would be too long anyway.
    fn long(&mut self, a: &Q, b: &Q) -> bool {
        let long = [a, b].iter().any(|q| q.numer().bits().max(q.denom().bits()) > 140);
        self.long_steps |= long;
        long
    }

    fn sum_step(&mut self, a: &Q, b: &Q, minus: bool) {
        if self.long(a, b) {
            return;
        }
        let sign = if minus { '-' } else { '+' };
        let common = a.denom().lcm(b.denom());
        let (x, y) = (a.numer() * (&common / a.denom()), b.numer() * (&common / b.denom()));
        let total = if minus { &x - &y } else { &x + &y };
        let mut text = format!("{} {sign} {}", format::fraction(a), operand(b));
        if a.denom() != b.denom() {
            let y = format!("{y}/{common}");
            let y = if b.is_negative() { format!("({y})") } else { y };
            text += &format!(" = {x}/{common} {sign} {y}");
        }
        self.finish(text, total, common);
    }

    fn times_step(&mut self, a: &Q, b: &Q) {
        if self.long(a, b) {
            return;
        }
        let text = format!("{} × {}", format::fraction(a), operand(b));
        self.finish(text, a.numer() * b.numer(), a.denom() * b.denom());
    }

    fn divide_step(&mut self, a: &Q, b: &Q) {
        if self.long(a, b) {
            return;
        }
        let turned = b.recip();
        let text = format!("{} ÷ {} = {} × {}", format::fraction(a), operand(b), format::fraction(a), operand(&turned));
        self.finish(text, a.numer() * turned.numer(), a.denom() * turned.denom());
    }

    /// Add the result as it comes out and in lowest terms.
    fn finish(&mut self, mut text: String, top: BigInt, bottom: BigInt) {
        let lowest = format::fraction(&Q::new(top.clone(), bottom.clone()));
        let raw = format!("{top}/{bottom}");
        if !bottom.is_one() && raw != lowest {
            text += &format!(" = {raw}");
        }
        self.step(format!("{text} = {lowest}"));
    }

    fn compare_step(&mut self, a: &Q, b: &Q) {
        if a.denom() == b.denom() || self.long(a, b) {
            return;
        }
        let common = a.denom().lcm(b.denom());
        let show = |q: &Q| format!("{} = {}/{common}", format::fraction(q), q.numer() * (&common / q.denom()));
        self.step(format!("{} and {}", show(a), show(b)));
    }
}

fn operand(q: &Q) -> String {
    let text = format::fraction(q);
    if q.is_negative() {
        format!("({text})")
    } else {
        text
    }
}

/// As a base or exponent.
fn shown(q: &Q) -> String {
    if q.is_integer() && !q.is_negative() {
        q.to_string()
    } else {
        format!("({})", format::fraction(q))
    }
}

fn short(q: &Q) -> String {
    let text = format::fraction(q);
    if text.len() > 40 {
        "…".into()
    } else {
        text
    }
}

/// The exact n-th root of a positive fraction, if it is a fraction.
fn root(q: &Q, n: &BigInt) -> Option<Q> {
    if q.is_one() {
        return Some(q.clone());
    }
    // Roots beyond the number of bits are below 2.
    let n = n.to_u32().filter(|n| u64::from(*n) <= q.numer().bits().max(q.denom().bits()))?;
    let exact = |x: &BigInt| {
        let r = x.nth_root(n);
        (r.pow(n) == *x).then_some(r)
    };
    Some(Q::new(exact(q.numer())?, exact(q.denom())?))
}
