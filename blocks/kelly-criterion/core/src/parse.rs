//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way and the result says how.

/// Per field.
pub const MAX_CHARS: usize = 100;
/// Decimal odds, with the stake. Every other notation is limited to the same odds.
pub const MIN_DECIMAL_ODDS: f64 = 1.0001;
pub const MAX_DECIMAL_ODDS: f64 = 1e6;
pub const MIN_MOVE_PERCENT: f64 = 0.01;
pub const MAX_GAIN_PERCENT: f64 = 1e6;
pub const MIN_KELLY_FRACTION: f64 = 0.001;
/// Apart from 0. Closer to 0 or 1 the figures would only be rounding noise.
pub const MIN_PROBABILITY: f64 = 1e-6;
pub const MAX_PROBABILITY: f64 = 1.0 - 1e-6;
pub const MIN_BANKROLL: f64 = 0.0001;
/// The bankroll must be below this.
pub const MAX_BANKROLL: f64 = 1e12;

const SYMBOLS: [&str; 23] = [
    "US$", "NZ$", "HK$", "A$", "C$", "R$", "S$", "$", "€", "£", "¥", "₹", "₩", "₺", "₽", "₴", "₪", "₱", "฿", "₦", "₿", "zł", "kr",
];
const LOWERCASE_CODES: [&str; 8] = ["usd", "eur", "gbp", "aud", "cad", "inr", "btc", "usdt"];

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// Trimmed, with an ordinary minus.
fn cleaned(field: &str, text: &str) -> Result<String, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible."));
    }
    Ok(text.trim().chars().map(|c| if matches!(c, '\u{2212}' | '\u{2013}' | '\u{2014}') { '-' } else { c }).collect())
}

#[derive(Clone, Copy, PartialEq)]
enum Three {
    /// Odds and percentages: 1.909 is usual, 1,909 is unclear.
    Decimals,
    /// Money: 1,500 is usual, 1.500 is unclear.
    Thousands,
}

/// An unsigned number with a decimal point or comma. The error completes `"text" ...`.
fn number(text: &str, three: Three) -> Result<f64, String> {
    let unreadable = || Err("could not be read as one number".to_string());
    if !text.bytes().any(|b| b.is_ascii_digit()) || !text.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b',')) {
        return unreadable();
    }
    let commas = text.matches(',').count();
    let points = text.matches('.').count();
    let last = text.rfind([',', '.']);
    // The byte at `last` is an ASCII separator, so these are char boundaries.
    let (whole, fraction, sign) = match last {
        None => (text, "", ' '),
        Some(i) => (&text[..i], &text[i + 1..], if text.as_bytes()[i] == b',' { ',' } else { '.' }),
    };
    let grouped = |s: &str, sep: char| {
        let mut parts = s.split(sep);
        parts.next().is_some_and(|p| (1..=3).contains(&p.len()) && !p.starts_with('0')) && parts.all(|p| p.len() == 3)
    };
    let digits = |s: &str| s.replace([',', '.'], "");
    let plain = match (commas, points) {
        (0, 0) => text.to_string(),
        (1, 0) | (0, 1) => {
            if fraction.len() == 3 && grouped(text, sign) {
                let (thousands, decimals) = (digits(text), format!("{whole}.{fraction}"));
                match (sign, three) {
                    ('.', Three::Decimals) => decimals,
                    (',', Three::Thousands) => thousands,
                    (_, Three::Decimals) => return Err(format!("could be {thousands} or {decimals}. Write it without a comma")),
                    (_, Three::Thousands) => return Err(format!("could be {thousands} or {decimals}. Write {thousands} for the first, or {decimals}0 for the second")),
                }
            } else if sign == ',' && fraction.len() > 3 && matches!(three, Three::Thousands) {
                // 1,5000 is more likely a typing error than 1.5.
                return Err("has a comma in an unusual place. Write it without thousands separators".into());
            } else {
                format!("{whole}.{fraction}")
            }
        }
        (_, 0) | (0, _) if grouped(text, sign) => digits(text),
        // Both signs: the last one is for the decimals.
        (1, _) | (_, 1) if commas > 0 && points > 0 && grouped(whole, if sign == ',' { '.' } else { ',' }) => format!("{}.{fraction}", digits(whole)),
        _ => return Err("has separators in unusual places. Write it without thousands separators".into()),
    };
    // Rust reads "5." and ".5", but not ".".
    plain.parse().or_else(|_| unreadable())
}

