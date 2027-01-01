//! Finds the parts of the triangle in the text: `a=5, b=7, C=60°`, `13, 14, 15`.
use crate::solve::{ANGLES, SIDES};
use crate::value::{self, Unit, Value};
use gizza_ai_number_text::shorten;

pub const MAX_CHARS: usize = 500;
const HOW: &str = "Write every part with its name, such as a=5, b=7, C=60°: small letters are sides, capital letters are the angles opposite them";

#[derive(Debug)]
pub struct Part {
    /// 0, 1, 2 for a, b, c or A, B, C.
    pub index: usize,
    pub angle: bool,
    pub value: Value,
    pub text: String,
}

impl Part {
    pub fn name(&self) -> &'static str {
        if self.angle { ANGLES[self.index] } else { SIDES[self.index] }
    }
}

#[derive(Debug, Default)]
pub struct Parsed {
    pub parts: Vec<Part>,
    pub right: bool,
    /// The numbers had no names.
    pub bare: bool,
    pub notes: Vec<String>,
}

/// `a`, `A`, `alpha`, `α`, `BC` (the side between B and C) or `ABC` (the angle at B).
fn name(word: &str) -> Option<(usize, bool)> {
    let at = |list: [&str; 3]| list.iter().position(|n| *n == word);
    if let Some(i) = at(SIDES).or_else(|| at(["BC", "AC", "AB"])).or_else(|| at(["CB", "CA", "BA"])) {
        return Some((i, false));
    }
    let lower = word.to_lowercase();
    let greek = ["alpha", "beta", "gamma"].iter().position(|n| *n == lower);
    let i = at(ANGLES).or_else(|| at(["α", "β", "γ"])).or(greek).or_else(|| corner(word))?;
    Some((i, true))
}

/// The middle letter of `ABC`.
fn corner(word: &str) -> Option<usize> {
    let letters: Vec<char> = word.chars().collect();
    let [p, q, r] = letters.as_slice() else { return None };
    (['A', 'B', 'C'].iter().all(|c| letters.contains(c)) && p != r).then_some(())?;
    ['A', 'B', 'C'].iter().position(|c| c == q)
}

fn separator(c: char) -> bool {
    c.is_whitespace() || matches!(c, ',' | ';' | '|' | '&')
}

/// Without separators and "and" at the ends.
fn trim(mut text: &str) -> &str {
    loop {
        let before = text;
        text = text.trim_matches(separator);
        for word in ["and", "with"] {
            if let Some(rest) = text.strip_suffix(word) {
                if rest.ends_with(separator) || rest.is_empty() {
                    text = rest;
                }
            }
            if let Some(rest) = text.strip_prefix(word) {
                if rest.starts_with(separator) {
                    text = rest;
                }
            }
        }
        if text == before {
            return text;
        }
    }
}

/// Words that say nothing about the sizes may stand in front.
fn without_intro(text: &str) -> &str {
    let mut text = trim(text);
    'next: loop {
        for word in ["solve", "the", "triangle", "ABC", "sides", "side lengths", "legs", "has", "given", ":"] {
            let head = text.get(..word.len());
            if head.is_some_and(|h| if word == "ABC" { h == word } else { h.eq_ignore_ascii_case(word) }) {
                let rest = &text[word.len()..];
                if rest.is_empty() || word == ":" || rest.starts_with(|c: char| separator(c) || c == ':') {
                    text = trim(rest);
                    continue 'next;
                }
            }
        }
        return text;
    }
}

struct Label {
    index: usize,
    angle: bool,
    name: String,
}

