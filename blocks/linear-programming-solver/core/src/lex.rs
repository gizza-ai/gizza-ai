//! Splits the typed text into tokens.
use crate::number::{number, short};
use crate::simplex::Relation;
use num_rational::BigRational as Q;

#[derive(Clone, PartialEq, Debug)]
pub enum Kind {
    Number(Q, String),
    Name(String),
    /// + - * / ( )
    Sign(char),
    /// The flag marks < and >.
    Relation(Relation, bool),
    Comma,
    Colon,
    /// A line break, a semicolon or "subject to".
    End,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: Kind,
    /// No space stands before it.
    pub tight: bool,
    pub start: usize,
    pub end: usize,
}

impl Token {
    pub fn is_sign(&self, c: char) -> bool {
        self.kind == Kind::Sign(c)
    }

    pub fn name(&self) -> Option<&str> {
        match &self.kind {
            Kind::Name(n) => Some(n),
            _ => None,
        }
    }

    /// The name in small letters, for keywords.
    pub fn word(&self) -> Option<String> {
        self.name().map(str::to_lowercase)
    }
}

pub struct Lexed {
    pub text: Vec<char>,
    pub tokens: Vec<Token>,
    pub scientific: Option<String>,
}

const MAX_NAME_CHARS: usize = 30;

/// Replace typographic signs and simple LaTeX with plain ones.
pub fn normalize(input: &str) -> String {
    let mut out = String::new();
    for ch in input.chars() {
        match ch {
            '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' | '\u{fe63}' | '\u{ff0d}' => out.push('-'),
            '⁄' | '∕' | '÷' => out.push('/'),
            '×' | '·' | '⋅' | '∙' => out.push('*'),
            '₀'..='₉' => out.push(char::from(b'0' + (ch as u32 - '₀' as u32) as u8)),
            '≤' | '⩽' | '≦' => out.push_str("<="),
            '≥' | '⩾' | '≧' => out.push_str(">="),
            '\u{feff}' | '\u{200b}' | '\u{2061}' | '\u{2062}' => {}
            '\r' => out.push('\n'),
            _ => out.push(ch),
        }
    }
    if out.contains('\\') {
        for (from, to) in [("\\leq", "<="), ("\\geq", ">="), ("\\le", "<="), ("\\ge", ">="), ("\\cdot", "*"), ("\\times", "*"), ("\\neq", "≠")] {
            out = out.replace(from, to);
        }
        // Line breaks that arrived as \\ or as the two characters \ and n.
        out = out.replace("\\\\", "\n").replace("\\n", "\n");
    }
    out
}

/// "s.t." or "s.t" at this place: its length.
fn subject_to(c: &[char]) -> Option<usize> {
    let small = |i: usize| c.get(i).map(char::to_ascii_lowercase);
    if (small(0), small(1), small(2)) != (Some('s'), Some('.'), Some('t')) {
        return None;
    }
    let length = if small(3) == Some('.') { 4 } else { 3 };
    (!c.get(length).is_some_and(|c| c.is_alphanumeric())).then_some(length)
}

