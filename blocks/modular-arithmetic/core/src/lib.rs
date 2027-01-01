//! Exact integer arithmetic: a mod m, a^b mod m, modular inverse, GCD and LCM of a list, and
//! the extended Euclidean algorithm. A result modulo m is always from 0 to |m| - 1.
mod parse;
mod report;
mod steps;
#[cfg(test)]
mod tests;

pub use report::report;

use num_bigint::{BigInt, BigUint};
use num_integer::Integer;
use num_traits::{One, Signed, Zero};
use serde::Serialize;

/// Digits of one number. A 4096-bit number has 1234.
pub const MAX_DIGITS: usize = 1250;
/// Numbers in a list.
pub const MAX_NUMBERS: usize = 1000;
/// Digits of all numbers of a list together.
pub const MAX_TOTAL_DIGITS: usize = 20_000;
/// Characters in one field.
pub const MAX_CHARS: usize = 30_000;
/// Longer numbers are shortened in steps and notes, and get no steps.
pub const STEP_DIGITS: usize = 50;
/// A list with more numbers gets no steps.
pub const STEP_NUMBERS: usize = 20;

pub const OPERATIONS: [&str; 5] = ["gcd_lcm", "extended_gcd", "power", "inverse", "mod"];

#[derive(Clone, Copy, Default)]
pub struct Request<'a> {
    pub operation: &'a str,
    pub numbers: &'a str,
    pub exponent: &'a str,
    pub modulus: &'a str,
}

/// Every number is text, because JSON numbers lose digits.
#[derive(Debug, Default, Serialize)]
pub struct Solution {
    pub operation: &'static str,
    pub read_as: String,
    /// One line for people. Long numbers are shortened in it.
    pub answer: String,
    /// For mod, power and inverse. Some(None) means that there is no such number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quotient: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gcd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lcm: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x_step: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y_step: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check: Option<String>,
    pub steps: Vec<String>,
    pub notes: Vec<String>,
}

/// A number for a sentence: in full up to STEP_DIGITS digits, then the ends and the length.
pub(crate) fn short(n: &BigInt) -> String {
    let digits = n.magnitude().to_string();
    let sign = if n.is_negative() { "-" } else { "" };
    match (digits.get(..10), digits.get(digits.len().saturating_sub(10)..)) {
        (Some(head), Some(tail)) if digits.len() > STEP_DIGITS => format!("{sign}{head}…{tail} ({} digits)", digits.len()),
        _ => format!("{sign}{digits}"),
    }
}

/// The same, in brackets if negative, for use after an operator or before ^.
pub(crate) fn factor(n: &BigInt) -> String {
    if n.is_negative() {
        format!("({})", short(n))
    } else {
        short(n)
    }
}

pub(crate) fn is_short(n: &BigInt) -> bool {
    n.magnitude().to_string().len() <= STEP_DIGITS
}

/// One division of the extended Euclidean algorithm: a = q × b + r and r = first × s + second × t.
pub(crate) struct Row {
    pub a: BigInt,
    pub b: BigInt,
    pub q: BigInt,
    pub r: BigInt,
    pub s: BigInt,
    pub t: BigInt,
}

/// gcd, s and t with a × s + b × t = gcd, for a and b that are not negative.
pub(crate) fn euclid(a: &BigInt, b: &BigInt) -> (BigInt, BigInt, BigInt, Vec<Row>) {
    let keep = is_short(a) && is_short(b);
    let (mut r0, mut r1) = (a.clone(), b.clone());
    let (mut s0, mut s1) = (BigInt::one(), BigInt::zero());
    let (mut t0, mut t1) = (BigInt::zero(), BigInt::one());
    let mut rows = Vec::new();
    while !r1.is_zero() {
        let (q, r) = r0.div_rem(&r1);
        let (s, t) = (&s0 - &q * &s1, &t0 - &q * &t1);
        if keep {
            rows.push(Row { a: r0, b: r1.clone(), q, r: r.clone(), s: s.clone(), t: t.clone() });
        }
        (r0, r1) = (r1, r);
        (s0, s1) = (s1, s);
        (t0, t1) = (t1, t);
    }
    (r0, s0, t0, rows)
}

