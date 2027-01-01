//! What an expression asks for.
use crate::lex::{tokens, Token};
use crate::units::{by_reference, lookup, Dim, Kind, Unit};
use crate::{Combine, MAX_COUNT, MAX_DB, MAX_TERMS};

#[derive(Clone, Debug)]
pub struct Term {
    pub minus: bool,
    /// Equal sources or stages.
    pub count: f64,
    pub value: f64,
    pub unit: Unit,
}

#[derive(Clone, Debug)]
pub enum Body {
    Sum(Vec<Term>),
    Ratio(f64),
    /// 10 W / 2 W
    Quotient(Term, Term),
}

#[derive(Clone, Debug)]
pub enum Target {
    Unit(Unit),
    /// "to ratio", "in voltage": the kind is in `Query::kind`.
    Ratio,
}

#[derive(Debug)]
pub struct Query {
    pub body: Body,
    pub kind: Option<Kind>,
    pub combine: Option<Combine>,
    /// "10 equal sources"
    pub sources: bool,
    pub target: Option<Target>,
    pub impedance: Option<f64>,
    /// Metres, from and to.
    pub distance: Option<(f64, f64)>,
    pub notes: Vec<String>,
}

const TRY: &str = "Examples: 30 dBm in W; 2 V in dBu; ratio 2 power; 80 dB + 85 dB; 0 dBm in V at 50 ohm.";

pub fn ohms(value: f64) -> Result<f64, String> {
    if (1e-3..=1e9).contains(&value) {
        Ok(value)
    } else {
        Err("The impedance must be from 0.001 to 1,000,000,000 ohm, such as 50 ohm.".into())
    }
}

#[derive(Default)]
struct Words {
    kind: Option<Kind>,
    ratio: bool,
    gain: bool,
    levels: bool,
    sources: bool,
    target: bool,
}

/// Takes out the words that only describe, such as "voltage" in "voltage ratio 2".
fn describe(tokens: Vec<Token>) -> Result<(Vec<Token>, Words), String> {
    let (mut out, mut w) = (Vec::new(), Words::default());
    let mut in_target = false;
    for t in tokens {
        let Token::Word(word) = &t else {
            in_target |= t == Token::Sign('=');
            out.push(t);
            continue;
        };
        let lower = word.to_lowercase();
        match lower.as_str() {
            "power" | "powers" | "intensity" | "energy" | "voltage" | "voltages" | "current" | "amplitude" | "field" | "pressure" => {
                let kind = if matches!(lower.as_str(), "power" | "powers" | "intensity" | "energy") { Kind::Power } else { Kind::Field };
                if w.kind.is_some_and(|k| k != kind) {
                    return Err(format!("The input names both a power and a field quantity (\"{word}\"). Keep one of them: power uses 10 × log10, voltage, current and sound pressure use 20 × log10."));
                }
                w.kind = Some(kind);
                w.target |= in_target;
            }
            "ratio" | "factor" => {
                w.ratio = true;
                w.target |= in_target;
            }
            "gain" | "gains" | "chain" | "stage" | "stages" | "amplifier" => w.gain = true,
            "level" | "levels" | "sound" | "noise" => w.levels = true,
            "source" | "sources" | "machines" => {
                w.levels = true;
                w.sources = true;
                out.push(Token::Sign('*'));
            }
            "loss" | "losses" | "attenuation" | "drop" => return Err("Write a loss as a negative gain, such as -3 dB, or after a minus sign: 20 dB - 3 dB.".into()),
            "half" | "double" | "twice" | "doubling" => return Err(format!("\"{word}\" is unclear here. Write the ratio, such as \"ratio 2 power\" or \"ratio 0.5 voltage\".")),
            "of" | "a" | "the" | "an" | "equal" | "identical" | "convert" | "what" | "is" | "calculate" | "combined" | "total" | "rms" => {
                // 2 A is amperes, and RMS is what is used anyway.
                if word == "A" {
                    out.push(t);
                }
            }
            "x" | "times" | "×" => out.push(Token::Sign('*')),
            "and" | "plus" => out.push(Token::Sign('+')),
            "minus" => out.push(Token::Sign('-')),
            "over" => out.push(Token::Sign('/')),
            "in" | "to" | "as" => {
                in_target = true;
                out.push(Token::Sign('='));
            }
            "at" | "into" | "across" => out.push(Token::Sign('@')),
            _ => out.push(t),
        }
    }
    Ok((out, w))
}

