//! Reading the fields, which all arrive as text so that unclear numbers such as
//! "1,500" can be explained instead of misread.

use crate::dist::Prob;

/// Longest text accepted in one field.
pub const MAX_CHARS: usize = 100;

fn quote(text: &str) -> String {
    let mut s: String = text.chars().take(30).collect();
    if s.len() < text.len() {
        s.push('…');
    }
    format!("\"{s}\"")
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// The trimmed text with ordinary minus signs, or None if the field is empty.
fn clean(name: &str, text: &str) -> Result<Option<String>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{name} is longer than {MAX_CHARS} characters. Enter one number."));
    }
    Ok(Some(text.replace('−', "-")))
}

/// What to say about a comma: "1,500" has two readings, "0,5" has one.
fn comma_error(name: &str, text: &str) -> String {
    let unsigned = text.trim_start_matches(['-', '+']);
    if let Some((whole, rest)) = unsigned.split_once(',') {
        let grouped = rest.split(',').all(|g| g.len() == 3 && all_digits(g)) && all_digits(whole) && whole.len() <= 3;
        if grouped && !whole.starts_with('0') {
            let joined = rest.replace(',', "");
            return if rest.contains(',') {
                format!("{name}: write {} without thousands separators, as {whole}{joined}.", quote(text))
            } else {
                format!("{name}: {} could be {whole}{joined} or {whole}.{rest}. Write numbers without thousands separators and with a decimal point.", quote(text))
            };
        }
        if all_digits(whole) && all_digits(rest) {
            return format!("{name}: write {} with a decimal point, as {whole}.{rest}, or enter one number per field if these are two.", quote(text));
        }
    }
    format!("{name}: {} has a comma. Enter one number, with a decimal point and without thousands separators.", quote(text))
}

fn plain(text: &str) -> Option<f64> {
    let ok = text.bytes().all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b));
    text.parse::<f64>().ok().filter(|v| ok && v.is_finite())
}

pub fn number(name: &str, text: &str) -> Result<Option<f64>, String> {
    let Some(t) = clean(name, text)? else { return Ok(None) };
    if let Some(v) = plain(&t) {
        return Ok(Some(v + 0.0));
    }
    Err(if t.contains(',') {
        comma_error(name, &t)
    } else if t.contains(['<', '>', '≤', '≥', '=']) {
        format!("{name}: enter only the number, not {}. The direction is set with find, for example at-most for ≤ or more-than for >.", quote(&t))
    } else if t.contains('%') {
        format!("{name}: {} is a percentage, but this field is an ordinary number. Only p and probability can be percentages.", quote(&t))
    } else if t.contains('/') {
        format!("{name}: write {} as a decimal number. Only p and probability can be fractions.", quote(&t))
    } else {
        format!("{name}: {} is not a number. Enter one plain number, such as 12.5 or 1e-3, without units or words. For a range use x and x2.", quote(&t))
    })
}

/// A probability written as 0.05, 5% or 1/20.
pub fn probability(name: &str, text: &str) -> Result<Option<Prob>, String> {
    let Some(t) = clean(name, text)? else { return Ok(None) };
    if t.contains(',') {
        return Err(comma_error(name, &t));
    }
    let bad = || format!("{name}: {} is not a probability. Write it as 0.05, 5% or 1/20.", quote(&t));
    let result = if let Some((a, b)) = t.split_once('/') {
        let (a, b) = (plain(a.trim()).ok_or_else(bad)?, plain(b.trim()).ok_or_else(bad)?);
        if b <= 0.0 || a < 0.0 || a > b {
            return Err(format!("{name}: {} is not between 0 and 1. Write a fraction such as 1/6, with the smaller number first.", quote(&t)));
        }
        Prob { value: a / b, rest: (b - a) / b }
    } else if let Some(percent) = t.strip_suffix('%') {
        let percent = percent.trim();
        let v = plain(percent).ok_or_else(bad)?;
        if !(0.0..=100.0).contains(&v) {
            return Err(format!("{name}: {} is outside 0% to 100%.", quote(&t)));
        }
        Prob { value: v / 100.0, rest: complement(percent, 2).unwrap_or(1.0 - v / 100.0) }
    } else {
        let v = plain(&t).ok_or_else(bad)?;
        if v > 1.0 && v <= 100.0 {
            return Err(format!("{name} must be from 0 to 1, but is {t}. If you mean {t} percent, write {t}% or {}.", crate::sig(v / 100.0, 12)));
        }
        if !(0.0..=1.0).contains(&v) {
            return Err(format!("{name} must be from 0 to 1, but is {t}."));
        }
        Prob { value: v, rest: complement(&t, 0).unwrap_or(1.0 - v) }
    };
    if result.value > 0.0 && result.value < 1e-300 {
        return Err(format!("{name}: {} is too small. The smallest value that can be used is 1e-300.", quote(&t)));
    }
    Ok(Some(result))
}

/// 1 - v (or 1 - v/100 with shift 2) from the digits as written, because
/// 1.0 - 0.999999999999 is wrong from the fifth digit on.
fn complement(text: &str, shift: usize) -> Option<f64> {
    let (whole, frac) = text.trim_start_matches('+').split_once('.').unwrap_or((text.trim_start_matches('+'), ""));
    if !(whole.is_empty() || all_digits(whole)) || !(frac.is_empty() || all_digits(frac)) {
        return None;
    }
    let places = frac.len() + shift;
    if places + whole.len() > 36 {
        return None;
    }
    let one = 10u128.pow(places as u32);
    let v: u128 = format!("{whole}{frac}").parse().ok()?;
    Some(one.checked_sub(v)? as f64 / one as f64)
}
