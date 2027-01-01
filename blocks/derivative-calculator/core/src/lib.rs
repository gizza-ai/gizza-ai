//! derivative-calculator core: the symbolic derivative of a formula, simplified, with the rules
//! as steps, higher orders, and the value at a point.
mod ast;
mod derive;
mod ex;
mod parse;
mod point;
mod q;
mod simplify;
#[cfg(test)]
mod tests;

pub use derive::MAX_STEPS;
pub use parse::{FUNCTIONS, MAX_CHARS, MAX_DIGITS, MAX_NESTING};

use ast::{Ast, NoValue};
use derive::{substitute, Walk};
use ex::{attempt, set_spare, spare, Ex, Trouble};
use parse::{check_name, quote, Names};
use serde::Serialize;
use simplify::{present, simplify, Style};
use std::collections::BTreeSet;

pub const MAX_ORDER: u32 = 10;
/// Characters in a result.
pub const MAX_RESULT: usize = 5_000;
/// Work for one derivative before it is simplified.
const FUEL: u64 = 200_000;
/// Work for all shorter forms together. More takes too long in a slow browser or interpreter.
const SPARE: u64 = 250_000;
/// An exact value longer than this is left out; the decimal is easier to use.
const MAX_EXACT: usize = 200;

/// Empty text means the default.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    pub expression: &'a str,
    pub variable: &'a str,
    pub order: u32,
    pub at: &'a str,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct AtPoint {
    /// Such as "x = 2, y = 1"
    pub point: String,
    /// The exact derivative there. None if there is none, or if it is very long.
    pub exact: Option<String>,
    /// Up to 12 significant digits. None if there is no value or if letters are left.
    pub decimal: Option<f64>,
    /// The value of the function itself.
    pub function: Option<f64>,
    /// Why there is no derivative.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Outcome {
    pub derivative: String,
    /// f'(x), f^(4)(x) or ∂f/∂x
    pub notation: String,
    pub read_as: String,
    pub variable: String,
    pub order: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<AtPoint>,
    /// From the first order to the requested one, if that is above 1.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub all_orders: Vec<String>,
    pub steps: Vec<String>,
    pub notes: Vec<String>,
}

fn notation(variable: &str, order: u32, partial: bool) -> String {
    match (partial, order) {
        (true, 1) => format!("∂f/∂{variable}"),
        (true, n) => format!("∂^{n}f/∂{variable}^{n}"),
        (_, 1..=3) => format!("f{}({variable})", "'".repeat(order as usize)),
        (_, n) => format!("f^({n})({variable})"),
    }
}

/// "f(x) = x^2": the names in the brackets and the formula.
fn left_side(text: &str) -> Result<(Vec<String>, String, &str), String> {
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).take(4).collect();
    if ["d/d", "d^", "d²", "∂"].iter().any(|p| compact.starts_with(p)) {
        return Err("Expression: enter only the function itself, without d/dx. Set the variable and the order in their own fields.".into());
    }
    let Some((left, right)) = text.split_once('=') else { return Ok((Vec::new(), String::new(), text)) };
    if right.contains('=') {
        return Err("Expression: only one equals sign is possible, as in f(x) = x^2.".into());
    }
    let left = left.trim();
    let (name, inside) = match left.split_once('(') {
        Some((n, rest)) => (n.trim(), rest.trim().strip_suffix(')')),
        None => (left, Some("")),
    };
    let letters = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_') && s.chars().next().is_some_and(char::is_alphabetic);
    let names: Vec<String> = inside.unwrap_or("?").split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    if !letters(name) || !names.iter().all(|n| letters(n)) {
        return Err(format!("Expression: {} in front of the equals sign is not possible. Enter one function, such as f(x) = x^2 or only x^2. An equation such as x^2 + y^2 = 1 must first be solved for y; implicit differentiation is not supported.", quote(left)));
    }
    for n in &names {
        check_name(n, "Expression")?;
    }
    Ok((names, name.to_string(), right))
}

