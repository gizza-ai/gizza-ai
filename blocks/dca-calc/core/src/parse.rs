//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.

/// Per amount.
pub const MAX_CHARS: usize = 100;
/// Digits before the decimal point of an amount or price.
pub const MAX_INT_DIGITS: usize = 12;
/// Decimals of an amount.
pub const MAX_DECIMALS: usize = 6;
/// Decimals of a price; some tokens cost 0.00001234.
pub const MAX_PRICE_DECIMALS: usize = 12;
pub const MAX_PRICES: usize = 1000;
pub const MAX_LIST_CHARS: usize = 50_000;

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
pub fn shorten(s: &str) -> String {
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

/// A percentage, as 6 for 6%. None if the field is empty.
pub fn rate(field: &str, text: &str, (min, max): (f64, f64), notes: &mut Vec<String>) -> Result<Option<f64>, String> {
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
        let (part, whole) = (percent(value), percent(value * 100.0));
        return Err(format!("{field}: \"{shown}\" could be {part}% or {whole}%. Write {part}% for the first, or {whole} for the second."));
    }
    if !(min..=max).contains(&value) {
        return Err(format!("{field} must be from {}% to {}%, not {shown}. It is the return per year.", percent(min), percent(max)));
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    Years,
    Months,
    Purchases,
}

impl Unit {
    pub fn name(self) -> &'static str {
        match self {
            Unit::Years => "years",
            Unit::Months => "months",
            Unit::Purchases => "purchases",
        }
    }
}

/// The length of the plan. A unit in the text must not contradict duration_unit.
pub fn duration(text: &str, unit: &str, notes: &mut Vec<String>) -> Result<Option<(f64, Unit)>, String> {
    let chosen = match unit.trim().to_ascii_lowercase().as_str() {
        "" => None,
        "years" => Some(Unit::Years),
        "months" => Some(Unit::Months),
        "purchases" => Some(Unit::Purchases),
        _ => return Err("duration_unit must be years, months or purchases.".into()),
    };
    let text = cleaned("duration", text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let invalid = || format!("duration: \"{shown}\" could not be read. Enter one number such as 10 or 1.5, and set duration_unit to years, months or purchases.");
    let end = text.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(text.len());
    let (number, rest) = text.split_at(end);
    let written = match rest.trim().to_lowercase().as_str() {
        "" => None,
        "y" | "yr" | "yrs" | "year" | "years" => Some(Unit::Years),
        "mo" | "mos" | "month" | "months" => Some(Unit::Months),
        "purchase" | "purchases" | "payments" | "times" => Some(Unit::Purchases),
        "m" => return Err(format!("duration: \"{shown}\" is not clear. Enter only the number, and set duration_unit to months.")),
        _ => return Err(invalid()),
    };
    if let (Some(w), Some(c)) = (written, chosen) {
        if w != c {
            return Err(format!("duration says \"{shown}\", but duration_unit is {}. Set duration_unit to {}, or change the duration.", c.name(), w.name()));
        }
    }
    let unit = written.or(chosen).unwrap_or(Unit::Years);
    let value: f64 = match number.split_once(',') {
        Some((_, f)) if f.len() == 3 || f.contains(['.', ',']) => return Err(format!("duration: \"{shown}\" is not clear. Write the number without a thousands separator, or with a decimal point.")),
        Some(_) => number.replacen(',', ".", 1),
        None => number.to_string(),
    }
    .parse()
    .map_err(|_| invalid())?;
    if value == 0.0 {
        return Err("duration must be above 0.".into());
    }
    if unit == Unit::Years && (1900.0..=2200.0).contains(&value) {
        return Err(format!("duration: {shown} looks like a calendar year. Enter how long you invest, such as 10 for 10 years."));
    }
    if number.contains(',') {
        notes.push(format!("duration: {shown} was read as {value}, with a decimal comma."));
    }
    Ok(Some((value, unit)))
}

/// A number as it was written.
struct Raw<'a> {
    number: &'a str,
    /// "k", " million"
    suffix: &'static str,
    exponent: i32,
    currency: Option<Currency>,
}

