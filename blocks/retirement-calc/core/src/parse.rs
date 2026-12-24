//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.

/// Per field.
pub const MAX_CHARS: usize = 100;
/// Digits before the decimal point of an amount.
pub const MAX_INT_DIGITS: usize = 12;
pub const MAX_DECIMALS: usize = 6;

/// ISO 4217 currencies without decimals, and with 3.
const NO_DECIMALS: &str = "BIF CLP DJF GNF ISK JPY KMF KRW PYG RWF UGX VND VUV XAF XOF XPF";
const THREE_DECIMALS: &str = "BHD IQD JOD KWD LYD OMR TND";
const TWO_DECIMALS: &str = "AED AFN ALL AMD ANG AOA ARS AUD AWG AZN BAM BBD BDT BGN BMD BND BOB BRL BSD BTN BWP BYN BZD CAD CDF CHF CNY COP CRC CUP CVE CZK DKK DOP DZD EGP ERN ETB EUR FJD FKP GBP GEL GHS GIP GMD GTQ GYD HKD HNL HTG HUF IDR ILS INR IRR JMD KES KGS KHR KYD KZT LAK LBP LKR LRD LSL MAD MDL MGA MKD MMK MNT MOP MRU MUR MVR MWK MXN MYR MZN NAD NGN NIO NOK NPR NZD PAB PEN PGK PHP PKR PLN QAR RON RSD RUB SAR SBD SCR SDG SEK SGD SHP SLE SOS SRD SSP STN SVC SYP SZL THB TJS TMT TOP TRY TTD TWD TZS UAH USD UYU UZS VES WST XCD YER ZAR ZMW";
const SYMBOLS: [&str; 30] = [
    "US$", "NZ$", "HK$", "A$", "C$", "R$", "S$", "$", "€", "£", "¥", "₹", "₩", "₫", "₺", "₽", "₴", "₪", "₱", "฿", "₦", "₵", "₡", "Rs", "zł", "Kč", "kr", "Ft", "lei", "R",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Currency {
    /// A symbol, or a code in capitals.
    pub unit: String,
    pub decimals: usize,
    pub before: bool,
    pub gap: bool,
}

/// The first currency that was written. All others must be the same.
#[derive(Default)]
pub struct Context {
    pub currency: Option<Currency>,
    pub notes: Vec<String>,
}

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

fn currency(unit: &str, any_case: bool) -> Option<(String, usize)> {
    if SYMBOLS.contains(&unit) {
        return Some((unit.to_string(), if matches!(unit, "₩" | "₫") { 0 } else { 2 }));
    }
    if unit == "Rs." {
        return Some(("Rs".into(), 2));
    }
    let code = if any_case { unit.to_ascii_uppercase() } else { unit.to_string() };
    let listed = |list: &str| code.len() == 3 && list.split(' ').any(|c| c == code);
    let decimals = match () {
        _ if listed(TWO_DECIMALS) => 2,
        _ if listed(NO_DECIMALS) => 0,
        _ if listed(THREE_DECIMALS) => 3,
        _ => return None,
    };
    Some((code, decimals))
}

/// The code for signs that stand for one currency. A bare $ next to USD is a US dollar.
fn iso(unit: &str) -> &str {
    match unit {
        "$" | "US$" => "USD",
        "€" => "EUR",
        "£" => "GBP",
        _ => unit,
    }
}

fn is_minus(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2013}' | '\u{2014}')
}

/// No-break and thin spaces only ever separate thousands.
fn is_group_space(c: char) -> bool {
    matches!(c, '\u{a0}' | '\u{202f}' | '\u{2009}')
}


fn cleaned<'a>(field: &str, text: &'a str) -> Result<&'a str, String> {
    match text.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible.")),
        None => Ok(text.trim()),
    }
}

