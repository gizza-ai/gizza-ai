//! Calculations with units: an expression such as "5 km + 3 mi in m" becomes a tree, every value
//! carries its dimension, and the result is converted. Nothing ambiguous is decided silently:
//! the input is refused, or a note says which reading was used.
mod ball;
mod eval;
mod lex;
mod num;
mod parse;
mod report;
mod units;

#[cfg(test)]
mod tests;

pub use num::MAX_DIGITS;
pub use report::report;

use eval::{describe, from_kelvin, hint, only_time, quantity, to_kelvin, units_of, Context, Heat, Parts, Value};
use lex::{lex, Tok, Token};
use num::Num;
use parse::{parse, Node};
use serde::Serialize;
use units::{Dims, Measures, Scale, ANGLE, LENGTH, LIGHT, MASS, NO_DIMS, WHOLE};

pub const MAX_CHARS: usize = 2000;
pub const MAX_TARGET_CHARS: usize = 200;
pub const MEASURES: [&str; 2] = ["us", "imperial"];
/// How many places where "in" could start the conversion are tried.
const MAX_SPLITS: usize = 6;

pub struct Request<'a> {
    pub expression: &'a str,
    /// Target unit, if it is not part of the expression.
    pub to: &'a str,
    /// "us", "imperial", or empty for "us".
    pub measures: &'a str,
    /// Significant digits; None for automatic.
    pub digits: Option<u32>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct UnitInfo {
    pub symbol: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    pub equals: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Solution {
    /// Number and unit, such as "9828.032 m".
    pub result: String,
    /// The number alone; null for results in several units and beyond the range of f64.
    pub value: Option<f64>,
    pub unit: String,
    /// Whether `result` is exact rather than rounded.
    pub exact: bool,
    pub read_as: String,
    pub quantity: String,
    /// The result in SI units, if that is not what `result` shows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub si: Option<String>,
    pub units: Vec<UnitInfo>,
    pub notes: Vec<String>,
}

/// An error, and how far the calculation came: the furthest one explains the input best.
struct Failure(u8, String);

struct Job<'a> {
    left: &'a [Token],
    right: Option<&'a [Token]>,
    digits: Option<u32>,
    notes: Vec<String>,
    /// Whether an error in this reading explains less than the one of the reading before it.
    unlikely: bool,
}

const ONE_CONVERSION: &str = "only one conversion is possible: leave out all but the last unit after “in” or “to”. If an “in” is the inch in a product, write “*” before it";

