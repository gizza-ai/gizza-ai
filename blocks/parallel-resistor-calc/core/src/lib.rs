//! Resistors, capacitors or inductors in parallel or in series: the total, the share of
//! each, and the part to add for a target. All arithmetic is with exact fractions.

mod read;
mod show;
#[cfg(test)]
mod tests;

use num_rational::BigRational;
use num_traits::{Signed, Zero};
pub use read::{MAX_CHARS, MAX_PARTS, MAX_VALUE_CHARS};
pub use show::{amount, number, percent, ten};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Component {
    Resistor,
    Capacitor,
    Inductor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connection {
    Parallel,
    Series,
}

impl Component {
    pub const NAMES: [&'static str; 3] = ["resistor", "capacitor", "inductor"];

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    fn article(self) -> &'static str {
        if self == Component::Inductor { "an" } else { "a" }
    }

    pub fn unit(self) -> &'static str {
        ["Ω", "F", "H"][self as usize]
    }

    fn quantity(self) -> &'static str {
        ["resistance", "capacitance", "inductance"][self as usize]
    }

    pub fn letter(self) -> &'static str {
        ["R", "C", "L"][self as usize]
    }

    /// Smallest and largest value as a power of ten, and both in words.
    pub fn range(self) -> (i32, i32, &'static str) {
        match self {
            Component::Resistor => (-6, 12, "1 µΩ to 1000 GΩ"),
            Component::Capacitor => (-15, 5, "0.001 pF to 100000 F"),
            Component::Inductor => (-12, 6, "1 pH to 1000000 H"),
        }
    }
}

impl Connection {
    pub const NAMES: [&'static str; 2] = ["parallel", "series"];

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    /// Branches in parallel share the current, parts in series share the voltage.
    pub fn shared(self) -> &'static str {
        ["current", "voltage"][self as usize]
    }
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    /// The fields are not complete yet.
    Missing(String),
    Invalid(String),
}

impl Problem {
    pub fn message(self) -> String {
        match self {
            Problem::Missing(m) | Problem::Invalid(m) => m,
        }
    }
}

#[derive(Debug)]
pub struct Part {
    /// In Ω, F or H.
    pub value: BigRational,
    /// From 0 to 1. None if ideal parts do not settle it, such as for two shorts.
    pub share: Option<BigRational>,
}

/// The part to add, and the total without it.
#[derive(Debug)]
pub struct Added {
    pub value: BigRational,
    pub before: BigRational,
}

#[derive(Debug)]
pub struct Answer {
    pub component: Component,
    pub connection: Connection,
    /// In the order of the input. A part that is added for the target is the last one.
    pub parts: Vec<Part>,
    pub total: BigRational,
    pub added: Option<Added>,
    pub notes: Vec<String>,
}

/// True if 1/total is the sum of 1/value.
fn reciprocal(component: Component, connection: Connection) -> bool {
    (component == Component::Capacitor) == (connection == Connection::Series)
}

fn combine(values: &[BigRational], reciprocal: bool) -> BigRational {
    if !reciprocal {
        values.iter().sum()
    } else if values.iter().any(Zero::is_zero) {
        BigRational::zero()
    } else {
        values.iter().map(BigRational::recip).sum::<BigRational>().recip()
    }
}

fn shares(values: &[BigRational], reciprocal: bool) -> Vec<Option<BigRational>> {
    let zeros = values.iter().filter(|v| v.is_zero()).count();
    if reciprocal && zeros > 0 {
        // The shorts carry everything. How two of them share it depends on their real resistance.
        return values.iter().map(|v| if !v.is_zero() { Some(BigRational::zero()) } else { (zeros == 1).then(|| BigRational::from_integer(1.into())) }).collect();
    }
    let weights: Vec<BigRational> = values.iter().map(|v| if reciprocal { v.recip() } else { v.clone() }).collect();
    let sum: BigRational = weights.iter().sum();
    weights.iter().map(|w| (!sum.is_zero()).then(|| w / &sum)).collect()
}

/// `target` is empty or "none" for the total only.
pub fn calculate(values: &str, component: &str, connection: &str, target: &str) -> Result<Answer, Problem> {
    let index = |names: &[&str], text: &str, field: &str| {
        names.iter().position(|n| n.eq_ignore_ascii_case(text.trim())).ok_or_else(|| Problem::Invalid(format!("{field} must be {}.", names.join(" or "))))
    };
    let component = [Component::Resistor, Component::Capacitor, Component::Inductor][index(&Component::NAMES, component, "component")?];
    let connection = [Connection::Parallel, Connection::Series][index(&Connection::NAMES, connection, "connection")?];
    let (kind, how) = (component.name(), connection.name());

    let mut notes = Vec::new();
    let target = read::target(target, component, &mut notes).map_err(Problem::Invalid)?;
    let mut values = read::list(values, component, connection, target.as_ref().map(|t| t.1), &mut notes).map_err(Problem::Invalid)?;
    let example = ["100, 220", "10 µF, 22 µF", "10 mH, 22 mH"][component as usize];
    if values.is_empty() {
        return Err(Problem::Missing(format!("Enter the values of the {kind}s, such as {example}.")));
    }
    if values.len() == 1 && target.is_none() {
        return Err(Problem::Missing(format!("There is only one value, {}. Enter at least two, such as {example}, or enter a target to find the {kind} to add in {how}.", amount(&values[0], component, 12).0)));
    }

    let reciprocal = reciprocal(component, connection);
    let before = combine(&values, reciprocal);
    let (total, added) = match target {
        None => (before, None),
        Some((target, _)) => {
            let value = needed(&before, &target, component, connection, values.len()).map_err(Problem::Invalid)?;
            values.push(value.clone());
            (target, Some(Added { value, before }))
        }
    };
    if total.is_zero() {
        notes.push(if reciprocal {
            let zeros = values.iter().filter(|v| v.is_zero()).count();
            let rest = if zeros > 1 { format!(" How {zeros} values of 0 share the current depends on their real {}.", component.quantity()) } else { String::new() };
            format!("A value of 0 {} in parallel is a short circuit: the total is 0 and no current goes through the other branches.{rest}", component.unit())
        } else {
            "All values are 0, so there is no voltage to share.".into()
        });
    }
    let shares = shares(&values, reciprocal);
    let parts = values.into_iter().zip(shares).map(|(value, share)| Part { value, share }).collect();
    Ok(Answer { component, connection, parts, total, added, notes })
}

