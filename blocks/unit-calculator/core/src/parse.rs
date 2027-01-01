//! Tokens to a tree, with the rules for divisions that people read in different ways.
use crate::lex::{Tok, Token};
use crate::num::Num;
use crate::units::{self, Unit};

#[derive(Clone, Debug)]
pub enum Node {
    Num(String, Num),
    Pi,
    Unit(Unit, i64),
    /// Brackets in the input.
    Group(Box<Node>),
    Power(Box<Node>, Box<Node>),
    /// Written next to each other: 5 kg m.
    Product(Vec<Node>),
    /// 5 ft 3 in
    Mixed(Vec<Node>),
    Neg(Box<Node>),
    /// true for minus
    Sum(Vec<(bool, Node)>),
    /// true for a division
    Chain(Vec<(bool, Node)>),
    Func(&'static str, Box<Node>),
    Si,
}

const MAX_DEPTH: usize = 40;

impl Node {
    pub fn any(&self, test: &dyn Fn(&Node) -> bool) -> bool {
        test(self)
            || match self {
                Node::Group(n) | Node::Neg(n) | Node::Func(_, n) => n.any(test),
                Node::Power(a, b) => a.any(test) || b.any(test),
                Node::Product(list) | Node::Mixed(list) => list.iter().any(|n| n.any(test)),
                Node::Sum(list) | Node::Chain(list) => list.iter().any(|(_, n)| n.any(test)),
                _ => false,
            }
    }

    pub fn has_unit(&self) -> bool {
        match self {
            Node::Unit(..) => true,
            // These give plain numbers, or angles that count as numbers.
            Node::Func(name, n) => matches!(*name, "sqrt" | "cbrt" | "abs") && n.has_unit(),
            Node::Group(n) | Node::Neg(n) => n.has_unit(),
            Node::Power(base, _) => base.has_unit(),
            Node::Product(list) | Node::Mixed(list) => list.iter().any(Node::has_unit),
            Node::Sum(list) | Node::Chain(list) => list.iter().any(|(_, n)| n.has_unit()),
            _ => false,
        }
    }

    pub fn has_number(&self) -> bool {
        match self {
            Node::Num(..) | Node::Pi => true,
            // The 2 in m^2 is no amount.
            Node::Power(base, _) => base.has_number(),
            Node::Unit(..) | Node::Si => false,
            Node::Group(n) | Node::Neg(n) | Node::Func(_, n) => n.has_number(),
            Node::Product(list) | Node::Mixed(list) => list.iter().any(Node::has_number),
            Node::Sum(list) | Node::Chain(list) => list.iter().any(|(_, n)| n.has_number()),
        }
    }

    fn level(&self) -> u8 {
        match self {
            Node::Sum(_) => 0,
            Node::Chain(_) | Node::Neg(_) => 1,
            Node::Product(_) | Node::Mixed(_) => 2,
            Node::Power(..) => 3,
            Node::Unit(_, power) if *power != 1 => 3,
            Node::Group(n) => n.level(),
            _ => 4,
        }
    }

    /// The expression with every bracket that is needed to see how it was read.
    pub fn show(&self) -> String {
        self.write(false)
    }

    /// As a unit: N·m, km/h.
    pub fn compact(&self) -> String {
        self.write(true)
    }

    fn at(&self, level: u8, compact: bool) -> String {
        let text = self.write(compact);
        if self.level() < level { format!("({text})") } else { text }
    }