fn too_big(order: u32, reached: u32) -> String {
    match order {
        1 => format!("Expression: the derivative is too large. Results can have at most {MAX_RESULT} characters, and numbers about 600 digits. Shorten the expression or differentiate its parts separately."),
        _ if reached > 1 => format!("Order: derivative {reached} is too large. Results can have at most {MAX_RESULT} characters, and formulas grow quickly at higher orders. Set the order to {} or less.", reached - 1),
        _ => format!("Expression: already the first derivative is too large. Results can have at most {MAX_RESULT} characters, and numbers about 600 digits. Shorten the expression."),
    }
}

fn list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// The variable of the derivative, and a note if it was chosen.
fn choose(given: &str, header: &[String], used: &BTreeSet<String>, notes: &mut Vec<String>) -> Result<String, String> {
    let others = |v: &str| used.iter().filter(|u| *u != v).cloned().collect::<Vec<_>>();
    let constants = |v: &str| {
        let names = others(v);
        if names.is_empty() { String::new() } else { format!("{} {} treated as constant.", list(&names), if names.len() == 1 { "is" } else { "are" }) }
    };
    if !given.is_empty() {
        if !used.contains(given) {
            let lower = given.to_lowercase();
            if let Some(other) = used.iter().find(|u| u.to_lowercase() == lower) {
                return Err(format!("Variable: {given} is not in the expression, but {other} is. Capital and small letters are different variables; use the same one in both places."));
            }
            notes.push(if used.is_empty() { format!("The expression has no variable, so its derivative with respect to {given} is 0.") } else { format!("{given} is not in the expression, so the derivative with respect to {given} is 0. The expression has {}.", list(&others(given))) });
        } else if !others(given).is_empty() {
            notes.push(constants(given));
        }
        return Ok(given.into());
    }
    if let [only] = header {
        if !used.contains(only) && !used.is_empty() {
            return Err(format!("Variable: the function is given with {only}, but the expression has {}. Set the variable.", list(&others(only))));
        }
        if !others(only).is_empty() {
            notes.push(constants(only));
        }
        return Ok(only.clone());
    }
    let names: Vec<String> = used.iter().cloned().collect();
    match &names[..] {
        [] => {
            notes.push("The expression has no variable, so its derivative is 0.".into());
            Ok("x".into())
        }
        [one] => Ok(one.clone()),
        _ if used.contains("x") => {
            notes.push(format!("No variable was set, so this is the derivative with respect to x. {} Set the variable for another one.", constants("x")));
            Ok("x".into())
        }
        _ => Err(format!("Variable: missing. The expression has {}. Enter the one to differentiate with respect to.", list(&names))),
    }
}