fn ratio(a: &str, b: &str) -> Result<f64, String> {
    let (a, b) = (number(a.trim(), Three::Decimals)?, number(b.trim(), Three::Decimals)?);
    if b == 0.0 { Err("divides by 0".into()) } else { Ok(a / b) }
}

fn is_range(text: &str) -> bool {
    text.char_indices().any(|(i, c)| c == '-' && i > 0)
}

fn strip_percent(text: &str) -> Option<&str> {
    ["%", "percent", "pct"].iter().find_map(|s| text.strip_suffix(s)).map(str::trim_end)
}

/// A probability from 0 to 1.
pub fn probability(text: &str) -> Result<(f64, String), String> {
    let field = "win_probability";
    let text = cleaned(field, text)?.to_lowercase();
    if text.is_empty() {
        return Err("win_probability is missing. Enter your own estimate of the chance of winning, such as 55%.".into());
    }
    let shown = shorten(&text);
    if text.starts_with('-') {
        return Err(format!("{field} is negative ({shown}). Enter a chance from 0% to 99.9999%, such as 55%."));
    }
    let fail = |reason: String| format!("{field}: \"{shown}\" {reason}. Enter one chance, such as 55% or 0.55.");
    if is_range(&text) {
        return Err(fail("is a range or a calculation".into()));
    }
    let p = if let Some(n) = strip_percent(&text) {
        number(n, Three::Decimals).map_err(fail)? / 100.0
    } else if let Some((a, b)) = text.split_once('/') {
        let p = ratio(a, b).map_err(fail)?;
        if p > 1.0 {
            return Err(fail("is more than 1, so it looks like odds. This field is the chance of winning".into()));
        }
        p
    } else {
        let v = number(&text, Three::Decimals).map_err(fail)?;
        if v == 1.0 {
            return Err(format!("{field}: \"{shown}\" could be 1% or 100%. Write 1% for the first. At 100% there is no risk, and the Kelly criterion does not apply."));
        }
        if v < 1.0 { v } else { v / 100.0 }
    };
    if p >= 1.0 {
        return Err(format!("{field}: \"{shown}\" is not below 100%. Kelly needs some chance of losing; enter an honest estimate, such as 55%."));
    }
    // The tolerance is for the limits themselves.
    if p != 0.0 && !(MIN_PROBABILITY - 1e-15..=MAX_PROBABILITY + 1e-15).contains(&p) {
        return Err(format!("{field}: \"{shown}\" is too close to 0% or 100%. It must be 0%, or from 0.0001% to 99.9999%."));
    }
    Ok((p, shown))
}

/// What a stake of 1 gains or loses, and how the text was read.
pub struct Payoff {
    pub gain: f64,
    /// 1 for a bet.
    pub loss: f64,
    /// Written as the gain and loss of a trade.
    pub is_trade: bool,
    /// Bare decimal odds, such as "2": also a common way to write 2 to 1.
    pub guessed: Option<String>,
    /// Written as a ratio without "to 1", as traders do.
    pub bare_ratio: bool,
}