pub fn solve(request: &Request) -> Result<Solution, String> {
    ball::forget();
    let (expression, to) = (request.expression.trim(), request.to.trim());
    if expression.is_empty() {
        return Err("enter an expression with units, such as 5 km + 3 mi in m".into());
    }
    let length = expression.chars().count();
    if length > MAX_CHARS {
        return Err(format!("the expression has {length} characters, and the limit is {MAX_CHARS}"));
    }
    if to.chars().count() > MAX_TARGET_CHARS {
        return Err(format!("the target unit has more than {MAX_TARGET_CHARS} characters"));
    }
    if request.digits.is_some_and(|d| !(1..=MAX_DIGITS).contains(&d)) {
        return Err(format!("digits must be a whole number from 1 to {MAX_DIGITS}"));
    }
    let measures = match request.measures.trim() {
        "" | "us" => Measures::Us,
        "imperial" => Measures::Imperial,
        other => return Err(format!("measures must be us or imperial, not {}", lex::quote(other))),
    };
    let input = lex(expression, measures)?;
    let tokens = input.tokens.as_slice();
    let digits = request.digits;

    let targets: Vec<usize> = (0..tokens.len()).filter(|&i| matches!(tokens[i].tok, Tok::To)).collect();
    if targets.len() > 1 {
        return Err(ONE_CONVERSION.into());
    }
    if !to.is_empty() {
        let twice = "the expression already has a target unit: leave out the separate one";
        if !targets.is_empty() {
            return Err(twice.into());
        }
        let mut target = lex(to, measures).map_err(|e| format!("target unit: {e}"))?;
        // "in m" and "to m" are fine as well.
        if target.tokens.len() > 1 && matches!(target.tokens[0].tok, Tok::In | Tok::To) && !matches!(target.tokens[1].tok, Tok::Op(_) | Tok::Per | Tok::Sup(_)) {
            target.tokens.remove(0);
        }
        if splits(tokens, &input.notes, digits).iter().any(|job| run(job).is_ok()) {
            return Err(twice.into());
        }
        let notes = input.notes.iter().chain(&target.notes).cloned().collect();
        let chain = conversions(tokens) > 0;
        return run(&Job { left: tokens, right: Some(&target.tokens), digits, notes, unlikely: false }).map_err(|f| if chain { twice.into() } else { f.1 });
    }
    if let Some(&at) = targets.first() {
        let (left, right) = (&tokens[..at], &tokens[at + 1..]);
        if right.is_empty() {
            return Err("the target unit after “to” is missing".into());
        }
        let chain = conversions(left) + conversions(right) > 0;
        return run(&Job { left, right: Some(right), digits, notes: input.notes, unlikely: false }).map_err(|f| if chain { ONE_CONVERSION.into() } else { f.1 });
    }

    if let [Token { tok: Tok::In, .. }, Token { tok: Tok::Unit(..), .. }, ..] = tokens {
        return Err("the value before “in” is missing, as in “5 ft in m”".into());
    }
    let jobs = splits(tokens, &input.notes, digits);
    if jobs.is_empty() {
        if let Some(i) = (1..tokens.len()).find(|&i| matches!(tokens[i].tok, Tok::In) && after_unit(&tokens[i - 1].tok)) {
            let end = i + 1 == tokens.len();
            return Err(if end {
                "the unit after “in” is missing. If “in” is the inch in a product, write “*” before it, as in lbf*in".into()
            } else {
                "“in” inside an expression is the inch: write “*” before it to multiply, and put a conversion at the end".into()
            });
        }
        return run(&Job { left: tokens, right: None, digits, notes: input.notes, unlikely: false }).map_err(|f| f.1);
    }
    let mut done: Vec<Solution> = Vec::new();
    let mut failed = Failure(0, String::new());
    for job in &jobs {
        match run(job) {
            Ok(solution) if done.contains(&solution) => {}
            Ok(solution) => done.push(solution),
            Err(failure) if failure.0 > failed.0 || failure.0 == failed.0 && !job.unlikely => failed = failure,
            Err(_) => {}
        }
    }
    match done.len() {
        0 if conversions(tokens) > 1 => Err(ONE_CONVERSION.into()),
        0 => Err(failed.1),
        1 => Ok(done.remove(0)),
        _ => {
            let readings: Vec<String> = done.iter().map(|s| format!("“{}”", s.read_as)).collect();
            Err(format!("“in” is unclear here: {}. Write “to” for the conversion", readings.join(" or ")))
        }
    }
}

fn after_unit(tok: &Tok) -> bool {
    tok.is_unit() || matches!(tok, Tok::Op(')') | Tok::Sup(_))
}

/// How many times “in” stands where only a conversion makes sense: 5 km in m, 5 in in m, 5 in cm.
fn conversions(tokens: &[Token]) -> usize {
    let is_in = |i: usize| tokens.get(i).is_some_and(|t| matches!(t.tok, Tok::In));
    let target = |i: usize| tokens.get(i).is_some_and(|t| matches!(t.tok, Tok::Unit(..) | Tok::Si));
    let value = |i: usize| after_unit(&tokens[i].tok) || matches!(tokens[i].tok, Tok::Num { .. } | Tok::Pi);
    // The last “in” of 5 in in m.
    (1..tokens.len()).filter(|&i| is_in(i) && target(i + 1) && value(i - 1)).count()
}

