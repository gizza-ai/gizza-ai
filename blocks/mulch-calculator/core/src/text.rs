//! Splits a typed value into numbers, words and signs, and reads the numbers.
use gizza_ai_number_text::{plain, read, shorten};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};

pub type Q = BigRational;

/// Of one number, so that fractions stay small.
const MAX_DIGITS: usize = 20;

pub fn q(numerator: i64, denominator: i64) -> Q {
    Q::new(numerator.into(), denominator.into())
}

pub fn float(v: &Q) -> f64 {
    v.to_f64().unwrap_or(f64::NAN)
}

/// For a number in a message: no noise, no zeros at the end.
pub fn short(v: &Q) -> String {
    plain(float(v), 10)
}

/// A number whose unit is not known yet.
#[derive(Clone, Debug)]
pub struct Number {
    raw: String,
    value: Q,
    /// The second reading of 1,500 and 1.500.
    other: Option<Q>,
    has_comma: bool,
}

#[derive(Clone, Debug)]
pub enum Token {
    Number(Number),
    /// Letters, with a 2 or 3 directly behind them: `ft`, `m2`. Also `'` and `"`.
    Word(String),
    Sign(char),
}

/// What is possible for a value, in SI units.
pub struct Range {
    pub min: Q,
    pub max: Q,
    pub text: &'static str,
}

impl Range {
    fn holds(&self, v: &Q) -> bool {
        *v >= self.min && *v <= self.max
    }

    pub fn check(&self, v: &Q) -> Result<(), String> {
        if self.holds(v) { Ok(()) } else { Err(format!("is out of range: {}. Check the unit", self.text)) }
    }
}

impl Number {
    /// The value in the unit that has this factor. Says how 1,500 and 3,5 were read, or refuses.
    pub fn resolve(&self, factor: &Q, is_us: bool, range: &Range, notes: &mut Vec<String>) -> Result<Q, String> {
        let (raw, value) = (&self.raw, &self.value);
        let Some(other) = &self.other else {
            if self.has_comma {
                notes.push(format!("{raw} was read as {}, with a decimal comma.", short(value)));
            }
            return Ok(value.clone());
        };
        let (fits, other_fits) = (range.holds(&(value * factor)), range.holds(&(other * factor)));
        if !self.has_comma {
            if other_fits {
                notes.push(format!("{raw} was read as {}, with a decimal point. For the larger number write {}.", short(value), short(other)));
            }
            return Ok(value.clone());
        }
        if fits && (is_us || !other_fits) {
            notes.push(format!("{raw} was read as {}, with a thousands comma.", short(value)));
            return Ok(value.clone());
        }
        if other_fits && !fits && !is_us {
            notes.push(format!("{raw} was read as {}, with a decimal comma, because {} is not possible here.", short(other), short(value)));
            return Ok(other.clone());
        }
        // 1,125 could be 1125 or 1.125, and both can be written without a doubt.
        Err(format!("has \"{raw}\", which could be {} or {}. Write one of these, without a comma", short(value), short(other)))
    }
}

fn exact(plain: &str) -> Result<Q, String> {
    let (whole, fraction) = plain.split_once('.').unwrap_or((plain, ""));
    let digits: BigInt = format!("{whole}{fraction}").parse().map_err(|_| "has a number that cannot be read".to_string())?;
    Ok(Q::new(digits, BigInt::from(10).pow(fraction.len() as u32)))
}

fn number(raw: &str) -> Result<Number, String> {
    if raw.len() > MAX_DIGITS {
        return Err(format!("has a number of more than {MAX_DIGITS} digits"));
    }
    let n = read(raw).map_err(|_| format!("has \"{raw}\", which cannot be read as one number. Write it without thousands separators"))?;
    let has_comma = raw.matches(',').count() == 1 && !raw.contains('.');
    if has_comma && n.alternative.is_none() {
        let (whole, fraction) = raw.split_once(',').unwrap_or((raw, ""));
        if whole.is_empty() || fraction.len() > 2 && whole != "0" {
            return Err(format!("has \"{raw}\", with a comma in an unusual place. Write it with a decimal point or without separators"));
        }
    }
    let other = n.alternative.as_deref().map(exact).transpose()?;
    Ok(Number { raw: raw.to_string(), value: exact(&n.plain)?, other, has_comma })
}

fn fraction(above: &str, below: &str) -> Result<Q, String> {
    let part = |s: &str| s.parse::<i64>().ok().filter(|_| s.len() <= 3);
    match (part(above), part(below)) {
        (Some(a), Some(b)) if 0 < a && a < b && b <= 64 => Ok(q(a, b)),
        _ => Err(format!("has the fraction {}/{}, which cannot be read. Write fractions like 1/2 or 2 1/2, with at most 64 below the line, or decimals like 2.5", shorten(above, 10), shorten(below, 10))),
    }
}