/// Whole years. None if the field is empty.
pub fn age(field: &str, text: &str, min: u32, max: u32) -> Result<Option<u32>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let whole = match text.split_once('.') {
        Some((w, f)) if !f.is_empty() && f.bytes().all(|b| b == b'0') => w,
        _ => text,
    };
    if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("{field}: \"{shown}\" is not an age in whole years. Enter a number from {min} to {max}, such as 65."));
    }
    let digits = whole.trim_start_matches('0');
    let value = if digits.is_empty() { Ok(0) } else { digits.parse::<u32>() };
    match value {
        Ok(v) if (min..=max).contains(&v) => Ok(Some(v)),
        Ok(1900..=2200) => Err(format!("{field}: {shown} looks like a year. Enter an age in years, such as 65.")),
        _ => Err(format!("{field} must be an age from {min} to {max}, not {shown}.")),
    }
}

/// A percentage, as 6 for 6%. None if the field is empty.
pub fn rate(field: &str, text: &str, min: f64, max: f64, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let invalid = || format!("{field}: \"{shown}\" is not a percentage this field can use. Enter one number such as 6 or 6.5%.");
    let lower = text.to_lowercase();
    let (number, signed) = match lower.strip_suffix('%').or_else(|| lower.strip_suffix("percent")) {
        Some(n) => (n.trim(), true),
        None => (lower.as_str(), false),
    };
    let (negative, digits) = match number.strip_prefix(is_minus) {
        Some(r) => (true, r.trim_start()),
        None => (false, number.strip_prefix('+').unwrap_or(number)),
    };
    let plain = digits.replacen(',', ".", 1);
    if !plain.bytes().all(|b| b.is_ascii_digit() || b == b'.') || !plain.bytes().any(|b| b.is_ascii_digit()) {
        return Err(invalid());
    }
    let size: f64 = plain.parse().map_err(|_| invalid())?;
    let value = if negative && size > 0.0 { -size } else { size };
    if !signed && size > 0.0 && size < 1.0 {
        let whole = percent(value * 100.0);
        return Err(format!("{field}: \"{shown}\" could be {}% or {whole}%. Write {}% for the first, or {whole} for the second.", percent(value), percent(value)));
    }
    if !(min..=max).contains(&value) {
        let hint = if field == "withdrawal_rate" { " It is the part of your savings you take out in the first year, not an amount of money; use desired_income for an amount." } else { "" };
        return Err(format!("{field} must be from {}% to {}%, not {shown}.{hint}", percent(min), percent(max)));
    }
    if digits.contains(',') {
        notes.push(format!("{field}: {shown} was read as {}%, with a decimal comma.", percent(value)));
    }
    Ok(Some(value))
}

