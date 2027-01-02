//! Reads the groups: one per line or between semicolons, each with a name, visitors and
//! conversions. A row with two plausible readings is an error.
use crate::number::{digits_only, grouped, hits, is_rate, looks_numeric, shorten, ungroup, value, Value};
use crate::stats::Counts;

/// The whole text.
pub const MAX_CHARS: usize = 5000;
pub const MAX_NAME: usize = 60;
pub const MAX_VARIANTS: usize = 10;

const EXAMPLE: &str = "Write a name, the visitors and the conversions, such as: control 10000 200";

#[derive(Clone, Debug)]
pub struct Group {
    pub name: String,
    pub counts: Counts,
}

const VISITORS: &[&str] = &[
    "visitors", "visitor", "users", "user", "sessions", "session", "participants", "people", "impressions", "views", "pageviews",
    "page views", "visits", "recipients", "delivered", "sent", "trials", "subjects", "customers", "samples", "sample size", "size",
    "n", "total", "exposures", "exposed", "traffic", "emails", "audience", "total users", "total visitors",
];
const CONVERSIONS: &[&str] = &[
    "conversions", "conversion", "converted", "converts", "conv", "orders", "order", "purchases", "sales", "signups", "sign ups",
    "clicks", "successes", "success", "subscriptions", "leads", "opens", "opened", "clicked", "installs", "goals", "events", "buyers",
    "responses", "replies", "registrations", "bookings", "downloads", "total conversions",
];
const RATES: &[&str] =
    &["rate", "conversion rate", "conv rate", "conv. rate", "conversion", "cr", "cvr", "ctr", "click rate", "open rate"];
const NAMES: &[&str] = &[
    "group", "groups", "variant", "variation", "version", "name", "arm", "treatment", "cell", "bucket", "test", "experiment", "page", "label",
    "variant name", "",
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Name,
    Visitors,
    Conversions,
    Rate,
    Other,
}

/// A heading or a unit: "Unique visitors", "sign-ups", "CR (%)".
fn kind(word: &str) -> Kind {
    let w = word.trim().to_lowercase().replace(['_', '-'], " ");
    let bare = w.trim_end_matches("(%)").trim_end_matches('%').trim();
    let marked = bare != w;
    let bare = ["number of ", "unique ", "# of ", "no. of "].iter().find_map(|s| bare.strip_prefix(s)).unwrap_or(bare);
    if VISITORS.contains(&bare) && !marked {
        Kind::Visitors
    } else if CONVERSIONS.contains(&bare) && !marked {
        Kind::Conversions
    } else if RATES.contains(&bare) {
        Kind::Rate
    } else if NAMES.contains(&bare) {
        Kind::Name
    } else {
        Kind::Other
    }
}

/// Text that is not a number: letters in a name, or nothing.
fn trim_name(s: &str) -> &str {
    s.trim().trim_end_matches([':', ',', '=', '-', '|', '\t', ' ', '(']).trim().trim_matches('"').trim()
}

/// Hard spaces inside a number (10 000 from a spreadsheet) stay; other white space is a space.
fn tidy(line: &str) -> String {
    let hard = |c: char| matches!(c, '\u{a0}' | '\u{202f}' | '\u{2009}');
    let chars: Vec<char> = line.chars().filter(|c| !matches!(c, '\u{feff}' | '\u{200b}')).collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let mut end = i;
            while end < chars.len() && (chars[end].is_ascii_digit() || hard(chars[end])) {
                end += 1;
            }
            while hard(chars[end - 1]) {
                end -= 1;
            }
            let run: String = chars[i..end].iter().collect();
            out += &if ungroup(&run).is_some() { run } else { run.replace(hard, " ") };
            i = end;
        } else {
            out.push(if chars[i].is_whitespace() && chars[i] != '\t' { ' ' } else { chars[i] });
            i += 1;
        }
    }
    out.trim_matches(' ').to_string()
}

/// Splits where `at` says so, but not between double quotes. Cells are trimmed and unquoted.
fn split(line: &str, at: impl Fn(char, Option<char>) -> bool) -> Vec<String> {
    let mut cells = vec![String::new()];
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            quoted = !quoted;
        } else if !quoted && at(c, chars.peek().copied()) {
            cells.push(String::new());
        } else if let Some(cell) = cells.last_mut() {
            cell.push(c);
        }
    }
    cells.iter().map(|c| c.trim().to_string()).collect()
}

