//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way and a note says how.

/// Per field.
pub const MAX_CHARS: usize = 100;
/// People, for population and sample_size, and for the answer.
pub const MAX_COUNT: f64 = 1e12;
/// Percentages from here on.
pub const MIN_MARGIN: f64 = 0.01;
pub const MAX_MARGIN: f64 = 50.0;
pub const MIN_SHARE: f64 = 0.0001;
pub const MAX_SHARE: f64 = 99.9999;
/// Confidence and power.
pub const MIN_LEVEL: f64 = 50.0;
pub const MAX_LEVEL: f64 = 99.9999;
pub const MIN_RESPONSE: f64 = 0.1;
/// Standard deviations, and margins and differences in the same unit.
pub const MIN_MEASURE: f64 = 1e-9;
pub const MAX_MEASURE: f64 = 1e12;

const PERCENT: [&str; 3] = ["%", "percent", "pct"];
const POINTS: [&str; 12] = [
    "percentage points", "percentage point", "percent points", "% points", "% point", "p.p.", "points", "point", "ppt", "pts", "pp", "pt",
];
const RELATIVE: [&str; 4] = ["relative lift", "relative", "rel", "lift"];

/// For messages: at most 40 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// A number as someone would write it: no exponent, no rounding noise.
pub fn plain(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let decimals = (11 - v.abs().log10().floor() as i32).clamp(0, 20) as usize;
    let s = format!("{v:.decimals$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// With thousands commas.
pub fn grouped(v: f64) -> String {
    let s = plain(v);
    let (whole, rest) = s.split_at(s.find('.').unwrap_or(s.len()));
    let mut out = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out + rest
}

/// Trimmed, in lower case, with ordinary minus signs and spaces.
fn cleaned(field: &str, text: &str) -> Result<String, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible."));
    }
    let same = |c| match c {
        '\u{2212}' | '\u{2013}' | '\u{2014}' => '-',
        c if c.is_whitespace() => ' ',
        c => c,
    };
    Ok(text.trim().chars().map(same).collect::<String>().to_lowercase())
}

fn is_range(text: &str) -> bool {
    text.char_indices().any(|(i, c)| c == '-' && i > 0) || text.contains(" to ")
}

fn strip_any<'a>(text: &'a str, endings: &[&str]) -> Option<&'a str> {
    endings.iter().find_map(|s| text.strip_suffix(s)).map(str::trim_end)
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// 1,500 is usual, 1.500 is unclear.
    Count,
    /// Both are usual.
    Measure,
    /// 1.500 is usual, 1,500 is unclear.
    Percent,
}

