//! Reads probabilities, odds and likelihood ratios as people write them.

/// Smallest probability above 0 and smallest distance from 100%, except for likelihoods.
pub const MIN_PROB: f64 = 1e-9;
/// Likelihoods of data can be very small, and only their proportions matter.
pub const MIN_LIKELIHOOD: f64 = 1e-100;
pub const MIN_RATIO: f64 = 1e-9;
pub const MAX_RATIO: f64 = 1e9;
pub const MAX_CHARS: usize = 100;

/// A probability and its complement; both are kept, because 1 - p loses digits near 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prob {
    pub p: f64,
    pub q: f64,
}

impl Prob {
    pub fn not(self) -> Prob {
        Prob { p: self.q, q: self.p }
    }
}

/// How a value was written. It decides whether a reading needs a note.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    Percent,
    /// 0.05, without a percent sign.
    Bare,
    /// Exactly 1 without a percent sign: 100%, or a forgotten sign after 1.
    BareOne,
    Other,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Prior,
    Rate,
    Likelihood,
}

/// `text` in quotes, shortened and without control characters, for messages.
pub fn quote(text: &str) -> String {
    let clean: String = text.trim().chars().filter(|c| !c.is_control()).take(41).collect();
    if clean.chars().count() > 40 {
        format!("\"{}…\"", clean.chars().take(40).collect::<String>())
    } else {
        format!("\"{clean}\"")
    }
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// 1 to 3 digits that do not start with 0, then exactly 3: 1,500 or 1.500.
fn looks_grouped(whole: &str, rest: &str) -> bool {
    digits(whole) && whole.len() <= 3 && !whole.starts_with('0') && digits(rest) && rest.len() == 3
}

/// A number that is not negative. In a count ("1 in 1,000") a comma before three digits groups
/// thousands; elsewhere that is refused.
fn number(s: &str, is_count: bool, notes: &mut Vec<String>) -> Result<f64, String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("a number is missing".into());
    }
    if let Some(rest) = s.strip_prefix('-') {
        return Err(if number(rest, is_count, &mut Vec::new()).is_ok() { "it cannot be negative".into() } else { "it is not a number".into() });
    }
    let (mantissa, exponent) = match s.split_once('e') {
        Some((m, e)) => (m, Some(e)),
        None => (s, None),
    };
    if let Some(e) = exponent {
        let e = e.strip_prefix(['+', '-']).unwrap_or(e);
        if !digits(e) || e.len() > 3 {
            return Err("it is not a number".into());
        }
    }
    let mut clean = mantissa.to_string();
    if let Some((before, after)) = mantissa.rsplit_once(',') {
        if !before.contains([',', '.']) && !after.contains('.') {
            if !digits(before) || !digits(after) {
                return Err("it is not a number".into());
            }
            if looks_grouped(before, after) {
                if !is_count {
                    return Err(format!("\"{mantissa}\" could be {before}{after} or {before}.{after}. Write it without a comma"));
                }
                notes.push(format!("\"{mantissa}\" was read as {before}{after}."));
                clean = format!("{before}{after}");
            } else {
                notes.push(format!("\"{mantissa}\" was read as {before}.{after}: the comma is a decimal comma."));
                clean = format!("{before}.{after}");
            }
        } else {
            let (whole, decimals) = mantissa.split_once('.').unwrap_or((mantissa, "0"));
            let mut groups = whole.split(',');
            let first = groups.next().unwrap_or("");
            if !digits(first) || first.len() > 3 || !groups.all(|g| digits(g) && g.len() == 3) || !digits(decimals) {
                return Err(format!("\"{mantissa}\" is not a clear number. Write it without commas, with a point for decimals"));
            }
            clean = mantissa.replace(',', "");
        }
    } else if let Some((whole, decimals)) = mantissa.split_once('.') {
        if is_count && looks_grouped(whole, decimals) {
            return Err(format!("\"{mantissa}\" could be {whole}{decimals} or {whole}.{decimals}. Write it without the point"));
        }
        if !(digits(whole) || whole.is_empty()) || !(digits(decimals) || decimals.is_empty()) || (whole.is_empty() && decimals.is_empty()) {
            return Err("it is not a number".into());
        }
    } else if !digits(mantissa) {
        return Err("it is not a number".into());
    }
    if let Some(e) = exponent {
        clean = format!("{clean}e{e}");
    }
    match clean.parse::<f64>() {
        Ok(v) if v.is_finite() => Ok(v),
        Ok(_) => Err("it is too large".into()),
        Err(_) => Err("it is not a number".into()),
    }
}

/// Lower case, plain spaces and plain signs.
fn tidy(text: &str) -> String {
    let plain: String = text
        .chars()
        .map(|c| match c {
            '\u{2212}' => '-',
            '\u{ff05}' => '%',
            c if c.is_whitespace() => ' ',
            c => c,
        })
        .collect();
    plain.split_whitespace().collect::<Vec<_>>().join(" ").to_ascii_lowercase()
}

