//! Reads the price of one board foot.
use gizza_ai_number_text::{fixed, group, plain, read, shorten};

const FORMS: &str = "Write the price of one board foot, for example 4.50, $4.50 or 4.50 EUR.";
const MAX_PRICE: f64 = 10_000.0;

#[derive(Clone, Debug)]
pub struct Price {
    pub value: f64,
    /// "$" in front or " EUR" behind.
    prefix: &'static str,
    suffix: &'static str,
}

impl Price {
    fn with(&self, number: &str) -> String {
        format!("{}{}{}", self.prefix, group(number), self.suffix)
    }

    /// The result of a multiplication, in whole cents.
    pub fn money(&self, value: f64) -> String {
        self.with(&cents(value))
    }

    /// The price itself keeps its digits: $0.855
    pub fn shown(&self) -> String {
        let all = plain(self.value, 12);
        let two = fixed(self.value, 2);
        self.with(if all.len() > two.len() { &all } else { &two })
    }
}

/// Without the noise of the calculation, so that 1.005 is 1.01.
pub fn cents(value: f64) -> String {
    fixed(plain(value, 12).parse().unwrap_or(value), 2)
}

const SYMBOLS: [&str; 4] = ["$", "€", "£", "¥"];
const CODES: [(&str, &str); 7] = [("usd", " USD"), ("cad", " CAD"), ("aud", " AUD"), ("nzd", " NZD"), ("eur", " EUR"), ("gbp", " GBP"), ("us$", " USD")];
const PER: [&str; 12] = ["/ board foot", "/board foot", "per board foot", "a board foot", "per bd. ft", "per bd ft", "/ bd ft", "/bd ft", "per bf", "/ bf", "/bf", "per board ft"];

pub fn read_price(text: &str, notes: &mut Vec<String>) -> Result<Option<Price>, String> {
    let original = text.trim();
    if original.is_empty() {
        return Ok(None);
    }
    if original.chars().count() > 100 {
        return Err(format!("price: the text is longer than 100 characters. {FORMS}"));
    }
    let shown = shorten(original, 40);
    let s = crate::read::unwrap(original, &["price", "price per board foot"]);
    let (s, about) = crate::read::about(s);
    let wrong = || format!("price: \"{shown}\" could not be read as one price per board foot. {FORMS}");
    let lower = s.to_lowercase();
    if ["mbf", "thousand", "1000", "1,000"].iter().any(|w| lower.contains('/') && lower.ends_with(w) || lower.ends_with(&format!("per {w}"))) {
        return Err(format!("price: \"{shown}\" is a price for 1000 board feet. Divide it by 1000 and enter that: $850 per MBF is 0.85."));
    }
    if ["¢", "cent", "cents"].iter().any(|w| lower.ends_with(w)) {
        return Err(format!("price: \"{shown}\" is in cents. Write 85 cents as 0.85."));
    }
    let mut body = lower.as_str();
    for per in PER {
        if let Some(rest) = body.strip_suffix(per) {
            body = rest.trim_end();
            break;
        }
    }
    let (mut prefix, mut suffix) = ("", "");
    for symbol in SYMBOLS {
        if let Some(rest) = body.strip_prefix(symbol).or_else(|| body.strip_suffix(symbol)) {
            body = rest.trim();
            prefix = symbol;
            break;
        }
    }
    for (code, label) in CODES {
        if let Some(rest) = body.strip_prefix(code).or_else(|| body.strip_suffix(code)) {
            body = rest.trim();
            suffix = label;
            break;
        }
    }
    if body.starts_with(['-', '\u{2212}', '\u{2013}']) {
        return Err(format!("price: \"{shown}\" is below zero. {FORMS}"));
    }
    if body.is_empty() || !body.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') {
        return Err(wrong());
    }
    if body.split_once(',').is_some_and(|(_, d)| d.len() > 2) {
        return Err(format!("price: in \"{shown}\" the comma can be a decimal mark or separate thousands. Write the price without separators and with a decimal point, such as 1.5 or 1500."));
    }
    let n = read(body).map_err(|_| wrong())?;
    let value = n.to_f64().map_err(|_| wrong())?;
    if !(0.01..=MAX_PRICE).contains(&value) {
        return Err(format!("price: \"{shown}\" is outside the limits, 0.01 to 10,000 for one board foot. {FORMS}"));
    }
    if n.alternative.as_ref().and_then(|a| a.parse::<f64>().ok()).is_some_and(|a| a <= MAX_PRICE) {
        notes.extend(n.note);
    }
    if about {
        notes.push("\"about\" was left out of the price: the cost is for exactly the price shown.".into());
    }
    Ok(Some(Price { value, prefix, suffix }))
}