struct Parser {
    t: Vec<Token>,
    i: usize,
}

/// A value whose unit may be missing.
#[derive(Clone)]
struct Raw {
    minus: bool,
    count: f64,
    value: f64,
    unit: Option<Unit>,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.t.get(self.i)
    }
    fn take_sign(&mut self, s: char) -> bool {
        let yes = self.peek() == Some(&Token::Sign(s));
        self.i += usize::from(yes);
        yes
    }
    fn signed(&mut self) -> Result<f64, String> {
        let negative = self.take_sign('-');
        if !negative {
            self.take_sign('+');
        }
        match self.peek() {
            Some(Token::Number(n)) => {
                let n = *n;
                self.i += 1;
                Ok(if negative { -n } else { n })
            }
            Some(Token::Word(w)) => {
                // A unit such as dBA has its own explanation.
                lookup(w)?;
                Err(format!("There is no number in front of \"{w}\". {TRY}"))
            }
            _ => Err(format!("A number is missing. {TRY}")),
        }
    }
    fn unit(&mut self) -> Result<Option<Unit>, String> {
        let Some(Token::Word(w)) = self.peek() else { return Ok(None) };
        let w = w.clone();
        self.i += 1;
        let next = match self.peek() {
            Some(Token::Word(n)) => n.to_lowercase(),
            _ => String::new(),
        };
        if w.eq_ignore_ascii_case("db") {
            if next == "re" || next == "ref" {
                self.i += 1;
                let size = self.signed()?;
                return match self.unit()? {
                    Some(Unit::Linear(l)) => by_reference(l.dim, size * l.factor).map(Some),
                    _ => Err("Write the reference with its unit, such as 94 dB re 20 uPa.".into()),
                };
            }
            if matches!(next.as_str(), "spl" | "a" | "b" | "c" | "fs" | "hl") {
                self.i += 1;
                return lookup(&format!("{w} {next}")).map(Some);
            }
        }
        lookup(&w).map(Some)
    }
    fn term(&mut self, minus: bool) -> Result<Raw, String> {
        let value = self.signed()?;
        let unit = self.unit()?;
        if !self.take_sign('*') {
            return Ok(Raw { minus, count: 1.0, value, unit });
        }
        if unit.is_none() {
            self.take_sign('@'); // 10 sources at 80 dB
        }
        let (count, value, unit) = if unit.is_some() {
            (self.signed()?, value, unit)
        } else {
            let v = self.signed()?;
            (value, v, self.unit()?)
        };
        if !matches!(unit, Some(Unit::Db | Unit::Level(_))) {
            return Err(format!("Only levels can be multiplied by a number of sources or stages, such as 10 x 80 dB. {TRY}"));
        }
        if count.fract() != 0.0 || !(1.0..=MAX_COUNT).contains(&count) {
            return Err("The number of equal sources or stages must be a whole number from 1 to 1,000,000,000, such as 10 x 80 dB. To multiply a power by 2, add its decibels: 30 dBm + 3.0103 dB.".into());
        }
        Ok(Raw { minus, count, value, unit })
    }
    /// A number with ohm is next.
    fn ohm_next(&self) -> bool {
        match (self.peek(), self.t.get(self.i + 1)) {
            (Some(Token::Number(_)), Some(Token::Word(w))) => matches!(lookup(w), Ok(Unit::Ohm(_))),
            _ => false,
        }
    }
}

fn check(r: Raw) -> Result<Term, String> {
    let unit = r.unit.ok_or_else(|| format!("A unit is missing after a number. {TRY}"))?;
    match &unit {
        Unit::Db | Unit::Level(_) if r.value.abs() > MAX_DB => Err("Decibel values must be from -3000 to 3000.".into()),
        Unit::Linear(l) if r.value <= 0.0 => Err(format!(
            "{} {} has no decibel value: the logarithm exists only for values above 0. Enter a positive {}.",
            crate::report::linear(r.value),
            l.name,
            if l.dim == Dim::Power { "power" } else { "RMS value" }
        )),
        Unit::Linear(l) => crate::eval::in_range(r.value * l.factor, l.dim.base().name.as_str()).map(|_| Term { minus: r.minus, count: r.count, value: r.value, unit }),
        Unit::Ohm(_) => Err("An impedance alone cannot be converted. Write for example 0 dBm in V at 50 ohm.".into()),
        Unit::Metre(_) => Err("A distance alone cannot be converted. Write for example 100 dB SPL at 1 m to 8 m.".into()),
        _ => Ok(Term { minus: r.minus, count: r.count, value: r.value, unit }),
    }
}

