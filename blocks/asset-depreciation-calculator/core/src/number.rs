//! Reads the fields. Text with two plausible readings is an error, or is read the usual way
//! with a note.

/// Per field, except the list of units.
pub const MAX_CHARS: usize = 100;
pub const MAX_LIST_CHARS: usize = 5000;
/// Rows of a schedule, and so the entries of the list of units.
pub const MAX_YEARS: usize = 100;
/// Amounts and units stay below 10^12.
pub const MAX_INT_DIGITS: usize = 12;
/// Units and the factor are counted in steps of 0.0001.
pub const UNIT_DECIMALS: usize = 4;
pub const UNIT: i128 = 10_000;

/// Ticks per year: every month, and every useful life with 4 decimals, is a whole number.
pub const YEAR: i128 = 120_000;
pub const MONTH: i128 = YEAR / 12;

const CODES: &str = "AED ARS AUD BGN BRL CAD CHF CLP CNY COP CZK DKK EGP EUR GBP HKD HUF IDR ILS INR ISK JPY KES KRW KWD MAD MXN MYR NGN NOK NZD PEN PHP PKR PLN QAR RON RSD RUB SAR SEK SGD THB TRY TWD UAH USD VND ZAR";
const SYMBOLS: [&str; 27] = [
    "us$", "nz$", "hk$", "a$", "c$", "r$", "s$", "$", "€", "£", "¥", "₹", "₩", "₫", "₺", "₽", "₴", "₪", "₱", "฿", "₦", "rs.", "rs", "zł", "kč", "kr.", "kr",
];

/// For messages: at most 40 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

pub fn trimmed<'a>(field: &str, text: &'a str) -> Result<&'a str, String> {
    match text.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{field}: this is too long. At most {MAX_CHARS} characters are possible.")),
        None => Ok(text.trim()),
    }
}

fn digits_only(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_minus(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2013}' | '\u{2014}')
}

/// The unit of an amount, in lower case. None if it is not a currency.
fn currency(s: &str) -> Option<String> {
    let low = s.to_lowercase();
    let listed = SYMBOLS.contains(&low.as_str()) || low.len() == 3 && CODES.split(' ').any(|c| c.eq_ignore_ascii_case(&low));
    let name = match low.as_str() {
        "$" | "us$" => "usd",
        "€" => "eur",
        "£" => "gbp",
        "rs" | "rs." | "₹" => "inr",
        "kr." => "kr",
        other => other,
    };
    listed.then(|| name.to_string())
}

/// 1,234,567 or, for commas, the Indian 12,34,567.
fn well_grouped(groups: &[&str], commas: bool) -> bool {
    let [first, middle @ .., last] = groups else { return false };
    let start = |max: usize| (1..=max).contains(&first.len()) && !first.starts_with('0') && last.len() == 3;
    start(3) && middle.iter().all(|g| g.len() == 3) || commas && !middle.is_empty() && start(2) && middle.iter().all(|g| g.len() == 2)
}

/// Digits before and after the decimal mark.
struct Digits {
    whole: String,
    fraction: String,
}

