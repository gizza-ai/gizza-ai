//! The written steps. They are left out for long input, with a note.
use crate::{euclid, factor, is_short, lcm_with, short, Row, STEP_DIGITS, STEP_NUMBERS};
use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, Zero};

fn too_long(notes: &mut Vec<String>) -> Vec<String> {
    notes.push(format!("The steps are shown for numbers of up to {STEP_DIGITS} digits, and for up to {STEP_NUMBERS} numbers."));
    Vec::new()
}

fn division(row: &Row) -> String {
    format!("{} = {} × {} + {}", row.a, row.q, row.b, row.r)
}

pub fn gcd_lcm(numbers: &[BigInt], gcd: &BigInt, lcm: &BigInt, notes: &mut Vec<String>) -> Vec<String> {
    if numbers.len() > STEP_NUMBERS || !numbers.iter().all(is_short) {
        return too_long(notes);
    }
    let sizes: Vec<BigInt> = numbers.iter().map(Signed::abs).collect();
    if gcd.is_zero() {
        return Vec::new();
    }
    if let [a, b] = sizes.as_slice() {
        let (large, small) = if a >= b { (a, b) } else { (b, a) };
        if small.is_zero() {
            return vec![format!("gcd({large}, 0) = {gcd}, because {large} divides both numbers")];
        }
        let mut out: Vec<String> = euclid(large, small).3.iter().map(division).collect();
        out.push(format!("The last divisor, {gcd}, leaves no remainder, so it is the GCD"));
        out.push(format!("LCM = {a} × {b} ÷ {gcd} = {}", short(lcm)));
        return out;
    }
    let mut out = Vec::new();
    let (mut g, mut l) = (sizes[0].clone(), sizes[0].clone());
    for n in &sizes[1..] {
        let (next_g, next_l) = (g.gcd(n), lcm_with(l.clone(), n));
        out.push(format!("gcd({g}, {n}) = {next_g}; lcm({}, {n}) = {}", short(&l), short(&next_l)));
        (g, l) = (next_g, next_l);
    }
    out
}

/// Each remainder as a sum of multiples of the two numbers at the start.
fn combinations(rows: &[Row]) -> Vec<String> {
    let Some(first) = rows.first() else { return Vec::new() };
    let line = |row: &Row| {
        let so = if row.r.is_zero() {
            String::new()
        } else {
            format!(", so {} = {} × {} + {} × {}", row.r, first.a, factor(&row.s), first.b, factor(&row.t))
        };
        division(row) + &so
    };
    rows.iter().map(line).collect()
}

pub fn extended(a: &BigInt, b: &BigInt, rows: &[Row], notes: &mut Vec<String>) -> Vec<String> {
    if !is_short(a) || !is_short(b) {
        return too_long(notes);
    }
    let mut out = combinations(rows);
    if let Some(last) = rows.last() {
        out.push(format!("The last divisor, {}, leaves no remainder, so it is the gcd", last.b));
    }
    for (n, name, size) in [(a, "a", "x"), (b, "b", "y")] {
        if n.is_negative() {
            out.push(format!("{name} is negative: the steps use {}, and {size} changes its sign", n.abs()));
        }
    }
    out
}

/// `found` is the coefficient of a from the algorithm and the inverse, if there is one.
pub fn inverse(a: &BigInt, m: &BigInt, reduced: &BigInt, rows: &[Row], found: Option<(&BigInt, &BigInt)>, notes: &mut Vec<String>) -> Vec<String> {
    if m.is_one() {
        return Vec::new();
    }
    if !is_short(a) || !is_short(m) {
        return too_long(notes);
    }
    let mut out = Vec::new();
    if a != reduced {
        out.push(format!("Reduce first: {a} mod {m} = {reduced}"));
    }
    out.extend(combinations(rows));
    if let Some((t, x)) = found {
        out.push(if t == x {
            format!("The factor of {reduced} is the inverse: {x}")
        } else {
            format!("The factor of {reduced} is the inverse: {t}, and {t} mod {m} = {x}")
        });
    } else if let Some(last) = rows.last() {
        out.push(format!("The last divisor, {}, leaves no remainder, so it is the gcd. It is not 1", last.b));
    }
    out
}

/// Square-and-multiply from the lowest bit. `base` is reduced, and inverted for a negative exponent.
pub fn power(a: &BigInt, b: &BigInt, m: &BigInt, base: &BigInt, result: &BigInt, notes: &mut Vec<String>) -> Vec<String> {
    if m.is_one() {
        return Vec::new();
    }
    if ![a, b, m].into_iter().all(is_short) {
        return too_long(notes);
    }
    if b.is_zero() {
        return vec![format!("Any number to the power 0 is 1, and 1 mod {m} = 1")];
    }
    let mut out = Vec::new();
    let b = b.abs();
    let reduced = a.mod_floor(m);
    if *a != reduced {
        out.push(format!("Reduce the base: {a} mod {m} = {reduced}"));
    }
    if *base != reduced {
        out.push(format!("The inverse of {reduced} modulo {m} is {base}, so calculate {base}^{b}"));
    }
    let bits = b.magnitude().to_str_radix(2);
    out.push(format!("The exponent {b} is {bits} in binary. Square the base once per bit, from the last bit, and multiply where the bit is 1"));
    let mut square = base.clone();
    let mut product = BigInt::one();
    let mut exponent = BigInt::one();
    for (i, bit) in bits.bytes().rev().enumerate() {
        let mut line = if i == 0 {
            format!("{base}^1 = {square}")
        } else {
            let next = (&square * &square).mod_floor(m);
            let line = format!("{base}^{exponent} ≡ {square} × {square} ≡ {next}");
            square = next;
            line
        };
        if bit == b'1' {
            let next = (&product * &square).mod_floor(m);
            line += &format!("; bit 1: product = {product} × {square} ≡ {next}");
            product = next;
        } else {
            line += "; bit 0";
        }
        out.push(line);
        exponent *= 2;
    }
    out.push(format!("The product is the result: {result}"));
    debug_assert_eq!(product, *result);
    out
}
