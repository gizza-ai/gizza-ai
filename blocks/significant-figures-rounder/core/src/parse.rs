//! Text to numbers. Anything a person could mean in two ways is an error that lists
//! the readings, or carries a note that says which reading was used.
use crate::{MAX_CHARS, MAX_EXPONENT, MAX_VALUES};

/// What a comma directly between two characters means. A comma followed by a space
/// or a line end always separates values.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Comma {
    Auto,
    Thousands,
    Decimal,
    Separator,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub negative: bool,
    /// ASCII digits from the first nonzero one on, with all written trailing zeros.
    /// Empty for zero.
    pub digits: Vec<u8>,
    /// Power of ten of the first digit.
    pub exponent: i64,
    /// Zero as entered: 0, 0.0, 0.00. Empty for other numbers.
    pub zero: String,
}

pub struct Entry {
    pub input: String,
    pub number: Number,
    pub note: Option<String>,
}

/// For messages: at most 40 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Spaces that typesetting puts inside a number: no-break, narrow, thin, figure.
fn is_group_space(c: char) -> bool {
    matches!(c, '\u{a0}' | '\u{202f}' | '\u{2009}' | '\u{2007}')
}

const HINT: &str = "Enter plain numbers such as 1234.5, -0.00456 or 6.022e23, one per line";

pub fn parse(input: &str, comma: Comma) -> Result<Vec<Entry>, String> {
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The input is longer than {MAX_CHARS} characters. Split it into parts."));
    }
    let text = input.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    // [1.5, 2.5] as copied from code.
    let text = text.strip_prefix('[').and_then(|t| t.strip_suffix(']')).unwrap_or(text);
    let tokens = split(&join_powers(text))?;
    if tokens.is_empty() {
        return Err(format!("There is no number to round. {HINT}."));
    }
    let many = tokens.len() > 1;
    let mut entries = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        read(token, comma, &mut entries).map_err(|e| {
            let position = if many { format!("Value {}: ", i + 1) } else { String::new() };
            format!("{position}\"{}\" {e}", shorten(token))
        })?;
        if entries.len() > MAX_VALUES {
            return Err(format!("There are more than {MAX_VALUES} numbers. Split the list into parts."));
        }
    }
    Ok(entries)
}