/// `number` starts and ends with a digit, or has one mark at an end. `k` is the multiplier as
/// it was written, for messages.
fn digits(field: &str, number: &str, k: &str, notes: &mut Vec<String>) -> Result<Digits, String> {
    let bad = || format!("{field}: \"{}\" is not one number. Use separators only between groups of three digits, as in 1,234.50, or leave them out.", shorten(number));
    let groups: Vec<&str> = number.split(|c: char| !c.is_ascii_digit()).collect();
    let marks: Vec<char> = number
        .chars()
        .filter(|c| !c.is_ascii_digit())
        .map(|c| match c {
            '\u{2019}' => '\'',
            '\u{a0}' | '\u{202f}' | '\u{2009}' => ' ',
            c => c,
        })
        .collect();
    let whole_only = |whole: String| Ok(Digits { whole, fraction: String::new() });
    let Some(&last) = marks.last() else { return whole_only(number.to_string()) };
    let others = &marks[..marks.len() - 1];
    if !marks.iter().all(|c| matches!(c, '.' | ',' | '\'' | ' ')) {
        return Err(bad());
    }
    let is_decimal = matches!(last, '.' | ',') && !others.contains(&last);
    if !is_decimal {
        // 1,234,567 or 30 000
        if others.iter().any(|c| *c != last) || !well_grouped(&groups, last == ',') {
            return Err(bad());
        }
        return whole_only(groups.concat());
    }
    let (fraction, whole) = groups.split_last().ok_or_else(bad)?;
    if !others.is_empty() {
        if others.iter().any(|c| *c != others[0]) || !well_grouped(whole, others[0] == ',') {
            return Err(bad());
        }
        return Ok(Digits { whole: whole.concat(), fraction: fraction.to_string() });
    }
    let whole = whole.concat();
    if fraction.len() == 3 && well_grouped(&groups, false) {
        let joined = groups.concat();
        if last == '.' {
            // 1.5 for 1.500, but 1.2340 for 1.234, which would be unclear again
            let short = fraction.trim_end_matches('0');
            let point = match short.len() {
                0 => whole,
                3 => format!("{whole}.{short}0"),
                _ => format!("{whole}.{short}"),
            };
            return Err(format!("{field}: \"{number}{k}\" could be {joined}{k} or {point}{k}. Write one of these instead."));
        }
        notes.push(format!("{field}: {number}{k} was read as {joined}{k}, with a thousands comma."));
        return whole_only(joined);
    }
    if last == ',' {
        notes.push(format!("{field}: {number}{k} was read as {whole}.{fraction}{k}, with a decimal comma."));
    }
    Ok(Digits { whole, fraction: fraction.to_string() })
}

impl Digits {
    /// The value times 10^(decimals + exponent), and whether that needed rounding.
    fn scaled(&self, field: &str, decimals: usize, exponent: usize) -> Result<(i128, bool), String> {
        let places = decimals + exponent;
        let whole = self.whole.trim_start_matches('0');
        let too_large = || format!("{field}: this is too large. It must be below 10^{MAX_INT_DIGITS} (a trillion).");
        if whole.len() > MAX_INT_DIGITS {
            return Err(too_large());
        }
        let fraction = self.fraction.trim_end_matches('0');
        let (kept, cut) = fraction.split_at(fraction.len().min(places));
        let digits = format!("0{whole}{kept}{}", "0".repeat(places - kept.len()));
        let value: i128 = digits.parse().map_err(|_| too_large())?;
        let value = value + i128::from(cut.bytes().next().is_some_and(|b| b >= b'5'));
        if value >= 10_i128.pow((MAX_INT_DIGITS + decimals) as u32) {
            return Err(too_large());
        }
        Ok((value, !cut.is_empty()))
    }
}

/// "$30k" or "100,000 miles": the value with so many decimals, and the currency.
fn quantity(field: &str, text: &str, money: bool, notes: &mut Vec<String>) -> Result<(i128, Option<String>), String> {
    let shown = shorten(text);
    let example = if money { "30000" } else { "1500" };
    let invalid = || format!("{field}: \"{shown}\" is not a number this field can use. Enter one number such as {example}.");
    let text = text.strip_prefix('+').unwrap_or(text).trim_start();
    if text.contains('(') {
        return Err(format!("{field}: \"{shown}\" could be a negative number or just a number in brackets. Enter it without brackets."));
    }
    let first = text.find(|c: char| c.is_ascii_digit()).ok_or_else(invalid)?;
    // ".50", but not "Rs.500"
    let first = if text[..first].ends_with('.') && !text[..first].trim_end_matches('.').ends_with(char::is_alphabetic) { first - 1 } else { first };
    let (before, rest) = text.split_at(first);
    if before.contains(is_minus) {
        return Err(format!("{field}: {shown} is negative. Enter a number of 0 or more."));
    }
    let end = rest.rfind(|c: char| c.is_ascii_digit()).map_or(0, |i| i + 1);
    let (number, after) = rest.split_at(end);
    let after = after.strip_prefix('.').unwrap_or(after).trim();
    if after.starts_with('%') {
        return Err(format!("{field}: \"{shown}\" is a percentage. Enter one number such as {example}."));
    }
    if number.contains(|c: char| c.is_alphabetic() || is_minus(c) || matches!(c, '/' | '*' | '+' | '~' | ':')) {
        return Err(format!("{field}: \"{shown}\" is more than one number. Enter one number such as {example}."));
    }
    let low = after.to_lowercase();
    let (mut exponent, mut suffix, mut unit) = (0, "", low.as_str());
    for (name, value) in [("thousand", 3), ("million", 6), ("billion", 9), ("bn", 9), ("k", 3), ("m", 6)] {
        let Some(r) = low.strip_prefix(name) else { continue };
        if !r.starts_with(char::is_alphabetic) || currency(r).is_some() && currency(&low).is_none() {
            (exponent, suffix, unit) = (value, name, r.trim());
            break;
        }
    }
    if suffix == "m" && !money {
        return Err(format!("{field}: \"{shown}\" could mean million or a unit such as metres. Write the number in full."));
    }
    let before = before.trim();
    let mut found = None;
    if money {
        found = match (before, unit) {
            ("", "") => None,
            ("", u) | (u, "") => Some(currency(u).ok_or_else(|| format!("{field}: \"{}\" is not a currency this tool knows. Enter only the number.", shorten(u)))?),
            _ => return Err(invalid()),
        };
    } else if !before.is_empty() || unit.chars().count() > 20 || !unit.chars().all(|c| c.is_alphabetic() || c == ' ') || unit.split(' ').any(|w| matches!(w, "per" | "a" | "each" | "year" | "years" | "month" | "months")) {
        return Err(invalid());
    }
    let k = match suffix.len() {
        0 | 1 => suffix.to_string(),
        _ => format!(" {suffix}"),
    };
    let decimals = if money { 2 } else { UNIT_DECIMALS };
    let (value, rounded) = digits(field, number, &k, notes)?.scaled(field, decimals, exponent)?;
    let read = if money { money_text(value) } else { units_text(value) };
    if rounded {
        notes.push(format!("{field}: {shown} was rounded to {read}."));
    } else if exponent > 0 {
        notes.push(format!("{field}: {shown} was read as {read}."));
    }
    Ok((value, found))
}