fn check_length(label: &str, text: &str) -> Result<(), String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{label} is too long. At most {MAX_CHARS} characters."));
    }
    Ok(())
}

fn split_fraction(s: &str) -> Option<(&str, &str)> {
    [" out of ", " in ", " of ", " per ", "/"].iter().find_map(|sep| s.split_once(sep))
}

/// "odds 1:4", "1:4 odds", "4 to 1 against". None if the text is not about odds.
fn odds(label: &str, text: &str, s: &str, kind: Kind, notes: &mut Vec<String>) -> Option<Result<Prob, String>> {
    let mut rest = s;
    let mut has_word = false;
    let mut direction = "";
    for prefix in ["odds of ", "odds "] {
        if let Some(r) = rest.strip_prefix(prefix) {
            (rest, has_word) = (r, true);
        }
    }
    for (suffix, d) in [(" odds against", "against"), (" odds", ""), (" against", "against"), (" in favour", "for"), (" in favor", "for"), (" odds for", "for"), (" for", "for")] {
        if let Some(r) = rest.strip_suffix(suffix) {
            (rest, has_word) = (r, true);
            if !d.is_empty() {
                direction = d;
            }
        }
    }
    let pair = rest.split_once(':').or_else(|| rest.split_once(" to "));
    let quoted = quote(text);
    let (a, b) = match (has_word, pair) {
        (false, None) => return None,
        (true, None) => return Some(Err(format!("{label}: {quoted} is not clear. Write odds as two numbers, such as \"odds 1:4\" (20%)."))),
        (false, Some((a, b))) => {
            let (a, b) = (a.trim(), b.trim());
            return Some(Err(if number(a, true, &mut Vec::new()).is_ok() && number(b, true, &mut Vec::new()).is_ok() {
                format!("{label}: {quoted} can mean two things. Write \"{a} in {b}\" for {a} out of every {b}, or \"odds {a}:{b}\" for {a} to {b}.")
            } else {
                format!("{label}: {quoted} is not one probability. Write it as 5%, 0.05 or 1 in 20.")
            }));
        }
        (true, Some(pair)) => pair,
    };
    if kind != Kind::Prior {
        return Some(Err(format!("{label}: {quoted} is odds. Write a probability here, such as 80% or 0.8.")));
    }
    let read = |x: &str, notes: &mut Vec<String>| number(x, true, notes).map_err(|e| format!("{label}: {quoted} cannot be read: {e}."));
    let (a, b) = match (read(a, notes), read(b, notes)) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(e), _) | (_, Err(e)) => return Some(Err(e)),
    };
    let sum = a + b;
    if sum <= 0.0 || !sum.is_finite() {
        return Some(Err(format!("{label}: {quoted} is not a pair of odds. At least one number must be above 0.")));
    }
    let prob = Prob { p: a / sum, q: b / sum };
    if direction.is_empty() && a > b {
        notes.push(format!("{label}: {quoted} was read as odds in favour, {}. For odds against, add the word \"against\".", crate::format::input_percent(prob)));
    }
    Some(Ok(if direction == "against" { prob.not() } else { prob }))
}

