//! Reads one number: a whole count, or a percentage.

/// Visitors and conversions per group.
pub const MAX_COUNT: u64 = 1_000_000_000_000;
const MAX_DECIMALS: usize = 12;

/// Between the digits of one number. Ordinary spaces only count inside a cell.
const SEPARATORS: [char; 8] = [',', '\'', '’', ' ', '\u{a0}', '\u{202f}', '\u{2009}', '.'];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Count(u64),
    /// digits / 10^decimals percent
    Rate { digits: u128, decimals: u32 },
}

/// For messages: at most 40 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

pub fn digits_only(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// 1,500,000 without the separators. None if they are not all the same and in threes.
pub fn ungroup(s: &str) -> Option<String> {
    let separator = s.chars().find(|c| !c.is_ascii_digit()).filter(|c| SEPARATORS.contains(c))?;
    let parts: Vec<&str> = s.split(separator).collect();
    let good = parts.iter().enumerate().all(|(i, p)| {
        digits_only(p) && if i == 0 { p.len() <= 3 && !p.starts_with('0') } else { p.len() == 3 }
    });
    good.then(|| parts.concat())
}

fn percent_body(t: &str) -> Option<&str> {
    ["%", "percent", "pct"].iter().find_map(|s| t.strip_suffix(s)).map(str::trim_end)
}

/// 10k, 1.5 million: the body and the power of ten.
fn multiple(t: &str) -> Option<(&str, usize)> {
    let units = [("thousand", 3), ("million", 6), ("billion", 9), ("bn", 9), ("k", 3), ("m", 6)];
    let (body, power) = units.iter().find_map(|(s, power)| t.strip_suffix(s).map(|b| (b.trim_end(), *power)))?;
    body.ends_with(|c: char| c.is_ascii_digit()).then_some((body, power))
}

fn cleaned(text: &str) -> String {
    text.trim().replace(['\u{2212}', '\u{2013}'], "-").to_lowercase()
}

pub fn is_rate(text: &str) -> bool {
    percent_body(&cleaned(text)).is_some_and(|b| b.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == '-'))
}

/// Whether a word is meant as one number, readable or not. 10000,200 is not: those are two.
pub fn looks_numeric(word: &str) -> bool {
    let t = cleaned(word);
    if is_rate(&t) {
        return true;
    }
    let t = multiple(&t).map_or(t.as_str(), |(body, _)| body);
    let t = t.strip_prefix(['-', '+']).unwrap_or(t);
    let marks = |c: char| c.is_ascii_digit() || SEPARATORS.contains(&c) && c != ' ';
    if !t.starts_with(|c: char| c.is_ascii_digit() || c == '.') || !t.contains(|c: char| c.is_ascii_digit()) || !t.chars().all(marks) {
        return false;
    }
    // A comma in threes, or for one or two decimals, or before zero decimals.
    !t.contains(',') || ungroup(t).is_some() || value(t, &mut Vec::new()).is_ok() || t.split_once(',').is_some_and(|(_, d)| digits_only(d) && d.len() <= 2)
}

/// The error completes `"text" ...`. Notes say how a number with separators was read.
pub fn value(text: &str, notes: &mut Vec<String>) -> Result<Value, String> {
    let t = cleaned(text);
    if t.starts_with('-') {
        return Err("is negative".into());
    }
    if let Some(body) = percent_body(&t) {
        return rate(body);
    }
    let count = whole(&t)?;
    if t != count.to_string() && !notes.iter().any(|n| n.ends_with("separators are for thousands.")) {
        let shown = shorten(text.trim());
        notes.push(if multiple(&t).is_some() {
            format!("{shown} was read as {}.", grouped(count as f64))
        } else if ungroup(&t).is_some() {
            format!("{shown} was read as {count}: separators are for thousands.")
        } else {
            format!("{shown} was read as {count}.")
        });
    }
    Ok(Value::Count(count))
}

