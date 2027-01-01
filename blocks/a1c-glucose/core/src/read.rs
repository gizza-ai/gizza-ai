//! Reads "7%", "53 mmol/mol", "154 mg/dL", "8.6 mmol/L". Text with two plausible readings is an error.
use crate::Unit;

pub const MAX_CHARS: usize = 100;
pub const EXAMPLES: &str = "7% or 53 mmol/mol for A1C, 154 mg/dL or 8.6 mmol/L for average glucose";

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", s.get(..end).unwrap_or_default()),
        None => s.to_string(),
    }
}

/// `text` is in small letters and without spaces.
fn unit(text: &str) -> Option<Unit> {
    Some(match text {
        "%" | "percent" | "pct" | "%a1c" | "%hba1c" | "%ngsp" | "%(ngsp)" | "%dcct" | "%(dcct)" => Unit::Percent,
        "mmol/mol" | "mmolpermol" | "mmol/molhb" | "mmol/mola1c" | "mmol/molhba1c" | "mmol/molifcc" | "mmol/mol(ifcc)" => Unit::MmolPerMol,
        "mg/dl" | "mgperdl" | "mg%" | "milligramsperdeciliter" => Unit::MgPerDl,
        "mmol/l" | "mmolperl" | "mmol/liter" | "mmol/litre" | "mmolperliter" | "mmolperlitre" | "millimolesperliter" => Unit::MmolPerL,
        "g/l" | "gperl" => Unit::GPerL,
        _ => return None,
    })
}

/// The number, and the unit if there is one.
pub fn read(value: &str, notes: &mut Vec<String>) -> Result<(f64, Option<Unit>), String> {
    if value.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The value is too long. At most {MAX_CHARS} characters are possible."));
    }
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(format!("Enter a value with its unit: {EXAMPLES}."));
    }
    let shown = shorten(trimmed);
    let text: String = trimmed
        .chars()
        .map(|c| match c {
            '％' => '%',
            '\u{2044}' | '\u{2215}' | '／' => '/',
            '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
            c => c,
        })
        .collect();

    if let Some(rest) = text.strip_prefix('-') {
        if rest.trim_start().starts_with(|c: char| c.is_ascii_digit() || c == '.') {
            return Err(format!("\"{shown}\" is negative. The value must be above 0."));
        }
    }
    if text.starts_with(['<', '>', '≤', '≥', '~', '≈', '±']) {
        return Err(format!("\"{shown}\" is not one exact value. Enter a number without a sign before it."));
    }
    let text = text.strip_prefix('+').unwrap_or(&text);
    let (number, rest) = text.split_at(text.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(text.len()));
    if !number.bytes().any(|b| b.is_ascii_digit()) {
        return Err(format!("\"{shown}\" does not start with a number. Enter only a number and its unit: {EXAMPLES}."));
    }

    let v: f64 = match (number.matches(',').count(), number.matches('.').count()) {
        (0, 0 | 1) => number.parse().ok(),
        (1, 0) => {
            let (whole, fraction) = number.split_once(',').unwrap_or((number, ""));
            if fraction.len() == 3 && whole.bytes().any(|b| b != b'0') {
                return Err(format!("\"{number}\" is not clear: the comma can separate thousands or decimals. Write {whole}{fraction} or {whole}.{fraction}."));
            }
            let plain = number.replace(',', ".");
            notes.push(format!("{number} was read as {plain}, with a decimal comma."));
            plain.parse().ok()
        }
        _ => None,
    }
    .ok_or_else(|| format!("\"{shown}\" is not clear. Write one number with a decimal point, such as 7.5%."))?;
    if v <= 0.0 {
        return Err(format!("\"{shown}\": the value must be above 0."));
    }

    let rest: String = rest.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase();
    if rest.is_empty() {
        return Ok((v, None));
    }
    if let Some(unit) = unit(&rest) {
        return Ok((v, Some(unit)));
    }
    Err(if ["ifcc", "jds", "jscc", "mono"].iter().any(|s| rest.starts_with('%') && rest.contains(s)) {
        format!("\"{shown}\": only NGSP (DCCT) percentages can be converted. Older IFCC, Japanese JDS and Swedish Mono-S percentages are lower for the same blood.")
    } else if rest.contains("fast") {
        format!("\"{shown}\": a fasting value cannot be converted to A1C. Only an average over about 3 months can.")
    } else if rest.bytes().any(|b| b.is_ascii_digit()) {
        format!("\"{shown}\" has more than one number. Enter one value with one unit. If a lab report gives the A1C twice, as in 7% (53 mmol/mol), enter only one of them.")
    } else if rest == "mmol" {
        format!("\"{shown}\": write mmol/mol for A1C or mmol/L for average glucose. They are different things.")
    } else if rest == "mg" {
        format!("\"{shown}\": mg of what? If this is an average glucose, write mg/dL.")
    } else {
        format!("The unit in \"{shown}\" is not known. Enter only a number and its unit: {EXAMPLES}.")
    })
}