/// An unsigned number. A note says how separators with two readings were read. The error
/// completes `"text" ...`.
fn number(text: &str, kind: Kind, note: &mut Option<String>) -> Result<f64, String> {
    let unreadable = || "could not be read as one number".to_string();
    let unusual = || "has separators in unusual places. Write it without thousands separators".to_string();
    // 1 500 and 1'500
    let spaced = text.contains([' ', '\'', '’']);
    let mut compact = text.to_string();
    if spaced {
        let whole = &text[..text.find(['.', ',']).unwrap_or(text.len())];
        let parts: Vec<&str> = whole.split([' ', '\'', '’']).collect();
        let good = parts.iter().enumerate().all(|(i, p)| {
            p.bytes().all(|b| b.is_ascii_digit()) && if i == 0 { (1..=3).contains(&p.len()) } else { p.len() == 3 }
        });
        if !good || kind == Kind::Percent || text[whole.len()..].contains([' ', '\'', '’']) {
            return Err(unreadable());
        }
        compact = text.replace([' ', '\'', '’'], "");
        // It could also be two numbers.
        *note = Some(format!("{text} was read as {compact}."));
    }
    let t = compact.as_str();
    if !t.bytes().any(|b| b.is_ascii_digit()) || !t.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b',')) {
        return Err(unreadable());
    }
    let commas = t.matches(',').count();
    let points = t.matches('.').count();
    let in_threes = |s: &str, sep: char| {
        let mut parts = s.split(sep);
        parts.next().is_some_and(|p| (1..=3).contains(&p.len()) && !p.starts_with('0')) && parts.all(|p| p.len() == 3)
    };
    let digits = |s: &str| s.replace([',', '.'], "");
    let (whole, fraction, sign) = match t.rfind([',', '.']) {
        None => (t, "", ' '),
        // An ASCII byte, so these are char boundaries.
        Some(i) => (&t[..i], &t[i + 1..], if t.as_bytes()[i] == b',' { ',' } else { '.' }),
    };
    let mut read_as = |v: &str, how: &str| *note = Some(format!("{text} was read as {v}, with a {how}."));
    let plain = match (commas, points) {
        (0, 0) => t.to_string(),
        (1, 0) | (0, 1) if !spaced && in_threes(t, sign) => {
            let (thousands, decimals) = (digits(t), format!("{whole}.{fraction}"));
            match (kind, sign) {
                (Kind::Percent, '.') => decimals,
                (Kind::Percent, _) => return Err(format!("could be {decimals} or {thousands}. Write it without a comma")),
                (Kind::Count, '.') => return Err(format!("could be {thousands} or {decimals}. Write {thousands}, without a point")),
                (Kind::Measure, '.') => {
                    read_as(&decimals, "decimal point");
                    decimals
                }
                _ => {
                    read_as(&thousands, "thousands comma");
                    thousands
                }
            }
        }
        // 1,5000 is more likely a typing error than 1.5.
        (1, 0) if fraction.len() > 3 && kind != Kind::Percent && whole != "0" => return Err(unusual()),
        (1, 0) | (0, 1) => format!("{whole}.{fraction}"),
        (_, 0) | (0, _) if !spaced && in_threes(t, sign) => digits(t),
        // Both signs: the last one is for the decimals.
        (1, _) | (_, 1) if commas > 0 && points > 0 && !spaced && in_threes(whole, if sign == ',' { '.' } else { ',' }) => {
            format!("{}.{fraction}", digits(whole))
        }
        _ => return Err(unusual()),
    };
    // Rust reads "5." and ".5", but not ".".
    plain.parse().map_err(|_| unreadable())
}

/// A whole number of people. None if the field is empty.
pub fn count(field: &str, text: &str, min: f64, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let shown = shorten(text.trim());
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let fail = |reason: String| format!("{field}: \"{shown}\" {reason}. Enter one whole number, such as 1000 or 1,000.");
    if text.starts_with('-') {
        return Err(fail("is negative".into()));
    }
    if is_range(&text) {
        return Err(fail("is a range or a calculation".into()));
    }
    if text.ends_with('%') {
        return Err(fail("is a percentage. This field is a number of people".into()));
    }
    let text = strip_any(&text, &["people", "persons", "person", "respondents", "participants"]).unwrap_or(&text);
    let units: [(&[&str], f64); 3] = [(&["billion", "bn"], 1e9), (&["million", "mio", "m"], 1e6), (&["thousand", "k"], 1e3)];
    let unit = units.iter().find_map(|(names, factor)| strip_any(text, names).map(|t| (t, *factor)));
    let mut note = None;
    let v = match unit {
        Some((t, factor)) => {
            let v = number(t, Kind::Measure, &mut note).map_err(fail)? * factor;
            let v = if (v - v.round()).abs() < 1e-9 * v { v.round() } else { v };
            if note.is_some() || factor > 1e3 {
                note = Some(format!("{shown} was read as {}.", grouped(v)));
            }
            v
        }
        None => number(text, Kind::Count, &mut note).map_err(fail)?,
    };
    if v.fract() != 0.0 {
        return Err(fail("is not a whole number".into()));
    }
    if v < min || v > MAX_COUNT {
        return Err(format!("{field}: \"{shown}\" is out of range. It must be from {min} to 10^12 (a trillion)."));
    }
    notes.extend(note.map(|n| format!("{field}: {n}")));
    Ok(Some(v))
}

