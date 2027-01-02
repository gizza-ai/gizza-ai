//! Reads the fields as people write them. Text with two plausible meanings is an error, or
//! is read the usual way with a note.
use crate::show::{many, plain};
use gizza_ai_number_text::{read, shorten, Number};

pub const MAX_CHARS: usize = 100;
pub const MAX_AMOUNT: f64 = 1e12;
pub const MAX_PERIODS: f64 = 100_000.0;
pub const MAX_RATE: f64 = 10_000.0;
/// A bare N up to this could be a number of years.
const LIKE_YEARS: f64 = 50.0;

const WORDS: [(&str, &str); 24] = [
    ("$", "$"), ("us$", "USD"), ("usd", "USD"), ("dollar", "$"), ("dollars", "$"), ("€", "EUR"), ("eur", "EUR"), ("euro", "EUR"),
    ("euros", "EUR"), ("£", "GBP"), ("gbp", "GBP"), ("pounds", "GBP"), ("¥", "JPY"), ("jpy", "JPY"), ("yen", "JPY"), ("₹", "INR"),
    ("inr", "INR"), ("rs", "INR"), ("rs.", "INR"), ("chf", "CHF"), ("cad", "CAD"), ("aud", "AUD"), ("nzd", "NZD"), ("sgd", "SGD"),
];

fn currency(word: &str) -> Option<&'static str> {
    WORDS.iter().find(|(w, _)| *w == word).map(|(_, code)| *code)
}

/// "$" can be any of the dollars.
pub fn same_currency(a: &str, b: &str) -> bool {
    let dollar = |c: &str| matches!(c, "$" | "USD" | "CAD" | "AUD" | "NZD" | "SGD");
    a == b || (a == "$" || b == "$") && dollar(a) && dollar(b)
}

fn is_minus(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2013}' | '\u{2014}' | '\u{2010}' | '\u{2011}' | '\u{fe63}' | '\u{ff0d}')
}