/// a^b mod m for b >= 0 and m >= 1, by repeated squaring.
fn power_mod(a: &BigInt, b: &BigUint, m: &BigInt) -> BigInt {
    if m.is_one() {
        return BigInt::zero();
    }
    let a = a.mod_floor(m).magnitude().clone();
    let m = m.magnitude();
    // For an odd modulus num-bigint has a fast method. For an even one it multiplies at every
    // bit that is 1; taking 4 bits at a time needs fewer of the slow steps.
    if m.bit(0) {
        return a.modpow(b, m).into();
    }
    let mut table = vec![BigUint::one()];
    for i in 1..16 {
        table.push(&table[i - 1] * &a % m);
    }
    let mut result = BigUint::one();
    for window in b.to_radix_be(16) {
        for _ in 0..4 {
            result = &result * &result % m;
        }
        if window != 0 {
            result = result * &table[usize::from(window)] % m;
        }
    }
    result.into()
}

fn no_inverse(a: &BigInt, m: &BigInt, g: &BigInt) -> String {
    format!("{} has no inverse modulo {}, because gcd({}, {}) = {}, not 1", short(a), short(m), short(a), short(m), short(g))
}

pub fn solve(request: &Request) -> Result<Solution, String> {
    let operation = request.operation.trim();
    let Some(operation) = OPERATIONS.into_iter().find(|o| *o == operation) else {
        return Err(format!("operation must be one of: {}.", OPERATIONS.join(", ")));
    };
    if matches!(operation, "gcd_lcm" | "extended_gcd") {
        return on_list(operation, request);
    }
    modulo(operation, request)
}

fn on_list(operation: &'static str, request: &Request) -> Result<Solution, String> {
    let mut notes = Vec::new();
    let numbers = parse::list(request.numbers, &mut notes)?;
    let mut out = match (operation, numbers.as_slice()) {
        (_, []) => return Err("numbers is empty. Enter whole numbers separated by commas, such as 48, 36.".into()),
        (_, [_]) => {
            return Err(format!(
                "numbers: {operation} needs {} numbers and there is only one. Separate them with commas, such as 48, 36. For a number \
                 modulo m, choose power, inverse or mod.",
                if operation == "gcd_lcm" { "at least 2" } else { "2" }
            ))
        }
        ("extended_gcd", [a, b]) => extended(a, b, &mut notes),
        ("extended_gcd", more) => {
            return Err(format!("numbers: extended_gcd needs exactly 2 numbers, a and b, and there are {}.", more.len()))
        }
        (_, all) => gcd_lcm(all, &mut notes),
    };
    for (name, value) in [("exponent", request.exponent), ("modulus", request.modulus)] {
        if !value.trim().is_empty() {
            notes.push(format!("The {name} was not used, because {operation} does not have one."));
        }
    }
    let mut shown: Vec<String> = numbers.iter().take(STEP_NUMBERS).map(short).collect();
    if numbers.len() > STEP_NUMBERS {
        shown.push(format!("… ({} numbers)", numbers.len()));
    }
    out.read_as = shown.join(", ");
    out.operation = operation;
    out.notes = notes;
    Ok(out)
}

/// The LCM of `l`, which can be very long, and `n`. Reducing `l` first keeps the gcd short;
/// the lcm of num-integer takes over a minute for 1000 numbers of 20 digits.
pub(crate) fn lcm_with(l: BigInt, n: &BigInt) -> BigInt {
    if n.is_zero() {
        return BigInt::zero();
    }
    let g = n.gcd(&(&l % n));
    l * (n / g)
}

