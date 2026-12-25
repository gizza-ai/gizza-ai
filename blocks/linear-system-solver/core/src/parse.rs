//! Finds out how a system was written: equations, [A | b], or A and b.
use crate::latex::{self, Latex};
use crate::matrix::{self, Grid};
use crate::{equations, System, MAX_CHARS, MAX_SIZE};
use num_rational::BigRational as Q;

const EXAMPLE: &str = "Write one equation per line, such as 2x + y = 5, or the matrix A with one row per line and b in its own field.";
const SEPARATE_B: &str = "Enter b in its own field, or put a bar before the last column, such as 2 1 | 5.";

pub fn parse(system: &str, b: Option<&str>) -> Result<System, String> {
    for (name, text) in [("system", system), ("b", b.unwrap_or(""))] {
        if text.chars().count() > MAX_CHARS {
            return Err(format!("{name} is longer than {MAX_CHARS} characters."));
        }
    }
    let system = normalize(system)?;
    let system = system.trim();
    let b = normalize(b.unwrap_or(""))?;
    let b = Some(b.trim()).filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case("none"));
    if system.is_empty() {
        return Err(format!("Enter a system of linear equations. {EXAMPLE}"));
    }
    if latex::is_latex(system) {
        return match latex::read(system)? {
            Latex::Equations(text) => from_equations(&text, b),
            Latex::Matrices(list) => from_matrices(&list, b),
        };
    }
    if let Some(list) = assignments(system) {
        let mut texts: Vec<String> = list.iter().map(|(_, t)| t.clone()).collect();
        if list.len() == 2 && list[0].0.eq_ignore_ascii_case("b") {
            texts.swap(0, 1);
        }
        return from_matrices(&texts, b);
    }
    if system.contains(['=', '<', '>', '≤', '≥', '≠']) {
        return from_equations(system, b);
    }
    let system = matrix::unwrap(system);
    if b.is_none() && system.chars().any(|c| c.is_alphabetic() && !matches!(c, 'e' | 'E')) && !system.contains(['[', '|']) {
        return Err(format!("There is no equals sign. {EXAMPLE}"));
    }
    from_matrices(&[system], b)
}

/// Replace typographic signs with plain ones.
fn normalize(input: &str) -> Result<String, String> {
    let c: Vec<char> = input.chars().collect();
    let mut out = String::new();
    // Inside x_{12}
    let mut subscript = false;
    for (i, &ch) in c.iter().enumerate() {
        match ch {
            '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' => out.push('-'),
            '⁄' | '∕' | '÷' => out.push('/'),
            '×' | '·' | '⋅' | '∙' | '•' => out.push('*'),
            '₀'..='₉' => out.push(char::from(b'0' + (ch as u32 - '₀' as u32) as u8)),
            '\u{feff}' | '\u{200b}' | '\u{2061}' | '\u{2062}' => {}
            '\r' if c.get(i + 1) == Some(&'\n') => {}
            '\r' => out.push('\n'),
            '{' if i > 0 && c[i - 1] == '_' => subscript = true,
            '}' if subscript => subscript = false,
            // Spaces that are also used inside numbers: 1 500.
            '\u{a0}' | '\u{202f}' | '\u{2009}' => {
                let digits = c[i + 1..].iter().take_while(|d| d.is_ascii_digit()).count();
                if i > 0 && c[i - 1].is_ascii_digit() && digits == 3 {
                    let around: String = c[i - 1..i + 4].iter().collect();
                    return Err(format!("The fixed space in \"{around}\" could separate two numbers or belong to one. Leave out thousands separators."));
                }
                out.push(' ');
            }
            _ => out.push(ch),
        }
    }
    if !out.contains("\\begin") && !out.contains("\\\\") && !out.contains("\\n") {
        return Ok(out);
    }
    // A line break that arrived as the two characters \ and n.
    Ok(if latex::is_latex(&out) { out } else { out.replace("\\n", "\n") })
}

/// `A = [2 1; 1 3]; b = [5; 10]` as names and values. None if it is anything else.
fn assignments(text: &str) -> Option<Vec<(String, String)>> {
    let mut rest = text;
    let mut out = vec![];
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, ';' | ','));
        if rest.is_empty() {
            return Some(out).filter(|o| !o.is_empty());
        }
        let (name, value) = rest.split_once('=')?;
        let (name, value) = (name.trim(), value.trim_start());
        let named = name.chars().next().is_some_and(char::is_alphabetic) && name.chars().all(|c| c.is_alphanumeric() || c == '_');
        let start = value.find(['[', '{', '('])?;
        let function = value.get(..start)?.trim();
        if !named || !(matrix::FUNCTIONS.contains(&function) || (function.is_empty() && !value.starts_with('('))) {
            return None;
        }
        let mut depth = 0usize;
        let end = value.char_indices().find_map(|(i, c)| {
            match c {
                '[' | '(' | '{' => depth += 1,
                ']' | ')' | '}' => depth = depth.saturating_sub(1),
                _ => return None,
            }
            (depth == 0).then_some(i + c.len_utf8())
        })?;
        out.push((name.to_string(), matrix::unwrap(value.get(..end)?)));
        rest = value.get(end..)?;
        if !rest.is_empty() && !rest.starts_with([';', ',', '\n', ' ', '\t']) {
            return None;
        }
    }
}

