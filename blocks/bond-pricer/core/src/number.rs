//! Reads amounts, prices and percentages as people write them, and shows numbers.
//! Text with two plausible readings is an error, or is read the usual way with a note.

/// Per field.
pub const MAX_CHARS: usize = 100;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// The face amount: thousands separators are usual, three decimals are not.
    Face,
    /// An amount of money for the whole face amount.
    Amount,
    /// Per 100 of face value.
    Per100,
    /// A percentage per year.
    Rate,
}

pub struct Number {
    pub value: f64,
    pub percent: bool,
    pub currency: Option<String>,
}

/// For messages: at most 40 characters.
pub fn shorten(s: &str) -> String {
    let s = s.trim();
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", s.get(..end).unwrap_or_default()),
        None => s.to_string(),
    }
}

pub fn trimmed<'a>(field: &str, text: &'a str) -> Result<&'a str, String> {
    match text.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible.")),
        None => Ok(text.trim()),
    }
}

fn is_minus(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2013}' | '\u{2014}')
}

fn currency(s: &str) -> Option<String> {
    const CODES: [&str; 16] = ["USD", "EUR", "GBP", "JPY", "INR", "CHF", "CAD", "AUD", "NZD", "HKD", "SGD", "SEK", "NOK", "DKK", "BRL", "MXN"];
    let upper = s.to_uppercase();
    let code = match upper.as_str() {
        "$" => "$",
        "US$" => "USD",
        "€" => "EUR",
        "£" => "GBP",
        "¥" => "JPY",
        "₹" => "INR",
        other => CODES.into_iter().find(|c| *c == other)?,
    };
    Some(code.to_string())
}

/// "$" can be any of the dollars.
pub fn same_currency(a: &str, b: &str) -> bool {
    let dollar = |c: &str| matches!(c, "$" | "USD" | "CAD" | "AUD" | "NZD" | "HKD" | "SGD");
    a == b || (a == "$" || b == "$") && dollar(a) && dollar(b)
}

/// 1,234,567 or, as in India, 12,34,567.
fn grouped(groups: &[&str]) -> bool {
    let (Some((last, before)), Some(first)) = (groups.split_last(), groups.first()) else { return false };
    let middle = before.get(1..).unwrap_or_default();
    let size = if middle.iter().all(|p| p.len() == 3) { 3 } else { 2 };
    !before.is_empty() && last.len() == 3 && (1..=size).contains(&first.len()) && *first != "0" && middle.iter().all(|p| p.len() == size)
}

/// The digits with a decimal point and nothing else.
fn plain(field: &str, number: &str, kind: Kind, notes: &mut Vec<String>) -> Result<String, String> {
    let shown = shorten(number);
    let unclear = || format!("{field}: \"{shown}\" is not clear. Write the number without thousands separators and with a decimal point, such as {}.", if kind == Kind::Rate { "6.5" } else { "1234.5" });
    let space = |c: char| c.is_whitespace() || matches!(c, '\'' | '\u{2019}');
    let mut number = number.to_string();
    if number.contains(space) {
        // 1 000 000,50 or 1'000'000.50
        let end = number.find(['.', ',']).unwrap_or(number.len());
        let (whole, rest) = number.split_at(end);
        let whole_groups: Vec<&str> = whole.split(space).collect();
        if !grouped(&whole_groups) || rest.contains(space) || rest.matches(['.', ',']).count() > 1 || matches!(kind, Kind::Per100 | Kind::Rate) {
            return Err(unclear());
        }
        number = format!("{}{}", whole_groups.concat(), rest.replace(',', "."));
        return Ok(number);
    }
    let (commas, points) = (number.matches(',').count(), number.matches('.').count());
    let groups: Vec<&str> = number.split([',', '.']).collect();
    let large = matches!(kind, Kind::Face | Kind::Amount);
    match (commas, points) {
        (0, 0) => Ok(number),
        (0, 1) if kind == Kind::Face && grouped(&groups) => Err(format!("{field}: \"{shown}\" could be {} or {}. Write it without a thousands separator, such as {0}, or as {1}0.", groups.concat(), number)),
        (0, 1) => Ok(number),
        (1, 0) if grouped(&groups) => {
            if !large {
                return Err(format!("{field}: \"{shown}\" could be {} or {}. Write it with a decimal point and no thousands separator.", number.replace(',', "."), groups.concat()));
            }
            notes.push(format!("{field}: \"{shown}\" was read as {}. If the comma is a decimal comma, write a point.", groups.concat()));
            Ok(groups.concat())
        }
        // 1,0000 is a mistyped 10,000 rather than 1.0000.
        (1, 0) if large && groups.last().is_some_and(|d| d.len() > 2) => Err(unclear()),
        (1, 0) => Ok(number.replace(',', ".")),
        (_, 0) | (0, _) => if large && grouped(&groups) { Ok(groups.concat()) } else { Err(unclear()) },
        _ => {
            let comma_last = number.rfind(',') > number.rfind('.');
            let once = if comma_last { commas } else { points } == 1;
            match groups.split_last() {
                Some((decimals, whole)) if once && grouped(whole) => Ok(format!("{}.{decimals}", whole.concat())),
                _ => Err(unclear()),
            }
        }
    }
}

