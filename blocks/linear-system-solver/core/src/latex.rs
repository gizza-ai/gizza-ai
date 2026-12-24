//! LaTeX source as plain equations or matrix rows.
use crate::number::short;

pub enum Latex {
    Equations(String),
    /// The rows of each matrix, on lines.
    Matrices(Vec<String>),
}

pub fn is_latex(text: &str) -> bool {
    text.contains('\\') && ["\\begin", "\\\\", "\\frac", "\\dfrac", "\\tfrac", "\\cdot", "\\times", "\\left"].iter().any(|c| text.contains(c))
}

pub fn read(text: &str) -> Result<Latex, String> {
    let mut text = text.replace(['\n', '$'], " ");
    for (from, to) in [("\\cdot", "*"), ("\\times", "*"), ("\\hline", " "), ("\\displaystyle", " "), ("\\qquad", " "), ("\\quad", " "), ("\\right.", " "), ("\\left\\{", " "), ("\\left", " "), ("\\right", " ")] {
        text = text.replace(from, to);
    }
    let (mut matrices, mut rest) = (vec![], text.as_str());
    let mut around = String::new();
    while let Some((before, after)) = rest.split_once("\\begin{") {
        let bad = || "The LaTeX is not complete. Use an environment such as \\begin{bmatrix} 2 & 1 \\\\ 1 & 3 \\end{bmatrix} or \\begin{cases} 2x + y = 5 \\\\ x + 3y = 10 \\end{cases}.".to_string();
        let (name, after) = after.split_once('}').ok_or_else(bad)?;
        let (inside, after) = after.split_once(&format!("\\end{{{name}}}")).ok_or_else(bad)?;
        let mut inside = inside.trim();
        let mut bar = None;
        match name {
            "matrix" | "pmatrix" | "bmatrix" | "Bmatrix" | "smallmatrix" | "cases" | "aligned" | "align" | "align*" | "gathered" | "gather" | "gather*" => {}
            "array" => {
                let (columns, body) = inside.strip_prefix('{').and_then(|t| t.split_once('}')).ok_or_else(bad)?;
                bar = columns.split_once('|').map(|(left, _)| left.chars().filter(|c| c.is_alphabetic()).count()).filter(|&n| n > 0);
                inside = body;
            }
            _ => return Err(format!("The LaTeX environment \"{}\" is not supported. Use cases, aligned, bmatrix, pmatrix or array.", short(name))),
        }
        if inside.contains('=') {
            if after.contains("\\begin") || !matrices.is_empty() {
                return Err("There are several LaTeX environments. Enter only one system.".into());
            }
            return Ok(Latex::Equations(equations(inside)?));
        }
        let rows = fractions(inside, false)?.replace("\\\\", "\n");
        let rows: Vec<String> = rows.lines().map(|r| match bar {
            Some(k) if r.matches('&').count() >= k => {
                let cells: Vec<&str> = r.split('&').collect();
                format!("{} | {}", cells[..k].join("&"), cells[k..].join("&"))
            }
            _ => r.to_string(),
        }).collect();
        matrices.push(rows.join("\n"));
        around += before;
        rest = after;
    }
    if matrices.is_empty() {
        if text.contains('=') {
            return Ok(Latex::Equations(equations(&text)?));
        }
        return Ok(Latex::Matrices(vec![fractions(&text, false)?.replace("\\\\", "\n")]));
    }
    around += rest;
    if around.contains('^') {
        return Err("Leave out the power or transpose sign after the matrix, and enter the matrix that you mean.".into());
    }
    Ok(Latex::Matrices(matrices))
}

fn equations(text: &str) -> Result<String, String> {
    let text = fractions(text, true)?.replace("\\\\", "\n").replace(['&', '~'], " ");
    Ok(["\\,", "\\;", "\\:", "\\!", "\\{", "\\ "].iter().fold(text, |t, c| t.replace(c, " ")))
}

/// Write \frac{a}{b} as a/b, or as ((a)/(b)) in equations, where a can be a sum.
fn fractions(text: &str, group: bool) -> Result<String, String> {
    let mut out = text.replace("\\dfrac", "\\frac").replace("\\tfrac", "\\frac");
    // From the last one, so that an inner fraction comes first and each pass has less to copy.
    while let Some((before, rest)) = out.rsplit_once("\\frac") {
        let parts = rest.trim_start().strip_prefix('{').and_then(|r| r.split_once('}')).and_then(|(a, r)| {
            let (b, after) = r.trim_start().strip_prefix('{')?.split_once('}')?;
            let (a, b) = (a.trim(), b.trim());
            Some(if group { format!("(({a})/({b})){after}") } else { format!("{a}/{b}{after}") })
        });
        let Some(parts) = parts else {
            return Err("A LaTeX fraction must look like \\frac{1}{3}.".into());
        };
        out = format!("{before}{parts}");
    }
    Ok(out)
}