/// "80 + 85 dB": both are dB.
fn share_unit(raw: &mut [Raw], notes: &mut Vec<String>) -> Result<(), String> {
    let Some((last, rest)) = raw.split_last_mut() else { return Ok(()) };
    if rest.is_empty() || raw_complete(rest) && last.unit.is_some() {
        return Ok(());
    }
    let all_plus = !last.minus && rest.iter().all(|r| !r.minus);
    match &last.unit {
        Some(u @ (Unit::Db | Unit::Level(_))) if all_plus && rest.iter().all(|r| r.unit.is_none()) => {
            notes.push(format!("The unit {} at the end was used for every number.", u.name()));
            for r in rest {
                r.unit = Some(u.clone());
            }
            Ok(())
        }
        _ => Err("Write the unit after every number, such as 80 dB + 85 dB or 90 dB - 85 dB. A range such as 80-85 dB is not supported.".into()),
    }
}

fn raw_complete(rest: &[Raw]) -> bool {
    rest.iter().all(|r| r.unit.is_some())
}

fn positive_ratio(r: f64) -> Result<f64, String> {
    if r <= 0.0 {
        return Err(format!("A ratio of {} has no decibel value: the logarithm exists only for ratios above 0. A ratio below 1, such as 0.5, gives negative decibels.", crate::report::linear(r)));
    }
    crate::eval::in_range(r, "")
}

