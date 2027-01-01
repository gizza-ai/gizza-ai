//! Reads the list of values: separators, number base and bit width.
use crate::{Base, MAX_BITS, MAX_CHARS, MAX_VALUES};

/// One value as it was typed, and what it means.
#[derive(Debug, PartialEq)]
pub struct Item {
    /// As typed, without spaces around it.
    pub input: String,
    pub value: u64,
    pub bits: u32,
    pub base: Base,
}

#[derive(Debug)]
pub struct Parsed {
    pub items: Vec<Item>,
    /// How the base was found, such as "in binary".
    pub reading: String,
    pub notes: Vec<String>,
}

/// At most 40 characters of the input, for messages.
pub fn clip(s: &str) -> String {
    let mut out: String = s.chars().take(40).collect();
    if s.chars().nth(40).is_some() {
        out.push_str("...");
    }
    out
}

fn prefix(token: &str) -> Option<(Base, &str)> {
    let digits = |p: &str, q: &str| token.strip_prefix(p).or_else(|| token.strip_prefix(q));
    if let Some(d) = digits("0b", "0B") {
        return Some((Base::Binary, d));
    }
    digits("0x", "0X").map(|d| (Base::Hex, d))
}

fn only(token: &str, allowed: fn(&char) -> bool) -> bool {
    !token.is_empty() && token.chars().all(|c| allowed(&c))
}

fn is_digits(token: &str) -> bool {
    only(token, char::is_ascii_digit)
}

fn is_01(token: &str) -> bool {
    only(token, |c| matches!(c, '0' | '1'))
}

/// 1,500 or 1 234 567: groups that could be one number with thousands separators.
fn looks_like_thousands(parts: &[&str]) -> bool {
    let Some((first, rest)) = parts.split_first() else { return false };
    !rest.is_empty()
        && is_digits(first)
        && first.len() <= 3
        && !first.starts_with('0')
        && rest.iter().all(|p| is_digits(p) && p.len() == 3)
}

fn thousands_error(whole: &str, parts: &[&str]) -> String {
    format!(
        "\"{}\" can be one number with thousands separators or {} separate values. Write {} for one number, or put each value on its own line.",
        clip(whole),
        parts.len(),
        clip(&parts.concat())
    )
}

fn split(values: &str, base: Base) -> Result<Vec<String>, String> {
    let mut tokens = Vec::new();
    for cell in values.split(['\n', '\r', ';', '\t']) {
        let cell = cell.trim();
        if cell.is_empty() {
            continue;
        }
        let commas: Vec<&str> = cell.split(',').collect();
        if matches!(base, Base::Auto | Base::Decimal) && looks_like_thousands(&commas) {
            return Err(thousands_error(cell, &commas));
        }
        for (i, part) in commas.iter().enumerate() {
            let part = part.trim();
            if part.is_empty() {
                // A comma at the end of a line is harmless.
                if i > 0 && i + 1 == commas.len() {
                    continue;
                }
                return Err(format!("A value is missing next to a comma in \"{}\".", clip(cell)));
            }
            split_spaces(part, base, &mut tokens)?;
            if tokens.len() > MAX_VALUES {
                return Err(format!("There are more than {MAX_VALUES} values. Convert them in parts."));
            }
        }
    }
    Ok(tokens)
}

/// Spaces can separate values or groups of digits. Only clear cases are accepted.
fn split_spaces(part: &str, base: Base, tokens: &mut Vec<String>) -> Result<(), String> {
    let pieces: Vec<&str> = part.split_whitespace().collect();
    if pieces.len() > 1 {
        let decimal = pieces.iter().all(|p| is_digits(p))
            && (base == Base::Decimal || (base == Base::Auto && !pieces.iter().all(|p| is_01(p))));
        if matches!(base, Base::Auto | Base::Decimal) && looks_like_thousands(&pieces) {
            return Err(thousands_error(part, &pieces));
        }
        if !decimal && !pieces.iter().all(|p| prefix(p).is_some()) {
            return Err(format!(
                "\"{}\" has spaces, which can separate values or groups of digits. Put commas between values, or join the groups of one value with underscores: {}.",
                clip(part),
                clip(&pieces.join("_"))
            ));
        }
    }
    tokens.extend(pieces.iter().map(|p| p.to_string()));
    Ok(())
}

