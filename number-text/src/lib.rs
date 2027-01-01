//! Reads one number as people write it, and writes numbers for people.
//!
//! [`read`] gives plain decimal text such as `-1234.5`, never with an exponent, so a
//! tool can parse it as `f64`, as an exact fraction or as a decimal. Only `1,500` and
//! `1.500` have two readings as one number. Then [`Number::alternative`] is the other
//! one and [`Number::note`] says which was used. Show the note, offer the alternative,
//! or leave both out where the other reading makes no sense, such as for a house price.
//!
//! It reads ONE number. A tool that reads lists splits them first, and a comma
//! between numbers is for that tool to decide. Messages quote the input, so a page must
//! escape them as it does for any text.
//!
//! This crate has no dependencies and must keep its results stable: a change here
//! changes the WASM of every tool that uses it.

/// Longest number that is read, in characters.
pub const MAX_CHARS: usize = 400;

const MAX_EXPONENT: i32 = 400;

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Number {
    /// Digits with an optional `-` and point, such as `-1234.5`. Zeros at the end of the
    /// decimals stay (`1.50`), for tools that care about precision. Zero has no `-`.
    pub plain: String,
    /// The other number that the text could mean: `1.5` for `1,500`.
    pub alternative: Option<String>,
    /// A whole sentence about it, if there is an alternative.
    pub note: Option<String>,
}

impl Number {
    /// Refuses a number that would become infinite, or zero although it is not.
    pub fn to_f64(&self) -> Result<f64, String> {
        let nonzero = self.plain.bytes().any(|b| (b'1'..=b'9').contains(&b));
        match self.plain.parse::<f64>() {
            Ok(v) if v.is_finite() && (v != 0.0 || !nonzero) => Ok(v),
            Ok(0.0) => Err("This number is too close to zero.".into()),
            _ => Err(format!("\"{}\" is too large.", shorten(&self.plain, 40))),
        }
    }

    /// A whole number. `5.00` is one, `5.5` is not.
    pub fn to_i64(&self) -> Result<i64, String> {
        let (whole, fraction) = self.plain.split_once('.').unwrap_or((&self.plain, ""));
        if fraction.bytes().any(|b| b != b'0') {
            return Err(format!("\"{}\" is not a whole number.", shorten(&self.plain, 40)));
        }
        whole.parse().map_err(|_| format!("\"{}\" is too large.", shorten(&self.plain, 40)))
    }
}

/// At most `max` characters, for quoting input in messages.
pub fn shorten(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_string(),
    }
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Thousands (1,234,567) or the Indian way (12,34,567), all with the same separator.
fn ungroup(s: &str, separator: char) -> Option<String> {
    let parts: Vec<&str> = s.split(separator).collect();
    let (last, rest) = parts.split_last()?;
    let (first, middle) = rest.split_first()?;
    let size = middle.first().map_or(3, |m| m.len());
    let good = digits(first)
        && !first.starts_with('0')
        && first.len() <= size
        && (size == 3 || size == 2)
        && middle.iter().all(|p| digits(p) && p.len() == size)
        && digits(last)
        && last.len() == 3;
    good.then(|| parts.concat())
}