    fn write(&self, compact: bool) -> String {
        match self {
            Node::Num(text, _) => text.clone(),
            Node::Pi => "pi".into(),
            Node::Unit(unit, 1) => unit.symbol(),
            Node::Unit(unit, power) => format!("{}^{power}", unit.symbol()),
            Node::Group(n) => n.write(compact),
            Node::Power(a, b) => format!("{}^{}", a.at(4, compact), b.at(4, compact)),
            Node::Product(list) => {
                let mut out = list[0].at(3, compact);
                for (i, n) in list.iter().enumerate().skip(1) {
                    let number = i == 1 && !list[0].has_unit();
                    out.push(if compact && !number { '·' } else { ' ' });
                    out.push_str(&n.at(3, compact));
                }
                out
            }
            Node::Mixed(list) => {
                let parts: Vec<String> = list.iter().map(|n| n.at(2, compact)).collect();
                parts.join(" + ")
            }
            Node::Neg(n) => match n.as_ref() {
                Node::Mixed(_) => format!("-({})", n.write(compact)),
                _ => format!("-{}", n.at(2, compact)),
            },
            Node::Sum(list) => {
                let mut out = String::new();
                for (i, (minus, n)) in list.iter().enumerate() {
                    if i > 0 {
                        out.push_str(if *minus { " - " } else { " + " });
                    }
                    let text = n.at(1, compact);
                    out.push_str(&if matches!(n, Node::Mixed(_)) { format!("({text})") } else { text });
                }
                out
            }
            Node::Chain(list) => {
                let mut out = String::new();
                for (i, (divide, n)) in list.iter().enumerate() {
                    if i > 0 {
                        out.push_str(match (divide, compact) {
                            (true, false) => " / ",
                            (false, false) => " * ",
                            (true, true) => "/",
                            (false, true) => "·",
                        });
                    }
                    let mixed = matches!(n, Node::Mixed(_));
                    let level = if *divide && i > 0 { 3 } else { 2 };
                    out.push_str(&if mixed { format!("({})", n.write(compact)) } else { n.at(level, compact) });
                }
                out
            }
            Node::Func(name, n) => format!("{name}({})", n.write(compact)),
            Node::Si => "SI units".into(),
        }
    }
}

/// What is nested, for the message at the limit.
#[derive(Clone, Copy)]
enum Nest {
    Bracket,
    Power,
    Sign,
}

struct Parser<'a> {
    tokens: &'a [Token],
    at: usize,
    /// The brackets, powers and signs around the current place.
    depth: [usize; 3],
    notes: Vec<String>,
}

fn inch() -> Unit {
    Unit { def: units::UNITS.iter().position(|d| d.symbols[0] == "in").unwrap_or(0), prefix: None }
}

pub fn parse(tokens: &[Token]) -> Result<(Node, Vec<String>), String> {
    let mut parser = Parser { tokens, at: 0, depth: [0; 3], notes: Vec::new() };
    let node = parser.sum()?;
    match parser.peek() {
        None => Ok((node, parser.notes)),
        Some(Tok::Op(')')) => Err("there is a “)” without “(”".into()),
        Some(Tok::To) => Err("a conversion with “in” or “to” belongs at the end, outside the brackets".into()),
        Some(Tok::Func(name)) => Err(format!("write “*” before {name}(")),
        Some(Tok::Op('(')) => Err("write “*” before the bracket if you want to multiply".into()),
        Some(Tok::Sup(_) | Tok::Op('^')) => Err("write brackets around repeated powers".into()),
        Some(tok) => Err(format!("an operator such as + or * is missing before {}", describe(tok))),
    }
}

