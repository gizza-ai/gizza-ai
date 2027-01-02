//! Reading one line: an optional name with a colon, then the rolls.
//!
//! Two notations. Symbols: `X`, `/`, `-`, `G`, `F` and digits, each character one roll. Pin counts:
//! only numbers from 0 to 10, each one roll. `10` next to symbols or inside a group of digits could
//! be ten pins or 1 and 0, so it is refused.

use crate::MAX_NAME;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Strike,
    Spare,
    Foul,
    /// From 0 to 10.
    Pins(u8),
}

/// Two or more rolls written together, such as `7/`, or between two commas or `|`.
/// The frames must agree with it.
#[derive(Debug, PartialEq, Eq)]
pub struct Group {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

#[derive(Debug, Default)]
pub struct Line {
    pub name: Option<String>,
    pub marks: Vec<Mark>,
    pub groups: Vec<Group>,
    /// Each roll is a number from 0 to 10.
    pub pin_counts: bool,
    pub notes: Vec<String>,
}

pub const EXAMPLE: &str = "X 7/ 9- X -8 8/ -6 X X X81";

/// At most 20 characters of the input, for a message.
pub fn short(text: &str) -> String {
    let mut s: String = text.chars().take(20).collect();
    if text.chars().nth(20).is_some() {
        s.push('…');
    }
    s
}

fn mark(c: char) -> Option<Mark> {
    Some(match c {
        'X' | 'x' | '×' => Mark::Strike,
        '/' => Mark::Spare,
        'F' | 'f' => Mark::Foul,
        // A dash as the keyboard writes it, or as a word processor changes it.
        '-' | '–' | '—' | '−' | 'G' | 'g' => Mark::Pins(0),
        _ => Mark::Pins(c.to_digit(10)? as u8),
    })
}

fn is_cell_end(c: char) -> bool {
    c == ',' || c == '\t'
}

/// The line without quotes around it and without one `.`, `,` or `?` at the end.
fn unwrapped(line: &str) -> &str {
    let end = |s: &'_ str| s.strip_suffix(['.', ',', '?']).map_or(s.len(), str::len);
    let mut s = line.trim_matches(' ');
    if s.ends_with(['.', ',', '?']) && s[..end(s)].ends_with(['"', '\'', '”', '`']) {
        s = &s[..end(s)];
    }
    for (open, close) in [('"', '"'), ('\'', '\''), ('“', '”'), ('`', '`')] {
        if let Some(inner) = s.strip_prefix(open).and_then(|r| r.strip_suffix(close)) {
            s = inner.trim_matches(' ');
            break;
        }
    }
    &s[..end(s)]
}

fn name(text: &str) -> Result<Option<String>, String> {
    let text = text.trim();
    let lower = text.to_lowercase();
    if text.is_empty() {
        return Err(format!("There is no name before the colon. Write a name, such as Anna: {EXAMPLE}, or leave out the colon."));
    }
    if ["game", "games", "rolls", "frames", "bowling"].contains(&lower.as_str()) {
        return Ok(None);
    }
    if ["score", "scores", "total", "totals", "total score", "final score"].contains(&lower.as_str()) {
        return Err(format!("\"{text}:\" announces a total, but the rolls are needed. Write only the rolls, such as {EXAMPLE}."));
    }
    let numbered = ["frame", "roll", "ball", "throw"].iter().any(|w| {
        lower.strip_prefix(w).is_some_and(|r| r.trim_start_matches(['s', ' ', '#']).starts_with(|c: char| c.is_ascii_digit()))
    });
    if numbered {
        return Err(format!("\"{}:\" numbers one frame or roll. Write all rolls of the game on one line, without numbers, such as {EXAMPLE}.", short(text)));
    }
    if text.contains(['/', '|']) || text.chars().all(|c| mark(c).is_some() || c == ' ' || is_cell_end(c)) {
        return Err(format!("\"{}\" before the colon could be rolls or a name. Use the colon only after a name, such as Game 1: {EXAMPLE}.", short(text)));
    }
    if text.chars().count() > MAX_NAME {
        return Err(format!("The name before the colon is longer than {MAX_NAME} characters. Use a shorter one, such as Anna: {EXAMPLE}."));
    }
    if text.chars().any(char::is_control) {
        return Err("The name before the colon has a tab or another control character in it. Write for example Anna: X 7/ 9-.".into());
    }
    Ok(Some(text.to_string()))
}

/// Cells between commas, tabs or `|`. An empty one is fine at the end, and next to a strike, which
/// leaves one of its two boxes empty.
fn cells(text: &str, separator: fn(char) -> bool, bars: bool) -> Result<Vec<&str>, String> {
    let all: Vec<&str> = text.split(separator).map(str::trim).collect();
    let strike = |i: Option<usize>| {
        i.and_then(|i| all.get(i)).is_some_and(|s| s.ends_with(['X', 'x', '×']) || *s == "10")
    };
    let used = all.iter().rposition(|s| !s.is_empty()).map_or(0, |i| i + 1);
    for (i, cell) in all[..used].iter().enumerate() {
        if cell.is_empty() && !(bars && i == 0) && !strike(i.checked_sub(1)) && !strike(Some(i + 1)) {
            return Err(format!("There is an empty place between two separators{}. Write - for a roll that took no pins, such as 9-, or take out the extra separator.", match all[..i].iter().rfind(|s| !s.is_empty()) {
                Some(before) => format!(" after \"{}\"", short(before)),
                None => " at the start".into(),
            }));
        }
    }
    Ok(all[..used].iter().copied().filter(|s| !s.is_empty()).collect())
}

fn unknown(word: &str) -> String {
    let word_short = short(word);
    if word.contains(['O', 'o']) && word.chars().all(|c| mark(c).is_some() || c == 'O' || c == 'o') {
        return format!("\"{word_short}\" has the letter O in it. Write - or 0 for a roll that took no pins.");
    }
    if word.contains(';') {
        return "\";\" is not used here. Put each game on its own line, and split the frames with spaces, commas or |.".into();
    }
    if word.chars().filter(|c| c.is_alphabetic()).count() > 1 {
        return format!("\"{word_short}\" is not a roll. Write only the rolls, such as {EXAMPLE}. A name in front needs a colon: Anna: {EXAMPLE}.");
    }
    format!("\"{word_short}\" is not a roll. Use X for a strike, / for a spare, - for no pins, F for a foul and 1 to 9 for pins, such as {EXAMPLE}, without other signs such as split marks or totals.")
}

pub fn line(text: &str) -> Result<Line, String> {
    let mut out = Line::default();
    let mut rolls = unwrapped(text);
    if let Some((before, after)) = rolls.split_once([':', '：']) {
        if after.contains([':', '：']) {
            return Err(format!("There is more than one colon. Write one game on each line with one name at most, such as Anna: {EXAMPLE}."));
        }
        out.name = name(before)?;
        rolls = unwrapped(after);
    }

    let words: Vec<&str> = rolls.split(|c: char| c.is_whitespace() || c == ',' || c == '|').filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return Err(format!("There are no rolls. Write for example {EXAMPLE}."));
    }
    if let Some(word) = words.iter().find(|w| !w.chars().all(|c| mark(c).is_some())) {
        return Err(unknown(word));
    }
    if words.len() == 10 && words.iter().enumerate().all(|(i, w)| *w == (i + 1).to_string()) {
        return Err(format!("1 to 10 are the numbers of the frames, not rolls. Leave that line out and write the rolls, such as {EXAMPLE}."));
    }