/// The ways to read one "in" as the sign for a conversion.
fn splits<'a>(tokens: &'a [Token], notes: &[String], digits: Option<u32>) -> Vec<Job<'a>> {
    let mut jobs = Vec::new();
    let mut depth = 0;
    for (i, token) in tokens.iter().enumerate() {
        match token.tok {
            Tok::Op('(') => depth += 1,
            Tok::Op(')') => depth -= 1,
            Tok::In if depth == 0 && i > 0 => {}
            _ => continue,
        }
        if !matches!(token.tok, Tok::In) {
            continue;
        }
        let (Some(next), before) = (tokens.get(i + 1), &tokens[i - 1].tok) else { continue };
        let unit = next.tok.is_unit() || matches!(next.tok, Tok::Si);
        let number = matches!(before, Tok::Num { .. } | Tok::Pi);
        // m^2 in ft^2: the 2 is an exponent, not an amount.
        let power = i > 1 && matches!(tokens[i - 2].tok, Tok::Op('^')) || i > 2 && matches!(tokens[i - 3].tok, Tok::Op('^')) && matches!(tokens[i - 2].tok, Tok::Op('-'));
        let starts = unit || matches!(next.tok, Tok::Num { .. } | Tok::Op('('));
        if !(after_unit(before) && starts || number && (unit || power && starts)) {
            continue;
        }
        let mut plain = notes.to_vec();
        if number && !power {
            plain.push("“in” was read as the sign for a conversion, not as inches".into());
        }
        jobs.push(Job { left: &tokens[..i], right: Some(&tokens[i + 1..]), digits, notes: plain, unlikely: false });
        if number && !power && unit {
            // 5 in cm: the word is needed as the inch.
            let mut notes = notes.to_vec();
            notes.push("“in” was read as inches, and the unit after it as the target".into());
            let unlikely = matches!(before, Tok::Pi) || tokens[..i].iter().any(|t| t.tok.is_unit());
            jobs.push(Job { left: &tokens[..=i], right: Some(&tokens[i + 1..]), digits, notes, unlikely });
        }
    }
    let extra = jobs.len().saturating_sub(MAX_SPLITS);
    jobs.split_off(extra)
}

fn run(job: &Job) -> Result<Solution, Failure> {
    let stage = |n: u8| move |e: String| Failure(n, e);
    let (left, left_notes) = parse(job.left).map_err(stage(1))?;
    let (right, right_notes) = match job.right {
        Some(tokens) => {
            let (node, notes) = parse(tokens).map_err(stage(1))?;
            (Some(node), notes)
        }
        None => (None, Vec::new()),
    };
    let mut context = Context::default();
    for note in job.notes.iter().chain(&left_notes).chain(&right_notes) {
        context.note(note.clone());
    }
    let value = context.eval(&left).map_err(stage(2))?;
    let shown = finish(&mut context, &left, value, right.as_ref(), job.digits).map_err(|mut e| {
        // The reading of a fraction may be the reason that the units do not match.
        if let Some(note) = left_notes.iter().find(|n| n.contains("below the line")) {
            e = format!("{e}. {note}");
        }
        Failure(3, e)
    })?;
    let read_as = match &right {
        Some(target) => {
            let text = left.show();
            let sum = matches!(left, Node::Sum(_) | Node::Mixed(_));
            format!("{} → {}", if sum { format!("({text})") } else { text }, target.compact())
        }
        None => left.show(),
    };
    let mut nodes = vec![&left];
    nodes.extend(right.as_ref());
    let mut units = Vec::new();
    for unit in units_of(&nodes) {
        units.push(UnitInfo { symbol: unit.symbol(), name: unit.name(), equals: context.explain(unit).map_err(stage(3))? });
    }
    let measured = units_of(&nodes).iter().any(|u| u.is("Da"));
    Ok(Solution {
        si: shown.si.filter(|s| *s != shown.result),
        result: shown.result,
        value: shown.value,
        unit: shown.unit,
        exact: shown.exact && !measured,
        read_as,
        quantity: shown.quantity,
        units,
        notes: context.notes,
    })
}

struct Shown {
    result: String,
    value: Option<f64>,
    unit: String,
    exact: bool,
    quantity: String,
    si: Option<String>,
}

fn show(number: &Num, unit: &str, digits: Option<u32>) -> (String, bool) {
    let (text, exact) = number.show(digits);
    let gap = match unit.chars().next() {
        None => "",
        // 50 × 100 m
        Some(c) if c.is_ascii_digit() => " × ",
        Some(_) => " ",
    };
    (format!("{text}{gap}{unit}"), exact)
}