/// `right`: it was chosen that C is 90°.
pub fn parse(input: &str, right: bool) -> Result<Parsed, String> {
    if input.chars().count() > MAX_CHARS {
        return Err(format!("The input is longer than {MAX_CHARS} characters. Enter one triangle, such as a=5, b=7, C=60°."));
    }
    let mut out = Parsed { right, ..Parsed::default() };
    let mut text: String = input
        .chars()
        .filter(|c| !matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .map(|c| match c {
            '＝' => '=',
            '：' => ':',
            '，' => ',',
            '；' => ';',
            '\u{a0}' | '\u{202f}' | '\u{2009}' => ' ',
            c => c,
        })
        .collect();
    for words in ["right-angled triangle", "right angled triangle", "right triangle"] {
        // ASCII only, so positions stay the same.
        while let Some(at) = text.to_ascii_lowercase().find(words) {
            text.replace_range(at..at + words.len(), ";");
            out.right = true;
        }
    }
    // The end of a sentence, and {"a": 5, "b": 7, "C": 60}
    text.truncate(text.trim_end().trim_end_matches('.').len());
    if let Some(inside) = text.trim().strip_prefix('{').and_then(|t| t.strip_suffix('}')) {
        text = inside.replace('"', "");
    } else if let Some(inside) = text.trim().strip_prefix('(').and_then(|t| t.strip_suffix(')')).filter(|t| !t.contains(['(', ')'])) {
        text = inside.to_string();
    }
    if without_intro(&text).is_empty() {
        return Err(format!("Enter three parts of the triangle. {HOW}."));
    }
    let named = match table(&text)? {
        Some(rows) => rows,
        None => scan(&text, &mut out.notes)?,
    };
    if named.is_empty() {
        out.bare = true;
        bare(without_intro(&text), &mut out)?;
        return Ok(out);
    }
    for (label, raw) in named {
        let value = read(&label.name, &raw, label.angle)?;
        add(&mut out, label, value, raw)?;
    }
    Ok(out)
}

fn read(name: &str, raw: &str, angle: bool) -> Result<Value, String> {
    let several = raw.contains([';', '|', '\n', '\t', '&']) || raw.contains(", ") || raw.contains(" and ");
    if several || raw.contains(['=', ':']) {
        return Err(format!("After {name} there is \"{}\", which is not one value. {HOW}.", shorten(raw, 40)));
    }
    value::read(raw, angle).map_err(|e| {
        let example = if angle { "60°, 60.5, 60°30' or pi/3" } else { "5, 7.25, 5 cm, 2/3 or sqrt(2)" };
        format!("{name}: {}. {} {name} can be for example {example}.", e.trim_end_matches('.'), if angle { "Angle" } else { "Side" })
    })
}

fn add(out: &mut Parsed, label: Label, value: Value, raw: String) -> Result<(), String> {
    let Label { index, angle, name } = label;
    let other = if angle { SIDES[index] } else { ANGLES[index] };
    match (angle, value.unit) {
        (true, Unit::Length(unit)) => return Err(format!("{name} = \"{raw}\" is a length in {unit}, but {name} is an angle. For the side write the small letter: {other} = {raw}.")),
        (false, Unit::Degrees | Unit::Radians | Unit::Pi) => return Err(format!("{name} = \"{raw}\" is an angle, but {name} is a side. For the angle write the capital letter: {other} = {raw}.")),
        _ => {}
    }
    if let Some(note) = &value.note {
        out.notes.push(format!("{name}: {note}"));
    }
    let part = Part { index, angle, value, text: raw };
    if let Some(first) = out.parts.iter().find(|p| p.index == index && p.angle == angle) {
        return Err(format!("{} is given twice: \"{}\" and \"{}\". Leave one out.", part.name(), first.text, part.text));
    }
    if name != part.name() {
        let what = if angle { format!("angle {}", part.name()) } else { format!("side {}, opposite angle {other}", part.name()) };
        out.notes.push(format!("{name} was read as {what}."));
    }
    out.parts.push(part);
    Ok(())
}

/// A heading such as `a,b,C` with one line of values under it.
fn table(text: &str) -> Result<Option<Vec<(Label, String)>>, String> {
    let lines: Vec<&str> = text.lines().map(|l| l.trim().trim_matches('|').trim()).filter(|l| l.contains(|c: char| !matches!(c, '-' | '|' | ':' | ' '))).collect();
    let Some(heading) = lines.first().filter(|_| lines.len() > 1) else { return Ok(None) };
    let split = |line: &str, by: Option<char>| -> Vec<String> {
        match by {
            Some(c) => line.split(c).map(|s| s.trim().to_string()).collect(),
            None => line.split_whitespace().map(str::to_string).collect(),
        }
    };
    let by = ['\t', ';', '|', ','].into_iter().find(|c| heading.contains(*c));
    let names = split(heading, by);
    let labels: Vec<Label> = names.iter().filter_map(|n| name(n).map(|(index, angle)| Label { index, angle, name: n.clone() })).collect();
    if labels.len() != names.len() || labels.len() < 2 {
        return Ok(None);
    }
    if lines.len() > 2 {
        return Err(format!("There are {} lines under the heading \"{}\". Enter one triangle at a time.", lines.len() - 1, shorten(heading, 40)));
    }
    let values = split(lines[1], by);
    if values.len() != labels.len() {
        return Err(format!("The heading has {} names and the line under it {} values. {HOW}.", labels.len(), values.len()));
    }
    Ok(Some(labels.into_iter().zip(values).filter(|(_, v)| !unknown(v)).collect()))
}

/// What people write for a part that is asked for.
fn unknown(value: &str) -> bool {
    ["", "?", "x", "unknown"].contains(&value.to_lowercase().as_str())
}

/// Names followed by `=`, `:`, "is" or a number, each with the text up to the next name.
fn scan(text: &str, notes: &mut Vec<String>) -> Result<Vec<(Label, String)>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut found: Vec<(Label, String)> = Vec::new();
    let mut intro = String::new();
    let mut i = 0;
    while i < chars.len() {
        let free = i == 0 || !(chars[i - 1].is_alphanumeric() || matches!(chars[i - 1], '_' | '.' | '√'));
        if !free || !chars[i].is_alphabetic() {
            found.last_mut().map_or(&mut intro, |f| &mut f.1).push(chars[i]);
            i += 1;
            continue;
        }
        let end = (i..chars.len()).find(|j| !chars[*j].is_alphabetic()).unwrap_or(chars.len());
        let word: String = chars[i..end].iter().collect();
        let current = found.last_mut().map_or(&mut intro, |f| &mut f.1);
        match name(&word).and_then(|n| after_name(&chars, end).map(|start| (n, start))) {
            Some(((index, mut angle), start)) if !(corner(&word).is_some() && current.trim_end().to_ascii_lowercase().ends_with("triangle")) => {
                // "side A" and "angle a" say which one is meant.
                let kept = current.trim_end();
                for (kind, is_angle) in [("angle", true), ("∠", true), ("side", false)] {
                    // A whole word: "triangle a" does not say angle.
                    let cut = kept
                        .len()
                        .checked_sub(kind.len())
                        .filter(|c| kept.get(*c..).is_some_and(|t| t.eq_ignore_ascii_case(kind)) && !kept[..*c].ends_with(char::is_alphanumeric));
                    if let Some(cut) = cut {
                        if is_angle != angle && word.chars().count() == 1 {
                            notes.push(format!("\"{} {word}\" was read as {}.", kind, if is_angle { format!("angle {}", ANGLES[index]) } else { format!("side {}", SIDES[index]) }));
                            angle = is_angle;
                        } else if is_angle != angle {
                            return Err(format!("\"{kind} {word}\" is not clear. {HOW}."));
                        }
                        current.truncate(cut);
                        break;
                    }
                }
                let shown = if word.chars().count() == 1 && word.is_ascii() { if angle { ANGLES[index].into() } else { SIDES[index].into() } } else { word };
                found.push((Label { index, angle, name: shown }, String::new()));
                i = start;
            }
            _ => {
                current.push_str(&word);
                i = end;
            }
        }
    }
    if found.is_empty() {
        return Ok(found);
    }
    let before = without_intro(&intro);
    if !before.is_empty() {
        return Err(format!("\"{}\" in front of {} has no name that is known here. {HOW}.", shorten(before, 40), found[0].0.name));
    }
    let last = found.len() - 1;
    let mut out = Vec::new();
    for (n, (label, raw)) in found.into_iter().enumerate() {
        let value = trim(&raw);
        if !unknown(value) {
            out.push((label, value.to_string()));
        } else if n < last && !raw.contains([',', ';', '|', '\n', '&', '?']) {
            return Err(format!("{} has no value. Give every name its own value (a=5, b=5 and not a=b=5), or leave it out.", label.name));
        }
    }
    if out.is_empty() {
        return Err(format!("There are names but no values. {HOW}."));
    }
    Ok(out)
}