/// None if the field is empty.
pub fn read(field: &str, text: &str, kind: Kind, notes: &mut Vec<String>) -> Result<Option<Number>, String> {
    let text = trimmed(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let example = match kind {
        Kind::Face => "such as 1000",
        Kind::Amount => "such as 946.34",
        Kind::Per100 => "such as 94.63",
        Kind::Rate => "such as 6.5 or 6.5%",
    };
    let invalid = |hint: &str| Err(format!("{field}: \"{shown}\" is not a number this tool can read. Write one number, {example}.{hint}"));
    let Some(start) = text.find(|c: char| c.is_ascii_digit() || matches!(c, '.' | ',')) else { return invalid("") };
    let (before, rest) = text.split_at(start);
    let in_number = |c: char| c.is_ascii_digit() || c.is_whitespace() || matches!(c, '.' | ',' | '\'' | '\u{2019}');
    let (number, after) = rest.split_at(rest.find(|c| !in_number(c)).unwrap_or(rest.len()));
    let (number, mut after) = (number.trim(), after.trim());
    if after.contains('/') {
        return invalid(" Write fractions as decimals: 5 3/4 is 5.75.");
    }
    if after.starts_with(is_minus) {
        return invalid(if matches!(kind, Kind::Per100 | Kind::Amount) { " A price in 32nds must be a decimal here: 99-16 is 99 + 16/32 = 99.5." } else { " A range is not possible." });
    }
    let mut before = before.trim();
    let mut negative = false;
    if let Some(s) = before.strip_prefix(is_minus).or_else(|| before.strip_suffix(is_minus)) {
        (negative, before) = (true, s.trim());
    } else if let Some(s) = before.strip_prefix('+') {
        before = s.trim();
    }
    // 1e5, as programs write numbers. 1,5e5 and 1 000e5 are not read.
    let mut digits = None;
    if let Some(e) = after.strip_prefix(['e', 'E']) {
        let size = e.strip_prefix(['+', '-']).unwrap_or(e);
        let end = e.len() - size.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let (exponent, tail) = e.split_at(end);
        if exponent.ends_with(|c: char| c.is_ascii_digit()) {
            if number.contains(|c: char| c != '.' && !c.is_ascii_digit()) || tail.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '.' | ',')) {
                return invalid(" With an exponent, write only digits and a decimal point before the e, such as 1.5e5.");
            }
            digits = Some(format!("{number}e{exponent}"));
            after = tail.trim();
        }
    }
    let lower = after.to_lowercase();
    let (mut percent, mut factor) = (false, 1.0);
    match kind {
        Kind::Rate => {
            if lower.starts_with("bp") || lower.starts_with("basis") {
                return invalid(" 100 basis points are 1%, so 650 basis points are 6.5%.");
            }
            if let Some(words) = ["%", "percent", "per cent", "pct"].iter().find_map(|p| lower.strip_prefix(p)) {
                percent = true;
                if !matches!(words.trim().trim_start_matches(','), "" | "p.a." | "p.a" | "pa" | "per year" | "a year" | "per annum" | "/year") {
                    return invalid(" Use a yearly percentage without other words. A yield here is compounded as often as the coupon is paid; an effective annual yield e is f × ((1 + e)^(1/f) - 1) with f coupons a year.");
                }
                after = "";
            }
        }
        Kind::Per100 if after == "%" => after = "",
        Kind::Face | Kind::Amount => {
            if after == "%" {
                return invalid(" An amount of money cannot be a percentage.");
            }
            // "100k", "1 million USD"
            let word_end = after.find(|c: char| !c.is_alphabetic()).unwrap_or(after.len());
            let (word, tail) = after.split_at(word_end);
            let found = match (word, word.to_lowercase().as_str()) {
                (_, "k" | "thousand") => Some(1e3),
                ("M", _) | (_, "mm" | "mn" | "mio" | "million") => Some(1e6),
                (_, "bn" | "billion") => Some(1e9),
                ("m", _) => return invalid(" Is m thousand or million? Write the number in full."),
                _ => None,
            };
            if let Some(f) = found {
                (factor, after) = (f, tail.trim());
            }
        }
        _ => {}
    }
    let currency = match (before, after) {
        ("", "") => None,
        ("", c) | (c, "") if kind != Kind::Rate => match currency(c) {
            Some(c) => Some(c),
            None => return invalid(""),
        },
        _ => return invalid(""),
    };
    let digits = match digits {
        Some(d) => d,
        None => plain(field, number, kind, notes)?,
    };
    let Some(value) = digits.parse::<f64>().ok().filter(|v| v.is_finite()) else { return invalid("") };
    Ok(Some(Number { value: if negative { -value } else { value } * factor, percent, currency }))
}

