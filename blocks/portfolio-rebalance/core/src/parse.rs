//! Reads the pasted holdings and targets. Text with two plausible readings is an error, or is
//! read the usual way and the result says how.
use crate::number::{is_decimal_comma, is_grouped, is_number, number, shorten, show_short, Kind, Style, MAX_NUMBER, ONE};

/// Per field.
pub const MAX_CHARS: usize = 20_000;
pub const MAX_HOLDINGS: usize = 200;
pub const MAX_NAME: usize = 100;
/// How far from 100 the targets may add up, in hundredths of a point.
pub const SUM_SLACK: i128 = 25;

/// As written, as shown.
const CURRENCIES: [(&str, &str); 47] = [
    ("US$", "$"), ("CA$", "C$"), ("AU$", "A$"), ("NZ$", "NZ$"), ("HK$", "HK$"), ("A$", "A$"), ("C$", "C$"), ("R$", "R$"), ("S$", "S$"),
    ("$", "$"), ("€", "€"), ("£", "£"), ("¥", "¥"), ("₹", "₹"), ("₩", "₩"), ("₺", "₺"), ("₪", "₪"), ("฿", "฿"), ("₫", "₫"), ("zł", "PLN"), ("kr", "kr"),
    ("USD", "$"), ("EUR", "€"), ("GBP", "£"), ("JPY", "¥"), ("INR", "₹"), ("KRW", "₩"), ("TRY", "₺"), ("ILS", "₪"), ("THB", "฿"), ("VND", "₫"),
    ("CAD", "C$"), ("AUD", "A$"), ("NZD", "NZ$"), ("HKD", "HK$"), ("BRL", "R$"), ("SGD", "S$"), ("CHF", "CHF"), ("CNY", "CNY"), ("SEK", "SEK"),
    ("NOK", "NOK"), ("DKK", "DKK"), ("PLN", "PLN"), ("CZK", "CZK"), ("HUF", "HUF"), ("ZAR", "ZAR"), ("MXN", "MXN"),
];

pub struct Holding {
    pub name: String,
    pub key: String,
    /// In cents, or in whole units for a currency without them.
    pub value: i128,
    /// Shares and price per share.
    pub lot: Option<(i128, i128)>,
    /// In parts; the parts of all holdings are the whole.
    pub weight: i128,
}

pub struct Portfolio {
    pub holdings: Vec<Holding>,
    pub currency: Option<&'static str>,
    /// Decimal places of an amount: 2 or 0.
    pub places: usize,
    pub cash_flow: i128,
}

fn quote(s: &str) -> String {
    format!("\"{}\"", shorten(s))
}

fn key(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Ordinary minus signs and spaces, without invisible characters.
fn cleaned(field: &str, text: &str) -> Result<String, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{field} is too long. At most 20,000 characters are possible."));
    }
    Ok(text
        .replace("\r\n", "\n")
        .chars()
        .filter(|c| !matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}'))
        .map(|c| match c {
            '\r' => '\n',
            '\u{a0}' | '\u{202f}' | '\u{2009}' => ' ',
            '\u{2212}' | '\u{2013}' | '\u{2014}' => '-',
            c => c,
        })
        .collect())
}

fn strip_bullet(line: &str) -> &str {
    ["- ", "* ", "• "].iter().find_map(|b| line.strip_prefix(b)).unwrap_or(line).trim()
}

/// The cells of a row from a spreadsheet, a quoted CSV or a Markdown table; None for other text.
fn cells(line: &str) -> Option<Vec<String>> {
    let trimmed = |s: &str| s.trim().to_string();
    let mut list: Vec<String> = if line.contains('"') {
        let (mut out, mut cell, mut quoted) = (Vec::new(), String::new(), false);
        for c in line.chars() {
            match c {
                '"' => quoted = !quoted,
                ',' | ';' | '\t' if !quoted => out.push(trimmed(&std::mem::take(&mut cell))),
                c => cell.push(c),
            }
        }
        out.push(trimmed(&cell));
        out
    } else {
        let sep = ['\t', ';', '|'].into_iter().find(|c| line.contains(*c))?;
        line.trim_matches(if sep == '|' { '|' } else { ' ' }).split(sep).map(trimmed).collect()
    };
    if let Some(first) = list.first().cloned() {
        list.retain(|c| !c.is_empty());
        if first.is_empty() {
            list.insert(0, first);
        }
    }
    (list.len() > 1).then_some(list)
}

fn is_rule(line: &str) -> bool {
    line.contains("--") && line.chars().all(|c| matches!(c, '-' | '|' | ':' | ' ' | '=' | '+'))
}

/// A first line of column names.
fn is_header(line: &str, words: &[&str]) -> bool {
    let line = line.to_lowercase();
    !line.bytes().any(|b| b.is_ascii_digit())
        && line.split_once([',', '\t', ';', '|']).is_some_and(|(_, rest)| words.iter().any(|w| rest.contains(w)))
}

