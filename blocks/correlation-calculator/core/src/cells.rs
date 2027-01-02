//! From the text of the cells to values: units, missing values, and what commas and points
//! mean. Nothing is guessed from one cell alone; the whole input decides.
use crate::dd::Dd;
use gizza_ai_number_text::{read, shorten};

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub text: String,
    /// Line of a table or place in a list, from 1.
    pub at: usize,
}

pub fn quote(t: &str) -> String {
    format!("“{}”", shorten(t, 40))
}

#[derive(Clone, Debug, PartialEq)]
enum Marks {
    Clear,
    /// `1,500` and `1.500`. With the plain text for the decimal and the thousands reading.
    Comma(String, String),
    Point(String, String),
}

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Missing,
    Text,
    Number { plain: String, unit: String, marks: Marks },
}

/// What one input says about its commas and points.
#[derive(Default)]
struct Evidence {
    comma_decimal: Option<String>,
    comma_thousands: Option<String>,
    point_decimal: Option<String>,
    point_thousands: Option<String>,
}

fn is_digits(t: &str) -> bool {
    !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit())
}

fn missing(t: &str) -> bool {
    let low = t.to_lowercase();
    matches!(low.as_str(), "" | "na" | "n/a" | "#n/a" | "nan" | "null" | "none" | "missing" | "-" | "--" | "–" | "—" | "." | "?")
}

/// Splits `$5`, `170 cm` and `45%` into the number and the unit.
fn split_unit(t: &str) -> Option<(String, String)> {
    let money = |c: char| "$€£¥₹".contains(c);
    let (sign, rest) = match t.chars().next()? {
        c @ ('-' | '−' | '–' | '+') => (if c == '+' { "" } else { "-" }, t[c.len_utf8()..].trim_start()),
        _ => ("", t),
    };
    let (front, rest) = match rest.chars().next()? {
        c if money(c) => (c.to_string(), rest[c.len_utf8()..].trim_start()),
        _ => (String::new(), rest),
    };
    // $-5
    let (sign, rest) = match rest.strip_prefix(['-', '−']).filter(|_| sign.is_empty() && !front.is_empty()) {
        Some(r) => ("-", r),
        None => (sign, rest),
    };
    if !rest.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == ',') {
        return None;
    }
    let c: Vec<(usize, char)> = rest.char_indices().collect();
    let digit = |i: usize| c.get(i).is_some_and(|c| c.1.is_ascii_digit());
    let inside = |i: usize| match c[i].1 {
        '0'..='9' | '.' | ',' => true,
        ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}' | '\'' | '’' => i > 0 && digit(i - 1) && digit(i + 1),
        'e' | 'E' => i > 0 && (digit(i + 1) || matches!(c.get(i + 1), Some((_, '+' | '-' | '−'))) && digit(i + 2)),
        '+' | '-' | '−' => i > 0 && matches!(c[i - 1].1, 'e' | 'E') && digit(i + 1),
        _ => false,
    };
    let end = (0..c.len()).find(|i| !inside(*i)).map_or(rest.len(), |i| c[i].0);
    let (number, unit) = (&rest[..end], rest[end..].trim());
    if !number.bytes().any(|b| b.is_ascii_digit()) || number.ends_with(',') {
        return None;
    }
    if let Some(first) = unit.chars().next() {
        // No digits, except in m2 and m^3: 12:30, 1/2, 2024-01-05 and 2 x 10^3 are no units.
        let body = unit.strip_suffix(['2', '3']).filter(|b| b.ends_with(|c: char| c.is_alphabetic() || c == '^')).unwrap_or(unit);
        let good = first.is_alphabetic() || "%‰°′″\"(".contains(first) || money(first) || first == '/' && unit.chars().nth(1).is_some_and(char::is_alphabetic);
        if !good || body.bytes().any(|b| b.is_ascii_digit()) || unit.chars().count() > 20 || matches!(unit, "O" | "o" | "e" | "E" | "x") {
            return None;
        }
    }
    let unit = if front.is_empty() { unit.to_string() } else { format!("{front}{unit}") };
    Some((format!("{sign}{}", number.replace('−', "-")), unit))
}