fn words(line: &str) -> Vec<&str> {
    line.split([' ', '\t']).map(|w| w.trim_matches([',', '"'])).filter(|w| !w.is_empty()).collect()
}

fn pipes(line: &str) -> Vec<String> {
    split(line.trim().trim_start_matches('|').trim_end_matches('|'), |c, _| c == '|')
}

/// A row before the numbers are read.
struct Raw {
    name: String,
    visitors: String,
    conversions: String,
}

fn raw(name: &str, visitors: &str, conversions: &str) -> Raw {
    Raw { name: trim_name(name).to_string(), visitors: visitors.to_string(), conversions: conversions.to_string() }
}

/// Visitors come first, unless only the first number is a rate.
fn in_order(name: &str, a: &str, b: &str) -> Raw {
    if is_rate(a) && !is_rate(b) { raw(name, b, a) } else { raw(name, a, b) }
}

/// Whether the rate belongs to these counts, so that it is only an extra column.
fn rate_fits(visitors: &str, conversions: &str, rate: &str) -> bool {
    let read = |s: &str| value(s, &mut Vec::new());
    match (read(visitors), read(conversions), read(rate)) {
        (Ok(Value::Count(n)), Ok(Value::Count(c)), Ok(Value::Rate { digits, decimals })) => {
            c <= n && hits(digits, decimals, n).is_ok_and(|(_, low, high)| (low..=high).contains(&c))
        }
        _ => false,
    }
}

const SEPARATE: &str = "Write one group per line, put commas with a space between name, visitors and conversions, and write numbers without separators: control, 10000, 200";

/// For a name that is only separated by a space: control 10 500 200 can be two things.
fn check_name(before: &str, number: &str) -> Result<(), String> {
    let name = words(before);
    let is_number = |w: &str| looks_numeric(w) || w.split_once('/').is_some_and(|(a, b)| looks_numeric(a) && looks_numeric(b));
    if name.windows(2).any(|w| is_number(w[0]) && is_number(w[1])) || name.iter().any(|w| w.contains('/') && is_number(w)) {
        return Err(format!("has more than two numbers. {SEPARATE}"));
    }
    if name.len() > 1 && name.last().is_some_and(|w| ["of", "from", "/"].contains(w)) {
        return Err(format!("could not be read. {SEPARATE}"));
    }
    let Some(last) = name.last().filter(|w| looks_numeric(w)) else { return Ok(()) };
    if before.trim_end_matches([' ', '\t']).ends_with([':', ',', '=', '|']) {
        return Ok(());
    }
    let first_digits = number.chars().take_while(char::is_ascii_digit).count();
    if digits_only(last) && last.len() <= 3 && first_digits == 3 && number.chars().nth(3) != Some('.') {
        if number.starts_with('0') {
            return Err(format!("has a space in a number. {SEPARATE}"));
        }
        return Err(format!("could mean {number} visitors, or {last}{number} with a space in the number. {SEPARATE}"));
    }
    if !digits_only(last) || last.len() > 3 {
        return Err(format!("has three numbers. If \"{}\" is the name, put a comma after it. {SEPARATE}", shorten(trim_name(before))));
    }
    Ok(())
}