/// "1.2 x 10^3" and "1.2 × 10³" become "1.2e3", before spaces are looked at.
fn join_powers(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let skip = |mut i: usize| {
        while c.get(i).is_some_and(|c| *c == ' ' || is_group_space(*c)) {
            i += 1;
        }
        i
    };
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < c.len() {
        if matches!(c[i], 'x' | 'X' | '×' | '*' | '·' | '⋅') && ends_with_digit(&out) {
            let ten = skip(i + 1);
            if c.get(ten) == Some(&'1') && c.get(ten + 1) == Some(&'0') {
                if let Some((power, end)) = read_power(&c, ten + 2) {
                    let kept = out.trim_end_matches(|c: char| c == ' ' || is_group_space(c)).len();
                    out.truncate(kept);
                    out.push('e');
                    out += &power;
                    i = end;
                    continue;
                }
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

fn ends_with_digit(s: &str) -> bool {
    let s = s.trim_end_matches(|c: char| c == ' ' || is_group_space(c));
    s.ends_with(|c: char| c.is_ascii_digit() || c == '.')
}

/// The exponent after "10": ^3, ^-3, ^(-3), ^{-3}, **3 or superscripts.
fn read_power(c: &[char], start: usize) -> Option<(String, usize)> {
    const SUPERSCRIPTS: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹";
    let mut i = start;
    let mut power = String::new();
    let mut close = None;
    let caret = match c.get(i)? {
        '^' => {
            i += 1;
            true
        }
        '*' if c.get(i + 1) == Some(&'*') => {
            i += 2;
            true
        }
        _ => false,
    };
    if caret {
        close = match c.get(i)? {
            '(' => Some(')'),
            '{' => Some('}'),
            _ => None,
        };
        i += usize::from(close.is_some());
    }
    let sign = *c.get(i)?;
    let minus = if caret { matches!(sign, '-' | '−' | '–') } else { sign == '⁻' };
    if minus {
        power.push('-');
    }
    i += usize::from(minus || sign == if caret { '+' } else { '⁺' });
    let first = power.len();
    while let Some(d) = c.get(i).and_then(|c| match caret {
        true => c.to_digit(10),
        false => SUPERSCRIPTS.chars().position(|s| s == *c).map(|p| p as u32),
    }) {
        power += &d.to_string();
        i += 1;
    }
    if power.len() == first {
        return None;
    }
    if let Some(close) = close {
        if c.get(i) != Some(&close) {
            return None;
        }
        i += 1;
    }
    Some((power, i))
}

/// The words of a list. Splits at line ends, tabs, semicolons, spaces and commas followed by a space.
fn split(text: &str) -> Result<Vec<String>, String> {
    let mut tokens = Vec::new();
    for item in text.split(['\n', '\r', '\t', ';']) {
        let mut previous: Option<&str> = None;
        for word in item.split(|c: char| c.is_whitespace() && !is_group_space(c)) {
            let word = word.trim_matches(is_group_space);
            if word.is_empty() {
                continue;
            }
            if let Some(p) = previous {
                if could_be_one_number(p, word) {
                    let both = shorten(&format!("{p} {word}"));
                    return Err(format!("\"{both}\" could be one number with a space between groups of digits, or two numbers. For one number, remove the space. For two, put each on its own line or use a semicolon."));
                }
                if matches!(p, "-" | "+" | "−" | "–") {
                    return Err(format!("\"{p} {}\" has a space after the sign. Remove it for a signed number; to calculate, work out the result first.", shorten(word)));
                }
            }
            if previous.is_some() && matches!(word, "x" | "X" | "×" | "*" | "·") {
                return Err(format!("\"{}\" is not a number this tool can read. Write a power of ten as 1.23e-4 or 1.23 x 10^-4, with the ^; it does no other calculations.", shorten(item.trim())));
            }
            previous = Some(word);
            if word == "," {
                continue;
            }
            match word.strip_suffix(',') {
                Some(w) if !w.is_empty() => tokens.push(w.to_string()),
                _ => tokens.push(word.to_string()),
            }
        }
    }
    Ok(tokens)
}

/// "1 500", "12 345.6" or the NIST style "6.974 951 5".
fn could_be_one_number(left: &str, right: &str) -> bool {
    let left = left.trim_start_matches(['-', '+', '−', '–']);
    let digits = right.bytes().take_while(u8::is_ascii_digit).count();
    let rest = right.get(digits..).unwrap_or("");
    let tail_ok = rest.is_empty() || rest.starts_with(['.', ',', 'e', 'E']);
    if is_digits(left) {
        return left.len() <= 3 && !left.starts_with('0') && digits == 3 && tail_ok;
    }
    match left.split_once(['.', ',']) {
        Some((whole, fraction)) => {
            (whole.is_empty() || is_digits(whole))
                && is_digits(fraction)
                && fraction.len() == 3
                && (1..=3).contains(&digits)
                && (rest.is_empty() || rest.starts_with(['e', 'E', ',']))
        }
        None => false,
    }
}

/// Reads one token, which can hold several numbers joined by commas.
fn read(token: &str, comma: Comma, out: &mut Vec<Entry>) -> Result<(), String> {
    let clean = clean(token)?;
    let mut push = |number: Number, note: Option<&str>| {
        out.push(Entry { input: token.to_string(), number, note: note.map(str::to_string) })
    };
    if !clean.contains(',') {
        let number = match (comma, ungroup(&clean, '.')) {
            (Comma::Decimal, Some(whole)) if clean.matches('.').count() == 1 && is_digits(whole.trim_start_matches('-')) => {
                return Err(format!("could be {whole}, with a dot between thousands, or a decimal number, because comma is set to decimal. Write {whole} or {}.", clean.replace('.', ",")));
            }
            (Comma::Decimal, Some(whole)) if clean.matches('.').count() > 1 => plain(&whole)?,
            (_, Some(whole)) if clean.matches('.').count() > 1 => {
                return Err(format!("has more than one decimal point. If the dots separate thousands, write {whole} or set comma to decimal."));
            }
            _ => plain(&clean)?,
        };
        push(number, None);
        return Ok(());
    }

    let thousands = ungroup(&clean, ',');
    let decimal = decimal_comma(&clean);
    let pieces: Vec<&str> = clean.split(',').collect();
    let list: Result<Vec<Number>, String> = pieces.iter().map(|p| plain(p)).collect();
    let push_list = |out: &mut Vec<Entry>, list: Vec<Number>| {
        for (piece, number) in pieces.iter().zip(list) {
            out.push(Entry { input: piece.to_string(), number, note: None });
        }
    };
    match comma {
        Comma::Thousands => {
            let whole = thousands.ok_or("does not have its commas between groups of three digits, as in 1,234,567. Correct the number, or change the comma setting.")?;
            push(plain(&whole)?, None);
        }
        Comma::Decimal => {
            let number = decimal.ok_or("is not a number with a decimal comma, such as 1234,5 or 1.234,5. Correct it, or change the comma setting.")?;
            push(plain(&number)?, None);
        }
        Comma::Separator => {
            let list = list.map_err(|e| format!("was split at its commas, but one part {e}"))?;
            push_list(out, list);
        }
        Comma::Auto => match (thousands, decimal, list) {
            // 1,234,567 or 1,234.5: a decimal comma is impossible.
            (Some(whole), None, _) if western(&clean) => {
                let number = plain(&whole)?;
                push(number, Some("The commas were read as thousands separators. If this is a list, set comma to separator."));
            }
            (None, None, Ok(_)) if misplaced_commas(&pieces) => {
                return Err(format!("could be one number with a comma in the wrong place, or a list of {} numbers. For one number, remove the commas. For a list, set comma to separator or put a space after each comma.", pieces.len()));
            }
            (None, None, Ok(list)) => push_list(out, list),
            (None, Some(number), Err(_)) => push(plain(&number)?, Some("The comma was read as the decimal mark.")),
            (None, None, Err(e)) => return Err(e),
            (thousands, decimal, list) => {
                let mut readings: Vec<String> = Vec::new();
                readings.extend(thousands.map(|t| format!("{} (comma = thousands)", shorten(&t))));
                readings.extend(decimal.map(|d| format!("{} (comma = decimal)", shorten(&d))));
                if list.is_ok() {
                    readings.push(format!("{} numbers (comma = separator)", pieces.len()));
                }
                return Err(format!(
                    "could mean {}. Set comma to the one you mean, or write the number without commas.",
                    readings.join(" or ")
                ));
            }
        },
    }
    Ok(())
}

/// Removes apostrophes and typographic spaces between groups of three digits, and
/// turns typographic minus signs into "-".
fn clean(token: &str) -> Result<String, String> {
    let token = token.replace(['−', '–', '﹣', '－'], "-");
    let is_mark = |c: char| is_group_space(c) || matches!(c, '\'' | '’');
    if !token.contains(is_mark) {
        return Ok(token);
    }
    let normal: String = token.chars().map(|c| if is_mark(c) { '\'' } else { c }).collect();
    // A decimal comma can follow: 1 234,5.
    let whole_end = normal.find(['.', ',', 'e', 'E']).unwrap_or(normal.len());
    let (whole, rest) = normal.split_at(whole_end);
    match ungroup(whole, '\'') {
        Some(whole) if !rest.contains('\'') => Ok(whole + rest),
        _ => Err("has spaces or apostrophes that do not separate groups of three digits. Remove them, or put each number on its own line.".into()),
    }
}

/// 1,234,567.8 or 12,34,567 (Indian) without the marks, or None if the groups are wrong.
fn ungroup(s: &str, mark: char) -> Option<String> {
    let unsigned = s.strip_prefix(['-', '+']).unwrap_or(s);
    let end = unsigned
        .find(|c: char| !(c.is_ascii_digit() || c == mark))
        .unwrap_or(unsigned.len());
    let (whole, rest) = unsigned.split_at(end);
    if rest.contains(mark) {
        return None;
    }
    let groups: Vec<&str> = whole.split(mark).collect();
    let (first, others) = groups.split_first()?;
    let (last, middle) = others.split_last()?;
    let valid = is_digits(first)
        && !first.starts_with('0')
        && is_digits(last)
        && last.len() == 3
        && middle.iter().all(|g| is_digits(g))
        && ((first.len() <= 3 && middle.iter().all(|g| g.len() == 3))
            || (first.len() <= 2 && middle.iter().all(|g| g.len() == 2)));
    let number = format!("{}{}{rest}", if s.starts_with('-') { "-" } else { "" }, groups.concat());
    (valid && plain(&number).is_ok()).then_some(number)
}

/// Groups of three, and more than one comma or a decimal point.
fn western(s: &str) -> bool {
    let groups = s.split(['.', 'e', 'E']).next().unwrap_or("").split(',');
    groups.skip(1).all(|g| g.len() == 3) && (s.matches(',').count() > 1 || s.contains('.'))
}

/// 1,234,56: whole numbers, and a later one is long enough to be a group of thousands.
fn misplaced_commas(pieces: &[&str]) -> bool {
    let Some((first, rest)) = pieces.split_first() else { return false };
    let whole = |p: &str| p.split(['.', 'e', 'E']).next().unwrap_or("").len();
    let (last, middle) = rest.split_last().unwrap_or((first, &[]));
    is_digits(first.trim_start_matches(['-', '+']))
        && middle.iter().all(|p| is_digits(p))
        && last.starts_with(|c: char| c.is_ascii_digit())
        && rest.iter().any(|p| whole(p) >= 3)
}

/// 1234,5 or 1.234,5 with a dot instead of the comma.
fn decimal_comma(s: &str) -> Option<String> {
    let (whole, fraction) = s.split_once(',')?;
    if !fraction.starts_with(|c: char| c.is_ascii_digit()) || fraction.contains(['.', ',']) {
        return None;
    }
    let whole = match whole.contains('.') {
        true => ungroup(whole, '.')?,
        false => whole.to_string(),
    };
    let number = format!("{whole}.{fraction}");
    (whole.ends_with(|c: char| c.is_ascii_digit()) && plain(&number).is_ok()).then_some(number)
}

/// Optional sign, digits with at most one dot, optional exponent.
fn plain(s: &str) -> Result<Number, String> {
    let bad = || explain(s);
    let negative = s.starts_with('-');
    let unsigned = s.strip_prefix(['-', '+']).unwrap_or(s);
    let (mantissa, power) = match unsigned.split_once(['e', 'E']) {
        Some((m, p)) => (m, Some(p)),
        None => (unsigned, None),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if !(whole.bytes().chain(fraction.bytes()).all(|b| b.is_ascii_digit()) && mantissa.len() > usize::from(mantissa.contains('.'))) {
        return Err(bad());
    }
    let shift = match power {
        None => 0,
        Some(p) => {
            let size = p.strip_prefix(['-', '+']).unwrap_or(p);
            if !is_digits(size) {
                return Err(bad());
            }
            // Too long for i64 is far out of range anyway.
            let size: i64 = size.parse().unwrap_or(i64::MAX / 4).min(i64::MAX / 4);
            if p.starts_with('-') { -size } else { size }
        }
    };
    let all: Vec<u8> = whole.bytes().chain(fraction.bytes()).collect();
    let Some(first) = all.iter().position(|d| *d != b'0') else {
        let zero = match power.is_none() && !fraction.is_empty() {
            true => format!("0.{fraction}"),
            false => "0".into(),
        };
        return Ok(Number { negative: false, digits: Vec::new(), exponent: 0, zero });
    };
    let exponent = whole.len() as i64 - 1 - first as i64 + shift;
    if exponent.abs() > MAX_EXPONENT {
        return Err(format!("is outside the supported range. Numbers must be from 1e-{MAX_EXPONENT} up to 9.99e{MAX_EXPONENT}, or the same with a minus sign."));
    }
    Ok(Number { negative, digits: all[first..].to_vec(), exponent, zero: String::new() })
}

/// Why it is not a number and what to write instead.
fn explain(s: &str) -> String {
    let has_digit = s.contains(|c: char| c.is_ascii_digit());
    let inner = s.trim_start_matches(['-', '+']);
    let lower = s.to_ascii_lowercase();
    if s.is_empty() {
        return "has nothing before or after a comma. Remove the extra comma.".into();
    }
    if !has_digit {
        return format!("is not a number. Leave out units and words. {HINT}.");
    }
    if s.contains('%') {
        return "has a percent sign. Enter only the number, without %.".into();
    }
    if s.starts_with('(') && s.ends_with(')') {
        return "is in parentheses. For a negative number, write a minus sign, as in -1234.".into();
    }
    if s.contains(['(', '±']) {
        return "includes an uncertainty. Enter only the number.".into();
    }
    if s.contains('/') {
        return "looks like a fraction or a date. Enter a decimal number, such as 0.25 for 1/4.".into();
    }
    if lower.contains(['x', '×', '*', '·', '⋅', '^']) {
        return "is not a number this tool can read. Write a power of ten as 1.23e-4 or 1.23 x 10^-4; it does no other calculations.".into();
    }
    if s.matches('.').count() > 1 {
        return "has more than one decimal point. Remove the extra one.".into();
    }
    if inner.contains(['-', '+']) && !lower.contains('e') {
        return "looks like a range or a calculation. Enter each number on its own line.".into();
    }
    format!("is not a plain number. Leave out units, currency signs and letters. {HINT}.")
}
