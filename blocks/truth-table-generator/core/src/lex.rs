//! Text to tokens, and which letters are variables.
use crate::{MAX_CHARS, MAX_NAME, MAX_VARIABLES};
use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    And,
    Nand,
    Or,
    Nor,
    Xor,
    Xnor,
    Implies,
    Iff,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Name(String),
    Const(bool),
    Not,
    /// `'` after an operand.
    Prime,
    Op(Op),
    Open(char),
    Close(char),
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: Kind,
    /// As typed, for messages.
    pub text: String,
    pub space_before: bool,
}

#[derive(Debug)]
pub struct Lexed {
    pub tokens: Vec<Token>,
    pub variables: Vec<String>,
    /// The user listed the variables, so an unknown name cannot slip in.
    pub declared: bool,
    /// Operators were typed as words.
    pub words: bool,
    pub notes: Vec<String>,
}

const NOT: &[&str] = &["!", "~", "¬", "∼"];
const PRIME: &[&str] = &["'", "’", "′"];
/// Longer spellings come before the shorter ones they start with.
const OPS: &[(&str, Op)] = &[
    ("<==>", Op::Iff), ("<-->", Op::Iff), ("<=>", Op::Iff), ("<->", Op::Iff),
    ("==>", Op::Implies), ("-->", Op::Implies), ("=>", Op::Implies), ("->", Op::Implies),
    ("&&", Op::And), ("||", Op::Or), ("/\\", Op::And), ("\\/", Op::Or),
    ("&", Op::And), ("*", Op::And), ("∧", Op::And), ("⋀", Op::And), ("·", Op::And), ("⋅", Op::And),
    ("•", Op::And), ("×", Op::And), (".", Op::And),
    ("|", Op::Or), ("+", Op::Or), ("∨", Op::Or), ("⋁", Op::Or),
    ("^", Op::Xor), ("⊕", Op::Xor), ("⊻", Op::Xor), ("↮", Op::Xor),
    ("⊙", Op::Xnor), ("⊼", Op::Nand), ("↑", Op::Nand), ("⊽", Op::Nor), ("↓", Op::Nor),
    ("→", Op::Implies), ("⇒", Op::Implies), ("⊃", Op::Implies), ("⟶", Op::Implies), ("⟹", Op::Implies),
    ("↔", Op::Iff), ("⇔", Op::Iff), ("≡", Op::Iff), ("⟷", Op::Iff), ("⟺", Op::Iff),
];
/// Spellings that mean different things to different people. Checked after the
/// operators of three or more characters and before the rest.
const UNCLEAR: &[(&str, &str)] = &[
    ("!=", "For \"not equal\" write XOR."),
    ("≠", "For \"not equal\" write XOR."),
    ("==", "To compare two values write XNOR, with brackets around it, as in A AND (B XNOR C)."),
    ("<=", "For \"implies\" write ->, for \"if and only if\" write <->."),
    (">=", "For \"implies\" write ->, for \"if and only if\" write <->."),
    ("<-", "Write the implication from left to right: B -> A instead of A <- B."),
    ("←", "Write the implication from left to right: B -> A instead of A <- B."),
    ("⇐", "Write the implication from left to right: B -> A instead of A <- B."),
    ("=", "If it gives the result a name, as in F = A AND B, enter only the part after it. For \"if and only if\" write <->."),
    ("<", "For \"if and only if\" write <->."),
    (">", "For \"implies\" write ->."),
    ("-", "For NOT write !, for \"implies\" write ->."),
    (",", "Write the operator between the values, A AND B instead of AND(A, B), and enter one expression at a time."),
    ("\"", "Write names without quotes."),
    ("“", "Write names without quotes."),
    ("”", "Write names without quotes."),
    ("\u{305}", "For NOT write A' or !A instead of a line above the letter."),
    ("\u{304}", "For NOT write A' or !A instead of a line above the letter."),
];

fn keyword(word: &str) -> Option<Kind> {
    Some(match word.to_lowercase().as_str() {
        "and" => Kind::Op(Op::And),
        "nand" => Kind::Op(Op::Nand),
        "or" => Kind::Op(Op::Or),
        "nor" => Kind::Op(Op::Nor),
        "xor" => Kind::Op(Op::Xor),
        "xnor" => Kind::Op(Op::Xnor),
        "implies" => Kind::Op(Op::Implies),
        "iff" => Kind::Op(Op::Iff),
        "not" => Kind::Not,
        "true" => Kind::Const(true),
        "false" => Kind::Const(false),
        _ => return None,
    })
}

