//! Adds, subtracts, multiplies and divides lengths in feet, inches and fractions, with exact
//! fractions. 1 in = 25.4 mm exactly.
mod parse;
mod show;

pub use parse::{MAX_CHARS, MAX_DECIMALS, MAX_NUMBER};
pub use show::Decimal;

use num_traits::{Signed, Zero};
use parse::{capital, needs_unit, Reading, Value};
use show::{decimal, exact_inches, feet_inches, inches_only, int, ratio, round_to, Rat};

pub const OPERATIONS: [&str; 5] = ["add", "subtract", "multiply", "divide", "convert"];
pub const ROUND_TO: [&str; 6] = ["1/2", "1/4", "1/8", "1/16", "1/32", "1/64"];

pub struct Input<'a> {
    pub a: &'a str,
    pub operation: &'a str,
    pub b: &'a str,
    pub c: &'a str,
    pub round_to: &'a str,
}

/// How one field was read.
#[derive(Clone, Debug)]
pub struct Read {
    pub field: &'static str,
    pub entered: String,
    pub read_as: String,
}

#[derive(Clone, Debug)]
pub struct Length {
    pub feet_inches: String,
    pub inches: String,
    /// Not rounded, such as `39 47/127"`; None if its numbers are too long.
    pub exact_inches: Option<String>,
    pub decimal_inches: Decimal,
    pub decimal_feet: Decimal,
    pub mm: Decimal,
    pub cm: Decimal,
    pub m: Decimal,
    /// Positive if the rounded length is longer than the exact one.
    pub error_inches: Decimal,
    pub error_mm: Decimal,
}

#[derive(Clone, Debug)]
pub struct Area {
    pub sq_ft: Decimal,
    pub sq_in: Decimal,
    pub sq_yd: Decimal,
    pub m2: Decimal,
}

#[derive(Clone, Debug)]
pub struct Volume {
    pub cu_ft: Decimal,
    pub cu_yd: Decimal,
    pub cu_in: Decimal,
    pub m3: Decimal,
}

/// How many times one length fits into another.
#[derive(Clone, Debug)]
pub struct Quotient {
    pub value: Decimal,
    /// Whole times, and the rounded length that is left.
    pub whole: Option<(Decimal, String)>,
}

#[derive(Clone, Debug)]
pub enum Answer {
    Length(Length),
    Area(Area),
    Volume(Volume),
    Number(Quotient),
}

#[derive(Clone, Debug)]
pub struct Outcome {
    /// The main result: `8' 1 1/4"`, `128.125 sq ft`.
    pub result: String,
    /// `5' 3 1/2" + 2' 9 3/4" = 8' 1 1/4"`, with ≈ if the result is rounded.
    pub calculation: String,
    pub answer: Answer,
    pub round_to: String,
    pub inputs: Vec<Read>,
    pub notes: Vec<String>,
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    let Some(operation) = OPERATIONS.iter().copied().find(|o| *o == input.operation) else {
        return Err("The operation must be add, subtract, multiply, divide or convert.".into());
    };
    let parts = match ROUND_TO.iter().find(|r| **r == input.round_to).and_then(|r| r.strip_prefix("1/")?.parse::<i64>().ok()) {
        Some(parts) => parts,
        None => return Err("round_to must be 1/2, 1/4, 1/8, 1/16, 1/32 or 1/64.".into()),
    };
    let filled = |s: &str| !s.trim().is_empty();
    if !filled(input.a) {
        return Err("Field a is empty. Write a length, for example 5' 3 1/2\", 5 ft 3.5 in, 63 1/2\" or 1615 mm.".into());
    }
    if !filled(input.b) && filled(input.c) {
        return Err("Field c is filled in but b is empty. Put the second value in b.".into());
    }
    if operation == "convert" && filled(input.b) {
        return Err("convert takes one length, in a. Empty b and c, or choose add, subtract, multiply or divide.".into());
    }
    if operation == "divide" && filled(input.c) {
        return Err("divide takes two values, a and b. Empty c.".into());
    }
    let mut notes = Vec::new();
    if !filled(input.b) {
        match operation {
            "convert" => {}
            "add" => notes.push("Field b is empty, so a was only converted and nothing was added.".to_string()),
            _ => return Err(format!("Field b is empty. To {operation}, put the second value there, or choose convert to convert a.")),
        }
    }