pub fn odds(text: &str, format: &str) -> Result<Payoff, String> {
    let field = "odds";
    let format = cleaned("odds_format", format)?.to_ascii_lowercase();
    if !matches!(format.as_str(), "" | "auto" | "decimal" | "american" | "fractional" | "price" | "gain_loss") {
        return Err(format!("odds_format: \"{}\" is not possible. Use one of: auto, decimal, american, fractional, price, gain_loss.", shorten(&format)));
    }
    let auto = matches!(format.as_str(), "" | "auto");
    let text = cleaned(field, text)?.to_lowercase();
    if text.is_empty() {
        return Err("odds is missing. Enter the odds, such as 2.10, +110 or 11/10; or for a trade its gain and loss, such as 20%/10%.".into());
    }
    let shown = shorten(&text);
    if format == "gain_loss" {
        return trade(&text, &shown, true);
    }
    if text.contains('/') && text.contains('%') {
        if !auto {
            return Err(format!("{field}: \"{shown}\" looks like the gain and loss of a trade. Set odds_format to gain_loss for that, or to auto."));
        }
        return trade(&text, &shown, false);
    }
    let fail = |reason: String| format!("{field}: \"{shown}\" {reason}. Enter odds such as 2.10, +110, -110, 11/10 or 40%, or the gain and loss of a trade such as 20%/10%.");
    let wrong = |kind: &str, example: &str| format!("{field}: \"{shown}\" is not written as {kind}, such as {example}. Correct it, or set odds_format to auto.");
    let mut guessed = None;
    let mut bare_ratio = false;

    let is_even = matches!(text.as_str(), "evens" | "even" | "evs" | "even money");
    let is_price = strip_percent(&text).is_some() || text.starts_with('$') || text.ends_with(['¢', 'c']) || text.ends_with("cents");
    let pair = text.split_once('/').or_else(|| text.split_once(" to "));
    let is_signed = text.starts_with(['+', '-']);

    if text.contains(':') {
        return Err(format!("{field}: \"{shown}\" can be read in both directions (odds of 1:3, or a risk of 1 to win 3). Write what you win first, then what you risk: 3/1 wins 3 for every 1 risked."));
    }
    if is_range(&text) {
        return Err(fail("could be fractional odds or a range. Write fractional odds with a slash, such as 6/4".into()));
    }
    let net = if is_even {
        1.0
    } else if format == "price" || auto && is_price {
        price(&text).map_err(|r| format!("{field}: \"{shown}\" {r}. Enter the price of a contract that pays 1, such as 0.40, 40¢ or 40%."))?
    } else if format == "american" || auto && is_signed {
        if pair.is_some() || is_price {
            return Err(wrong("American odds", "+150 or -110"));
        }
        let size = number(text.trim_start_matches(['+', '-']).trim_start(), Three::Thousands).map_err(fail)?;
        if size < 100.0 {
            return Err(format!("{field}: \"{shown}\" is not possible as American odds, which are +100 or higher, or -100 or lower. A point spread is not odds; for 1.5 to 1, write 1.5/1."));
        }
        if text.starts_with('-') { 100.0 / size } else { size / 100.0 }
    } else if format == "fractional" || auto && pair.is_some() {
        if is_signed || is_price {
            return Err(wrong("fractional odds", "3/2 or 1.5"));
        }
        match pair {
            Some((a, b)) => ratio(a, b).map_err(fail)?,
            None => {
                bare_ratio = true;
                number(&text, Three::Decimals).map_err(fail)?
            }
        }
    } else {
        if pair.is_some() || is_signed || is_price {
            return Err(wrong("decimal odds", "2.10"));
        }
        let v = number(&text, Three::Decimals).map_err(fail)?;
        if auto && v >= 100.0 {
            return Err(format!("{field}: \"{shown}\" could be American or decimal odds. Write +{text} or -{text} for American odds, or set odds_format to decimal."));
        }
        if v <= 1.0 {
            return Err(format!("{field}: \"{shown}\" is not possible as decimal odds, which include the stake and are above 1. {}", if v == 1.0 {
                "For even money (1 to 1), write 2.00 or 1/1.".to_string()
            } else {
                format!("If it is the price of a contract, set odds_format to price. If you win {text} for every 1 risked, write {text}/1.")
            }));
        }
        if auto {
            guessed = Some(text.clone());
        }
        v - 1.0
    };
    // The tolerance is for the limits themselves, such as 1.0001 - 1.
    if !(MIN_DECIMAL_ODDS - 1.0 - 1e-12..=MAX_DECIMAL_ODDS - 1.0 + 1e-6).contains(&net) {
        return Err(format!("{field}: \"{shown}\" is out of range. The odds must be from 1.0001 to 1,000,000 as decimal odds."));
    }
    Ok(Payoff { gain: net, loss: 1.0, is_trade: false, guessed, bare_ratio })
}