fn is_unsupported_word(word: &str) -> bool {
    matches!(word.to_lowercase().as_str(), "if" | "then" | "unless" | "only")
}

fn is_mark(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c) && !matches!(c, '\u{304}' | '\u{305}')
}

fn is_name_char(c: char) -> bool {
    c.is_alphabetic() || c.is_ascii_digit() || c == '_' || is_mark(c)
}

fn is_invisible(c: char) -> bool {
    matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}' | '\u{feff}' | '\u{fe0e}' | '\u{fe0f}')
}

/// Subscript digits become plain ones and every dash a hyphen.
fn normalize(text: &str) -> Vec<char> {
    text.chars()
        .filter(|&c| !is_invisible(c))
        .map(|c| match c {
            '₀'..='₉' => char::from(b'0' + (c as u32 - '₀' as u32) as u8),
            '–' | '—' | '−' => '-',
            _ => c,
        })
        .collect()
}

pub fn clip(text: &str) -> String {
    if text.chars().count() <= 40 {
        text.to_string()
    } else {
        text.chars().take(40).chain(['…']).collect()
    }
}

/// `x1x2` gives x1 and x2: each letter with the digits after it.
fn letters(name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in name.chars() {
        match out.last_mut() {
            Some(last) if !c.is_alphabetic() => last.push(c),
            _ => out.push(c.to_string()),
        }
    }
    out
}

/// One letter, with or without a number.
pub fn is_single(name: &str) -> bool {
    !name.contains('_') && letters(name).len() == 1
}

fn has_digit_before_letter(name: &str) -> bool {
    name.chars().zip(name.chars().skip(1)).any(|(a, b)| a.is_ascii_digit() && b.is_alphabetic())
}

/// Could be a product such as AB as well as a name?
fn is_unclear(name: &str, names: &[String]) -> bool {
    let parts = letters(name);
    if name.contains('_') || parts.len() < 2 {
        return false;
    }
    let alphabetic = || name.chars().filter(|c| c.is_alphabetic());
    let upper = alphabetic().all(char::is_uppercase);
    if !upper && !alphabetic().all(char::is_lowercase) {
        return false;
    }
    upper
        || has_digit_before_letter(name)
        || name.chars().count() == 2
        || parts.iter().any(|p| names.contains(p))
}

/// x2 before x10, and capital and small letters together.
fn natural(a: &str, b: &str) -> Ordering {
    let key = |s: &str| {
        let stem = s.trim_end_matches(|c: char| c.is_ascii_digit());
        let digits = s[stem.len()..].trim_start_matches('0').to_string();
        (stem.to_lowercase(), digits.len(), digits, s.to_string())
    };
    key(a).cmp(&key(b))
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort_by(|a, b| natural(a, b));
    names.dedup();
    names
}

fn check_name(name: &str) -> Result<(), String> {
    if name.chars().count() > MAX_NAME {
        return Err(format!("The name \"{}\" is longer than {MAX_NAME} characters. Use a shorter one.", clip(name)));
    }
    Ok(())
}

fn check_names(names: &[String]) -> Result<(), String> {
    for (i, a) in names.iter().enumerate() {
        if let Some(b) = names[..i].iter().find(|b| b.to_lowercase() == a.to_lowercase()) {
            return Err(format!(
                "The variables \"{b}\" and \"{a}\" differ only in capital letters. Write them the same way, or use different names."
            ));
        }
    }
    if names.len() > MAX_VARIABLES {
        return Err(format!(
            "There are {} variables ({}); the limit is {MAX_VARIABLES}, which gives {} rows.",
            names.len(),
            clip(&names.join(", ")),
            1 << MAX_VARIABLES
        ));
    }
    Ok(())
}