/// "200 of 10000", "200/10000", "10000 visitors, 200 conversions", "visitors: 10000, conversions: 200".
fn phrase(line: &str) -> Result<Option<Raw>, String> {
    #[derive(PartialEq, Clone, Copy)]
    enum Token {
        Number,
        Of,
        Unit(Kind),
        Word,
    }
    // (start in the line, text, token)
    let mut tokens: Vec<(usize, &str, Token)> = Vec::new();
    let classify = |text: &str| {
        if looks_numeric(text) {
            return Token::Number;
        }
        if ["of", "from", "/"].contains(&text.to_lowercase().as_str()) {
            return Token::Of;
        }
        match kind(text) {
            k @ (Kind::Visitors | Kind::Conversions | Kind::Rate) => Token::Unit(k),
            _ => Token::Word,
        }
    };
    let breaks = [' ', '\t', '=', ':', '(', ')', '|', ';'];
    let mut start = 0;
    for (i, c) in line.char_indices().chain([(line.len(), ' ')]) {
        if !breaks.contains(&c) {
            continue;
        }
        let piece = line[start..i].trim_end_matches(',');
        let fraction = piece.split_once('/').filter(|(a, b)| looks_numeric(a) && looks_numeric(b));
        if let Some((a, b)) = fraction {
            tokens.extend([(start, a, Token::Number), (start, "/", Token::Of), (start, b, Token::Number)]);
        } else if !piece.is_empty() && !["out", "and", "with", "had"].contains(&piece) {
            let token = classify(piece);
            match (tokens.last_mut(), token) {
                // conversion rate
                (Some(last), Token::Unit(Kind::Rate)) if last.2 == Token::Unit(Kind::Conversions) => last.2 = token,
                _ => tokens.push((start, piece, token)),
            }
        }
        start = i + c.len_utf8();
    }

    let found = |tokens: &[(usize, &str, Token)]| -> Option<(usize, String, String)> {
        use Kind::{Conversions, Rate, Visitors};
        use Token::{Number, Of, Unit};
        let is_hit = |t: Token| matches!(t, Unit(Conversions | Rate));
        // ... 200 conversions of 10000 visitors
        let mut end = tokens.len();
        while end > 0 && matches!(tokens[end - 1].2, Unit(_)) {
            end -= 1;
        }
        if end >= 3 && tokens[end - 1].2 == Number && tokens[end - 2].2 == Of {
            let mut i = end - 3;
            while i > 0 && is_hit(tokens[i].2) {
                i -= 1;
            }
            if tokens[i].2 == Number {
                return Some((tokens[i].0, tokens[end - 1].1.into(), tokens[i].1.into()));
            }
        }
        if let [.., a, b, c, d] = tokens {
            let units = match (a.2, b.2, c.2, d.2) {
                (Number, x, Number, y) => Some((x, a, y, c)),
                (x, Number, y, Number) => Some((x, b, y, d)),
                _ => None,
            };
            match units {
                Some((x, v, y, w)) if x == Unit(Visitors) && is_hit(y) => return Some((a.0, v.1.into(), w.1.into())),
                Some((x, w, y, v)) if is_hit(x) && y == Unit(Visitors) => return Some((a.0, v.1.into(), w.1.into())),
                _ => {}
            }
        }
        // 10000 visitors, 2.5%
        if let [.., a, b, c] = tokens {
            if a.2 == Number && b.2 == Unit(Visitors) && c.2 == Number && is_rate(c.1) {
                return Some((a.0, a.1.into(), c.1.into()));
            }
        }
        None
    };
    // ... (2%): an extra column, if the rest is complete without it.
    let rest = match tokens.as_slice() {
        [rest @ .., (_, _, Token::Unit(Kind::Rate)), (_, r, Token::Number)] | [rest @ .., (_, r, Token::Number)] if is_rate(r) => Some((rest, *r)),
        _ => None,
    };
    let mut result = None;
    if let Some((rest, rate)) = rest {
        result = found(rest);
        if let Some((_, n, c)) = result.as_ref().filter(|(_, n, c)| !rate_fits(n, c, rate)) {
            return Err(format!("says {rate}, but {c} of {n} is another rate. Leave out the rate or correct the numbers"));
        }
    }
    let result = result.or_else(|| found(&tokens));
    let Some((at, visitors, conversions)) = result else { return Ok(None) };
    let before = &line[..at];
    let first = line[at..].split(|c: char| !c.is_ascii_digit() && c != ',').next().unwrap_or("");
    check_name(before, first)?;
    Ok(Some(raw(before, &visitors, &conversions)))
}

/// Cells with a clear separator between them.
fn from_cells(mut cells: Vec<String>) -> Result<Raw, String> {
    while cells.len() > 2 && cells.last().is_some_and(String::is_empty) {
        cells.pop();
    }
    if let [.., n, c, r] = cells.as_slice() {
        if is_rate(r) && looks_numeric(n) && looks_numeric(c) && !is_rate(c) {
            if rate_fits(n, c, r) {
                cells.pop();
            } else if cells.len() > 3 {
                return Err(format!("says {r}, but {c} of {n} is another rate. Leave out the rate or correct the numbers"));
            }
        }
    }
    match cells.as_slice() {
        [a, b] => Ok(in_order("", a, b)),
        [name, a, b] => Ok(in_order(name, a, b)),
        _ => Err(format!(
            "has {} columns. {EXAMPLE}. For other columns, add a first line with headings, such as: group, visitors, conversions. Write numbers without thousands commas",
            cells.len()
        )),
    }
}

