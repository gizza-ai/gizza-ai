//! Reads the problem: two numbers with one division sign, in the forms that people use.

use crate::{MAX_CHARS, MAX_DIGITS};
use gizza_ai_number_text::{read, shorten};

pub struct Problem {
    pub dividend: Num,
    pub divisor: Num,
    pub notes: Vec<String>,
}

pub struct Num {
    pub negative: bool,
    /// Without zeros in front, at least "0".
    pub whole: String,
    /// Without zeros at the end.
    pub fraction: String,
}

impl Num {
    pub fn is_zero(&self) -> bool {
        self.whole == "0" && self.fraction.is_empty()
    }

    /// Without the sign.
    pub fn size(&self) -> String {
        if self.fraction.is_empty() { self.whole.clone() } else { format!("{}.{}", self.whole, self.fraction) }
    }

    pub fn plain(&self) -> String {
        format!("{}{}", if self.negative { "-" } else { "" }, self.size())
    }

    /// For people, with a real minus sign.
    pub fn show(&self) -> String {
        self.plain().replace('-', "−")
    }
}

const FORMS: &str = "Write the dividend first, as in 1234 / 5, 1234 ÷ 5 or 1234 : 5, or the divisor first, as in 5)1234 or 5 into 1234.";

fn is_sign(c: char) -> bool {
    matches!(c, '/' | '÷' | '∕' | '⁄' | '／' | ':' | '：' | '∶' | '|' | '｜' | '⟌')
}

/// Takes off what does not change the meaning: quotes around it, the name of the field in
/// front, `=` and one `.`, `,` or `?` at the end.
fn unwrap(text: &str) -> &str {
    let unquote = |t: &'_ str| -> usize {
        let pairs = [('"', '"'), ('\'', '\''), ('`', '`'), ('“', '”'), ('‘', '’'), ('«', '»')];
        pairs.iter().find(|(a, b)| t.len() > a.len_utf8() && t.starts_with(*a) && t.ends_with(*b)).map_or(0, |(a, _)| a.len_utf8())
    };
    let mut t = text.trim();
    for _ in 0..2 {
        let cut = unquote(t);
        t = t.get(cut..t.len() - cut).unwrap_or(t).trim();
        for name in ["problem", "division"] {
            if t.get(..name.len()).is_some_and(|s| s.eq_ignore_ascii_case(name)) {
                if let Some(rest) = t[name.len()..].trim_start().strip_prefix(':') {
                    t = rest.trim();
                }
            }
        }
    }
    t = t.strip_suffix(['.', ',', '?']).unwrap_or(t).trim_end();
    t.strip_suffix('=').unwrap_or(t).trim_end()
}

enum Sign {
    Plain,
    Colon,
    Bar,
    Into,
}

/// Dividend, divisor and the sign between them.
fn split(text: &str) -> Result<(&str, &str, Sign), String> {
    let shown = shorten(text, 60);
    let lower = text.to_ascii_lowercase(); // keeps the positions
    let words: Vec<(usize, usize, bool)> = [("divided by", false), ("into", true)]
        .into_iter()
        .flat_map(|(w, swap)| lower.match_indices(w).map(move |(i, _)| (i, w.len(), swap)).collect::<Vec<_>>())
        .filter(|(i, n, _)| {
            let space = |c: Option<char>| c.is_some_and(char::is_whitespace);
            space(text[..*i].chars().next_back()) && space(text[i + n..].chars().next())
        })
        .collect();
    let signs: Vec<(usize, char)> = text.char_indices().filter(|(_, c)| is_sign(*c)).collect();
    match (signs.as_slice(), words.as_slice()) {
        ([(i, c)], []) => {
            let (a, b) = (&text[..*i], &text[i + c.len_utf8()..]);
            Ok(match c {
                ':' | '：' | '∶' => (a, b, Sign::Colon),
                '|' | '｜' => (b, a, Sign::Bar),
                '⟌' => (b, a, Sign::Plain),
                _ => (a, b, Sign::Plain),
            })
        }
        ([], [(i, n, swap)]) => {
            let (a, b) = (&text[..*i], &text[i + n..]);
            Ok(if *swap { (b, a, Sign::Into) } else { (a, b, Sign::Plain) })
        }
        ([], []) => match text.split_once(')') {
            Some((a, b)) if !a.contains('(') && !b.contains(['(', ')']) => Ok((b, a, Sign::Plain)),
            _ if read(text).is_ok() && !inner_space(text) => Err(format!("\"{shown}\" is only one number, or two numbers without a division sign. {FORMS}")),
            _ => Err(format!("There is no division sign that this tool knows in \"{shown}\". {FORMS}")),
        },
        _ => Err(format!("\"{shown}\" has more than one division sign. Enter only two numbers, such as 1234 / 5. For fractions, as in 1/2 ÷ 3, use the fraction-calculator.")),
    }
}