fn finish(context: &mut Context, left: &Node, value: Value, right: Option<&Node>, digits: Option<u32>) -> Result<Shown, String> {
    if let Heat::Bare(_) = value.heat {
        return Err(format!("write a number before {}, as in 20 {0}", left.show()));
    }
    let mut dims = value.dims;
    let kelvin = match &value.heat {
        Heat::Reading(scale, reading) => Some(to_kelvin(*scale, reading)?),
        _ => None,
    };
    let mut comparable = true;
    let base = kelvin.clone().unwrap_or_else(|| value.num.clone());
    let (number, unit) = match right {
        None => match &value.heat {
            Heat::Reading(scale, reading) => (reading.clone(), scale_symbol(*scale).to_string()),
            _ => {
                let (unit, size, shown) = context.natural(&value)?;
                dims = shown;
                if unit == "J" && torque(context, &value.parts)? {
                    context.note("a force times a length can be an energy (J) or a torque (N·m); 1 J = 1 N·m");
                }
                (value.num.div(&size)?, unit)
            }
        },
        Some(Node::Si) => (base.clone(), context.si_unit(&dims, None)?),
        Some(Node::Sum(list)) => return several(context, left, &value, list, digits),
        Some(target) => {
            if !target.has_unit() {
                return Err(format!("the target {} is not a unit", lex::quote(&target.show())));
            }
            if let Node::Chain(list) = target {
                if list[1..].iter().any(|(_, n)| !n.has_unit()) {
                    return Err(format!("the target {} contains a calculation: put it before the conversion, with brackets if needed", lex::quote(&target.show())));
                }
            }
            let converted = convert(context, left, &value, kelvin, target)?;
            (dims, comparable) = (converted.dims, converted.comparable);
            (converted.num, target.compact())
        }
    };
    if number.is_rounded_zero() {
        context.note("the terms cancel: the result is 0, or closer to 0 than 1e-308");
    }
    let (result, exact) = show(&number, &unit, digits);
    let si = context.si_unit(&dims, None)?;
    Ok(Shown {
        value: number.rounded(digits.or(Some(15)).map(|d| d.min(17))).to_f64(),
        result,
        unit,
        exact,
        quantity: describe(&dims),
        si: comparable.then(|| show(&base, &si, digits).0),
    })
}

struct Converted {
    num: Num,
    dims: Dims,
    /// False if the result is not the same amount: a reciprocal, or turns counted as cycles.
    comparable: bool,
}

fn scale_symbol(scale: Scale) -> &'static str {
    match scale {
        Scale::C => "°C",
        Scale::F => "°F",
    }
}

fn torque(context: &mut Context, parts: &Parts) -> Result<bool, String> {
    let mut kinds = Vec::new();
    for (unit, power) in parts {
        kinds.push((quantity(&context.size(*unit)?.1), *power));
    }
    Ok(kinds.len() == 2 && kinds.contains(&(Some("force"), WHOLE)) && kinds.contains(&(Some("length"), WHOLE)))
}

fn is_delta(parts: &Parts) -> bool {
    parts.iter().any(|(u, _)| u.is("delta_degC") || u.is("delta_degF"))
}

