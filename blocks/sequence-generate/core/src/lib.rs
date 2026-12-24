//! sequence-generate core: exact terms of common number sequences, as many as asked for
//! or up to a value. No floating point is used for any term.
mod number;
mod terms;
#[cfg(test)]
mod tests;

use number::Number;
use std::cmp::Ordering;
pub use terms::{Kind, KINDS};
use terms::{fraction_sum, Sum, Terms};

pub const DEFAULT_COUNT: usize = 20;
pub const MAX_COUNT: usize = 10_000;
pub const MAX_START: usize = 10_000;
/// Limits on the output. Without them 10,000 factorials would be 160 million digits.
pub const MAX_DIGITS: usize = 10_000;
pub const MAX_OUTPUT: usize = 200_000;
pub use number::MAX_CHARS;

#[derive(Default)]
pub struct Input<'a> {
    pub kind: &'a str,
    /// NaN stands for something that is not a number.
    pub count: Option<f64>,
    pub first_term: &'a str,
    pub difference: &'a str,
    pub ratio: &'a str,
    pub up_to: &'a str,
    pub start_index: Option<f64>,
    pub separator: &'a str,
}

#[derive(Debug)]
pub struct Sequence {
    pub kind: Kind,
    pub terms: Vec<String>,
    pub separator: &'static str,
    pub first_index: usize,
    pub sum: String,
    pub formula: String,
    pub notes: Vec<String>,
}

impl Number {
    /// Whether it is written with more than MAX_DIGITS digits, for a fraction both parts together.
    fn too_long(&self) -> bool {
        // A number of b bits has at most b × log10(2) + 1 digits. Only when that is too many are
        // the digits written out and counted, because writing them is slow.
        let most = |n: &num_bigint::BigInt| (n.bits() as f64 * std::f64::consts::LOG10_2) as usize + 1;
        let most = if self.is_fraction() { most(&self.num) + most(&self.den) } else { most(&self.num).max(self.scale + 1) };
        most > MAX_DIGITS && self.to_string().bytes().filter(u8::is_ascii_digit).count() > MAX_DIGITS
    }
}

fn whole(name: &str, value: Option<f64>, range: std::ops::RangeInclusive<usize>) -> Result<Option<usize>, String> {
    let (low, high) = (*range.start(), *range.end());
    match value {
        None => Ok(None),
        Some(v) if v.fract() == 0.0 && (low as f64..=high as f64).contains(&v) => Ok(Some(v as usize)),
        _ => Err(format!("{name} must be a whole number from {low} to {high}, without separators.")),
    }
}

