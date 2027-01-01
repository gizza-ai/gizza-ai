//! What the user typed, as a function: an expression or a list of row numbers.
use crate::{Options, MAX_LIST_CHARS};
use gizza_ai_truth_table_generator_core as table;

/// A function with don't-cares. Row numbers have the first variable as the highest bit.
#[derive(Debug)]
pub struct Function {
    pub variables: Vec<String>,
    pub ones: Vec<bool>,
    pub dont_care: Vec<bool>,
    /// How the input was read.
    pub read_as: String,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Rows {
    Minterms,
    Maxterms,
    DontCares,
}

type Lists = Vec<(Rows, Vec<usize>)>;

const LIST_HELP: &str = "Write row numbers as m(1, 3, 5) for minterms or M(0, 2) for maxterms, with d(7) for don't-cares.";

pub fn read(expression: &str, options: &Options) -> Result<Function, String> {
    for (name, text) in [("expression", expression), ("list of don't-cares", options.dont_cares)] {
        if text.chars().take(MAX_LIST_CHARS + 1).count() > MAX_LIST_CHARS {
            return Err(format!("The {name} is longer than {MAX_LIST_CHARS} characters."));
        }
    }
    if expression.trim().is_empty() {
        return Err("Enter an expression, for example AB' + AC, or row numbers, for example m(1, 3) + d(2).".into());
    }
    let (title, body) = split_title(expression);
    let listed = declared(title, options.variables)?;
    let body = if title.is_some() { body } else { expression.trim() };
    let mut f = match term_lists(strip_name(body)) {
        Some(lists) => from_lists(&lists?, &listed, options)?,
        None => from_expression(body, &listed, options)?,
    };
    if f.dont_care.iter().all(|&d| d) {
        return Err("Every row is a don't-care, so any expression would do. Give at least one row that must be 0 or 1.".into());
    }
    for (one, &free) in f.ones.iter_mut().zip(&f.dont_care) {
        *one &= !free;
    }
    Ok(f)
}

fn is_word(text: &str) -> bool {
    text.chars().next().is_some_and(char::is_alphabetic) && text.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// `F(A, B, C) = ...` gives the variables and the rest.
fn split_title(text: &str) -> (Option<&str>, &str) {
    let parts = || {
        let (head, body) = text.trim().split_once('=')?;
        let (name, rest) = head.trim().split_once('(')?;
        let names = rest.trim().strip_suffix(')')?;
        let plain = |c: char| c.is_alphanumeric() || matches!(c, '_' | ',' | ' ' | ';');
        // `==`, `=>` and `<=>` are operators, and A(B) = C could be a comparison.
        (is_word(name.trim()) && names.contains(',') && names.chars().all(plain) && !body.starts_with(['=', '>']))
            .then_some((names, body.trim()))
    };
    match parts() {
        Some((names, body)) => (Some(names), body),
        None => (None, text.trim()),
    }
}

/// `f = Σm(1, 2)` is clear without variables; `f = A` is left to the parser, which explains it.
fn strip_name(text: &str) -> &str {
    match text.split_once('=') {
        Some((name, body)) if is_word(name.trim()) => body.trim(),
        _ => text,
    }
}

/// The variables of `F(A, B)` or of the setting, which must agree.
fn declared(title: Option<&str>, setting: &str) -> Result<String, String> {
    let names = |text: &str| -> Vec<String> {
        text.split([',', ';', ' ']).map(str::trim).filter(|n| !n.is_empty()).map(String::from).collect()
    };
    match title {
        Some(title) if !setting.trim().is_empty() && names(title) != names(setting) => Err(format!(
            "The expression lists the variables {}, but \"variables\" has {}. Their order decides the row numbers, so give them once.",
            clip(title.trim()),
            clip(setting.trim())
        )),
        Some(title) => Ok(title.to_string()),
        None => Ok(setting.to_string()),
    }
}

pub fn clip(text: &str) -> String {
    match text.char_indices().nth(60) {
        Some((i, _)) => format!("{}…", &text[..i]),
        None => text.to_string(),
    }
}

// ---------------------------------------------------------------- expressions

fn from_expression(text: &str, listed: &str, options: &Options) -> Result<Function, String> {
    if text.contains(',') && text.chars().all(|c| c.is_ascii_digit() || c.is_whitespace() || matches!(c, ',' | ';')) {
        return Err(format!("It is not clear whether these are the rows that are 1 or the rows that are 0. {LIST_HELP}"));
    }
    decimal_point(text)?;
    line_above(text, options.single_letters, listed)?;
    let letters = if options.single_letters && listed.trim().is_empty() { single_letters(text)? } else { String::new() };
    let variables = if letters.is_empty() { listed } else { &letters };
    let settings = table::Options { variables, ..Default::default() };
    let t = table::truth_table(text, &settings).map_err(|e| {
        if e.contains("could be one variable or") && e.contains("\"variables\"") {
            format!("{e} To read every letter as a variable, turn on \"single_letters\".")
        } else {
            e
        }
    })?;
    let n = t.variables.len();
    let mut dont_care = vec![false; 1 << n];
    let mut notes = t.notes;
    if listed.trim().is_empty() {
        notes.extend(t.variables.iter().filter_map(|name| hidden_operator(name)));
        // m0 + m1 + m5 in a textbook is a list of minterms.
        let numbered = |letter: char| t.variables.iter().all(|v| v.strip_prefix(letter).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())));
        for (letter, what, form) in [('m', "minterms", "m(0,1,5)"), ('M', "maxterms", "M(0,1,5)")] {
            if t.variables.len() > 1 && numbered(letter) {
                notes.push(format!("{} are read as variables. For {what}, write {form} with your numbers.", t.variables.join(", ")));
            }
        }
    }
    if !options.dont_cares.trim().is_empty() {
        let text = options.dont_cares.trim();
        let rows = match term_lists(text) {
            Some(lists) => match &lists?[..] {
                [(Rows::DontCares, rows)] => rows.clone(),
                _ => return Err("\"dont_cares\" can only have don't-care rows, such as 9, 14.".into()),
            },
            None => numbers(text)?,
        };
        mark(&rows, &mut dont_care, &t.variables, &mut notes)?;
    }
    Ok(Function { read_as: t.expression, variables: t.variables, ones: t.result, dont_care, notes })
}

