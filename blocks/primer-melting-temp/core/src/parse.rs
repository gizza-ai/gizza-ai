//! Reads the primer: end marks, spaces, a FASTA name, degenerate bases.
use crate::{MAX_BASES, MAX_CHARS, MIN_BASES};

pub struct Primer {
    /// Upper case, 5' to 3'.
    pub text: String,
    /// The bases each position stands for, as 0 to 3 for A, C, G, T.
    pub bases: Vec<&'static [u8]>,
    pub notes: Vec<String>,
}

fn bases(letter: char) -> Option<&'static [u8]> {
    Some(match letter {
        'A' => &[0],
        'C' => &[1],
        'G' => &[2],
        'T' => &[3],
        'R' => &[0, 2],
        'Y' => &[1, 3],
        'S' => &[1, 2],
        'W' => &[0, 3],
        'K' => &[2, 3],
        'M' => &[0, 1],
        'B' => &[1, 2, 3],
        'D' => &[0, 2, 3],
        'H' => &[0, 1, 3],
        'V' => &[0, 1, 2],
        'N' => &[0, 1, 2, 3],
        _ => return None,
    })
}

fn is_space(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{200b}' | '\u{feff}')
}

fn is_prime(c: char) -> bool {
    matches!(c, '\'' | '′' | '’' | '‘' | '`' | '´' | 'ʹ' | 'ʼ' | '＇')
}

fn is_dash(c: char) -> bool {
    matches!(c, '-' | '‐' | '‑' | '–' | '—' | '−')
}

/// A 5 or 3 at one end of the text, and whether a prime follows it.
type Mark = Option<(char, bool)>;

fn trim(chars: &[char]) -> &[char] {
    let start = chars.iter().position(|c| !is_space(*c)).unwrap_or(chars.len());
    let end = chars.iter().rposition(|c| !is_space(*c)).map_or(start, |i| i + 1);
    &chars[start..end]
}

fn without_dash(chars: &[char], front: bool) -> &[char] {
    let chars = trim(chars);
    match if front { chars.split_first() } else { chars.split_last() } {
        Some((c, rest)) if is_dash(*c) => trim(rest),
        _ => chars,
    }
}

fn front_mark(chars: &[char]) -> (Mark, &[char]) {
    match chars {
        [d @ ('5' | '3'), p, rest @ ..] if is_prime(*p) => (Some((*d, true)), without_dash(rest, true)),
        [d @ ('5' | '3'), rest @ ..] => (Some((*d, false)), without_dash(rest, true)),
        _ => (None, chars),
    }
}

fn back_mark(chars: &[char]) -> (Mark, &[char]) {
    match chars {
        [rest @ .., d @ ('5' | '3'), p] if is_prime(*p) => (Some((*d, true)), without_dash(rest, false)),
        [rest @ .., d @ ('5' | '3')] => (Some((*d, false)), without_dash(rest, false)),
        _ => (None, chars),
    }
}

const ONE: &str = "Enter one primer at a time";

fn wrong_character(c: char, position: usize) -> String {
    let hint = match c {
        'U' | 'u' => return "The sequence contains U, so it is RNA, and the table of this tool is only for DNA. For a DNA primer write T instead of U.".into(),
        'I' | 'i' => return "The sequence contains I (inosine), which the table of this tool does not have. Write N instead to get the range for A, C, G and T.".into(),
        ',' | ';' | '|' | '+' | '&' => format!("{ONE}, without separators."),
        '/' | '[' | ']' | '(' | ')' | '*' | '{' | '}' => format!("{ONE}, only its bases, without modifications such as /5Phos/, [FAM] or *, and without the opposite strand."),
        '>' => format!("{ONE}. A FASTA name goes on a line of its own, before the bases."),
        c if is_dash(c) => "Dashes are only read next to the end marks 5' and 3'. Leave out dashes and gaps between the bases.".into(),
        c if is_prime(c) || c.is_ascii_digit() => "Leave out numbers and quotes. The end marks are written as 5'-ACGT...-3'.".into(),
        c if !c.is_ascii() => format!("It is the character U+{:04X}, not a plain letter. Type the sequence again with A, C, G and T.", c as u32),
        _ => "Enter only the bases A, C, G and T, or degenerate bases such as N, R or Y, without a name or label.".into(),
    };
    let shown = if c.is_control() { ' ' } else { c };
    format!("\"{shown}\" (character {position} of the sequence) is not a DNA base. {hint}")
}