fn header_note(field: &str, line: &str) -> String {
    format!("The first line of the {field}, {}, was read as column names.", quote(line.trim()))
}

/// The currency (as shown), and the text without it.
fn currency(text: &str) -> (Option<&'static str>, &str) {
    let text = text.trim();
    for (written, shown) in CURRENCIES {
        // Codes in either case; a symbol has no case.
        let head = text.get(..written.len()).filter(|h| h.eq_ignore_ascii_case(written));
        if head.is_some() {
            return (Some(shown), text[written.len()..].trim());
        }
        let at = text.len().saturating_sub(written.len());
        if text.get(at..).is_some_and(|t| t.eq_ignore_ascii_case(written)) {
            return (Some(shown), text[..at].trim());
        }
    }
    (None, text)
}

/// "Stocks", "70,000", "60"
struct Row {
    line: usize,
    name: String,
    value: String,
    target: Option<String>,
}

const FORMAT: &str = "Write one holding per line, such as \"Stocks, 70000\" or \"VTI, 120 @ 250.50\"";

fn starts_value(s: &str) -> bool {
    let s = currency(s).1;
    s.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '('))
}

/// Commas between two digits can belong to a number.
fn free_comma(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let digit = |i: usize| b.get(i).is_some_and(u8::is_ascii_digit);
    (0..b.len()).find(|&i| b[i] == b',' && !(i > 0 && digit(i - 1) && digit(i + 1)))
}

fn strip_shares(s: &str) -> &str {
    let s = s.trim();
    ["shares", "share", "units", "unit", "shs"]
        .iter()
        .find_map(|w| {
            let at = s.len().checked_sub(w.len())?;
            s.get(at..).filter(|t| t.eq_ignore_ascii_case(w)).map(|_| s[..at].trim_end())
        })
        .unwrap_or(s)
}

/// Name and value of a line without column separators, or with commas.
fn split_line(line: &str, comma_rows: bool, notes: &mut Vec<String>) -> Result<(String, String), String> {
    let line = line.trim().trim_end_matches([',', ' ']);
    if let Some(i) = free_comma(line) {
        let (name, rest) = (line[..i].trim(), line[i + 1..].trim());
        if !rest.bytes().any(|b| b.is_ascii_digit()) {
            return Err(format!("has no amount for {}. {FORMAT}", quote(name)));
        }
        if !starts_value(rest) {
            return Err(format!("has more than one text column. Keep the name and the amount; if the name itself has a comma, put it in quotes. {FORMAT}"));
        }
        let extra = free_comma(rest).is_some()
            || rest.split('@').any(|side| {
                let n = currency(strip_shares(side)).1;
                n.contains(',') && !is_grouped(n.trim_end_matches(['k', 'K']), ',')
            });
        if extra {
            return Err(format!("has more than one number after the name. For a target write 60%; for shares and a price write 120 @ 250.50; for a decimal comma put a semicolon after the name (\"Stocks; 1500,50\"). {FORMAT}"));
        }
        return Ok((name.to_string(), rest.to_string()));
    }
    let at = line.rfind([':', '=']).filter(|&i| starts_value(&line[i + 1..]));
    if let Some(i) = at {
        return Ok((line[..i].trim().to_string(), line[i + 1..].trim().to_string()));
    }
    // Only spaces: the last number is the amount.
    let (left, price) = match line.split_once('@') {
        Some((l, p)) => (strip_shares(l), Some(p)),
        None => (line, None),
    };
    let mut start = left.len();
    let mut numbers: Vec<&str> = Vec::new();
    let mut has_currency = false;
    for word in left.split_whitespace().rev() {
        let (unit, n) = currency(word);
        let n = n.trim_end_matches(['k', 'K']);
        let signed = n.trim_start_matches(['-', '(', '+']).trim_end_matches(')');
        if is_number(signed) {
            numbers.push(signed);
        } else if unit.is_none() || !n.is_empty() {
            break;
        }
        has_currency |= unit.is_some();
        // `word` is a part of `left`.
        start = word.as_ptr() as usize - left.as_ptr() as usize;
    }
    let name = left[..start].trim();
    let tail = |v: &str| match price {
        Some(p) => format!("{v} @ {p}"),
        None => v.to_string(),
    };
    match numbers[..] {
        [] => Err(format!("has no amount. {FORMAT}")),
        [n] => {
            // "S&P 500,70000" is a name and an amount, "Stocks 70,000" is one amount.
            if let (Some((a, b)), false) = (n.split_once(','), has_currency) {
                let fix = || format!("can be read in two ways: {} with {b}, or {} with {n}. Put a space after the comma that ends the name", quote(&format!("{name} {a}")), quote(name));
                if !is_grouped(n, ',') {
                    if is_grouped(n, '.') || b.len() < 3 || name.is_empty() {
                        return Err(fix());
                    }
                    return Ok((format!("{name} {a}"), tail(b)));
                }
                if !b.starts_with("00") && !name.is_empty() {
                    if comma_rows {
                        return Err(fix());
                    }
                    notes.push(format!("{} was read as {} with {n}. If the name is {}, put a space after the comma.", quote(line), quote(name), quote(&format!("{name} {a}"))));
                }
            }
            Ok((name.to_string(), tail(left[start..].trim())))
        }
        _ => Err(format!("has more than one number. Put a comma and a space after the name (\"S&P 500, 70000\"), and write a target with a percent sign (60%). {FORMAT}")),
    }
}

