//! Text for numbers, polynomials and the page report. The number and polynomial
//! part follows blocks/polynomial-roots/core/src/format.rs.
use crate::num::C;
use crate::poly::degree;
use crate::solve::{Factor, Part};
use crate::Eigen;
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// Exact values with more characters than this are left out.
pub const MAX_EXACT_CHARS: usize = 60;
/// Whole numbers and coefficients up to this length are written out in full.
const MAX_PLAIN_CHARS: usize = 25;

/// |q| as `digits` significant digits, rounded half up, and the power of ten of
/// the first digit. Trailing zeros are removed. The flag says that nothing was lost.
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

/// |q| as text: plain digits, or 1.5e-30 for very large and small values.
pub fn decimal(q: &Q, digits: usize) -> (String, bool) {
    if q.is_zero() {
        return ("0".into(), true);
    }
    if q.is_integer() {
        let all = q.numer().abs().to_string();
        if all.len() <= MAX_PLAIN_CHARS.max(digits) {
            return (all, true);
        }
    }
    let (s, exp, exact) = significant(q, digits);
    let text = if (0..digits as i64).contains(&exp) {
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
    (text, exact)
}

/// The exact value of |q| as it can be typed in again: 0.25, 1e40 or 1/3.
pub fn exact_number(q: &Q) -> String {
    let mut d = q.denom().clone();
    for p in [2, 5] {
        while d.is_multiple_of(&BigInt::from(p)) {
            d /= p;
        }
    }
    if d.is_one() {
        let (text, exact) = decimal(q, 2 * crate::MAX_DIGITS);
        let (short, short_exact) = decimal(q, MAX_PLAIN_CHARS);
        if short_exact {
            return short;
        }
        if exact {
            return text;
        }
    }
    q.abs().to_string()
}

pub fn polynomial(c: &[Q], v: char) -> String {
    let mut out = String::new();
    for (k, q) in c.iter().enumerate().rev().filter(|(_, q)| !q.is_zero()) {
        out += match (out.is_empty(), q.is_negative()) {
            (true, false) => "",
            (true, true) => "-",
            (false, false) => " + ",
            (false, true) => " - ",
        };
        let number = exact_number(q);
        if k == 0 {
            out += &number;
            continue;
        }
        if number.contains('/') {
            out += &format!("({number})");
        } else if number != "1" {
            out += &number;
        }
        out.push(v);
        if k > 1 {
            out += &format!("^{k}");
        }
    }
    out
}

/// The polynomial as a product, if it has more than one factor.
pub fn factored(lead: &Q, factors: &mut [Factor], v: char) -> Option<String> {
    if factors.iter().map(|f| f.multiplicity).sum::<usize>() < 2 {
        return None;
    }
    factors.sort_by_key(|f| (degree(&f.poly), f.poly[0].abs(), f.poly[0].clone()));
    let mut constant = lead.clone();
    let mut out = String::new();
    for f in factors.iter() {
        constant /= Q::from(f.poly[degree(&f.poly)].pow(f.multiplicity as u32));
        let c: Vec<Q> = f.poly.iter().cloned().map(Q::from).collect();
        let text = polynomial(&c, v);
        out += &if text.chars().count() == 1 { text } else { format!("({text})") };
        if f.multiplicity > 1 {
            out += &format!("^{}", f.multiplicity);
        }
    }
    let number = exact_number(&constant);
    let sign = if constant.is_negative() { "-" } else { "" };
    Some(match number.as_str() {
        "1" => format!("{sign}{out}"),
        n if n.contains('/') => format!("{sign}({n}){out}"),
        n => format!("{sign}{n}{out}"),
    })
}

/// (-b ± √D) / 2a in lowest terms.
pub fn quadratic_exact(a: &BigInt, b: &BigInt, disc: &BigInt, plus: bool) -> Option<String> {
    if disc.bits() > 200 {
        return None;
    }
    let (mut inside, mut outside) = (disc.abs(), BigInt::one());
    for p in 2u32..=2000 {
        let square = BigInt::from(p * p);
        while inside.is_multiple_of(&square) {
            inside /= &square;
            outside *= p;
        }
    }
    let root = inside.sqrt();
    if &root * &root == inside {
        (inside, outside) = (BigInt::one(), outside * root);
    }
    let twice: BigInt = a * 2;
    let g = b.gcd(&outside).gcd(&twice);
    let (first, outside, under) = (-b / &g, outside / &g, twice / &g);
    let mut term = if outside.is_one() { String::new() } else { outside.to_string() };
    if disc.is_negative() {
        term.push('i');
    }
    if !inside.is_one() {
        term += &format!("√{inside}");
    }
    let top = match (first.is_zero(), plus) {
        (true, true) => term,
        (true, false) => format!("-{term}"),
        (false, true) => format!("{first} + {term}"),
        (false, false) => format!("{first} - {term}"),
    };
    let text = match (under.is_one(), first.is_zero()) {
        (true, _) => top,
        (false, true) => format!("{top}/{under}"),
        (false, false) => format!("({top})/{under}"),
    };
    (text.chars().count() <= MAX_EXACT_CHARS).then_some(text)
}

/// q with its sign, and whether that is all of it.
pub fn signed(q: &Q, digits: usize) -> (String, bool) {
    let (text, exact) = decimal(q, digits);
    (if q.is_negative() { format!("-{text}") } else { text }, exact)
}

/// "2", "-i" or "0.5 - 1.5i", with `digits` significant digits for each part.
fn joined(re: &Q, im: &Q, digits: usize) -> (String, bool) {
    let ((a, a_exact), (b, b_exact)) = (signed(re, digits), decimal(im, digits));
    let unit = if b == "1" { "i".to_string() } else { format!("{b}i") };
    let text = match (re.is_zero(), im.is_zero(), im.is_negative()) {
        (_, true, _) => a,
        (true, _, minus) => format!("{}{unit}", if minus { "-" } else { "" }),
        (_, _, minus) => format!("{a} {} {unit}", if minus { "-" } else { "+" }),
    };
    (text, a_exact && b_exact)
}

pub fn complex(re: &Part, im: &Part, digits: usize) -> (String, bool) {
    let (text, exact) = joined(&re.rational(), &im.rational(), digits);
    (text, exact && matches!((re, im), (Part::Exact(_), Part::Exact(_))))
}

pub fn entry(c: &C, digits: usize) -> String {
    joined(&c.re.to_q(), &c.im.to_q(), digits).0
}

/// Right-aligned columns.
fn table(rows: &[Vec<String>]) -> String {
    let columns = rows.first().map_or(0, Vec::len);
    let width: Vec<usize> = (0..columns).map(|j| rows.iter().map(|r| r[j].chars().count()).max().unwrap_or(0).min(80)).collect();
    let mut out = String::new();
    for row in rows {
        out += " ";
        for (cell, w) in row.iter().zip(&width) {
            out += &format!("  {cell:>w$}");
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
pub fn report(r: &Eigen) -> String {
    let n = r.size;
    let mut out = format!("{}\n\nEigenvalues\n", r.summary());
    for (i, e) in r.eigenvalues.iter().enumerate() {
        let exact = e.exact.as_ref().map_or(String::new(), |t| format!("= {t} "));
        let mark = if e.is_exact { "=" } else { "≈" };
        let times = if e.multiplicity > 1 { format!("  (multiplicity {})", e.multiplicity) } else { String::new() };
        out += &format!("  λ{} {exact}{mark} {}{times}\n", i + 1, e.value);
    }
    if let Some(scale) = &r.vector_scale {
        out += "\nEigenvectors\n";
        for (i, e) in r.eigenvalues.iter().enumerate() {
            let few = match (e.geometric, e.multiplicity) {
                (1, 1) => String::new(),
                (g, m) if g < m => format!("  (only {g} independent, although λ{} has multiplicity {m})", i + 1),
                (g, _) => format!("  ({g} independent)"),
            };
            out += &format!("  for λ{} = {}{few}\n", i + 1, e.value);
            for v in e.vectors.iter().flatten() {
                out += &format!("    ({})\n", v.join(", "));
            }
        }
        out += &wrap(&format!("Scale: {scale} Any multiple of an eigenvector, except by 0, is an eigenvector too."));
    }
    if let Some(p) = &r.polynomial {
        out += &format!("\nCharacteristic polynomial, det(λI - A)\n  {p}\n");
        if let Some(f) = &r.factored {
            out += &format!("  = {f}\n");
        }
    }
    out += &format!("\nTrace: {}\nDeterminant: {}\n", r.trace, r.determinant);
    out += &wrap(&format!("Diagonalizable: {}", r.diagonalizable_text()));
    if r.symmetric && n > 1 {
        out += "Symmetric: yes, so all eigenvalues are real\n";
    }
    for note in &r.notes {
        out += &wrap(&format!("Note: {note}"));
    }
    out += &format!("\nYour matrix, as it was read ({n} × {n})\n{}", table(&r.matrix));
    out.truncate(out.trim_end().len());
    out
}
