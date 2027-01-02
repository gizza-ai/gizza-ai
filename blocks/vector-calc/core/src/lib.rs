//! vector-calc core: vector operations with exact fractions and square roots.
mod num;
mod ops;
mod parse;
#[cfg(test)]
mod tests;

use num::{Rat, Style};
use parse::{Num, Vector};

pub use parse::{MAX_CHARS, MAX_LENGTH};

/// Operation names, for the descriptor.
pub const OPERATIONS: [&str; 12] = [
    "all", "add", "subtract", "scale", "dot", "cross", "magnitude", "unit", "angle", "projection", "distance", "triple",
];

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// Not defined for this input; the text says why.
    None,
    Number(f64),
    List(Vec<f64>),
}

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    /// The whole result as text: `|a| = √14 ≈ 3.741657387`.
    pub text: String,
    pub value: Value,
    /// Exact form, if it is short: `√14`.
    pub exact: Option<String>,
    pub steps: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Report {
    pub operation: String,
    /// Name and text of every input that was used, as it was read.
    pub inputs: Vec<(String, String)>,
    pub items: Vec<Item>,
    pub notes: Vec<String>,
}

impl Report {
    pub fn text(&self) -> String {
        let mut lines: Vec<String> = self.inputs.iter().map(|(n, t)| format!("{n} = {t}")).collect();
        lines.push(String::new());
        lines.extend(self.items.iter().map(|i| i.text.clone()));
        if self.operation == "all" {
            lines.push("\nChoose one operation to see its steps.".into());
        } else {
            lines.push("\nSteps".into());
            lines.extend(self.items.iter().flat_map(|i| i.steps.clone()));
        }
        if !self.notes.is_empty() {
            lines.push("\nNotes".into());
            lines.extend(self.notes.iter().map(|n| format!("- {n}")));
        }
        lines.join("\n")
    }
}

/// A vector that takes part in the calculation.
pub(crate) struct Named {
    pub name: &'static str,
    pub parts: Vec<Num>,
}

impl Named {
    pub fn values(&self) -> Vec<Rat> {
        self.parts.iter().map(|p| p.value.clone()).collect()
    }
    pub fn text(&self) -> String {
        let parts: Vec<&str> = self.parts.iter().map(|p| p.text.as_str()).collect();
        format!("({})", parts.join(", "))
    }
}

/// Empty text means that the input is not given. Errors start with the name of the input.
pub fn run(operation: &str, a: &str, b: &str, c: &str, scalar: &str) -> Result<Report, String> {
    let operation = operation.trim();
    if !OPERATIONS.contains(&operation) {
        return Err(format!("operation: \"{}\" is not known. Use one of {}.", gizza_ai_number_text::shorten(operation, 40), OPERATIONS.join(", ")));
    }
    let given = |t: &str| !t.trim().is_empty();
    // (how many of a, b and c are needed, how many are used if given, scalar is used)
    let (needed, used, scales) = match operation {
        "all" => (1, 3, true),
        "magnitude" | "unit" => (1, 3, false),
        "scale" => (1, 1, true),
        "triple" => (3, 3, false),
        _ => (2, 2, false),
    };
    let mut notes = Vec::new();
    let mut vectors: Vec<(&'static str, Vector)> = Vec::new();
    for (i, (name, text)) in [("a", a), ("b", b), ("c", c)].into_iter().enumerate() {
        if i >= used {
            if given(text) {
                notes.push(format!("{name} was not used. This operation needs only {}.", ["", "a", "a and b"][used]));
            }
            continue;
        }
        if !given(text) {
            if i < needed {
                return Err(format!("{name}: Enter a vector, such as (1, 2, 3)."));
            }
            continue;
        }
        let v = parse::vector(text).map_err(|e| format!("{name}: {e}"))?;
        notes.extend(v.notes.iter().map(|n| format!("{name}: {n}")));
        vectors.push((name, v));
    }
    if operation == "all" && given(c) && !given(b) {
        return Err("b: Enter vector b as well, or move c to b.".into());
    }
    let factor = match (scales, given(scalar)) {
        (true, true) => {
            let (n, note) = parse::scalar(scalar).map_err(|e| format!("scalar: {e}"))?;
            notes.extend(note.map(|n| format!("scalar: {n}")));
            Some(n)
        }
        (true, false) if operation == "scale" => return Err("scalar: Enter the number to multiply a by, such as 3 or 1/2.".into()),
        (false, true) => {
            notes.push("The scalar was not used. It is only for scaling.".into());
            None
        }
        _ => None,
    };

    if !matches!(operation, "magnitude" | "unit" | "scale") {
        same_length(operation, &mut vectors, &mut notes)?;
    }
    let vectors: Vec<Named> = vectors.into_iter().map(|(name, v)| Named { name, parts: v.parts }).collect();
    let all = || vectors.iter().flat_map(|v| &v.parts).chain(&factor);
    let style = Style { decimal: all().any(|n| n.decimal) && !all().any(|n| n.fraction) };
    let mut inputs: Vec<(String, String)> = vectors.iter().map(|v| (v.name.to_string(), v.text())).collect();
    inputs.extend(factor.iter().map(|n| ("scalar".to_string(), n.text.clone())));

    let items = ops::calculate(operation, &vectors, factor.as_ref(), style, &mut notes);
    if let Some(item) = items.iter().find(|i| i.value == Value::None).filter(|_| operation != "all") {
        let zero = vectors.iter().rfind(|v| v.parts.iter().all(|p| p.text == "0")).map_or("a", |v| v.name);
        return Err(format!("{zero}: {} Enter a vector with at least one number that is not 0.", item.text));
    }
    Ok(Report { operation: operation.into(), inputs, items, notes })
}

/// Gives all vectors the same length, or says how to do it.
fn same_length(operation: &str, vectors: &mut [(&'static str, Vector)], notes: &mut Vec<String>) -> Result<(), String> {
    let longest = vectors.iter().map(|(_, v)| v.parts.len()).max().unwrap_or(0);
    let crossing = matches!(operation, "cross" | "triple");
    if crossing && longest > 3 {
        let (name, v) = vectors.iter().find(|(_, v)| v.parts.len() > 3).unwrap_or(&vectors[0]);
        return Err(format!("{name}: The cross product needs vectors of 3 numbers (or 2). This has {}.", v.parts.len()));
    }
    if operation == "triple" && longest < 3 {
        return Err("a: The scalar triple product needs vectors of 3 numbers, such as (1, 2, 3). All of these have 2.".into());
    }
    for (name, v) in vectors.iter_mut() {
        if longest == 3 && v.parts.len() == 2 && (v.basis || crossing) {
            v.parts.push(Num::zero());
            let text = v.parts.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join(", ");
            notes.push(if v.basis {
                format!("{name} has no k part, so it was read as ({text}).")
            } else {
                format!("{name} has 2 numbers. A 0 was added as the third for the cross product: ({text}).")
            });
        }
    }
    let Some((other, v)) = vectors.iter().find(|(_, v)| v.parts.len() != longest) else { return Ok(()) };
    let long = vectors.iter().find(|(_, v)| v.parts.len() == longest).map_or("a", |(n, _)| n);
    let mut message = format!("{other}: This has {} numbers and {long} has {longest}. They need the same length.", v.parts.len());
    if v.parts.len() == 2 && longest == 3 {
        let text = v.parts.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join(", ");
        message += &format!(" If {other} lies in the xy-plane, write ({text}, 0).");
    }
    Err(message)
}