    let digits = words.iter().all(|w| w.chars().all(|c| c.is_ascii_digit()));
    out.pin_counts = digits && words.iter().all(|w| w.len() == 1 || *w == "10");
    if !out.pin_counts {
        if let Some(word) = words.iter().find(|w| w.contains("10")) {
            return Err(format!("\"10\"{} is unclear: it can be a strike, or 1 pin and then none. Write X for a strike, or 1- for 1 pin and then none.{}", if *word == "10" { String::new() } else { format!(" in \"{}\"", short(word)) }, if digits { " If each number is one roll, put a space between all of them: 10 7 3 9 0." } else { "" }));
        }
    } else if words.iter().all(|w| *w == "10") {
        out.notes.push("10 was read as ten pins, a strike, not as 1 pin and then none. For that, write 1-.".into());
    }
    if let ([word], true) = (&words[..], digits) {
        // Only ASCII digits, so the byte positions are safe.
        if word.len() == 3 && *word <= "300" {
            return Err(format!("{word} can be a total score or three rolls. Write the rolls of the game, such as {EXAMPLE}. If these are three rolls, put a space after the first frame: {} {}.", &word[..2], &word[2..]));
        }
        if word.len() == 2 && !out.pin_counts {
            out.notes.push(format!("{word} was read as the rolls {} and {}, not as a total score.", &word[..1], &word[1..]));
        }
    }

    // Three levels: |, then commas and tabs, then spaces.
    for bar in cells(rolls, |c| c == '|', true)? {
        let bar_start = out.marks.len();
        for cell in cells(bar, is_cell_end, false)? {
            let cell_start = out.marks.len();
            for word in cell.split_whitespace() {
                let start = out.marks.len();
                if out.pin_counts {
                    out.marks.push(Mark::Pins(word.parse().map_err(|_| unknown(word))?));
                } else {
                    out.marks.extend(word.chars().filter_map(mark));
                }
                group(&mut out, start, word);
            }
            group(&mut out, cell_start, cell);
        }
        group(&mut out, bar_start, bar);
    }
    Ok(out)
}

fn group(out: &mut Line, start: usize, text: &str) {
    let end = out.marks.len();
    if end - start > 1 && !out.groups.iter().any(|g| (g.start, g.end) == (start, end)) {
        out.groups.push(Group { start, end, text: text.to_string() });
    }
}