fn gcd_lcm(numbers: &[BigInt], notes: &mut Vec<String>) -> Solution {
    let mut gcd = BigInt::zero();
    let mut lcm = BigInt::one();
    for n in numbers {
        gcd = gcd.gcd(n);
        lcm = lcm_with(lcm, &n.abs());
    }
    if gcd.is_zero() {
        notes.push("All numbers are 0. Every number divides 0, so there is no greatest one; by convention gcd(0, 0) = 0.".into());
    } else if lcm.is_zero() {
        notes.push("The LCM is 0 because 0 is in the list: the only multiple of 0 is 0. The 0 does not change the GCD.".into());
    }
    if numbers.iter().any(Signed::is_negative) {
        notes.push("Minus signs do not change the GCD and LCM, which are never negative.".into());
    }
    Solution {
        answer: format!("GCD = {}, LCM = {}", short(&gcd), short(&lcm)),
        steps: steps::gcd_lcm(numbers, &gcd, &lcm, notes),
        gcd: Some(gcd.to_string()),
        lcm: Some(lcm.to_string()),
        ..Solution::default()
    }
}

fn extended(a: &BigInt, b: &BigInt, notes: &mut Vec<String>) -> Solution {
    let (g, s, t, rows) = euclid(&a.abs(), &b.abs());
    let (x, y) = (if a.is_negative() { -s } else { s }, if b.is_negative() { -t } else { t });
    let check = format!("{} × {} + {} × {} = {}", factor(a), factor(&x), factor(b), factor(&y), short(&g));
    let mut out = Solution {
        answer: format!("gcd = {}, x = {}, y = {}", short(&g), short(&x), short(&y)),
        steps: steps::extended(a, b, &rows, notes),
        ..Solution::default()
    };
    if g.is_zero() {
        notes.push("Both numbers are 0, so the gcd is 0 by convention and every x and y fit.".into());
    } else {
        out.x_step = Some((b / &g).to_string());
        out.y_step = Some((-(a / &g)).to_string());
        notes.push("x and y are not unique. This is the pair that the extended Euclidean algorithm gives; other tools can show another pair.".into());
    }
    out.gcd = Some(g.to_string());
    out.x = Some(x.to_string());
    out.y = Some(y.to_string());
    out.check = Some(check);
    out
}

fn modulo(operation: &'static str, request: &Request) -> Result<Solution, String> {
    let mut notes = Vec::new();
    let Some(a) = parse::single(request.numbers, "numbers", &mut notes)
        .map_err(|e| if e.contains("is not one number") { format!("{e} For a list, choose gcd_lcm.") } else { e })?
    else {
        return Err(format!("numbers is empty. Enter the whole number a for {operation}, such as 7."));
    };
    let exponent = parse::single(request.exponent, "exponent", &mut notes)?;
    let Some(modulus) = parse::single(request.modulus, "modulus", &mut notes)? else {
        return Err(format!("modulus is empty. {operation} needs the modulus m, a whole number that is not 0, such as 13."));
    };
    if modulus.is_zero() {
        return Err("modulus is 0. A remainder modulo 0 does not exist, because it would be a division by 0. Enter another modulus.".into());
    }
    let m = modulus.abs();
    let mut out = match (operation, exponent) {
        ("power", None) => return Err("exponent is empty. power needs the exponent b of a^b mod m, such as 128.".into()),
        ("power", Some(b)) => power(&a, &b, &modulus, &mut notes),
        ("mod", Some(_)) => {
            return Err("mod does not use an exponent. For a^b mod m choose power, or leave the exponent empty for a mod m.".into())
        }
        ("mod", None) => remainder(&a, &modulus, &mut notes),
        (_, unused) => {
            if unused.is_some() {
                notes.push("The exponent was not used, because inverse does not have one. For a^b mod m choose power.".into());
            }
            inverse(&a, &modulus, &mut notes)
        }
    };
    if m.is_one() {
        notes.push("Modulo 1 every number is 0, so the result is always 0.".into());
    } else if let Some(Some(r)) = out.result.as_ref().filter(|_| modulus.is_negative()) {
        // The sign of the modulus is the other convention, as in Python.
        let other = r.parse::<BigInt>().map(|r| if r.is_zero() { r } else { r - &m }).unwrap_or_default();
        notes.push(format!(
            "The modulus is negative. The result here is from 0 to {}, the same as for modulus {}. Python gives {}, with the sign of the modulus.",
            short(&(&m - 1)),
            short(&m),
            short(&other)
        ));
    }
    out.operation = operation;
    out.notes = notes;
    Ok(out)
}

