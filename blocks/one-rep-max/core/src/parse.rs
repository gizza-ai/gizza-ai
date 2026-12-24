//! Reads the fields. Text with two plausible readings is an error that says what to
//! write, or is read the usual way with a note.
use crate::{Formula, Unit};

/// Per field.
pub const MAX_CHARS: usize = 200;
/// In kg or lb.
pub const MIN_WEIGHT: f64 = 0.5;
pub const MAX_WEIGHT: f64 = 5000.0;
/// Brzycki and Lander divide by zero at 37 and 38 reps.
pub const MAX_REPS: u32 = 30;
pub const MIN_ROUND_TO: f64 = 0.1;
pub const MAX_ROUND_TO: f64 = 50.0;
pub const MIN_PERCENT: f64 = 10.0;
pub const MAX_PERCENT: f64 = 150.0;
pub const MAX_PERCENTAGES: usize = 20;

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

fn check_length(field: &str, s: &str) -> Result<(), String> {
    match s.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{field} is too long: at most {MAX_CHARS} characters.")),
        None => Ok(()),
    }
}

/// Digits with at most one decimal point: no sign, exponent, "inf" or "nan".
fn number(s: &str) -> Option<f64> {
    let valid = s.starts_with(|c: char| c.is_ascii_digit()) && s.ends_with(|c: char| c.is_ascii_digit()) && s.chars().all(|c| c.is_ascii_digit() || c == '.');
    s.parse().ok().filter(|_| valid)
}

/// How many separate numbers there are: 2 in "100 kg x 5".
fn count_numbers(s: &str) -> usize {
    s.split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).filter(|part| part.contains(|c: char| c.is_ascii_digit())).count()
}

fn unit(s: &str) -> Option<Unit> {
    match s.strip_suffix('.').unwrap_or(s).to_lowercase().as_str() {
        "kg" | "kgs" | "kilo" | "kilos" | "kilogram" | "kilograms" | "kilogramme" | "kilogrammes" => Some(Unit::Kg),
        "lb" | "lbs" | "pound" | "pounds" | "#" => Some(Unit::Lb),
        _ => None,
    }
}

pub fn weight(input: &str, is_number: bool, notes: &mut Vec<String>) -> Result<(f64, Option<Unit>), String> {
    check_length("weight", input)?;
    let text = input.trim();
    if text.is_empty() {
        return Err("weight is missing. Enter the weight you lifted, such as 100 kg or 225 lb.".into());
    }
    let shown = shorten(text);
    let lower = text.to_lowercase();
    if text.starts_with('+') || lower.starts_with("bw") || lower.contains("body") {
        return Err(format!("weight: \"{shown}\" could mean weight added to your body weight. Enter the total in one number: for a pull-up with 20 kg at 80 kg body weight, 100 kg."));
    }
    if text.starts_with(['-', '\u{2212}', '\u{2013}']) {
        return Err(format!("weight: \"{shown}\" is negative. For an assisted lift enter your body weight minus the assistance."));
    }
    if count_numbers(text) > 1 {
        return Err(if text.contains('+') {
            format!("weight: \"{shown}\" is a sum. Add it up and enter the total, with the bar.")
        } else if lower.contains(['x', '×', '*', '@']) || lower.contains("for") || lower.contains("rep") {
            format!("weight: \"{shown}\" could be a weight and its reps, or a number of dumbbells and their weight. Enter only the weight here, such as 100 kg, and the reps as reps.")
        } else if text.contains(['-', '\u{2013}']) {
            format!("weight: \"{shown}\" looks like a range. Enter the one weight you lifted.")
        } else {
            format!("weight: \"{shown}\" has more than one number. Enter one weight without spaces in the number, such as 100 kg or 1500 lb.")
        });
    }
    let end = text.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(text.len());
    let (digits, rest) = (&text[..end], text[end..].trim());
    // "225.lb" and "225 lbs." are fine.
    let digits = if rest.is_empty() { digits } else { digits.strip_suffix('.').unwrap_or(digits) };
    let invalid = || format!("weight: \"{shown}\" is not a weight. Enter a number with kg or lb, such as 100 kg or 225 lb.");
    if digits.is_empty() {
        return Err(invalid());
    }
    let unit = match rest {
        "" => None,
        _ => Some(unit(rest).ok_or_else(|| match rest.to_lowercase().as_str() {
            "k" => format!("weight: \"{shown}\" could be kilograms or thousands. Write {digits} kg, or the full number."),
            "st" | "stone" | "stones" => format!("weight: \"{shown}\" is in stone. Enter it in lb (1 stone is 14 lb) or kg."),
            "plate" | "plates" => format!("weight: \"{shown}\": plates differ. Enter the total weight with the bar, in kg or lb."),
            _ => format!("weight: \"{}\" is not a unit this tool knows. Use kg or lb, such as {digits} kg.", shorten(rest)),
        })?),
    };
    let value = decimal(digits, is_number, notes).map_err(|e| e.map_or_else(invalid, |reason| format!("weight: {reason}")))?;
    if !(MIN_WEIGHT..=MAX_WEIGHT).contains(&value) {
        return Err(format!("weight: {} is outside the range of {MIN_WEIGHT} to {MAX_WEIGHT} kg or lb.", shorten(digits)));
    }
    if unit.is_none() {
        notes.push("The weight has no unit, so the results are in the unit you had in mind. Write 100 kg or 100 lb to also get the other unit.".into());
    }
    Ok((value, unit))
}