/// Splits "$50k" into its parts. `field` is for messages.
fn raw<'a>(field: &str, text: &'a str) -> Result<Raw<'a>, String> {
    let is_price = field != "amount";
    let example = if is_price { "24.50" } else { "500" };
    let text = text.strip_prefix('+').unwrap_or(text).trim_start();
    let shown = shorten(text);
    let invalid = || format!("{field}: \"{shown}\" is not a number this field can use. Enter a number such as {example}.");
    if text.starts_with('(') {
        return Err(format!("{field}: \"{shown}\" could be a negative number or just a number in brackets. Enter it without brackets."));
    }
    let first = text.find(|c: char| c.is_ascii_digit() || c == '.' || c == ',').ok_or_else(invalid)?;
    let (before, rest) = text.split_at(first);
    // "Rs.500": this point belongs to the currency.
    let (before, rest) = match rest.strip_prefix('.') {
        Some(r) if before.ends_with("Rs") => (format!("{before}."), r.trim_start()),
        _ => (before.to_string(), rest),
    };
    if before.contains(is_minus) {
        return Err(format!("{field} is negative ({shown}). Enter {}.", if is_price { "a price above 0; for a list, write one price per line without a dash in front" } else { "what you invest as a number above 0; sales and withdrawals are not part of this calculation" }));
    }
    let before = before.trim();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '\'' | '\u{2019}') || is_group_space(c))).unwrap_or(rest.len());
    let (typed, after) = rest.split_at(end);
    let typed_len = typed.trim_end_matches(is_group_space).len();
    let (number, spaced) = (&typed[..typed_len], typed_len < typed.len() || after.starts_with(char::is_whitespace));
    let after = after.trim();

    if after.starts_with(|c: char| c.is_ascii_digit()) || (after.starts_with([',', '.']) && spaced) {
        return Err(if is_price {
            format!("{field}: \"{shown}\" could be one price or several. Put each price on its own line, or put a comma and a space, or a semicolon, between prices, and write 1500 without a space.")
        } else {
            format!("{field}: \"{shown}\" could be one number or several. Write one number without spaces, such as 1500.")
        });
    }
    if after.starts_with(|c| is_minus(c) || matches!(c, '+' | '*' | '×' | '~')) || after.starts_with("to ") {
        return Err(format!("{field}: \"{shown}\" is a range or a calculation. Enter one number, such as {example}."));
    }
    let lower = after.to_lowercase();
    if after.contains('/') || lower.split(|c: char| !c.is_alphabetic()).any(|w| matches!(w, "per" | "a" | "each" | "every" | "month" | "monthly" | "week" | "weekly" | "quarter" | "quarterly" | "year" | "yearly" | "annually" | "mo" | "yr" | "pa" | "pm" | "total" | "share")) {
        return Err(format!("{field}: \"{shown}\" contains more than the number. Enter only the number{}.", if is_price { "" } else { "; set how often you invest with frequency, and say with amount_is whether it is one purchase or the total" }));
    }
    if after.starts_with('%') || lower.starts_with("percent") {
        return Err(format!("{field}: \"{shown}\" is a percentage. Enter an amount of money, such as {example}."));
    }

    let (mut exponent, mut suffix, mut unit) = (0, "", after);
    if currency(after, true).is_none() {
        for (name, value) in [("thousand", 3), ("million", 6), ("k", 3), ("K", 3), ("m", 6), ("M", 6)] {
            let Some(r) = after.strip_prefix(name) else { continue };
            // KR is more likely kroner than thousands of rand.
            if r.is_empty() || r != "R" && currency(r.trim(), false).is_some() {
                (exponent, suffix, unit) = (value, name, r.trim());
                break;
            }
        }
    }
    let currency = match (before, unit) {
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
    Ok(Raw { number, suffix, exponent, currency })
}