pub fn parse(input: &str) -> Result<Primer, String> {
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The text is longer than {MAX_CHARS} characters. {ONE}, with {MIN_BASES} to {MAX_BASES} bases."));
    }
    let mut notes = vec![];
    let mut text = input.trim_matches(is_space);
    if let Some(rest) = text.strip_prefix('>') {
        let (name, sequence) = rest.split_once(['\n', '\r']).ok_or("There are no bases after the FASTA name. Put them on the line below it.")?;
        text = sequence.trim_matches(is_space);
        if text.contains('>') {
            return Err(format!("There is more than one FASTA entry. {ONE}."));
        }
        let name = name.trim();
        if !name.is_empty() {
            notes.push("The first line, starting with >, was read as a name and left out.".to_string());
        }
    } else {
        let lines = text.split(['\n', '\r']).filter(|l| !l.trim_matches(is_space).is_empty()).count();
        if lines > 1 {
            return Err(format!("The sequence has {lines} lines, which could be one primer or several. {ONE}. If this is one primer, put it on one line."));
        }
    }
    if text.is_empty() {
        return Err(format!("Enter the sequence of a primer, {MIN_BASES} to {MAX_BASES} bases, such as GTAAAACGACGGCCAGT."));
    }

    let all: Vec<char> = text.chars().collect();
    let (front, rest) = front_mark(&all);
    let (back, rest) = back_mark(rest);
    // A 5 or 3 without a prime could be a number in a list, unless both ends have one.
    let (front, back, chars) = match (front, back) {
        (Some((_, false)), None) | (None, Some((_, false))) => (None, None, &all[..]),
        _ => (front, back, rest),
    };
    let reversed = match (front.map(|m| m.0), back.map(|m| m.0)) {
        (Some(a), Some(b)) if a == b => return Err(format!("Both ends are marked {a}'. Write the primer as 5'-ACGT...-3'.")),
        (Some('3'), _) | (_, Some('5')) => true,
        _ => false,
    };

    let mut sequence: Vec<char> = vec![];
    let (mut upper, mut lower) = (false, false);
    let mut groups = vec![0usize];
    for (i, c) in chars.iter().enumerate() {
        if is_space(*c) {
            if groups.last() != Some(&0) {
                groups.push(0);
            }
            continue;
        }
        let letter = c.to_ascii_uppercase();
        if bases(letter).is_none() {
            return Err(wrong_character(*c, i + 1));
        }
        upper |= c.is_ascii_uppercase();
        lower |= c.is_ascii_lowercase();
        sequence.push(letter);
        if let Some(g) = groups.last_mut() {
            *g += 1;
        }
    }
    if groups.iter().filter(|g| **g > 12).count() > 1 {
        return Err(format!("The spaces separate parts of more than 12 bases, which could be one primer or several. {ONE}. If this is one primer, leave out the spaces."));
    }
    let n = sequence.len();
    if n < MIN_BASES {
        let bases = if n == 1 { "base" } else { "bases" };
        return Err(format!("The sequence has {n} {bases}. A primer needs at least {MIN_BASES}: shorter ones do not follow the formulas."));
    }
    if n > MAX_BASES {
        return Err(format!("The sequence has {n} bases, the limit is {MAX_BASES}. The formulas for primers do not fit longer DNA. For a primer with a tail, enter only the part that binds to the template."));
    }
    if groups.len() > 1 {
        notes.push(format!("The spaces were left out: the {} parts were read as one primer of {n} bases.", groups.len()));
    }
    if upper && lower {
        notes.push("Upper and lower case count the same, so all bases are included. If the lower case part is a tail that does not bind to the template, enter only the part that binds.".into());
    }
    if reversed {
        sequence.reverse();
        notes.push("The primer was written from 3' to 5'. It was turned around, and the result shows it from 5' to 3'.".into());
    }
    let mut codes: Vec<char> = sequence.iter().copied().filter(|c| bases(*c).is_some_and(|b| b.len() > 1)).collect();
    codes.sort_unstable();
    codes.dedup();
    if !codes.is_empty() {
        let list: Vec<String> = codes
            .iter()
            .map(|c| {
                let b: Vec<String> = bases(*c).unwrap_or_default().iter().map(|b| char::from(b"ACGT"[*b as usize]).to_string()).collect();
                format!("{c} = {}", b.join("/"))
            })
            .collect();
        notes.push(format!("Degenerate bases: {}.", list.join(", ")));
    }
    Ok(Primer { text: sequence.iter().collect(), bases: sequence.iter().filter_map(|c| bases(*c)).collect(), notes })
}