fn from_equations(text: &str, b: Option<&str>) -> Result<System, String> {
    if b.is_some() {
        return Err("The equations already contain their right-hand sides, so leave b empty. b is only for a coefficient matrix.".into());
    }
    equations::parse(text)
}

fn from_matrices(list: &[String], b: Option<&str>) -> Result<System, String> {
    match (list, b) {
        ([a], b) => from_matrix(a, b),
        ([a, b], None) => from_matrix(a, Some(b)),
        ([_, _], Some(_)) => Err("The system field already contains b, so leave the b field empty.".into()),
        _ => Err(format!("There are {} matrices. Enter only A and b.", list.len())),
    }
}

fn from_matrix(a: &str, b: Option<&str>) -> Result<System, String> {
    let Grid { mut rows, bar, spaced, mut notes } = matrix::grid(a, "A")?;
    let (count, width) = (rows.len(), rows[0].len());
    let sized = |n: usize, m: usize| format!("{n} row{} and {m} column{}", if n == 1 { "" } else { "s" }, if m == 1 { "" } else { "s" });
    match (b, bar) {
        (Some(_), Some(_)) => return Err("The bar already marks the right-hand side, so leave b empty.".into()),
        (Some(b), None) => {
            let b = vector(b, count, &mut notes)?;
            rows.iter_mut().zip(b).for_each(|(r, v)| r.push(v));
        }
        (None, Some(k)) if k + 1 == width => {}
        (None, Some(k)) => return Err(format!("There are {} columns after the bar. Only one right-hand side is supported, so solve for one column at a time.", width - k)),
        (None, None) if width == count + 1 => {
            notes.push(format!("The last of the {width} columns was read as the right-hand side b."));
        }
        (None, None) => {
            let hint = matrix::separator_hint(spaced.as_deref(), a);
            return Err(format!("The right-hand side b is missing. The matrix has {}. {SEPARATE_B}{hint}", sized(count, width)));
        }
    }
    let n = rows[0].len() - 1;
    if count > MAX_SIZE || n > MAX_SIZE {
        return Err(format!("The system has {count} equations and {n} unknowns. The largest supported size is {MAX_SIZE} of each."));
    }
    let mut values = vec![];
    for (i, row) in rows.iter().enumerate() {
        let place = |j: usize| if j == n { format!("b, entry {}", i + 1) } else { format!("Row {}, column {}", i + 1, j + 1) };
        let entry = |(j, t): (usize, &String)| crate::number::entry(t).map_err(|e| format!("{}: {e}", place(j)));
        values.push(row.iter().enumerate().map(entry).collect::<Result<Vec<Q>, String>>()?);
    }
    Ok(System { unknowns: (1..=n).map(|j| format!("x{j}")).collect(), rows: values, texts: rows, notes })
}

/// b as one text per equation.
fn vector(text: &str, count: usize, notes: &mut Vec<String>) -> Result<Vec<String>, String> {
    let list = if latex::is_latex(text) {
        match latex::read(text)? {
            Latex::Matrices(m) if m.len() == 1 => m[0].clone(),
            _ => return Err("b must be one column of numbers, such as 5; 10.".into()),
        }
    } else {
        match assignments(text) {
            Some(l) if l.len() == 1 => l[0].1.clone(),
            // b = 5; 10
            _ => matrix::unwrap(text.split_once('=').filter(|(name, _)| name.trim().chars().all(char::is_alphabetic)).map_or(text, |(_, t)| t)),
        }
    };
    let grid = matrix::grid(&list, "b")?;
    let (rows, width) = (grid.rows.len(), grid.rows[0].len());
    if grid.bar.is_some() || (rows > 1 && width > 1) {
        return Err(format!("b has {rows} rows and {width} columns, but it must be one list of numbers, such as 5; 10. Only one right-hand side is supported. Write decimals with a point, because a comma separates numbers."));
    }
    let b: Vec<String> = grid.rows.into_iter().flatten().collect();
    if b.len() != count {
        let hint = if text.contains(',') { " A comma separates numbers, so write decimals with a point and leave out thousands separators." } else { "" };
        let s = |n: usize| if n == 1 { "" } else { "s" };
        return Err(format!("A has {count} row{} but b has {} number{}. b needs one number per equation. Put the rows of A on separate lines or separate them with semicolons.{hint}", s(count), b.len(), s(b.len())));
    }
    notes.extend(grid.notes);
    Ok(b)
}