/// An amount in cents. None if the field is empty. All amounts must have the same currency.
pub fn money(field: &str, text: &str, unit: &mut Option<String>, notes: &mut Vec<String>) -> Result<Option<i128>, String> {
    let text = trimmed(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let (value, found) = quantity(field, text, true, notes)?;
    match (unit.as_ref(), found) {
        (Some(old), Some(new)) if *old != new => return Err(format!("{field}: this is in {}, but the cost is in {}. Use one currency for both.", new.to_uppercase(), old.to_uppercase())),
        (None, new) => *unit = new,
        _ => {}
    }
    Ok(Some(value))
}

/// In steps of 0.0001.
pub fn units(field: &str, text: &str, notes: &mut Vec<String>) -> Result<i128, String> {
    quantity(field, trimmed(field, text)?, false, notes).map(|q| q.0)
}

/// Cuts the list into one text per year.
pub fn unit_list(field: &str, text: &str) -> Result<Vec<String>, String> {
    if text.chars().nth(MAX_LIST_CHARS).is_some() {
        return Err(format!("{field}: this is too long. At most {MAX_LIST_CHARS} characters are possible."));
    }
    let text = text.trim();
    let text = text.strip_prefix('[').and_then(|t| t.strip_suffix(']')).unwrap_or(text);
    let text = text.trim_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ';'));
    let unclear = || format!("{field}: \"{}\" could be one number or several. Put a semicolon or a new line between the years, and write numbers without separators, such as 1500; 1200.", shorten(text));
    let several = ['\n', ';', '\t', '|'];
    let items: Vec<&str> = if text.contains(several) {
        text.split(several).collect()
    } else if text.contains(", ") {
        text.split(", ").collect()
    } else if text.contains(',') {
        // Without "miles" at the end
        let parts: Vec<&str> = text.trim_end_matches(|c: char| c.is_alphabetic() || c == ' ').split(',').collect();
        let plain = parts.iter().all(|p| digits_only(p));
        if plain && well_grouped(&parts, false) {
            // 1,500 and 12,500,000 are numbers; 100,200 and 12,500,900 may be lists.
            if parts[1..].iter().any(|p| p.starts_with('0')) || parts.len() == 2 && parts[0].len() < 3 { vec![text] } else { return Err(unclear()) }
        } else if plain && parts.len() == 2 && parts[1].len() < 3 {
            return Err(unclear());
        } else if parts.len() == 2 && parts[1].contains('.') && digits_only(parts[0]) && parts[1].find('.') == Some(3) && parts[0].len() <= 3 {
            vec![text]
        } else {
            text.split(',').collect()
        }
    } else {
        let parts: Vec<&str> = text.split_whitespace().collect();
        let numbers = parts.len() > 1 && parts.iter().all(|p| p.starts_with(|c: char| c.is_ascii_digit()));
        match numbers {
            true if well_grouped(&parts, false) => return Err(unclear()),
            true => parts,
            false => vec![text],
        }
    };
    if items.len() > MAX_YEARS {
        return Err(format!("{field}: there are {} numbers. At most {MAX_YEARS} years are possible.", items.len()));
    }
    let clean = |s: &str| s.trim().trim_end_matches(',').trim_end().to_string();
    let items: Vec<String> = items.into_iter().map(clean).collect();
    if items.len() > 1 {
        for (i, item) in items.iter().enumerate() {
            if item.is_empty() {
                return Err(format!("{field}: number {} is empty. Write 0 for a year without units.", i + 1));
            }
            // 1500,5 between other commas: a missing space or a decimal comma
            if item.split_once(',').is_some_and(|(_, d)| digits_only(d) && d.len() < 3) {
                return Err(format!("{field}: \"{}\" could be one number or two. Put a semicolon between the years, and write decimals with a point.", shorten(item)));
            }
        }
    }
    Ok(items)
}