/// Lower case, with one spelling for signs that have several. Line breaks become semicolons.
pub fn clean(text: &str) -> String {
    let mut s = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        // 10² must not become 102.
        let after_letter = s.ends_with(|c: char| c.is_ascii_lowercase());
        match c {
            '½' => s.push_str(" 1/2"),
            '¼' => s.push_str(" 1/4"),
            '¾' => s.push_str(" 3/4"),
            '⅓' => s.push_str(" 1/3"),
            '⅔' => s.push_str(" 2/3"),
            '⅛' => s.push_str(" 1/8"),
            '⅜' => s.push_str(" 3/8"),
            '⅝' => s.push_str(" 5/8"),
            '⅞' => s.push_str(" 7/8"),
            '²' if after_letter => s.push('2'),
            '³' if after_letter => s.push('3'),
            '′' | '’' | '‘' | '´' | '`' => s.push('\''),
            '″' | '“' | '”' => s.push('"'),
            '×' | '✕' | '✖' => s.push('*'),
            '\u{2212}' | '\u{2013}' | '\u{2014}' | '\u{2010}' | '\u{2011}' => s.push('-'),
            '⁄' => s.push('/'),
            '≈' => s.push('~'),
            'ø' | '⌀' => s.push_str(" diameter "),
            '\n' => s.push(';'),
            // They come along when text is copied.
            '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' => {}
            c if c.is_whitespace() => s.push(' '),
            c => s.push(c),
        }
    }
    s.replace("''", "\"").replace("m^2", "m2").replace("m^3", "m3").replace("ft^2", "ft2").replace("ft^3", "ft3").replace("yd^2", "yd2").replace("yd^3", "yd3")
}

/// Takes off what is harmless around a value: quotes, one mark at the end, the name of the
/// field with a colon, and "about", which gets a note.
pub fn unwrap<'a>(text: &'a str, names: &[&str], notes: &mut Vec<String>) -> &'a str {
    let mut t = text.trim();
    for mark in ['"', '\''] {
        if let Some(inner) = t.strip_prefix(mark) {
            t = inner.strip_suffix(mark).unwrap_or(inner).trim();
        }
    }
    t = t.strip_suffix(['.', ',', '?']).unwrap_or(t).trim_end();
    if let Some((name, rest)) = t.split_once(':') {
        if names.contains(&name.trim()) {
            t = rest.trim_start();
        }
    }
    for word in ["approximately", "approx.", "approx", "about", "around", "roughly", "ca.", "~"] {
        let rest = t.strip_prefix(word).filter(|r| word == "~" || r.starts_with(|c: char| c == ' ' || c.is_ascii_digit()));
        if let Some(rest) = rest {
            notes.push(format!("\"{word}\" was left out: the result is for exactly {}.", shorten(rest.trim(), 40)));
            return rest.trim_start();
        }
    }
    t
}

fn take(text: &str, wanted: impl Fn(char) -> bool) -> (&str, &str) {
    text.split_at(text.find(|c| !wanted(c)).unwrap_or(text.len()))
}

/// Digits with points and commas between them, but not one at the end.
fn take_digits(text: &str) -> (&str, &str) {
    let (run, _) = take(text, |c| c.is_ascii_digit() || matches!(c, '.' | ','));
    text.split_at(run.trim_end_matches(['.', ',']).len())
}

fn starts_with_digit(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_digit())
}

/// `1/2` at the start of the text, and the rest.
fn take_fraction(text: &str) -> Option<(&str, &str, &str)> {
    let (above, rest) = take(text, |c| c.is_ascii_digit());
    let (below, rest) = take(rest.strip_prefix('/')?, |c| c.is_ascii_digit());
    (!above.is_empty() && !below.is_empty()).then_some((above, below, rest))
}