/// A yearly percentage, returned in percent. 0.065 is read as 6.5%, with a note.
pub fn rate(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let Some(n) = read(field, text, Kind::Rate, notes)? else { return Ok(None) };
    let (v, shown) = (n.value, shorten(text));
    let size = v.abs();
    if n.percent || size == 0.0 || (1.0..=100.0).contains(&size) {
        return Ok(Some(v));
    }
    if size > 100.0 {
        return Err(format!("{field}: \"{shown}\" could be {}% or basis points. Write it with a % sign, such as 6.5%.", short(v, 6)));
    }
    let percent = short(v * 100.0, 10);
    if size >= 0.1 {
        return Err(format!("{field}: \"{shown}\" could be {}% or {percent}%. Write it with a % sign.", short(v, 10)));
    }
    notes.push(format!("{field}: \"{shown}\" was read as {percent}%. If you mean {}%, write it with a % sign.", short(v, 10)));
    Ok(Some(percent.parse().unwrap_or(v * 100.0)))
}

/// Without noise: 0.1 + 0.2 is 0.3.
pub fn clean(v: f64, decimals: usize) -> f64 {
    let r = format!("{v:.decimals$}").parse().unwrap_or(v);
    if r == 0.0 { 0.0 } else { r }
}

/// Rounded half up, with commas: 1,234.50.
pub fn fixed(v: f64, decimals: usize) -> String {
    let nudged = v + v.signum() * v.abs() * 1e-14;
    let s = format!("{:.decimals$}", nudged.abs());
    let (whole, fraction) = s.split_once('.').map_or((s.as_str(), None), |(w, f)| (w, Some(f)));
    let mut out = String::new();
    if v < 0.0 && s.bytes().any(|b| (b'1'..=b'9').contains(&b)) {
        out.push('-');
    }
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if let Some(f) = fraction {
        out.push('.');
        out.push_str(f);
    }
    out
}

/// Like `fixed`, without zeros at the end.
pub fn short(v: f64, decimals: usize) -> String {
    let s = fixed(v, decimals);
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}