fn exact_or_none(e: &Ex, style: Style) -> Option<String> {
    let text = present(e, style).text();
    (text.chars().count() <= MAX_EXACT).then_some(text)
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    if input.expression.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("Expression: too long. At most {MAX_CHARS} characters are possible."));
    }
    if input.expression.trim().is_empty() {
        return Err("Expression: missing. Enter a function such as x^3 * sin(x).".into());
    }
    if !(1..=MAX_ORDER).contains(&input.order) {
        return Err(format!("Order: must be a whole number from 1 to {MAX_ORDER}."));
    }
    let given = input.variable.trim().replace('µ', "μ");
    if given.contains([',', ';']) || given.split_whitespace().count() > 1 {
        return Err(format!("Variable: {} is more than one. Enter one variable. For a mixed derivative, differentiate with respect to the first one, and then enter that result with the second one.", quote(&given)));
    }
    if !given.is_empty() {
        check_name(&given, "Variable")?;
    }
    let mut notes = Vec::new();
    let (header, function, body) = left_side(input.expression.trim())?;
    let (values, point_decimals) = point::read(input.at)?;
    let mut names = Names(values.iter().filter_map(|v| v.name.clone()).chain(header.iter().cloned()).collect());
    if !given.is_empty() {
        names.0.push(given.clone());
    }
    let parsed = parse::parse(body, &names, "Expression", false)?;
    let mut used = BTreeSet::new();
    parsed.ast.visit(&mut |a| {
        if let Ast::Var(v) = a {
            used.insert(v.to_string());
        }
    });
    if used.contains(&function) {
        return Err(format!("Expression: {function} is on both sides of the equals sign. Implicit differentiation is not supported; solve the equation for {function} first."));
    }
    if header.is_empty() && !matches!(function.as_str(), "" | "y" | "f") {
        notes.push(format!("{function} in front of the equals sign is read as the name of the function."));
    }
    let variable = choose(&given, &header, &used, &mut notes)?;
    for v in values.iter().filter_map(|v| v.name.as_ref()) {
        if !used.contains(v) && *v != variable {
            let lower = v.to_lowercase();
            if let Some(other) = used.iter().find(|u| u.to_lowercase() == lower) {
                return Err(format!("Point: {v} is not in the expression, but {other} is. Capital and small letters are different variables."));
            }
            notes.push(format!("{v} is not in the expression, so its value has no effect."));
        }
    }
    if let Some((a, b)) = used.iter().find_map(|a| used.iter().find(|b| *b > a && b.to_lowercase() == a.to_lowercase()).map(|b| (a, b))) {
        notes.push(format!("{a} and {b} are two different variables."));
    }
    notes.extend(parsed.notes);

    set_spare(SPARE);
    let style = Style { variable: &variable, decimals: parsed.decimals };
    let mut walk = Walk { style, steps: Vec::new(), hidden: 0 };
    let mut current = parsed.ast.clone();
    let mut last = Ex::zero();
    let mut all = Vec::new();
    let mut lower = Vec::new();
    for k in 1..=input.order {
        if input.order > 1 && walk.steps.len() < MAX_STEPS {
            walk.steps.push(format!("Derivative {k}:"));
        }
        let raw = attempt(FUEL, || walk.diff(&current).1).map_err(|t| match t {
            Trouble::TooBig => too_big(input.order, k),
            Trouble::Undefined => "Expression: there is no derivative with real numbers, because the formula divides by zero, or has a power, root or logarithm of a constant for which there is none, such as sqrt(-1) or 0^x.".to_string(),
        })?;
        if k > 1 {
            lower.push(last);
        }
        last = simplify(&raw, style);
        // Every two parts have at least one character, and writing takes time.
        if last.size() > 2 * MAX_RESULT {
            return Err(too_big(input.order, k));
        }
        current = present(&last, style);
        let text = current.text();
        if text.chars().count() > MAX_RESULT {
            return Err(too_big(input.order, k));
        }
        if raw != last && walk.steps.len() < MAX_STEPS {
            walk.steps.push(if text.chars().count() > 400 { "Simplify (too long to show)".into() } else { format!("Simplify: {text}") });
        }
        all.push(text);
        if last.is_zero() {
            all.resize(input.order as usize, "0".into());
            break;
        }
    }
    if spare() == 0 {
        notes.push("The result is correct, but it may not be in its shortest form.".into());
    }
    if walk.hidden > 0 {
        notes.push(format!("{} more steps are not shown.", walk.hidden));
    }
    let mut steps = walk.steps;
    if steps.is_empty() || (steps.len() == 1 && steps[0].starts_with("Derivative 1")) {
        steps.push(if last.is_zero() { "Constant rule: the derivative of a constant is 0.".into() } else { format!("The derivative of {variable} is 1.") });
    }

    let mut at = None;
    if !values.is_empty() {
        let point: Vec<(String, Ast)> = values.into_iter().map(|v| (v.name.unwrap_or_else(|| variable.clone()), v.ast)).collect();
        let style = Style { variable: &variable, decimals: parsed.decimals || point_decimals };
        at = Some(at_point(&parsed.ast, &lower, &last, &point, &variable, style, &mut notes)?);
        if parsed.ast.calls(ast::F::takes_angle) {
            notes.push("Angles are in radians.".into());
        }
        if attempt(FUEL, || derive::has_odd_root(&parsed.ast.to_ex())) == Ok(true) {
            notes.push("A root with an odd number, such as x^(1/3), is the real root, also for negative numbers. Some programs use a complex root there.".into());
        }
    }
    let partial = used.iter().any(|u| *u != variable);
    Ok(Outcome {
        derivative: all.last().cloned().unwrap_or_default(),
        notation: notation(&variable, input.order, partial),
        read_as: parsed.ast.text(),
        variable: variable.clone(),
        order: input.order,
        at,
        all_orders: if input.order > 1 { all } else { Vec::new() },
        steps,
        notes,
    })
}

