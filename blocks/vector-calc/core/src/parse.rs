//! Reads a vector or a number. Accepted forms, and nothing else:
//! `1, 2, 3` and `1,2,3`; `1,5; 2,5`; `1 2 3`; each with or without brackets; `2i - 3j + k`.
use crate::num::{finite_decimal, Rat};
use gizza_ai_number_text::{read, shorten};
use num_bigint::BigInt;
use num_traits::{Signed, Zero};

pub const MAX_LENGTH: usize = 10;
pub const MAX_CHARS: usize = 1000;
const MAX_NUMBER: usize = 40;
const MAX_DIGITS: usize = 30;
const MAX_POWER: u32 = 50;

const FORMS: &str = "Write for example (1, 2, 3), 1 2 3 or 2i - 3j + k.";

#[derive(Clone, Debug, PartialEq)]
pub struct Num {
    pub value: Rat,
    /// The number as it was read: `-1.5`, `1/3`, `1.6e-19`.
    pub text: String,
    pub fraction: bool,
    pub decimal: bool,
}

#[derive(Clone, Debug)]
pub struct Vector {
    pub parts: Vec<Num>,
    /// Written with i, j and k: a letter that is missing is 0.
    pub basis: bool,
    pub notes: Vec<String>,
}

impl Num {
    pub fn zero() -> Num {
        Num { value: Rat::zero(), text: "0".into(), fraction: false, decimal: false }
    }
}

/// One element with the separator that it used and, for `1,500` or `1.500`, number-text's note.
struct Element {
    num: Num,
    raw: String,
    mark: Option<char>,
    note: Option<String>,
}

fn tidy(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}'))
        .map(|c| match c {
            '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' | '\u{fe63}' | '\u{ff0d}' => '-',
            c => c,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

pub fn vector(text: &str) -> Result<Vector, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("This is longer than {MAX_CHARS} characters. A vector has 2 to {MAX_LENGTH} numbers."));
    }
    let text = tidy(text);
    let inner = unwrap(&text)?;
    if inner.contains('=') {
        return Err(format!("Enter only the vector, without a name or \"=\". {FORMS}"));
    }
    let (inner, letters) = basis_letters(inner)?;
    let (elements, basis) = if letters { (basis(&inner)?, true) } else { (list(&inner)?, false) };
    let notes = marks(&elements)?.into_iter().collect();
    let parts = elements.into_iter().map(|e| e.num).collect();
    Ok(Vector { parts, basis, notes })
}

/// One number for scaling, and a note if it can mean something else.
pub fn scalar(text: &str) -> Result<(Num, Option<String>), String> {
    if text.chars().count() > MAX_CHARS {
        return Err("This is too long for one number.".into());
    }
    let text = tidy(text);
    let e = element(&text, true).map_err(|e| format!("{e} Enter one number, such as 3, -2.5 or 1/2."))?;
    let note = marks(std::slice::from_ref(&e))?;
    Ok((e.num, note))
}

fn no_functions(text: &str) -> String {
    format!("Roots, π and functions are not read. Write a decimal such as 1.41421356 or a fraction such as 1/3, not \"{}\".", shorten(text, 40))
}

/// Takes off one pair of brackets.
fn unwrap(text: &str) -> Result<&str, String> {
    const PAIRS: [(char, char); 5] = [('(', ')'), ('[', ']'), ('<', '>'), ('{', '}'), ('⟨', '⟩')];
    let any = |c: char| PAIRS.iter().any(|(o, e)| c == *o || c == *e);
    let inner = PAIRS
        .iter()
        .find_map(|(open, close)| text.strip_prefix(*open)?.strip_suffix(*close))
        .unwrap_or(text);
    if !inner.contains(any) {
        return Ok(inner.trim());
    }
    if text.contains("sqrt") {
        return Err(no_functions(text));
    }
    let opened = text.chars().filter(|c| PAIRS.iter().any(|(o, _)| c == o)).count();
    let closed = text.chars().filter(|c| PAIRS.iter().any(|(_, e)| c == e)).count();
    Err(if opened > 1 && closed > 1 {
        "Enter one vector in each field, with at most one pair of brackets, such as (1, 2, 3).".into()
    } else if opened == 1 && closed == 1 {
        "Only the vector can be in this field, in matching brackets and with nothing before or after them, such as (1, 2, 3).".into()
    } else {
        "The brackets do not match. Write for example (1, 2, 3), or leave them out.".into()
    })
}