/// Words with only spaces between them. None if the last two are not numbers.
fn from_words(line: &str) -> Result<Option<Raw>, String> {
    let list = words(line);
    let n = list.len();
    if n < 2 || !looks_numeric(list[n - 1]) || !looks_numeric(list[n - 2]) {
        return Ok(None);
    }
    let extra = n >= 3 && is_rate(list[n - 1]) && rate_fits(list[n - 3], list[n - 2], list[n - 1]);
    let end = if extra { n - 1 } else { n };
    let (a, b) = (list[end - 2], list[end - 1]);
    // The part of the line before these words.
    let at = list[end - 2..].iter().rev().try_fold(line.len(), |to, word| line[..to].rfind(word)).unwrap_or(0);
    let before = &line[..at];
    if is_rate(b) && words(before).last().is_some_and(|w| looks_numeric(w)) && !before.trim_end().ends_with([':', ',']) {
        return Err(format!("has three numbers, and the rate does not belong to the other two. {SEPARATE}"));
    }
    check_name(before, a)?;
    Ok(Some(in_order(before, a, b)))
}

/// A comma that can be inside a number or between two.
fn unclear_comma(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    line.match_indices(',').find_map(|(i, _)| {
        let left = line[..i].bytes().rev().take_while(u8::is_ascii_digit).count();
        let right = line[i + 1..].bytes().take_while(u8::is_ascii_digit).count();
        let word = i > left && bytes[i - left - 1].is_ascii_alphanumeric();
        ((1..=3).contains(&left) && right == 3 && !word).then(|| line[i - left..i + 4].to_string())
    })
}

fn unclear(text: &str) -> String {
    format!("has \"{text}\", which could be one number or two. {SEPARATE}")
}

/// A row without headings.
fn row(line: &str) -> Result<Raw, String> {
    if let Some(r) = phrase(line)? {
        return Ok(r);
    }
    if line.contains('\t') {
        return from_cells(split(line, |c, _| c == '\t'));
    }
    if line.contains('|') {
        return from_cells(pipes(line));
    }
    if line.contains(';') {
        return from_cells(split(line, |c, _| c == ';'));
    }
    if line.contains('"') && line.contains(',') {
        return from_cells(split(line, |c, _| c == ','));
    }
    let numeric = |c: &String| looks_numeric(c) || ungroup(c).is_some();
    let spaced = split(line, |c, next| c == ',' && next == Some(' '));
    if spaced.len() > 1 && spaced.iter().rev().take(2).all(numeric) {
        return from_cells(spaced);
    }
    if let Some(r) = from_words(line)? {
        return Ok(r);
    }
    let cells = split(line, |c, _| c == ',');
    if cells.len() > 1 && cells.iter().rev().take(2).all(numeric) {
        // control,500,200 has only one reading with two numbers; 1,500,200 has two.
        let numbers = cells.iter().filter(|c| words(c).last().is_some_and(|w| looks_numeric(w)) && !is_rate(c)).count();
        if let Some(text) = unclear_comma(line).filter(|_| numbers > 2) {
            return Err(unclear(&text));
        }
        return from_cells(cells);
    }
    if let Some(text) = unclear_comma(line) {
        return Err(unclear(&text));
    }
    let loose = line.replace(',', " ");
    from_words(&loose)?.ok_or_else(|| format!("needs two whole numbers. {EXAMPLE}"))
}

struct Heading {
    separator: char,
    columns: Vec<Kind>,
}

fn cells_of(line: &str, separator: char) -> Vec<String> {
    match separator {
        '|' => pipes(line),
        ' ' => words(line).into_iter().map(String::from).collect(),
        _ => split(line, |c, _| c == separator),
    }
}