    let mut inputs = Vec::new();
    let mut read: Vec<(&'static str, Reading)> = Vec::new();
    for (field, text) in [("a", input.a), ("b", input.b), ("c", input.c)] {
        if filled(text) {
            let mut reading = parse::read(field, text)?;
            notes.append(&mut reading.notes);
            inputs.push(Read { field, entered: text.trim().to_string(), read_as: reading.read_as.clone() });
            read.push((field, reading));
        }
    }
    let sign = match operation {
        "subtract" => " - ",
        "multiply" => " × ",
        "divide" => " ÷ ",
        _ => " + ",
    };
    let left = read.iter().map(|(_, r)| r.short.as_str()).collect::<Vec<_>>().join(sign);

    // The value in inches to the power of `dimension`
    let (value, dimension) = match operation {
        "multiply" => multiply(&read, &mut notes)?,
        "divide" => match (&read[0].1.value, &read[1].1.value) {
            (Value::Number(_), _) => return Err(needs_unit("a", &read[0].1.short)),
            (_, Value::Number(n) | Value::Length(n)) if n.is_zero() => return Err("Field b is zero, and dividing by zero is not possible.".into()),
            (Value::Length(a), Value::Number(n)) => (a / n, 1),
            (Value::Length(a), Value::Length(b)) => {
                let value = decimal(&(a / b), 4);
                // Pieces of a negative length mean nothing.
                let whole = (!a.is_negative() && b.is_positive()).then(|| {
                    let count = (a / b).floor();
                    let rest = a - b * &count;
                    let rounded = round_to(&rest, parts);
                    let about = if rounded == rest { "" } else { "about " };
                    (decimal(&count, 0), format!("{about}{}", feet_inches(&rounded)))
                });
                let relation = if value.exact { "=" } else { "≈" };
                let calculation = format!("{left} {relation} {}", value.text);
                return Ok(Outcome { result: value.text.clone(), calculation, answer: Answer::Number(Quotient { value, whole }), round_to: input.round_to.into(), inputs, notes });
            }
        },
        _ => {
            let mut total = Rat::zero();
            for (i, (field, r)) in read.iter().enumerate() {
                let Value::Length(v) = &r.value else { return Err(needs_unit(field, &r.short)) };
                if operation == "subtract" && i > 0 { total -= v } else { total += v }
            }
            (total, 1)
        }
    };
    let (result, exact, answer) = match dimension {
        1 => {
            let length = length(&value, parts);
            if length.error_inches.value != 0.0 && round_to(&value, parts).is_zero() {
                notes.push(format!("The length is less than half of {} in, so it is shown as 0\". The decimal and metric values are not rounded to fractions.", input.round_to));
            }
            (length.feet_inches.clone(), length.error_inches.value == 0.0, Answer::Length(length))
        }
        2 => {
            let metre = ratio(127, 5000);
            let area = Area {
                sq_ft: decimal(&(&value / int(144)), 4),
                sq_in: decimal(&value, 4),
                sq_yd: decimal(&(&value / int(1296)), 4),
                m2: decimal(&(&value * &metre * &metre), 4),
            };
            (format!("{} sq ft", area.sq_ft.text), area.sq_ft.exact, Answer::Area(area))
        }
        _ => {
            let metre = ratio(127, 5000);
            let volume = Volume {
                cu_ft: decimal(&(&value / int(1728)), 4),
                cu_yd: decimal(&(&value / int(46656)), 4),
                cu_in: decimal(&value, 4),
                m3: decimal(&(&value * &metre * &metre * &metre), 4),
            };
            (format!("{} cu ft", volume.cu_ft.text), volume.cu_ft.exact, Answer::Volume(volume))
        }
    };
    let calculation = match &answer {
        // 5' 3" = 5' 3" says nothing.
        Answer::Length(l) if read.len() == 1 && left == result => format!("{left} {}", line("", &[(&l.mm, "mm")]).trim_start()),
        _ => format!("{left} {} {result}", if exact { "=" } else { "≈" }),
    };
    Ok(Outcome { result, calculation, answer, round_to: input.round_to.into(), inputs, notes })
}

/// Each factor is a length or a number. The number of lengths makes it a length, an area or
/// a volume.
fn multiply(read: &[(&'static str, Reading)], notes: &mut Vec<String>) -> Result<(Rat, usize), String> {
    let mut product = int(1);
    let mut numbers = Vec::new();
    for (field, r) in read {
        match &r.value {
            Value::Length(v) => product *= v,
            Value::Number(v) => {
                product *= v;
                numbers.push((*field, r.short.as_str()));
            }
        }
    }
    let lengths = read.len() - numbers.len();
    if lengths == 0 {
        return Err(needs_unit("a", numbers[0].1));
    }
    if lengths > 1 {
        if let Some((field, _)) = read.iter().find(|(_, r)| matches!(&r.value, Value::Length(v) | Value::Number(v) if v.is_negative())) {
            return Err(format!("{} is negative, and an area or a volume needs sides that are not. Take the minus away.", capital(field)));
        }
    }
    for (field, text) in numbers {
        notes.push(format!("{} is {text} without a unit, so it was used as a plain number. If it is a length, write its unit, such as {text}' or {text}\".", capital(field)));
    }
    Ok((product, lengths))
}

fn length(exact: &Rat, parts: i64) -> Length {
    let rounded = round_to(exact, parts);
    let error = rounded.abs() - exact.abs();
    let mm = exact * ratio(127, 5);
    Length {
        feet_inches: feet_inches(&rounded),
        inches: inches_only(&rounded),
        exact_inches: exact_inches(exact, MAX_NUMBER),
        decimal_inches: decimal(exact, 4),
        decimal_feet: decimal(&(exact / int(12)), 6),
        cm: decimal(&(&mm / int(10)), 4),
        m: decimal(&(&mm / int(1000)), 6),
        mm: decimal(&mm, 4),
        error_mm: decimal(&(&error * ratio(127, 5)), 4),
        error_inches: decimal(&error, 4),
    }
}

fn line(label: &str, values: &[(&Decimal, &str)]) -> String {
    let relation = if values.iter().all(|(d, _)| d.exact) { "=" } else { "≈" };
    let values: Vec<String> = values.iter().map(|(d, unit)| format!("{} {unit}", d.text)).collect();
    format!("{label} {relation} {}", values.join(", "))
}

impl Length {
    pub fn rounding(&self, round_to: &str) -> String {
        if self.error_inches.value == 0.0 {
            return format!("none, the length is exact in steps of {round_to} in");
        }
        let (inches, mm) = (self.error_inches.text.trim_start_matches('-'), self.error_mm.text.trim_start_matches('-'));
        let side = if self.error_inches.value > 0.0 { "longer" } else { "shorter" };
        let about = if self.error_inches.exact && self.error_mm.exact { "" } else { "about " };
        format!("to the nearest {round_to} in, which is {about}{inches} in ({mm} mm) {side} than the exact length")
    }
}

impl Outcome {
    /// The text on the page.
    pub fn report(&self) -> String {
        let mut out = vec![self.calculation.clone(), String::new()];
        match &self.answer {
            Answer::Length(l) => {
                let relation = if l.error_inches.value == 0.0 { "=" } else { "≈" };
                out.push(format!("Feet and inches {relation} {}", l.feet_inches));
                out.push(format!("Inches only {relation} {}", l.inches));
                if let Some(exact) = l.exact_inches.as_ref().filter(|_| relation == "≈") {
                    out.push(format!("Exact inches = {exact}"));
                }
                out.push(line("Decimal inches", &[(&l.decimal_inches, "in")]));
                out.push(line("Decimal feet", &[(&l.decimal_feet, "ft")]));
                out.push(line("Metric", &[(&l.mm, "mm"), (&l.cm, "cm"), (&l.m, "m")]));
                out.push(format!("Rounding: {}", l.rounding(&self.round_to)));
            }
            Answer::Area(a) => {
                out.push("This is an area, because two lengths were multiplied.".into());
                out.push(line("Square feet", &[(&a.sq_ft, "sq ft")]));
                out.push(line("Square inches", &[(&a.sq_in, "sq in")]));
                out.push(line("Square yards", &[(&a.sq_yd, "sq yd")]));
                out.push(line("Square metres", &[(&a.m2, "m²")]));
            }
            Answer::Volume(v) => {
                out.push("This is a volume, because three lengths were multiplied.".into());
                out.push(line("Cubic feet", &[(&v.cu_ft, "cu ft")]));
                out.push(line("Cubic yards", &[(&v.cu_yd, "cu yd")]));
                out.push(line("Cubic inches", &[(&v.cu_in, "cu in")]));
                out.push(line("Cubic metres", &[(&v.m3, "m³")]));
            }
            Answer::Number(q) => {
                out.push("This is a number without a unit: how many times b fits into a.".into());
                if let Some((count, rest)) = &q.whole {
                    out.push(format!("Whole pieces = {}", count.text));
                    out.push(format!("Left over = {rest}"));
                }
            }
        }
        out.push(String::new());
        out.push("How the input was read:".into());
        out.extend(self.inputs.iter().map(|i| format!("{}: {}  →  {}", i.field, i.entered, i.read_as)));
        if !self.notes.is_empty() {
            out.push(String::new());
            out.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        }
        out.join("\n")
    }
}

#[cfg(test)]
mod tests;