/// Up to 4 decimals, without zeros at the end.
pub fn percent(v: f64) -> String {
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

/// An amount of money, 0 or more. None if the field is empty.
pub fn amount(field: &str, text: &str, context: &mut Context) -> Result<Option<f64>, String> {
    let text = cleaned(field, text)?;
    let text = text.strip_prefix('+').unwrap_or(text).trim_start();
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let invalid = || format!("{field}: \"{shown}\" is not an amount this field can use. Enter a number such as 5000.");
    if text.starts_with('(') {
        return Err(format!("{field}: \"{shown}\" could be a negative amount or just an amount in brackets. Enter it without brackets."));
    }
    let first = text.find(|c: char| c.is_ascii_digit() || c == '.' || c == ',').ok_or_else(invalid)?;
    let (before, rest) = text.split_at(first);
    // "Rs.500": this point belongs to the currency.
    let (before, rest) = match rest.strip_prefix('.') {
        Some(r) if before.ends_with("Rs") => (format!("{before}."), r.trim_start()),
        _ => (before.to_string(), rest),
    };
    if before.contains(is_minus) {
        return Err(format!("{field} is negative ({shown}). {}", match field {
            "current_savings" => "Enter 0 if you have no savings; debts are not part of this calculation.",
            "contribution" => "Enter what you add as 0 or more. Money taken out after retirement is set with withdrawal_rate.",
            _ => "Enter the income you want as 0 or more.",
        }));
    }
    let before = before.trim();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '\'' | '\u{2019}') || is_group_space(c))).unwrap_or(rest.len());
    let (typed, after) = rest.split_at(end);
    let typed_len = typed.trim_end_matches(is_group_space).len();
    let (typed, spaced) = (&typed[..typed_len], typed_len < typed.len() || after.starts_with(char::is_whitespace));
    let after = after.trim();

    if after.starts_with(|c: char| c.is_ascii_digit()) || (after.starts_with([',', '.']) && spaced) {
        return Err(format!("{field}: \"{shown}\" could be one number or several. Write one number without spaces, such as 1500."));
    }
    if after.starts_with(|c| is_minus(c) || matches!(c, '+' | '*' | '×' | '~')) || after.starts_with("to ") {
        return Err(format!("{field}: \"{shown}\" is a range or a calculation. Enter one amount, such as 5000."));
    }
    let lower = after.to_lowercase();
    if after.contains('/') || lower.split(|c: char| !c.is_alphabetic()).any(|w| matches!(w, "per" | "a" | "each" | "month" | "monthly" | "week" | "weekly" | "year" | "yearly" | "annual" | "annually" | "mo" | "yr" | "pa" | "pm")) {
        return Err(format!("{field}: \"{shown}\" says what period it is for. Enter only the amount. {}", match field {
            "contribution" => "Set the period with contribution_frequency: monthly or annually.",
            "desired_income" => "It is always for one year: multiply a monthly amount by 12.",
            _ => "It is the total you have saved now.",
        }));
    }
    if after.starts_with('%') || lower.starts_with("percent") {
        return Err(format!("{field}: \"{shown}\" is a percentage. Enter an amount of money{}.", match field {
            "contribution" => "; for 10% of a salary of 60000 a year, enter 6000 and set contribution_frequency to annually",
            "desired_income" => "; for 80% of an income of 60000 a year, enter 48000",
            _ => ", such as 5000",
        }));
    }

    let (mut factor, mut suffix, mut unit) = (1, "", after);
    if currency(after, true).is_none() {
        for (name, value) in [("thousand", 1000), ("million", 1_000_000), ("k", 1000), ("K", 1000), ("m", 1_000_000), ("M", 1_000_000)] {
            let Some(r) = after.strip_prefix(name) else { continue };
            // KR is more likely kroner than thousands of rand.
            if r.is_empty() || r != "R" && currency(r.trim(), false).is_some() {
                (factor, suffix, unit) = (value, name, r.trim());
                break;
            }
        }
    }
    let found = match (before, unit) {
        ("", "") => None,
        ("", u) | (u, "") => {
            let (name, decimals) = currency(u, true).ok_or_else(|| {
                if !u.contains(|c: char| c.is_ascii_digit()) && (u.contains(char::is_alphabetic) || !u.is_ascii()) {
                    format!("{field}: \"{}\" is not a currency this tool knows. Enter only the number, or use a sign or code such as $ or EUR.", shorten(u))
                } else {
                    invalid()
                }
            })?;
            let is_code = name.len() == 3 && name.bytes().all(|b| b.is_ascii_uppercase());
            let is_before = !before.is_empty();
            let gap = is_code || if is_before { text[..first].ends_with(char::is_whitespace) } else { spaced };
            Some(Currency { unit: name, decimals, before: is_before, gap })
        }
        _ => return Err(invalid()),
    };

    let gap = if suffix.len() > 1 { " " } else { "" };
    let (whole, fraction) = digits(field, typed, &format!("{gap}{suffix}"), &mut context.notes)?.ok_or_else(invalid)?;
    let whole = whole.trim_start_matches('0');
    let fraction = fraction.trim_end_matches('0');
    if fraction.len() > MAX_DECIMALS {
        return Err(format!("{field}: \"{shown}\" has {} decimals. At most {MAX_DECIMALS} are possible, so round it first.", fraction.len()));
    }
    let too_large = || format!("{field} is too large. At most {MAX_INT_DIGITS} digits before the decimal point are possible.");
    if whole.len() > MAX_INT_DIGITS {
        return Err(too_large());
    }
    let micros = format!("0{whole}{fraction:0<MAX_DECIMALS$}").parse::<i128>().map_err(|_| invalid())? * factor;
    if micros >= 10_i128.pow((MAX_INT_DIGITS + MAX_DECIMALS) as u32) {
        return Err(too_large());
    }
    if matches!(suffix, "m" | "M") {
        context.notes.push(format!("{field}: {shown} was read as {} million.", percent(micros as f64 / 1e12)));
    }
    if let Some(new) = found {
        match &context.currency {
            Some(old) if iso(&old.unit) != iso(&new.unit) => {
                return Err(format!("{field} is in {}, but another amount is in {}. Convert them to one currency and write it the same way everywhere, or leave it out.", new.unit, old.unit));
            }
            Some(_) => {}
            None => context.currency = Some(new),
        }
    }
    Ok(Some(micros as f64 / 1e6))
}