fn whole(t: &str) -> Result<u64, String> {
    let limited = |digits: &str| {
        let v = digits.parse::<u64>().ok().filter(|v| *v <= MAX_COUNT);
        v.ok_or_else(|| "is above the limit of 10^12 (a trillion)".to_string())
    };
    if digits_only(t) {
        if t.len() > 1 && t.starts_with('0') {
            return Err("starts with a 0, so it may be a part of a number. Write numbers without spaces, such as 10000".into());
        }
        return limited(t);
    }
    if let Some((body, power)) = multiple(t) {
        let (units, decimals) = body.split_once('.').unwrap_or((body, ""));
        if !digits_only(units) || decimals.len() > 2 || !decimals.bytes().all(|b| b.is_ascii_digit()) {
            return Err("is unclear. Write the number in full, such as 10000".into());
        }
        return limited(&format!("{units}{decimals}{}", "0".repeat(power - decimals.len())));
    }
    if let Some(digits) = ungroup(t) {
        if t.contains('.') && digits.len() <= 6 {
            let decimal = t.trim_end_matches('0').trim_end_matches('.');
            return Err(format!("could be {digits} or {decimal}. Write {digits}, without a point"));
        }
        return limited(&digits);
    }
    if let Some((units, decimals)) = t.rfind(['.', ',']).map(|i| (&t[..i], &t[i + 1..])) {
        let units = if digits_only(units) { Some(units.to_string()) } else { ungroup(units) };
        if let (Some(units), true) = (units, digits_only(decimals)) {
            if decimals.bytes().all(|b| b == b'0') {
                // 200.00 from a spreadsheet
                return limited(&units);
            }
            return Err("is not a whole number. A conversion rate needs a percent sign: 2.5%".into());
        }
    }
    Err("could not be read as a whole number".into())
}

fn rate(body: &str) -> Result<Value, String> {
    let (units, decimals) = body.split_once(['.', ',']).unwrap_or((body, ""));
    let units = if units.is_empty() && !decimals.is_empty() { "0" } else { units };
    if !digits_only(units) || !decimals.bytes().all(|b| b.is_ascii_digit()) {
        return Err("could not be read as a percentage, such as 2.5%".into());
    }
    if decimals.len() > MAX_DECIMALS {
        return Err(format!("has too many decimals. At most {MAX_DECIMALS} are possible"));
    }
    let hundred = 100 * 10_u128.pow(decimals.len() as u32);
    match format!("{units}{decimals}").parse::<u128>() {
        Ok(digits) if digits <= hundred => Ok(Value::Rate { digits, decimals: decimals.len() as u32 }),
        _ => Err("is above 100%. Count each visitor once, even after several conversions".into()),
    }
}

/// The whole counts out of n that round to this percentage: the nearest one, the lowest and
/// the highest. An error if there are none.
pub fn hits(digits: u128, decimals: u32, n: u64) -> Result<(u64, u64, u64), f64> {
    let (n, unit) = (n as u128, 200 * 10_u128.pow(decimals));
    let low = ((2 * digits).saturating_sub(1) * n).div_ceil(unit);
    let high = ((2 * digits + 1) * n / unit).min(n);
    if low > high {
        return Err((2 * digits * n) as f64 / unit as f64);
    }
    let nearest = ((2 * digits * n + unit / 2) / unit).clamp(low, high);
    Ok((nearest as u64, low as u64, high as u64))
}

/// A number as someone would write it: no exponent, no rounding noise.
pub fn plain(v: f64, digits: i32) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let decimals = (digits - 1 - v.abs().log10().floor() as i32).clamp(0, 20) as usize;
    let s = format!("{v:.decimals$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// With thousands commas.
pub fn with_commas(s: &str) -> String {
    let start = s.find(|c: char| c.is_ascii_digit()).unwrap_or(0);
    let end = s.find('.').unwrap_or(s.len());
    let whole = &s[start..end];
    let mut out = s[..start].to_string();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out + &s[end..]
}

pub fn grouped(v: f64) -> String {
    with_commas(&plain(v, 15))
}