/// The part that brings the total from `before` to `target`.
fn needed(before: &BigRational, target: &BigRational, component: Component, connection: Connection, count: usize) -> Result<BigRational, String> {
    let (kind, how) = (component.name(), connection.name());
    let down = reciprocal(component, connection);
    let (has, wants) = show::pair(before, target, component);
    let own = if count == 1 { format!("Your value is {has}") } else { format!("The {count} values in {how} are {has} together") };
    if before == target {
        return Err(format!("{own}, which is already the target. No {kind} has to be added."));
    }
    if (target < before) != down {
        let (makes, side, other) = if down { ("lower", "below", "higher") } else { ("higher", "above", "lower") };
        let swap = if connection == Connection::Parallel { "series" } else { "parallel" };
        return Err(format!("A target of {wants} is not possible in {how}. {own}, and every {kind} added in {how} makes the total {makes}. Enter a target {side} {has}, or choose {swap} for a {other} total."));
    }
    let value = if down { (target.recip() - before.recip()).recip() } else { target - before };
    let (low, high, range) = component.range();
    if value < show::ten(low) || value > show::ten(high) {
        return Err(format!("{own}, so the {kind} to add for {wants} would be about {} {}. That is outside the range of this tool, {range}.", show::short(&value), component.unit()));
    }
    debug_assert!(value.is_positive());
    Ok(value)
}

impl Answer {
    /// The answer in one line.
    pub fn headline(&self) -> String {
        let (kind, how) = (self.component.name(), self.connection.name());
        let show = |v: &BigRational| show::about(v, self.component);
        match &self.added {
            None => format!("Total {}: {} ({} {kind}s in {how})", self.component.quantity(), show(&self.total), self.parts.len()),
            Some(a) => {
                let count = self.parts.len() - 1;
                let with = if count == 1 { String::new() } else { format!(" (the {count} {kind}s together)") };
                format!("{}{} to add in {how}: {}. With {}{with} the total is {}.", kind[..1].to_uppercase(), &kind[1..], show(&a.value), show(&a.before), amount(&self.total, self.component, 12).0)
            }
        }
    }

    /// The rule, with the numbers filled in if there are few.
    pub fn formula(&self) -> String {
        let (x, show) = (self.component.letter(), |v: &BigRational| amount(v, self.component, 12).0);
        let down = reciprocal(self.component, self.connection);
        if let Some(a) = &self.added {
            let (total, before) = (show(&self.total), show::about(&a.before, self.component));
            return if down { format!("1/{x} = 1/({total}) − 1/({before})") } else { format!("{x} = {total} − {before}") };
        }
        let terms: Vec<String> = match self.parts.len() {
            n @ 7.. => ["1", "2", "…", &n.to_string()].map(|i| if i == "…" { i.to_string() } else { format!("{x}{i}") }).to_vec(),
            _ => self.parts.iter().map(|p| show(&p.value)).collect(),
        };
        match (down, self.total.is_zero()) {
            (true, true) => format!("A branch of 0 {} makes the total 0", self.component.unit()),
            (true, false) => format!("1/{x} = {}", terms.iter().map(|t| if t == "…" { t.clone() } else if self.parts.len() > 6 { format!("1/{t}") } else { format!("1/({t})") }).collect::<Vec<_>>().join(" + ")),
            (false, _) => format!("{x} = {}", terms.join(" + ")),
        }
    }

    /// Everything as text, for the page.
    pub fn report(&self) -> String {
        let charge = if self.component == Component::Capacitor && self.connection == Connection::Parallel { " and the charge" } else { "" };
        let mut out = format!("{}\n\n{}\n\nShare of the {}{charge}\n", self.headline(), self.formula(), self.connection.shared());
        let rows: Vec<(String, String, String)> = self
            .parts
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let new = self.added.is_some() && i + 1 == self.parts.len();
                let name = if new { "added".into() } else { format!("{}{}", self.component.letter(), i + 1) };
                let value = if new { amount(&p.value, self.component, 6).0 } else { amount(&p.value, self.component, 12).0 };
                (name, value, p.share.as_ref().map_or("not known".into(), percent))
            })
            .collect();
        let width = |f: fn(&(String, String, String)) -> &String| rows.iter().map(|r| f(r).chars().count()).max().unwrap_or(0).min(80);
        let (a, b) = (width(|r| &r.0), width(|r| &r.1));
        for (name, value, share) in &rows {
            out += &format!("{name:<a$}  {value:<b$}  {share}\n");
        }
        if !self.notes.is_empty() {
            out += &format!("\nNotes\n{}\n", self.notes.join("\n"));
        }
        out.trim_end().to_string()
    }
}
