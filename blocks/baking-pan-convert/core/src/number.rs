//! The number at the start of a text: `2`, `0.75`, `1,5`, `1/2`, `1 1/2`, `½`, `1½`, `1 ½`.
use gizza_ai_number_text::{plain, read};

pub const MAX_NUMBER: f64 = 1_000_000.0;

pub struct Lead {
    pub value: f64,
    /// Characters that the number takes.
    pub len: usize,
    /// The comma was read as a decimal comma.
    pub comma: bool,
    /// Digits only, so it can be a number of pans.
    pub whole: bool,
}

/// Removes what comes along when text is copied and cannot be seen.
pub fn visible(text: &str) -> String {
    let hidden = |c: char| matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    text.chars().filter(|c| !hidden(*c)).collect()
}

/// One plain sign for each of its typographic forms. Every character stays one character.
pub fn simple(c: char) -> char {
    match c {
        '\u{2044}' | '\u{2215}' => '/',
        '\u{2212}' | '\u{2010}'..='\u{2014}' => '-',
        '″' | '”' | '“' | '„' => '"',
        '’' | '‘' | '′' => '\'',
        '×' | '✕' | '✖' => 'x',
        c if c.is_whitespace() => ' ',
        c => c,
    }
}

pub fn vulgar(c: char) -> Option<f64> {
    let (a, b) = match c {
        '½' => (1, 2),
        '⅓' => (1, 3),
        '⅔' => (2, 3),
        '¼' => (1, 4),
        '¾' => (3, 4),
        '⅕' => (1, 5),
        '⅖' => (2, 5),
        '⅗' => (3, 5),
        '⅘' => (4, 5),
        '⅙' => (1, 6),
        '⅚' => (5, 6),
        '⅛' => (1, 8),
        '⅜' => (3, 8),
        '⅝' => (5, 8),
        '⅞' => (7, 8),
        _ => return None,
    };
    Some(f64::from(a) / f64::from(b))
}

pub fn starts_number(text: &[char]) -> bool {
    match text {
        ['.', d, ..] => d.is_ascii_digit(),
        [c, ..] => c.is_ascii_digit() || vulgar(*c).is_some(),
        [] => false,
    }
}

fn digits(text: &[char]) -> String {
    text.iter().take_while(|c| c.is_ascii_digit()).collect()
}

pub fn spaces(text: &[char]) -> usize {
    text.iter().take_while(|c| **c == ' ').count()
}

/// `a/b` at the start, and its length. Only fractions that kitchens use.
fn fraction(text: &[char]) -> Option<Result<(u32, u32, usize), String>> {
    let top = digits(text);
    if top.is_empty() || text.get(top.len()) != Some(&'/') {
        return None;
    }
    let bottom = digits(&text[top.len() + 1..]);
    let len = top.len() + 1 + bottom.len();
    let shown: String = text.iter().take(len.min(15)).collect();
    let parts = (top.parse::<u32>(), bottom.parse::<u32>());
    Some(match parts {
        (Ok(a), Ok(b)) if a > 0 && matches!(b, 2 | 3 | 4 | 5 | 6 | 8 | 10 | 12 | 16) && !top.starts_with('0') && text.get(len) != Some(&'/') => {
            if a > b && a >= 10 {
                Err(format!("{shown} is unclear, a space may be missing: write for example 1 1/2"))
            } else {
                Ok((a, b, len))
            }
        }
        _ => Err(format!("{shown} is not a fraction that can be read: write for example 1/2 or 0.5")),
    })
}

/// `text` has been through [`simple`]. None if it does not start with a number. An error is a
/// reason without a capital and without a full stop.
pub fn lead(text: &[char]) -> Option<Result<Lead, String>> {
    if !starts_number(text) {
        return None;
    }
    if let Some(value) = vulgar(text[0]) {
        return Some(Ok(Lead { value, len: 1, comma: false, whole: false }));
    }
    Some(from_digits(text))
}

