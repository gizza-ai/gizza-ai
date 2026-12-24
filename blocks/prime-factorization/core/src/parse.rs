//! Text to one whole number. Writing that has two readings is an error that names
//! them, or carries a note that says which reading was used.
use crate::MAX_CHARS;

#[derive(Debug, PartialEq)]
pub struct Whole {
    pub negative: bool,
    pub size: u128,
    pub note: Option<String>,
}

const HINT: &str = "Enter one whole number in digits, such as 360";

fn too_large() -> String {
    format!("is too large. The largest number this tool can factor is 2^128 - 1, which is {} (39 digits).", u128::MAX)
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Spaces that number formatting uses to group digits.
fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{2007}' | '\u{2009}' | '\u{202f}')
}

pub fn parse(text: &str) -> Result<Whole, String> {
    let text = text.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if text.is_empty() {
        return Err(format!("There is no number. {HINT}."));
    }
    if text.chars().count() > MAX_CHARS {
        return Err(format!(
            "The input is longer than {MAX_CHARS} characters. {HINT}, with at most 39 digits."
        ));
    }
    let (negative, body) = match text.strip_prefix(['-', '−', '–']) {
        Some(rest) => (true, rest.trim_start()),
        None => (false, text.strip_prefix('+').unwrap_or(text).trim_start()),
    };
    let (digits, reading) = digits(body).map_err(|e| format!("\"{text}\" {e}"))?;
    let significant = digits.trim_start_matches('0');
    let size: u128 = if significant.is_empty() { Ok(0) } else { significant.parse() }.map_err(|_| {
        format!("\"{text}\" has {} digits and {}", significant.len(), too_large())
    })?;
    // The note names the value that was factored, after zeros at the start are dropped.
    let note = match reading {
        Some(Reading::Grouped(separator)) => {
            Some(format!("Read as the single number {size}; the {separator} were taken as thousands separators."))
        }
        Some(Reading::Point) => Some(format!("Read as {size}; the point was taken as a decimal point followed only by zeros.")),
        Some(Reading::Scientific) => Some(format!("{body} was read as {size}, in scientific notation.")),
        None => (digits.len() > 1 && digits.starts_with('0') && size != 0)
            .then(|| format!("Read as the decimal number {size}; zeros at the start were ignored.")),
    };
    Ok(Whole { negative, size, note })
}

/// A way of writing a number that has to be read before it is digits.
enum Reading {
    /// Thousands separators, by name.
    Grouped(&'static str),
    /// A point followed only by zeros, as in 360.0.
    Point,
    Scientific,
}

/// The digits of the number without grouping, and the reading if one was chosen.
fn digits(s: &str) -> Result<(String, Option<Reading>), String> {
    if is_digits(s) {
        return Ok((s.to_string(), None));
    }
    let (whole, fraction) = match s.split_once('.') {
        // One point. Several can only group digits.
        Some((whole, fraction)) if !fraction.contains('.') => (whole, Some(fraction)),
        _ => (s, None),
    };
    if let Some(fraction) = fraction {
        if is_digits(fraction) {
            return point(whole, fraction);
        }
    }
    if let Some(digits) = power_of_ten(s)? {
        return Ok((digits, Some(Reading::Scientific)));
    }
    if let Some((digits, separator)) = ungroup(s) {
        return Ok((digits, Some(Reading::Grouped(separator))));
    }
    Err(explain(s))
}

/// "12.0" is 12, but "1.500" is 1500 in much of Europe and 1.5 elsewhere.
fn point(whole: &str, fraction: &str) -> Result<(String, Option<Reading>), String> {
    let grouped = ungroup(whole);
    let Some(digits) = is_digits(whole).then(|| whole.to_string()).or(grouped.map(|g| g.0)) else {
        return Err(explain(&format!("{whole}.{fraction}")));
    };
    if fraction.len() == 3 && whole.len() <= 3 && !whole.starts_with('0') {
        return Err(format!(
            "could mean {whole}{fraction} with a thousands separator, or {whole} and a decimal part. \
             Leave out the point: enter {whole}{fraction} or {whole}."
        ));
    }
    if fraction.bytes().any(|b| b != b'0') {
        return Err(format!("is not a whole number. Only whole numbers have a prime factorization. {HINT}."));
    }
    Ok((digits, Some(Reading::Point)))
}

/// 1e6, 1.5e3 or 2E+10, if it is a whole number.
fn power_of_ten(s: &str) -> Result<Option<String>, String> {
    let Some((mantissa, exponent)) = s.split_once(['e', 'E']) else { return Ok(None) };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let (minus, exponent) = match exponent.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, exponent.strip_prefix('+').unwrap_or(exponent)),
    };
    if !is_digits(whole) || !is_digits(exponent) || !(fraction.is_empty() || is_digits(fraction)) {
        return Ok(None);
    }
    let fraction = fraction.trim_end_matches('0');
    let power = exponent.parse::<usize>().unwrap_or(usize::MAX);
    if minus && power > 0 || power < fraction.len() {
        return Err(format!("is not written as a whole number. {HINT}."));
    }
    if power > MAX_CHARS {
        return Err(too_large());
    }
    Ok(Some(format!("{whole}{fraction}{}", "0".repeat(power - fraction.len()))))
}

/// Digits in groups of three with the same separator throughout, and its name.
fn ungroup(s: &str) -> Option<(String, &'static str)> {
    let separator = s.chars().find(|c| !c.is_ascii_digit())?;
    let name = match separator {
        ',' => "commas",
        '.' => "points",
        '\'' | '’' => "apostrophes",
        '_' => "underscores",
        c if is_space(c) => "spaces",
        _ => return None,
    };
    let groups: Vec<&str> = s.split(separator).collect();
    let (first, rest) = groups.split_first()?;
    let grouped = is_digits(first)
        && first.len() <= 3
        && !first.starts_with('0')
        && rest.iter().all(|g| g.len() == 3 && is_digits(g));
    grouped.then(|| (groups.concat(), name))
}

/// Why this is not a whole number, and what to enter instead.
fn explain(s: &str) -> String {
    let lower = s.to_ascii_lowercase();
    let number_like = |c: char| c.is_ascii_digit() || matches!(c, ',' | ';' | '.' | '-' | '+') || c.is_whitespace();
    let hex = lower.strip_prefix("0x").filter(|h| !h.is_empty() && h.bytes().all(|b| b.is_ascii_hexdigit()));
    if let Some(hex) = hex {
        return match u128::from_str_radix(hex, 16) {
            Ok(n) => format!("is hexadecimal. Enter it in decimal digits: {n}."),
            Err(_) => "is hexadecimal and larger than 2^128 - 1, the limit of this tool.".to_string(),
        };
    }
    if s.contains(['^', '*', '/', '×', '÷', '!', '(', '+']) || s.contains(char::is_alphanumeric) && s.contains(['-', '−']) {
        return format!("is a calculation or a range. {HINT}; work out the value first.");
    }
    if s.chars().any(|c| matches!(c, ',' | ';') || c.is_whitespace()) && s.chars().all(number_like) {
        return "is not one whole number. If it is a list, enter one number at a time. If it is one number, \
                leave out the commas, points and spaces."
            .to_string();
    }
    format!("is not a whole number. {HINT}, without units or other text.")
}