pub fn generate(input: &Input) -> Result<Sequence, String> {
    let kind = Kind::parse(input.kind)?;
    let separator = match input.separator.trim().to_lowercase().as_str() {
        "" | "comma" => ", ",
        "newline" => "\n",
        "space" => " ",
        _ => return Err("separator must be comma, newline or space.".to_string()),
    };
    let mut notes = Vec::new();
    let mut read = |name: &str, text: &str| -> Result<Option<Number>, String> {
        if text.trim().is_empty() {
            return Ok(None);
        }
        let (number, note) = number::parse(name, text)?;
        notes.extend(note);
        Ok(Some(number))
    };
    let (first, step) = own_terms(kind, input, &mut read)?;
    let up_to = read("up_to", input.up_to)?;
    let count = whole("count", input.count, 1..=MAX_COUNT)?;
    let start = whole("start_index", input.start_index, 0..=MAX_START)?;
    let start_index = start.unwrap_or(kind.default_index());
    if start_index < kind.lowest_index() {
        return Err(format!("start_index must be at least 1 here: {} is the first term.", kind.label(1)));
    }
    let fractions = first.is_fraction() || step.is_fraction();
    let (first, step) = if fractions { (first.as_fraction(), step.as_fraction()) } else { (first, step) };
    let limit = up_to.map(|value| Limit::new(kind, &first, &step, value)).transpose()?;
    let wanted = count.unwrap_or(if limit.is_some() { MAX_COUNT } else { DEFAULT_COUNT });

    // One more than wanted, to be able to say whether up_to allows more.
    let mut source = Terms::new(kind, start_index, start_index + wanted, first.clone(), step.clone());
    if source.index() < start_index {
        let place = kind.label(source.index());
        return Err(too_many(&[], start_index, &format!("{place} already has more than {MAX_DIGITS} digits"), kind));
    }
    // Lucas numbers start 2, 1, 3: a first term above up_to does not mean that all are.
    let asked = start_index;
    if let Some(limit) = &limit {
        while source.index() < kind.rises_from() && limit.is_past(&source.current()) {
            let (place, term) = (kind.label(source.index()), source.current());
            source.advance();
            notes.push(format!("{place} = {term} is above up_to = {}, so the list starts at {}.", limit.value, kind.label(source.index())));
        }
    }
    let start_index = source.index();
    if start.is_none() && start_index == asked {
        notes.extend(kind.start_note().map(String::from));
    }
    let mut terms: Vec<String> = Vec::new();
    let mut sum = Sum::default();
    let mut ends: Option<(Number, Number)> = None;
    let mut size = 0;
    let mut count_ended = false;
    // With only up_to, the problem can be that it is too far away, not how long the terms are.
    let refuse = |terms: &[String], source: &Terms, why: &str| match &limit {
        Some(limit) if !terms.is_empty() => {
            if count.is_none() && source.clone().stays_within(start_index + MAX_COUNT, |t| limit.is_past(t)) {
                return too_far(terms.len());
            }
            too_many(terms, start_index, why, kind) + " The list then ends before up_to is reached."
        }
        _ => too_many(terms, start_index, why, kind),
    };
    loop {
        let full = terms.len() == wanted;
        if full && limit.is_none() {
            break;
        }
        let term = source.current();
        let place = kind.label(source.index());
        if let Some(limit) = &limit {
            if limit.is_past(&term) {
                break;
            }
            if full && count.is_none() {
                return Err(too_far(MAX_COUNT));
            }
            if full {
                let s = if wanted == 1 { "" } else { "s" };
                notes.push(format!("Stopped after count = {wanted} term{s}. More terms fit within up_to; the next one is {}.", short(&term)));
                count_ended = true;
                break;
            }
        }
        if term.too_long() {
            return Err(refuse(&terms, &source, &format!("{place} has more than {MAX_DIGITS} digits")));
        }
        let text = term.to_string();
        size += text.len() + if terms.is_empty() { 0 } else { separator.len() };
        if size > MAX_OUTPUT {
            return Err(refuse(&terms, &source, &format!("This list is longer than {MAX_OUTPUT} characters")));
        }
        terms.push(text);
        if !fractions {
            sum.add(&term);
        }
        ends = Some((ends.map_or_else(|| term.clone(), |(a, _)| a), term));
        source.advance();
    }
    let Some((lowest, last)) = ends else {
        let limit = limit.map(|l| (l.value.to_string(), if l.falling { "below" } else { "above" }));
        let (value, side) = limit.unwrap_or_default();
        return Err(format!(
            "There are no terms to list: {} = {} is already {side} up_to = {value}. {}",
            kind.label(start_index),
            short(&source.current()),
            if side == "below" {
                "No later term is larger. For a rising sequence change the sign or size of the step."
            } else {
                "No later term is smaller."
            }
        ));
    };
    if !count_ended && limit.as_ref().is_some_and(|l| l.falling) {
        notes.push("The terms get smaller, so up_to is the smallest value that can be listed.".to_string());
    }
    let sum = if fractions { fraction_sum(kind, &lowest, &last, &step, terms.len()) } else { sum.total() };
    Ok(Sequence {
        kind,
        terms,
        separator,
        first_index: start_index,
        sum: sum.to_string(),
        formula: formula(kind, &first, &step),
        notes,
    })
}

/// For messages: a long number is described instead of written out.
fn short(number: &Number) -> String {
    if number.too_long() {
        return format!("a number of more than {MAX_DIGITS} digits");
    }
    match number.to_string() {
        text if text.len() > MAX_CHARS => format!("a number of {} characters", text.len()),
        text => text,
    }
}

type Reader<'a> = dyn FnMut(&str, &str) -> Result<Option<Number>, String> + 'a;

/// The first term and the step, which only two of the sequences have.
fn own_terms(kind: Kind, input: &Input, read: &mut Reader) -> Result<(Number, Number), String> {
    let given = |text: &str| !text.trim().is_empty();
    let none = || Number::whole(0);
    let (name, step, wrong) = match kind {
        Kind::Arithmetic => ("difference", input.difference, ("ratio", input.ratio)),
        Kind::Geometric => ("ratio", input.ratio, ("difference", input.difference)),
        _ => {
            let extra = [("first_term", input.first_term), ("difference", input.difference), ("ratio", input.ratio)];
            return match extra.iter().find(|(_, text)| given(text)) {
                None => Ok((none(), none())),
                Some((name, _)) => Err(format!(
                    "{name} is only for arithmetic and geometric sequences; leave it out for {}. To set how many \
                     terms you get use count, and to begin at a later term use start_index.",
                    kind.name()
                )),
            };
        }
    };
    let what = kind.name();
    if given(wrong.1) {
        return Err(format!("This {what} sequence uses {name}, not {}. Leave out {0} or change type.", wrong.0));
    }
    let example = if kind == Kind::Arithmetic { "3 and 5 give 3, 8, 13" } else { "3 and 2 give 3, 6, 12" };
    let (Some(first), Some(step)) = (read("first_term", input.first_term)?, read(name, step)?) else {
        return Err(format!("An {what} sequence needs both first_term and {name}: {example}.").replace("An geo", "A geo"));
    };
    let zero = Number::whole(0);
    if kind == Kind::Geometric && (first == zero || step == zero) {
        return Err("A geometric sequence needs a first_term and a ratio other than 0.".to_string());
    }
    Ok((first, step))
}

