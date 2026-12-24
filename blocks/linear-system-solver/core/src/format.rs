//! Text for numbers, tables and the page report.
use crate::exact::{Operation, Step};
use crate::{Answer, Solved, StepText};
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

/// A sum such as "3 - 2 × z" from its first term and pairs of factor and name.
fn sum(first: Option<String>, terms: impl Iterator<Item = (bool, String, String)>) -> String {
    let mut out = first.unwrap_or_default();
    for (negative, factor, name) in terms {
        out += match (out.is_empty(), negative) {
            (true, false) => "",
            (true, true) => "-",
            (false, false) => " + ",
            (false, true) => " - ",
        };
        if factor != "1" {
            out += &format!("{factor} × ");
        }
        out += &name;
    }
    out
}

/// "equation 1 - 2 × equation 2 gives 0 = 3" for factors with that sum.
pub fn contradiction(factors: &[Q], value: &Q) -> String {
    // The smallest whole factors, the first one positive.
    let lcm = factors.iter().fold(BigInt::one(), |l, q| l.lcm(q.denom()));
    let gcd = factors.iter().fold(BigInt::zero(), |g, q| g.gcd(&(q.numer() * (&lcm / q.denom()))));
    let mut scale = Q::new(lcm, gcd.max(BigInt::one()));
    if factors.iter().find(|q| !q.is_zero()).is_some_and(Q::is_negative) {
        scale = -scale;
    }
    let used: Vec<(usize, Q)> = factors.iter().enumerate().filter(|(_, q)| !q.is_zero()).map(|(i, q)| (i + 1, q * &scale)).collect();
    let value = value * &scale;
    if let [(i, _)] = used[..] {
        return format!("equation {i} says 0 = {value}");
    }
    let terms = used.iter().map(|(i, q)| (q.is_negative(), q.abs().to_string(), format!("equation {i}")));
    format!("{} gives 0 = {value}", sum(None, terms))
}

/// "x = 3 - 2 × z": the unknown of a row of the reduced system, by the free ones.
pub fn general(names: &[String], row: &[Q], pivot: usize, free: &[usize], text: impl Fn(&Q) -> String) -> String {
    let constant = &row[names.len()];
    let terms: Vec<_> = free.iter().filter(|&&j| !row[j].is_zero()).map(|&j| (row[j].is_positive(), text(&row[j].abs()), names[j].clone())).collect();
    let first = (!constant.is_zero() || terms.is_empty()).then(|| text(constant));
    format!("{} = {}", names[pivot], sum(first, terms.into_iter()))
}

pub fn step(s: &Step) -> StepText {
    let operation = |o: &Operation| match o {
        Operation::Swap(a, b) => format!("Swap R{} and R{}", a + 1, b + 1),
        Operation::Divide(r, d) => format!("R{0} = R{0} / {1}", r + 1, bracket(d)),
        Operation::Subtract(r, f, k) => {
            let times = if f.abs().is_one() { String::new() } else { format!("{} × ", f.abs()) };
            format!("R{0} = R{0} {1} {times}R{2}", r + 1, if f.is_negative() { "+" } else { "-" }, k + 1)
        }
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
pub fn report(r: &Solved) -> String {
    let (m, n) = (r.system.len(), r.unknowns.len());
    let mut out = String::new();
    match &r.answer {
        Answer::One { values, rounded, exact } => {
            out += "The system has exactly one solution.\n\n";
            for (j, value) in values.iter().enumerate() {
                let name = &r.unknowns[j];
                out += &match exact.as_ref().map(|e| &e[j]) {
                    Some(e) if e == value => format!("{name} = {e}\n"),
                    Some(e) if parses_to(value, e) => format!("{name} = {e} = {value}\n"),
                    Some(e) => format!("{name} = {e} ≈ {value}\n"),
                    None if *rounded => format!("{name} ≈ {value}\n"),
                    None => format!("{name} = {value}\n"),
                };
            }
            if *rounded {
                out += &format!("\nValues after ≈ are rounded to {} significant digits.\n", r.digits);
            }
        }
        Answer::None { reason } => {
            out += "The system has no solution.\n\n";
            if let Some(t) = reason {
                out += &wrap(&format!("Reason: {t}, which is impossible."));
            }
        }
        Answer::Infinite { general, free, .. } => {
            out += "The system has infinitely many solutions.\n\n";
            general.iter().for_each(|t| out += &wrap(t));
            for name in free {
                out += &format!("{name} can be any number\n");
            }
        }
    }
    out.push('\n');
    if let Some(d) = &r.determinant {
        out += &format!("Determinant of A: {d}\n");
    }
    out += &format!("Rank of A: {} ({n} unknown{})\n", r.rank, if n == 1 { "" } else { "s" });
    if r.rank_augmented != r.rank {
        out += &format!("Rank of [A | b]: {}\n", r.rank_augmented);
    }
    if let Some(c) = &r.condition {
        out += &format!("Condition number (1-norm): {c}\n");
    }
    for note in &r.notes {
        out += &wrap(&format!("Note: {note}"));
    }
    if let Some(steps) = &r.steps {
        out += "\nSteps (Gauss-Jordan elimination of [A | b])\n";
        for (i, s) in steps.iter().enumerate() {
            out += &format!("\n{}. {}\n{}", i + 1, s.operations.join("\n   "), table(&s.matrix, Some(n)));
        }
        if steps.is_empty() {
            out += "\nThe system is already in reduced form, so there is nothing to do.\n";
        }
    }
    let count = |n: usize, word: &str| format!("{n} {word}{}", if n == 1 { "" } else { "s" });
    let header: Vec<String> = r.unknowns.iter().cloned().chain(["b".into()]).collect();
    let rows: Vec<Vec<String>> = std::iter::once(header).chain(r.system.iter().cloned()).collect();
    out += &format!("\nYour system, as it was read ({}, {})\n{}", count(m, "equation"), count(n, "unknown"), table(&rows, Some(n)));
    out.truncate(out.trim_end().len());
    out
}

/// True if the decimal text is exactly the fraction.
fn parses_to(value: &str, fraction: &str) -> bool {
    let read = |t: &str| crate::number::entry(t).ok();
    read(value).is_some_and(|v| Some(v) == fraction.parse::<Q>().ok())
}
