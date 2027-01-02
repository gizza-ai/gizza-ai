//! A list of ready differentials: numbers with commas, spaces, semicolons, tabs or line breaks.
use super::table::{differential_header, table_row};
use super::{label, list_number, pipes, plain, quote, remarks_note, scaled, size, unwrap, without_remarks};
use crate::MAX_ROUNDS;

const EXAMPLE: &str = "Write for example 11.9, 14.2, 9.8.";
const NAMES: [&str; 6] = ["differential", "differentials", "score differential", "score differentials", "diff", "diffs"];

pub fn differentials(text: &str, notes: &mut Vec<String>) -> Result<Vec<i64>, String> {
    size("differentials", text)?;
    read(text, notes).map_err(|e| format!("differentials: {e}"))
}

fn read(text: &str, notes: &mut Vec<String>) -> Result<Vec<i64>, String> {
    let text = pipes(unwrap(text, &NAMES, notes))?;
    let text = match text.split_once('\n') {
        Some((line, rest)) if label(line, &NAMES) == Some(false) => rest.trim().to_string(),
        Some((line, rest)) if line.contains(char::is_alphabetic) && !line.contains(|c: char| c.is_ascii_digit()) => column(line, rest, notes)?,
        _ => {
            let mut remarks = Vec::new();
            let lines = text.lines().map(|l| without_remarks(l, &mut remarks)).collect::<Result<Vec<_>, _>>()?;
            remarks_note(&remarks, notes);
            lines.join("\n")
        }
    };
    let text = without_marks(&text, notes)?;
    let text = without_list_numbers(&text, notes);
    let (tokens, widths) = split(&text, notes)?;
    if tokens.len() > MAX_ROUNDS {
        return Err(format!("There are more than {MAX_ROUNDS} values. Only the latest 20 count, so enter those."));
    }
    let mut all = Vec::new();
    let mut rounded = false;
    for token in &tokens {
        let value = value(token)?;
        rounded |= value % 100_000 != 0;
        all.push(crate::half_up(value, 100_000));
    }
    if all.is_empty() {
        return Err(format!("There are no values. {EXAMPLE}"));
    }
    other_columns(&tokens, &widths)?;
    if all.iter().all(|v| *v >= 550) && tokens.iter().all(|t| !t.contains(['.', ','])) {
        return Err("These look like scores: every value is a whole number of 55 or more. Enter score, Course Rating and Slope Rating in the field rounds.".into());
    }
    if rounded {
        notes.push("Differentials with more than one decimal were first rounded to the nearest tenth, with .05 upwards (Rule 5.1).".into());
    }
    Ok(all)
}

/// The column Differential of a table with headings, one value per line.
fn column(headings: &str, rows: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let table = differential_header(headings).map_err(|e| format!("Line 1: {e}"))?;
    let mut values = Vec::new();
    for (i, line) in rows.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let at = |e: String| format!("Line {}: {e}", i + 2);
        let (row, _) = table_row(line, &table).map_err(at)?;
        let cell = row.concat();
        if plain(cell.trim_end_matches('*').trim_end()).is_none() {
            return Err(at(format!("{} in the column Differential is not a number, such as 11.9. Leave out rounds without a differential.", quote(&cell))));
        }
        values.push(cell);
    }
    if !table.ignored.is_empty() {
        let dates = if table.ignored.iter().any(|n| n.eq_ignore_ascii_case("date")) { " The order of the rounds is not taken from a date." } else { "" };
        notes.push(format!("Only the column Differential was used. Not used: {}.{dates}", table.ignored.join(", ")));
    }
    Ok(values.join("\n"))
}

/// In millionths.
fn value(token: &str) -> Result<i64, String> {
    if token.starts_with('+') {
        return Err(format!("{} can mean better or worse than the Course Rating. Write -1.2 for a round below the rating, and 1.2 for one above it.", quote(token)));
    }
    if token.ends_with(['.', ',']) {
        return Err(format!("{} ends with a decimal mark. Write a differential without a space in it, such as 11.9, and leave out the numbers of a list.", quote(token)));
    }
    let value = plain(token).and_then(|p| scaled(&p, 6)).ok_or_else(|| format!("{} is not a differential. {EXAMPLE} Scores with a rating and slope go in the field rounds.", quote(token)))?;
    if !(-20_000_000..=100_000_000).contains(&value) {
        return Err(format!("{} is not from -20 to 100. Scores with a rating and slope go in the field rounds.", quote(token)));
    }
    Ok(value)
}

