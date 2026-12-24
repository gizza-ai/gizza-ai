//! Text for numbers, tables and the page report.
use crate::exact::{Operation, Step};
use crate::{Inverse, StepText};
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// Whole numbers up to this length are exact as a JSON number.
const MAX_WHOLE_CHARS: usize = 15;

/// A number other than zero as `digits` significant digits, rounded half away from
/// zero. Trailing zeros are removed. The flag says that nothing was lost.
pub fn decimal(q: &Q, digits: usize) -> (String, bool) {
    if q.is_zero() {
        return ("0".into(), true);
    }
    let sign = if q.is_negative() { "-" } else { "" };
    if q.is_integer() {
        let all = q.numer().abs().to_string();
        if all.len() <= MAX_WHOLE_CHARS {
            return (format!("{sign}{all}"), true);
        }
    }
    let (s, exp, exact) = significant(q, digits);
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
    (sign.to_string() + &text, exact)
}

/// The digits of |q| and the power of ten of the first one.
fn significant(q: &Q, digits: usize) -> (String, i64, bool) {
    let (n, d) = (q.numer().abs(), q.denom());
    let ten = BigInt::from(10);
    let mut exp = ((n.bits() as f64 - d.bits() as f64) * std::f64::consts::LOG10_2).floor() as i64;
    let limit = ten.pow(digits as u32);
    loop {
        let shift = digits as i64 - 1 - exp;
        let scale = ten.pow(shift.unsigned_abs() as u32);
        let (num, den) = if shift >= 0 { (&n * scale, d.clone()) } else { (n.clone(), d * scale) };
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

/// "row 3 = -row 1 + 2 × row 2" from factors whose combination of rows is zero.
pub fn relation(c: &[Q]) -> String {
    let last = c.iter().rposition(|q| !q.is_zero()).unwrap_or(0);
    let mut out = String::new();
    for (i, q) in c.iter().enumerate().take(last).filter(|(_, q)| !q.is_zero()) {
        let f = -q / &c[last];
        out += match (out.is_empty(), f.is_negative()) {
            (true, false) => "",
            (true, true) => "-",
            (false, false) => " + ",
            (false, true) => " - ",
        };
        if !f.abs().is_one() {
            out += &format!("{} × ", f.abs());
        }
        out += &format!("row {}", i + 1);
    }
    if out.is_empty() {
        return format!("row {} contains only zeros", last + 1);
    }
    format!("row {} = {out}", last + 1)
}

pub fn step(s: &Step) -> StepText {
    let operation = |o: &Operation| match o {
        Operation::Swap(a, b) => format!("Swap R{} and R{}", a + 1, b + 1),
        Operation::Divide(r, d) => format!("R{0} = R{0} / {1}", r + 1, bracket(d)),
        Operation::Subtract(r, f, k) => {
            let times = if f.abs().is_one() { String::new() } else { format!("{} × ", f.abs()) };
            format!("R{0} = R{0} {1} {times}R{2}", r + 1, if f.is_negative() { "+" } else { "-" }, k + 1)
        }
        Operation::NoPivot(k) => format!("Column {0} has only zeros from row {0} down, so the left side cannot become the identity matrix", k + 1),
    };
    StepText { operations: s.operations.iter().map(operation).collect(), matrix: s.matrix.iter().map(|r| r.iter().map(Q::to_string).collect()).collect() }
}

fn bracket(q: &Q) -> String {
    if q.is_integer() && !q.is_negative() { q.to_string() } else { format!("({q})") }
}

/// Right-aligned columns, with a bar before column `bar`.
fn table(rows: &[Vec<String>], bar: Option<usize>) -> String {
    let columns = rows.first().map_or(0, Vec::len);
    let width: Vec<usize> = (0..columns).map(|j| rows.iter().map(|r| r[j].chars().count()).max().unwrap_or(0).min(80)).collect();
    let mut out = String::new();
    for row in rows {
        out += " ";
        for (j, cell) in row.iter().enumerate() {
            if bar == Some(j) {
                out += "  |";
            }
            out += &format!("  {cell:>w$}", w = width[j]);
        }
        out += "\n";
    }
    out
}

/// Lines of at most 72 characters; the page does not wrap the result, to keep tables intact.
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
pub fn report(r: &Inverse) -> String {
    let n = r.size;
    let mut out = String::new();
    if let Some(decimals) = &r.inverse {
        out += "The matrix is invertible.\n\n";
        let whole = r.exact.as_ref().is_some_and(|e| e.iter().flatten().all(|t| !t.contains('/'))) && !r.rounded;
        if let (Some(exact), false) = (&r.exact, whole) {
            out += &format!("Inverse (exact)\n{}\n", table(exact, None));
        }
        let kind = match (whole, r.rounded) {
            (true, _) => String::new(),
            (_, true) => format!(" (rounded to {} significant digits)", r.digits),
            _ => " (decimal)".into(),
        };
        out += &format!("Inverse{kind}\n{}\n", table(decimals, None));
    } else {
        out += "The matrix is singular: it has no inverse.\n\n";
        if let Some(d) = &r.dependency {
            out += &wrap(&format!("Reason: {d}"));
        }
    }
    out += &format!("Determinant: {}\n", r.determinant);
    out += &format!("Rank: {} of {n}\n", r.rank);
    if let Some(c) = &r.condition {
        out += &format!("Condition number (1-norm): {c}\n");
    }
    for note in &r.notes {
        out += &wrap(&format!("Note: {note}"));
    }
    if let Some(steps) = &r.steps {
        out += "\nSteps (Gauss-Jordan elimination of [A | I])\n";
        for (i, s) in steps.iter().enumerate() {
            out += &format!("\n{}. {}\n{}", i + 1, s.operations.join("\n   "), table(&s.matrix, Some(n)));
        }
        if steps.is_empty() {
            out += "\nThe left side already is the identity matrix, so there is nothing to do.\n";
        }
    }
    out += &format!("\nYour matrix, as it was read ({n} × {n})\n{}", table(&r.matrix, None));
    out.truncate(out.trim_end().len());
    out
}
