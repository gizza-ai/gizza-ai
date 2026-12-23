//! Tokens to columns of the table. NOT binds tightest, then AND, then OR and
//! XOR, then implication, then equivalence. Where books disagree, brackets are
//! required.
use crate::lex::{clip, is_single, Kind, Lexed, Op, Token};
use crate::{Column, MAX_BRACKETS};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Style {
    Words,
    Symbols,
    Latex,
}

#[derive(Debug, Clone)]
pub struct Parsed {
    pub result: Column,
    /// The other subexpressions, innermost first, each once.
    pub steps: Vec<Column>,
    pub notes: Vec<String>,
}

#[derive(Clone)]
struct Node {
    label: String,
    bits: Vec<bool>,
    /// Has an operator other than NOT outside of brackets.
    joined: bool,
}

impl Node {
    fn bracketed(&self) -> String {
        if self.joined { format!("({})", self.label) } else { self.label.clone() }
    }
}

struct Parser<'a> {
    lexed: &'a Lexed,
    style: Style,
    at: usize,
    depth: usize,
    rows: usize,
    steps: Vec<Column>,
    notes: Vec<String>,
}

pub fn parse(lexed: &Lexed, style: Style) -> Result<Parsed, String> {
    let rows = 1 << lexed.variables.len();
    let mut p = Parser { lexed, style, at: 0, depth: 0, rows, steps: Vec::new(), notes: Vec::new() };
    let node = p.equivalence()?;
    if let Some(token) = p.peek() {
        return Err(format!("\"{}\" has no opening bracket before it.", token.text));
    }
    p.steps.retain(|s| s.label != node.label);
    Ok(Parsed { result: Column { label: node.label, bits: node.bits }, steps: p.steps, notes: p.notes })
}

fn apply(op: Op, a: bool, b: bool) -> bool {
    match op {
        Op::And => a && b,
        Op::Nand => !(a && b),
        Op::Or => a || b,
        Op::Nor => !(a || b),
        Op::Xor => a != b,
        Op::Xnor | Op::Iff => a == b,
        Op::Implies => !a || b,
    }
}

fn latex_name(name: &str) -> String {
    let stem = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let digits = &name[stem.len()..];
    if stem.len() == 1 && stem != "_" {
        return if digits.is_empty() { name.to_string() } else { format!("{stem}_{{{digits}}}") };
    }
    let font = if name.is_ascii() { "mathit" } else { "mathrm" };
    format!("\\{font}{{{}}}", name.replace('_', "\\_"))
}

