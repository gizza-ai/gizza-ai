//! Splits an expression into numbers, words and signs.
use crate::{MAX_LINEAR, MIN_LINEAR};
use gizza_ai_number_text::{read, shorten};

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Number(f64),
    Word(String),
    /// One of + - * / : ; , = @
    Sign(char),
}

fn digit(c: Option<&char>) -> bool {
    c.is_some_and(char::is_ascii_digit)
}

fn minus(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' | '\u{fe63}' | '\u{ff0d}')
}

fn space(c: char) -> bool {
    c != '\n' && c != '\r' && c.is_whitespace()
}

/// The end of the number that starts at `i`.
fn number_end(c: &[char], mut i: usize) -> usize {
    loop {
        while digit(c.get(i)) {
            i += 1;
        }
        match c.get(i) {
            // A space only in front of a digit, so "80 85" is refused by `read` and not two numbers.
            Some('.' | ',' | '\'' | '\u{2019}' | '_') if digit(c.get(i + 1)) => i += 1,
            Some(&s) if space(s) && digit(c.get(i + 1)) => i += 1,
            // "5." is 5
            Some('.') if c.get(i + 1) != Some(&'.') => {
                i += 1;
                break;
            }
            _ => break,
        }
    }
    if matches!(c.get(i), Some('e' | 'E')) {
        let sign = usize::from(c.get(i + 1).is_some_and(|s| *s == '+' || minus(*s)));
        if digit(c.get(i + 1 + sign)) {
            i += 1 + sign;
            while digit(c.get(i)) {
                i += 1;
            }
        }
    }
    i
}

fn number(text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let tidy: String = text.trim_end_matches('.').chars().map(|c| if minus(c) { '-' } else { c }).collect();
    let n = read(&tidy).map_err(|e| format!("{e} Put + or ; between several levels: 80 dB + 85 dB."))?;
    let v = n.to_f64()?;
    if v != 0.0 && !(MIN_LINEAR..=MAX_LINEAR).contains(&v) {
        return Err(format!("\"{}\" is outside the limits of 1e-300 to 1e300.", shorten(text, 40)));
    }
    if let Some(note) = n.note {
        notes.push(note);
    } else if text.contains(',') && !text.contains('.') && n.plain.contains('.') {
        notes.push(format!("\"{}\" was read as the decimal number {}. Put + or ; between several levels.", shorten(text, 40), shorten(&n.plain, 40)));
    } else if text.contains(space) {
        notes.push(format!("\"{}\" was read as the one number {}.", shorten(text, 40), shorten(&n.plain, 40)));
    }
    Ok(v)
}

/// Tokens and notes about how numbers were read.
pub fn tokens(text: &str) -> Result<(Vec<Token>, Vec<String>), String> {
    let hidden = |c: &char| matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let c: Vec<char> = text.trim().chars().filter(|c| !hidden(c)).collect();
    let (mut out, mut notes) = (Vec::new(), Vec::new());
    let mut i = 0;
    while let Some(&ch) = c.get(i) {
        let start = i;
        if ch.is_ascii_digit() || (ch == '.' && digit(c.get(i + 1))) {
            i = number_end(&c, i);
            out.push(Token::Number(number(&c[start..i].iter().collect::<String>(), &mut notes)?));
            continue;
        }
        if ch.is_alphabetic() || ch == '\u{2126}' {
            while c.get(i).is_some_and(|w| w.is_alphabetic() || *w == '_') {
                i += 1;
            }
            let mut word: String = c[start..i].iter().collect();
            // dB(A), dB (SPL)
            if word.eq_ignore_ascii_case("db") {
                let open = i + usize::from(c.get(i) == Some(&' '));
                if c.get(open) == Some(&'(') {
                    if let Some(n) = c[open..].iter().take(8).position(|x| *x == ')') {
                        word.extend(&c[open..=open + n]);
                        i = open + n + 1;
                    }
                }
            }
            out.push(Token::Word(word));
            continue;
        }
        i += 1;
        out.push(Token::Sign(match ch {
            '-' if c.get(i) == Some(&'>') => {
                i += 1;
                '='
            }
            m if minus(m) => '-',
            '+' | '&' => '+',
            '*' | '×' | '·' | '⋅' => '*',
            '/' | '÷' => '/',
            '=' | '→' => '=',
            ':' | ',' | ';' | '@' => ch,
            '\n' => ';',
            s if s.is_whitespace() || s == '?' => continue,
            '^' => return Err("Powers are not supported here. Write 10^-3 as 1e-3.".into()),
            '%' => return Err("A percentage is unclear here: 50% could be a ratio of 0.5 or a change of 50%. Write the ratio, such as \"ratio 0.5 power\".".into()),
            '(' | ')' => return Err("Brackets are only supported in units such as dB(SPL). Write for example 80 dB + 85 dB.".into()),
            '±' => return Err("± is not supported. Calculate the two values one after the other.".into()),
            _ => return Err(format!("The character \"{ch}\" is not understood here. Examples: 30 dBm in W; 2 V in dBu; 80 dB + 85 dB.")),
        }));
    }
    Ok((out, notes))
}
