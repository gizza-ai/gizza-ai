//! The point where the derivative is wanted, and decimals without rounding noise.
use crate::ast::Ast;
use crate::parse::{check_name, parse, quote, Names, MAX_CHARS};

pub struct Value {
    /// None: the value belongs to the variable of the derivative.
    pub name: Option<String>,
    pub ast: Ast,
}

const FIELD: &str = "Point";

/// "2", "x = 2, y = pi/6", with a comma, a semicolon or a new line between the values.
pub fn read(text: &str) -> Result<(Vec<Value>, bool), String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{FIELD}: too long. At most {MAX_CHARS} characters are possible."));
    }
    let pieces: Vec<&str> = text.split([',', ';', '\n']).map(str::trim).filter(|p| !p.is_empty()).collect();
    let mut out: Vec<Value> = Vec::new();
    let mut decimals = false;
    for piece in &pieces {
        let (name, value) = match piece.split_once('=') {
            Some((name, value)) => (Some(name.trim().replace('µ', "μ")), value.trim()),
            None => (None, *piece),
        };
        if name.is_none() && pieces.len() > 1 {
            return Err(format!("{FIELD}: {} is not clear, because {} has no name. For several variables, write x = 1, y = 2. Write decimals with a point (1.5) and leave out thousands separators (1500).", quote(text.trim()), quote(piece)));
        }
        if value.contains('=') {
            return Err(format!("{FIELD}: put a comma between the values, such as x = 1, y = 2."));
        }
        if let Some(n) = &name {
            check_name(n, FIELD)?;
            if out.iter().any(|v| v.name.as_ref() == Some(n)) {
                return Err(format!("{FIELD}: {n} has two values."));
            }
        }
        let p = parse(value, &Names::default(), FIELD, true).map_err(|e| if value.is_empty() { format!("{FIELD}: a value is missing, such as x = 2.") } else { e })?;
        let mut letter = None;
        p.ast.visit(&mut |a| {
            if let Ast::Var(v) = a {
                letter = Some(v.to_string());
            }
        });
        if let Some(v) = letter {
            return Err(format!("{FIELD}: {} contains the letter {v}. A value must be a number, such as 2, -1/2 or pi/6.", quote(value)));
        }
        decimals |= p.decimals;
        out.push(Value { name, ast: p.ast });
    }
    Ok((out, decimals))
}

/// At most `digits` significant digits, without zeros at the end.
pub fn rounded(v: f64, digits: usize) -> String {
    let short = round(v, digits);
    let size = short.abs();
    if size != 0.0 && !(1e-6..1e15).contains(&size) { format!("{short:e}") } else { format!("{short}") }
}

pub fn round(v: f64, digits: usize) -> f64 {
    let v: f64 = format!("{v:.*e}", digits.clamp(1, 17) - 1).parse().unwrap_or(v);
    if v == 0.0 { 0.0 } else { v }
}

/// The digits that the rounding error leaves; None if there are fewer than 3.
pub fn certain((v, error): (f64, f64)) -> Option<f64> {
    if v == 0.0 && error == 0.0 {
        return Some(0.0);
    }
    let digits = if error == 0.0 { 12.0 } else { -(error / v.abs()).log10() };
    (digits >= 3.0).then(|| round(v, digits.min(12.0) as usize))
}