impl Context {
    fn check_currency(&mut self, field: &str, new: Option<Currency>) -> Result<(), String> {
        match (&self.currency, new) {
            (Some(old), Some(new)) if iso(&old.unit) != iso(&new.unit) => {
                Err(format!("{field} is in {}, but another number is in {}. Convert them to one currency and write it the same way everywhere, or leave it out.", new.unit, old.unit))
            }
            (None, new) => {
                self.currency = new;
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

/// What one number says about the decimal mark.
#[derive(Clone, Copy, PartialEq)]
enum Mark {
    /// No mark at all.
    None,
    Known(char),
    /// 1,500 or 1.500
    Open(char),
}

/// Splits "1,234.50" into groups and separators.
fn groups(number: &str) -> (Vec<&str>, Vec<char>) {
    let seps = number
        .chars()
        .filter(|c| !c.is_ascii_digit())
        .map(|c| match c {
            '\u{2019}' => '\'',
            c if is_group_space(c) => ' ',
            c => c,
        })
        .collect();
    (number.split(|c: char| !c.is_ascii_digit()).collect(), seps)
}

fn mark(number: &str) -> Mark {
    let (groups, seps) = groups(number);
    let marks: Vec<char> = seps.iter().copied().filter(|c| matches!(c, '.' | ',')).collect();
    let Some(last) = marks.last().copied() else { return Mark::None };
    if marks.iter().any(|c| *c != last) || marks.len() == 1 && seps.len() > 1 {
        return Mark::Known(last);
    }
    if marks.len() > 1 {
        return Mark::Known(if last == ',' { '.' } else { ',' });
    }
    let (whole, fraction) = (groups[0], groups[1]);
    if fraction.len() == 3 && (1..=3).contains(&whole.len()) && !whole.starts_with('0') { Mark::Open(last) } else { Mark::Known(last) }
}

/// The value, given the decimal mark.
fn value(field: &str, raw: &Raw, decimal: char, max_decimals: usize) -> Result<f64, String> {
    let shown = shorten(raw.number);
    let bad = || format!("{field}: \"{shown}\" is not one number. Use separators only between groups of three digits, as in 1,234.50, or leave them out.");
    let (groups, seps) = groups(raw.number);
    let (whole, fraction, inner) = match seps.last() {
        Some(last) if *last == decimal => (&groups[..groups.len() - 1], groups[groups.len() - 1], &seps[..seps.len() - 1]),
        _ => (&groups[..], "", &seps[..]),
    };
    if !inner.is_empty() && (inner.iter().any(|s| *s != inner[0] || *s == decimal) || !well_grouped(whole, inner[0] == ',')) {
        return Err(bad());
    }
    if inner.len() < seps.len() && fraction.is_empty() || raw.number.is_empty() {
        return Err(bad());
    }
    let whole = whole.concat();
    let (whole, fraction) = (whole.trim_start_matches('0'), fraction.trim_end_matches('0'));
    if fraction.len() > max_decimals {
        return Err(format!("{field}: \"{shown}\" has {} decimals. At most {max_decimals} are possible, so round it first.", fraction.len()));
    }
    let too_large = || format!("{field} is too large. At most {MAX_INT_DIGITS} digits before the decimal point are possible.");
    if whole.len() > MAX_INT_DIGITS {
        return Err(too_large());
    }
    let v: f64 = format!("0{whole}.{fraction}0e{}", raw.exponent).parse().map_err(|_| bad())?;
    if v >= 10_f64.powi(MAX_INT_DIGITS as i32) { Err(too_large()) } else { Ok(v) }
}

/// An amount of money above 0. None if the field is empty.
pub fn amount(text: &str, context: &mut Context) -> Result<Option<f64>, String> {
    let field = "amount";
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(text);
    let raw = raw(field, text)?;
    let gap = if raw.suffix.len() > 1 { " " } else { "" };
    let (n, k) = (raw.number, format!("{gap}{}", raw.suffix));
    let decimal = match mark(n) {
        Mark::Open('.') => {
            return Err(format!("{field}: {n}{k} could be {}{k} or {n}{k}. Write {}{k} for the first, or {n}0{k} for the second.", n.replace('.', ""), n.replace('.', "")));
        }
        Mark::Open(_) => {
            let point = n.replace(',', ".");
            context.notes.push(format!("{field}: {n}{k} was read as {}{k}, with a thousands comma. If you mean {point}{k}, write {point}0{k}.", n.replace(',', "")));
            '.'
        }
        Mark::Known(c) => c,
        Mark::None => '.',
    };
    let v = value(field, &raw, decimal, MAX_DECIMALS)?;
    if v == 0.0 {
        return Err("amount must be above 0.".into());
    }
    if mark(n) == Mark::Known(',') && !n.contains('.') {
        context.notes.push(format!("{field}: {n}{k} was read as {}{k}, with a decimal comma.", n.replace(',', ".")));
    }
    if matches!(raw.suffix, "m" | "M") {
        context.notes.push(format!("{field}: {shown} was read as {} million.", v / 1e6));
    }
    context.check_currency(field, raw.currency)?;
    Ok(Some(v))
}

/// A date, or anything else next to a price that shows a pasted table.
fn looks_like_date(text: &str) -> bool {
    const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    let digits_around = |sep: char| text.split(sep).count() > 1 && text.split(sep).all(|p| p.starts_with(|c: char| c.is_ascii_digit()));
    text.contains([':', '/'])
        || digits_around('-') && text.matches('-').count() > 1
        || text.split(|c: char| !c.is_alphabetic()).any(|w| w.get(..3).is_some_and(|m| MONTHS.contains(&m.to_ascii_lowercase().as_str())))
}

/// Cuts the list into prices, each with its name for messages.
fn cut<'a>(text: &'a str, notes: &mut Vec<String>) -> Result<Vec<(String, &'a str)>, String> {
    let has_digit = |s: &str| s.contains(|c: char| c.is_ascii_digit());
    let trimmed = |s: &'a str| s.trim_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '|' | '"'));
    let mut lines: Vec<(usize, &str)> = text.lines().enumerate().map(|(i, l)| (i + 1, trimmed(l))).collect();
    while lines.last().is_some_and(|l| l.1.is_empty()) {
        lines.pop();
    }
    let start = lines.iter().position(|l| !l.1.is_empty()).unwrap_or(0);
    lines.drain(..start);
    // "Price" above a column
    if lines.len() > 1 && !has_digit(lines[0].1) {
        lines.remove(0);
    }
    let blank = lines.iter().filter(|l| l.1.is_empty()).count();
    lines.retain(|l| !l.1.is_empty());
    if blank > 0 && lines.len() > 1 {
        notes.push(format!("prices: {blank} empty {} skipped. If a price is missing there, add it.", if blank == 1 { "line was" } else { "lines were" }));
    }
    if lines.len() > 1 {
        for (n, line) in &lines {
            if line.contains([';', '\t', '|']) || line.contains(", ") {
                return Err(format!("prices, line {n}: \"{}\" has more than one value. Paste only the prices: one per line, or all of them on one line.", shorten(line)));
            }
        }
        return Ok(lines.into_iter().map(|(n, l)| (format!("prices, line {n}"), l)).collect());
    }
    let Some((_, line)) = lines.pop() else { return Ok(Vec::new()) };
    let one = "prices";
    let numbered = |parts: Vec<&'a str>| -> Result<Vec<(String, &'a str)>, String> {
        let trim = |s: &'a str| s.trim_matches(|c: char| c.is_whitespace() || c == '"');
        let parts: Vec<_> = parts.into_iter().enumerate().map(|(i, p)| (format!("prices, no. {}", i + 1), trim(p))).collect();
        match parts.iter().find(|p| p.1.is_empty()) {
            Some((name, _)) => Err(format!("{name} is empty. Remove the extra separator, or add the missing price.")),
            None => Ok(parts),
        }
    };
    if line.contains([';', '\t', '|']) {
        return numbered(line.split([';', '\t', '|']).collect());
    }
    if line.contains(", ") {
        let parts = numbered(line.split(", ").collect())?;
        for (name, p) in &parts {
            if raw(name, p).is_ok_and(|r| mark(r.number) == Mark::Known(',') && !r.number.contains('.')) {
                return Err(format!("{name}: \"{}\" could be one price with a decimal comma or two prices. Put each price on its own line, and write decimals with a point.", shorten(p)));
            }
        }
        return Ok(parts);
    }
    if !line.contains(',') {
        return Ok(vec![(one.into(), line)]);
    }
    // Commas without a space: 20,16,25 is a list, but 1,500 or 100,105,110 can be one number.
    let single = raw(one, line).is_ok_and(|r| match mark(r.number) {
        Mark::Known(c) => value(one, &r, c, MAX_PRICE_DECIMALS).is_ok(),
        _ => true,
    });
    if single {
        return Err(format!("prices: \"{}\" could be one price or several. Put each price on its own line, or put a comma and a space between prices.", shorten(line)));
    }
    numbered(line.split(',').collect())
}

/// The list, and the current price if there is one. All are read with the same decimal mark.
pub fn prices(list: &str, current: &str, context: &mut Context) -> Result<(Vec<f64>, Option<f64>), String> {
    if list.chars().nth(MAX_LIST_CHARS).is_some() {
        return Err(format!("prices is too long. At most {MAX_LIST_CHARS} characters are possible."));
    }
    let list = list.trim();
    // A list as code writes it.
    let list = list.strip_prefix('[').and_then(|l| l.strip_suffix(']')).unwrap_or(list);
    let mut items = cut(list, &mut context.notes)?;
    let count = items.len();
    if count > MAX_PRICES {
        return Err(format!("prices has {count} prices. At most {MAX_PRICES} are possible."));
    }
    let current = cleaned("current_price", current)?;
    if !current.is_empty() {
        if count == 0 {
            return Err("current_price is only used together with prices. Add the prices you bought at, or leave current_price empty.".into());
        }
        items.push(("current_price".into(), current));
    }
    let mut raws = Vec::with_capacity(items.len());
    for (name, text) in items {
        if text.chars().nth(MAX_CHARS).is_some() {
            return Err(format!("{name} is too long. At most {MAX_CHARS} characters are possible for one price."));
        }
        if looks_like_date(text) {
            return Err(format!("{name}: \"{}\" contains a date or more than a price. Paste only the prices, in the order you bought.", shorten(text)));
        }
        let r = raw(&name, text)?;
        context.check_currency(&name, r.currency.clone())?;
        raws.push((name, r));
    }

    // One decimal mark for the whole list. A number such as 1,500 follows the others.
    let first = |m: Mark| raws.iter().find(|(_, r)| mark(r.number) == m).map(|(_, r)| r.number);
    let conflict = |a: &str, b: &str| Err(format!("prices: \"{}\" and \"{}\" use different decimal marks. Write all prices the same way, such as 1500.25.", shorten(a), shorten(b)));
    let (point, comma) = (first(Mark::Known('.')), first(Mark::Known(',')));
    let (open_point, open_comma) = (first(Mark::Open('.')), first(Mark::Open(',')));
    let decimal = match (point, comma) {
        (Some(p), Some(c)) => return conflict(p, c),
        (Some(p), None) => {
            if let Some(c) = open_comma {
                context.notes.push(format!("prices: {c} was read as {}, because {p} has a decimal point.", c.replace(',', "")));
            }
            '.'
        }
        (None, Some(c)) => {
            context.notes.push(format!("prices: {c} was read with a decimal comma{}.", match open_point {
                Some(p) => format!(", so {p} is {}", p.replace('.', "")),
                None => match open_comma {
                    Some(o) => format!(", and so was {o}"),
                    None => String::new(),
                },
            }));
            ','
        }
        (None, None) => match (open_point, open_comma) {
            (Some(p), Some(c)) => return conflict(p, c),
            (Some(p), None) => {
                context.notes.push(format!("prices: {p} was read with a decimal point, not as {}.", p.replace('.', "")));
                '.'
            }
            (None, Some(c)) => {
                let point = c.replace(',', ".");
                context.notes.push(format!("prices: {c} was read as {}, with a thousands comma. If these are decimals, write them with a point: {point}.", c.replace(',', "")));
                '.'
            }
            (None, None) => '.',
        },
    };
    let mut out = Vec::with_capacity(raws.len());
    for (name, r) in &raws {
        let v = value(name, r, decimal, MAX_PRICE_DECIMALS)?;
        // Worth nothing now is possible; buying at 0 is not.
        if v == 0.0 && name != "current_price" {
            return Err(format!("{name} is 0. Nothing can be bought at a price of 0; remove it, or enter the price you paid."));
        }
        out.push(v);
    }
    let current = (out.len() > count).then(|| out.pop()).flatten();
    Ok((out, current))
}

/// 1,234,567 or, for commas, the Indian 12,34,567.
fn well_grouped(groups: &[&str], commas: bool) -> bool {
    let [first, middle @ .., last] = groups else { return false };
    let start = |max: usize| (1..=max).contains(&first.len()) && !first.starts_with('0') && last.len() == 3;
    start(3) && middle.iter().all(|g| g.len() == 3) || commas && !middle.is_empty() && start(2) && middle.iter().all(|g| g.len() == 2)
}