/// Trims, also direction marks and a byte order mark. Empty text stays empty.
pub fn tidy<'a>(name: &str, text: &'a str) -> Result<&'a str, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name}: this is longer than {MAX_CHARS} characters. Write one number."));
    }
    Ok(text.trim_matches(|c: char| c.is_whitespace() || matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')))
}

/// The digits with their separators and exponent, and what comes after them.
fn split_number(text: &str) -> (&str, &str) {
    let inside = |c: char| c.is_ascii_digit() || c.is_whitespace() || matches!(c, '.' | ',' | '\'' | '\u{2019}' | '_');
    let end = text.find(|c| !inside(c)).unwrap_or(text.len());
    let (number, rest) = text.split_at(end);
    if let Some(e) = rest.strip_prefix(['e', 'E']).filter(|_| number.ends_with(|c: char| c.is_ascii_digit() || c == '.')) {
        let size = e.strip_prefix(['+', '-']).unwrap_or(e);
        let after = size.trim_start_matches(|c: char| c.is_ascii_digit());
        if after.len() < size.len() {
            let (number, rest) = text.split_at(text.len() - after.len());
            return (number, rest.trim());
        }
    }
    (number.trim(), rest.trim())
}

/// Says how the separators were read, for everything that `read` has no alternative for.
///
/// 500 600 is usually 500600, but could be two numbers. In 2000,000 and 20,0000 a comma for
/// thousands was left out or misplaced, or it is a decimal mark with too many decimals: an error.
/// 1199,10 is the usual decimal comma, with a note, because 200,00 can also be a typing error.
fn separators(name: &str, digits: &str, n: &Number, notes: &mut Vec<String>) -> Result<(), String> {
    let spaced = digits.contains(char::is_whitespace);
    if spaced {
        notes.push(format!("{name}: \"{digits}\" was read as one number, {}.", n.plain));
    }
    let mantissa = digits.split(['e', 'E']).next().unwrap_or(digits);
    let (mark, word) = match (mantissa.matches(',').count(), mantissa.matches('.').count()) {
        (1, 0) => (',', "comma"),
        (0, 1) => ('.', "point"),
        _ => return Ok(()),
    };
    let Some((whole, decimals)) = mantissa.split_once(mark).filter(|_| n.alternative.is_none()) else { return Ok(()) };
    let count = decimals.len();
    // Nobody writes 0,500 or .500 for 500.
    let below_one = if whole.is_empty() { mark == '.' } else { whole.bytes().all(|b| b == b'0') };
    let number = if n.plain.contains('.') { n.plain.trim_end_matches('0').trim_end_matches('.') } else { &n.plain };
    if mark == ',' && count >= 3 && !below_one {
        let all: String = digits.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-')).collect();
        let other = read(&all).map_err(|e| format!("{name}: {e}"))?.plain;
        return Err(format!("{name}: \"{digits}\" could mean {number} or {other}, because the comma is not where a thousands separator belongs. Write the number in full, without a comma."));
    }
    // 1234.5678 is an ordinary number; 2000.000 and 20.0000 look like thousands.
    let like_thousands = !below_one && (count == 3 || count > 3 && decimals.ends_with("00"));
    if !spaced && (mark == ',' || like_thousands) {
        let hint = if below_one { String::new() } else { format!(" If the {word} was meant for thousands, write the number in full, without separators.") };
        notes.push(format!("{name}: \"{digits}\" was read as {number}, with the {word} as the decimal mark.{hint}"));
    }
    Ok(())
}

/// How often a year: "month" is 12.
fn unit(word: &str) -> Option<f64> {
    Some(match word {
        "year" | "years" | "yr" | "yrs" | "y" | "annum" => 1.0,
        "half year" | "half-year" | "half years" | "half-years" | "semester" | "semesters" => 2.0,
        "quarter" | "quarters" | "qtr" | "qtrs" | "q" => 4.0,
        "two months" | "2 months" => 6.0,
        "month" | "months" | "mo" | "mos" | "mth" | "mths" | "m" => 12.0,
        "half month" | "half-month" => 24.0,
        "two weeks" | "2 weeks" | "fortnight" | "fortnights" => 26.0,
        "week" | "weeks" | "wk" | "wks" | "w" => 52.0,
        "day" | "days" | "d" => 365.0,
        _ => return None,
    })
}

fn adverb(word: &str) -> Option<f64> {
    Some(match word {
        "yearly" | "annually" | "annual" | "p.a." | "p.a" | "pa" => 1.0,
        "semiannually" | "semi-annually" | "semiannual" | "semi-annual" | "half-yearly" => 2.0,
        "quarterly" => 4.0,
        "monthly" | "pcm" | "p.m." | "pm" => 12.0,
        "semimonthly" | "semi-monthly" => 24.0,
        "biweekly" | "bi-weekly" | "fortnightly" => 26.0,
        "weekly" => 52.0,
        "daily" => 365.0,
        _ => return None,
    })
}

enum Per {
    /// "a month", "/month"
    Phrase(f64),
    /// "monthly"
    Adverb(f64),
    /// "per period"
    Period,
}

fn per(words: &str) -> Option<Per> {
    if let Some(n) = adverb(words) {
        return Some(Per::Adverb(n));
    }
    let word = ["/", "per ", "a ", "an ", "each ", "every ", "p/"].iter().find_map(|p| words.strip_prefix(p))?.trim();
    match word {
        "period" | "payment" => Some(Per::Period),
        w => unit(w).map(Per::Phrase),
    }
}

pub struct Amount {
    pub value: f64,
    /// Written with a plus or minus sign, or in parentheses.
    pub signed: bool,
    pub currency: Option<&'static str>,
}

/// An amount of money. `times` is the number of payments a year, for a payment only.
pub fn amount(name: &str, text: &str, times: Option<f64>, notes: &mut Vec<String>) -> Result<Amount, String> {
    let shown = shorten(text, 40);
    let invalid = |hint: &str| format!("{name}: \"{shown}\" is not an amount that can be read. Write one number, such as 1234.56 or -1234.56.{hint}");
    let (mut rest, mut negative, mut signs, mut code) = (text, false, 0, None);
    // A sign and a currency, in any order
    loop {
        rest = rest.trim_start();
        let start = rest.find(|c: char| c.is_ascii_digit() || c.is_whitespace() || is_minus(c) || matches!(c, '+' | '.' | ',' | '(')).unwrap_or(rest.len());
        if start > 0 {
            // The point of "Rs.500" is not a decimal mark.
            let end = if rest.get(..start).is_some_and(|w| w.eq_ignore_ascii_case("rs")) && rest[start..].starts_with('.') { start + 1 } else { start };
            let found = currency(&rest[..end].to_lowercase()).filter(|_| code.is_none());
            code = Some(found.ok_or_else(|| invalid(""))?);
            rest = &rest[end..];
        } else if let Some(r) = rest.strip_prefix(is_minus).or_else(|| rest.strip_prefix('+')) {
            negative = rest.starts_with(is_minus);
            signs += 1;
            if signs > 1 {
                return Err(invalid(""));
            }
            rest = r;
        } else {
            break;
        }
    }
    // (1,199.10) is how accountants write -1,199.10.
    if let Some(r) = rest.strip_prefix('(') {
        let Some(inner) = r.strip_suffix(')').filter(|_| signs == 0) else { return Err(invalid("")) };
        (rest, negative, signs) = (inner.trim(), true, 1);
        if let Some((w, r)) = rest.chars().next().and_then(|c| rest.split_at_checked(c.len_utf8())) {
            if let Some(c) = currency(w) {
                if code.is_some() {
                    return Err(invalid(""));
                }
                (code, rest) = (Some(c), r);
            }
        }
    }
    let (digits, after) = split_number(rest);
    if digits.is_empty() {
        return Err(invalid(""));
    }
    if after.starts_with(is_minus) {
        return Err(invalid(" Put a minus sign in front. A range is not possible."));
    }
    if after.starts_with('%') {
        return Err(invalid(" An amount of money cannot be a percentage."));
    }
    let end = after.find(|c: char| c.is_whitespace() || c == '/').unwrap_or(after.len());
    let (word, tail) = after.split_at(end);
    let lower = word.to_lowercase();
    let factor = match (word, lower.as_str()) {
        ("m", _) => return Err(invalid(" Is m thousand or million? Write the number in full.")),
        ("M", _) | (_, "mm" | "mn" | "mio" | "million") => 1e6,
        (_, "k" | "thousand") => 1e3,
        (_, "bn" | "billion") => 1e9,
        (_, "lakh" | "lakhs") => 1e5,
        (_, "crore" | "crores") => 1e7,
        _ => 1.0,
    };
    let mut tail = if factor > 1.0 { tail.trim().to_lowercase() } else { after.to_lowercase() };
    let end = tail.find(|c: char| c.is_whitespace() || c == '/').unwrap_or(tail.len());
    if let Some(c) = currency(&tail[..end]) {
        if code.is_some_and(|known| !same_currency(known, c)) {
            return Err(invalid(" It has two currencies."));
        }
        code = Some(c);
        tail = tail[end..].trim().to_string();
    }
    if !tail.is_empty() {
        match (per(&tail), times) {
            (Some(Per::Period), Some(_)) => {}
            (Some(Per::Phrase(n) | Per::Adverb(n)), Some(t)) if n == t => {}
            (Some(Per::Phrase(n) | Per::Adverb(n)), Some(t)) => {
                return Err(format!("{name}: \"{shown}\" is paid {n} times a year, but payments_per_year is {t}. Make them the same."));
            }
            _ => return Err(invalid(" Leave out other words.")),
        }
    }
    let n = read(digits).map_err(|e| format!("{name}: {e}"))?;
    if let Some(other) = &n.alternative {
        // 1,500 is fifteen hundred: money has no three decimals. 1.500 and 1,500k are not clear.
        if factor > 1.0 || n.plain.contains('.') {
            return Err(format!("{name}: \"{shown}\" could mean {} or {other}{}. Write it without a thousands separator.", n.plain, if factor > 1.0 { format!(" {word}") } else { String::new() }));
        }
    }
    let value = n.to_f64().map_err(|e| format!("{name}: {e}"))? * factor;
    separators(name, digits, &n, notes)?;
    if value > MAX_AMOUNT {
        return Err(format!("{name}: \"{shown}\" is above the limit of 10^12. Calculate in thousands or millions."));
    }
    Ok(Amount { value: if negative && value != 0.0 { -value } else { value }, signed: signs > 0, currency: code })
}

/// Compounding periods a year, and whether they were chosen.
#[derive(Clone, Copy)]
pub struct Compounding {
    pub times: f64,
    pub chosen: bool,
}

/// The nominal rate per year in percent.
pub fn rate(name: &str, text: &str, payments: f64, compounding: Compounding, notes: &mut Vec<String>) -> Result<f64, String> {
    let shown = shorten(text, 40);
    let invalid = |hint: &str| format!("{name}: \"{shown}\" is not a rate that can be read. Write the rate per year in percent, such as 6 or 6.25%.{hint}");
    let body = text.strip_prefix(is_minus);
    let negative = body.is_some();
    let body = body.or_else(|| text.strip_prefix('+')).unwrap_or(text).trim_start();
    if body.contains(['¼', '½', '¾', '⅛', '⅜', '⅝', '⅞']) || body.split_once('/').is_some_and(|(_, d)| d.trim_start().starts_with(|c: char| c.is_ascii_digit())) {
        return Err(invalid(" Write a fraction as a decimal: 5 5/8 is 5.625. Do not divide by 12: that is done with payments_per_year."));
    }
    let (digits, after) = split_number(body);
    if digits.is_empty() {
        return Err(invalid(""));
    }
    let lower = after.to_lowercase();
    if lower.starts_with("bp") || lower.starts_with("basis") {
        return Err(invalid(" 100 basis points are 1%."));
    }
    let words = ["%", "percent", "per cent", "pct"].iter().find_map(|p| lower.strip_prefix(p));
    let percent = words.is_some();
    let mut words = words.unwrap_or(&lower).trim().trim_start_matches(',').trim();
    // "6% a year compounded monthly"
    if let Some((before, how)) = words.split_once("compounded") {
        let Some(n) = adverb(how.trim()) else { return Err(invalid("")) };
        if n != compounding.times {
            return Err(format!("{name}: \"{shown}\" is compounded {n} times a year, but the calculation uses {}. Set compounds_per_year to {n}.", compounding.times));
        }
        words = before.trim().trim_end_matches(',');
    }
    words = words.strip_suffix("nominal").unwrap_or(words).trim();
    let n = read(digits).map_err(|e| format!("{name}: {e}"))?;
    let mut value = n.to_f64().map_err(|e| format!("{name}: {e}"))?;
    if let (false, Some(other)) = (n.plain.contains('.'), &n.alternative) {
        // 6,125 is a decimal comma: nobody has a rate of 6125%.
        value = other.parse().unwrap_or(value);
    }
    if digits.contains(',') && !digits.contains('.') {
        notes.push(format!("{name}: \"{shown}\" was read as {}%, with the comma as the decimal mark.", plain(if negative { -value } else { value })));
    }
    if value != 0.0 && !percent {
        if value < 1.0 {
            let sign = if negative { "-" } else { "" };
            return Err(format!("{name}: \"{shown}\" could mean {sign}{0}% or {sign}{1}%. Write it in percent with a % sign, such as {1}%.", plain(value), plain(value * 100.0)));
        }
        if value > 100.0 {
            return Err(format!("{name}: \"{shown}\" could be percent or basis points. Write it with a % sign, such as 6.25%."));
        }
    }
    let mut per_period = false;
    match words {
        "" | "nominal" => {}
        "apr" => notes.push(format!("{name}: the APR was read as a nominal rate, as in the US. In the EU and the UK an APR is an effective rate: then set compounds_per_year to 1.")),
        "effective" | "effective annual" | "effective a year" | "effective per year" | "ear" | "eff" | "eff." | "apy" | "aer" => {
            if compounding.times != 1.0 {
                return Err(format!("{name}: \"{shown}\" is an effective rate per year. Set compounds_per_year to 1, which calculates with it exactly."));
            }
        }
        _ => match per(words) {
            Some(Per::Phrase(1.0) | Per::Adverb(1.0)) => {}
            Some(Per::Adverb(n)) => {
                return Err(format!("{name}: \"{shown}\" could mean {0}% per year, compounded {n} times a year, or {0}% each time. For the first write {0}%. For the second write {1}%, which is {0}% × {n}, and set compounds_per_year to {n} if payments_per_year is not {n}.", plain(value), plain(value * n)));
            }
            Some(Per::Period) => per_period = true,
            Some(Per::Phrase(n)) if n == payments => per_period = true,
            Some(Per::Phrase(n)) => {
                return Err(format!("{name}: \"{shown}\" is not a rate per year, and payments_per_year is {payments}. Write {}%, the nominal rate per year, and set compounds_per_year to {n}.", plain(value * n)));
            }
            None => return Err(invalid(" Leave out other words.")),
        },
    }
    if per_period {
        if compounding.chosen && compounding.times != payments {
            return Err(format!("{name}: \"{shown}\" is a rate per payment period, so compounds_per_year has no meaning. Set it to same."));
        }
        notes.push(format!("{name}: {}% per payment period is {}% a year: × {payments}.", plain(value), plain(value * payments)));
        value *= payments;
    }
    if negative {
        value = -value;
    }
    if value > MAX_RATE || value <= -100.0 {
        return Err(format!("{name}: \"{shown}\" is outside the limits. The rate per year must be above -100% and at most 10,000%."));
    }
    Ok(value)
}

/// N, the number of payments.
pub fn periods(name: &str, text: &str, payments: f64, notes: &mut Vec<String>) -> Result<f64, String> {
    let shown = shorten(text, 40);
    let invalid = |hint: &str| format!("{name}: \"{shown}\" is not a number of periods that can be read. Write the number of payments, such as 360, or a time such as \"30 years\" or \"2 years 6 months\".{hint}");
    if text.starts_with(is_minus) {
        return Err(format!("{name}: \"{shown}\" is negative. The number of payments must be above 0."));
    }
    let (mut rest, mut total, mut last, mut bare) = (text, 0.0, None::<f64>, false);
    while !rest.is_empty() {
        let (digits, after) = split_number(rest);
        if digits.is_empty() {
            return Err(invalid(""));
        }
        let end = after.find(|c: char| c.is_ascii_digit()).unwrap_or(after.len());
        let (words, next) = after.split_at(end);
        let words = words.to_lowercase();
        let mut words = words.trim().trim_end_matches(',').trim_start_matches(is_minus).trim();
        if !next.is_empty() {
            words = words.strip_suffix("and").or_else(|| words.strip_suffix('&')).unwrap_or(words).trim();
        }
        let n = read(digits).map_err(|e| format!("{name}: {e}"))?;
        if let Some(other) = n.alternative.as_ref().filter(|_| n.plain.contains('.')) {
            return Err(format!("{name}: \"{shown}\" could mean {} or {other}. Write it without a thousands separator.", plain(n.to_f64()?)));
        }
        let value = n.to_f64().map_err(|e| format!("{name}: {e}"))?;
        separators(name, digits, &n, notes)?;
        let single = words.strip_suffix("payments").or_else(|| words.strip_suffix("installments")).or_else(|| words.strip_suffix("instalments")).or_else(|| words.strip_suffix("periods"));
        let times = match single.map(str::trim) {
            Some("") => None,
            Some(w) => Some(adverb(w).ok_or_else(|| invalid(""))?),
            None if words.is_empty() => {
                bare = true;
                None
            }
            None if matches!(words, "payment" | "period") => None,
            None => Some(unit(words).ok_or_else(|| invalid(""))?),
        };
        if last.is_some() || !next.is_empty() {
            // Only from large to small: "2 years 6 months", not "5 years 60 months".
            let t = times.ok_or_else(|| invalid(" Write it once."))?;
            if last.is_some_and(|l| t <= l || value >= t / l) {
                return Err(invalid(" Write it once: \"5 years\" or \"60 months\", not both."));
            }
            last = Some(t);
        }
        total += match times {
            None => value,
            Some(t) if t == payments => value,
            Some(t) if t <= 12.0 || (t == 52.0 && payments == 26.0) => value * payments / t,
            Some(_) => return Err(invalid(" Weeks and days only work if payments are made every week or day (payments_per_year).")),
        };
        if times.is_some_and(|t| t != payments) && next.is_empty() {
            notes.push(format!("{name}: \"{shown}\" is {}, with {} a year.", many(total, "payment"), many(payments, "payment")));
        }
        rest = next;
    }
    if total <= 0.0 {
        return Err(format!("{name}: the number of payments must be above 0."));
    }
    if total > MAX_PERIODS {
        return Err(format!("{name}: \"{shown}\" is above the limit of 100,000 payments."));
    }
    if bare && payments > 1.0 && total <= LIKE_YEARS {
        notes.push(format!("{name}: \"{shown}\" was read as {}, not years. If you mean {1}, write \"{1}\".", many(total, "payment"), many(total, "year")));
    }
    Ok(total)
}