fn convert(context: &mut Context, left: &Node, value: &Value, kelvin: Option<Num>, target: &Node) -> Result<Converted, String> {
    let to = context.eval(target)?;
    let name = target.compact();
    let same = |num: Num| Converted { num, dims: to.dims, comparable: true };
    let other = |num: Num| Converted { num, dims: to.dims, comparable: false };
    let mismatch = |note: &str| {
        let from = left.show();
        let from = if from.chars().count() > 60 { "the result".into() } else { from };
        let mut text = format!("cannot convert {from} ({}) to {name} ({})", describe(&value.dims), describe(&to.dims));
        if !note.is_empty() {
            text.push_str(&format!(": {note}"));
        } else if let Some(hint) = hint(&value.dims, &to.dims, &units_of(&[left, target])) {
            text.push_str(&format!(": {hint}"));
        }
        text
    };
    match &to.heat {
        Heat::Reading(..) => return Err(format!("the target must be a temperature scale without a number, not {name}")),
        Heat::Bare(scale) => {
            if !eval::is_temperature(&value.dims) {
                return Err(mismatch(""));
            }
            if is_delta(&value.parts) && kelvin.is_none() && !units_of(&[left]).iter().any(|u| u.is("K")) {
                return Err(mismatch("this is a temperature difference; write delta_degC, delta_degF or K as the target"));
            }
            if kelvin.is_none() {
                context.note("the value was read as a temperature; if it is a difference, write delta_degC or delta_degF as the target");
            }
            return from_kelvin(*scale, &kelvin.unwrap_or_else(|| value.num.clone())).map(same);
        }
        Heat::None => {}
    }
    if to.num.is_zero() || to.num.is_negative() {
        return Err(format!("the target {name} must be larger than 0"));
    }
    if let Some(kelvin) = kelvin {
        if to.dims != value.dims {
            return Err(mismatch(""));
        }
        if is_delta(&to.parts) {
            return Err(mismatch("the first is a temperature, the second a temperature difference"));
        }
        return kelvin.div(&to.num).map(same);
    }
    let plain = value.num.div(&to.num)?;
    if value.dims == to.dims {
        kinds(context, left, target);
        return Ok(same(plain));
    }
    if value.dims[..ANGLE] == to.dims[..ANGLE] && value.dims[LIGHT] == 0 {
        let pi = left.any(&|n| matches!(n, Node::Pi));
        return angle(context, value, &to, plain, pi, &units_of(&[if value.dims[ANGLE] != 0 { target } else { left }]), &mismatch);
    }
    // Fuel: mi/gal is a distance per volume, L/100 km a volume per distance.
    let mut volume = NO_DIMS;
    volume[LENGTH] = 2 * WHOLE;
    let mut distance = NO_DIMS;
    distance[LENGTH] = -2 * WHOLE;
    if (value.dims, to.dims) == (volume, distance) || (value.dims, to.dims) == (distance, volume) {
        if fuel(context, &value.parts)? && fuel(context, &to.parts)? {
            context.note("fuel consumption is the reciprocal of distance per volume, so 1 was divided by the value");
            return value.num.mul(&to.num)?.inverse().map(other);
        }
    }
    Err(mismatch(""))
}

/// Both a volume and a distance, as in mpg and L/100 km.
fn fuel(context: &mut Context, parts: &Parts) -> Result<bool, String> {
    let (mut volume, mut length) = (false, false);
    for (unit, _) in context.split(parts)? {
        let kind = quantity(&context.size(unit)?.1);
        volume |= kind == Some("volume");
        length |= kind == Some("length");
    }
    Ok(volume && length)
}

/// The radian counts as 1, but turns per second and hertz need care. `still` are the units on the
/// side without an angle.
fn angle(context: &mut Context, value: &Value, to: &Value, plain: Num, pi: bool, still: &[units::Unit], mismatch: &dyn Fn(&str) -> String) -> Result<Converted, String> {
    let turning = if value.dims[ANGLE] != 0 { value } else { to };
    // 50 Hz and 300/min count cycles. In (10 m/s) / (2 m) the metres cancel, and that is an angle.
    let counts = still.iter().all(|u| context.size(*u).is_ok_and(|(_, d)| only_time(&d)));
    let same = Converted { num: plain.clone(), dims: to.dims, comparable: true };
    let others: Dims = {
        let mut dims = value.dims;
        dims[ANGLE] = 0;
        dims
    };
    if others != NO_DIMS && only_time(&others) && counts {
        let mut turns = true;
        for (unit, _) in context.split(&turning.parts)? {
            turns &= context.size(unit)?.1[ANGLE] == 0 || unit.is("turn");
        }
        if pi && value.dims[ANGLE] == 0 {
            return Err(mismatch("the angle needs its unit: write “rad” after the number, as in 2 pi rad"));
        }
        if !turns || turning.dims[ANGLE] != WHOLE {
            return Err(mismatch("a frequency counts cycles and an angular speed counts angle. One cycle is one turn, so multiply a frequency by 1 turn, or divide an angular speed by 1 turn"));
        }
        context.note("one turn was counted as one cycle");
        let circle = Num::ratio(2, 1, 1);
        let num = if value.dims[ANGLE] != 0 { plain.div(&circle) } else { plain.mul(&circle) };
        return Ok(Converted { num: num?, dims: to.dims, comparable: false });
    }
    if others == NO_DIMS && value.dims[ANGLE] != 0 && to.dims == NO_DIMS || others == NO_DIMS && to.dims[ANGLE] == WHOLE {
        context.note("the radian counts as 1, so a plain number is an angle in radians");
        return Ok(same);
    }
    if value.dims[LENGTH] == 0 && value.dims[MASS] == 0 && !only_time(&others) || others == NO_DIMS {
        return Err(mismatch(""));
    }
    context.note("the radian counts as 1");
    Ok(same)
}