/// Takes "60%" off the end of a line.
fn split_target(line: &str, comma_rows: bool, notes: &mut Vec<String>) -> Result<(String, String, Option<String>), String> {
    let Some(rest) = line.strip_suffix('%') else {
        return split_line(line, comma_rows, notes).map(|(n, v)| (n, v, None));
    };
    let rest = rest.trim_end();
    let run_start = rest.char_indices().rev().take_while(|(_, c)| c.is_ascii_digit() || matches!(c, '.' | ',')).last().map_or(rest.len(), |(i, _)| i);
    let run = &rest[run_start..];
    let mut options: Vec<(usize, usize)> = Vec::new();
    match run.rfind(',') {
        None => options.push((run_start, run_start)),
        Some(i) => {
            options.push((run_start + i, run_start + i + 1));
            if run.matches(',').count() == 1 && i > 0 && i < 3 {
                options.push((run_start, run_start));
            }
        }
    }
    let mut found = Vec::new();
    let mut error = None;
    for (end, from) in options {
        let mut own = Vec::new();
        match split_line(&rest[..end], comma_rows, &mut own) {
            Ok((n, v)) if !rest[from..].is_empty() => found.push((n, v, rest[from..].to_string(), own)),
            Ok(_) => {}
            Err(e) => error = error.or(Some(e)),
        }
    }
    if found.len() > 1 {
        return Err("can be read in two ways, because of the comma before the percent sign. Use a point for decimals, such as 12.5%".into());
    }
    match found.pop() {
        Some((n, v, t, own)) => {
            notes.extend(own);
            Ok((n, v, Some(t)))
        }
        None => Err(error.unwrap_or_else(|| format!("could not be read. {FORMAT}"))),
    }
}

fn rows(text: &str, notes: &mut Vec<String>) -> Result<Vec<Row>, String> {
    let lines: Vec<(usize, &str)> = text.lines().enumerate().map(|(i, l)| (i + 1, strip_bullet(l.trim_matches(' ')))).filter(|(_, l)| !l.trim().is_empty() && !is_rule(l)).collect();
    let comma_rows = lines.iter().any(|(_, l)| free_comma(l).is_some());
    let mut out = Vec::new();
    for (i, (line, text)) in lines.iter().enumerate() {
        if i == 0 && is_header(text, &["value", "amount", "balance", "worth", "shares", "price"]) {
            notes.push(header_note("holdings", text));
            continue;
        }
        let fail = |e: String| format!("holdings line {line}: {} {e}.", quote(text.trim()));
        let (name, value, target) = match cells(text) {
            Some(mut list) => {
                let target = if list.len() > 2 { list.last().and_then(|c| c.strip_suffix('%')).map(|t| t.trim().to_string()) } else { None };
                if target.is_some() {
                    list.pop();
                }
                match &list[..] {
                    [name, value] => (name.clone(), value.clone(), target),
                    _ => return Err(fail("has too many columns. Keep the name, the amount and, if you like, the target with a percent sign (60%); for shares and a price write 120 @ 250.50".into())),
                }
            }
            None => split_target(text.trim(), comma_rows, notes).map_err(fail)?,
        };
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        if name.is_empty() {
            return Err(fail(format!("has no name. {FORMAT}")));
        }
        if name.chars().nth(MAX_NAME).is_some() {
            return Err(fail("has a name of more than 100 characters".into()));
        }
        if out.len() == MAX_HOLDINGS + 1 {
            return Err("holdings has too many lines. At most 200 holdings are possible.".into());
        }
        out.push(Row { line: *line, name, value, target });
    }
    if out.is_empty() {
        return Err(format!("holdings is missing. {FORMAT}."));
    }
    Ok(out)
}

/// 70 000 and 70'000
fn join_groups(s: &str) -> String {
    for sep in [' ', '\'', '’'] {
        if s.contains(sep) {
            let commas = s.replace(',', "x").replace(sep, ",").replace('x', ".");
            if is_grouped(&commas, ',') {
                return s.replace(sep, "");
            }
        }
    }
    s.to_string()
}

