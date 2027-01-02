//! Lists of plates: `25, 20, 2.5 kg` or `2x20, 1x10`.
use crate::field::{number, Raw};
use crate::units::{thousandths, Unit};
use gizza_ai_number_text::shorten;

pub const MAX_LIST: usize = 500;
pub const MAX_ITEMS: usize = 15;
pub const MAX_COUNT: u32 = 100;
/// The heaviest plate, in lb; for kg it is checked once the unit is known.
const MAX_PLATE: f64 = 220.0;

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub count: Option<u32>,
    pub milli: i64,
}

pub struct List {
    pub items: Vec<Item>,
    pub unit: Option<Unit>,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(String),
    Unit(Unit),
    Times,
    Comma { tight: bool },
    /// `;`, `+` or a new line
    Break(char),
}

/// `2,5` and `1,25` are also decimals, and there are plates of that weight.
fn is_plate_decimal(a: &str, b: &str) -> bool {
    matches!(a, "0" | "1" | "2" | "3" | "6" | "7" | "12" | "17" | "22") && matches!(b, "5" | "50" | "500" | "25" | "250" | "75" | "750" | "125" | "625") || a == "0"
}

fn tokens(text: &str, name: &str, pairs: bool) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = text.chars().collect();
    let digit = |i: usize| chars.get(i).is_some_and(|c| c.is_ascii_digit());
    let mut found: Vec<Token> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        i += 1;
        match c {
            '\n' => {
                // A comma or semicolon at the end of a line belongs to it.
                match found.last() {
                    Some(Token::Break(_)) => {}
                    Some(Token::Comma { .. }) => {
                        found.pop();
                        found.push(Token::Break('\n'));
                    }
                    _ => found.push(Token::Break('\n')),
                }
            }
            c if c.is_whitespace() => {}
            ';' | '+' => found.push(Token::Break(c)),
            ',' => found.push(Token::Comma { tight: start > 0 && digit(start - 1) && digit(i) }),
            '&' => found.push(Token::Comma { tight: false }),
            '×' | '*' => found.push(Token::Times),
            '#' => found.push(Token::Unit(Unit::Lb)),
            c if c.is_ascii_digit() || c == '.' => {
                while digit(i) || chars.get(i) == Some(&'.') {
                    i += 1;
                }
                found.push(Token::Number(chars[start..i].iter().collect()));
            }
            '-' => return Err(format!("{name}: \"-\" is not used here. Write every plate, separated by commas, such as 25, 20, 10.")),
            '/' | '½' | '¼' | '¾' => return Err(format!("{name}: \"{c}\" is not clear. Put commas between the plates, and write a fraction as a decimal: 2.5, not 2 1/2.")),
            c if c.is_alphabetic() => {
                while chars.get(i).is_some_and(|c| c.is_alphabetic()) {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect::<String>().to_lowercase();
                if let Some(unit) = Unit::read(&word) {
                    found.push(Token::Unit(unit));
                    // "45 lbs."
                    if chars.get(i) == Some(&'.') && !digit(i + 1) {
                        i += 1;
                    }
                } else if let Some(unit) = word.strip_suffix('x').and_then(Unit::read) {
                    found.extend([Token::Unit(unit), Token::Times]);
                } else {
                    match word.as_str() {
                        "x" => found.push(Token::Times),
                        "and" => {
                            if !matches!(found.last(), Some(Token::Comma { .. })) {
                                found.push(Token::Comma { tight: false });
                            }
                        }
                        "pair" | "pairs" if pairs => found.push(Token::Times),
                        "of" if pairs && found.last() == Some(&Token::Times) => {}
                        _ if pairs => return Err(format!("{name}: \"{}\" is not understood. Write the sizes, such as 25, 20, 10 kg, or the number of pairs of each size, such as 2x20, 1x10 kg.", shorten(&word, 20))),
                        _ => return Err(format!("{name}: \"{}\" is not understood. Write only the plates on one side, such as 25, 10, 2.5 kg or 2x20, 1x10 kg.", shorten(&word, 20))),
                    }
                }
            }
            c => return Err(format!("{name}: \"{c}\" is not understood. Put commas between the plates, such as 25, 20, 10 kg.")),
        }
    }
    Ok(found)
}

