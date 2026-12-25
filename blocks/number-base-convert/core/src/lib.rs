//! Exact conversion of whole numbers and fractions between bases 2 to 36.
mod parse;
mod steps;
#[cfg(test)]
mod tests;

use num_bigint::BigUint;
use num_integer::Integer;
use num_traits::{One, Zero};
use serde::Serialize;

pub const MIN_BASE: u32 = 2;
pub const MAX_BASE: u32 = 36;
/// Characters of the number, with sign, prefix and separators.
pub const MAX_CHARS: usize = 10_000;
pub const DEFAULT_FRACTION_DIGITS: u32 = 32;
pub const MAX_FRACTION_DIGITS: u32 = 1_000;
pub const MIN_BITS: u32 = 2;
pub const MAX_BITS: u32 = 1_024;
/// Repeating digits are looked for among this many digits after the point.
pub const MAX_REPEATING: usize = 200;
/// The bases of to_base "common".
pub const COMMON: [u32; 4] = [2, 8, 10, 16];
pub const TWOS_COMPLEMENT: [&str; 3] = ["off", "encode", "decode"];

pub struct Input<'a> {
    pub number: &'a str,
    pub from_base: &'a str,
    pub to_base: &'a str,
    pub fraction_digits: Option<f64>,
    pub twos_complement: &'a str,
    pub bits: Option<f64>,
    pub group_digits: bool,
    pub steps: bool,
}

#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Converted {
    pub base: u32,
    pub name: String,
    pub digits: String,
    /// False if digits after the point were cut off.
    pub exact: bool,
    /// The exact value, with the digits that repeat forever in parentheses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeating: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct Conversion {
    /// The number as it was read: digits only, without prefix and separators.
    pub number: String,
    pub from_base: u32,
    pub results: Vec<Converted>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<String>>,
    pub notes: Vec<String>,
}

/// A value in lowest terms.
pub(crate) struct Value {
    negative: bool,
    num: BigUint,
    den: BigUint,
}

pub fn base_name(base: u32) -> Option<&'static str> {
    Some(match base {
        2 => "binary",
        3 => "ternary",
        8 => "octal",
        10 => "decimal",
        12 => "duodecimal",
        16 => "hexadecimal",
        _ => return None,
    })
}

/// "hexadecimal (base 16)" or "base 7"
pub(crate) fn base_label(base: u32) -> String {
    base_name(base).map_or_else(|| format!("base {base}"), |name| format!("{name} (base {base})"))
}

/// A base as a number or a common name. None if the text is something else.
fn read_base(s: &str) -> Option<u32> {
    let s = s.trim().to_ascii_lowercase();
    let s = s.strip_prefix("base").map_or(&s[..], |rest| rest.trim_start_matches([' ', '-', '_']));
    match s {
        "bin" | "binary" => Some(2),
        "oct" | "octal" => Some(8),
        "dec" | "decimal" => Some(10),
        "hex" | "hexadecimal" => Some(16),
        _ => s.parse().ok().filter(|b| (MIN_BASE..=MAX_BASE).contains(b)),
    }
}

/// Text from the user inside an error, shortened.
fn quoted(s: &str) -> String {
    let short: String = s.trim().chars().take(40).collect();
    format!("{short:?}")
}

fn whole(value: Option<f64>, default: Option<u32>, min: u32, max: u32, name: &str) -> Result<Option<u32>, String> {
    match value {
        None => Ok(default),
        Some(v) if v.fract() == 0.0 && v >= f64::from(min) && v <= f64::from(max) => Ok(Some(v as u32)),
        Some(v) => Err(format!("{name} must be a whole number from {min} to {max}, not {v}.")),
    }
}