struct Amount {
    currency: Option<&'static str>,
    digits: String,
    thousand: bool,
}

/// One unsigned amount. The error completes `"text" ...`.
fn amount(text: &str) -> Result<Amount, String> {
    let (unit, mut n) = currency(text);
    if n.ends_with('%') {
        return Err("is a percentage. An amount of money is needed here, such as 70000".into());
    }
    let thousand = n.ends_with(['k', 'K']);
    if thousand {
        n = n[..n.len() - 1].trim_end();
    } else if n.ends_with(['m', 'M', 'b', 'B']) {
        return Err("has a suffix that is not possible. Write all digits, such as 1500000, or 70k".into());
    }
    let digits = join_groups(n);
    if !is_number(&digits) {
        return Err("could not be read as an amount, such as 70000 or $70,000".into());
    }
    Ok(Amount { currency: unit, digits, thousand })
}

/// 2 decimals, or 0; `v` is stored with 10^8.
fn minor(v: i128, places: usize) -> i128 {
    crate::number::divide(v, if places == 0 { ONE } else { ONE / 100 })
}

enum Read {
    Value(Amount),
    Lot(Amount, Amount),
}

pub fn portfolio(holdings: &str, targets: &str, cash_flow: &str, notes: &mut Vec<String>) -> Result<Portfolio, String> {
    let rows = rows(&cleaned("holdings", holdings)?, notes)?;
    let mut read = Vec::new();
    for row in &rows {
        let fail = |e: String| format!("holdings line {}: the amount for {} ({}) {e}.", row.line, quote(&row.name), quote(&row.value));
        let v = row.value.trim();
        if v.starts_with(['-', '(']) || currency(v).1.starts_with(['-', '(']) {
            return Err(fail("is negative. Loans, margin debt and short positions are not supported; leave them out".into()));
        }
        read.push(match v.split_once('@') {
            None if v.contains(['x', '×', '*']) => return Err(fail("could not be read. Write shares and price with an @, such as 120 @ 250.50".into())),
            None => Read::Value(amount(v).map_err(fail)?),
            Some((shares, price)) => {
                let (shares, price) = (amount(strip_shares(shares)).map_err(fail)?, amount(price).map_err(fail)?);
                if shares.currency.is_some() {
                    return Err(fail("has a currency before the @. Write the number of shares first, then the price: 120 @ $250.50".into()));
                }
                Read::Lot(shares, price)
            }
        });
    }
    let flow = cleaned("cash_flow", cash_flow)?;
    let flow = flow.trim();
    let flow_fail = |e: String| format!("cash_flow: {} {e}.", quote(flow));
    let (negative, unsigned) = match currency(flow) {
        // $-500 and -$500
        (Some(u), n) if n.starts_with(['-', '+']) => (n.starts_with('-'), format!("{u}{}", &n[1..])),
        _ => (flow.starts_with('-'), flow.strip_prefix(['-', '+']).unwrap_or(flow).to_string()),
    };
    let flow_amount = match flow {
        "" => None,
        _ => Some(amount(&unsigned).map_err(|_| flow_fail("could not be read. Enter one amount: 5000 to add money, -2000 to withdraw it".into()))?),
    };

    let mut style = Style::default();
    let mut unit: Option<&'static str> = None;
    let amounts = read.iter().flat_map(|r| match r {
        Read::Value(a) => vec![a],
        Read::Lot(a, b) => vec![a, b],
    });
    for a in amounts.chain(&flow_amount) {
        style.learn(&a.digits);
        match (unit, a.currency) {
            (Some(x), Some(y)) if x != y => return Err(format!("holdings and cash_flow use more than one currency ({x} and {y}). Convert everything to one currency first.")),
            (None, Some(y)) => unit = Some(y),
            _ => {}
        }
    }
    let sure = matches!(unit, Some("$" | "£"));
    let mut money = |a: &Amount, kind: Kind| -> Result<i128, String> {
        let kind = if a.thousand { Kind::Thousands } else { kind };
        let v = number(&a.digits, kind, style, sure, notes)? * if a.thousand { 1000 } else { 1 };
        if v >= MAX_NUMBER { Err("is too large. Every number must be below 1,000,000,000,000".into()) } else { Ok(v) }
    };

    let mut found: Vec<(i128, Option<(i128, i128)>)> = Vec::new();
    for (row, r) in rows.iter().zip(&read) {
        let fail = |e: String| format!("holdings line {}: the amount for {} ({}) {e}.", row.line, quote(&row.name), quote(&row.value));
        found.push(match r {
            Read::Value(a) => (money(a, Kind::Money).map_err(fail)?, None),
            Read::Lot(s, p) => {
                let (s, p) = (money(s, Kind::Fine).map_err(fail)?, money(p, Kind::Fine).map_err(fail)?);
                if p == 0 {
                    return Err(fail("has a price of 0. Enter the price per share".into()));
                }
                (0, Some((s, p)))
            }
        });
    }
    let flow_value = match &flow_amount {
        None => 0,
        Some(a) => money(a, Kind::Money).map_err(flow_fail)?,
    };
    // Once is enough for a list; the money to add is another field.
    let amounts = read.iter().flat_map(|r| match r {
        Read::Value(a) => vec![a],
        Read::Lot(a, b) => vec![a, b],
    });
    for a in amounts.filter(|a| is_decimal_comma(&a.digits)).take(1).chain(flow_amount.iter().filter(|a| is_decimal_comma(&a.digits))) {
        let k = if a.thousand { "k" } else { "" };
        let note = format!("\"{}{k}\" was read as {}{k}, with a decimal comma.", a.digits, a.digits.replace(',', "."));
        if !notes.contains(&note) {
            notes.push(note);
        }
    }

    let no_cents = match unit {
        Some("¥") => Some("yen"),
        Some("₩") => Some("won"),
        Some("₫") => Some("dong"),
        _ => None,
    };
    let places = if no_cents.is_some() { 0 } else { 2 };
    // ¥ is also the sign of the yuan, which has decimals.
    let yuan = if holdings.contains('¥') || cash_flow.contains('¥') { ". For yuan write CNY instead of ¥" } else { "" };
    let mut rounded = 0;
    if let Some(name) = no_cents {
        if flow_value % ONE != 0 {
            return Err(flow_fail(format!("has decimals, but amounts in {name} have none. Round it to a whole number{yuan}")));
        }
        let parts = || found.iter().zip(&read).filter(|((v, _), _)| v % ONE != 0);
        rounded = parts().count() as i128;
        if let Some(((v, _), Read::Value(a))) = parts().next() {
            let others = if rounded > 1 { ", and others too" } else { "" };
            notes.push(format!("Amounts in {name} have no decimals, so \"{}\" was rounded to {}{others}{yuan}.", a.digits, minor(*v, 0)));
        }
    }
    if no_cents.is_none() {
        let mut parts = found.iter().zip(&read).filter_map(|((v, _), r)| match r {
            Read::Value(a) if v % (ONE / 100) != 0 => Some((*v, a)),
            _ => None,
        });
        if let Some((v, a)) = parts.next() {
            let others = if parts.next().is_some() { ", and others too" } else { "" };
            let k = if a.thousand { "k" } else { "" };
            let cents = minor(v, 2);
            notes.push(format!("Values are rounded to 2 decimals, so \"{}{k}\" was rounded to {}.{:02}{others}.", a.digits, cents / 100, cents % 100));
        }
    }
    if flow_value % (ONE / 100) != 0 {
        return Err(flow_fail("has more than 2 decimals. Round it to cents".into()));
    }

    let mut list: Vec<Holding> = Vec::new();
    let mut given: Vec<Option<String>> = Vec::new();
    let mut merged = Vec::new();
    let mut total_row: Option<(usize, i128)> = None;
    for (row, (value, lot)) in rows.iter().zip(found) {
        let key = key(&row.name);
        let worth = |lot: Option<(i128, i128)>, value: i128| match lot {
            // Both below 10^20, so the product fits.
            Some((s, p)) => {
                let cents = if places == 0 { ONE } else { ONE / 100 };
                let v = s.checked_mul(p).map(|x| crate::number::divide(x, ONE * cents));
                v.filter(|v| *v < MAX_NUMBER / cents).ok_or_else(|| format!("holdings line {}: {} is worth too much. The value must be below 1,000,000,000,000.", row.line, quote(&row.name)))
            }
            None => Ok(minor(value, places)),
        };
        if lot.is_none() && matches!(key.as_str(), "total" | "totals" | "grand total" | "portfolio total" | "total value" | "sum") {
            total_row = Some((row.line, minor(value, places)));
            continue;
        }
        if let Some(i) = list.iter().position(|h| h.key == key) {
            let h = &mut list[i];
            let twice = |e: &str| format!("holdings line {}: {} is listed twice, {e}.", row.line, quote(&row.name));
            if row.target.is_some() && given[i].is_some() {
                return Err(twice("and has two targets. Write its target once"));
            }
            h.lot = match (h.lot, lot) {
                (Some((a, p)), Some((b, q))) if p == q => Some((a + b, p)),
                (None, None) => None,
                _ => return Err(twice("with different prices. Use one price, or two different names")),
            };
            h.value = if h.lot.is_some() { worth(h.lot, 0)? } else { h.value + minor(value, places) };
            given[i] = given[i].take().or(row.target.clone());
            if !merged.contains(&h.name) {
                merged.push(h.name.clone());
            }
            continue;
        }
        list.push(Holding { name: row.name.clone(), key, value: worth(lot, value)?, lot, weight: 0 });
        given.push(row.target.clone());
    }
    let sum: i128 = list.iter().map(|h| h.value).sum();
    if let Some((line, total)) = total_row {
        if (total - sum).abs() > rounded || list.is_empty() {
            return Err(format!("holdings line {line}: this total is not the sum of the other lines. Delete the line, or correct the amounts."));
        }
        notes.push("The line with the total was left out.".into());
    }
    if !merged.is_empty() {
        merged.truncate(5);
        notes.push(format!("Lines with the same name were added up: {}.", merged.join(", ")));
    }

    if list.len() > MAX_HOLDINGS {
        return Err("holdings has too many lines. At most 200 holdings are possible.".into());
    }
    let targets = cleaned("targets", targets)?;
    let has_column = given.iter().any(Option::is_some);
    let mut wanted: Vec<Target> = Vec::new();
    if targets.trim().is_empty() {
        if !has_column {
            return Err("targets is missing. Enter the percentage you want for each holding, such as \"Stocks 60%, Bonds 40%\".".into());
        }
        for (h, t) in list.iter().zip(&given) {
            let Some(t) = t else {
                return Err(format!("holdings: {} has no target percentage, but other lines do. Add one; 0% sells all of it.", quote(&h.name)));
            };
            wanted.push(Target { name: h.name.clone(), value: percent(t).map_err(|e| format!("holdings: the target of {} ({}) {e}.", quote(&h.name), quote(t)))?, sign: true });
        }
    } else {
        if has_column {
            return Err("targets: the holdings already have target percentages. Give the targets in one place only.".into());
        }
        wanted = named_or_ordered(&targets, &list, !merged.is_empty(), notes)?;
    }
    weigh(&mut list, wanted, notes)?;
    if list.len() > MAX_HOLDINGS {
        return Err("targets has too many names. At most 200 holdings are possible, together with the new ones.".into());
    }
    let cash_flow = minor(flow_value, places) * if negative { -1 } else { 1 };
    Ok(Portfolio { holdings: list, currency: unit, places, cash_flow })
}