/// One number: `1500`, `1,500.25`, `1.500,25`, `1 500`, `1'500`, `−3`, `.5`, `6.02e23`.
///
/// Currency signs, percent signs, units and fractions are for the tool to take off first.
pub fn read(text: &str) -> Result<Number, String> {
    // A byte order mark and direction marks come along when text is copied.
    let hidden = |c: char| matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let text = text.trim_matches(|c: char| c.is_whitespace() || hidden(c));
    let shown = shorten(text, 40);
    if shown.is_empty() {
        return Err("There is no number. Write for example 1234.5.".into());
    }
    if text.chars().count() > MAX_CHARS {
        return Err(format!("\"{shown}\" is longer than {MAX_CHARS} characters."));
    }
    let unread = || format!("\"{shown}\" could not be read as a number. Write for example 1234.5.");
    // Typographic minus signs, spaces and apostrophes
    let tidy: String = text
        .chars()
        .map(|c| match c {
            '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' | '\u{fe63}' | '\u{ff0d}' => '-',
            '\u{2019}' | '\u{2bc}' | '\u{ff07}' => '\'',
            // Not a tab or a line break: those are between two numbers.
            '\u{a0}' | '\u{202f}' | '\u{2009}' | '\u{2007}' => ' ',
            c => c,
        })
        .collect();
    let (negative, body) = match tidy.strip_prefix('-') {
        Some(rest) => (true, rest.trim_start()),
        None => (false, tidy.strip_prefix('+').map_or(tidy.as_str(), str::trim_start)),
    };
    let (body, exponent) = match body.split_once(['e', 'E']) {
        Some((b, e)) => {
            let size = e.strip_prefix(['-', '+']).unwrap_or(e);
            if !digits(size) {
                return Err(unread());
            }
            let power = e.parse::<i32>().ok().filter(|p| p.abs() <= MAX_EXPONENT);
            (b, power.ok_or_else(|| format!("\"{shown}\" has an exponent beyond {MAX_EXPONENT}."))?)
        }
        None => (body, 0),
    };

    // The decimal mark is the last point or comma, unless it separates thousands.
    let points = body.matches('.').count();
    let commas = body.matches(',').count();
    let mut other: Option<(String, &str)> = None;
    let (whole, fraction) = match (points, commas) {
        (0, 0) => (body, ""),
        (1, 0) => {
            let (w, f) = body.split_once('.').unwrap_or((body, ""));
            // 1.500 is one and a half or fifteen hundred.
            other = ungroup(body, '.').map(|t| (t, "the point as the decimal mark"));
            (w, f)
        }
        (0, 1) => {
            let (w, f) = body.split_once(',').unwrap_or((body, ""));
            if ungroup(body, ',').is_some() {
                other = Some((format!("{w}.{}", if f == "000" { "0" } else { f.trim_end_matches('0') }), "the comma as a thousands separator"));
                (body, "")
            } else if digits(f) || digits(w) {
                // 1,5 and 1 500,25
                (w, f)
            } else {
                return Err(unread());
            }
        }
        (1, _) if body.rfind('.') > body.rfind(',') => body.split_once('.').unwrap_or((body, "")),
        (_, 1) if body.rfind(',') > body.rfind('.') => body.split_once(',').unwrap_or((body, "")),
        (0, _) | (_, 0) => (body, ""),
        _ => return Err(unread()),
    };
    let whole = match whole.chars().find(|c| !c.is_ascii_digit()) {
        None => whole.to_string(),
        Some(c @ (',' | '.' | ' ' | '\'' | '_')) => ungroup(whole, c).ok_or_else(|| {
            format!("\"{shown}\" could not be read as one number. Write it without separators, for example 1234.5.")
        })?,
        Some(_) => return Err(unread()),
    };
    if (whole.is_empty() && fraction.is_empty()) || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return Err(unread());
    }
    let number = |whole: &str, fraction: &str| {
        let (whole, fraction) = shift(whole, fraction, exponent);
        let sign = if negative && (whole != "0" || fraction.bytes().any(|b| b != b'0')) { "-" } else { "" };
        if fraction.is_empty() { format!("{sign}{whole}") } else { format!("{sign}{whole}.{fraction}") }
    };
    let plain = number(&whole, fraction);
    let Some((alternative, how)) = other else {
        return Ok(Number { plain, alternative: None, note: None });
    };
    let (w, f) = alternative.split_once('.').unwrap_or((&alternative, ""));
    let alternative = number(w, f);
    let note = format!("\"{shown}\" was read as {plain}, with {how}. If you mean {alternative}, write it like that.");
    Ok(Number { plain, alternative: Some(alternative), note: Some(note) })
}