/// The errors complete `"text" ...`.
pub fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if c.is_ascii_digit() || c == '.' && starts_with_digit(&rest[1..]) {
            if let Some((a, b, after)) = take_fraction(rest) {
                out.push(Token::Number(Number { raw: format!("{a}/{b}"), value: fraction(a, b)?, other: None, has_comma: false }));
                rest = after;
                continue;
            }
            let (digits, after) = take_digits(rest);
            rest = after;
            let mut n = number(digits)?;
            // 2 1/2 and 2-1/2
            let second = after.strip_prefix('-').unwrap_or(after).trim_start();
            if second.len() < after.len() {
                if let Some((a, b, after)) = take_fraction(second) {
                    if digits.contains(['.', ',']) {
                        return Err(format!("has \"{digits} {a}/{b}\". Write a whole number before a fraction, or decimals like 2.5"));
                    }
                    n.value += fraction(a, b)?;
                    n.raw = format!("{digits} {a}/{b}");
                    rest = after;
                }
            }
            out.push(Token::Number(n));
            // 3-inch
            if rest.starts_with('-') && rest[1..].starts_with(|c: char| c.is_ascii_alphabetic()) {
                rest = &rest[1..];
            }
        } else if c.is_alphabetic() {
            let (word, mut after) = take(rest, char::is_alphabetic);
            let mut word = word.to_string();
            let is_times = word.ends_with('x');
            if !is_times && after.starts_with(['2', '3']) && !starts_with_digit(&after[1..]) {
                word.push_str(&after[..1]);
                after = &after[1..];
            }
            // ft. and sq.ft, but not ft.5
            if let Some(dot) = after.strip_prefix('.') {
                if starts_with_digit(dot) {
                    return Err(format!("has a point between \"{}\" and a number. Put a space there, or a 0 before the point", shorten(&word, 20)));
                }
                after = dot;
            }
            rest = after;
            match word.strip_suffix('x') {
                // 10ftx20ft
                Some(unit) if unit.is_empty() || crate::units::length(unit).is_some() => {
                    if !unit.is_empty() {
                        out.push(Token::Word(unit.to_string()));
                    }
                    out.push(Token::Sign('x'));
                }
                _ if word == "by" => out.push(Token::Sign('x')),
                _ => out.push(Token::Word(word)),
            }
        } else {
            rest = &rest[c.len_utf8()..];
            match c {
                ' ' => {}
                '*' => out.push(Token::Sign('x')),
                '\'' | '"' => out.push(Token::Word(c.to_string())),
                // 12'-6" has no spaces. 12 ft - 6 ft could be a difference.
                '-' if matches!(out.last(), Some(Token::Word(w)) if w == "'" || w == "ft") && starts_with_digit(rest) && !text[..text.len() - rest.len() - 1].ends_with(' ') => {}
                c => out.push(Token::Sign(c)),
            }
        }
    }
    Ok(out)
}

/// Walks over the tokens.
pub struct Reader<'a> {
    tokens: &'a [Token],
}

impl<'a> Reader<'a> {
    pub fn new(tokens: &'a [Token]) -> Self {
        Reader { tokens }
    }

    pub fn is_done(&self) -> bool {
        self.tokens.is_empty()
    }

    pub fn word(&self) -> Option<&'a str> {
        self.word_at(0)
    }

    pub fn word_at(&self, i: usize) -> Option<&'a str> {
        match self.tokens.get(i) {
            Some(Token::Word(w)) => Some(w),
            _ => None,
        }
    }

    pub fn skip(&mut self, n: usize) {
        self.tokens = self.tokens.get(n..).unwrap_or(&[]);
    }

    pub fn take_word(&mut self, words: &[&str]) -> bool {
        let found = self.word().is_some_and(|w| words.contains(&w));
        if found {
            self.skip(1);
        }
        found
    }

    pub fn take_sign(&mut self, signs: &[char]) -> bool {
        let found = matches!(self.tokens.first(), Some(Token::Sign(c)) if signs.contains(c));
        if found {
            self.skip(1);
        }
        found
    }

    pub fn take_number(&mut self) -> Option<&'a Number> {
        match self.tokens.first() {
            Some(Token::Number(n)) => {
                self.skip(1);
                Some(n)
            }
            _ => None,
        }
    }

    pub fn has_number(&self) -> bool {
        matches!(self.tokens.first(), Some(Token::Number(_)))
    }

    /// The number, or why there is none.
    pub fn expect_number(&mut self) -> Result<&'a Number, String> {
        self.take_number().ok_or_else(|| match self.tokens.first() {
            Some(Token::Sign('-')) => "has a minus where a number should be. Negative values are not possible".into(),
            Some(_) => self.leftover().unwrap_err(),
            None => "has no number at the end".into(),
        })
    }

    /// Everything must have been read.
    pub fn leftover(&self) -> Result<(), String> {
        Err(match self.tokens.first() {
            None => return Ok(()),
            Some(Token::Number(n)) => format!("has the number {} where it does not belong. Write one value, with its unit directly behind it", shorten(&n.raw, 20)),
            Some(Token::Sign('-')) => "has a minus or a range. Write one value".into(),
            Some(Token::Sign(c)) => format!("has \"{c}\", which cannot be read here"),
            Some(Token::Word(w)) => format!("has \"{}\", which cannot be read here", shorten(w, 30)),
        })
    }
}

pub fn is_zero(n: &Number) -> bool {
    n.value.is_zero()
}