struct Target {
    name: String,
    value: i128,
    /// Written with a percent sign.
    sign: bool,
}

fn percent(s: &str) -> Result<i128, String> {
    let v = number(s.trim(), Kind::Percent, Style::default(), true, &mut Vec::new())?;
    if v > 100 * ONE { Err("is more than 100%".into()) } else { Ok(v) }
}

const TARGET_FORMAT: &str = "Write a name and a percentage for each holding, such as \"Stocks 60%, Bonds 40%\"";

/// "60/30/10", or None if there are names.
fn ordered(text: &str) -> Option<Vec<String>> {
    if text.chars().any(|c| !(c.is_ascii_digit() || c.is_whitespace() || matches!(c, '.' | ',' | '/' | ':' | ';' | '%'))) {
        return None;
    }
    let text = text.replace(" %", "%");
    let split = |f: &dyn Fn(char) -> bool| -> Vec<String> { text.split(f).map(|s| s.trim().trim_matches(',').trim().to_string()).filter(|s| !s.is_empty()).collect() };
    for sep in ['/', ':'] {
        if text.contains(sep) {
            return Some(split(&|c| c == sep));
        }
    }
    let list = split(&|c| c.is_whitespace() || c == ';');
    Some(if list.len() > 1 { list } else { split(&|c| c == ',') })
}