pub fn parse(text: &str) -> Result<Query, String> {
    let (t, mut notes) = tokens(text)?;
    let (t, words) = describe(t)?;
    let mut p = Parser { t, i: 0 };
    if p.t.is_empty() {
        return Err(format!("There is nothing to calculate. {TRY}"));
    }
    let to_db = p.t.windows(2).any(|w| w[0] == Token::Sign('=') && matches!(&w[1], Token::Word(u) if lookup(u) == Ok(Unit::Db)));
    let (mut impedance, mut distance, mut target) = (None, None, None);

    // x2 and 2x are ratios, 2 x 80 dB is two sources.
    let times_first = p.take_sign('*');
    let times_after = matches!(p.t.get(p.i + 1), Some(Token::Sign('*'))) && matches!(p.t.get(p.i + 2), None | Some(Token::Sign('=')));
    let body = if times_first || times_after {
        let r = p.signed()?;
        p.take_sign('*');
        Body::Ratio(positive_ratio(r)?)
    } else {
        let first = p.term(false)?;
        if p.take_sign('/') || p.take_sign(':') {
            let second = p.term(false)?;
            match (&first.unit, &second.unit) {
                (None, None) => {
                    if second.value == 0.0 {
                        return Err("The second number of a ratio cannot be 0.".into());
                    }
                    positive_ratio(first.value)?;
                    positive_ratio(second.value)?;
                    Body::Ratio(positive_ratio(first.value / second.value)?)
                }
                (Some(Unit::Linear(_)), Some(Unit::Linear(_))) => Body::Quotient(check(first)?, check(second)?),
                (Some(Unit::Db | Unit::Level(_)), _) | (_, Some(Unit::Db | Unit::Level(_))) => {
                    return Err("Decibels are not divided. The ratio of two levels is their difference: 30 dBm - 27 dBm.".into())
                }
                _ => return Err("Write the unit with both values of a ratio, such as 10 W / 2 W, or with none: 10 / 2.".into()),
            }
        } else if first.unit.is_none() && (words.ratio || to_db) && !matches!(p.peek(), Some(Token::Sign('+' | '-' | ',' | ';'))) {
            Body::Ratio(positive_ratio(first.value)?)
        } else {
            let mut raw = vec![first];
            loop {
                let minus = match p.peek() {
                    Some(Token::Sign('-')) => true,
                    Some(Token::Sign('+' | ',' | ';')) => false,
                    _ => break,
                };
                let listed = !minus && p.peek() != Some(&Token::Sign('+'));
                p.i += 1;
                if listed && (p.ohm_next() || matches!(p.peek(), Some(Token::Sign('@')))) {
                    break;
                }
                raw.push(p.term(minus)?);
                if raw.len() > MAX_TERMS {
                    return Err(format!("At most {MAX_TERMS} levels can be combined. Write equal ones as 10 x 80 dB."));
                }
            }
            if raw.len() == 1 && raw[0].unit.is_none() {
                let n = crate::report::linear(raw[0].value);
                return Err(if words.gain {
                    format!("A gain of {n} could be a factor or decibels. Write \"ratio {n} voltage\", \"ratio {n} power\" or \"{n} dB\".")
                } else {
                    format!("{n} has no unit. Write \"ratio {n}\" for a ratio, \"{n} dB\" for decibels, or a level or value such as \"{n} dBm\" or \"{n} V\".")
                });
            }
            if let ([Raw { value, unit: Some(Unit::Linear(l)), .. }], true) = (raw.as_slice(), words.ratio) {
                let n = crate::report::linear(*value);
                return Err(format!("\"ratio {n} {0}\" is unclear. Write \"ratio {n} {1}\" for a ratio, \"{n} {0}\" for a value, or two values: 10 {0} / 2 {0}.", l.name, if l.dim == Dim::Power { "power" } else { "voltage" }));
            }
            share_unit(&mut raw, &mut notes)?;
            Body::Sum(raw.into_iter().map(check).collect::<Result<_, _>>()?)
        }
    };

    // at 50 ohm, at 1 m to 8 m, in W
    while let Some(next) = p.peek().cloned() {
        let at = next == Token::Sign('@');
        let to = next == Token::Sign('=');
        if at || to {
            p.i += 1;
        }
        let number = matches!(p.peek(), Some(Token::Number(_)));
        if p.ohm_next() {
            let n = p.signed()?;
            let Some(Unit::Ohm(f)) = p.unit()? else { break };
            if impedance.replace(ohms(n * f)?).is_some() {
                return Err("There are two impedances. Enter one, such as 50 ohm.".into());
            }
        } else if at && number {
            let from = p.signed()?;
            let help = "After \"at\" write an impedance (0 dBm in V at 50 ohm) or two distances with their units (100 dB SPL at 1 m to 8 m).";
            let Some(Unit::Metre(f)) = p.unit()? else { return Err(help.into()) };
            if !p.take_sign('=') || distance.is_some() {
                return Err(help.into());
            }
            let to = p.signed()?;
            let Some(Unit::Metre(g)) = p.unit()? else { return Err(help.into()) };
            let d = (from * f, to * g);
            if ![d.0, d.1].iter().all(|d| (1e-6..=1e9).contains(d)) {
                return Err("Distances must be above 0, from 0.000001 m to 1,000,000,000 m.".into());
            }
            distance = Some(d);
        } else if to && number {
            return Err("After \"in\" or \"to\" write the unit to convert to, such as 30 dBm in W. For the ratio of two values write 10 W / 2 W.".into());
        } else if to && words.target && target.is_some() && p.peek().is_none() {
            // "2 in dB as voltage": the kind is already known.
        } else if (to || at) && target.is_none() && (to || matches!(p.peek(), Some(Token::Word(_)))) {
            target = Some(match p.unit()? {
                Some(u) => Target::Unit(u),
                None if words.target => Target::Ratio,
                None => return Err(format!("The unit to convert to is missing. {TRY}")),
            });
        } else if let Token::Number(n) = next {
            return Err(format!("There is no sign in front of the second number, {}. Put + or - between two values: 80 dB + 85 dB. In a link, write + as %2B, because a plain + becomes a space.", crate::report::linear(n)));
        } else {
            let rest = match next {
                Token::Number(_) => String::new(),
                Token::Word(w) => {
                    lookup(&w)?;
                    w
                }
                Token::Sign(s) => match s { '=' => "in".into(), '@' => "at".into(), s => s.to_string() },
            };
            return Err(format!("\"{}\" was not expected at that place. {TRY}", gizza_ai_number_text::shorten(&rest, 30)));
        }
    }
    let combine = match (words.gain, words.levels) {
        (true, false) => Some(Combine::Gains),
        (false, true) => Some(Combine::Levels),
        _ => None,
    };
    Ok(Query { body, kind: words.kind, combine, sources: words.sources, target, impedance, distance, notes })
}
