//! Rounded numbers and the text report for the page.
use crate::Rotation;

/// Rounded to `places` decimals, never -0. Reads its own decimal text, so 0.1 stays 0.1.
pub fn round(x: f64, places: usize) -> f64 {
    format!("{x:.places$}").parse::<f64>().unwrap_or(x) + 0.0
}

/// Without noise in the last digits.
pub fn significant(x: f64, digits: usize) -> String {
    let rounded: f64 = format!("{x:.*e}", digits.saturating_sub(1)).parse().unwrap_or(x);
    (rounded + 0.0).to_string()
}

pub fn vector(v: &[f64]) -> String {
    format!("({})", v.iter().map(f64::to_string).collect::<Vec<_>>().join(", "))
}

/// Columns lined up on the decimal point.
fn decimals(rows: &[Vec<f64>]) -> String {
    let split = |x: f64| {
        let t = x.to_string();
        t.split_once('.').map_or((t.clone(), String::new()), |(a, b)| (a.to_string(), format!(".{b}")))
    };
    let columns = rows[0].len();
    let width = |part: fn(&(String, String)) -> usize, j: usize| rows.iter().map(|r| part(&split(r[j]))).max().unwrap_or(0).min(80);
    let widths: Vec<(usize, usize)> = (0..columns).map(|j| (width(|p| p.0.len(), j), width(|p| p.1.len(), j))).collect();
    let mut out = String::new();
    for row in rows {
        let mut line = String::new();
        for (x, (a, b)) in row.iter().zip(&widths) {
            let (whole, part) = split(*x);
            line += &format!("  {whole:>a$}{part:<b$}", a = *a, b = *b);
        }
        out += line.trim_end();
        out.push('\n');
    }
    out
}

fn texts(rows: &[Vec<String>]) -> String {
    let widths: Vec<usize> = (0..rows[0].len()).map(|j| rows.iter().map(|r| r[j].chars().count()).max().unwrap_or(0).min(80)).collect();
    rows.iter()
        .map(|r| r.iter().zip(&widths).map(|(t, w)| format!("  {t:>w$}", w = *w)).collect::<String>() + "\n")
        .collect()
}

/// Lines of about 72 characters; the page does not wrap the result, to keep the columns intact.
fn wrap(text: &str) -> String {
    let (mut out, mut length) = (String::new(), 0);
    for word in text.split(' ') {
        let n = word.chars().count();
        if length > 0 && length + 1 + n > 72 {
            out += "\n  ";
            length = 2;
        } else if length > 0 {
            out.push(' ');
            length += 1;
        }
        out += word;
        length += n;
    }
    out + "\n"
}

pub fn report(r: &Rotation) -> String {
    let n = r.matrix.len();
    let mut out = format!("Rotation matrix R ({n} × {n})\n{}", decimals(&r.matrix));
    // Only useful if there is a root or a fraction to show.
    if let Some(e) = r.matrix_exact.as_ref().filter(|e| e.iter().flatten().any(|t| t.contains(['√', '/']))) {
        out += &format!("\nExact\n{}", texts(e));
    }
    out.push('\n');
    out += &wrap(&format!("Read as: {}", r.read_as));
    if let Some(s) = &r.same_as {
        out += &wrap(&format!("Same as: {s}"));
    }
    out += &wrap(&format!("Convention: {}", r.convention));
    out += &wrap(&format!("Formula: {}", r.formula));
    for note in &r.notes {
        out += &wrap(&format!("Note: {note}"));
    }
    if let (Some(p), Some(q)) = (&r.point, &r.rotated_point) {
        out += &format!("\n{}\n  {} → {}\n", if r.passive { "Point, in the rotated axes" } else { "Rotated point" }, vector(p), vector(q));
    }
    out += &format!("\nInverse = transpose of R\n{}", decimals(&r.inverse));
    let [x, y, z, w] = r.quaternion;
    out += &format!("\nUnit quaternion{}\n  x = {x}\n  y = {y}\n  z = {z}\n  w = {w}  (w is the real part)\n", if n == 2 { " (as a 3D rotation about z)" } else { "" });
    out += "\nAxis and angle of R\n";
    out += &match r.axis {
        Some(a) => format!("  {}° ({} rad) about {}", r.angle_degrees, r.angle_radians, vector(&a)),
        None => "  0°: no rotation, so there is no axis".into(),
    };
    out
}