/// The error is None if it is not a number at all.
fn decimal(digits: &str, is_number: bool, notes: &mut Vec<String>) -> Result<f64, Option<String>> {
    // Such as 1,500 and 1.500, but not 0.500 or 102.058: grouped, that is over the limit.
    let grouped = |mark: char, whole: usize| {
        digits.split_once(mark).is_some_and(|(a, b)| (1..=whole).contains(&a.len()) && !a.starts_with('0') && b.len() == 3 && number(b).is_some())
    };
    let two_readings = |mark: char| {
        let (whole, fraction) = digits.split_once(mark).unwrap_or_default();
        Some(format!("{digits} could be {whole}{fraction} or {whole}.{fraction}. Write {whole}{fraction}, or {whole}.{fraction}0 for the smaller one."))
    };
    if !digits.contains(',') {
        return if !is_number && grouped('.', 1) { Err(two_readings('.')) } else { number(digits).ok_or(None) };
    }
    if grouped(',', 3) {
        return Err(two_readings(','));
    }
    if let Some((whole, fraction)) = digits.split_once(',').filter(|(_, b)| !b.contains([',', '.'])) {
        let value = number(&format!("{whole}.{fraction}")).filter(|_| !whole.contains('.')).ok_or(None)?;
        notes.push(format!("{digits} was read as {value}, with a decimal comma."));
        return Ok(value);
    }
    // 1,500.5 has only one reading.
    match digits.split_once(',') {
        Some((whole, rest)) if (1..=3).contains(&whole.len()) && !whole.starts_with('0') && rest.find('.') == Some(3) => number(&format!("{whole}{rest}")).ok_or(None),
        _ => Err(None),
    }
}

pub fn reps(input: &str) -> Result<u32, String> {
    check_length("reps", input)?;
    let text = input.trim();
    if text.is_empty() {
        return Err(format!("reps is missing. Enter how many reps you completed, from 1 to {MAX_REPS}."));
    }
    let shown = shorten(text);
    let lower = text.to_lowercase();
    let digits = lower.strip_suffix("reps").or_else(|| lower.strip_suffix("rep")).unwrap_or(&lower).trim();
    if let Some(n) = number(digits) {
        return if n.fract() != 0.0 {
            Err(format!("reps: {shown} is not a whole number. Count only full reps."))
        } else if n < 1.0 {
            Err("reps: 0 reps give no estimate. Enter a weight that you lifted at least once.".into())
        } else if n > f64::from(MAX_REPS) {
            Err(format!("reps: {shown} is too many. The formulas do not work above {MAX_REPS} reps; use a heavier set, best of 2 to 10 reps."))
        } else {
            Ok(n as u32)
        };
    }
    Err(if digits.starts_with(['-', '\u{2212}']) {
        format!("reps: \"{shown}\" is negative. Enter a whole number from 1 to {MAX_REPS}.")
    } else if digits.contains(['x', '×', '*']) {
        format!("reps: \"{shown}\" could be sets × reps or reps × sets. Enter only the reps of one set, your best one.")
    } else if count_numbers(digits) > 1 {
        format!("reps: \"{shown}\" has more than one number. Enter the reps you completed in one set, not a range.")
    } else if digits.ends_with('+') {
        format!("reps: \"{shown}\" is a target. Enter the reps you completed.")
    } else {
        format!("reps: \"{shown}\" is not a whole number from 1 to {MAX_REPS}.")
    })
}