fn in_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The point is an AND, but in 1.0 or I0.1 it looks like part of a number or an address.
fn decimal_point(text: &str) -> Result<(), String> {
    let chars: Vec<char> = text.chars().collect();
    let Some(i) = (1..chars.len().saturating_sub(1))
        .find(|&i| chars[i] == '.' && chars[i - 1].is_numeric() && chars[i + 1].is_numeric())
    else {
        return Ok(());
    };
    let start = chars[..i].iter().rposition(|&c| !in_name(c)).map_or(0, |k| k + 1);
    let end = chars[i + 1..].iter().position(|&c| !in_name(c)).map_or(chars.len(), |k| i + 1 + k);
    let part = |range: std::ops::Range<usize>| clip(&chars[range].iter().collect::<String>());
    let (left, right) = (part(start..i), part(i + 1..end));
    let hint = if left.starts_with(char::is_alphabetic) {
        format!("A name cannot have a point, so write {left}_{right} for one variable.")
    } else {
        "The only numbers are 0 and 1.".into()
    };
    Err(format!("\"{left}.{right}\" could be one value or {left} AND {right}. For AND write {left}*{right}. {hint}"))
}

/// In a·b + ā the line means NOT, but ā is also a letter, as in the name māja.
fn line_above(text: &str, single_letters: bool, listed: &str) -> Result<(), String> {
    const LETTERS: &str = "āēīōūȳǟǡǣǖȫȭȱḡḕḗḹṑṓṝṻ";
    for name in text.split(|c| !in_name(c)) {
        let lined = name.chars().find(|c| c.to_lowercase().any(|l| LETTERS.contains(l)));
        let short = single_letters || name.chars().filter(|c| c.is_alphabetic()).count() <= 2;
        if let (Some(c), true, true) = (lined, short, listed.trim().is_empty()) {
            return Err(format!(
                "\"{c}\" could be NOT or a letter of its own. For NOT write ' after the letter or ! before it, as in A' or !A. For a variable with this name, fill in \"variables\"."
            ));
        }
    }
    Ok(())
}