/// A positive number in the unit of the average. None if the field is empty.
pub fn measure(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let shown = shorten(text.trim());
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let fail = |reason: String| format!("{field}: \"{shown}\" {reason}. Enter one number above 0, such as 2.5.");
    let mut t = text.as_str();
    // Which way a difference or margin goes does not matter for averages.
    if field != "standard_deviation" {
        t = ["±", "+/-", "+-", "+", "-"].iter().find_map(|s| t.strip_prefix(s)).unwrap_or(t).trim_start();
    }
    if t.starts_with('-') {
        return Err(fail("is negative".into()));
    }
    if is_range(t) {
        return Err(fail("is a range or a calculation".into()));
    }
    if strip_any(t, &PERCENT).is_some() || strip_any(t, &POINTS).is_some() || strip_any(t, &RELATIVE).is_some() {
        return Err(fail("is a percentage, but for an average this field is in the unit you measure in, the same for the standard deviation: 2.5 for 2.5 kg".into()));
    }
    let mut note = None;
    let v = number(t, Kind::Measure, &mut note)
        .map_err(|r| fail(if t.chars().any(char::is_alphabetic) || t.contains(['$', '€', '£', '¥']) { format!("{r}. Leave out the unit") } else { r }))?;
    if !(MIN_MEASURE..=MAX_MEASURE).contains(&v) {
        return Err(format!("{field}: \"{shown}\" is out of range. It must be from 0.000000001 to 10^12 (a trillion)."));
    }
    notes.extend(note.map(|n| format!("{field}: {n}")));
    Ok(Some(v))
}

/// Without the noise of 0.57 * 100.
fn hundredfold(v: f64) -> f64 {
    (v * 1e14).round() / 1e12
}

/// A margin, an expected share or a response rate, in percent. None if the field is empty.
pub fn percentage(field: &str, text: &str, min: f64, max: f64, example: &str) -> Result<Option<f64>, String> {
    let shown = shorten(text.trim());
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let fail = |reason: String| format!("{field}: \"{shown}\" {reason}. Enter one percentage, such as {example}.");
    let is_margin = field == "margin_of_error";
    let mut t = text.as_str();
    if is_margin {
        t = ["±", "+/-", "+-"].iter().find_map(|s| t.strip_prefix(s)).unwrap_or(t).trim_start();
    }
    if t.starts_with('-') {
        return Err(fail("is negative".into()));
    }
    if is_range(t) {
        return Err(fail("is a range or a calculation".into()));
    }
    let points = if is_margin { strip_any(t, &POINTS) } else { None };
    let marked = points.or_else(|| strip_any(t, &PERCENT));
    let v = number(marked.unwrap_or(t), Kind::Percent, &mut None).map_err(fail)?;
    let hundred = hundredfold(v);
    // A bare 1 is 1%, except where 100% is possible too.
    if marked.is_none() && v > 0.0 && (v < 1.0 || v == 1.0 && max == 100.0) {
        return Err(format!("{field}: \"{shown}\" could be {}% or {}%. Write it with a percent sign.", plain(hundred), plain(v)));
    }
    if !(min..=max).contains(&v) {
        return Err(format!("{field}: \"{shown}\" is out of range. It must be from {}% to {}%.", plain(min), plain(max)));
    }
    Ok(Some(v))
}

/// Confidence or power, in percent. 0.95 can only be 95%.
pub fn level(field: &str, text: &str, default: f64, notes: &mut Vec<String>) -> Result<f64, String> {
    let shown = shorten(text.trim());
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(default);
    }
    let example = plain(default);
    let fail = |reason: String| format!("{field}: \"{shown}\" {reason}. Enter one percentage, such as {example}%.");
    if text.starts_with('-') || is_range(&text) {
        return Err(fail("is negative, a range or a calculation".into()));
    }
    let marked = strip_any(&text, &PERCENT);
    let mut v = number(marked.unwrap_or(&text), Kind::Percent, &mut None).map_err(fail)?;
    if marked.is_none() && v < 1.0 {
        v = hundredfold(v);
        if v >= MIN_LEVEL {
            notes.push(format!("{field}: {shown} was read as {}%.", plain(v)));
        }
    }
    if v < MIN_LEVEL {
        let mirror = if field == "power" {
            "A 20% risk of missing the difference is a power of 80%"
        } else {
            "A significance level of 5% (α = 0.05) is a confidence level of 95%"
        };
        return Err(format!("{field}: \"{shown}\" is below 50%. {mirror}. It must be from 50% to {MAX_LEVEL}%."));
    }
    if v > MAX_LEVEL {
        return Err(format!("{field}: \"{shown}\" is out of range. It must be from 50% to {MAX_LEVEL}%."));
    }
    Ok(v)
}

