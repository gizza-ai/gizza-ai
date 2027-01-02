//! Reads the two lists. What both share is here; the forms of each are in its own file.
//! Everything that is not one of the known forms is refused with an example.
mod differentials;
mod rounds;
mod table;
pub use differentials::differentials;
pub use rounds::rounds;

use crate::MAX_CHARS;
use gizza_ai_number_text as number_text;

fn quote(text: &str) -> String {
    format!("\"{}\"", number_text::shorten(text.trim(), 60))
}

/// Words that may stand in front of the name of a field: `My last differentials: ...`.
const BEFORE_NAME: [&str; 14] = ["my", "our", "the", "his", "her", "their", "last", "latest", "recent", "golf", "handicap", "score", "ready", "these"];

/// Whether this is the name of the field, and whether it has other words in front.
fn label(text: &str, names: &[&str]) -> Option<bool> {
    let text = text.trim().to_lowercase();
    if names.contains(&text.as_str()) {
        return Some(false);
    }
    let words: Vec<&str> = text.split_whitespace().skip_while(|w| BEFORE_NAME.contains(w)).collect();
    names.contains(&words.join(" ").as_str()).then_some(true)
}

/// Takes off quotes or square brackets around the whole text, the name of the field in front and
/// one mark at the end.
fn unwrap<'a>(text: &'a str, names: &[&str], notes: &mut Vec<String>) -> &'a str {
    let mut text = around(text.trim().trim_start_matches('\u{feff}').trim());
    if let Some((name, rest)) = text.split_once(':') {
        if let Some(more) = label(name, names) {
            if more {
                notes.push(format!("Not used: the words {} in front.", quote(name)));
            }
            text = around(rest.trim());
        }
    }
    text.strip_suffix(['.', ',', '?']).unwrap_or(text).trim_end()
}

fn around(text: &str) -> &str {
    for (open, close) in [('"', '"'), ('\'', '\''), ('“', '”'), ('[', ']')] {
        if let Some(inner) = text.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
            if !inner.contains([open, close]) {
                return inner.trim();
            }
        }
    }
    text
}

/// A table with `|` between the cells, as in Markdown, becomes one with tabs. The line of dashes
/// under the headings becomes an empty line, so that the line numbers in errors stay right.
fn pipes(text: &str) -> Result<String, String> {
    if !text.contains('|') {
        return Ok(text.to_string());
    }
    let mut lines = Vec::new();
    let mut filled = 0;
    for (i, line) in text.lines().map(str::trim).enumerate() {
        filled += usize::from(!line.is_empty());
        if !line.is_empty() && !line.contains('|') {
            return Err(format!("Line {} has no |, and other lines do. Put | between the cells of every line, or in none.", i + 1));
        }
        let inner = line.strip_prefix('|').unwrap_or(line);
        let cells: Vec<&str> = inner.strip_suffix('|').unwrap_or(inner).split('|').map(str::trim).collect();
        let dashes = filled == 2 && cells.iter().all(|c| c.len() > 1 && c.contains('-') && c.chars().all(|c| "-:".contains(c)));
        lines.push(if dashes { String::new() } else { cells.join("\t") });
    }
    Ok(lines.join("\n"))
}

/// Words in a remark that can mean another round or another value than the numbers show.
const CHANGES: [&str; 28] = [
    "hole", "holes", "nine", "front", "back", "half", "not", "no", "never", "without", "except", "excluded", "ignore", "ignored", "void", "dnf", "wd", "plus", "minus", "negative", "net", "stableford", "points",
    "pcc", "par", "slope", "rating", "penalty",
];

fn remark(text: &str) -> Result<(), String> {
    let known = |w: &str| CHANGES.contains(&w.to_lowercase().as_str());
    if text.contains(|c: char| c.is_ascii_digit()) || text.split(|c: char| !c.is_alphanumeric()).any(known) {
        return Err(format!("the remark {} can change what the numbers mean. Remove the remark, or leave out this round. Only 18-hole rounds are supported.", quote(text)));
    }
    Ok(())
}

/// Takes off remarks behind the values: `# home course` up to the end of the line, and
/// `(home course)` at the end or in front of a comma or semicolon.
fn without_remarks(line: &str, found: &mut Vec<String>) -> Result<String, String> {
    let digit = |t: &str| t.contains(|c: char| c.is_ascii_digit());
    let word = |t: &str| t.contains(char::is_alphabetic);
    let mut add = |text: &str| {
        let text = quote(text);
        if !found.contains(&text) {
            found.push(text);
        }
    };
    let mut rest = line;
    if let Some((head, tail)) = line.split_once('#').filter(|(head, tail)| digit(head) && word(tail)) {
        remark(tail)?;
        add(tail);
        rest = head.trim_end();
    }
    let mut kept = String::new();
    while let Some((head, tail)) = rest.split_once('(') {
        let Some((inside, after)) = tail.split_once(')') else { break };
        kept.push_str(head);
        let last = after.trim_start().is_empty() || after.trim_start().starts_with([',', ';']);
        if last && word(inside) && digit(&kept) {
            remark(inside)?;
            add(inside);
            kept.truncate(kept.trim_end().len());
        } else {
            kept.push_str(&rest[head.len()..rest.len() - after.len()]);
        }
        rest = after;
    }
    kept.push_str(rest);
    Ok(kept)
}

fn remarks_note(found: &[String], notes: &mut Vec<String>) {
    if !found.is_empty() {
        let more = if found.len() > 5 { format!(" and {} more", found.len() - 5) } else { String::new() };
        notes.push(format!("Not used: the remarks behind the values: {}{more}.", found.iter().take(5).cloned().collect::<Vec<_>>().join(", ")));
    }
}

fn size(field: &str, text: &str) -> Result<(), String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{field}: The text is longer than {MAX_CHARS} characters. Only the latest 20 rounds count, so enter those."));
    }
    Ok(())
}

/// One number as decimal text, or None. No words, signs or units. `1.` is not a number here: it
/// is the number of a list, or a value with a space in it by mistake.
fn plain(cell: &str) -> Option<String> {
    if cell.ends_with(['.', ',']) || !cell.chars().all(|c| c.is_ascii_digit() || ".,+-−–".contains(c)) {
        return None;
    }
    number_text::read(cell).ok().map(|n| n.plain)
}

/// A number in units of 1/10^places, or None if it has more decimals or is very large.
fn scaled(plain: &str, places: usize) -> Option<i64> {
    let (whole, fraction) = plain.split_once('.').unwrap_or((plain, ""));
    let fraction = fraction.trim_end_matches('0');
    if fraction.len() > places || whole.len() > 9 {
        return None;
    }
    format!("{whole}{fraction:0<places$}").parse().ok()
}

/// The number in a list mark: `1.`, `1)` or `(1)`.
fn list_number(word: &str) -> Option<usize> {
    let digits = match word.strip_suffix(')') {
        Some(rest) => rest.strip_prefix('(').unwrap_or(rest),
        None => word.strip_suffix('.')?,
    };
    if digits.is_empty() || digits.len() > 3 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}