/// A note for a name such as notB or AorB, where a space may be missing.
fn hidden_operator(name: &str) -> Option<String> {
    const WORDS: [&str; 9] = ["implies", "nand", "xnor", "iff", "not", "and", "nor", "xor", "or"];
    let chars: Vec<char> = name.chars().collect();
    let differ = |a: char, b: char| a.is_lowercase() != b.is_lowercase() || !a.is_alphabetic() || !b.is_alphabetic();
    let (start, length) = (0..chars.len()).find_map(|i| {
        let word = WORDS.iter().find(|w| {
            let here = chars[i..].iter().take(w.len()).flat_map(|c| c.to_lowercase());
            here.eq(w.chars()) && i + w.len() < chars.len()
        })?;
        // Inside a name only if the capitals set it apart: AorB, but not floors.
        let end = i + word.len();
        (i == 0 || differ(chars[i - 1], chars[i]) && differ(chars[end - 1], chars[end])).then_some((i, word.len()))
    })?;
    let part = |range: std::ops::Range<usize>| chars[range].iter().collect::<String>();
    let operator = part(start..start + length);
    let spaced = format!("{} {} {}", part(0..start), operator.to_uppercase(), part(start + length..chars.len()));
    Some(format!(
        "{name} is read as one variable. If it contains the operator {}, put spaces around it: {}.",
        operator.to_uppercase(),
        spaced.trim()
    ))
}

/// Every letter in the names, with the digits after it, as a list of variables.
fn single_letters(text: &str) -> Result<String, String> {
    let chars: Vec<char> = text
        .chars()
        .map(|c| match c {
            '₀'..='₉' => char::from(b'0' + (c as u32 - '₀' as u32) as u8),
            _ => c,
        })
        .collect();
    let mut names: Vec<String> = Vec::new();
    for run in chars.split(|c| !in_name(*c)).filter(|r| !r.is_empty()) {
        let run: String = run.iter().collect();
        let lower = run.to_lowercase();
        let words = ["nand", "xnor", "not", "and", "nor", "xor", "or"];
        let other = ["implies", "iff", "true", "false", "if", "then", "unless", "only"];
        if words.contains(&lower.as_str()) || other.contains(&lower.as_str()) {
            continue;
        }
        if let Some(word) = words.iter().find(|w| lower.contains(**w)) {
            let word = word.to_uppercase();
            return Err(format!(
                "\"{}\" could contain the operator {word}. Put spaces around operators, or write * between the variables.",
                clip(&run)
            ));
        }
        if run.contains('_') {
            return Err(format!("\"{}\" is not made of single letters. Turn off \"single_letters\" to use whole names.", clip(&run)));
        }
        for c in run.chars() {
            match names.last_mut() {
                Some(last) if c.is_ascii_digit() => last.push(c),
                _ => names.push(c.to_string()),
            }
        }
        // A digit belongs to the letter before it only in the same run.
        names.push(String::new());
    }
    names.retain(|n| n.chars().next().is_some_and(char::is_alphabetic));
    let operand = |c: Option<&char>, edge: [char; 3]| c.is_some_and(|c| in_name(*c) || edge.contains(c));
    for (i, _) in chars.iter().enumerate().filter(|(_, c)| matches!(c, 'v' | 'V')) {
        let alone = !chars[..i].last().is_some_and(|c| in_name(*c)) && !chars.get(i + 1).is_some_and(|c| in_name(*c));
        let before = chars[..i].iter().rev().find(|c| !c.is_whitespace());
        let after = chars[i + 1..].iter().find(|c| !c.is_whitespace());
        if alone && operand(before, [')', ']', '\'']) && operand(after, ['(', '[', '!']) {
            return Err("There is no operator next to the letter v. For OR write OR, | or +. For a variable v write *v*.".into());
        }
    }
    let key = |n: &String| (n.to_lowercase().chars().next(), n.len(), n.clone());
    names.sort_by_key(key);
    names.dedup();
    Ok(names.join(","))
}

