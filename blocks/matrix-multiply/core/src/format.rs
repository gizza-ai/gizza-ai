//! Text for numbers, tables and the page report.
use crate::Product;
use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, Zero};

/// Whole numbers up to this length are exact as a JSON number.
const MAX_WHOLE_CHARS: usize = 15;

pub struct Decimal {
    pub text: String,
    /// Nothing was lost.
    pub exact: bool,
    /// The power of ten of the first digit.
    pub exponent: i64,
}

/// n/d as `digits` significant digits, rounded half away from zero, without trailing
/// zeros. Whole numbers of up to 15 digits are not rounded. d is positive.
pub fn decimal(n: &BigInt, d: &BigInt, digits: usize) -> Decimal {
    if n.is_zero() {
        return Decimal { text: "0".into(), exact: true, exponent: 0 };
    }
    let sign = if n.is_negative() { "-" } else { "" };
    let n = n.abs();
    let (whole, rest) = n.div_rem(d);
    if rest.is_zero() && whole.bits() < 64 {
        let all = whole.to_string();
        if all.len() <= MAX_WHOLE_CHARS {
            return Decimal { exponent: all.len() as i64 - 1, text: format!("{sign}{all}"), exact: true };
        }
    }
    let (s, exp, exact) = significant(&n, d, digits);
    let text = if (0..MAX_WHOLE_CHARS as i64).contains(&exp) {
        let whole = exp as usize + 1;
        if s.len() <= whole {
            format!("{s}{}", "0".repeat(whole - s.len()))
        } else {
            format!("{}.{}", &s[..whole], &s[whole..])
        }
    } else if (-5..0).contains(&exp) {
        format!("0.{}{s}", "0".repeat((-exp - 1) as usize))
    } else if s.len() == 1 {
        format!("{s}e{exp}")
    } else {
        format!("{}.{}e{exp}", &s[..1], &s[1..])
    };
    Decimal { text: sign.to_string() + &text, exact, exponent: exp }
}

/// The digits of n/d > 0 and the power of ten of the first one.
fn significant(n: &BigInt, d: &BigInt, digits: usize) -> (String, i64, bool) {
    let ten = BigInt::from(10);
    let mut exp = ((n.bits() as f64 - d.bits() as f64) * std::f64::consts::LOG10_2).floor() as i64;
    let limit = ten.pow(digits as u32);
    loop {
        let shift = digits as i64 - 1 - exp;
        let scale = ten.pow(shift.unsigned_abs() as u32);
        let (num, den) = if shift >= 0 { (n * scale, d.clone()) } else { (n.clone(), d * scale) };
        let (floor, rem) = num.div_rem(&den);
        if &floor * 10 < limit {
            exp -= 1;
        } else if floor >= limit {
            exp += 1;
        } else {
            let mut m = floor;
            if &rem * 2 >= den {
                m += 1;
            }
            if m == limit {
                m = BigInt::one();
                exp += 1;
            }
            return (m.to_string().trim_end_matches('0').to_string(), exp, rem.is_zero());
        }
    }
}

/// "Row 1, column 2: 1 × 6 + 2 × (-8) = -10" for each entry of the product.
pub fn steps(l: &[Vec<String>], r: &[Vec<String>], product: &[Vec<Decimal>], exact: &[Vec<Option<String>>], fractions: bool) -> Vec<String> {
    let factor = |t: &str| {
        let t = t.strip_prefix('+').unwrap_or(t);
        if t.contains(['-', '/']) { format!("({t})") } else { t.to_string() }
    };
    let mut out = vec![];
    for (i, row) in l.iter().enumerate() {
        for j in 0..r[0].len() {
            let sum: Vec<String> = row.iter().zip(r).map(|(x, y)| format!("{} × {}", factor(x), factor(&y[j]))).collect();
            let d = &product[i][j];
            let result = match &exact[i][j] {
                Some(t) if fractions || !d.exact => format!("= {t}"),
                _ if d.exact => format!("= {}", d.text),
                _ => format!("≈ {}", d.text),
            };
            out.push(format!("Row {}, column {}: {} {result}", i + 1, j + 1, sum.join(" + ")));
        }
    }
    out
}

/// Right-aligned columns.
fn table(rows: &[Vec<String>]) -> String {
    let width: Vec<usize> = (0..rows[0].len()).map(|j| rows.iter().map(|r| r[j].chars().count()).max().unwrap_or(0).min(80)).collect();
    let mut out = String::new();
    for row in rows {
        out += " ";
        for (cell, w) in row.iter().zip(&width) {
            out += &format!("  {cell:>w$}", w = *w);
        }
        out += "\n";
    }
    out
}

/// Lines of about 72 characters; the page does not wrap the result, to keep tables intact.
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

/// The result as text for the page.
pub fn report(r: &Product) -> String {
    let mut out = format!("{}\n\n", r.calculation);
    let rounded = format!("rounded to {} significant digits", r.digits);
    match &r.exact {
        // Only whole numbers
        Some(e) if e.iter().flatten().all(|t| !t.contains('/')) => out += &format!("Result\n{}", table(e)),
        // Decimals in, and decimals say it all.
        Some(_) if !r.fractions && !r.rounded => out += &format!("Result\n{}", table(&r.product)),
        Some(e) => out += &format!("Result (exact)\n{}\nResult ({})\n{}", table(e), if r.rounded { &rounded } else { "decimal" }, table(&r.product)),
        None => out += &format!("Result{}\n{}", if r.rounded { format!(" ({rounded})") } else { String::new() }, table(&r.product)),
    }
    if !r.notes.is_empty() {
        out += "\n";
    }
    for note in &r.notes {
        out += &wrap(&format!("Note: {note}"));
    }
    if let Some(steps) = &r.steps {
        out += "\nSteps (row of the first matrix times column of the second)\n";
        for s in steps {
            out += &wrap(s);
        }
    }
    let read = |name: &str, m: &[Vec<String>]| format!("\n{name}, as it was read ({} × {})\n{}", m.len(), m[0].len(), table(m));
    out += &read("A", &r.a);
    if let Some(b) = &r.b {
        out += &read("B", b);
    }
    out.truncate(out.trim_end().len());
    out
}