pub fn convert(input: &Input) -> Result<Conversion, String> {
    let from = match input.from_base.trim() {
        "" => None,
        s if s.eq_ignore_ascii_case("auto") => None,
        s => Some(read_base(s).ok_or_else(|| format!("The base of the number (from_base) must be auto or a whole number from {MIN_BASE} to {MAX_BASE}, not {}.", quoted(s)))?),
    };
    let targets = match input.to_base.trim() {
        "" => COMMON.to_vec(),
        s if s.eq_ignore_ascii_case("common") => COMMON.to_vec(),
        s => vec![read_base(s).ok_or_else(|| format!("The target base (to_base) must be one whole number from {MIN_BASE} to {MAX_BASE}, or common for 2, 8, 10 and 16, not {}.", quoted(s)))?],
    };
    let digits = whole(input.fraction_digits, Some(DEFAULT_FRACTION_DIGITS), 0, MAX_FRACTION_DIGITS, "The number of digits after the point (fraction_digits)")?.unwrap_or(DEFAULT_FRACTION_DIGITS);
    let bits = whole(input.bits, None, MIN_BITS, MAX_BITS, "The number of bits (bits)")?;
    let mode = match input.twos_complement.trim().to_ascii_lowercase().as_str() {
        "" | "off" => "off",
        "encode" => "encode",
        "decode" => "decode",
        s => return Err(format!("twos_complement must be off, encode or decode, not {}.", quoted(s))),
    };

    let parsed = parse::parse(input.number, from)?;
    let mut value = value_of(&parsed);
    let mut notes = parsed.notes.clone();
    let mut bit_steps = None;
    let mut width = None;
    match (mode, bits) {
        ("off", None) => {}
        ("off", Some(_)) => return Err("The number of bits (bits) is only used for two's complement. Set twos_complement to encode (a number to its bit pattern) or decode (a bit pattern to its number), or leave bits empty.".into()),
        (_, None) => return Err("Two's complement needs the number of bits (bits), such as 8, 16, 32 or 64.".into()),
        ("encode", Some(n)) => {
            bit_steps = Some(encode(&mut value, n, &targets, &mut notes)?);
            width = Some(n);
        }
        (_, Some(n)) => bit_steps = Some(decode(&mut value, &parsed, n, &mut notes)?),
    }

    let mut results = Vec::with_capacity(targets.len());
    let mut endless = Vec::new();
    for &base in &targets {
        results.push(expand(&value, base, digits, width, input.group_digits, &mut notes, &mut endless));
    }
    if !endless.is_empty() {
        notes.push(endless_note(&endless, digits));
    }
    let steps = input.steps.then(|| steps::steps(&parsed, &value, &targets, bit_steps, &mut notes));
    Ok(Conversion { number: parsed.text(), from_base: parsed.base, results, steps, notes })
}

fn big(digits: &str, base: u32) -> BigUint {
    BigUint::parse_bytes(digits.as_bytes(), base).unwrap_or_default()
}

fn value_of(p: &parse::Parsed) -> Value {
    let base = BigUint::from(p.base);
    let start = big(&format!("{}{}", p.int, p.frac), p.base);
    let mut den = base.pow(p.frac.len() as u32);
    let mut num = start;
    if !p.rep.is_empty() {
        // 0.1(6) = (16 - 1) / 90
        let nines = base.pow(p.rep.len() as u32) - 1u32;
        num = num * &nines + big(&p.rep, p.base);
        den *= nines;
    }
    if !den.is_one() {
        let g = num.gcd(&den);
        num /= &g;
        den /= &g;
    }
    Value { negative: p.negative && !num.is_zero(), num, den }
}

/// Replaces the value by its bit pattern, read as an unsigned number.
fn encode(value: &mut Value, bits: u32, targets: &[u32], notes: &mut Vec<String>) -> Result<String, String> {
    if !value.den.is_one() {
        return Err("Two's complement is for whole numbers only. Remove the fraction, or set twos_complement to off.".into());
    }
    let half = BigUint::one() << (bits - 1);
    let fits = if value.negative { value.num <= half } else { value.num < half };
    if !fits {
        let range = if bits <= 64 { format!("-{half} to {}", &half - 1u32) } else { format!("-2^{0} to 2^{0} - 1", bits - 1) };
        let pattern = if !value.negative && value.num.bits() <= u64::from(bits) { " If it already is a bit pattern, set twos_complement to decode." } else { "" };
        return Err(format!("The number does not fit in {bits} bits, where two's complement holds {range}. Use more bits.{pattern}"));
    }
    if !value.negative {
        return Ok(format!("The number is not negative, so its two's complement is the number itself in {bits} bits"));
    }
    let pattern = (BigUint::one() << bits) - &value.num;
    let step = format!("Two's complement in {bits} bits: 2^{bits} - {} = {pattern}", value.num);
    *value = Value { negative: false, num: pattern, den: BigUint::one() };
    if targets.iter().any(|b| !b.is_power_of_two()) {
        notes.push(format!("The results show the {bits}-bit pattern. In a base that is not a power of two, such as decimal, that is the pattern read as an unsigned number."));
    }
    Ok(step)
}

