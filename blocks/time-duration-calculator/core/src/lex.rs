//! Cuts one line into numbers, times with colons, words and operators. Keeps the spaces
//! around operators: `9:00-17:30` is a range and `9:00 - 0:30` a subtraction.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Plus,
    /// `-`, or a dash that a word processor made of it
    Hyphen,
    /// The real minus sign, which is never a range
    Minus,
    Times,
    Divide,
    To,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// Digits with at most one point
    Number,
    /// Digits with one or more colons, perhaps with decimals at the end
    Colon,
    /// Small letters, without the points of `a.m.` and `min.`
    Word(String),
    Op(Op),
    /// Comma or semicolon
    Separator,
}

#[derive(Clone, Debug)]
pub struct Token<'a> {
    pub kind: Kind,
    pub text: &'a str,
    pub start: usize,
    pub end: usize,
    pub space_before: bool,
}

/// Number of bytes of ASCII digits at the start
fn digits(s: &str) -> usize {
    s.bytes().take_while(u8::is_ascii_digit).count()
}

fn word_length(s: &str) -> usize {
    let lower = s.to_ascii_lowercase();
    if lower.starts_with("a.m.") || lower.starts_with("p.m.") {
        return 4;
    }
    if lower.starts_with("a.m") || lower.starts_with("p.m") {
        return 3;
    }
    let letters: usize = s.chars().take_while(|c| c.is_alphabetic()).map(char::len_utf8).sum();
    let rest = &s[letters..];
    // `min.` but not `h.30`
    if rest.starts_with('.') && digits(&rest[1..]) == 0 {
        return letters + 1;
    }
    letters
}

/// `3:1O`, `1O:30`, `l:30`: letters that look like digits, typed in a number.
fn letter_for_digit(rest: &str, is_unit: fn(&str) -> bool) -> Option<String> {
    let like = |c: char| matches!(c, 'O' | 'o' | 'l' | 'I');
    let end = rest.find(|c: char| !(c.is_ascii_digit() || like(c) || matches!(c, ':' | '.'))).unwrap_or(rest.len());
    let typed = rest[..end].trim_end_matches([':', '.']);
    let letter = typed.chars().find(|&c| like(c))?;
    let after = &rest[typed.len()..];
    let word = after[..word_length(after)].to_lowercase().replace('.', "");
    let complete = if word.is_empty() { !after.starts_with('\'') } else { is_unit(&word) || matches!(word.as_str(), "am" | "pm") };
    if !typed.contains(|c: char| c.is_ascii_digit()) || !complete || typed.len() > 20 {
        return None;
    }
    let digit = if matches!(letter, 'O' | 'o') { 0 } else { 1 };
    let fixed: String = typed.chars().map(|c| match c {
        'O' | 'o' => '0',
        'l' | 'I' => '1',
        c => c,
    }).collect();
    Some(format!("\"{typed}\" has the letter {letter} where the digit {digit} should be. Write {fixed}, if that is the number you mean."))
}

/// The label in front of a colon, as in `total: 1:30` and `7:45, work: 8:30`
fn label(before: &str) -> Option<&str> {
    let text = before[before.rfind([',', ';']).map_or(0, |i| i + 1)..].trim();
    text.starts_with(char::is_alphabetic).then_some(text)
}

fn bracket(rest: &str) -> String {
    let remark = rest.find(')').map(|end| &rest[..=end]).filter(|r| !r.contains(|c: char| c.is_ascii_digit()) && r.contains(char::is_alphabetic));
    match remark {
        Some(r) => format!("\"{}\" is a remark in brackets. Leave it out.", gizza_ai_number_text::shorten(r, 30)),
        None => "brackets are not supported. Calculate the part in brackets first, or put each part on its own line.".into(),
    }
}

pub fn lex(line: &str, is_unit: fn(&str) -> bool) -> Result<Vec<Token<'_>>, String> {
    let mut out: Vec<Token> = Vec::new();
    let mut at = 0;
    let mut space = false;
    while let Some(c) = line[at..].chars().next() {
        let rest = &line[at..];
        if c.is_whitespace() {
            at += c.len_utf8();
            space = true;
            continue;
        }
        let in_word = line[..at].chars().next_back().is_some_and(char::is_alphanumeric);
        if let Some(e) = (!in_word && c.is_ascii_alphanumeric()).then(|| letter_for_digit(rest, is_unit)).flatten() {
            return Err(e);
        }
        let op = match c {
            '+' => Some(Op::Plus),
            '-' | '\u{2010}' | '\u{2011}' | '–' | '—' => Some(Op::Hyphen),
            '−' => Some(Op::Minus),
            '*' | '×' | '·' => Some(Op::Times),
            '/' | '÷' => Some(Op::Divide),
            _ => None,
        };
        let (kind, length) = if let Some(op) = op {
            (Kind::Op(op), c.len_utf8())
        } else if c == ',' || c == ';' {
            (Kind::Separator, 1)
        } else if c.is_ascii_digit() || (c == '.' && digits(&rest[1..]) > 0) {
            let mut n = digits(rest);
            let mut kind = Kind::Number;
            while rest[n..].starts_with(':') && digits(&rest[n + 1..]) > 0 {
                n += 1 + digits(&rest[n + 1..]);
                kind = Kind::Colon;
            }
            if rest[n..].starts_with('.') && digits(&rest[n + 1..]) > 0 {
                n += 1 + digits(&rest[n + 1..]);
            }
            (kind, n)
        } else if c.is_alphabetic() {
            let mut n = word_length(rest);
            let lower = |n: usize| rest[..n].to_lowercase().replace('.', "");
            // `2hx3`
            if let Some(unit) = lower(n).strip_suffix('x') {
                if is_unit(unit) && rest[..n].ends_with(['x', 'X']) {
                    n -= 1;
                }
            }
            let word = lower(n);
            match word.as_str() {
                "x" => (Kind::Op(Op::Times), n),
                "to" | "until" => (Kind::Op(Op::To), n),
                _ => (Kind::Word(word), n),
            }
        } else {
            return Err(match c {
                '(' | ')' => bracket(rest),
                ':' if label(&line[..at]).is_some() => {
                    let label = gizza_ai_number_text::shorten(label(&line[..at]).unwrap_or_default(), 30);
                    format!("\"{label}:\" is a label. Leave it out and write only the times, such as 1:30 + 2:45.")
                }
                '\'' | '"' | '′' | '″' | '’' | '”' if line[..at].ends_with(|c: char| c.is_ascii_digit()) => format!("\"{c}\" is not used for minutes or seconds here. Write 1 min 30 s or 0:01:30."),
                ':' => "there is a colon without digits on both sides. Write 0:30, 1:30 or 1:30:00.".into(),
                '=' if line[..at].trim().is_empty() => "leave out the \"=\" at the start. Write only the calculation, such as 1:30 + 2:45.".into(),
                '=' => "leave out the \"=\" and what follows it. Calculate one thing at a time: all lines are added up.".into(),
                _ => format!("\"{c}\" cannot be used here. Write times such as 1:30, 2h 15m or 9:15 PM with +, -, × or ÷ between them."),
            });
        };
        if length > 60 {
            return Err(format!("\"{}\" is too long for a time or a word. Write times such as 1:30, 2h 15m or 9:15 PM.", gizza_ai_number_text::shorten(rest, 30)));
        }
        out.push(Token { kind, text: &rest[..length], start: at, end: at + length, space_before: space });
        at += length;
        space = false;
    }
    Ok(out)
}