/// Joins `2,5` to one number where that is the only sensible reading, and refuses it where it is not.
fn decide_commas(tokens: Vec<Token>, name: &str, notes: &mut Vec<String>) -> Result<Vec<Token>, String> {
    let breaks = tokens.iter().any(|t| matches!(t, Token::Break(_)));
    let spaces = tokens.windows(2).any(|w| matches!(w, [Token::Number(_) | Token::Unit(_), Token::Number(_)]));
    // 20;2 and 10;1 on two lines is a table with sizes and pairs, not four plates.
    let kind = tokens.iter().find(|t| matches!(t, Token::Break(_)));
    if (breaks && spaces) || tokens.iter().any(|t| matches!(t, Token::Break(_)) && Some(t) != kind) {
        return Err(one_kind(name));
    }
    let mut decimal: Vec<usize> = Vec::new();
    let mut separators = 0;
    for (i, token) in tokens.iter().enumerate() {
        let Token::Comma { tight } = token else { continue };
        match (i.checked_sub(1).and_then(|p| tokens.get(p)), tokens.get(i + 1)) {
            (Some(Token::Number(a)), Some(Token::Number(b))) if *tight && is_plate_decimal(a, b) => decimal.push(i),
            _ => separators += 1,
        }
    }
    if let Some(&first) = decimal.first() {
        let (Token::Number(a), Token::Number(b)) = (&tokens[first - 1], &tokens[first + 1]) else { return Ok(tokens) };
        if separators > 0 || !(breaks || spaces) || decimal.windows(2).any(|w| w[1] - w[0] < 3) {
            return Err(format!("{name}: \"{a},{b}\" can mean one plate of {a}.{b} or the two plates {a} and {b}. Write {a}.{b}, or put a space after the comma: {a}, {b}."));
        }
        let mut joined: Vec<Token> = Vec::new();
        let mut rest = tokens.into_iter().enumerate();
        while let Some((i, token)) = rest.next() {
            if decimal.contains(&i) {
                if let (Some(Token::Number(a)), Some((_, Token::Number(b)))) = (joined.last_mut(), rest.next()) {
                    notes.push(format!("\"{a},{b}\" was read as {a}.{b}, with a decimal comma."));
                    *a = format!("{a}.{b}");
                }
            } else {
                joined.push(token);
            }
        }
        return Ok(joined);
    }
    if separators > 0 && (breaks || spaces) {
        return Err(one_kind(name));
    }
    Ok(tokens)
}

fn one_kind(name: &str) -> String {
    format!("{name}: use one kind of separator. Put commas between all plates, such as 25, 20, 10, and write the number in front with an x, such as 2x20.")
}

fn is_whole(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit())
}

/// `pairs`: the list is what there is at hand, otherwise what is on one side.
pub fn read(text: &str, name: &str, pairs: bool, notes: &mut Vec<String>) -> Result<List, String> {
    if text.chars().count() > MAX_LIST {
        return Err(format!("{name}: the list is longer than {MAX_LIST} characters. Write each size once, such as 2x20, 1x10."));
    }
    let tokens = decide_commas(tokens(&text.replace("\r\n", "\n").replace('\r', "\n"), name, pairs)?, name, notes)?;
    let separated = tokens.iter().any(|t| matches!(t, Token::Comma { .. } | Token::Break(_)));
    let size_first = size_first(&tokens, name)?;
    let mut units: Vec<Unit> = Vec::new();
    let mut items: Vec<Item> = Vec::new();
    for part in tokens.split(|t| matches!(t, Token::Comma { .. } | Token::Break(_))) {
        if part.is_empty() {
            return Err(format!("{name}: there is nothing between two separators, or at the beginning or end. Write for example 25, 20, 10 kg."));
        }
        let mut rest = part;
        while !rest.is_empty() {
            let (count, size, unit, used) = one(rest, size_first, name)?;
            let count = count.map(|c| count_of(&c, name)).transpose()?;
            let milli = number(&size, MAX_PLATE, notes).map_err(|e| format!("{name}: {e}"))?;
            if let (None, Some(u), Some(n)) = (size_first, unit, count) {
                if i64::from(n) * 1000 > i64::from(milli) {
                    let (size, u) = (thousandths(milli), u.name());
                    notes.push(format!("{n}x{size} {u} was read as {n} times {size} {u}. For {size} of {n} {u} write {size}x{n} {u}."));
                }
            }
            units.extend(unit);
            items.push(Item { count, milli });
            rest = &rest[used..];
        }
    }
    if items.len() > MAX_ITEMS {
        return Err(format!("{name}: there are {} entries. Write at most {MAX_ITEMS}, and equal plates as one entry, such as 2x20.", items.len()));
    }
    // 2 20 could be 2 x 20, and 2 5 could be 2.5.
    if !separated && items.iter().all(|i| i.count.is_none()) && items.windows(2).any(|w| w[0].milli < w[1].milli) {
        return Err(format!("{name}: \"{}\" is not clear without commas. Write 25, 20, 10 for three plates, or 2x20 for two of 20.", shorten(text, 30)));
    }
    if units.windows(2).any(|w| w[0] != w[1]) {
        return Err(format!("{name}: there are plates in kg and in lb. Write all of them in one unit (1 kg is 2.205 lb, 1 lb is 0.454 kg)."));
    }
    Ok(List { items, unit: units.first().copied() })
}