// ---------------------------------------------------------------- row numbers

/// `Σm(1, 2) + d(3)` as lists; None if this is not such a list.
fn term_lists(text: &str) -> Option<Result<Lists, String>> {
    let mut lists = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let Some((head, tail)) = rest.split_once('(') else {
            return sure(&lists, format!("\"{}\" is not expected after the row numbers. {LIST_HELP}", clip(rest)));
        };
        let Some((inside, tail)) = tail.split_once(')') else {
            return match kind(head) {
                Some(_) if inside_is_list(tail) => Some(Err("The bracket after the row numbers is not closed.".into())),
                _ => sure(&lists, "A bracket is not closed.".into()),
            };
        };
        let Some(kind) = kind(head) else {
            return sure(&lists, format!("\"{}\" is not expected before row numbers. {LIST_HELP}", clip(head.trim())));
        };
        if !inside_is_list(inside) {
            // m(a + b) is an expression, but a sign such as Σ never starts one.
            return if head.trim_start().starts_with(['Σ', '∑', 'Π', '∏']) {
                Some(Err(format!("\"{}\" is not a list of row numbers. {LIST_HELP}", clip(inside))))
            } else {
                sure(&lists, format!("\"{}\" is not a list of row numbers. {LIST_HELP}", clip(inside)))
            };
        }
        match (kind, numbers(inside)) {
            (Err(e), _) | (_, Err(e)) => return Some(Err(e)),
            (Ok(kind), Ok(rows)) => lists.push((kind, rows)),
        }
        rest = tail.trim_start().trim_start_matches(['+', ',', ';', '·', '.', '*', '&', '∪']).trim_start();
    }
    (!lists.is_empty()).then_some(Ok(lists))
}

/// After one list of rows, the rest must be lists as well.
fn sure(lists: &[(Rows, Vec<usize>)], error: String) -> Option<Result<Lists, String>> {
    (!lists.is_empty()).then_some(Err(error))
}

const DASHES: [char; 4] = ['-', '–', '—', '−'];

fn inside_is_list(text: &str) -> bool {
    text.chars().all(|c| c.is_ascii_digit() || c.is_whitespace() || matches!(c, ',' | ';' | '.') || DASHES.contains(&c))
}

/// The word or sign before the bracket. An error inside if it contradicts itself.
fn kind(head: &str) -> Option<Result<Rows, String>> {
    let head = head.trim().trim_end_matches('_');
    let (sum, product) = (["Σ", "∑", "sum", "Sum", "SUM", "sigma"], ["Π", "∏", "prod", "Prod", "product", "Product", "PROD", "pi"]);
    let after = |signs: &[&str]| signs.iter().filter_map(|s| head.strip_prefix(s)).min_by_key(|r| r.len());
    let (sign, word) = match (after(&sum), after(&product)) {
        (Some(rest), _) => (Some(Rows::Minterms), rest),
        (_, Some(rest)) => (Some(Rows::Maxterms), rest),
        _ => (None, head),
    };
    let word = word.trim().trim_start_matches("of ").trim();
    let named = match word {
        "m" => Some(Rows::Minterms),
        "M" => Some(Rows::Maxterms),
        "d" | "D" | "dc" | "DC" | "φ" | "Φ" | "ϕ" | "X" => Some(Rows::DontCares),
        "" => None,
        _ => match word.to_lowercase().replace(['\'', '’', '-', ' '], "").as_str() {
            "minterm" | "minterms" => Some(Rows::Minterms),
            "maxterm" | "maxterms" => Some(Rows::Maxterms),
            "dontcare" | "dontcares" => Some(Rows::DontCares),
            _ => return None,
        },
    };
    match (sign, named) {
        (_, Some(Rows::DontCares)) => Some(Ok(Rows::DontCares)),
        (Some(a), Some(b)) if a != b => Some(Err(format!(
            "\"{}\" mixes two notations: Σm lists the rows that are 1, and ΠM the rows that are 0. Write one of them.",
            clip(head)
        ))),
        (a, b) => b.or(a).map(Ok),
    }
}