/// Messages for characters that cannot be part of a value in any base.
fn check_characters(token: &str) -> Result<(), String> {
    let t = clip(token);
    let Some(bad) = token.chars().find(|c| !c.is_ascii_hexdigit() && *c != '_') else {
        return Ok(());
    };
    let first = token.starts_with(bad);
    Err(match bad {
        '-' | '\u{2212}' | '\u{2013}' if first => format!(
            "{t} is negative. Gray code is defined for whole numbers from 0. For a two's complement number, enter its bits, such as 0b11111011 for -5 in 8 bits."
        ),
        '-' | '\u{2212}' | '\u{2013}' => format!(
            "\"{t}\" is not a whole number. Ranges are not supported: list the values, or use sequence mode for all codes of a bit width."
        ),
        '.' => format!("{t} has a decimal point. Only whole numbers can be converted, without .0 and without points between thousands."),
        '\'' => format!("\"{t}\" has an apostrophe. Separate groups of digits with underscores, and write a width in the bits field."),
        'o' | 'O' => format!("\"{t}\" looks like an octal number. Write it in binary, decimal or hex."),
        'x' | 'X' | '#' | '$' | '&' | 'h' | 'H' => format!("\"{t}\" is not a value this tool can read. Write hex as 0x1F."),
        _ => format!("\"{t}\" has the character '{}', which is not a digit. Write values such as 0b0110, 6 or 0x1F, separated by commas.", bad.escape_debug()),
    })
}

struct Found {
    base: Base,
    reading: String,
    notes: Vec<String>,
}

/// The base of the values without a prefix, when base is auto.
fn detect(bare: &[&str], prefixed: bool) -> Result<Found, String> {
    let found = |base, reading: String| Found { base, reading, notes: Vec::new() };
    let lettered: Vec<&str> = bare.iter().copied().filter(|t| t.contains(|c: char| c.is_ascii_alphabetic())).collect();
    if let Some(first) = lettered.first() {
        let binary_suffix = |t: &str| t.strip_suffix(['b', 'B']).is_some_and(is_01);
        let exponent = |t: &str| t.split_once(['e', 'E']).is_some_and(|(a, b)| is_digits(a) && is_digits(b));
        if lettered.iter().all(|t| binary_suffix(t)) {
            let digits = first.strip_suffix(['b', 'B']).unwrap_or(first);
            return Err(format!("{0} can be binary {1} or hex {0}. Write 0b{1} or 0x{0}.", clip(first), clip(digits)));
        }
        if lettered.iter().all(|t| exponent(t)) {
            return Err(format!("{0} can be a power of ten or a hex number. Write all digits of the decimal number, or 0x{0}.", clip(first)));
        }
        return Ok(found(Base::Hex, format!("in hex, because {} has letters", clip(first))));
    }
    let wide = |t: &&&str| t.len() > 1;
    if let Some(other) = bare.iter().find(|t| !is_01(&t.replace('_', ""))) {
        if let Some(padded) = bare.iter().filter(wide).find(|t| t.starts_with('0') && is_01(&t.replace('_', ""))) {
            return Err(format!(
                "{} looks like binary, but {} has other digits than 0 and 1. Correct the value, or set the base to decimal or hex.",
                clip(padded),
                clip(other)
            ));
        }
        return Ok(found(Base::Decimal, format!("in decimal, because {} has other digits than 0 and 1", clip(other))));
    }
    let Some(example) = bare.iter().find(wide) else {
        return Ok(found(Base::Binary, "in binary".into()));
    };
    let example = clip(example);
    if prefixed {
        return Err(format!("{example} can be binary or decimal, because other values have a prefix and this one does not. Write 0b{example}, or choose the base and leave out the prefixes."));
    }
    let mut result = found(Base::Binary, "in binary, because there are only the digits 0 and 1".into());
    // Nobody writes a decimal number as 0110.
    if bare.iter().filter(wide).any(|t| t.starts_with('0')) {
        return Ok(result);
    }
    result.notes.push(format!("{example} was read as binary digits. If it is a decimal or hex number, set the base."));
    Ok(result)
}

fn radix(base: Base) -> u32 {
    match base {
        Base::Hex => 16,
        Base::Decimal => 10,
        _ => 2,
    }
}