type Read = (Option<String>, String, Option<Unit>, usize);

/// Whether the list has `20x2` for two plates of 20. 2.5 cannot be a count, so an entry with such a
/// size settles it for all. None: no entry does.
fn size_first(tokens: &[Token], name: &str) -> Result<Option<bool>, String> {
    use Token::{Number as N, Times as X, Unit as U};
    let mut found = None;
    for i in 0..tokens.len() {
        let here = match &tokens[i..] {
            [N(_), U(_), X, N(_), ..] => true,
            [N(a), X, N(b), ..] if is_whole(a) != is_whole(b) => is_whole(b),
            _ => continue,
        };
        if found.is_some_and(|f| f != here) {
            return Err(format!("{name}: in one entry the size comes first and in another the number. Write the number first everywhere, such as 2x20, 4x2.5 kg."));
        }
        found = Some(here);
    }
    Ok(found)
}

/// The count, the size, its unit and the number of tokens used.
fn one(rest: &[Token], size_first: Option<bool>, name: &str) -> Result<Read, String> {
    use Token::{Number as N, Times as X, Unit as U};
    match rest {
        [N(_), U(_), X, N(_), U(_), ..] | [N(_), X, N(_), X, ..] | [N(_), X, N(_), U(_), X, ..] => Err(format!("{name}: write one number and one size in each place, such as 2x20, 1x10 kg.")),
        [N(size), U(unit), X, N(count), ..] => Ok((Some(count.clone()), size.clone(), Some(*unit), 4)),
        [N(a), X, N(b), rest @ ..] => {
            let unit = if let [U(unit), ..] = rest { Some(*unit) } else { None };
            let value = |t: &str| t.parse::<f64>().unwrap_or(0.0);
            if size_first.is_none() && unit.is_none() && value(a) > value(b) {
                return Err(format!("{name}: \"{a}x{b}\" is not clear. For {b} plates of {a} write {b}x{a}. For {a} plates of {b} write {a}x{b} kg or {a}x{b} lb."));
            }
            if size_first == Some(true) && unit.is_some() {
                return Err(format!("{name}: \"{a}x{b}\" with a unit behind it is not clear, because the other entries begin with the size. Write the number first everywhere, such as 2x20, 4x2.5 kg."));
            }
            let (count, size) = if size_first == Some(true) { (b, a) } else { (a, b) };
            Ok((Some(count.clone()), size.clone(), unit, if unit.is_some() { 4 } else { 3 }))
        }
        [N(size), U(unit), ..] => Ok((None, size.clone(), Some(*unit), 2)),
        [N(size), ..] => Ok((None, size.clone(), None, 1)),
        _ => Err(format!("{name}: a number is missing. Write for example 25, 20, 10 kg or 2x20, 1x10 kg.")),
    }
}

fn count_of(text: &str, name: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(0) => Err(format!("{name}: leave out a size that you have none of, instead of writing 0.")),
        Ok(n @ 1..=MAX_COUNT) if is_whole(text) && !text.starts_with('0') => Ok(n),
        _ => Err(format!("{name}: \"{}\" is not a number of plates. Write a whole number from 1 to {MAX_COUNT} in front of the size, such as 2x20.", shorten(text, 12))),
    }
}

/// The set at hand: every size once, and pairs for all sizes or for none.
pub fn check_set(list: &List, name: &str) -> Result<(), String> {
    let with = list.items.iter().filter(|i| i.count.is_some()).count();
    if with != 0 && with != list.items.len() {
        return Err(format!("{name}: some sizes have a number of pairs and others have not. Write it for every size, such as 2x20, 1x10, or for none."));
    }
    for (i, item) in list.items.iter().enumerate() {
        if list.items[..i].iter().any(|o| o.milli == item.milli) {
            let size = thousandths(item.milli);
            return Err(format!("{name}: {size} is in the list more than once. Write each size once; for two pairs of it write 2x{size}."));
        }
    }
    Ok(())
}

impl List {
    pub fn raw(&self) -> impl Iterator<Item = Raw> + '_ {
        self.items.iter().map(|i| Raw { milli: i.milli, unit: self.unit })
    }
}