/// Writes î, ĵ and k̂ as plain letters. True if the text uses i, j and k.
fn basis_letters(text: &str) -> Result<(String, bool), String> {
    let plain: String = text
        .replace('î', "i")
        .replace('ĵ', "j")
        .replace("i\u{302}", "i")
        .replace("j\u{302}", "j")
        .replace("k\u{302}", "k");
    let other = plain.chars().find(|c| (c.is_alphabetic() && !matches!(c, 'i' | 'j' | 'k' | 'e' | 'E')) || matches!(c, '√' | '^' | '°' | '%'));
    if let Some(c) = other {
        if matches!(c, '√' | 'π') || plain.contains("sqrt") || plain.contains("pi") {
            return Err(no_functions(text));
        }
        return Err(format!("\"{c}\" in \"{}\" is not understood. {FORMS}", shorten(text, 40)));
    }
    let letters = plain.contains(['i', 'j', 'k']);
    Ok((plain, letters))
}

fn basis(text: &str) -> Result<Vec<Element>, String> {
    let mut found: [Option<Element>; 3] = [None, None, None];
    let mut rest = text;
    let mut first = true;
    while let Some(at) = rest.find(['i', 'j', 'k']) {
        let (before, after) = rest.split_at(at);
        let letter = after.chars().next().unwrap_or('i');
        rest = &after[letter.len_utf8()..];
        let slot = match letter {
            'i' => 0,
            'j' => 1,
            _ => 2,
        };
        let mut before = before.trim();
        if !first {
            before = match before.strip_prefix('+') {
                Some(b) => b.trim_start(),
                None if before.starts_with('-') => before,
                None => return Err(format!("There is no + or - before \"{}{letter}\". Write for example 2i - 3j + k.", shorten(before, 40))),
            };
        }
        first = false;
        let product = before.strip_suffix(['*', '·', '×']).map(str::trim_end);
        let number = match product.unwrap_or(before) {
            "" if product.is_none() => "1",
            "+" if product.is_none() => "1",
            "-" if product.is_none() => "-1",
            n => n,
        };
        // 3 + 2i: a term without a letter
        if let Some((term, _)) = number.trim_start_matches(['+', '-']).split_once([' ', '+', '-']).filter(|(t, r)| !t.is_empty() && !t.ends_with(['e', 'E', '/']) && r.contains(|c: char| c.is_ascii_digit()) && number.contains(['+', '-'])) {
            return Err(no_letter(term));
        }
        let e = element(number, true).map_err(|e| format!("Before {letter}: {e}"))?;
        if found[slot].replace(e).is_some() {
            return Err(format!("{letter} occurs twice. Write each of i, j and k once, such as 2i - 3j + k."));
        }
    }
    if !rest.trim().is_empty() {
        return Err(no_letter(rest.trim()));
    }
    let length = if found[2].is_some() { 3 } else { 2 };
    let zero = || Element { num: Num::zero(), raw: String::new(), mark: None, note: None };
    Ok(found.into_iter().take(length).map(|e| e.unwrap_or_else(zero)).collect())
}

fn no_letter(term: &str) -> String {
    format!("\"{}\" has no i, j or k behind it. Write for example 2i - 3j + k. Complex numbers are not supported.", shorten(term, 40))
}

fn list(text: &str) -> Result<Vec<Element>, String> {
    let semicolons = text.contains(';');
    let parts: Vec<&str> = if semicolons {
        text.split(';').map(str::trim).collect()
    } else if text.contains(',') {
        comma_spacing(text)?;
        text.split(',').map(str::trim).collect()
    } else {
        text.split_whitespace().collect()
    };
    if parts.len() > 1 && parts.iter().any(|p| p.is_empty()) {
        return Err(format!("A number is missing: there is a separator with nothing before or after it. {FORMS}"));
    }
    if !(2..=MAX_LENGTH).contains(&parts.len()) {
        let count = if parts.len() == 1 { "1 number".into() } else { format!("{} numbers", parts.len()) };
        return Err(match parts.first() {
            None | Some(&"") => format!("There are no numbers. {FORMS}"),
            Some(p) if parts.len() == 1 => match element(p, false) {
                Ok(_) => format!("This is {count}. A vector needs 2 to {MAX_LENGTH}, such as (1, 2, 3)."),
                Err(e) => format!("{e} {FORMS}"),
            },
            _ => format!("This has {count}. A vector can have 2 to {MAX_LENGTH}."),
        });
    }
    let mut elements = Vec::with_capacity(parts.len());
    for (i, part) in parts.iter().enumerate() {
        elements.push(element(part, semicolons).map_err(|e| format!("Number {}: {e}", i + 1))?);
    }
    if !semicolons && !text.contains(',') {
        mixed_number(&elements, &parts)?;
    }
    if !semicolons {
        if let Some(note) = pairs(&parts, text) {
            elements[0].note.get_or_insert(note);
        }
    }
    Ok(elements)
}