fn numbers(text: &str) -> Result<Vec<usize>, String> {
    // "0 - 3" and "0..3" are ranges too. The signs stay as typed for the messages.
    let is_range = |c: char| c == '…' || DASHES.contains(&c);
    let mut joined = String::new();
    for c in text.replace("..", "…").chars() {
        if is_range(c) {
            joined.truncate(joined.trim_end().len());
        }
        if !(c.is_whitespace() && joined.ends_with(is_range)) {
            joined.push(c);
        }
    }
    let number = |s: &str| -> Result<usize, String> {
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("\"{}\" is not a row number. Write whole numbers from 0, separated by commas.", clip(s)));
        }
        if s.len() > 1 && s.starts_with('0') {
            return Err(format!(
                "\"{}\" starts with 0, so it could be a binary number or the end of a number such as 1,023. Write row numbers as decimal numbers without leading zeros.",
                clip(s)
            ));
        }
        s.parse().ok().filter(|&r| r < 1 << table::MAX_VARIABLES).ok_or_else(|| {
            format!("Row {} does not exist: {} variables, the most that fit, have rows 0 to {}.", clip(s), table::MAX_VARIABLES, (1 << table::MAX_VARIABLES) - 1)
        })
    };
    let mut rows = Vec::new();
    for part in joined.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';')).filter(|p| !p.is_empty()) {
        match part.split_once(is_range) {
            Some((a, b)) => {
                if [a, b].iter().any(|s| s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit())) {
                    return Err(format!(
                        "\"{}\" is not a row number or a range. Row numbers start at 0, and a range needs a number on both sides, such as 8-11.",
                        clip(&part.replace('…', ".."))
                    ));
                }
                let (a, b) = (number(a)?, number(b)?);
                if a > b {
                    return Err(format!("The range {a}-{b} runs backwards. Write {b}-{a}."));
                }
                rows.extend(a..=b);
            }
            None => rows.push(number(part)?),
        }
        if rows.len() > 4 << table::MAX_VARIABLES {
            return Err("The list repeats rows too often.".into());
        }
    }
    if rows.is_empty() {
        return Err("There are no row numbers between the brackets. For a function that is always 0 or 1, enter 0 or 1.".into());
    }
    Ok(rows)
}

/// Sets the flags of `rows`, which must exist.
fn mark(rows: &[usize], flags: &mut [bool], variables: &[String], notes: &mut Vec<String>) -> Result<(), String> {
    let mut twice = false;
    for &r in rows {
        let n = variables.len();
        let Some(flag) = flags.get_mut(r) else {
            let binary = r > 9 && r.to_string().bytes().all(|b| b == b'0' || b == b'1');
            return Err(format!(
                "Row {r} does not exist: {n} variable{} ({}) ha{} rows 0 to {}.{}",
                if n == 1 { "" } else { "s" },
                clip(&variables.join(", ")),
                if n == 1 { "s" } else { "ve" },
                (1 << n) - 1,
                if binary { " Row numbers are decimal numbers: write 5 for 101." } else { "" }
            ));
        };
        twice |= std::mem::replace(flag, true);
    }
    if twice {
        notes.push("A row number that is in the list twice counts once.".into());
    }
    Ok(())
}