fn declared_names(text: &str) -> Result<Vec<String>, String> {
    let chars = normalize(text);
    if chars.len() > MAX_CHARS {
        return Err(format!("The list of variables is longer than {MAX_CHARS} characters."));
    }
    let text: String = chars.into_iter().collect();
    let mut names: Vec<String> = Vec::new();
    for name in text.split(|c: char| c.is_whitespace() || c == ',' || c == ';').filter(|n| !n.is_empty()) {
        let first = name.chars().next().unwrap_or('0');
        if !name.chars().all(is_name_char) || !(first.is_alphabetic() || first == '_') {
            return Err(format!(
                "\"{}\" in the list of variables is not a name. Names start with a letter and have only letters, digits and _. Separate them with commas: A, B, C.",
                clip(name)
            ));
        }
        if keyword(name).is_some() || is_unsupported_word(name) {
            return Err(format!("\"{name}\" cannot be the name of a variable, because it is a word of the expression language."));
        }
        check_name(name)?;
        if names.iter().any(|n| n == name) {
            return Err(format!("\"{name}\" is in the list of variables twice."));
        }
        names.push(name.to_string());
    }
    check_names(&names)?;
    Ok(names)
}

enum Split {
    None,
    One(Vec<String>),
    Several,
}

/// `run` as declared names in a row.
fn split(run: &str, names: &[String]) -> Split {
    let run: Vec<char> = run.chars().collect();
    let names_as_chars: Vec<Vec<char>> = names.iter().map(|n| n.chars().collect()).collect();
    // For the first k characters: how many ways (0, 1 or 2 for more), and the last name.
    let mut found = vec![(0, 0); run.len() + 1];
    found[0] = (1, 0);
    for k in 1..=run.len() {
        for (i, name) in names_as_chars.iter().enumerate() {
            if run[..k].ends_with(name) && found[k - name.len()].0 > 0 {
                found[k] = ((found[k].0 + found[k - name.len()].0).min(2), i);
            }
        }
    }
    match found[run.len()].0 {
        0 => Split::None,
        1 => {
            let (mut k, mut way) = (run.len(), Vec::new());
            while k > 0 {
                let i = found[k].1;
                way.push(names[i].clone());
                k -= names_as_chars[i].len();
            }
            way.reverse();
            Split::One(way)
        }
        _ => Split::Several,
    }
}

fn describe(c: char) -> String {
    if c.is_control() || is_mark(c) || c == '\u{304}' || c == '\u{305}' {
        format!("The character U+{:04X}", c as u32)
    } else {
        format!("\"{c}\"")
    }
}