/// `1,5, 2,5`: the commas with and without a space seem to mean different things.
fn comma_spacing(text: &str) -> Result<(), String> {
    let chars: Vec<char> = text.chars().collect();
    let space = |i: Option<usize>| i.and_then(|i| chars.get(i)).is_some_and(|c| c.is_whitespace());
    let commas = (0..chars.len()).filter(|i| chars[*i] == ',');
    let spaced: Vec<bool> = commas.map(|i| space(i.checked_sub(1)) || space(Some(i + 1))).collect();
    let advice = "Write decimals with a point (1.5, 2.5), or put semicolons between the numbers (1,5; 2,5).";
    if spaced.contains(&true) && spaced.contains(&false) {
        return Err(format!("Some commas have a space and some do not, so it is not clear which are decimal commas. {advice}"));
    }
    if !spaced.contains(&true) && text.contains(char::is_whitespace) {
        return Err(format!("There are commas and spaces between the numbers, so it is not clear which are decimal commas. {advice}"));
    }
    Ok(())
}

/// `1,5,2,5` can be four numbers or 1.5 and 2.5. Four is the usual reading; say so.
fn pairs(parts: &[&str], text: &str) -> Option<String> {
    let digits = |p: &&str| p.bytes().all(|b| b.is_ascii_digit());
    let possible = text.contains(',')
        && !text.contains(char::is_whitespace)
        && parts.len() >= 4
        && parts.len() % 2 == 0
        && parts.iter().skip(1).step_by(2).all(digits)
        && parts.iter().step_by(2).all(|p| digits(&p.strip_prefix(['-', '+']).unwrap_or(p)));
    possible.then(|| {
        let points: Vec<String> = parts.chunks(2).map(|c| c.join(".")).collect();
        let commas: Vec<String> = parts.chunks(2).map(|c| c.join(",")).collect();
        format!("\"{}\" was read as {} numbers. For ({}) write {}.", shorten(text, 60), parts.len(), points.join(", "), commas.join("; "))
    })
}

/// `1 1/2 3` can be 1, 1/2, 3 or one and a half and 3.
fn mixed_number(elements: &[Element], parts: &[&str]) -> Result<(), String> {
    for (i, pair) in elements.windows(2).enumerate() {
        let (a, b) = (&pair[0].num, &pair[1].num);
        let unsigned = !parts[i + 1].starts_with(['-', '+']);
        if a.value.is_integer() && !a.fraction && b.fraction && unsigned && b.value < Rat::from_integer(1.into()) {
            return Err(format!(
                "\"{} {}\" can be two numbers or one mixed number. Write {}, {} for two numbers, or one fraction such as 3/2.",
                parts[i], parts[i + 1], parts[i], parts[i + 1]
            ));
        }
    }
    Ok(())
}

/// Decimal commas and points together, and numbers such as `1,500` and `1.500`.
fn marks(elements: &[Element]) -> Result<Option<String>, String> {
    let with = |mark: char| elements.iter().filter(move |e| e.mark == Some(mark));
    if with(',').next().is_some() && with('.').next().is_some() {
        return Err("Some numbers have a decimal point and some a decimal comma. Write all of them with a point, such as 1.5; 2.5.".into());
    }
    // 2,5 next to 1,125 proves that the commas are decimal commas.
    if let Some(e) = with(',').next().filter(|_| with(',').all(|e| e.note.is_some())) {
        let (whole, point) = (e.raw.replace(',', ""), e.raw.replace(',', "."));
        return Err(format!("\"{}\" can be {whole} or {point}. Write {whole} or {point}, without a comma.", e.raw));
    }
    // The note of pairs() sits on a number without a mark.
    let pointed = with('.').all(|e| e.note.is_some());
    Ok(elements.iter().find(|e| e.note.is_some() && (e.mark.is_none() || (e.mark == Some('.') && pointed))).and_then(|e| e.note.clone()))
}