fn at_point(f: &Ast, lower: &[Ex], derivative: &Ex, point: &[(String, Ast)], variable: &str, style: Style, notes: &mut Vec<String>) -> Result<AtPoint, String> {
    let mut numbers = Vec::new();
    for (name, a) in point {
        match a.value(&|_| None) {
            Ok(v) => numbers.push((name.clone(), v)),
            Err(NoValue::Undefined(why)) => return Err(format!("Point: the value of {name} is not a real number: {why}.")),
            Err(NoValue::Range) => return Err(format!("Point: the value of {name} is too large or too small.")),
        }
    }
    let exact: Vec<(String, Ex)> = attempt(FUEL, || point.iter().map(|(n, a)| (n.clone(), a.to_ex())).collect()).map_err(|_| "Point: the value is too long.".to_string())?;
    let shown = exact.iter().map(|(n, e)| format!("{n} = {}", present(e, style).text())).collect::<Vec<_>>().join(", ");
    let mut out = AtPoint { point: shown.clone(), exact: None, decimal: None, function: None, problem: None };
    let look = |shift: f64| {
        let numbers = &numbers;
        move |name: &str| numbers.iter().find(|(n, _)| n == name).map(|(n, (v, e))| if n == variable && shift != 0.0 { (v + shift * v.abs().max(1.0), *e) } else { (*v, *e) })
    };
    let mut free = Vec::new();
    let mut one_side = None;
    f.visit(&mut |a| {
        if let Ast::Var(v) = a {
            if !point.iter().any(|(n, _)| **n == **v) && !free.contains(&v.to_string()) {
                free.push(v.to_string());
            }
        }
    });
    free.sort();
    if !free.is_empty() {
        notes.push(format!("{} {} no value, so the result at the point still contains {}.", list(&free), if free.len() == 1 { "has" } else { "have" }, if free.len() == 1 { "it" } else { "them" }));
    } else {
        match f.value(&look(0.0)) {
            Ok(v) => {
                // The exact value is better for sin(pi).
                let e = attempt(FUEL, || substitute(&f.to_ex(), &exact)).ok().and_then(|e| present(&e, style).value(&look(0.0)).ok());
                out.function = point::certain(e.filter(|e| e.1 < v.1).unwrap_or(v));
            }
            Err(NoValue::Undefined(why)) => {
                out.problem = Some(format!("The function has no real value at {shown}, so it has no derivative there: {why}."));
                return Ok(out);
            }
            Err(NoValue::Range) => {}
        }
        let side = |s: f64| matches!(f.value(&look(s)), Err(NoValue::Undefined(_)));
        match (side(-1e-6), side(1e-6)) {
            (true, true) => {
                out.problem = Some(format!("The function has a real value only at {shown} and not next to it, so it has no derivative there."));
                return Ok(out);
            }
            (true, false) => one_side = Some(format!("The function has no real value just below this {variable}, so the value is the derivative from above.")),
            (false, true) => one_side = Some(format!("The function has no real value just above this {variable}, so the value is the derivative from below.")),
            _ => {}
        }
    }
    let no_value = |why: &str| {
        format!("The derivative has no value at {shown}: {why}. The graph may have a corner, a jump or a vertical tangent there; if the formula gives 0/0, only a limit can tell.")
    };
    // The second derivative of abs(x) is 0 as a formula, but at 0 there is not even a first one.
    for (k, d) in lower.iter().enumerate() {
        let why = match attempt(FUEL, || substitute(d, &exact)) {
            Ok(e) => match present(&simplify(&e, style), style).value(&look(0.0)) {
                Err(NoValue::Undefined(why)) if free.is_empty() || !why.ends_with("has no value") => why,
                _ => continue,
            },
            Err(Trouble::Undefined) => "its formula divides by zero, or has a root or logarithm of a number for which there is none".into(),
            Err(Trouble::TooBig) => continue,
        };
        out.problem = Some(format!("Derivative {} has no value at {shown}, so the higher ones have none there either: {why}. If the formula gives 0/0, only a limit can tell.", k + 1));
        return Ok(out);
    }
    let formula = present(derivative, style);
    let value = match attempt(FUEL, || substitute(derivative, &exact)) {
        Ok(e) => {
            let e = simplify(&e, style);
            out.exact = exact_or_none(&e, style);
            // The original formula can lose fewer digits than the exact value.
            let a = present(&e, style).value(&look(0.0));
            match (a, formula.value(&look(0.0))) {
                (Ok(a), Ok(b)) => Ok(if a.1 <= b.1 { a } else { b }),
                (a, _) => a,
            }
        }
        Err(Trouble::Undefined) => Err(NoValue::Undefined("its formula divides by zero, or has a root or logarithm of a number for which there is none".into())),
        Err(Trouble::TooBig) => formula.value(&look(0.0)),
    };
    match value {
        Ok(v) if free.is_empty() => {
            out.decimal = point::certain(v);
            if out.decimal.is_none() {
                notes.push(if v.0.abs() <= v.1 && v.1 < 1e-9 { "The value is 0 or too close to 0 to tell in a calculation with 16 digits.".into() } else { "No decimal is given, because too many digits cancel in a calculation with 16 digits. Use the exact value.".into() });
            }
        }
        Err(NoValue::Undefined(why)) if free.is_empty() || !why.ends_with("has no value") => {
            out.exact = None;
            out.problem = Some(no_value(&why));
        }
        Err(NoValue::Range) if free.is_empty() => notes.push("No decimal is given, because the value is too large or too small for a calculation with floating-point numbers.".into()),
        _ => {}
    }
    notes.extend(one_side.filter(|_| out.problem.is_none()));
    Ok(out)
}