fn from_digits(text: &[char]) -> Result<Lead, String> {
    if let Some(f) = fraction(text) {
        let (a, b, len) = f?;
        return Ok(Lead { value: f64::from(a) / f64::from(b), len, comma: false, whole: false });
    }
    let is_part = |i: usize| text[i].is_ascii_digit() || (matches!(text[i], '.' | ',') && text.get(i + 1).is_some_and(char::is_ascii_digit));
    let len = (0..text.len()).take_while(|i| is_part(*i)).count();
    let raw: String = text[..len].iter().collect();
    if len > 15 {
        return Err("the number is too long".into());
    }
    if raw.starts_with('0') && raw.chars().nth(1).is_some_and(|c| c.is_ascii_digit()) {
        return Err(format!("{raw} starts with a zero, so a decimal point may be missing"));
    }
    let number = read(&raw).map_err(|_| format!("{raw} cannot be read as one number: write for example 1.5"))?;
    if let Some(other) = &number.alternative {
        let tidy = |s: &str| plain(s.parse().unwrap_or(0.0), 15);
        return Err(format!("{raw} can mean {} or {}: write one of these", tidy(&number.plain), tidy(other)));
    }
    let comma = raw.matches(',').count() == 1 && !raw.contains('.');
    if comma {
        let (whole, decimals) = raw.split_once(',').unwrap_or((&raw, ""));
        if decimals.len() > if whole == "0" { 3 } else { 2 } {
            return Err(format!("{raw} is unclear: write it without the comma"));
        }
    }
    let value = number.to_f64()?;
    let whole = raw.bytes().all(|b| b.is_ascii_digit());
    let plain_number = Lead { value, len, comma, whole };
    // 1½, 1 ½, 1 1/2
    let gap = spaces(&text[len..]);
    let after = &text[len + gap..];
    let (extra, more) = if let Some(v) = after.first().and_then(|c| vulgar(*c)) {
        (v, 1)
    } else if let Some(f) = fraction(after).filter(|_| gap > 0) {
        let (a, b, l) = f?;
        if a >= b {
            return Err(format!("{raw} {a}/{b} is unclear: write for example 1 1/2"));
        }
        (f64::from(a) / f64::from(b), l)
    } else {
        return check(plain_number);
    };
    if !whole {
        return Err(format!("{raw} followed by a fraction is unclear: write for example 1 1/2"));
    }
    check(Lead { value: value + extra, len: len + gap + more, comma: false, whole: false })
}

fn check(found: Lead) -> Result<Lead, String> {
    if found.value <= 0.0 {
        return Err("the number must be above 0".into());
    }
    if found.value > MAX_NUMBER {
        return Err(format!("the number is above {}", plain(MAX_NUMBER, 12)));
    }
    Ok(found)
}

/// The nearest whole number, half, third, quarter or eighth, as `1 1/8`, and its value.
pub fn handy(value: f64) -> Option<(String, f64)> {
    if !(0.0..=20.0).contains(&value) {
        return None;
    }
    let mut best = (f64::INFINITY, 0u32, 1u32);
    for b in [1u32, 2, 3, 4, 8] {
        let a = (value * f64::from(b)).round();
        let off = (a / f64::from(b) - value).abs();
        if off < best.0 - 1e-9 {
            best = (off, a as u32, b);
        }
    }
    let (_, a, b) = best;
    let text = match (a / b, a % b) {
        (0, 0) => return None,
        (w, 0) => w.to_string(),
        (0, r) => format!("{r}/{b}"),
        (w, r) => format!("{w} {r}/{b}"),
    };
    Some((text, f64::from(a) / f64::from(b)))
}

/// Rounded to `digits`, without the noise of the calculation deciding a half.
pub fn show(value: f64, digits: usize) -> String {
    plain(plain(value, 12).parse().unwrap_or(value), digits)
}
