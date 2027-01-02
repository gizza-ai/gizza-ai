//! Text of the amounts to numbers, words and breaks.
use gizza_ai_number_text as text;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Number { value: f64, shown: String },
    Word(String),
    /// A comma, "and", "&" or a plus between substances.
    Break,
}

fn superscript(c: char) -> Option<char> {
    Some(match c {
        '⁰' | '⁴'..='⁹' => char::from_digit(c as u32 - '⁰' as u32, 10)?,
        '¹' => '1',
        '²' => '2',
        '³' => '3',
        '⁺' => '+',
        '⁻' => '-',
        _ => return None,
    })
}

pub const MINUS: [char; 4] = ['-', '−', '–', '‐'];

/// Typeset between thousands, and never between two numbers.
const THIN_SPACES: [char; 3] = ['\u{2009}', '\u{202f}', '\u{2007}'];

/// Characters that end a word. Brackets, dots and signs belong to formulas.
fn ends_word(c: char) -> bool {
    c.is_whitespace() || matches!(c, ',' | ':' | '=' | '|' | '&' | '@' | '×')
}

pub fn tokens(line: &str, notes: &mut Vec<String>) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = line.chars().filter(|c| !matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '"')).collect();
    let mut out = Vec::new();
    let mut i = 0;
    let digit = |i: usize| chars.get(i).is_some_and(|c| c.is_ascii_digit());
    while i < chars.len() {
        let c = chars[i];
        let after_space = i == 0 || chars[i - 1].is_whitespace();
        if c.is_whitespace() || matches!(c, ':' | '=' | '|' | '@' | '×') {
            i += 1;
        } else if matches!(c, ',' | '&') || (c == '+' && after_space && !digit(i + 1)) {
            out.push(Token::Break);
            i += 1;
        } else if c == '(' && (digit(i + 1) || chars.get(i + 1) == Some(&'.')) {
            i += 1; // (2 M)
        } else if digit(i) || (c == '.' && digit(i + 1)) {
            let (value, end) = number(&chars, i, notes)?;
            out.push(Token::Number { value, shown: crate::report::entered(value) });
            i = end;
        } else if (MINUS.contains(&c) || c == '+') && (digit(i + 1) || chars.get(i + 1) == Some(&'.')) {
            let rest: String = chars[i..].iter().take(20).collect();
            return Err(format!("\"{}\" starts with a sign. Amounts cannot be negative; write only the number and the unit.", rest.trim()));
        } else {
            let start = i;
            while i < chars.len() && !ends_word(chars[i]) {
                i += 1;
            }
            let mut word = &chars[start..i];
            // Brackets around a whole remark, or left over from "(2 M)"
            let count = |w: &[char], c: char| w.iter().filter(|x| **x == c).count();
            while word.last() == Some(&')') && count(word, ')') > count(word, '(') {
                word = &word[..word.len() - 1];
            }
            while word.first() == Some(&'(') && count(word, '(') > count(word, ')') {
                word = &word[1..];
            }
            let word: String = word.iter().collect();
            let word = word.trim_end_matches('.').to_string(); // end of a sentence
            let inner = word.strip_prefix('(').and_then(|w| w.strip_suffix(')')).filter(|w| w.chars().count() > 2 && w.chars().all(|c| c.is_ascii_lowercase()));
            let word = inner.map_or(word.clone(), str::to_string);
            match word.as_str() {
                "" => {}
                "and" => out.push(Token::Break),
                _ => out.push(Token::Word(word)),
            }
        }
    }
    Ok(out)
}