impl Outcome {
    /// The text on the page.
    pub fn report(&self) -> String {
        let mut out = vec![format!("{} = {}", self.notation, self.derivative)];
        if let Some(p) = &self.at {
            out.push(String::new());
            if let Some(why) = &p.problem {
                out.push(why.clone());
            } else {
                let decimal = p.decimal.map(|v| point::rounded(v, 12));
                let value = match (&p.exact, decimal) {
                    (Some(e), Some(d)) if *e == d => e.clone(),
                    (Some(e), Some(d)) => format!("{e} ≈ {d}"),
                    (Some(e), None) => e.clone(),
                    (None, Some(d)) => format!("≈ {d}"),
                    (None, None) => "no value could be calculated, see the notes".into(),
                };
                out.push(format!("At {}: {value}", p.point));
            }
            if let Some(v) = p.function {
                out.push(format!("The function there: {}", point::rounded(v, 12)));
            }
        }
        out.push(format!("\nRead as: f = {}, with respect to {}", self.read_as, self.variable));
        if !self.all_orders.is_empty() {
            out.push("\nAll orders".into());
            out.extend(self.all_orders.iter().enumerate().map(|(i, d)| format!("{}. {d}", i + 1)));
        }
        out.push("\nSteps".into());
        let mut n = 0;
        for s in &self.steps {
            if s.starts_with("Derivative ") && s.ends_with(':') && s.len() < 16 {
                out.push(s.clone());
                n = 0;
            } else {
                n += 1;
                out.push(format!("{n}. {s}"));
            }
        }
        if !self.notes.is_empty() {
            out.push("\nNotes".into());
            out.extend(self.notes.iter().map(|n| format!("- {n}")));
        }
        out.join("\n")
    }
}