fn remainder(a: &BigInt, m: &BigInt, notes: &mut Vec<String>) -> Solution {
    // Euclidean division: a = m × q + r with 0 <= r < |m|.
    let r = a.mod_floor(&m.abs());
    let q = (a - &r) / m;
    let truncated = a % m;
    if truncated != r {
        notes.push(format!(
            "The result of mod is never negative here. The % operator of C, C++, Java, JavaScript, Go and Rust gives {}, with the sign of the \
             first number.",
            short(&truncated)
        ));
    }
    Solution {
        read_as: format!("{} mod {}", short(a), short(m)),
        answer: format!("{} mod {} = {}", short(a), short(m), short(&r)),
        check: Some(format!("{} × {} + {} = {}", factor(m), factor(&q), short(&r), short(a))),
        result: Some(Some(r.to_string())),
        quotient: Some(q.to_string()),
        ..Solution::default()
    }
}

fn inverse(a: &BigInt, modulus: &BigInt, notes: &mut Vec<String>) -> Solution {
    let m = modulus.abs();
    let reduced = a.mod_floor(&m);
    let (g, _, t, rows) = euclid(&m, &reduced);
    let read_as = format!("inverse of {} modulo {}", short(a), short(modulus));
    let mut out = Solution { read_as, ..Solution::default() };
    let x = t.mod_floor(&m);
    let exists = g.is_one();
    out.steps = steps::inverse(a, &m, &reduced, &rows, exists.then_some((&t, &x)), notes);
    if !exists {
        out.answer = no_inverse(a, modulus, &g);
        out.result = Some(None);
        out.gcd = Some(g.to_string());
        return out;
    }
    let (q, _) = (a * &x).div_mod_floor(&m);
    out.answer = format!("The inverse of {} modulo {} is {}", short(a), short(modulus), short(&x));
    if !m.is_one() {
        out.check = Some(format!("{} × {} = {} = {} × {} + 1", factor(a), short(&x), short(&(a * &x)), short(&m), factor(&q)));
    }
    out.result = Some(Some(x.to_string()));
    out
}

fn power(a: &BigInt, b: &BigInt, modulus: &BigInt, notes: &mut Vec<String>) -> Solution {
    let m = modulus.abs();
    let read_as = format!("{}^{} mod {}", factor(a), factor(b), short(modulus));
    let mut out = Solution { ..Solution::default() };
    let mut base = a.mod_floor(&m);
    if b.is_negative() {
        let (g, _, t, _) = euclid(&m, &base);
        if !g.is_one() {
            out.answer = format!("{read_as} does not exist: {}", no_inverse(a, modulus, &g));
            out.read_as = read_as;
            out.result = Some(None);
            out.gcd = Some(g.to_string());
            notes.push("A negative exponent needs the inverse of the base.".into());
            return out;
        }
        base = t.mod_floor(&m);
        notes.push(format!("The exponent is negative, so this is the inverse of the base to the power {}.", short(&b.abs())));
    }
    let r = power_mod(&base, b.magnitude(), &m);
    if b.is_zero() && a.is_zero() && !m.is_one() {
        notes.push("0^0 is taken as 1, as in Python and most number theory.".into());
    }
    if a.is_negative() && b.is_even() && !b.is_zero() {
        notes.push(format!("The minus sign belongs to the base: this is {}^{}, not -({}^{}).", factor(a), factor(b), short(&a.abs()), factor(b)));
    }
    out.steps = steps::power(a, b, &m, &base, &r, notes);
    out.answer = format!("{read_as} = {}", short(&r));
    out.read_as = read_as;
    out.result = Some(Some(r.to_string()));
    out
}
