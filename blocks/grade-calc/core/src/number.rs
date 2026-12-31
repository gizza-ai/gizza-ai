//! Reads single numbers, grades and weights. Everything is an exact fraction.
use num_bigint::{BigInt, BigUint};
use num_rational::BigRational;
use num_traits::{Signed, Zero};

pub type Q = BigRational;

const MAX_DIGITS: usize = 9;

pub fn int(n: u32) -> Q {
    Q::from_integer(BigInt::from(n))
}

/// Adds halves of the list instead of one number at a time: with 200 different
/// denominators the sum has thousands of digits, and each step reduces the fraction.
pub fn sum(list: &[Q]) -> Q {
    match list {
        [] => Q::zero(),
        [one] => one.clone(),
        _ => {
            let (a, b) = list.split_at(list.len() / 2);
            sum(a) + sum(b)
        }
    }
}

/// For messages: at most 60 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(60) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Round {
    Nearest,
    Up,
}

/// Decimal text without zeros at the end. Halves round away from zero.
pub fn decimal(q: &Q, places: u32, round: Round) -> String {
    // On whole numbers, because a product of fractions is reduced first, which is slow.
    let scaled = q.numer().magnitude() * BigUint::from(10u32).pow(places);
    let mut n = &scaled / q.denom().magnitude();
    let rest = scaled - &n * q.denom().magnitude();
    let negative = q.is_negative();
    let away = match round {
        Round::Nearest => &rest * 2u32 >= *q.denom().magnitude(),
        Round::Up => !negative && !rest.is_zero(),
    };
    if away {
        n += 1u32;
    }
    let digits = format!("{:0>w$}", n.to_string(), w = places as usize + 1);
    let (whole, fraction) = digits.split_at(digits.len() - places as usize);
    let fraction = fraction.trim_end_matches('0');
    let sign = if negative && !n.is_zero() { "-" } else { "" };
    if fraction.is_empty() {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole}.{fraction}")
    }
}

/// True if `decimal` with this many places drops nothing.
pub fn exact(q: &Q, places: u32) -> bool {
    (q.numer().magnitude() * BigUint::from(10u32).pow(places) % q.denom().magnitude()).is_zero()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Plain,
    Percent,
    /// 45/50. The value is already the percentage.
    Points,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Value {
    pub text: String,
    pub q: Q,
    pub kind: Kind,
    /// The 50 of 45/50.
    pub out_of: Option<Q>,
}

pub fn is_letter_grade(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some('A'..='F' | 'a'..='f'))
        && match chars.next() {
            None => true,
            Some('+' | '-' | '−' | '–') => chars.next().is_none(),
            _ => false,
        }
}

pub fn letter_error(s: &str) -> String {
    format!(
        "\"{s}\" is a letter grade. The percentage behind a letter differs between schools, so look it up in your syllabus and enter that number, for example 90."
    )
}

/// The same signs and words written in different ways.
pub fn tidy(s: &str) -> String {
    let s: String = s
        .trim()
        .chars()
        .map(|c| match c {
            '∕' | '⁄' | '÷' => '/',
            '％' => '%',
            c if c.is_whitespace() => ' ',
            c => c,
        })
        .collect();
    let words: Vec<&str> = s.split(' ').filter(|w| !w.is_empty()).collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let word = words[i];
        let lower = word.to_lowercase();
        // No value is this long. Without the limit, "1 % % %…" is read again for every sign.
        let after_value = out.last().is_some_and(|p| p.len() <= 100 && (is_number_like(p) || p == "-"));
        let number_at = |k: usize| words.get(k).is_some_and(|w| is_number_like(w));
        let last = out.last_mut();
        match (last, lower.as_str()) {
            (Some(p), "/") if after_value && number_at(i + 1) => p.push('/'),
            (Some(p), "of") if after_value && number_at(i + 1) => p.push('/'),
            (Some(p), "out") if after_value && words.get(i + 1).is_some_and(|w| w.eq_ignore_ascii_case("of")) && number_at(i + 2) => {
                p.push('/');
                i += 1;
            }
            (Some(p), "%" | "percent") if after_value => p.push('%'),
            // "45 /50" and "45/ 50"
            (Some(p), _) if (after_value && word.starts_with('/') && is_number_like(&word[1..])) || (p.ends_with('/') && is_number_like(word)) => {
                p.push_str(word)
            }
            _ => out.push(word.to_string()),
        }
        i += 1;
    }
    out.join(" ")
}