/// Takes off bullets, and the asterisks that a scoring record puts at the rounds that count.
fn without_marks(text: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let mut lines = Vec::new();
    let mut bullets = false;
    for line in text.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix(['-', '−', '–']).filter(|r| r.starts_with(char::is_whitespace)) {
            return Err(format!("The mark in front of {} can be a bullet or a minus sign. Write {} or -{1}.", quote(line), rest.trim()));
        }
        let rest = line.strip_prefix(['•', '·']);
        bullets |= rest.is_some();
        lines.push(rest.unwrap_or(line));
    }
    let text = lines.join("\n");
    let edge = |c: Option<&char>| c.is_none_or(|c| c.is_whitespace() || ",;".contains(*c));
    let digit = |c: Option<&char>| c.is_some_and(|c| c.is_ascii_digit());
    let chars: Vec<char> = text.chars().collect();
    let mut stars = false;
    let mut kept = String::new();
    for (i, c) in chars.iter().enumerate() {
        let (before, after) = (i.checked_sub(1).and_then(|i| chars.get(i)), chars.get(i + 1));
        if *c == '*' && ((edge(before) && (edge(after) || digit(after))) || (digit(before) && edge(after))) {
            stars = true;
            kept.push(' ');
        } else {
            kept.push(*c);
        }
    }
    if bullets {
        notes.push("Not used: the bullets in front of the values.".into());
    }
    if stars {
        notes.push("Not used: the asterisks. Which differentials count is worked out here from all values.".into());
    }
    Ok(kept)
}

/// `1. 11.9` and `2. 14.2`, on lines or behind each other: a list with numbers, if they count up
/// from 1 and each has one value. At least one value needs decimals, as `1. 9 2. 3` can also be
/// 1.9 and 2.3 with spaces by mistake. Otherwise nothing changes, and `1.` is refused as a value.
fn without_list_numbers(text: &str, notes: &mut Vec<String>) -> String {
    let words: Vec<&str> = text.split_whitespace().filter(|w| !matches!(*w, "," | ";")).collect();
    let is_list = words.len() >= 4
        && words.len() % 2 == 0
        && words.iter().step_by(2).enumerate().all(|(i, w)| list_number(w) == Some(i + 1))
        && words.iter().skip(1).step_by(2).all(|w| list_number(w).is_none())
        && words.iter().skip(1).step_by(2).any(|w| w.trim_end_matches([',', ';']).contains(['.', ',']));
    if !is_list {
        return text.to_string();
    }
    notes.push(format!("Not used: the list numbers 1 to {}.", words.len() / 2));
    let line = |l: &str| l.split_whitespace().filter(|w| list_number(w).is_none()).collect::<Vec<_>>().join(" ");
    text.lines().map(line).collect::<Vec<_>>().join("\n")
}

fn unclear(text: &str) -> String {
    format!("In {} a comma can separate two values or be a decimal mark. Use a decimal point, and a space after each comma between values: 11.9, 14.2, 9.8.", quote(text))
}

/// Whether a comma in this text without spaces can be a decimal mark (`10,5`) or separate
/// thousands (`1,234.5`). The second answer is true for thousands.
fn doubtful_comma(chunk: &str) -> (bool, bool) {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let pieces: Vec<&str> = chunk.split(',').collect();
    let mut found = (false, false);
    for pair in pieces.windows(2) {
        if !digits(pair[0].trim_start_matches(['-', '−', '–', '+'])) {
            continue;
        }
        found.0 |= digits(pair[1]);
        found.1 |= pair[1].split_once('.').is_some_and(|(w, f)| w.len() == 3 && digits(w) && digits(f));
    }
    found
}

/// The values, and how many there are on each line.
fn split<'a>(text: &'a str, notes: &mut Vec<String>) -> Result<(Vec<&'a str>, Vec<usize>), String> {
    let gap = |c: char| c.is_whitespace() || c == ';';
    let points = text.contains('.');
    let mut decimal_commas = false;
    let mut separators = false;
    for line in text.lines() {
        let chunks: Vec<&str> = line.split(gap).map(|c| c.trim_matches(',')).filter(|c| !c.is_empty()).collect();
        for chunk in &chunks {
            match doubtful_comma(chunk) {
                (false, false) => {}
                (_, false) if !points => decimal_commas = true,
                // 12.4,9.5,14,10: the line has only commas, and a point is the decimal mark.
                (_, false) if chunks.len() == 1 && chunk.contains('.') => separators = true,
                _ => return Err(unclear(chunk)),
            }
        }
    }
    let mut tokens = Vec::new();
    let mut widths = Vec::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let empty = || format!("There is an empty place in {}. {EXAMPLE}", quote(line));
        let before = tokens.len();
        let parts: Vec<&str> = line.split([';', '\t']).map(str::trim).collect();
        for (i, part) in parts.iter().enumerate() {
            if part.is_empty() {
                if i + 1 == parts.len() {
                    continue;
                }
                return Err(empty());
            }
            if decimal_commas {
                tokens.extend(with_decimal_commas(part)?);
                continue;
            }
            for piece in part.strip_suffix(',').unwrap_or(part).split(',') {
                if piece.trim().is_empty() {
                    return Err(empty());
                }
                let words: Vec<&str> = piece.split_whitespace().collect();
                // 11 .9 is 11.9 with a space by mistake, or two values.
                if let Some(pair) = words.windows(2).find(|w| w[1].starts_with('.') && !w[0].contains('.')) {
                    return Err(format!("{} has a space before the decimal point. Write {}, or 0{} for a value of its own.", quote(&pair.join(" ")), pair.concat(), pair[1]));
                }
                tokens.extend(words);
            }
        }
        widths.push(tokens.len() - before);
    }
    if decimal_commas {
        if tokens.len() < 2 || tokens.iter().any(|t| t.split_once(',').is_some_and(|(_, f)| f.len() != 1)) {
            return Err(unclear(text));
        }
        notes.push("A comma between two digits was read as a decimal mark: 11,9 is 11.9.".into());
    }
    if separators {
        notes.push("Every comma was read as a separator between two values, and the point as the decimal mark.".into());
    }
    Ok((tokens, widths))
}