pub fn lex(text: &str) -> Result<Lexed, String> {
    let c: Vec<char> = text.chars().collect();
    let mut tokens: Vec<Token> = vec![];
    let mut scientific = None;
    let digit = |i: usize| c.get(i).is_some_and(char::is_ascii_digit);
    let (mut i, mut tight) = (0, false);
    while i < c.len() {
        let start = i;
        let around = || short(&c[start.saturating_sub(8)..(start + 9).min(c.len())].iter().collect::<String>().replace('\n', " "));
        let kind = match c[i] {
            '\n' | ';' => {
                i += 1;
                Kind::End
            }
            ch if ch.is_whitespace() => {
                i += 1;
                tight = false;
                continue;
            }
            ch if ch.is_ascii_digit() || (ch == '.' && digit(i + 1)) => {
                while digit(i) {
                    i += 1;
                }
                if c.get(i) == Some(&'.') {
                    i += 1;
                    while digit(i) {
                        i += 1;
                    }
                }
                if matches!(c.get(i), Some('e' | 'E')) {
                    let sign = usize::from(matches!(c.get(i + 1), Some('+' | '-')));
                    if digit(i + 1 + sign) {
                        i += 1 + sign;
                        while digit(i) {
                            i += 1;
                        }
                        scientific = scientific.or(Some(c[start..i].iter().take(30).collect()));
                    }
                }
                let t: String = c[start..i].iter().collect();
                if c.get(i) == Some(&',') && digit(i + 1) {
                    return Err(format!("The comma in \"{}\" could be a decimal comma, a thousands separator or the end of a constraint. Write 1.5 or 1500 without a comma, and put a semicolon between constraints.", around()));
                }
                Kind::Number(number(&t)?, t)
            }
            ch if ch.is_alphabetic() => {
                if let Some(length) = subject_to(&c[i..]) {
                    i += length;
                    Kind::End
                } else {
                    let mut name = String::new();
                    while let Some(&ch) = c.get(i) {
                        // x_{12} is x_12.
                        if ch == '{' && name.ends_with('_') {
                            let inner: String = c[i + 1..].iter().take_while(|c| c.is_alphanumeric()).collect();
                            let length = inner.chars().count();
                            if length > 0 && c.get(i + 1 + length) == Some(&'}') {
                                name += &inner;
                                i += length + 2;
                                continue;
                            }
                        }
                        if !(ch.is_alphabetic() || ch.is_ascii_digit() || ch == '_' || ('\u{300}'..='\u{36f}').contains(&ch)) {
                            break;
                        }
                        name.push(ch);
                        i += 1;
                    }
                    if name.chars().count() > MAX_NAME_CHARS {
                        return Err(format!("The name \"{}\" is longer than {MAX_NAME_CHARS} characters.", short(&name)));
                    }
                    Kind::Name(name)
                }
            }
            ch @ ('+' | '-' | '*' | '/' | '(' | ')') => {
                i += 1;
                Kind::Sign(ch)
            }
            '<' | '>' | '=' => {
                // "< =" is accepted too, but not "= -" or "=\n".
                let mut signs = String::new();
                while let Some(&ch) = c.get(i) {
                    if !matches!(ch, '<' | '>' | '=') {
                        if !(ch == ' ' && matches!(c.get(i + 1), Some('<' | '>' | '='))) {
                            break;
                        }
                    } else {
                        signs.push(ch);
                    }
                    i += 1;
                }
                let (relation, strict) = match signs.as_str() {
                    "<=" | "=<" => (Relation::Le, false),
                    ">=" | "=>" => (Relation::Ge, false),
                    "<" => (Relation::Le, true),
                    ">" => (Relation::Ge, true),
                    "=" | "==" => (Relation::Eq, false),
                    _ => return Err(format!("\"{}\" is not a relation. Use <=, >= or =.", short(&signs))),
                };
                Kind::Relation(relation, strict)
            }
            ',' => {
                i += 1;
                Kind::Comma
            }
            ':' => {
                i += 1;
                Kind::Colon
            }
            '≠' | '!' => return Err("\"Not equal\" cannot be used in a linear program. Use <=, >= or =.".into()),
            '^' | '²' | '³' => return Err(format!("There is a power in \"{}\". A linear program has no powers. Write x2 for a variable with that name, and 10^3 as 1000.", around())),
            '|' => return Err("Absolute values are not linear. Write |x| <= 3 as -3 <= x <= 3.".into()),
            '[' | ']' | '{' | '}' => return Err("Use round brackets ( ), and write constraints as text such as x + 2y <= 14, not as a matrix.".into()),
            '∈' => return Err("Sets such as x ∈ R are not supported. Write \"x free\" for a variable that can be negative. Whole-number variables are not supported.".into()),
            '%' | '$' | '€' | '£' => return Err(format!("\"{}\" in \"{}\" is not supported. Write plain numbers, such as 0.1 for 10%.", c[i], around())),
            '.' | '…' => return Err("A point must be part of a number, such as 0.5. Write a product as 2*x, and write out lists such as x1, x2, x3 >= 0 without dots.".into()),
            '\\' => return Err("This LaTeX command is not supported. Write plain text such as max 3x + 5y; x + 2y <= 14.".into()),
            ch => return Err(format!("\"{}\" is not supported. Use names, numbers, + - * / ( ) and <=, >= or =.", ch.escape_debug())),
        };
        tokens.push(Token { kind, tight, start, end: i });
        tight = true;
    }
    Ok(Lexed { text: c, tokens, scientific })
}