/// A number below 1000 with an optional unit after it: in steps of 0.0001, and the unit in
/// lower case.
fn small(field: &str, text: &str, example: &str, notes: &mut Vec<String>) -> Result<(i128, String), String> {
    let shown = shorten(text);
    let invalid = || format!("{field}: \"{shown}\" could not be read. Enter {example}.");
    let end = text.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(text.len());
    let (number, unit) = text.split_at(end);
    if text.starts_with(is_minus) {
        return Err(format!("{field}: {shown} is negative. Enter {example}."));
    }
    let point = number.replacen(',', ".", 1);
    let (whole, fraction) = point.split_once('.').unwrap_or((&point, ""));
    if !(digits_only(whole) || whole.is_empty() && digits_only(fraction)) || !fraction.is_empty() && !digits_only(fraction) {
        return Err(invalid());
    }
    if number.contains(',') {
        notes.push(format!("{field}: {number} was read as {point}, with a decimal comma."));
    }
    let digits = Digits { whole: whole.to_string(), fraction: fraction.to_string() };
    let (value, rounded) = digits.scaled(field, UNIT_DECIMALS, 0)?;
    if rounded {
        notes.push(format!("{field}: {number} was rounded to {}.", units_text(value)));
    }
    Ok((value, unit.trim().to_lowercase()))
}