/// None if the first line is a group.
fn heading(line: &str, notes: &mut Vec<String>) -> Result<Option<Heading>, String> {
    if words(line).iter().any(|w| looks_numeric(w.trim_start_matches(|c: char| !c.is_ascii_digit()))) {
        return Ok(None);
    }
    let separator = ['\t', '|', ';', ','].into_iter().find(|s| line.contains(*s)).unwrap_or(' ');
    let mut text = line.to_string();
    if separator == ' ' {
        text = text.to_lowercase().replace("conversion rate", "rate").replace("unique ", "");
    }
    let cells = cells_of(&text, separator);
    let mut columns: Vec<Kind> = cells.iter().map(|c| kind(c)).collect();
    let count = |columns: &[Kind], k: Kind| columns.iter().filter(|c| **c == k).count();
    if count(&columns, Kind::Visitors) == 0 || count(&columns, Kind::Conversions) + count(&columns, Kind::Rate) == 0 {
        return Ok(None);
    }
    for (k, what) in [(Kind::Visitors, "visitors"), (Kind::Conversions, "conversions")] {
        if count(&columns, k) > 1 {
            return Err(format!("has more than one column that could be the {what}. Keep only the one to test"));
        }
    }
    if count(&columns, Kind::Conversions) == 0 && count(&columns, Kind::Rate) > 1 {
        return Err("has more than one rate. Keep only the one to test".into());
    }
    // "Test" and "Variant": the last one tells the groups apart.
    if count(&columns, Kind::Name) == 0 {
        if let Some(first) = columns.first_mut().filter(|c| **c == Kind::Other) {
            *first = Kind::Name;
        }
    } else if count(&columns, Kind::Name) > 1 {
        return Err("has more than one column that could be the name of the group. Keep only one".into());
    }
    let ignored: Vec<String> = cells.iter().zip(&columns).filter(|(_, k)| **k == Kind::Other).map(|(c, _)| shorten(c)).collect();
    if !ignored.is_empty() {
        let more = if ignored.len() > 5 { format!(" and {} more", ignored.len() - 5) } else { String::new() };
        notes.push(format!("Columns that were not used: {}{more}.", ignored[..ignored.len().min(5)].join(", ")));
    }
    Ok(Some(Heading { separator, columns }))
}

fn row_with_heading(line: &str, heading: &Heading, notes: &mut Vec<String>) -> Result<Raw, String> {
    let wanted = heading.columns.len();
    let mut cells = cells_of(line, heading.separator);
    if heading.separator == ',' && cells.len() != wanted {
        // control, 10,000, 200
        cells = split(line, |c, next| c == ',' && next == Some(' '));
    }
    if heading.separator == ' ' && cells.len() > wanted && heading.columns[0] == Kind::Name {
        let extra = cells.len() - wanted + 1;
        check_name(&cells[..extra].join(" "), &cells[extra])?;
        cells = [vec![cells[..extra].join(" ")], cells[extra..].to_vec()].concat();
    }
    while cells.len() > wanted && cells.last().is_some_and(String::is_empty) {
        cells.pop();
    }
    if cells.len() != wanted {
        return Err(format!(
            "has {} columns, but the headings have {wanted}. Use the same separator in every line, and write numbers without thousands commas or spaces",
            cells.len()
        ));
    }
    let get = |k: Kind| heading.columns.iter().position(|c| *c == k).map(|i| cells[i].as_str());
    let visitors = get(Kind::Visitors).unwrap_or("");
    let conversions = match (get(Kind::Conversions), get(Kind::Rate)) {
        (Some(c), _) => c,
        (None, Some(r)) if is_rate(r) => r,
        (None, r) => return Err(format!("has the rate \"{}\". Write it with a percent sign, such as 2.5%, or give the conversions", shorten(r.unwrap_or("")))),
    };
    // Not an error: an open rate next to clicks is another rate.
    if let (Some(c), Some(r)) = (get(Kind::Conversions), get(Kind::Rate)) {
        if is_rate(r) && !is_rate(c) && !rate_fits(visitors, c, r) && !notes.iter().any(|n| n.starts_with("The rate column")) {
            notes.push(format!("The rate column was not used. It does not match the counts: one line says {}, next to {} of {}.", shorten(r), shorten(c), shorten(visitors)));
        }
    }
    Ok(raw(get(Kind::Name).unwrap_or(""), visitors, conversions))
}

fn counts(r: &Raw, has_heading: bool, notes: &mut Vec<String>) -> Result<Counts, String> {
    let mut read = |text: &str, what: &str| {
        if text.is_empty() {
            return Err(format!("has no {what}. {EXAMPLE}"));
        }
        value(text, notes).map_err(|e| format!("has \"{}\" as {what}, which {e}", shorten(text)))
    };
    let (n, c) = (read(&r.visitors, "visitors")?, read(&r.conversions, "conversions")?);
    let Value::Count(n) = n else {
        return Err("has a percentage where the number of visitors should be".into());
    };
    if n == 0 {
        return Err("has 0 visitors. A rate needs at least one visitor; leave out an empty group".into());
    }
    let c = match c {
        Value::Count(c) => c,
        Value::Rate { digits, decimals } => {
            let shown = &r.conversions;
            let (nearest, low, high) = hits(digits, decimals, n).map_err(|exact| {
                format!(
                    "has a rate that is not possible: {shown} of {} visitors is {} conversions, and no whole number rounds to {shown}. Give the number of conversions",
                    grouped(n as f64),
                    grouped((exact * 1000.0).round() / 1000.0)
                )
            })?;
            let more = if low < high {
                format!(" Every count from {} to {} rounds to {shown}, so the result is approximate. Give the count itself for an exact one.", grouped(low as f64), grouped(high as f64))
            } else {
                String::new()
            };
            notes.push(format!("{shown} of {} visitors was read as a count of {}.{more}", grouped(n as f64), grouped(nearest as f64)));
            nearest
        }
    };
    if c > n {
        let (c, n) = (grouped(c as f64), grouped(n as f64));
        return Err(if has_heading {
            format!("has {c} conversions, more than its {n} visitors. Count each visitor once, even after several conversions")
        } else {
            format!("has {c} conversions, more than its {n} visitors. Visitors come first. If yours are the other way round, add a first line: group, conversions, visitors. Count each visitor once, even after several conversions")
        });
    }
    Ok(Counts { n, c })
}