/// A probability. `label` starts every message.
pub fn probability(label: &str, text: &str, kind: Kind, notes: &mut Vec<String>) -> Result<(Prob, Style), String> {
    check_length(label, text)?;
    let s = tidy(text);
    let quoted = quote(text);
    let fail = |why: String| format!("{label}: {quoted} cannot be read: {why}.");
    let write = "Write it as 5%, 0.05 or 1 in 20";
    if s.starts_with(['<', '>', '~', '≈', '≤', '≥', '±']) || s.starts_with("about ") {
        return Err(format!("{label}: {quoted} is not one exact value. Enter the value to calculate with, such as 5%."));
    }
    // A minus sign or dash after a digit, but not the exponent of 1e-5.
    let mut last = ' ';
    for c in s.chars().filter(|c| *c != ' ') {
        if matches!(c, '-' | '–' | '—') && (last.is_ascii_digit() || last == '%') {
            return Err(format!("{label}: {quoted} looks like a range. Enter one value, such as 5%."));
        }
        last = c;
    }
    let (prob, style) = if let Some(result) = odds(label, text, &s, kind, notes) {
        (result?, Style::Other)
    } else if let Some((n, whole)) = [("%", 100.0), ("per cent", 100.0), ("percent", 100.0), ("pct", 100.0), ("‰", 1000.0), ("per mille", 1000.0)].iter().find_map(|(u, w)| s.strip_suffix(u).map(|n| (n, *w))) {
        let v = number(n, false, notes).map_err(&fail)?;
        if v > whole {
            return Err(format!("{label}: {quoted} is above 100%. A probability is from 0% to 100%."));
        }
        (Prob { p: v / whole, q: (whole - v) / whole }, Style::Percent)
    } else if let Some((a, b)) = split_fraction(&s) {
        if a.contains('%') || b.contains('%') {
            return Err(format!("{label}: {quoted} mixes a percentage and a fraction. {write}."));
        }
        let (a, b) = (number(a, true, notes).map_err(&fail)?, number(b, true, notes).map_err(&fail)?);
        if b == 0.0 {
            return Err(format!("{label}: {quoted} divides by 0."));
        }
        if a > b {
            return Err(format!("{label}: {quoted} is above 1. A probability is from 0 to 1 (0% to 100%)."));
        }
        (Prob { p: a / b, q: (b - a) / b }, Style::Other)
    } else {
        let v = number(&s, false, notes).map_err(|e| format!("{label}: {quoted} cannot be read: {e}. {write}."))?;
        if v > 100.0 {
            return Err(format!("{label}: {quoted} is not a probability. {write}."));
        }
        if v > 1.0 {
            return Err(format!("{label}: {quoted} has no percent sign. Write {s}% if it is a percentage. A number without a sign must be from 0 to 1, such as 0.05 for 5%."));
        }
        (Prob { p: v, q: 1.0 - v }, if v == 1.0 { Style::BareOne } else { Style::Bare })
    };
    let min = if kind == Kind::Likelihood { MIN_LIKELIHOOD } else { MIN_PROB };
    // A little slack, so that 99.9999999% passes.
    if prob.p > 0.0 && prob.p < min * 0.999 {
        return Err(format!("{label}: {quoted} is too small. Use 0 or at least {}.", if kind == Kind::Likelihood { "1e-100" } else { "0.0000001% (1 in a billion)" }));
    }
    if kind != Kind::Likelihood && prob.q > 0.0 && prob.q < min * 0.999 {
        return Err(format!("{label}: {quoted} is too close to 100%. Use 100% or at most 99.9999999%."));
    }
    Ok((prob, style))
}

pub fn bare_one(label: &str, text: &str) -> String {
    format!("{label}: {} can mean 1% or 100%. Write 1% or 100%.", quote(text))
}

/// One or more likelihood ratios: "8.3", "0.8/0.096", "25:3", "8.3; 18; 3.5".
pub fn ratios(label: &str, text: &str, max: usize, notes: &mut Vec<String>) -> Result<Vec<f64>, String> {
    if text.chars().count() > MAX_CHARS * 5 {
        return Err(format!("{label} is too long. At most {} characters.", MAX_CHARS * 5));
    }
    let lines: String = text.chars().map(|c| if c == '\n' { ';' } else { c }).collect();
    let s = tidy(&lines).replace(['×', '*'], ";").replace(" x ", ";").replace(", ", ";");
    let mut found = Vec::new();
    for part in s.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        let quoted = quote(part);
        if part.contains('%') {
            return Err(format!("{label}: {quoted} is a percentage. A likelihood ratio is a plain number, such as 8.3, or a fraction, such as 0.8/0.096."));
        }
        let fail = |e: String| format!("{label}: {quoted} cannot be read: {e}. Write a number such as 8.3, or several separated by semicolons.");
        let value = match part.split_once('/').or_else(|| part.split_once(':')) {
            Some((a, b)) => {
                let (a, b) = (number(a, false, notes).map_err(&fail)?, number(b, false, notes).map_err(&fail)?);
                if b == 0.0 {
                    return Err(format!("{label}: {quoted} divides by 0. For an infinite ratio, enter sensitivity and specificity instead."));
                }
                a / b
            }
            None => number(part, false, notes).map_err(&fail)?,
        };
        if value != 0.0 && !(MIN_RATIO..=MAX_RATIO).contains(&value) {
            return Err(format!("{label}: {quoted} is out of range. Use 0, or a ratio from 0.000000001 to 1000000000."));
        }
        found.push(value);
        if found.len() > max {
            return Err(format!("{label} has more than {max} ratios. At most {max} are possible."));
        }
    }
    if found.is_empty() {
        return Err(format!("{label}: {} has no number.", quote(text)));
    }
    Ok(found)
}

/// Results of the same test in order: "++-", "positive, negative".
pub fn results(label: &str, text: &str, max: usize) -> Result<Vec<bool>, String> {
    check_length(label, text)?;
    let mut found = Vec::new();
    let hint = "Write + or - for each result, such as ++- for two positive and one negative";
    for word in tidy(text).split([' ', ',', ';']).filter(|w| !w.is_empty()) {
        match word {
            "positive" | "pos" => found.push(true),
            "negative" | "neg" => found.push(false),
            _ if word.chars().all(|c| c == '+' || c == '-') => found.extend(word.chars().map(|c| c == '+')),
            _ => return Err(format!("{label}: {} cannot be read. {hint}.", quote(text))),
        }
    }
    if found.is_empty() {
        return Err(format!("{label}: {} has no result. {hint}.", quote(text)));
    }
    if found.len() > max {
        return Err(format!("{label} has {} results. At most {max} are possible.", found.len()));
    }
    Ok(found)
}