/// The useful life in ticks. None if the field is empty.
pub fn life(text: &str, notes: &mut Vec<String>) -> Result<Option<i128>, String> {
    let field = "useful_life";
    let text = trimmed(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let (value, unit) = small(field, text, "the number of years, such as 10 or 7.5, or months with the word, such as 60 months", notes)?;
    let shown = shorten(text);
    let ticks = match unit.trim_start_matches('-') {
        "" | "y" | "yr" | "yrs" | "year" | "years" => value * (YEAR / UNIT),
        "mo" | "mos" | "month" | "months" => {
            notes.push(format!("{field}: {shown} was read as {} years.", units_text((value + 6) / 12)));
            value
        }
        "m" => return Err(format!("{field}: \"{shown}\" is not clear. Write 60 months, or the number of years.")),
        _ => return Err(format!("{field}: \"{shown}\" could not be read. Enter the number of years, such as 10 or 7.5, or write 60 months.")),
    };
    if ticks == 0 {
        return Err(format!("{field}: it must be above 0. Enter the number of years, such as 10."));
    }
    if ticks > MAX_YEARS as i128 * YEAR {
        let hint = if unit.is_empty() && (1900 * UNIT..=2200 * UNIT).contains(&value) {
            "This looks like a calendar year. Enter how many years the asset is used, such as 10."
        } else if unit.is_empty() {
            "If these are months, write the word too, such as 120 months."
        } else {
            "Enter a shorter life."
        };
        return Err(format!("{field}: {shown} is above the limit of {MAX_YEARS} years. {hint}"));
    }
    if unit.is_empty() && value >= 36 * UNIT && value % (12 * UNIT) == 0 {
        notes.push(format!("{field}: {shown} was read as years. If these are months, write {shown} months."));
    }
    Ok(Some(ticks))
}

pub const MAX_FACTOR: i128 = 10;

/// The declining-balance factor in steps of 0.0001.
pub fn factor(text: &str, notes: &mut Vec<String>) -> Result<i128, String> {
    let field = "factor";
    let text = trimmed(field, text)?;
    if text.is_empty() {
        return Ok(2 * UNIT);
    }
    let (value, unit) = small(field, text, "2 for double-declining balance or 1.5 for 150%", notes)?;
    let shown = shorten(text);
    let value = match unit.as_str() {
        "" | "x" | "×" => value,
        "%" | "percent" if value < 100 * UNIT => {
            return Err(format!("{field}: \"{shown}\" looks like a yearly rate. The factor is that rate times the useful life: for 20% a year over 10 years enter 2."));
        }
        "%" | "percent" => value / 100,
        _ => return Err(format!("{field}: \"{shown}\" could not be read. Enter 2 for double-declining balance or 1.5 for 150%.")),
    };
    if value == 0 {
        return Err(format!("{field}: it must be above 0. Enter 2 for double-declining balance or 1.5 for 150%."));
    }
    if value > MAX_FACTOR * UNIT {
        return Err(format!("{field}: {shown} is above the limit of {MAX_FACTOR}. Enter 2 for double-declining balance (200%), or 1.5 or 150% for 150%."));
    }
    Ok(value)
}

/// 1 to 12. None if the field is empty.
pub fn months(text: &str, notes: &mut Vec<String>) -> Result<Option<i128>, String> {
    let field = "first_year_months";
    let text = trimmed(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let example = "the number of months the asset is in use in the first year, from 1 to 12. For an asset in use from 1 July in a calendar year that is 6";
    let (value, unit) = small(field, text, example, notes)?;
    if !matches!(unit.as_str(), "" | "mo" | "mos" | "month" | "months") || value % UNIT != 0 || !(1..=12).contains(&(value / UNIT)) {
        return Err(format!("{field}: \"{}\" is not a whole number from 1 to 12. Enter {example}.", shorten(text)));
    }
    Ok(Some(value / UNIT))
}

/// 3, 5, 7, 10, 15 or 20.
pub fn recovery(text: &str) -> Result<i128, String> {
    let field = "recovery_period";
    let help = "Enter 3, 5, 7, 10, 15 or 20 years. For example, cars, trucks and computers are 5-year property, and office furniture is 7-year property";
    let text = trimmed(field, text)?;
    if text.is_empty() {
        return Err(format!("{field}: the macrs method needs it. {help}."));
    }
    let low = text.to_lowercase();
    let end = low.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(low.len());
    let (number, unit) = low.split_at(end);
    let unit = unit.trim_start_matches(['-', ' ']);
    let unit = unit.strip_suffix("property").unwrap_or(unit).trim_end();
    let whole = number.strip_suffix(".0").unwrap_or(number);
    match whole.parse::<i128>() {
        Ok(n) if [3, 5, 7, 10, 15, 20].contains(&n) && matches!(unit, "" | "y" | "yr" | "yrs" | "year" | "years") => Ok(n),
        _ if matches!(whole, "27.5" | "39") => Err(format!("{field}: {whole} years is for buildings, which use the mid-month convention. This tool does not have it. It has 3, 5, 7, 10, 15 and 20 years.")),
        _ => Err(format!("{field}: \"{}\" is not possible. {help}.", shorten(text))),
    }
}

pub fn start_year(text: &str) -> Result<Option<i32>, String> {
    let field = "start_year";
    let text = trimmed(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    match text.strip_suffix(".0").unwrap_or(text).parse::<i32>() {
        Ok(y) if digits_only(text.strip_suffix(".0").unwrap_or(text)) && (1900..=2200).contains(&y) => Ok(Some(y)),
        _ => Err(format!("{field}: \"{}\" is not a year from 1900 to 2200. Enter four digits, such as 2026. For a start during the year set first_year_months.", shorten(text))),
    }
}

fn with_commas(digits: &str) -> String {
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Cents as 1,234.50. Never negative.
pub fn money_text(cents: i128) -> String {
    format!("{}.{:02}", with_commas(&(cents / 100).to_string()), cents % 100)
}

/// Steps of 0.0001, without zeros at the end.
pub fn units_text(v: i128) -> String {
    let whole = with_commas(&(v / UNIT).to_string());
    let fraction = format!("{:04}", v % UNIT);
    match fraction.trim_end_matches('0') {
        "" => whole,
        f => format!("{whole}.{f}"),
    }
}