/// Lines, and groups between semicolons. A semicolon can also separate the cells of a row.
fn lines(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines().map(tidy) {
        let pieces: Vec<&str> = line.split(';').map(str::trim).filter(|p| !p.is_empty()).collect();
        let is_row = |p: &&str| {
            let numbers = words(&p.replace(',', " ").replace('/', " ")).iter().filter(|w| looks_numeric(w)).count();
            numbers > 1 && ungroup(p).is_none()
        };
        if pieces.iter().any(is_row) {
            out.extend(pieces.into_iter().map(String::from));
        } else if line.chars().any(|c| !"|-:+ \t".contains(c)) {
            out.push(line);
        }
    }
    out
}

pub fn groups(text: &str, notes: &mut Vec<String>) -> Result<Vec<Group>, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("groups: the text is too long. At most {MAX_CHARS} characters are possible. {EXAMPLE}."));
    }
    let lines = lines(text);
    let Some(first) = lines.first() else {
        return Err("groups: no groups were given. Write one per line, or put semicolons between them: control 10000 200; B 10000 250".into());
    };
    let fail = |line: &str, e: String| format!("groups: the line \"{}\" {e}.", shorten(line));
    let heading = heading(first, notes).map_err(|e| fail(first, e))?;
    let lines = &lines[usize::from(heading.is_some())..];
    // One more for a line with totals.
    if lines.len() > MAX_VARIANTS + 2 {
        return Err(format!("groups: there are {} groups. At most {} are possible: one control and {MAX_VARIANTS} variants.", lines.len(), MAX_VARIANTS + 1));
    }
    let mut groups: Vec<Group> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let raw = match &heading {
            Some(h) => row_with_heading(line, h, notes),
            None => row(line),
        }
        .map_err(|e| fail(line, e))?;
        let counts = counts(&raw, heading.is_some(), notes).map_err(|e| fail(line, e))?;
        let mut name: String = raw.name.chars().filter(|c| !c.is_control()).collect();
        if name.chars().nth(MAX_NAME).is_some() {
            return Err(fail(line, format!("has a name of more than {MAX_NAME} characters. Use a shorter one")));
        }
        if name.is_empty() {
            name = char::from(b'A' + i as u8).to_string();
        }
        groups.push(Group { name, counts });
    }
    if let [rest @ .., last] = groups.as_slice() {
        let sum = |f: fn(&Counts) -> u64| rest.iter().map(|g| f(&g.counts)).sum::<u64>();
        let is_total = ["total", "totals", "sum", "all", "overall"].contains(&last.name.to_lowercase().as_str());
        if is_total && rest.len() > 1 && sum(|c| c.n) == last.counts.n && sum(|c| c.c) == last.counts.c {
            notes.push(format!("The line \"{}\" is the sum of the others, so it was not used.", last.name));
            groups.pop();
        }
    }
    if groups.len() < 2 {
        return Err("groups: there is only one group. Give the control and at least one variant: control 10000 200; B 10000 250".into());
    }
    if groups.len() > MAX_VARIANTS + 1 {
        return Err(format!("groups: there are {} groups. At most {} are possible: one control and {MAX_VARIANTS} variants.", groups.len(), MAX_VARIANTS + 1));
    }
    for (i, g) in groups.iter().enumerate() {
        if groups[..i].iter().any(|o| o.name.to_lowercase() == g.name.to_lowercase()) {
            return Err(format!("groups: the name \"{}\" is used twice. Give every group its own name, or add up the counts of one group.", shorten(&g.name)));
        }
    }
    Ok(groups)
}
