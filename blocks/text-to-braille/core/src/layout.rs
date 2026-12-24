//! Lines of cells: folding to the width of an embosser, and the output formats.
use crate::table;
use crate::write::Word;
use crate::Format;

fn cells(text: &str) -> usize {
    text.chars().count()
}

/// Adds the line, folded between words. Returns true if a word had to be divided.
pub fn fold(words: &[Word], width: usize, result: &mut Vec<String>) -> bool {
    let mut line = String::new();
    let mut used = 0;
    let mut divided = false;
    for word in words {
        let mut length: usize = word.iter().map(|piece| cells(piece)).sum();
        if used > 0 && width > 0 && used + 1 + length > width {
            result.push(std::mem::take(&mut line));
            used = 0;
        }
        if used > 0 {
            line.push(' ');
            used += 1;
        }
        let mut pieces = word.as_slice();
        while width > 0 && length > width {
            let (count, taken) = division(pieces, width - 1);
            let mut part = pieces[..count].concat();
            // After a hyphen or dash no other sign is needed.
            if !part.ends_with('⠤') {
                part.push('⠐');
                divided = true;
            }
            result.push(part);
            pieces = &pieces[count..];
            length -= taken;
        }
        line.push_str(&pieces.concat());
        used += length;
    }
    result.push(line);
    divided
}

/// How many pieces go on the line, and their cells: up to the last comma, hyphen or slash
/// that fits (6.10.2), or else as many as fit.
fn division(pieces: &[String], room: usize) -> (usize, usize) {
    let mut taken = 0;
    let mut best = None;
    let mut count = 0;
    for piece in pieces {
        let length = cells(piece);
        if taken + length > room && count > 0 {
            break;
        }
        taken += length;
        count += 1;
        if matches!(piece.as_str(), "⠂" | "⠤" | "⠠⠤" | "⠸⠌") {
            best = Some((count, taken));
        }
    }
    best.unwrap_or((count, taken))
}

pub fn format(lines: &[String], format: Format) -> String {
    let lines: Vec<String> = match format {
        Format::Unicode => return lines.join("\n"),
        Format::Brf => lines.iter().map(|l| l.chars().map(|c| if c == ' ' { c } else { table::braille_ascii(c) }).collect()).collect(),
        Format::Dots => lines.iter().map(|l| l.split(' ').map(word_dots).collect::<Vec<_>>().join(" ")).collect(),
    };
    lines.join("\n")
}

fn word_dots(word: &str) -> String {
    word.chars().map(table::dots).collect::<Vec<_>>().join("-")
}