/// Starts like a number and has no letters: 45, 45/50, 87,5%, .25
pub fn is_number_like(s: &str) -> bool {
    let body = s.trim_start_matches(['+', '-', '−', '–']);
    body.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == ',')
        && body.contains(|c: char| c.is_ascii_digit())
        && body.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '%' | '/' | '-' | '–' | '+'))
}

/// One number of at least 0. `points`: it is one side of 45/50.
pub fn number(s: &str, what: &str, points: bool, notes: &mut Vec<String>) -> Result<Q, String> {
    let s = s.trim();
    let shown = shorten(s);
    let bad = || Err(format!("{what}: \"{shown}\" is not a number I can read. Write it like 88, 88.5, 88% or 45/50."));
    if s.is_empty() {
        return Err(format!("{what}: a number is missing. Write it like 88, 88.5, 88% or 45/50."));
    }
    if is_letter_grade(s) {
        return Err(format!("{what}: {}", letter_error(s)));
    }
    if s.starts_with(['-', '−', '–']) && is_number_like(s) {
        return Err(format!("{what}: \"{shown}\" is negative. It must be 0 or more."));
    }
    let body = s.strip_prefix('+').unwrap_or(s);
    if !body.contains(|c: char| c.is_ascii_digit()) || !body.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') {
        return bad();
    }
    let commas = body.matches(',').count();
    let plain = if commas == 0 {
        body.to_string()
    } else {
        let (head, tail) = body.split_once(',').unwrap_or((body, ""));
        let whole = body.split('.').next().unwrap_or(body);
        let mut groups = whole.split(',');
        let first = groups.next().unwrap_or("");
        let thousands = whole.matches(',').count() == commas
            && (1..=3).contains(&first.len())
            && !first.starts_with('0')
            && groups.all(|g| g.len() == 3);
        let fraction = commas == 1 && !body.contains('.') && !head.is_empty() && !tail.is_empty();
        if thousands && fraction && !points {
            return Err(format!(
                "{what}: \"{shown}\" could be {} or {}. Write it without the comma.",
                body.replace(',', ""),
                body.replace(',', ".")
            ));
        }
        let read = if thousands {
            body.replace(',', "")
        } else if fraction {
            body.replace(',', ".")
        } else {
            return bad();
        };
        if fraction {
            notes.push(format!("\"{shown}\" was read as {read}."));
        }
        read
    };
    let (whole, fraction) = plain.split_once('.').unwrap_or((&plain, ""));
    if fraction.contains('.') {
        return bad();
    }
    if whole.len() > MAX_DIGITS || fraction.len() > MAX_DIGITS {
        return Err(format!("{what}: \"{shown}\" is too long. Use at most {MAX_DIGITS} digits before and {MAX_DIGITS} after the decimal point."));
    }
    let digits: BigInt = format!("0{whole}{fraction}").parse().map_err(|_| format!("{what}: \"{shown}\" is not a number."))?;
    Ok(Q::new(digits, BigInt::from(10).pow(fraction.len() as u32)))
}

/// A grade or weight: 88, 88% or 45/50.
pub fn value(s: &str, what: &str, notes: &mut Vec<String>) -> Result<Value, String> {
    let text = tidy(s);
    if is_letter_grade(&text) {
        return Err(format!("{what}: {}", letter_error(&text)));
    }
    let lower = text.to_lowercase();
    let mut body = lower.as_str();
    let mut points = false;
    for word in [" points", " point", " pts", " pt"] {
        if let Some(rest) = body.strip_suffix(word) {
            body = rest;
            points = true;
        }
    }
    let shown = shorten(&text);
    if let Some((got, max)) = body.split_once('/') {
        if got.contains('%') || max.contains('%') {
            return Err(format!("{what}: \"{shown}\" mixes points and a percent sign. Write 45/50 or 90%."));
        }
        let got = number(got, what, true, notes)?;
        let max = number(max, what, true, notes)?;
        if max.is_zero() {
            return Err(format!("{what}: \"{shown}\" has 0 possible points. Write the points earned, a slash and the points possible, like 45/50."));
        }
        let q = got / &max * int(100);
        return Ok(Value { text, q, kind: Kind::Points, out_of: Some(max) });
    }
    if points {
        return Err(format!("{what}: \"{shown}\" needs the points possible too. Write it like 45/50."));
    }
    if let Some(rest) = body.strip_suffix('%') {
        return Ok(Value { q: number(rest, what, false, notes)?, text, kind: Kind::Percent, out_of: None });
    }
    Ok(Value { q: number(body, what, false, notes)?, text, kind: Kind::Plain, out_of: None })
}