pub fn lex(text: &str, variables: &str) -> Result<Lexed, String> {
    if text.chars().take(MAX_CHARS + 1).count() > MAX_CHARS {
        return Err(format!("The expression is longer than {MAX_CHARS} characters."));
    }
    let chars = normalize(text);
    if chars.iter().all(|c| c.is_whitespace()) {
        return Err("Enter an expression, for example (A AND B) OR NOT C.".into());
    }
    let listed = declared_names(variables)?;
    let declared = !listed.is_empty();

    let mut raw: Vec<Token> = Vec::new();
    let mut notes = Vec::new();
    let mut words = false;
    let mut space_before = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            space_before = true;
            i += 1;
            continue;
        }
        let run: String = chars[i..].iter().take_while(|&&c| is_name_char(c)).collect();
        let (kind, spelling) = if !run.is_empty() && !is_mark(c) {
            if c.is_ascii_digit() {
                match run.as_str() {
                    "0" => (Kind::Const(false), run),
                    "1" => (Kind::Const(true), run),
                    _ => {
                        return Err(format!(
                            "\"{}\" is not expected here. The only numbers are 0 and 1, and names start with a letter.",
                            clip(&run)
                        ))
                    }
                }
            } else if let Some(kind) = keyword(&run) {
                words |= matches!(kind, Kind::Op(_) | Kind::Not);
                (kind, run)
            } else if is_unsupported_word(&run) && !listed.contains(&run) {
                return Err(format!(
                    "\"{run}\" is not an operator here. Write \"if A then B\" as A -> B, \"A only if B\" as A -> B, and \"A unless B\" as A OR B."
                ));
            } else {
                (Kind::Name(run.clone()), run)
            }
        } else {
            let starts = |s: &str| s.chars().enumerate().all(|(k, c)| chars.get(i + k) == Some(&c));
            let long = OPS.iter().find(|(s, _)| s.chars().count() > 2 && starts(s));
            let short = || OPS.iter().find(|(s, _)| starts(s));
            let two = || OPS.iter().find(|(s, _)| s.chars().count() == 2 && starts(s));
            if let Some((s, op)) = long.or_else(two) {
                (Kind::Op(*op), s.to_string())
            } else if let Some((s, hint)) = UNCLEAR.iter().find(|(s, _)| starts(s)) {
                let what = match *s {
                    "\u{304}" | "\u{305}" => "A line above a letter".to_string(),
                    "\"" | "“" | "”" => "A quotation mark".to_string(),
                    s => format!("\"{s}\""),
                };
                return Err(format!("{what} is not supported. {hint}"));
            } else if let Some((s, op)) = short() {
                (Kind::Op(*op), s.to_string())
            } else if NOT.iter().any(|s| starts(s)) {
                (Kind::Not, c.to_string())
            } else if PRIME.iter().any(|s| starts(s)) {
                (Kind::Prime, c.to_string())
            } else if matches!(c, '(' | '[' | '{') {
                (Kind::Open(c), c.to_string())
            } else if matches!(c, ')' | ']' | '}') {
                (Kind::Close(c), c.to_string())
            } else {
                return Err(format!(
                    "{} is not expected here. Use names, 0, 1, brackets and the operators NOT, AND, OR, XOR, NAND, NOR, XNOR, -> and <->.",
                    describe(c)
                ));
            }
        };
        i += spelling.chars().count();
        if spelling == "^" && notes.is_empty() {
            notes.push("^ is read as XOR. For AND write & or AND.".to_string());
        }
        raw.push(Token { kind, text: spelling, space_before });
        space_before = false;
    }

    let mut names: Vec<String> = Vec::new();
    for token in &raw {
        if let Kind::Name(n) = &token.kind {
            if !names.contains(n) {
                names.push(n.clone());
            }
        }
    }

    if declared {
        let mut tokens = Vec::new();
        for token in raw {
            let Kind::Name(run) = &token.kind else {
                tokens.push(token);
                continue;
            };
            if listed.contains(run) {
                tokens.push(token);
                continue;
            }
            let way = match split(run, &listed) {
                Split::One(way) => way,
                Split::Several => {
                    return Err(format!("\"{}\" can be split into the listed variables in more than one way. Write * between them.", clip(run)))
                }
                Split::None => {
                    return Err(match listed.iter().find(|n| n.to_lowercase() == run.to_lowercase()) {
                        Some(n) => format!("\"{run}\" is not in the list of variables, but \"{n}\" is. Capital and small letters must match."),
                        None => format!("\"{}\" is not in the list of variables. Add it there, or empty the list to use the names in the expression.", clip(run)),
                    })
                }
            };
            for (k, name) in way.iter().enumerate() {
                if k > 0 {
                    tokens.push(Token { kind: Kind::Op(Op::And), text: name.clone(), space_before: false });
                }
                tokens.push(Token { kind: Kind::Name(name.clone()), text: name.clone(), space_before: k == 0 && token.space_before });
            }
        }
        let used = |n: &String| tokens.iter().any(|t| t.kind == Kind::Name(n.clone()));
        let unused: Vec<String> = listed.iter().filter(|n| !used(n)).cloned().collect();
        if !unused.is_empty() {
            notes.push(format!("Not used in the expression: {}.", unused.join(", ")));
        }
        return Ok(Lexed { tokens, variables: listed, declared, words, notes });
    }

    if let Some(run) = names.iter().find(|n| is_unclear(n, &names)) {
        let parts = letters(run);
        let whole = sorted(names.clone());
        let single = sorted(
            names.iter().flat_map(|n| if is_unclear(n, &names) { letters(n) } else { vec![n.clone()] }).collect(),
        );
        let mut message = format!(
            "\"{}\" could be one variable or {}. For AND, write {}. Or list the variables in \"variables\": ",
            clip(run),
            clip(&parts.join(" AND ")),
            clip(&parts.join("*")),
        );
        if single.len() <= MAX_VARIABLES {
            message += &format!("{} to read each letter as a variable, or ", single.join(", "));
        }
        message += &format!("{} to keep whole names.", clip(&whole.join(", ")));
        return Err(message);
    }
    for name in &names {
        check_name(name)?;
    }
    for name in ["T", "F"] {
        if names.iter().any(|n| n == name) {
            notes.push(format!("{name} is read as a variable. For the constants write 1 and 0, or true and false."));
        }
    }
    for name in names.iter().filter(|n| n.chars().count() == 3 && !n.contains('_') && letters(n).len() == 3) {
        if name.chars().all(char::is_lowercase) {
            let parts = letters(name);
            notes.push(format!("{name} is read as one variable. For {} write {}.", parts.join(" AND "), parts.join("*")));
        }
    }
    let variables = sorted(names);
    check_names(&variables)?;
    Ok(Lexed { tokens: raw, variables, declared, words, notes })
}