/// Moves the point by a power of ten. Drops zeros in front.
fn shift(whole: &str, fraction: &str, power: i32) -> (String, String) {
    let all = format!("{whole}{fraction}");
    let point = whole.len() as i32 + power;
    let (w, f) = if point <= 0 {
        (String::new(), format!("{}{all}", "0".repeat(-point as usize)))
    } else if point as usize >= all.len() {
        (format!("{all}{}", "0".repeat(point as usize - all.len())), String::new())
    } else {
        (all[..point as usize].to_string(), all[point as usize..].to_string())
    };
    let w = w.trim_start_matches('0');
    (if w.is_empty() { "0".into() } else { w.to_string() }, f)
}

/// The shortest digits that mean this number, and where the point is: 12.5 is ("125", 2).
fn shortest(value: f64) -> (String, i32) {
    let text = format!("{:e}", value.abs());
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    (mantissa.replace('.', ""), exponent.parse::<i32>().unwrap_or(0) + 1)
}

/// Keeps the first digits. Halves go away from zero.
fn round(all: &str, point: i32, keep: i32) -> (String, i32) {
    if keep >= all.len() as i32 {
        return (all.to_string(), point);
    }
    if keep < 0 {
        return (String::new(), 0);
    }
    let (kept, rest) = all.split_at(keep as usize);
    let mut kept = kept.as_bytes().to_vec();
    if rest.as_bytes()[0] >= b'5' {
        match kept.iter().rposition(|d| *d != b'9') {
            Some(i) => {
                kept[i] += 1;
                kept.truncate(i + 1);
            }
            None => return ("1".into(), point + 1),
        }
    }
    (kept.iter().map(|b| *b as char).collect(), point)
}

/// Rounded to this many significant digits (1 to 17), without zeros at the end and
/// without an exponent: `0.3`, not `0.30000000000000004`.
///
/// 12 digits hide the noise of ordinary calculations. Halves go away from zero, as
/// people expect: 2.5 with one digit is 3. Very large and very small numbers get long,
/// so a tool can show them with an exponent. Refuse NaN and infinity before this; they
/// come back as `NaN` and `inf`.
pub fn plain(value: f64, significant: usize) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    let (all, point) = shortest(value);
    let (all, point) = round(&all, point, significant.clamp(1, 17) as i32);
    let (whole, fraction) = shift("", &all, point);
    let fraction = fraction.trim_end_matches('0');
    let sign = if value < 0.0 { "-" } else { "" };
    if fraction.is_empty() { format!("{sign}{whole}") } else { format!("{sign}{whole}.{fraction}") }
}

/// With exactly this many decimals (at most 20), for amounts of money: `1234.50`.
///
/// Halves go away from zero and count as people see them: 1.005 gives `1.01`, although
/// the computer stores slightly less. Never `-0.00`.
pub fn fixed(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    let decimals = decimals.min(20);
    let (all, point) = shortest(value);
    let (all, point) = round(&all, point, point + decimals as i32);
    let (whole, fraction) = shift("", &all, point);
    let sign = if value < 0.0 && all.bytes().any(|b| b != b'0') { "-" } else { "" };
    if decimals == 0 { format!("{sign}{whole}") } else { format!("{sign}{whole}.{fraction:0<decimals$}") }
}

/// `-1234567.891` as `-1,234,567.891`. Text that is not a plain number comes back unchanged.
pub fn group(plain: &str) -> String {
    let (sign, body) = plain.strip_prefix('-').map_or(("", plain), |b| ("-", b));
    let (whole, rest) = body.find('.').map_or((body, ""), |i| body.split_at(i));
    if !digits(whole) || !(rest.is_empty() || digits(&rest[1..])) {
        return plain.to_string();
    }
    let mut out = sign.to_string();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out + rest
}

#[cfg(test)]
mod tests;