fn kind(cell: &str, seen: &mut Evidence) -> Kind {
    let t = cell.trim();
    if missing(t) {
        return Kind::Missing;
    }
    let Some((number, unit)) = split_unit(t) else { return Kind::Text };
    let body = number.trim_start_matches('-');
    let (body, power) = body.find(['e', 'E']).map_or((body, ""), |i| body.split_at(i));
    let (commas, points) = (body.matches(',').count(), body.matches('.').count());
    let mut marks = Marks::Clear;
    let mark = if commas > 0 { ',' } else { '.' };
    if commas + points == 1 {
        let (whole, fraction) = body.split_once(mark).unwrap_or((body, ""));
        let (w, f) = (is_digits(whole) && !whole.starts_with('0'), is_digits(fraction) && fraction.len() == 3);
        // 2000,000 cannot be a usual number with thousands, but it is not clear either.
        if w && f && (commas == 1 || whole.len() <= 3) {
            let sign = if number.starts_with('-') { "-" } else { "" };
            let (Ok(decimal), Ok(thousands)) = (read(&format!("{sign}{whole}.{fraction}{power}")), read(&format!("{sign}{whole}{fraction}{power}"))) else { return Kind::Text };
            marks = if commas == 1 { Marks::Comma(decimal.plain.clone(), thousands.plain) } else { Marks::Point(decimal.plain.clone(), thousands.plain) };
            return Kind::Number { plain: decimal.plain, unit, marks };
        }
    }
    let Ok(n) = read(&number) else { return Kind::Text };
    let mut note = |slot: fn(&mut Evidence) -> &mut Option<String>| {
        slot(seen).get_or_insert_with(|| t.to_string());
    };
    let last_is_comma = body.rfind(',') > body.rfind('.');
    match (commas, points) {
        (0, 0) => {}
        (1, 0) => note(|s| &mut s.comma_decimal),
        (_, 0) => note(|s| &mut s.comma_thousands),
        (0, 1) => note(|s| &mut s.point_decimal),
        (0, _) => note(|s| &mut s.point_thousands),
        _ if last_is_comma => {
            note(|s| &mut s.comma_decimal);
            note(|s| &mut s.point_thousands);
        }
        _ => {
            note(|s| &mut s.point_decimal);
            note(|s| &mut s.comma_thousands);
        }
    }
    Kind::Number { plain: n.plain, unit, marks }
}

/// A cell that is a number, perhaps with a unit. Gives the unit.
pub fn number_unit(cell: &str) -> Option<String> {
    match kind(cell, &mut Evidence::default()) {
        Kind::Number { unit, .. } => Some(unit),
        _ => None,
    }
}

pub fn is_missing(cell: &str) -> bool {
    missing(cell.trim())
}

#[derive(Debug)]
pub struct Column {
    /// Err has the reason why there is no value.
    pub values: Vec<Result<Dd, String>>,
    pub unit: String,
}

const MAX_SIZE: f64 = 1e100;

/// Reads both columns together, because one can show what the commas in the other mean.
pub fn columns(cells: [&[Cell]; 2], names: [&str; 2], notes: &mut Vec<String>) -> Result<[Column; 2], String> {
    let mut seen = Evidence::default();
    let kinds = cells.map(|c| c.iter().map(|c| kind(&c.text, &mut seen)).collect::<Vec<Kind>>());
    let mut noted = [false, false];
    let mut out = Vec::new();
    for ((kinds, cells), name) in kinds.iter().zip(cells).zip(names) {
        out.push(column(kinds, cells, name, &seen, notes, &mut noted)?);
    }
    let y = out.pop();
    match (out.pop(), y) {
        (Some(x), Some(y)) => Ok([x, y]),
        _ => Err("There are no columns.".into()),
    }
}

fn unit_of(kinds: &[Kind], cells: &[Cell], name: &str) -> Result<String, String> {
    let units: Vec<(&str, &str)> = kinds
        .iter()
        .zip(cells)
        .filter_map(|(k, c)| if let Kind::Number { unit, .. } = k { Some((unit.as_str(), c.text.trim())) } else { None })
        .collect();
    let Some((first, text)) = units.iter().find(|u| !u.0.is_empty()) else { return Ok(String::new()) };
    let with = units.iter().filter(|u| !u.0.is_empty()).count();
    match units.iter().find(|u| u.0 != *first) {
        None => Ok(first.to_string()),
        // A few remarks between plain numbers: those cells are left out with a note.
        Some(_) if 2 * with < units.len() => Ok(String::new()),
        Some((_, other)) => Err(format!("{name} has values with different units or remarks, such as {} and {}. Convert them to one unit and write plain numbers.", quote(text), quote(other))),
    }
}