/// Net odds of a contract that costs this and pays 1.
fn price(text: &str) -> Result<f64, String> {
    let cents = text.strip_suffix("cents").or_else(|| text.strip_suffix(['¢', 'c']));
    let v = if let Some(n) = strip_percent(text).or(cents) {
        number(n.trim_end(), Three::Decimals)? / 100.0
    } else if let Some(n) = text.strip_prefix('$') {
        number(n.trim_start(), Three::Decimals)?
    } else {
        let v = number(text, Three::Decimals)?;
        if v == 1.0 {
            return Err("could be 1 cent or the full payout. Write 1¢ for the first".into());
        }
        if v < 1.0 { v } else { v / 100.0 }
    };
    if v <= 0.0 || v >= 1.0 {
        return Err("is not between 0 and the payout of 1 (100¢, 100%)".into());
    }
    Ok((1.0 - v) / v)
}

/// "20%/10%": the position gains 20% if it wins and loses 10% if not. Without percent signs
/// only if `chosen`, because 20/10 is also 2 to 1.
fn trade(text: &str, shown: &str, chosen: bool) -> Result<Payoff, String> {
    let fail = |reason: String| format!("odds: \"{shown}\" {reason}. Enter the gain, a slash and the loss of the position, such as 20%/10%.");
    let Some((gain, loss)) = text.split_once('/') else {
        return Err(fail("has no gain and loss".into()));
    };
    if gain.trim_start().starts_with('-') || loss.trim_start().starts_with('+') {
        return Err(fail("has the wrong order or sign: the gain comes first".into()));
    }
    let side = |part: &str, name: &str, sign: char, max: f64| {
        let part = part.trim();
        let part = part.strip_prefix(sign).map_or(part, str::trim_start);
        if is_range(part) {
            return Err(fail(format!("has a {name} that is a range or a calculation")));
        }
        let percent = match strip_percent(part) {
            Some(n) => number(n, Three::Decimals).map_err(fail)?,
            None if !chosen => return Err(fail("has a percent sign on one side only".into())),
            None => {
                let v = number(part, Three::Decimals).map_err(fail)?;
                if v > 0.0 && v < 1.0 {
                    let hundred = (v * 1e14).round() / 1e12;
                    return Err(format!("odds: the {name} \"{part}\" could be {hundred}% or {v}%. Write it with a percent sign."));
                }
                v
            }
        };
        if !(MIN_MOVE_PERCENT..=max).contains(&percent) {
            let max = if max == 100.0 { "100% (all of it)" } else { "1,000,000%" };
            return Err(fail(format!("has a {name} out of range. It must be from {MIN_MOVE_PERCENT}% to {max}")));
        }
        Ok(percent / 100.0)
    };
    let (gain, loss) = (side(gain, "gain", '+', MAX_GAIN_PERCENT)?, side(loss, "loss", '-', 100.0)?);
    Ok(Payoff { gain, loss, is_trade: true, guessed: None, bare_ratio: false })
}

/// The part of full Kelly to use, above 0 and at most 1.
pub fn kelly_fraction(text: &str) -> Result<f64, String> {
    let field = "kelly_fraction";
    let text = cleaned(field, text)?.to_lowercase();
    let shown = shorten(&text);
    let short = text.strip_suffix("kelly").map_or(text.as_str(), |t| t.trim_end_matches([' ', '-']));
    let fail = |reason: String| format!("{field}: \"{shown}\" {reason}. Enter a part of full Kelly, such as 1/2, 0.25 or 25%.");
    let v = match short {
        "" | "full" => 1.0,
        "half" | "½" => 0.5,
        "third" | "⅓" => 1.0 / 3.0,
        "quarter" | "¼" => 0.25,
        _ if is_range(short) => return Err(fail("is a range or a calculation".into())),
        _ => {
            if let Some(n) = strip_percent(short) {
                number(n, Three::Decimals).map_err(fail)? / 100.0
            } else if let Some((a, b)) = short.split_once('/') {
                ratio(a, b).map_err(fail)?
            } else {
                let v = number(short, Three::Decimals).map_err(fail)?;
                if v > 1.0 && v <= 100.0 {
                    return Err(format!("{field}: \"{shown}\" could be {v}% or {v} times full Kelly. Write {v}% for the first. More than full Kelly is not possible here, because it has more risk and less growth."));
                }
                v
            }
        }
    };
    if v > 1.0 {
        return Err(fail("is more than full Kelly, which has more risk and less growth".into()));
    }
    if v < MIN_KELLY_FRACTION {
        return Err(fail("is too small. It must be at least 0.001 (0.1%)".into()));
    }
    Ok(v)
}