/// The choice, or the first one if the field is empty.
pub fn choice(field: &str, text: &str, choices: &[&'static str]) -> Result<&'static str, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(choices[0]);
    }
    choices
        .iter()
        .find(|c| **c == text)
        .copied()
        .ok_or_else(|| format!("{field}: \"{}\" is not possible. Use one of: {}.", shorten(&text), choices.join(", ")))
}

/// A difference between two percentages.
pub struct Change {
    /// In percentage points; negative for a drop.
    pub points: f64,
    /// Written with a plus or minus.
    pub signed: bool,
}

/// `from` is the current percentage. None if the field is empty.
pub fn change(text: &str, kind: &str, from: f64, notes: &mut Vec<String>) -> Result<Option<Change>, String> {
    let field = "difference";
    let shown = shorten(text.trim());
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let fail = |reason: String| format!("{field}: \"{shown}\" {reason}. Enter one difference, such as \"2 points\" or \"20% relative\".");
    let both = ["±", "+/-", "+-"].iter().find_map(|s| text.strip_prefix(s));
    let (sign, t) = match (both, text.strip_prefix('-'), text.strip_prefix('+')) {
        (Some(t), ..) => (None, t),
        (_, Some(t), _) => (Some(-1.0), t),
        (.., Some(t)) => (Some(1.0), t),
        _ => (None, text.as_str()),
    };
    let t = &t.trim().replace("%-point", "% point").replace("percentage-point", "percentage point");
    if is_range(t) {
        return Err(fail("is a range or a calculation".into()));
    }
    let as_points = strip_any(t, &POINTS);
    let as_relative = strip_any(t, &RELATIVE);
    let body = as_points.or(as_relative).unwrap_or(t);
    let marked = strip_any(body, &PERCENT);
    let v = number(marked.unwrap_or(body), Kind::Percent, &mut None).map_err(fail)?;
    if v == 0.0 {
        return Err(fail("is no difference".into()));
    }
    let s = sign.unwrap_or(1.0);
    let is_relative = match (as_points.is_some(), as_relative.is_some(), kind) {
        (true, _, "relative") => return Err(format!("{field}: \"{shown}\" is in points, but difference_type is relative. Change one of them.")),
        (_, true, "points") => return Err(format!("{field}: \"{shown}\" is relative, but difference_type is points. Change one of them.")),
        (true, ..) => false,
        (_, true, _) => true,
        (.., "points") => false,
        (.., "relative") => true,
        _ => {
            if marked.is_none() && v < 1.0 {
                // 0.5 can be half a point, or 50% as a fraction.
                let (minus, large, v, f) = (if s < 0.0 { "-" } else { "" }, plain(hundredfold(v)), plain(v), plain(from));
                return Err(format!(
                    "{field}: \"{shown}\" could be {v} percentage points, {large} percentage points or {large}% of the current percentage ({f}%). Write \"{minus}{v} points\", \"{minus}{large} points\" or \"{minus}{large}% relative\"."
                ));
            }
            let (a, b) = (from + s * v, from * (1.0 + s * v / 100.0));
            let minus = if s < 0.0 { "-" } else { "" };
            let v = plain(v);
            if a <= 0.0 || a >= 100.0 {
                // Only one reading is possible.
                notes.push(format!("{field}: {shown} was read as {minus}{v}% of the current percentage ({}% to {}%).", plain(from), plain(b)));
                true
            } else {
            return Err(format!(
                "{field}: \"{shown}\" could be {v} percentage points ({f}% to {}%) or {v}% of the current percentage ({f}% to {}%). Write \"{minus}{v} points\" or \"{minus}{v}% relative\", or set difference_type.",
                plain(a), plain(b), f = plain(from)
            ));
            }
        }
    };
    if marked.is_none() && as_points.is_none() && v < 1.0 {
        return Err(format!("{field}: \"{shown}\" could be {}% or {}%. Write it with a percent sign.", plain(hundredfold(v)), plain(v)));
    }
    let points = s * if is_relative { from * v / 100.0 } else { v };
    let to = from + points;
    if !(MIN_SHARE * 1e-3..=100.0 - MIN_SHARE * 1e-3).contains(&to) {
        return Err(format!("{field}: \"{shown}\" changes {}% to {}%. The new percentage must be above 0% and below 100%.", plain(from), plain(to)));
    }
    Ok(Some(Change { points, signed: sign.is_some() }))
}
