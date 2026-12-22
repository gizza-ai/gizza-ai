//! Text for numbers, polynomials and the page report.
use crate::poly::degree;
use crate::{Factor, Found, Part, Root, Solution};
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// Exact values with more characters than this are left out.
const MAX_EXACT_CHARS: usize = 60;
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
fn decimal(q: &Q, digits: usize) -> (String, bool) {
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
fn exact_number(q: &Q) -> String {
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

pub(crate) fn value_of(r: Found, digits: usize) -> Root {
    let show = |p: &Part| {
        let q = p.rational();
        let (text, exact) = decimal(&q, digits);
        (text, exact && matches!(p, Part::Exact(_)), q.is_negative())
    };
    let signed = |text: &str, minus: bool| if minus { format!("-{text}") } else { text.to_string() };
    let (re, re_exact, re_minus) = show(&r.re);
    let (im, im_exact, im_minus) = show(&r.im);
    let is_exact = re_exact && im_exact;
    // A plain number, such as 1e5, and the unit i.
    let unit = if im == "1" { "i".to_string() } else { format!("{im}i") };
    let value = match (re == "0", im == "0") {
        (_, true) => signed(&re, re_minus),
        (true, false) => signed(&unit, im_minus),
        (false, false) => format!("{} {} {unit}", signed(&re, re_minus), if im_minus { "-" } else { "+" }),
    };
    let number = |text: &str, minus| signed(text, minus).parse::<f64>().unwrap_or(0.0) + 0.0;
    Root {
        re: number(&re, re_minus),
        im: number(&im, im_minus),
        multiplicity: r.multiplicity,
        exact: r.exact.filter(|e| *e != value && e.chars().count() <= MAX_EXACT_CHARS),
        is_exact,
        value,
    }
}

fn count(n: usize, kind: &str) -> String {
    format!("{} {kind} root{}", if n == 0 { "no".to_string() } else { n.to_string() }, if n == 1 { "" } else { "s" })
}

/// The result as text for the page.
pub fn report(s: &Solution) -> String {
    let repeated = s.roots.iter().any(|r| r.multiplicity > 1);
    let mut out = vec![
        format!("{} = 0", s.polynomial),
        format!(
            "Degree {}: {} and {}{}",
            s.degree,
            count(s.real_count, "real"),
            count(s.complex_count, "complex"),
            if repeated { ", counted with multiplicity" } else { "" }
        ),
    ];
    for (title, real) in [("Real", true), ("Complex", false)] {
        let mut lines = s.roots.iter().filter(|r| r.is_real() == real).peekable();
        if lines.peek().is_some() {
            out.push(format!("\n{title} roots"));
        }
        for r in lines {
            let mark = if r.is_exact { "=" } else { "≈" };
            let exact = r.exact.as_ref().map_or(String::new(), |e| format!("= {e} "));
            let times = if r.multiplicity > 1 { format!("  (multiplicity {})", r.multiplicity) } else { String::new() };
            out.push(format!("  {} {exact}{mark} {}{times}", s.variable, r.value));
        }
    }
    if let Some(f) = &s.factored {
        out.push(format!("\nFactored\n  {f}"));
    }
    if !s.notes.is_empty() {
        out.push(String::new());
        out.extend(s.notes.iter().map(|n| format!("Note: {n}")));
    }
    out.join("\n")
}