/// A number that starts at `start`, and where it ends. Every reading that is not the
/// literal one gets a note here, so all fields have the same rules.
pub fn number(chars: &[char], start: usize, notes: &mut Vec<String>) -> Result<(f64, usize), String> {
    let at = |i: usize| chars.get(i).copied().unwrap_or(' ');
    let digits_from = |i: usize| chars[i.min(chars.len())..].iter().take_while(|c| c.is_ascii_digit()).count();
    let first = digits_from(start);
    let mut i = start + first;
    // 1 500 is one number, but so it looks when a list number or a count is before 500.
    let can_group = (1..=3).contains(&first) && at(start) != '0';
    let (mut marks, mut spaces) = (false, false);
    loop {
        let c = at(i);
        let run = digits_from(i + 1);
        if matches!(c, '.' | ',' | '\'' | '’' | '_') && run > 0 {
            marks = true;
            i += 1 + run;
        } else if can_group && !marks && run == 3 && at(i + 4) != '-' && (c == ' ' || c == '\u{a0}' || THIN_SPACES.contains(&c)) {
            spaces |= !THIN_SPACES.contains(&c);
            i += 4;
        } else {
            break;
        }
    }
    if spaces {
        let all: String = chars[start..i].iter().collect();
        let joined: String = all.chars().filter(|c| !c.is_whitespace()).collect();
        return Err(format!("\"{}\" could be the number {} or two numbers. Write one number without a space, and leave out a number that has no unit, such as a list number.", text::shorten(&all, 40), text::shorten(&joined, 40)));
    }
    if at(i) == '.' && !chars[start..i].contains(&'.') && !at(i + 1).is_alphanumeric() {
        i += 1; // "100. g", a usual way to show three significant figures
    }
    let mut mantissa: String = chars[start..i].iter().collect();
    let mut lost_mark = None;
    let signed = |i: usize| i + (at(i) == '-' || at(i) == '+' || at(i) == '−') as usize;
    if matches!(at(i), 'e' | 'E') && digits_from(signed(i + 1)) > 0 {
        let end = signed(i + 1) + digits_from(signed(i + 1));
        mantissa.extend(chars[i..end].iter().map(|c| if *c == '−' { '-' } else { *c }));
        i = end;
    } else if let Some((power, marked, end)) = power_of_ten(chars, i) {
        mantissa.push('e');
        mantissa += &power;
        lost_mark = (!marked).then_some(power);
        i = end;
    }
    let shown: String = text::shorten(&chars[start..i].iter().collect::<String>(), 40);
    if MINUS.contains(&at(i)) && at(i + 1).is_ascii_digit() {
        let rest: String = chars[start..].iter().take_while(|c| !c.is_whitespace()).take(30).collect();
        return Err(format!("\"{rest}\" looks like a range or a lost superscript. Write one number, such as 0.001 or 1e-3."));
    }
    if at(i) == '/' && at(i + 1).is_ascii_digit() || matches!(at(i), '½' | '¼' | '¾') {
        return Err(format!("There is a fraction after {shown}. Write it as a decimal number, such as 0.5."));
    }
    let n = text::read(&mantissa)?;
    if mantissa.contains(',') || mantissa.contains('_') {
        if let Some(other) = &n.alternative {
            return Err(format!("\"{shown}\" could be {} or {other}. Write it without a thousands separator.", n.plain));
        }
    }
    let value = n.to_f64()?;
    let decimal_comma = !mantissa.contains('.') && mantissa.matches(',').count() == 1;
    let separators = mantissa.matches('.').count() > 1 || mantissa.contains(|c| matches!(c, ',' | '\'' | '’' | '_') || THIN_SPACES.contains(&c));
    if separators || lost_mark.is_some() {
        let comma = if decimal_comma { ", with a decimal comma" } else { "" };
        let power = lost_mark.map_or(String::new(), |p| format!(", with {p} as the exponent of 10"));
        notes.push(format!("\"{shown}\" was read as {}{comma}{power}.", crate::report::entered(value)));
    }
    Ok((value, i))
}

/// `x 10^-3`, `×10⁻³`, `* 10-3`: the power, whether it is marked as one by ^ or a
/// superscript, and where it ends. 10-3 has lost its mark; 103 is not taken as a power.
fn power_of_ten(chars: &[char], mut i: usize) -> Option<(String, bool, usize)> {
    let skip = |mut i: usize| {
        while chars.get(i).is_some_and(|c| c.is_whitespace()) {
            i += 1;
        }
        i
    };
    i = skip(i);
    if !matches!(chars.get(i)?, 'x' | 'X' | '×' | '*' | '·' | '⋅') {
        return None;
    }
    i = skip(i + 1);
    if chars.get(i)? != &'1' || chars.get(i + 1)? != &'0' {
        return None;
    }
    i += 2;
    let mut power = String::new();
    let marked = chars.get(i) == Some(&'^') || superscript(*chars.get(i)?).is_some();
    if superscript(*chars.get(i)?).is_some() {
        while let Some(c) = chars.get(i).copied().and_then(superscript) {
            power.push(c);
            i += 1;
        }
    } else {
        let caret = chars[i] == '^';
        i += caret as usize;
        match chars.get(i)? {
            '-' | '−' | '–' => power.push('-'),
            '+' => {}
            _ if caret => i -= 1,
            _ => return None,
        }
        i += 1;
        while chars.get(i).is_some_and(|c| c.is_ascii_digit()) {
            power.push(chars[i]);
            i += 1;
        }
    }
    power.ends_with(|c: char| c.is_ascii_digit()).then_some((power, marked, i))
}