/// The number at the end or start of "Stocks 60%" or "60% stocks": where it is, and if it has a percent sign.
fn edge_number(piece: &str, at_end: bool) -> Option<(usize, usize, bool)> {
    let part = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '%');
    let (from, to) = if at_end {
        (piece.char_indices().rev().take_while(|(_, c)| part(*c)).last()?.0, piece.len())
    } else {
        (0, piece.char_indices().take_while(|(_, c)| part(*c)).last().map(|(i, c)| i + c.len_utf8())?)
    };
    let number = &piece[from..to];
    let beside = if at_end { piece[..from].chars().next_back() } else { piece[to..].chars().next() };
    let alone = beside.is_none_or(|c| c.is_whitespace() || matches!(c, ':' | '='));
    (alone && is_number(number.strip_suffix('%').unwrap_or(number))).then_some((from, to, number.ends_with('%')))
}

/// "60% stocks 30% bonds" and "Stocks 60% Bonds 30%", one entry each.
fn split_signs(piece: &str) -> Vec<&str> {
    let signs: Vec<usize> = piece.match_indices('%').map(|(i, _)| i).collect();
    if signs.len() < 2 {
        return vec![piece];
    }
    let mut cuts = vec![0];
    if edge_number(piece, false).is_some_and(|n| n.2) {
        for &i in &signs[1..] {
            cuts.push(piece[..i].rfind(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).map_or(0, |j| j + piece[j..].chars().next().map_or(1, char::len_utf8)));
        }
    } else {
        cuts.extend(signs.iter().map(|i| i + 1));
    }
    cuts.push(piece.len());
    cuts.windows(2).map(|w| piece.get(w[0]..w[1]).unwrap_or("").trim()).filter(|s| !s.is_empty()).collect()
}