/// Where the value starts, if this is really a name: `a =`, `a:`, `a is`, `a 5`, `a5`.
fn after_name(chars: &[char], end: usize) -> Option<usize> {
    let skip = |from: usize| (from..chars.len()).find(|i| !matches!(chars[*i], ' ' | '\t')).unwrap_or(chars.len());
    let at = skip(end);
    let rest: String = chars[at..].iter().take(5).collect::<String>().to_ascii_lowercase();
    if rest.starts_with([':', '=']) {
        return Some(at + 1);
    }
    if rest.starts_with("is ") {
        return Some(at + 3);
    }
    let value = rest.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '−' | '√' | 'π' | '?')) || rest.starts_with("sqrt") || (rest.starts_with("pi") && !rest[2..].starts_with(|c: char| c.is_alphabetic()));
    value.then_some(at)
}

/// Numbers without names: three are the sides; two are the legs of a right triangle.
fn bare(text: &str, out: &mut Parsed) -> Result<(), String> {
    let hard = text.contains([';', '\n', '\t', '|']);
    let mut cells: Vec<String> = Vec::new();
    if hard {
        cells = text.split([';', '\n', '\t', '|']).map(|s| trim(s).to_string()).filter(|s| !s.is_empty()).collect();
    } else {
        for word in text.split_whitespace().filter(|w| !["and", "&", "x", "×", ",", "by"].contains(w)) {
            let word = word.trim_end_matches(',');
            match cells.last_mut() {
                // A unit, or 2 * sqrt(3): it belongs to the number in front of it.
                Some(last) if !word.contains(|c: char| c.is_ascii_digit() || c == 'π') && !word.eq_ignore_ascii_case("pi") => {
                    last.push(' ');
                    last.push_str(word);
                }
                _ => cells.push(word.to_string()),
            }
        }
    }
    if let [one] = cells.as_slice() {
        // 13,14,15 and the 3-4-5 triangle
        let by = if one.contains(',') { ',' } else { '-' };
        let split: Vec<String> = one.split(by).map(|s| s.trim().to_string()).collect();
        if (2..=3).contains(&split.len()) && split.iter().all(|s| s.starts_with(|c: char| c.is_ascii_digit() || c == '.')) {
            cells = split;
        }
    }
    if !text.contains(|c: char| c.is_ascii_digit() || c == 'π') {
        return Err(format!("\"{}\" has no numbers. {HOW}.", shorten(text, 40)));
    }
    let wanted = if out.right { 2 } else { 3 };
    let example = if out.right {
        "For a right triangle write for example a=3, b=4 for the two legs, or a=3, c=5 for a leg and the hypotenuse"
    } else {
        "Three numbers without names, such as 13, 14, 15, are read as the sides"
    };
    let mut values = Vec::new();
    for cell in &cells {
        let value = read(&format!("\"{}\"", shorten(cell, 40)), cell, false)
            .map_err(|_| format!("\"{}\" could not be read. {HOW}. {example}.", shorten(text, 60)))?;
        if matches!(value.unit, Unit::Degrees | Unit::Radians | Unit::Pi) {
            return Err(format!("\"{}\" is an angle, but it does not say which one. {HOW}.", shorten(cell, 40)));
        }
        values.push(value);
    }
    if values.len() != wanted {
        return Err(if out.right {
            format!("For a right triangle, enter two parts besides the right angle; this has {}. Write for example a=3, b=4 for the two legs, or a=3, c=5 for a leg and the hypotenuse.", values.len())
        } else {
            format!("Three numbers without names are read as the three sides, but this has {}. {HOW}. For a right triangle add C=90°.", values.len())
        });
    }
    let names = SIDES[..wanted].iter().zip(&cells).map(|(n, c)| format!("{n} = {c}")).collect::<Vec<_>>().join(", ");
    for (index, (value, text)) in values.into_iter().zip(cells).enumerate() {
        add(out, Label { index, angle: false, name: SIDES[index].into() }, value, text)?;
    }
    out.notes.insert(0, if out.right {
        format!("The numbers have no names and were read as the two legs: {names}. If one of them is the hypotenuse, write it as c.")
    } else {
        format!("The numbers have no names and were read as the three sides: {names}. For an angle, write its name, such as C=60°.")
    });
    Ok(())
}