/// `1 234`, but not `- 17`.
fn inner_space(text: &str) -> bool {
    let mut before = None;
    let mut space = false;
    for c in text.trim().chars() {
        if c.is_whitespace() {
            space = true;
            continue;
        }
        if space && before.is_some_and(|b: char| !is_minus(b)) {
            return true;
        }
        (before, space) = (Some(c), false);
    }
    false
}

fn is_minus(c: char) -> bool {
    matches!(c, '-' | '+' | '−' | '–' | '‐' | '‑' | '﹣' | '－')
}

struct Side {
    num: Num,
    /// What stands for the decimal point, if the text shows it.
    mark: Option<char>,
    /// The other reading of `1,234` or `1.234`.
    other: Option<String>,
    shown: String,
}

fn side(text: &str, name: &str, notes: &mut Vec<String>) -> Result<Side, String> {
    let text = text.trim();
    let text = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(text).trim();
    let shown = shorten(text, 40);
    if text.is_empty() {
        return Err(format!("The {name} is missing. {FORMS}"));
    }
    if inner_space(text) && text.chars().all(|c| c.is_ascii_digit() || c.is_whitespace() || is_minus(c) || ".,'".contains(c)) {
        return Err(format!("The {name}, \"{shown}\", has a space in it. That can be one number with thousands, a mixed number or two numbers. Write one number without spaces, as in 1234 / 5."));
    }
    let n = read(text).map_err(|_| format!("The {name}, \"{shown}\", could not be read as one number. Enter digits without units, words or other signs, such as 1234 / 5 or 12.5 / 0.25."))?;
    let count = n.plain.bytes().filter(u8::is_ascii_digit).count();
    if count > MAX_DIGITS {
        return Err(format!("The {name}, \"{shown}\", has {count} digits when written out. The limit is {MAX_DIGITS} digits, including those after the decimal point."));
    }
    let (points, commas) = (text.matches('.').count(), text.matches(',').count());
    let mark = match (points, commas) {
        _ if n.alternative.is_some() => None,
        (0, 0) => None,
        (0, 1) | (2.., 0) => Some(','),
        (1, 0) | (0, _) => Some('.'),
        _ => Some(if text.rfind(',') > text.rfind('.') { ',' } else { '.' }),
    };
    if (points, commas) == (0, 1) && mark.is_some() {
        let (a, b) = text.split_once(',').unwrap_or((text, ""));
        let whole = a.chars().filter(char::is_ascii_digit).count();
        if b.len() == 3 && whole > 3 && !a.contains('\'') {
            return Err(format!("The {name}, \"{shown}\", has its comma in an unusual place. Write the number without commas, and with a point for decimals, as in 12.5 / 0.25."));
        }
        notes.push(format!("\"{shown}\" was read as {}, with the comma as the decimal mark.", n.plain));
    }
    notes.extend(n.note);
    let negative = n.plain.starts_with('-');
    let size = n.plain.trim_start_matches('-');
    let (whole, fraction) = size.split_once('.').unwrap_or((size, ""));
    let num = Num { negative, whole: whole.to_string(), fraction: fraction.trim_end_matches('0').to_string() };
    // -0.0 has no sign.
    let num = Num { negative: negative && !num.is_zero(), ..num };
    Ok(Side { num, mark, other: n.alternative, shown })
}

pub fn problem(text: &str) -> Result<Problem, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("The problem is longer than {MAX_CHARS} characters. Enter two numbers of at most {MAX_DIGITS} digits, such as 1234 / 5."));
    }
    let text = unwrap(text);
    if text.is_empty() {
        return Err(format!("There is no division to do. {FORMS}"));
    }
    let (a, b, sign) = split(text)?;
    let mut notes = Vec::new();
    let a = side(a, "dividend", &mut notes)?;
    let b = side(b, "divisor", &mut notes)?;
    // In "1.234 / 1,5" the comma is the decimal mark, so 1.234 is hardly 1.234.
    for (unclear, clear) in [(&a, &b), (&b, &a)] {
        if let (Some(other), Some(',')) = (&unclear.other, clear.mark) {
            return Err(format!(
                "\"{}\" can be {} or {other}, and \"{}\" is written with a comma for decimals or points for thousands. Write both numbers without thousands separators, and with a point for decimals, as in 12.5 / 0.25.",
                unclear.shown, unclear.num.plain(), clear.shown
            ));
        }
    }
    let (x, y) = (a.num.show(), b.num.show());
    match sign {
        Sign::Plain => {}
        Sign::Colon => notes.push(format!("\":\" was read as a division sign, {x} ÷ {y}, not as a time or a ratio.")),
        Sign::Bar => notes.push(format!("\"|\" was read with the divisor first, {x} ÷ {y}. In some countries the dividend stands first. If you mean {y} ÷ {x}, write it with ÷ or /.")),
        Sign::Into => notes.push(format!("\"{y} into {x}\" was read as how many times {y} goes into {x}, so {x} ÷ {y}. If you mean {y} ÷ {x}, write it with ÷ or /.")),
    }
    Ok(Problem { dividend: a.num, divisor: b.num, notes })
}