/// `11,9 14,2 9,8` or `11,9, 14,2, 9,8`: between the values is a space, or everywhere a comma.
fn with_decimal_commas(part: &str) -> Result<Vec<&str>, String> {
    let mut values: Vec<&str> = Vec::new();
    // For each gap between two values: the number of commas in it.
    let mut gaps = Vec::new();
    let mut commas = 0;
    for word in part.split_whitespace() {
        let value = word.trim_end_matches(',');
        if value.starts_with(',') {
            return Err(unclear(part));
        }
        if !value.is_empty() {
            if !values.is_empty() {
                gaps.push(commas);
            }
            commas = 0;
            values.push(value);
        }
        commas += word.len() - value.len();
    }
    if gaps.iter().any(|g| *g > 1) || commas > 1 || part.starts_with(',') {
        return Err(format!("There is an empty place in {}. {EXAMPLE}", quote(part)));
    }
    // 11, 9 14,2: a comma only here is a decimal comma with a space by mistake, or a separator.
    if gaps.windows(2).any(|g| g[0] != g[1]) {
        return Err(unclear(part));
    }
    Ok(values)
}

/// Row numbers, or other columns of a table, between the differentials.
fn other_columns(tokens: &[&str], widths: &[usize]) -> Result<(), String> {
    let is_whole = |t: &&str| !t.contains(['.', ',']);
    if tokens.len() >= 4 && tokens.len() % 2 == 0 {
        let column = |c: usize| tokens.iter().skip(c).step_by(2);
        for (numbers, others) in [(0, 1), (1, 0)] {
            let n: Option<Vec<i64>> = column(numbers).map(|t| t.parse().ok()).collect();
            let Some(n) = n else { continue };
            let counts = |step: i64| n.windows(2).all(|w| w[1] - w[0] == step);
            let from_one = n[0] == 1 && counts(1);
            if (from_one && numbers == 0) || ((n.len() > 2 || from_one) && (counts(1) || counts(-1)) && column(others).all(|t| !is_whole(t))) {
                return Err(format!("Every second value is a row number: {}, {} and so on. Remove the row numbers.", n[0], n[1]));
            }
        }
    }
    // Lines of the same length with whole numbers in one column and decimals in another: a table.
    let width = widths[0];
    if widths.len() > 1 && width > 1 && widths.iter().all(|n| *n == width) {
        let column = |c: usize| tokens.iter().skip(c).step_by(width);
        // 01.05 or 12.31: day and month. A list of differentials with two decimals has them everywhere.
        let date = |t: &&str| {
            let parts = t.split_once('.').filter(|(a, b)| a.len() <= 2 && b.len() == 2);
            let Some((Ok(a), Ok(b))) = parts.map(|(a, b)| (a.parse::<u32>(), b.parse::<u32>())) else { return false };
            (1..=31).contains(&a) && (1..=12).contains(&b) || (1..=12).contains(&a) && (1..=31).contains(&b)
        };
        if (0..width).any(|c| column(c).all(date)) && (0..width).any(|c| !column(c).any(date)) {
            return Err(format!("\"{}\" and the other values in that column look like dates. Remove the dates, so that only the differentials are left.", tokens[(0..width).find(|c| column(*c).all(date)).unwrap_or(0)]));
        }
        if (0..width).any(|c| column(c).all(is_whole)) && (0..width).any(|c| column(c).all(|t| !is_whole(t))) {
            return Err("This looks like a table with other columns. Enter only the differentials, or put the scores, ratings and slopes in the field rounds.".into());
        }
    }
    Ok(())
}