/// Replaces a bit pattern by the signed number it stands for.
fn decode(value: &mut Value, p: &parse::Parsed, bits: u32, notes: &mut Vec<String>) -> Result<String, String> {
    if !value.den.is_one() {
        return Err("A two's complement bit pattern has no fraction. Remove it, or set twos_complement to off.".into());
    }
    if value.negative {
        return Err("A bit pattern has no minus sign. To get the pattern of a negative number, set twos_complement to encode.".into());
    }
    let needed = value.num.bits();
    if needed > u64::from(bits) {
        let binary = p.base == 10 && p.int.chars().all(|c| c < '2');
        let hint = if binary { " It was read as a decimal number; for a binary one, set the base of the number (from_base) to 2." } else { "" };
        return Err(format!("The bit pattern needs {needed} bits, more than the {bits} given (bits).{hint}"));
    }
    if needed < u64::from(bits) {
        // 1011 or 0xFB in more bits than it has: is its first bit the sign?
        let typed = p.int_len as u64 * u64::from(p.base.trailing_zeros());
        if p.base.is_power_of_two() && needed == typed && needed > 1 {
            notes.push(format!("The pattern was filled with zeros in front to {bits} bits, so it is not negative. If its own first bit is the sign, set bits to {needed}."));
        }
        return Ok(format!("The first of the {bits} bits is 0, so the number is not negative"));
    }
    let number = (BigUint::one() << bits) - &value.num;
    let step = format!("The first of the {bits} bits is 1, so the number is negative: {} - 2^{bits} = -{number}", value.num);
    *value = Value { negative: true, num: number, den: BigUint::one() };
    Ok(step)
}

/// Divides out p as often as possible. Squaring p keeps this to a few dozen divisions.
fn remove_factor(n: BigUint, p: &BigUint) -> (u64, BigUint) {
    let (q, r) = n.div_rem(p);
    if !r.is_zero() {
        return (0, n);
    }
    let (k, rest) = remove_factor(q, &(p * p));
    let (q, r) = rest.div_rem(p);
    if r.is_zero() {
        (2 * k + 2, q)
    } else {
        (2 * k + 1, rest)
    }
}

/// How many digits come before the repeating ones, and whether none repeat.
fn length_before_repeat(den: &BigUint, base: u32) -> (u64, bool) {
    let mut rest = den.clone();
    let mut longest = 0;
    let mut b = base;
    for p in [2u32, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31] {
        let mut in_base = 0u64;
        while b % p == 0 {
            b /= p;
            in_base += 1;
        }
        if in_base > 0 {
            let (k, r) = remove_factor(rest, &BigUint::from(p));
            rest = r;
            longest = longest.max(k.div_ceil(in_base));
        }
    }
    (longest, rest.is_one())
}

fn digit(n: u32) -> char {
    char::from_digit(n, 36).unwrap_or('?').to_ascii_uppercase()
}

