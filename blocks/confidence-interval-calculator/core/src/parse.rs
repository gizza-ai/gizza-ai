//! Reading pasted samples.

pub const MAX_VALUES: usize = 100_000;
pub const MAX_CHARS: usize = 2_000_000;

const YES: [&str; 6] = ["1", "yes", "y", "true", "success", "pass"];
const NO: [&str; 6] = ["0", "no", "n", "false", "failure", "fail"];

fn tokens(data: &str) -> impl Iterator<Item = &str> {
    data.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '\u{feff}'))
        .filter(|t| !t.is_empty())
}

/// A token for an error message, shortened if it is long.
fn quote(token: &str) -> String {
    let mut s: String = token.chars().take(30).collect();
    if s.len() < token.len() {
        s.push('…');
    }
    format!("\"{s}\"")
}

pub fn check_size(data: &str) -> Result<(), String> {
    if data.len() > MAX_CHARS {
        return Err(format!(
            "data is longer than {MAX_CHARS} characters. Enter the summary statistics (mean, sd and n, or successes and n) instead."
        ));
    }
    if tokens(data).nth(MAX_VALUES).is_some() {
        return Err(format!(
            "data has more than {MAX_VALUES} values. Enter the summary statistics (mean, sd and n, or successes and n) instead."
        ));
    }
    Ok(())
}

fn as_outcome(token: &str) -> Option<bool> {
    let t = token.to_lowercase();
    if YES.contains(&t.as_str()) {
        Some(true)
    } else if NO.contains(&t.as_str()) {
        Some(false)
    } else {
        None
    }
}

#[derive(PartialEq, Debug)]
pub enum Looks {
    /// Every value is 0 or 1: either numbers or outcomes.
    ZeroOne,
    /// Every value is a yes/no word or 0/1, with at least one word.
    Outcomes,
    Numbers,
}

pub fn looks_like(data: &str) -> Looks {
    let (mut words, mut empty) = (false, true);
    for t in tokens(data) {
        empty = false;
        match as_outcome(t) {
            Some(_) => words |= t != "0" && t != "1",
            None => return Looks::Numbers,
        }
    }
    if empty {
        Looks::Numbers
    } else if words {
        Looks::Outcomes
    } else {
        Looks::ZeroOne
    }
}

pub struct Outcomes {
    pub successes: usize,
    pub n: usize,
    /// Distinct labels counted as successes, as written (lower case).
    pub counted: Vec<String>,
}

pub fn outcomes(data: &str) -> Result<Outcomes, String> {
    let mut o = Outcomes { successes: 0, n: 0, counted: Vec::new() };
    for (i, t) in tokens(data).enumerate() {
        match as_outcome(t) {
            Some(true) => {
                o.successes += 1;
                let label = t.to_lowercase();
                if !o.counted.contains(&label) {
                    o.counted.push(label);
                }
            }
            Some(false) => {}
            None => {
                return Err(format!(
                    "Item {} in data, {}, is not a yes/no outcome. For a proportion use 1/0, yes/no, y/n, true/false, success/failure or pass/fail, or enter successes and n instead.",
                    i + 1,
                    quote(t)
                ))
            }
        }
        o.n += 1;
    }
    Ok(o)
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// "1,234" or "1,234,567.8": could be one number with thousands separators.
fn looks_grouped(chunk: &str) -> bool {
    let whole = match chunk.split_once('.') {
        Some((w, f)) if all_digits(f) => w,
        Some(_) => return false,
        None => chunk,
    };
    let mut parts = whole.trim_start_matches(['-', '+', '−']).split(',');
    let first = parts.next().unwrap_or("");
    all_digits(first)
        && first.len() <= 3
        && !first.starts_with('0')
        && parts.clone().count() > 0
        && parts.all(|p| all_digits(p) && p.len() == 3)
}

/// "3,5" or "1.234,5": could be one number with a decimal comma.
fn looks_decimal_comma(chunk: &str) -> bool {
    let Some((whole, frac)) = chunk.split_once(',') else { return false };
    let mut parts = whole.trim_start_matches(['-', '+', '−']).split('.');
    all_digits(frac)
        && parts.next().is_some_and(all_digits)
        && parts.all(|p| all_digits(p) && p.len() == 3)
}

/// Reject input where a comma may be part of a number. A single comma-separated
/// line is a list; commas next to another separator are only accepted when some
/// group cannot be a single number.
fn check_separators(data: &str) -> Result<(), String> {
    let mut chunks = 0;
    let mut example = None;
    let mut all_suspect = true;
    for chunk in data.split(|c: char| c.is_whitespace() || c == ';') {
        let chunk = chunk.trim_matches(',');
        if chunk.is_empty() {
            continue;
        }
        chunks += 1;
        if chunk.contains(',') {
            if looks_grouped(chunk) || looks_decimal_comma(chunk) {
                example.get_or_insert(chunk);
            } else {
                all_suspect = false;
            }
        }
    }
    if let (Some(chunk), true, true) = (example, all_suspect, chunks > 1) {
        return Err(format!(
            "Unclear comma in {}: it could be one number or several. Write numbers without thousands separators and with a decimal point (1234.5), and put a space or line break between values.",
            quote(chunk)
        ));
    }
    // "1 234" with a non-breaking or thin space is a formatted number, not two values.
    let chars: Vec<char> = data.chars().collect();
    for (i, w) in chars.windows(5).enumerate() {
        if w[0].is_ascii_digit()
            && matches!(w[1], '\u{a0}' | '\u{202f}' | '\u{2009}')
            && w[2..].iter().all(char::is_ascii_digit)
            && !chars.get(i + 5).is_some_and(char::is_ascii_digit)
        {
            return Err("data has a special space inside what may be one number, such as 1\u{a0}234. Write numbers without thousands separators, and use ordinary spaces, commas or line breaks between values.".into());
        }
    }
    Ok(())
}

pub fn numbers(data: &str) -> Result<Vec<f64>, String> {
    check_separators(data)?;
    tokens(data)
        .enumerate()
        .map(|(i, t)| {
            let plain = t.replace('−', "-");
            let numeric = plain.bytes().all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b));
            match plain.parse::<f64>() {
                Ok(v) if numeric && v.is_finite() => Ok(v),
                _ => Err(format!(
                    "Item {} in data, {}, is not a number. Enter plain numbers only: remove headers, labels, units, currency or percent signs, and markers such as NA.",
                    i + 1,
                    quote(t)
                )),
            }
        })
        .collect()
}
