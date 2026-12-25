//! The written method: place values into decimal, repeated division and multiplication out of it.
use crate::{digit, length_before_repeat, parse::Parsed, Value};
use num_bigint::BigUint;
use num_integer::Integer;
use num_traits::Zero;

pub const MAX_DIGITS: usize = 40;
pub const MAX_WHOLE_BITS: u64 = 64;
pub const MAX_FRACTION_LINES: usize = 16;

/// A value in decimal if it ends within 40 digits, otherwise as a fraction.
fn decimal(num: &BigUint, den: &BigUint) -> String {
    let (whole, mut rest) = num.div_rem(den);
    if rest.is_zero() {
        return whole.to_string();
    }
    let (n, ends) = length_before_repeat(den, 10);
    if !ends || n > MAX_DIGITS as u64 {
        return format!("{num}/{den}");
    }
    let mut out = format!("{whole}.");
    for _ in 0..n {
        let (d, r) = (rest * 10u32).div_rem(den);
        out.push(digit(d.iter_u32_digits().next().unwrap_or(0)));
        rest = r;
    }
    out
}

/// "15 (F)" for digits that are letters.
fn named(d: u32) -> String {
    if d < 10 { d.to_string() } else { format!("{d} ({})", digit(d)) }
}

pub fn steps(p: &Parsed, value: &Value, targets: &[u32], bit_step: Option<String>, notes: &mut Vec<String>) -> Vec<String> {
    let whole = &value.num / &value.den;
    if p.int.len() + p.frac.len() + p.rep.len() > MAX_DIGITS || whole.bits() > MAX_WHOLE_BITS {
        let what = if bit_step.is_some() { "numbers and bit patterns" } else { "numbers" };
        notes.push(format!("Steps are only shown for {what} of at most {MAX_DIGITS} digits with a whole part below 2^{MAX_WHOLE_BITS}."));
        return Vec::new();
    }
    let mut out = Vec::new();
    // The typed number, before any two's complement.
    let typed = crate::value_of(p);
    let typed_sign = if typed.negative { "-" } else { "" };
    if !p.rep.is_empty() {
        out.push(format!("As a fraction in decimal digits: {} = {typed_sign}{}/{}", p.text(), typed.num, typed.den));
    } else if p.base != 10 {
        let mut terms = Vec::new();
        for (i, c) in p.int.chars().chain(p.frac.chars()).enumerate() {
            let power = p.int.len() as i64 - 1 - i as i64;
            terms.push(format!("{}×{}^{power}", c.to_digit(36).unwrap_or(0), p.base));
        }
        let (open, close) = if typed.negative { ("-(", ")") } else { ("", "") };
        out.push(format!("To decimal: {open}{}{close} = {typed_sign}{}", terms.join(" + "), decimal(&typed.num, &typed.den)));
    }
    out.extend(bit_step);
    if value.negative && targets.iter().any(|b| *b != 10) {
        out.push("Convert without the minus sign and put it back at the end.".into());
    }
    for &base in targets.iter().filter(|b| **b != 10) {
        out.push(format!("To base {base}:"));
        let mut n = whole.clone();
        if n.is_zero() {
            out.push("  The whole part is 0".into());
        } else {
            let mut count = 0;
            while !n.is_zero() {
                let (q, r) = n.div_rem(&BigUint::from(base));
                let r = r.iter_u32_digits().next().unwrap_or(0);
                out.push(format!("  {n} ÷ {base} = {q} remainder {}", named(r)));
                n = q;
                count += 1;
            }
            if count > 1 {
                out.push(format!("  Remainders from last to first: {}", whole.to_str_radix(base).to_uppercase()));
            }
        }
        let mut rest = &value.num % &value.den;
        if rest.is_zero() {
            continue;
        }
        let mut digits = String::new();
        while !rest.is_zero() && digits.len() < MAX_FRACTION_LINES {
            let g = rest.gcd(&value.den);
            let (a, b) = (&rest / &g, &value.den / &g);
            let product = &rest * base;
            let (d, r) = product.div_rem(&value.den);
            let d = d.iter_u32_digits().next().unwrap_or(0);
            let g = product.gcd(&value.den);
            out.push(format!("  {} × {base} = {}, whole part {}", decimal(&a, &b), decimal(&(&product / &g), &(&value.den / &g)), named(d)));
            digits.push(digit(d));
            rest = r;
        }
        let more = if rest.is_zero() { "" } else { "... and so on" };
        out.push(format!("  Whole parts from first to last: 0.{digits}{more}"));
    }
    out
}
