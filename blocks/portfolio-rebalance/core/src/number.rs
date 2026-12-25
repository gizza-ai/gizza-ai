//! Exact decimals, and the readings of "1,500" and "1.500".

/// Decimal places kept in every number: 1 is stored as 10^8.
pub const ONE: i128 = 100_000_000;
/// Every number that is entered must be below this (10^12).
pub const MAX_NUMBER: i128 = 1_000_000_000_000 * ONE;

/// For messages: at most 40 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

pub fn is_number(s: &str) -> bool {
    s.bytes().any(|b| b.is_ascii_digit()) && s.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b','))
}

/// 1,500 or 1,234,567.89
pub fn is_grouped(s: &str, sep: char) -> bool {
    let other = if sep == ',' { '.' } else { ',' };
    let (whole, fraction) = s.split_once(other).unwrap_or((s, "0"));
    let mut parts = whole.split(sep);
    let digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    digits(fraction)
        && parts.next().is_some_and(|p| digits(p) && p.len() <= 3 && !p.starts_with('0'))
        && whole.contains(sep)
        && parts.all(|p| p.len() == 3 && digits(p))
}

/// The decimal sign that the numbers of one input show without doubt.
#[derive(Default, Clone, Copy)]
pub struct Style {
    point: bool,
    comma: bool,
}

impl Style {
    pub fn learn(&mut self, s: &str) {
        let (commas, points) = (s.matches(',').count(), s.matches('.').count());
        let (Some(last), true) = (s.rfind([',', '.']), is_number(s)) else { return };
        let is_comma = s[last..].starts_with(',');
        let single = if is_comma { commas == 1 } else { points == 1 };
        let decimal_is_comma = if commas > 0 && points > 0 {
            is_comma
        } else if !single {
            !is_comma
        } else if is_grouped(s, if is_comma { ',' } else { '.' }) {
            return;
        } else {
            is_comma
        };
        if decimal_is_comma { self.comma = true } else { self.point = true }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// 1.500 is unclear unless other numbers settle it.
    Money,
    /// The same before a k: 1.500k.
    Thousands,
    /// Shares and prices: three decimals are common.
    Fine,
    /// Percentages: always decimals.
    Percent,
}

/// How to write a decimal with three places so that it cannot be a thousand: 1.5 for 1.500.
/// Money has cents only, so 1.234 becomes 1.23; elsewhere it needs a zero more.
fn unambiguous(decimal: &str, kind: Kind) -> String {
    let places = if kind == Kind::Money { 2 } else { 3 };
    let digits = decimal.replace('.', "").parse().unwrap_or(0);
    let short = show_short(digits, 1000, places).replace(',', "");
    if short.split_once('.').is_some_and(|(_, f)| f.len() == 3) { format!("{short}0") } else { short }
}

/// "1,5" and "1500,50": one comma that can only be the decimal sign.
pub fn is_decimal_comma(s: &str) -> bool {
    is_number(s) && s.matches(',').count() == 1 && !s.contains('.') && !is_grouped(s, ',')
}

/// An unsigned number. `sure` means that a currency such as $ or £ settles a comma.
/// The error completes `"text" ...`.
pub fn number(s: &str, kind: Kind, style: Style, sure: bool, notes: &mut Vec<String>) -> Result<i128, String> {
    if !is_number(s) {
        return Err("could not be read as one number".into());
    }
    let bare = |s: &str| s.replace([',', '.'], "");
    let (commas, points) = (s.matches(',').count(), s.matches('.').count());
    let plain = if commas + points == 0 {
        s.to_string()
    } else if commas + points == 1 {
        let is_comma = commas == 1;
        let decimal = s.replace(',', ".");
        if kind == Kind::Percent || !is_grouped(s, if is_comma { ',' } else { '.' }) {
            decimal
        } else {
            let whole = bare(s);
            let unclear = || {
                let k = if kind == Kind::Thousands { "k" } else { "" };
                let short = unambiguous(&decimal, kind);
                Err(format!("could be {whole}{k} or {decimal}{k}. Write {whole}{k} or {short}{k}"))
            };
            let only_point = style.point && !style.comma;
            let only_comma = style.comma && !style.point;
            let nothing = !style.point && !style.comma;
            let (value, quiet) = if is_comma {
                if style.comma {
                    return unclear();
                }
                (whole, sure || only_point)
            } else if only_comma {
                (whole, false)
            } else if only_point || nothing && kind == Kind::Fine {
                (decimal, only_point && kind == Kind::Fine)
            } else {
                return unclear();
            };
            let short = if value.contains('.') { value.trim_end_matches('0').trim_end_matches('.') } else { &value };
            let note = format!("\"{s}\" was read as {short}.");
            if !quiet && !notes.contains(&note) {
                notes.push(note);
            }
            value
        }
    } else if is_grouped(s, ',') {
        s.replace(',', "")
    } else if is_grouped(s, '.') {
        s.replace('.', "").replace(',', ".")
    } else {
        return Err("has separators in unusual places. Write it without thousands separators, such as 1234567.89".into());
    };
    let (whole, fraction) = plain.split_once('.').unwrap_or((&plain, ""));
    let whole = whole.trim_start_matches('0');
    if whole.len() > 12 {
        return Err("is too large. Every number must be below 1,000,000,000,000".into());
    }
    let mut value: i128 = 0;
    for b in whole.bytes() {
        value = value * 10 + i128::from(b - b'0');
    }
    let digits: Vec<i128> = fraction.bytes().map(|b| i128::from(b - b'0')).collect();
    for i in 0..8 {
        value = value * 10 + digits.get(i).copied().unwrap_or(0);
    }
    // Rounded to 8 decimals.
    Ok(value + i128::from(digits.get(8).is_some_and(|d| *d >= 5)))
}

/// a / b for b > 0, rounded half away from zero.
pub fn divide(a: i128, b: i128) -> i128 {
    let half = (a.abs() + b / 2) / b;
    if a < 0 { -half } else { half }
}

/// With commas and exactly `places` decimals; `v` is stored with `scale` = 10^k.
pub fn show(v: i128, scale: i128, places: usize) -> String {
    let step = 10_i128.pow(places as u32);
    let v = if scale >= step { divide(v, scale / step) } else { v * (step / scale) };
    let whole = (v.abs() / step).to_string();
    let mut text = String::from(if v < 0 { "-" } else { "" });
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(c);
    }
    if places > 0 {
        text += &format!(".{:0places$}", v.abs() % step);
    }
    text
}

/// Like `show`, without zeros at the end.
pub fn show_short(v: i128, scale: i128, places: usize) -> String {
    let text = show(v, scale, places);
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text }
}