/// One number: an optional sign, then a whole number, a decimal, one with an exponent, or a
/// fraction of two whole numbers.
fn element(text: &str, comma: bool) -> Result<Element, String> {
    let shown = shorten(text, 40);
    if text.chars().count() > MAX_NUMBER {
        return Err(format!("\"{shown}\" is longer than {MAX_NUMBER} characters."));
    }
    let (negative, body) = match text.strip_prefix('-') {
        Some(b) => (true, b.trim_start()),
        None => (false, text.strip_prefix('+').unwrap_or(text).trim_start()),
    };
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    let sign = if negative { "-" } else { "" };
    if let Some((n, d)) = body.split_once('/') {
        let (n, d) = (n.trim_end(), d.trim_start());
        if !digits(n) || !digits(d) {
            return Err(format!("\"{shown}\" is not a fraction of two whole numbers, such as 1/2 or -3/4."));
        }
        leading_zero(n, &shown)?;
        leading_zero(d, &shown)?;
        let (n, d) = (n.parse::<BigInt>().unwrap_or_default(), d.parse::<BigInt>().unwrap_or_default());
        if d.is_zero() {
            return Err(format!("\"{shown}\" divides by zero."));
        }
        let value = Rat::new(if negative { -n } else { n }, d);
        in_range(&value, &shown)?;
        let num = Num { text: value.to_string(), value, fraction: true, decimal: false };
        return Ok(Element { num, raw: text.to_string(), mark: None, note: None });
    }
    let (mantissa, exponent) = match body.split_once(['e', 'E']) {
        Some((m, e)) => (m, Some(e)),
        None => (body, None),
    };
    let mark = mantissa.chars().find(|c| *c == '.' || (comma && *c == ','));
    let (whole, fraction) = mark.and_then(|m| mantissa.split_once(m)).unwrap_or((mantissa, ""));
    let fine = (whole.is_empty() || digits(whole))
        && (fraction.is_empty() || digits(fraction))
        && !(whole.is_empty() && fraction.is_empty())
        && exponent.is_none_or(|e| digits(e.strip_prefix(['-', '+']).unwrap_or(e)));
    if !fine {
        return Err(if body.contains(char::is_whitespace) && !body.contains(['+', '-', '*']) {
            format!("\"{shown}\" is more than one number. Use the same separator between all numbers, such as 1, 2, 3.")
        } else {
            format!("\"{shown}\" is not one number. Write numbers such as 3, -2.5, 1/3 or 1.6e-19.")
        });
    }
    leading_zero(whole, &shown)?;
    let all = format!("{whole}{fraction}");
    if all.trim_start_matches('0').len() > MAX_DIGITS {
        return Err(format!("\"{shown}\" has more than {MAX_DIGITS} digits."));
    }
    // The separator is known here, so number-text only has to shift the point.
    let pointed = format!("{sign}{}", body.replace(',', "."));
    let number = read(&pointed)?;
    let (w, f) = number.plain.split_once('.').unwrap_or((&number.plain, ""));
    let top = format!("{w}{f}").parse::<BigInt>().unwrap_or_default();
    let value = Rat::new(top, BigInt::from(10u8).pow(f.len() as u32));
    in_range(&value, &shown)?;
    let num = Num {
        text: finite_decimal(&value, usize::MAX).unwrap_or(number.plain),
        value,
        fraction: false,
        decimal: mark.is_some() || exponent.is_some(),
    };
    Ok(Element { num, raw: text.to_string(), mark, note: number.note })
}

/// `1,000,2,000` must not become 1, 0, 2, 0.
fn leading_zero(whole: &str, shown: &str) -> Result<(), String> {
    if whole.len() > 1 && whole.starts_with('0') {
        return Err(format!("\"{shown}\" starts with an extra 0. Write 5 and not 05, large numbers without separators (1000), and decimal commas with semicolons between the numbers (1,05; 2,05)."));
    }
    Ok(())
}

fn in_range(value: &Rat, shown: &str) -> Result<(), String> {
    let most = Rat::from_integer(BigInt::from(10u8).pow(MAX_POWER));
    let size = value.abs();
    if !value.is_zero() && (size > most || size < most.recip()) {
        return Err(format!("\"{shown}\" is out of range. Numbers can be 0 or between 1e-{MAX_POWER} and 1e{MAX_POWER} in size."));
    }
    Ok(())
}