fn column(kinds: &[Kind], cells: &[Cell], name: &str, seen: &Evidence, notes: &mut Vec<String>, noted: &mut [bool; 2]) -> Result<Column, String> {
    let unit = unit_of(kinds, cells, name)?;
    let usual = |k: &Kind| matches!(k, Kind::Number { unit: u, .. } if *u == unit);
    let clear: Vec<&str> = kinds.iter().filter(|k| usual(k)).filter_map(|k| if let Kind::Number { plain, marks: Marks::Clear, .. } = k { Some(plain.as_str()) } else { None }).collect();
    let comma = seen.comma_decimal.as_ref().or(seen.point_thousands.as_ref());
    let comma_thousands = seen.comma_thousands.as_ref().or(seen.point_decimal.as_ref());
    let mut values = Vec::with_capacity(kinds.len());
    for (k, cell) in kinds.iter().zip(cells) {
        let shown = quote(cell.text.trim());
        let (plain, marks) = match k {
            Kind::Number { plain, marks, .. } if usual(k) => (plain, marks),
            Kind::Missing => {
                values.push(Err(if cell.text.trim().is_empty() { "empty".to_string() } else { shown }));
                continue;
            }
            _ => {
                values.push(Err(format!("{shown} is not a plain number")));
                continue;
            }
        };
        let read_as = |v: &str, why: &str| format!("{shown} was read as {v}{why}. Numbers like it were read in the same way.");
        let plain = match marks {
            Marks::Clear => plain,
            Marks::Comma(decimal, thousands) => {
                let unusual = cell.text.split(',').next().is_some_and(|w| w.bytes().filter(u8::is_ascii_digit).count() > 3);
                let (choice, why) = match (comma, comma_thousands) {
                    (Some(a), None) => (decimal, format!(", because {} shows that the comma is the decimal mark", quote(a))),
                    (None, Some(b)) if !unusual => (thousands, format!(", because {} shows that the comma separates thousands", quote(b))),
                    // If every value has such a comma, both readings give the same correlation.
                    (None, None) if !unusual && clear.is_empty() => (thousands, format!("; if it means {decimal}, the correlations are the same")),
                    (None, None) if !unusual && clear.iter().all(|c| !c.contains('.') && c.trim_start_matches('-').len() >= 3) => (thousands, ", with a comma between thousands".to_string()),
                    _ => return Err(format!("{name}: {shown} can mean {decimal} or {thousands}. Write all numbers without thousands separators and with a decimal point.")),
                };
                if !std::mem::replace(&mut noted[0], true) {
                    notes.push(read_as(choice, &why));
                }
                choice
            }
            Marks::Point(decimal, thousands) => match (&seen.point_decimal, &seen.point_thousands, &seen.comma_decimal) {
                (None, Some(a), _) | (None, None, Some(a)) => {
                    if !std::mem::replace(&mut noted[1], true) {
                        notes.push(read_as(thousands, &format!(", because {} shows that the point separates thousands", quote(a))));
                    }
                    thousands
                }
                (Some(a), Some(b), _) => return Err(format!("{name}: {shown} can mean {decimal} or {thousands}, because {} and {} use the point in different ways. Write all numbers without thousands separators and with a decimal point.", quote(a), quote(b))),
                (None, None, None) if !clear.is_empty() => {
                    if !std::mem::replace(&mut noted[1], true) {
                        notes.push(format!("{shown} was read as {decimal}, with a decimal point. Numbers like it were read in the same way. If you mean {thousands}, write it without the point."));
                    }
                    decimal
                }
                _ => decimal,
            },
        };
        let v = Dd::parse(plain);
        let zero = !plain.bytes().any(|b| (b'1'..=b'9').contains(&b));
        if !zero && !(1.0 / MAX_SIZE..=MAX_SIZE).contains(&v.0.abs()) {
            return Err(format!("{name}: {shown} is outside the range from 1e-100 to 1e100. Use a larger or smaller unit for the whole column; that does not change a correlation."));
        }
        values.push(Ok(v));
    }
    let texts = || cells.iter().zip(kinds).filter(|(_, k)| **k == Kind::Text);
    if let (Some((first, _)), true) = (texts().next(), values.iter().all(Result::is_err)) {
        return Err(format!("{name} has no plain numbers, only values such as {}. Write dates as a count of days, and yes and no as 1 and 0. Names and categories have no correlation.", quote(first.text.trim())));
    }
    Ok(Column { values, unit })
}