/// Digits before and after the decimal mark of "1,234.50", "1.234,50", "1'234.50" or
/// "1,23,456". Ok(None) stands for text that is not a number.
fn digits(field: &str, text: &str, k: &str, notes: &mut Vec<String>) -> Result<Option<(String, String)>, String> {
    let mut groups = vec![String::new()];
    let mut seps = Vec::new();
    for c in text.chars() {
        if c.is_ascii_digit() {
            groups.last_mut().unwrap().push(c);
        } else {
            seps.push(match c {
                '\u{2019}' => '\'',
                c if is_group_space(c) => ' ',
                c => c,
            });
            groups.push(String::new());
        }
    }
    let Some(&last) = seps.last() else {
        return Ok((!groups[0].is_empty()).then(|| (groups[0].clone(), String::new())));
    };
    let is_mark = |c: char| c == '.' || c == ',';
    if seps.len() == 1 && is_mark(last) {
        let (whole, rest) = (&groups[0], &groups[1]);
        if rest.is_empty() {
            return Ok(None);
        }
        if rest.len() == 3 && !whole.is_empty() && !whole.starts_with('0') {
            if last == ',' && whole.len() <= 3 {
                notes.push(format!("{field}: {text}{k} was read as {whole}{rest}{k}, with a thousands comma. If you mean {whole}.{rest}{k}, write {whole}.{rest}0{k}."));
                return Ok(Some((format!("{whole}{rest}"), String::new())));
            }
            if last == ',' || whole.len() <= 3 {
                return Err(format!("{field}: {text}{k} could be {whole}{rest}{k} or {whole}.{rest}{k}. Write {whole}{rest}{k} for the first, or {whole}.{rest}0{k} for the second."));
            }
        }
        if last == ',' {
            let w = if whole.is_empty() { "0" } else { whole };
            notes.push(format!("{field}: {text}{k} was read as {w}.{rest}{k}, with a decimal comma."));
        }
        return Ok(Some((whole.clone(), rest.clone())));
    }
    // With two kinds of separator, the last one is the decimal mark: 1.234,50.
    let has_fraction = is_mark(last) && seps[..seps.len() - 1].iter().all(|s| *s != last);
    let (grouped, group_seps, fraction) = if has_fraction { (&groups[..groups.len() - 1], &seps[..seps.len() - 1], groups[groups.len() - 1].clone()) } else { (&groups[..], &seps[..], String::new()) };
    let same = group_seps.iter().all(|s| *s == group_seps[0]);
    if !same || has_fraction && fraction.is_empty() || !well_grouped(grouped, group_seps[0] == ',') {
        return Err(format!("{field}: \"{}\" is not one number. Use separators only between groups of three digits, as in 1,234.50, or leave them out.", shorten(text)));
    }
    Ok(Some((grouped.concat(), fraction)))
}

/// 1,234,567 or, for commas, the Indian 12,34,567.
fn well_grouped(groups: &[String], commas: bool) -> bool {
    let [first, middle @ .., last] = groups else { return false };
    let start = |max: usize| (1..=max).contains(&first.len()) && !first.starts_with('0') && last.len() == 3;
    start(3) && middle.iter().all(|g| g.len() == 3) || commas && !middle.is_empty() && start(2) && middle.iter().all(|g| g.len() == 2)
}