pub fn formula(input: &str) -> Result<Formula, String> {
    let text = input.trim().to_lowercase();
    if text.is_empty() {
        return Ok(Formula::Epley);
    }
    Formula::ALL.into_iter().find(|f| f.key() == text).ok_or_else(|| format!("formula must be one of {}.", Formula::KEYS.join(", ")))
}

/// None for no rounding.
pub fn round_to(input: &str, weight: f64) -> Result<Option<f64>, String> {
    check_length("round_to", input)?;
    let text = input.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let step = number(text).ok_or_else(|| format!("round_to: \"{}\" is not a number. Enter a step in the unit of the weight, without the unit, such as 2.5.", shorten(text)))?;
    if step == 0.0 {
        return Ok(None);
    }
    if !(MIN_ROUND_TO..=MAX_ROUND_TO).contains(&step) {
        return Err(format!("round_to: {} is outside the range of {MIN_ROUND_TO} to {MAX_ROUND_TO}. Leave it empty or enter 0 for no rounding.", shorten(text)));
    }
    if step > weight {
        return Err(format!("round_to: {} is more than the weight itself. Enter a smaller step, such as 2.5.", shorten(text)));
    }
    Ok(Some(step))
}

pub fn percentages(input: &str, notes: &mut Vec<String>) -> Result<Vec<f64>, String> {
    check_length("percentages", input)?;
    let text = input.trim();
    if text.is_empty() {
        return Ok((10..=20).rev().map(|n| f64::from(n) * 5.0).collect());
    }
    let mut list = Vec::new();
    // "65 %" is one entry.
    let joined = text.replace(" %", "%");
    for part in joined.split(|c: char| matches!(c, ',' | ';' | '/') || c.is_whitespace()).filter(|p| !p.is_empty()) {
        let shown = shorten(part);
        let digits = part.strip_suffix('%').unwrap_or(part);
        let Some(value) = number(digits) else {
            return Err(if count_numbers(part) > 1 {
                format!("percentages: \"{shown}\" looks like a range. List every percentage, such as 70, 75, 80.")
            } else {
                format!("percentages: \"{shown}\" is not a percentage. Enter a list such as 65, 75, 85.")
            });
        };
        if value > 0.0 && value <= 1.5 {
            return Err(format!("percentages: {shown} could be {}% or {}%. Write percentages, such as 65 and not 0.65.", crate::plain(value * 100.0), crate::plain(value)));
        }
        if !(MIN_PERCENT..=MAX_PERCENT).contains(&value) {
            return Err(format!("percentages: {shown} is outside the range of {MIN_PERCENT} to {MAX_PERCENT}. A comma separates two percentages, so write 62.5 and not 62,5."));
        }
        list.push(value);
    }
    if list.is_empty() {
        return Err("percentages: enter a list such as 65, 75, 85, or leave it empty for 50% to 100%.".into());
    }
    if list.len() > MAX_PERCENTAGES {
        return Err(format!("percentages: {} are too many. Enter at most {MAX_PERCENTAGES}.", list.len()));
    }
    if let Some((a, b)) = text.split_once(',').filter(|(a, b)| number(a).is_some() && number(b).is_some()) {
        notes.push(format!("{} was read as two percentages, {a}% and {b}%. For a decimal write {a}.{b}.", shorten(text)));
    }
    Ok(list)
}