pub fn name_label(name: &str, latex: bool) -> String {
    if latex { latex_name(name) } else { name.to_string() }
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a Token> {
        self.lexed.tokens.get(self.at)
    }

    fn take_op(&mut self, wanted: impl Fn(Op) -> bool) -> Option<Op> {
        match self.peek()?.kind {
            Kind::Op(op) if wanted(op) => {
                self.at += 1;
                Some(op)
            }
            _ => None,
        }
    }

    fn sign(&self, op: Op) -> &'static str {
        let (word, symbol, latex) = match op {
            Op::And => ("AND", "∧", "\\land"),
            Op::Nand => ("NAND", "↑", "\\uparrow"),
            Op::Or => ("OR", "∨", "\\lor"),
            Op::Nor => ("NOR", "↓", "\\downarrow"),
            Op::Xor => ("XOR", "⊕", "\\oplus"),
            Op::Xnor => ("XNOR", "⊙", "\\odot"),
            Op::Implies => ("IMPLIES", "→", "\\to"),
            Op::Iff => ("IFF", "↔", "\\leftrightarrow"),
        };
        match self.style {
            Style::Words => word,
            Style::Symbols => symbol,
            Style::Latex => latex,
        }
    }

    fn step(&mut self, label: String, bits: Vec<bool>, joined: bool) -> Node {
        if !self.steps.iter().any(|s| s.label == label) {
            self.steps.push(Column { label: label.clone(), bits: bits.clone() });
        }
        Node { label, bits, joined }
    }

    /// `first op node op node ...`, worked out from the left.
    fn join(&mut self, first: Node, rest: Vec<(Op, Node)>) -> Node {
        if rest.is_empty() {
            return first;
        }
        let mut label = first.bracketed();
        let mut bits = first.bits;
        for (op, node) in rest {
            label += &format!(" {} {}", self.sign(op), node.bracketed());
            bits = bits.iter().zip(&node.bits).map(|(&a, &b)| apply(op, a, b)).collect();
        }
        self.step(label, bits, true)
    }

    fn note(&mut self, text: &str) {
        if !self.notes.iter().any(|n| n == text) {
            self.notes.push(text.to_string());
        }
    }

    fn equivalence(&mut self) -> Result<Node, String> {
        let first = self.implication()?;
        let mut rest = Vec::new();
        while let Some(op) = self.take_op(|op| op == Op::Iff) {
            rest.push((op, self.implication()?));
        }
        if rest.len() > 1 {
            self.note("A chain of <-> is worked out pair by pair. It does not mean that all parts are equal.");
        }
        Ok(self.join(first, rest))
    }

    fn implication(&mut self) -> Result<Node, String> {
        let mut parts = vec![self.sum()?];
        while self.take_op(|op| op == Op::Implies).is_some() {
            parts.push(self.sum()?);
        }
        if parts.len() > 2 {
            self.note("A chain of -> is read from the right: A -> B -> C is A -> (B -> C).");
        }
        let mut node = parts.pop().expect("one part was read");
        while let Some(left) = parts.pop() {
            node = self.join(left, vec![(Op::Implies, node)]);
        }
        Ok(node)
    }

    /// Everything between implications: AND first, then OR or XOR.
    fn sum(&mut self) -> Result<Node, String> {
        let first = self.unary()?;
        let mut rest: Vec<(Op, Node)> = Vec::new();
        loop {
            let op = match self.take_op(|op| !matches!(op, Op::Implies | Op::Iff)) {
                Some(op) => op,
                None if self.implicit_and()? => Op::And,
                None => break,
            };
            rest.push((op, self.unary()?));
        }
        let is_negated = |op: Op| matches!(op, Op::Nand | Op::Nor);
        if rest.len() > 1 {
            if let Some(i) = rest.iter().position(|(op, _)| is_negated(*op)) {
                let i = i.min(rest.len() - 2);
                let left = if i == 0 { &first } else { &rest[i - 1].1 };
                return Err(self.needs_brackets(left, &rest[i], &rest[i + 1]));
            }
        }
        // Group the ANDs.
        let mut groups: Vec<(Op, Node, Vec<(Op, Node)>)> = vec![(Op::And, first, Vec::new())];
        for (op, node) in rest {
            match groups.last_mut() {
                Some(last) if op == Op::And => last.2.push((op, node)),
                _ => groups.push((op, node, Vec::new())),
            }
        }
        let mut terms: Vec<(Op, Node)> = Vec::new();
        for (op, first, ands) in groups {
            terms.push((op, self.join(first, ands)));
        }
        let first = terms.remove(0).1;
        let is_xor = |op: Op| matches!(op, Op::Xor | Op::Xnor);
        if let Some(i) = terms.windows(2).position(|w| is_xor(w[0].0) != is_xor(w[1].0)) {
            let left = if i == 0 { &first } else { &terms[i - 1].1 };
            return Err(self.needs_brackets(left, &terms[i], &terms[i + 1]));
        }
        if terms.len() > 1 && terms.iter().all(|t| t.0 == Op::Xor) {
            self.note("XOR of three or more is true when an odd number of them are true.");
        }
        if terms.len() > 1 && terms.iter().any(|t| t.0 == Op::Xnor) {
            self.note("A chain of XNOR is worked out pair by pair. It does not mean that all parts are equal.");
        }
        Ok(self.join(first, terms))
    }

    fn needs_brackets(&self, a: &Node, b: &(Op, Node), c: &(Op, Node)) -> String {
        let (x, y, z) = (a.bracketed(), b.1.bracketed(), c.1.bracketed());
        let (p, q) = (self.sign(b.0), self.sign(c.0));
        let why = if b.0 == c.0 {
            format!("{x} {p} {y} {q} {z} depends on which part comes first")
        } else {
            format!("There is no agreed order for {p} next to {q}")
        };
        format!("{why}, so it needs brackets: ({x} {p} {y}) {q} {z}, or {x} {p} ({y} {q} {z}).")
    }

    /// Is the next token an operand directly after the last one, as in A'B or
    /// 2 brackets in a row? An error if that looks like a forgotten operator.
    fn implicit_and(&self) -> Result<bool, String> {
        let Some(next) = self.peek() else { return Ok(false) };
        if !matches!(next.kind, Kind::Name(_) | Kind::Const(_) | Kind::Open(_) | Kind::Not) {
            return Ok(false);
        }
        let before = &self.lexed.tokens[..self.at];
        // The operand that just ended, without its primes.
        let last = before.iter().rev().find(|t| t.kind != Kind::Prime).unwrap_or(next);
        let is_bracket = |t: &Token| matches!(t.kind, Kind::Open(_) | Kind::Close(_));
        let is_name = |t: &Token| matches!(t.kind, Kind::Name(_));
        let is_plain = |t: &Token| is_bracket(t) || matches!(&t.kind, Kind::Name(n) if is_single(n) && n != "v" && n != "V");
        let ok = if self.lexed.declared {
            (is_bracket(last) || is_name(last)) && (is_bracket(next) || is_name(next))
        } else {
            is_plain(last) && is_plain(next) && (!next.space_before || (is_bracket(last) && is_bracket(next)))
        };
        if ok {
            return Ok(true);
        }
        if [last, next].iter().any(|t| matches!(t.text.as_str(), "v" | "V")) && !self.lexed.declared {
            return Err("There is an operator missing next to the letter v. For OR write OR, | or +.".into());
        }
        let shown: String = before.last().map(|t| clip(&t.text)).unwrap_or_default();
        Err(format!(
            "There is no operator between \"{shown}\" and \"{}\". Write one, for example * or AND.",
            clip(&next.text)
        ))
    }

    fn unary(&mut self) -> Result<Node, String> {
        let mut nots = 0;
        while matches!(self.peek(), Some(t) if t.kind == Kind::Not) {
            self.at += 1;
            nots += 1;
        }
        let mut node = self.primary()?;
        while matches!(self.peek(), Some(t) if t.kind == Kind::Prime) {
            self.at += 1;
            nots += 1;
        }
        for _ in 0..nots {
            let sign = match self.style {
                Style::Words => "NOT ",
                Style::Symbols => "¬",
                Style::Latex => "\\lnot ",
            };
            let label = format!("{sign}{}", node.bracketed());
            let bits = node.bits.iter().map(|b| !b).collect();
            node = self.step(label, bits, false);
        }
        Ok(node)
    }

    fn primary(&mut self) -> Result<Node, String> {
        let previous = self.at.checked_sub(1).and_then(|i| self.lexed.tokens.get(i));
        let Some(token) = self.peek() else {
            return Err(match previous {
                Some(t) => format!("The expression ends after \"{}\". Something is missing there.", t.text),
                None => "Enter an expression, for example (A AND B) OR NOT C.".into(),
            });
        };
        self.at += 1;
        match &token.kind {
            Kind::Const(value) => {
                let label = if *value { "1" } else { "0" };
                Ok(Node { label: label.into(), bits: vec![*value; self.rows], joined: false })
            }
            Kind::Name(name) => {
                let variables = &self.lexed.variables;
                let i = variables.iter().position(|v| v == name).ok_or("unknown variable")?;
                let shift = variables.len() - 1 - i;
                Ok(Node {
                    label: name_label(name, self.style == Style::Latex),
                    bits: (0..self.rows).map(|row| row >> shift & 1 == 1).collect(),
                    joined: false,
                })
            }
            Kind::Open(open) => {
                self.depth += 1;
                if self.depth > MAX_BRACKETS {
                    return Err(format!("Brackets are nested more than {MAX_BRACKETS} deep."));
                }
                let node = self.equivalence()?;
                self.depth -= 1;
                let wanted = match open {
                    '(' => ')',
                    '[' => ']',
                    _ => '}',
                };
                match self.peek().map(|t| &t.kind) {
                    Some(Kind::Close(c)) if *c == wanted => {
                        self.at += 1;
                        Ok(node)
                    }
                    Some(Kind::Close(c)) => Err(format!("\"{open}\" is closed with \"{c}\". Use \"{wanted}\".")),
                    _ => Err(format!("An opening bracket \"{open}\" is not closed.")),
                }
            }
            Kind::Prime => Err(format!("\"{}\" means NOT and belongs after a name or bracket, as in A'. Write names without quotes.", token.text)),
            Kind::Close(_) => Err(match previous {
                Some(t) if matches!(t.kind, Kind::Open(_)) => "There is nothing between the brackets.".into(),
                Some(t) => format!("Something is missing between \"{}\" and \"{}\".", t.text, token.text),
                None => format!("\"{}\" has no opening bracket before it.", token.text),
            }),
            Kind::Op(_) | Kind::Not => Err(match previous {
                Some(t) => format!("Something is missing between \"{}\" and \"{}\".", t.text, token.text),
                None => format!("Something is missing before \"{}\". Write it between two values, as in A {} B.", token.text, token.text),
            }),
        }
    }
}