fn named_or_ordered(text: &str, list: &[Holding], merged: bool, notes: &mut Vec<String>) -> Result<Vec<Target>, String> {
    if let Some(numbers) = ordered(text) {
        if numbers.len() != list.len() || merged {
            return Err(format!("targets: {} has {} numbers without names, and there are {} holdings{}. {TARGET_FORMAT}.", quote(text.trim()), numbers.len(), list.len(), if merged { " after adding up lines with the same name" } else { "" }));
        }
        let mut out = Vec::new();
        for (h, n) in list.iter().zip(&numbers) {
            let value = percent(n.trim_end_matches('%')).map_err(|e| format!("targets: {} {e}.", quote(n)))?;
            out.push(Target { name: h.name.clone(), value, sign: n.ends_with('%') });
        }
        if out.len() > 1 {
            notes.push("The targets have no names, so they were used in the order of the holdings.".into());
        }
        return Ok(out);
    }
    let text = text.replace(" percent", "%").replace(" %", "%").replace(['(', ')'], " ");
    let mut pieces: Vec<String> = Vec::new();
    let lines = text.lines().map(|l| strip_bullet(l.trim())).filter(|l| !l.is_empty() && !is_rule(l));
    for (i, line) in lines.enumerate() {
        if i == 0 && is_header(line, &["target", "percent", "allocation", "weight", "%"]) {
            notes.push(header_note("targets", line));
            continue;
        }
        let hard = if line.contains('"') { cells(line).unwrap_or_else(|| vec![line.replace('"', "")]) } else { line.split(['\t', ';', '|']).map(str::to_string).collect() };
        let quoted = line.contains('"');
        for cell in hard {
            let mut rest = cell.trim();
            while !rest.is_empty() {
                let end = if quoted { None } else { free_comma(rest) };
                let mut piece = &rest[..end.unwrap_or(rest.len())];
                rest = end.map_or("", |e| rest[e + 1..].trim());
                // A comma between digits: the end of a name such as S&P 500, or unclear.
                while let Some(i) = piece.find(',').filter(|_| !quoted && !is_number(piece.trim().trim_end_matches('%'))) {
                    let whole = piece[..i].bytes().rev().take_while(u8::is_ascii_digit).count();
                    if whole < 3 {
                        return Err(format!("targets: the comma in {} could separate two entries or start the decimals. Use a point for decimals (33.3%), and a space after a comma between entries.", quote(piece.trim())));
                    }
                    pieces.push(piece[..i].trim().to_string());
                    piece = &piece[i + 1..];
                }
                pieces.extend(split_signs(piece.trim()).into_iter().map(str::to_string));
            }
        }
    }
    let mut out: Vec<Target> = Vec::new();
    let mut waiting: Option<String> = None;
    let no_percentage = |name: &str| {
        let problem = if name.contains('-') && name.ends_with('%') { "is negative or a range, which is not possible" } else { "has no percentage" };
        format!("targets: {} {problem}. {TARGET_FORMAT}.", quote(name))
    };
    for piece in pieces {
        let piece = piece.trim().trim_end_matches('.').trim();
        let piece = piece.strip_prefix("and ").unwrap_or(piece).trim();
        if piece.is_empty() {
            continue;
        }
        let digits = |r: (usize, usize, bool)| piece[r.0..r.1].trim_end_matches('%');
        let fail = |r, e: String| format!("targets: {} in {} {e}.", quote(digits(r)), quote(piece));
        let small = |r: &(usize, usize, bool)| r.2 || percent(digits(*r)).is_ok();
        let (end, start) = (edge_number(piece, true).filter(small), edge_number(piece, false).filter(small));
        if let Some(n) = end.filter(|r| r.0 == 0) {
            // Only a number.
            let Some(name) = waiting.take() else {
                return Err(format!("targets: {} has no name before it. {TARGET_FORMAT}. After a name that ends in a number, use a colon: \"Fund 50: 60%\".", quote(piece)));
            };
            out.push(Target { name, value: percent(digits(n)).map_err(|e| fail(n, e))?, sign: n.2 });
            continue;
        }
        if let Some(name) = waiting.take() {
            return Err(no_percentage(&name));
        }
        let number = match (start, end) {
            (Some(a), Some(b)) if a.2 == b.2 => return Err(format!("targets: {} has two numbers. {TARGET_FORMAT}.", quote(piece))),
            (Some(a), Some(b)) => if a.2 { a } else { b },
            (Some(n), None) | (None, Some(n)) => n,
            (None, None) => {
                waiting = Some(piece.to_string());
                continue;
            }
        };
        let name = if number.0 == 0 { &piece[number.1..] } else { &piece[..number.0] };
        let name = name.trim().trim_matches([':', '=']).trim().trim_end_matches(" -").trim();
        let name = name.strip_suffix(" and").unwrap_or(name).trim_end();
        let name = name.strip_prefix("in ").or(name.strip_prefix("of ")).unwrap_or(name);
        if name.is_empty() {
            return Err(no_percentage(piece));
        }
        if name.contains('%') {
            return Err(format!("targets: {} has a percent sign on one of its numbers only. {TARGET_FORMAT}.", quote(piece)));
        }
        out.push(Target { name: name.to_string(), value: percent(digits(number)).map_err(|e| fail(number, e))?, sign: number.2 });
        if out.len() > MAX_HOLDINGS + 1 {
            return Err("targets has too many entries. At most 200 holdings are possible.".into());
        }
    }
    if let Some(name) = waiting {
        return Err(no_percentage(&name));
    }
    if out.len() > 1 && key(&out[out.len() - 1].name) == "total" && !list.iter().any(|h| h.key == "total") {
        if let Some(t) = out.pop() {
            notes.push(format!("The total in the targets ({}%) was left out.", show_short(t.value, ONE, 4)));
        }
    }
    Ok(out)
}