/// The amount, its currency as written, and whether that stands in front.
#[derive(Clone, Debug, PartialEq)]
pub struct Bankroll {
    pub amount: f64,
    pub unit: Option<String>,
    pub before: bool,
}

fn currency(unit: &str) -> bool {
    SYMBOLS.contains(&unit)
        || unit == "units"
        || LOWERCASE_CODES.contains(&unit)
        || (3..=5).contains(&unit.len()) && unit.bytes().all(|b| b.is_ascii_uppercase())
}

pub fn bankroll(text: &str, notes: &mut Vec<String>) -> Result<Option<Bankroll>, String> {
    let field = "bankroll";
    let text = cleaned(field, text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(&text);
    let fail = |reason: String| format!("{field}: \"{shown}\" {reason}. Enter one amount, such as 1000 or $1,000.");
    let is_part = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',');
    if text.contains('-') {
        return Err(fail(if text.starts_with('-') { "is negative".into() } else { "is a range or a calculation".to_string() }));
    }
    let Some(start) = text.find(is_part) else {
        return Err(fail("is not an amount".into()));
    };
    let (before, rest) = text.split_at(start);
    let (digits, after) = rest.split_at(rest.find(|c| !is_part(c)).unwrap_or(rest.len()));
    let (before, mut after) = (before.trim(), after.trim());
    if after.contains(|c: char| c.is_ascii_digit()) {
        return Err(fail("could be one number or several. Write it without spaces or signs between the digits".into()));
    }
    if after.starts_with('%') {
        return Err(fail("is a percentage. The bankroll is all the money you have set aside".into()));
    }
    let mut factor = 1.0;
    // kr is a currency.
    if let Some(r) = after.strip_prefix(['k', 'K']).filter(|_| !currency(after)) {
        (factor, after) = (1000.0, r.trim_start());
    }
    let unit = match (before, after) {
        ("", "") => None,
        (u, "") | ("", u) if currency(u) => Some(if LOWERCASE_CODES.contains(&u) { u.to_uppercase() } else { u.to_string() }),
        ("", "m" | "M" | "bn" | "mn") => return Err(fail("has a unit that is easy to misread. Write the amount in full".into())),
        _ => return Err(fail("has a sign or word this field does not know. A currency sign, a code in capitals such as EUR, or k for thousands is possible".into())),
    };
    let amount = number(digits, Three::Thousands).map_err(fail)? * factor;
    if amount <= 0.0 {
        return Err(fail("is 0. There is nothing to bet or invest".into()));
    }
    if amount < MIN_BANKROLL {
        return Err(fail("is too small. It must be at least 0.0001".into()));
    }
    if amount >= MAX_BANKROLL {
        return Err(fail("is too large. It must be below 10^12 (a trillion)".into()));
    }
    let is_dollar = matches!(unit.as_deref(), Some("$" | "US$" | "USD" | "£" | "GBP"));
    if !is_dollar && digits.matches(',').count() == 1 && !digits.contains('.') && digits.rsplit(',').next().is_some_and(|d| d.len() == 3) && !digits.starts_with('0') {
        notes.push(format!("{field}: {digits} was read as {}, with a thousands comma.", digits.replace(',', "")));
    }
    Ok(Some(Bankroll { amount, before: !before.is_empty(), unit }))
}