fn number(token: &str, digits: &str, base: Base) -> Result<(u64, u32), String> {
    let t = clip(token);
    if digits.is_empty() || digits.starts_with('_') || digits.ends_with('_') || digits.contains("__") {
        return Err(format!("\"{t}\" is not complete. Underscores may only stand between two digits, and a prefix needs digits after it."));
    }
    let digits = digits.replace('_', "");
    if let Some(bad) = digits.chars().find(|c| !c.is_digit(radix(base))) {
        return Err(format!("{t} was read as {}, but {bad} is not a {} digit. Correct it, or choose another base.", base.name(), base.name()));
    }
    let count = u32::try_from(digits.len()).unwrap_or(u32::MAX);
    let too_wide = || format!("{t} needs more than {MAX_BITS} bits. Values can be at most 18446744073709551615 (0xFFFFFFFFFFFFFFFF).");
    let significant = digits.trim_start_matches('0');
    let value = if significant.is_empty() { 0 } else { u64::from_str_radix(significant, radix(base)).map_err(|_| too_wide())? };
    // Leading zeros carry the width, except in decimal.
    let width = match base {
        Base::Hex => count.saturating_mul(4),
        Base::Decimal => needed(value),
        _ => count,
    };
    Ok((value, width))
}

/// Bits without leading zeros. 0 takes one bit.
pub fn needed(value: u64) -> u32 {
    (64 - value.leading_zeros()).max(1)
}

pub fn parse(values: &str, base: Base, bits: Option<u32>) -> Result<Parsed, String> {
    if values.chars().count() > MAX_CHARS {
        return Err(format!("The input is longer than {MAX_CHARS} characters. Convert it in parts."));
    }
    let tokens = split(values, base)?;
    if tokens.is_empty() {
        return Err("Enter at least one value, such as 0110, 6 or 0x1F.".into());
    }
    tokens.iter().try_for_each(|t| match prefix(t) {
        Some((_, digits)) => check_characters(digits),
        None => check_characters(t),
    })?;

    let bare: Vec<&str> = tokens.iter().filter(|t| prefix(t).is_none()).map(String::as_str).collect();
    let prefixed = bare.len() < tokens.len();
    let mut found = match base {
        Base::Auto if bare.is_empty() => Found { base: Base::Auto, reading: "in the base of their prefix".into(), notes: vec![] },
        Base::Auto => detect(&bare, prefixed)?,
        _ => Found { base, reading: format!("in {}", base.name()), notes: vec![] },
    };
    if base == Base::Auto && prefixed && !bare.is_empty() {
        found.reading.push_str("; values with a prefix in the base of their prefix");
    }

    let mut items = Vec::with_capacity(tokens.len());
    for token in tokens {
        let (item_base, digits) = match prefix(&token) {
            Some((p, d)) if base == Base::Auto || base == p => (p, d),
            Some((Base::Binary, _)) if base == Base::Hex => {
                return Err(format!("{0} can be binary with a prefix or the hex number 0x{0}. Write 0x{0}, or set the base to auto for binary.", clip(&token)));
            }
            Some((p, _)) => {
                return Err(format!("{} has the prefix of a {} number, but the base is set to {}. Set the base to auto or {}.", clip(&token), p.name(), base.name(), p.name()));
            }
            None => (found.base, token.as_str()),
        };
        let (value, width) = number(&token, digits, item_base)?;
        items.push(Item { value, bits: width, base: item_base, input: token });
    }

    // Decimal numbers have no width of their own, so they share the widest one.
    let shared = items.iter().filter(|i| i.base == Base::Decimal).map(|i| i.bits).max().unwrap_or(1);
    for item in &mut items {
        if item.base == Base::Decimal {
            item.bits = shared;
        }
        let Some(bits) = bits else {
            if item.bits > MAX_BITS {
                return Err(format!("{} is {} bits wide with its leading zeros. At most {MAX_BITS} bits are supported.", clip(&item.input), item.bits));
            }
            continue;
        };
        if needed(item.value) > bits {
            return Err(format!("{} needs {} bits, but bits is {bits}. Increase bits or leave it empty.", clip(&item.input), needed(item.value)));
        }
        if item.base == Base::Binary && item.bits > bits && found.notes.len() < 5 {
            found.notes.push(format!("{} has more than {bits} digits. The extra leading zeros were left out.", clip(&item.input)));
        }
        item.bits = bits;
    }
    if bits.is_none() {
        let padded = |i: &&Item| i.base == Base::Decimal && i.input.len() > 1 && i.input.starts_with('0');
        if let Some(item) = items.iter().find(padded) {
            found.notes.push(format!("The leading zeros of decimal {} do not set a bit width. Use bits for that.", clip(&item.input)));
        }
    }
    Ok(Parsed { items, reading: found.reading, notes: found.notes })
}