/// Units with the same dimension that measure different things.
fn kinds(context: &mut Context, left: &Node, target: &Node) {
    let (from, to) = (units_of(&[left]), units_of(&[target]));
    for (a, b, text) in [
        ("Gy", "Sv", "Gy and Sv are both J/kg, but the equivalent dose in Sv is the absorbed dose times a radiation weighting factor; this factor was taken as 1"),
        ("Hz", "Bq", "Hz and Bq are both 1/s, but Bq is for radioactive decays and Hz for periodic events"),
    ] {
        let has = |list: &[units::Unit], s: &str| list.iter().any(|u| u.is(s));
        if has(&from, a) && has(&to, b) || has(&from, b) && has(&to, a) {
            context.note(text);
        }
    }
}

/// A result in several units: 1.75 m in ft + in.
fn several(context: &mut Context, left: &Node, value: &Value, list: &[(bool, Node)], digits: Option<u32>) -> Result<Shown, String> {
    let advice = "a target with several units looks like “ft + in” or “h + min + s”, from large to small";
    let mut sizes: Vec<(Num, String)> = Vec::new();
    for (minus, node) in list {
        let size = context.eval(node)?;
        if *minus || !node.has_unit() || node.has_number() || !size.heat.is_none() || !value.heat.is_none() {
            return Err(advice.into());
        }
        if size.dims != value.dims {
            return Err(format!("cannot convert {} ({}) to {} ({})", left.show(), describe(&value.dims), node.compact(), describe(&size.dims)));
        }
        if sizes.last().is_some_and(|(s, _)| s.sub(&size.num).map_or(true, |d| d.is_negative() || d.is_zero())) {
            return Err(advice.into());
        }
        sizes.push((size.num, node.compact()));
    }
    let count = sizes.len();
    let mut rest = value.num.abs();
    let mut wholes: Vec<Num> = Vec::new();
    for (size, _) in &sizes[..count - 1] {
        let whole = rest.div(size)?.whole_part()?;
        rest = rest.sub(&whole.mul(size)?)?;
        if rest.is_negative() {
            rest = Num::int(0);
        }
        wholes.push(whole);
    }
    let mut last = rest.div(&sizes[count - 1].0)?;
    let (mut exact, mut text) = (last.show(digits).1, last.show(digits).0);
    // 5 ft 11.99999 in must not become 5 ft 12 in.
    for i in (0..count - 1).rev() {
        let filled = if i == count - 2 { last.rounded(digits).mul(&sizes[count - 1].0)? } else { wholes[i + 1].mul(&sizes[i + 1].0)? };
        if filled.sub(&sizes[i].0)?.is_negative() {
            break;
        }
        wholes[i] = wholes[i].add(&Num::int(1))?;
        if i == count - 2 {
            last = Num::int(0);
            (text, exact) = ("0".into(), false);
        } else {
            wholes[i + 1] = Num::int(0);
        }
    }
    let mut parts: Vec<String> = wholes.iter().zip(&sizes).map(|(n, (_, unit))| format!("{} {unit}", n.show(None).0)).collect();
    parts.push(format!("{text} {}", sizes[count - 1].1));
    let nothing = wholes.iter().all(Num::is_zero) && last.is_zero();
    let sign = if value.num.is_negative() && !nothing { "-" } else { "" };
    let joined = parts.join(" ");
    let si = context.si_unit(&value.dims, None)?;
    Ok(Shown {
        result: if sign.is_empty() { joined } else { format!("-({joined})") },
        value: None,
        unit: sizes.into_iter().map(|(_, u)| u).collect::<Vec<_>>().join(" + "),
        exact,
        quantity: describe(&value.dims),
        si: Some(show(&value.num, &si, digits).0),
    })
}