fn from_lists(lists: &[(Rows, Vec<usize>)], listed: &str, options: &Options) -> Result<Function, String> {
    if !options.dont_cares.trim().is_empty() {
        if lists.iter().any(|l| l.0 == Rows::DontCares) {
            return Err("The don't-cares are given twice: as d(...) and in \"dont_cares\". Use one of them.".into());
        }
        let text = options.dont_cares.trim();
        let more = match term_lists(text) {
            Some(more) => more?,
            None => vec![(Rows::DontCares, numbers(text)?)],
        };
        if more.iter().any(|l| l.0 != Rows::DontCares) {
            return Err("\"dont_cares\" can only have don't-care rows, such as 9, 14.".into());
        }
        return from_lists(&[lists, &more].concat(), listed, &Options { dont_cares: "", ..*options });
    }
    let of = |kind: Rows| lists.iter().filter(move |l| l.0 == kind);
    let main = match (of(Rows::Minterms).count(), of(Rows::Maxterms).count()) {
        (1, 0) => Rows::Minterms,
        (0, 1) => Rows::Maxterms,
        (0, 0) => return Err(format!("Only don't-cares are given. {LIST_HELP}")),
        (_, 0) | (0, _) => return Err("The same kind of list is there twice. Put all its row numbers in one bracket.".into()),
        _ => return Err("Give the minterms or the maxterms, not both: every other row follows from them.".into()),
    };
    if of(Rows::DontCares).count() > 1 {
        return Err("There are two lists of don't-cares. Put all row numbers in one bracket.".into());
    }
    let rows = |kind: Rows| of(kind).flat_map(|l| l.1.iter().copied()).collect::<Vec<usize>>();
    let (listed_rows, free) = (rows(main), rows(Rows::DontCares));

    let mut notes = Vec::new();
    let variables = if listed.trim().is_empty() {
        let all = || listed_rows.iter().chain(&free);
        let binary = |r: &usize| r.to_string().len() > 2 && r.to_string().bytes().all(|b| b == b'0' || b == b'1');
        if all().any(binary) && all().all(|r| binary(r) || *r < 2) {
            return Err("These row numbers could be binary or decimal. Write them as decimal numbers (5 for 101), and fill in \"variables\", such as A, B, C.".into());
        }
        let highest = all().max().copied().unwrap_or(0);
        let n = (1..table::MAX_VARIABLES).find(|n| highest < 1 << n).unwrap_or(table::MAX_VARIABLES);
        let names: Vec<String> = ('A'..).take(n).map(String::from).collect();
        notes.push(format!(
            "No variables were given, so the function has the fewest that fit the highest row number, {highest}: {}. If it has more, fill in \"variables\".",
            names.join(", ")
        ));
        names
    } else {
        // The parser checks the names.
        let settings = table::Options { variables: listed, ..Default::default() };
        table::truth_table("0", &settings)?.variables
    };
    if let [only] = &variables[..] {
        if only.chars().count() > 1 && listed_rows.iter().chain(&free).any(|&r| r > 1) {
            return Err(format!("\"{only}\" is one variable, which has only rows 0 and 1. Separate names with commas, such as A, B, C."));
        }
    }
    let size = 1 << variables.len();
    let (mut ones, mut dont_care) = (vec![false; size], vec![false; size]);
    mark(&listed_rows, &mut ones, &variables, &mut notes)?;
    mark(&free, &mut dont_care, &variables, &mut notes)?;
    notes.dedup();
    let both: Vec<String> = (0..size).filter(|&r| ones[r] && dont_care[r]).map(|r| r.to_string()).collect();
    if !both.is_empty() {
        return Err(format!(
            "In both lists: {}. A row is either a {} or a don't-care, so remove it from one list.",
            clip(&both.join(", ")),
            if main == Rows::Minterms { "minterm" } else { "maxterm" }
        ));
    }
    let list = |flags: &[bool]| crate::list(&(0..size).filter(|&r| flags[r]).collect::<Vec<_>>());
    let (sign, other) = if main == Rows::Minterms { ("Σm", "0") } else { ("ΠM", "1") };
    let mut read_as = format!("{sign}({})", list(&ones));
    if !free.is_empty() {
        read_as += &format!(" with don't-cares d({})", list(&dont_care));
    }
    read_as += &format!("; all other rows are {other}");
    if main == Rows::Maxterms {
        ones.iter_mut().for_each(|one| *one = !*one);
    }
    Ok(Function { variables, ones, dont_care, read_as, notes })
}