fn describe(tok: &Tok) -> String {
    match tok {
        Tok::Num { text, .. } => crate::lex::quote(text),
        Tok::Unit(unit, _) => format!("“{}”", unit.symbol()),
        Tok::In => "“in”".into(),
        Tok::To => "“to”".into(),
        Tok::Op(c) => format!("“{c}”"),
        Tok::Per => "“per”".into(),
        Tok::Pi => "“pi”".into(),
        Tok::Func(name) => format!("“{name}”"),
        Tok::Sup(n) => format!("the exponent {n}"),
        Tok::Si => "“SI”".into(),
    }
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.tokens.get(self.at).map(|t| &t.tok)
    }

    fn ahead(&self, n: usize) -> Option<&Token> {
        self.tokens.get(self.at + n)
    }

    fn op(&mut self, c: char) -> bool {
        let hit = matches!(self.peek(), Some(Tok::Op(o)) if *o == c);
        self.at += usize::from(hit);
        hit
    }

    fn deeper<T>(&mut self, nest: Nest, inner: impl FnOnce(&mut Self) -> Result<T, String>) -> Result<T, String> {
        self.depth[nest as usize] += 1;
        if self.depth.iter().sum::<usize>() > MAX_DEPTH {
            return Err(match self.depth {
                [_, 0, 0] => format!("the brackets are nested more than {MAX_DEPTH} deep: calculate a part first"),
                [0, _, 0] => format!("a chain of “^” has more than {MAX_DEPTH} levels, because 2^3^2 is 2^(3^2): calculate a part first"),
                [0, 0, _] => format!("there are more than {MAX_DEPTH} signs in a row: write one “+” or “-”"),
                _ => format!("brackets, “^” and signs are nested more than {MAX_DEPTH} deep: calculate a part first"),
            });
        }
        let result = inner(self);
        self.depth[nest as usize] -= 1;
        result
    }

    fn sum(&mut self) -> Result<Node, String> {
        let mut list = vec![(false, self.chain()?)];
        while let Some(Tok::Op(c @ ('+' | '-'))) = self.peek() {
            let minus = *c == '-';
            self.at += 1;
            list.push((minus, self.chain()?));
        }
        Ok(if list.len() == 1 { list.remove(0).1 } else { Node::Sum(list) })
    }

    /// * and /, from left to right. A number and the units after it belong together, so that
    /// 10 m / 2 s is 10 m / (2 s).
    fn chain(&mut self) -> Result<Node, String> {
        let mut list = vec![(false, self.signed()?)];
        // Whether the last factor was a division by units without a number.
        let mut after_units = false;
        while let Some(tok) = self.peek() {
            let divide = match tok {
                Tok::Op('*') => false,
                Tok::Op('/') | Tok::Per => true,
                _ => break,
            };
            let word = matches!(tok, Tok::Per);
            let before = self.ahead(0).is_some_and(|t| t.spaced);
            let spaced = before || self.ahead(1).is_some_and(|t| t.spaced);
            self.at += 1;
            let start = self.at;
            let node = self.signed()?;
            let amount = matches!(&node, Node::Product(_)) && node.has_number() && node.has_unit();
            // 1/2 pi has the same two readings as 1/2 m.
            let turns = matches!(&node, Node::Product(_)) && !node.has_unit();
            if divide && (amount || turns || matches!(node, Node::Mixed(_))) && !list.iter().any(|(_, n)| n.has_unit()) {
                let node = self.fraction(&mut list, node, start, spaced || word)?;
                list = vec![(false, node)];
                after_units = false;
                continue;
            }
            if divide && amount {
                let node = self.compound(&list, node, spaced, word)?;
                list.push((true, node));
                after_units = false;
                continue;
            }
            if divide && turns {
                self.note(format!("it was read as a division by ({})", node.show()));
            }
            let bare = node.has_unit() && !node.has_number() && !matches!(node, Node::Group(_));
            if divide && bare && matches!(node, Node::Product(_)) {
                self.note(format!("everything directly after “/” belongs to it: it was read as / ({})", node.show()));
            }
            if !divide && bare && after_units {
                let (last, now) = (list.last().map(|(_, n)| n.show()).unwrap_or_default(), node.show());
                self.note(format!("“/{last}*{now}” was read from left to right, so {now} is above the line; if it belongs below, write /({last}*{now})"));
            }
            after_units = divide && bare;
            list.push((divide, node));
        }
        Ok(if list.len() == 1 { list.remove(0).1 } else { Node::Chain(list) })
    }

    fn note(&mut self, note: String) {
        // One example is enough for a long sum of fractions.
        let again = note.contains("below the line") && self.notes.iter().any(|n| n.contains("below the line"));
        if !again && !self.notes.contains(&note) {
            self.notes.push(note);
        }
    }

    /// 1/2 m: a number divided by a number, and then a unit.
    fn fraction(&mut self, list: &mut Vec<(bool, Node)>, node: Node, start: usize, spaced: bool) -> Result<Node, String> {
        let above = if list.len() == 1 { list.remove(0).1 } else { Node::Chain(std::mem::take(list)) };
        let whole = node.show();
        let unit_spaced = self.tokens.get(start + 1).is_some_and(|t| t.spaced);
        let parts = match node {
            Node::Product(parts) if !spaced && unit_spaced => parts,
            Node::Product(parts) => {
                let rest: Vec<String> = parts.iter().skip(1).map(|n| n.at(3, false)).collect();
                let below = parts[0].at(3, false);
                return Err(format!("“{0} / {whole}” is unclear: write ({0}/{below}) {1} or {2}/({whole})", above.show(), rest.join(" "), above.at(3, false)));
            }
            _ => return Err(format!("write brackets: “{} / ({whole})”", above.show())),
        };
        let mut parts = parts.into_iter();
        let below = parts.next().unwrap_or(Node::Pi);
        let ratio = Node::Chain(vec![(false, above), (true, below)]);
        let text = ratio.show().replace(" / ", "/");
        let units: Vec<Node> = parts.collect();
        let tail: Vec<String> = units.iter().map(|n| n.at(3, false)).collect();
        let what = if units.iter().any(Node::has_unit) { "the unit" } else { "pi" };
        self.note(format!("“{text} {0}” was read as ({text}) {0}; if {what} belongs below the line, write brackets: {1}", tail.join(" "), text.replacen('/', "/(", 1) + " " + &tail.join(" ") + ")"));
        Ok(Node::Product(std::iter::once(ratio).chain(units).collect()))
    }

    /// 100 km / 50 km/h: the divisor is a speed. The spaces show it; without them it is unclear.
    fn compound(&mut self, list: &[(bool, Node)], first: Node, spaced: bool, word: bool) -> Result<Node, String> {
        let mut parts = vec![(false, first)];
        while let Some(token) = self.ahead(0) {
            let (divide, per) = match token.tok {
                Tok::Op('*') => (false, false),
                Tok::Op('/') => (true, false),
                Tok::Per => (true, true),
                _ => break,
            };
            let next = self.ahead(1);
            if !next.is_some_and(|t| t.tok.is_unit()) {
                break;
            }
            let tight = !token.spaced && !next.is_some_and(|t| t.spaced);
            self.at += 1;
            let node = self.factor()?;
            if !((spaced && tight) || (per && !word)) {
                let sign = if divide { "/" } else { "*" };
                let above = Node::Chain(list.to_vec()).show();
                let (below, unit) = (Node::Chain(parts).show(), node.at(3, false));
                return Err(format!("“{above} / {below}{sign}{unit}” is unclear: write {above} / ({below}{sign}{unit}) or ({above} / ({below})) {sign} {unit}"));
            }
            parts.push((divide, node));
        }
        if parts.len() == 1 {
            return Ok(parts.remove(0).1);
        }
        let node = Node::Chain(parts);
        self.note(format!("it was read as a division by ({})", node.show()));
        Ok(node)
    }

    fn signed(&mut self) -> Result<Node, String> {
        self.repeated_signs();
        self.unary()
    }

    /// 5 - -3 is clear, but ++, -- and +- can be typing errors, or stand for ±.
    fn repeated_signs(&mut self) {
        let sign = |t: &Token| match t.tok {
            Tok::Op(c @ ('+' | '-')) => Some(c),
            _ => None,
        };
        let before = self.at.checked_sub(1).filter(|i| sign(&self.tokens[*i]).is_some());
        let run: Vec<&Token> = self.tokens[before.unwrap_or(self.at)..].iter().take_while(|t| sign(t).is_some()).collect();
        if run.iter().skip(1).any(|t| !t.spaced || sign(t) == Some('+')) {
            let minus = run.iter().filter(|t| sign(t) == Some('-')).count() % 2 == 1;
            let text: String = run.iter().take(10).filter_map(|t| sign(t)).collect();
            let more = if run.len() > 10 { "…" } else { "" };
            self.note(format!("“{text}{more}” was read as “{}”", if minus { '-' } else { '+' }));
        }
    }

    fn unary(&mut self) -> Result<Node, String> {
        if self.op('-') {
            return self.deeper(Nest::Sign, |p| Ok(Node::Neg(Box::new(p.unary()?))));
        }
        if self.op('+') {
            return self.deeper(Nest::Sign, Self::unary);
        }
        self.quantity()
    }

    /// 5 ft 3 in, or a single product.
    fn quantity(&mut self) -> Result<Node, String> {
        let first = self.product()?;
        if !matches!(self.peek(), Some(Tok::Num { .. })) {
            return Ok(first);
        }
        let plain = |n: &Node| matches!(n, Node::Product(list) if matches!(list[0], Node::Num(..)) && list.len() == 2 && n.has_unit());
        let mut list = vec![first];
        while let Some(Tok::Num { text, .. }) = self.peek() {
            let text = text.clone();
            let last = &list[list.len() - 1];
            if !last.has_unit() {
                return Err(format!("“{} {text}” is two numbers: write large numbers without spaces, and “*” to multiply", last.show()));
            }
            if !plain(last) {
                return Err(format!("an operator such as + or * is missing before {}", crate::lex::quote(&text)));
            }
            let next = self.product()?;
            if !next.has_unit() {
                return Err(format!("{} has no unit, or an operator is missing before it", crate::lex::quote(&next.show())));
            }
            if !plain(&next) {
                return Err(format!("an operator such as + or * is missing before {}", crate::lex::quote(&next.show())));
            }
            list.push(next);
        }
        Ok(Node::Mixed(list))
    }

    /// n/d with whole numbers and a unit after it, at the current place.
    fn small_fraction(&self) -> Option<(Node, String)> {
        let whole = |n: usize| match self.ahead(n) {
            Some(Token { tok: Tok::Num { text, value, whole: true }, .. }) => Some((text.clone(), value.clone())),
            _ => None,
        };
        let ((a, x), (b, y)) = (whole(0)?, whole(2)?);
        let slash = matches!(self.ahead(1)?.tok, Tok::Op('/')) && !self.ahead(1)?.spaced && !self.ahead(2)?.spaced;
        let proper = x.sub(&y).ok()?.is_negative() && !x.is_zero();
        (slash && proper).then_some(())?;
        let node = Node::Chain(vec![(false, Node::Num(a.clone(), x)), (true, Node::Num(b.clone(), y))]);
        Some((node, format!("{a}/{b}")))
    }

    fn product(&mut self) -> Result<Node, String> {
        let mut first = None;
        if let Some(Tok::Num { text, value, whole }) = self.peek().cloned() {
            let previous_unit = self.at > 0 && self.tokens[self.at - 1].tok.is_unit();
            if previous_unit {
                // The 1/2 in 5 ft 1/2 in
                if let Some((node, _)) = self.small_fraction() {
                    self.at += 3;
                    first = Some(Node::Num(node.show().replace(' ', ""), value_of(&node)?));
                }
            }
            if first.is_none() {
                self.at += 1;
                if let Some((node, fraction)) = self.small_fraction().filter(|_| whole) {
                    self.at += 3;
                    let sum = value.add(&value_of(&node)?)?;
                    self.note(format!("“{text} {fraction}” was read as {text} + {fraction}"));
                    first = Some(Node::Num(format!("({text} + {fraction})"), sum));
                } else {
                    first = Some(Node::Num(text, value));
                }
            }
        }
        let mut list = match first {
            Some(node) => vec![self.powers(node)?],
            None => vec![self.factor()?],
        };
        let bracket = matches!(list[0], Node::Group(_));
        while matches!(self.peek(), Some(Tok::Unit(..) | Tok::In | Tok::Pi)) {
            list.push(self.factor()?);
        }
        if bracket && list.len() > 1 && list[0].has_unit() {
            return Err("write “*” or “/” after the bracket".into());
        }
        if matches!(self.peek(), Some(Tok::Op('('))) {
            return Err("write “*” before the bracket if you want to multiply".into());
        }
        Ok(if list.len() == 1 { list.remove(0) } else { Node::Product(list) })
    }

    fn factor(&mut self) -> Result<Node, String> {
        let Some(token) = self.ahead(0).cloned() else {
            return Err(if self.at == 0 { "there is nothing to calculate".into() } else { "the expression ends too early: a number or unit is missing".into() });
        };
        self.at += 1;
        let node = match token.tok {
            Tok::Num { text, value, .. } => Node::Num(text, value),
            Tok::Unit(unit, power) => Node::Unit(unit, power),
            Tok::In => Node::Unit(inch(), 1),
            Tok::Pi => Node::Pi,
            Tok::Si => Node::Si,
            Tok::Op('(') => self.bracket()?,
            Tok::Func(name) => {
                if !self.op('(') {
                    return Err(format!("write {name} with brackets, as in {name}(2)"));
                }
                Node::Func(name, Box::new(self.bracket()?))
            }
            Tok::Op(')') => return Err("there is a “)” where a number or unit is missing".into()),
            tok => return Err(format!("a number or unit is missing before {}", describe(&tok))),
        };
        self.powers(node)
    }

    fn bracket(&mut self) -> Result<Node, String> {
        let node = self.deeper(Nest::Bracket, Self::sum)?;
        if self.op(')') {
            return Ok(Node::Group(Box::new(node)));
        }
        Err(match self.peek() {
            None => "a “)” is missing".into(),
            Some(Tok::To) => "a conversion with “in” or “to” belongs at the end, outside the brackets".into(),
            Some(tok) => format!("an operator or a “)” is missing before {}", describe(tok)),
        })
    }

    fn powers(&mut self, node: Node) -> Result<Node, String> {
        let base = |n: Node| match n {
            Node::Unit(unit, p) if p != 1 => Node::Group(Box::new(Node::Unit(unit, p))),
            n => n,
        };
        if let Some(Tok::Sup(n)) = self.peek() {
            let n = *n;
            self.at += 1;
            return Ok(match node {
                Node::Unit(unit, 1) => Node::Unit(unit, n),
                node => Node::Power(Box::new(base(node)), Box::new(whole(n))),
            });
        }
        if !self.op('^') {
            return Ok(node);
        }
        let exponent = self.deeper(Nest::Power, |p| {
            let negative = p.op('-');
            if !negative {
                p.op('+');
            }
            let node = match p.peek() {
                Some(Tok::Num { .. } | Tok::Op('(') | Tok::Pi) => p.factor()?,
                _ => return Err("a number is missing after “^”".into()),
            };
            Ok(if negative { Node::Group(Box::new(Node::Neg(Box::new(node)))) } else { node })
        })?;
        let one = matches!(&exponent, Node::Num(text, _) if text == "1");
        if one && matches!(self.peek(), Some(Tok::Op('/'))) && matches!(self.ahead(1).map(|t| &t.tok), Some(Tok::Num { .. })) {
            return Err("write a root with brackets: x^(1/2). Without them, x^1/2 is half of x".into());
        }
        Ok(Node::Power(Box::new(base(node)), Box::new(exponent)))
    }
}

fn whole(n: i64) -> Node {
    let node = Node::Num(n.unsigned_abs().to_string(), Num::int(n.saturating_abs()));
    if n < 0 { Node::Group(Box::new(Node::Neg(Box::new(node)))) } else { node }
}

/// The value of a fraction of two numbers.
fn value_of(node: &Node) -> Result<Num, String> {
    match node {
        Node::Chain(list) => match list.as_slice() {
            [(_, Node::Num(_, a)), (_, Node::Num(_, b))] => a.div(b),
            _ => Err("a fraction is expected".into()),
        },
        _ => Err("a fraction is expected".into()),
    }
}