/// The first five names.
pub fn few(mut names: Vec<String>) -> String {
    let more = names.len().saturating_sub(5);
    names.truncate(5);
    if more > 0 {
        names.push(format!("{more} more"));
    }
    names.join(", ")
}

/// Gives every holding its target; a target for something else becomes a new holding.
fn weigh(list: &mut Vec<Holding>, targets: Vec<Target>, notes: &mut Vec<String>) -> Result<(), String> {
    let sum: i128 = targets.iter().map(|t| t.value).sum();
    let slack = SUM_SLACK * ONE / 100;
    let points = |v: i128| show_short(v, ONE, 4);
    let whole = if (sum - 100 * ONE).abs() <= slack {
        100 * ONE
    } else if (sum - ONE).abs() <= slack / 100 && targets.iter().all(|t| !t.sign) {
        // An example from the input; the sum is 1, so there is one.
        let v = targets.iter().map(|t| t.value).find(|v| *v > 0).unwrap_or(ONE);
        notes.push(format!("The targets add up to {}, so they were read as fractions: {} is {}%.", points(sum), show_short(v, ONE, 8), show_short(v * 100, ONE, 8)));
        ONE
    } else {
        let gap = 100 * ONE - sum;
        let mut read: Vec<String> = targets.iter().take(5).map(|t| format!("{} {}%", shorten(&t.name), points(t.value))).collect();
        if targets.len() > 5 {
            read.push("…".into());
        }
        return Err(format!("targets: the percentages add up to {}%, not 100% ({} points {}). They were read as: {}.", points(sum), points(gap.abs()), if gap > 0 { "missing" } else { "too many" }, read.join(", ")));
    };
    if sum != whole {
        notes.push(format!("The targets add up to {}%, so they were scaled to 100%.", points(sum * 100 * ONE / whole)));
    }
    let mut has_target = vec![false; list.len()];
    let mut new = Vec::new();
    for t in targets {
        let k = key(&t.name);
        match list.iter().position(|h| h.key == k) {
            Some(i) if has_target.get(i) == Some(&false) => {
                has_target[i] = true;
                list[i].weight = t.value;
            }
            Some(_) => return Err(format!("targets: {} is listed twice. Write its target once.", quote(&t.name))),
            None => {
                if t.name.chars().nth(MAX_NAME).is_some() {
                    return Err(format!("targets: the name {} has more than 100 characters.", quote(&t.name)));
                }
                new.push(quote(&t.name));
                list.push(Holding { name: t.name.split_whitespace().collect::<Vec<_>>().join(" "), key: k, value: 0, lot: None, weight: t.value });
            }
        }
    }
    let missing: Vec<String> = list.iter().zip(&has_target).filter(|(_, t)| !**t).map(|(h, _)| quote(&h.name)).collect();
    if !missing.is_empty() {
        let others = if new.is_empty() { String::new() } else { format!(" These targets match no holding: {}.", few(new)) };
        return Err(format!("targets: no target for {}. Use the same names as in the holdings, or write 0% to sell all of it.{others}", few(missing)));
    }
    if !new.is_empty() {
        notes.push(format!("Not among the holdings, so counted as 0 now: {}.", few(new)));
    }
    Ok(())
}