/// Whole-number digits in groups counted from the right.
fn grouped(s: &str, base: u32) -> String {
    let size = if matches!(base, 8 | 10) { 3 } else { 4 };
    let n = s.chars().count();
    let mut out = String::with_capacity(n + n / size);
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (n - i) % size == 0 {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

fn cut_off(max: u32) -> String {
    match max {
        0 => "They are cut off at the point, not rounded.".into(),
        1 => "They are cut off after 1 digit, not rounded.".into(),
        n => format!("They are cut off after {n} digits, not rounded."),
    }
}

const NOT_ZERO: &str = " All digits shown are 0, but the number is not zero.";

/// One note for all bases in which the digits repeat, with whether only zeros are shown.
fn endless_note(bases: &[(u32, bool)], max: u32) -> String {
    let list: Vec<String> = bases.iter().map(|(b, _)| b.to_string()).collect();
    let names = match list.split_last() {
        Some((last, first)) if !first.is_empty() => format!("bases {} and {last}", first.join(", ")),
        _ => format!("base {}", list.concat()),
    };
    let zero = if bases.iter().all(|(_, zero)| *zero) { NOT_ZERO } else { "" };
    format!("In {names} the digits after the point repeat forever. {}{zero}", cut_off(max))
}

#[allow(clippy::too_many_arguments)]
fn expand(value: &Value, base: u32, max_digits: u32, width: Option<u32>, group: bool, notes: &mut Vec<String>, endless: &mut Vec<(u32, bool)>) -> Converted {
    let (whole, mut rest) = value.num.div_rem(&value.den);
    let mut int = whole.to_str_radix(base).to_uppercase();
    if let Some(bits) = width.filter(|_| base.is_power_of_two()) {
        let len = bits.div_ceil(base.trailing_zeros()) as usize;
        int = format!("{}{int}", "0".repeat(len.saturating_sub(int.len())));
    }
    if group {
        int = grouped(&int, base);
    }
    let sign = if value.negative { "-" } else { "" };
    let name = base_name(base).map_or_else(|| format!("base {base}"), String::from);
    if rest.is_zero() {
        return Converted { base, name, digits: format!("{sign}{int}"), exact: true, repeating: None };
    }

    let (before, ends) = length_before_repeat(&value.den, base);
    let max = max_digits as usize;
    let exact = ends && before <= u64::from(max_digits);
    let wanted = if exact { before as usize } else { max };
    let look = !ends && before < MAX_REPEATING as u64;
    let mut frac = String::new();
    let mut start: Option<BigUint> = None;
    let mut period = None;
    for i in 0..wanted.max(if look { MAX_REPEATING + 1 } else { 0 }) {
        if look && period.is_none() {
            if i as u64 == before {
                start = Some(rest.clone());
            } else if start.as_ref() == Some(&rest) {
                period = Some(i);
            }
        }
        if i >= wanted && (period.is_some() || i >= MAX_REPEATING) {
            break;
        }
        let (d, r) = (rest * base).div_rem(&value.den);
        frac.push(digit(d.iter_u32_digits().next().unwrap_or(0)));
        rest = r;
    }
    // Only ASCII digits, so byte positions are safe.
    let repeating = period.filter(|end| *end <= MAX_REPEATING).map(|end| format!("{sign}{int}.{}({})", &frac[..before as usize], &frac[before as usize..end]));
    let shown = &frac[..wanted];
    let point = if shown.is_empty() { "" } else { "." };
    let digits = format!("{sign}{int}{point}{shown}");
    let only_zeros = whole.is_zero() && shown.chars().all(|c| c == '0');
    if !ends {
        endless.push((base, only_zeros));
    } else if !exact {
        let more = if before <= u64::from(MAX_FRACTION_DIGITS) {
            format!("Set the digits after the point (fraction_digits) to {before} to see all.")
        } else {
            format!("That is more than the limit of {MAX_FRACTION_DIGITS}.")
        };
        let zero = if only_zeros { NOT_ZERO } else { "" };
        notes.push(format!("In base {base} the exact value has {before} digit{} after the point. {} {more}{zero}", if before == 1 { "" } else { "s" }, cut_off(max_digits)));
    }
    Converted { base, name, digits, exact, repeating }
}

impl Conversion {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let mut out = String::new();
        for r in &self.results {
            let cut = if r.exact { "" } else { "..." };
            let mut label = r.name.clone();
            if let Some(first) = label.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            if !label.starts_with("Base") {
                label.push_str(&format!(" (base {})", r.base));
            }
            match &r.repeating {
                Some(exact) => out.push_str(&format!("{label}: {exact}\n  = {}{cut}\n", r.digits)),
                None => out.push_str(&format!("{label}: {}{cut}\n", r.digits)),
            }
        }
        let mut number: String = self.number.chars().take(60).collect();
        if number.len() < self.number.len() {
            number.push_str(&format!("... ({} characters)", self.number.len()));
        }
        out.push_str(&format!("\nNumber read as {}: {number}\n", base_label(self.from_base)));
        if self.results.iter().any(|r| r.repeating.is_some()) {
            out.push_str("Digits in parentheses repeat forever.\n");
        }
        for note in &self.notes {
            out.push_str(&format!("\nNote: {note}\n"));
        }
        if let Some(steps) = self.steps.as_ref().filter(|s| !s.is_empty()) {
            out.push_str(&format!("\nSteps\n{}\n", steps.join("\n")));
        }
        out.trim_end().to_string()
    }
}