/// Where to stop: after the largest value of a rising sequence, or the smallest of a falling one.
struct Limit {
    value: Number,
    falling: bool,
}

impl Limit {
    fn new(kind: Kind, first: &Number, step: &Number, value: Number) -> Result<Self, String> {
        let zero = Number::whole(0);
        let size = step.compare(&Number::whole(1));
        let falling = match kind {
            Kind::Arithmetic if *step == zero => None,
            Kind::Arithmetic => Some(step.compare(&zero) == Ordering::Less),
            Kind::Geometric if step.compare(&zero) == Ordering::Less => {
                return Err("With a negative ratio the terms change sign each time, so up_to has no clear meaning. Use count instead."
                    .to_string())
            }
            Kind::Geometric if size == Ordering::Equal => None,
            Kind::Geometric => Some((first.compare(&zero) == Ordering::Less) == (size == Ordering::Greater)),
            _ => Some(false),
        };
        let Some(falling) = falling else {
            return Err("All terms are the same, so up_to is never passed. Use count instead.".to_string());
        };
        let side = value.compare(&zero);
        let never = if falling { side != Ordering::Greater } else { side != Ordering::Less };
        if kind == Kind::Geometric && size == Ordering::Less && never {
            return Err(format!(
                "The terms get closer and closer to 0 but never reach it, so they never pass up_to = {value}. Use count, or an up_to between 0 and {first}."
            ));
        }
        Ok(Limit { value, falling })
    }

    fn is_past(&self, term: &Number) -> bool {
        term.compare(&self.value) == if self.falling { Ordering::Less } else { Ordering::Greater }
    }
}

/// `fits` is how many terms can be listed.
fn too_far(fits: usize) -> String {
    let or_less = if fits == 1 { "" } else { " or less" };
    format!("There are more than {MAX_COUNT} terms before up_to is passed. Use an up_to closer to the first term, or set count to {fits}{or_less}.")
}

fn too_many(terms: &[String], start: usize, why: &str, kind: Kind) -> String {
    match terms.len() {
        0 => format!("{why}, which is more than this tool lists. Use a smaller start_index than {start}."),
        1 => format!("{why}, which is more than this tool lists. Only 1 term, {}, fits: set count to 1.", kind.label(start)),
        n => format!("{why}, which is more than this tool lists. The first {n} terms, {} to {}, fit: set count to {n} or less.",
            kind.label(start), kind.label(start + n - 1)),
    }
}

fn formula(kind: Kind, first: &Number, step: &Number) -> String {
    let text = step.to_string();
    let part = |s: &str| if s.contains('/') { format!("({s})") } else { s.to_string() };
    match (kind, text.strip_prefix('-')) {
        (Kind::Arithmetic, Some(size)) => format!("a(n) = {first} - {} × (n - 1)", part(size)),
        (Kind::Arithmetic, None) => format!("a(n) = {first} + {} × (n - 1)", part(&text)),
        (Kind::Geometric, Some(_)) => format!("a(n) = {first} × ({text})^(n - 1)"),
        (Kind::Geometric, None) => format!("a(n) = {first} × {}^(n - 1)", part(&text)),
        _ => kind.formula().to_string(),
    }
}

impl Sequence {
    pub fn last_index(&self) -> usize {
        self.first_index + self.terms.len() - 1
    }

    pub fn list(&self) -> String {
        self.terms.join(self.separator)
    }

    /// The text shown on the page: the list by itself first, then the details.
    pub fn report(&self) -> String {
        let named = |name: &str, value: &str| match value.len() {
            0..=60 => format!("{name} = {value}"),
            n => format!("{name}, {n} characters long"),
        };
        let last = named(&self.kind.label(self.last_index()), self.terms.last().map_or("", String::as_str));
        let mut out = self.list() + "\n\n";
        out += &match self.terms.len() {
            1 => format!("1 term: {last}\n"),
            n => format!("{n} terms, {} to {last}\n", self.kind.label(self.first_index)),
        };
        out += &format!("Sum: {}\nFormula: {}", self.sum, self.formula);
        for note in &self.notes {
            out += &format!("\nNote: {note}");
        }
        out
    }
}
