//! Splits pasted text into two columns of cells. What a comma is, a separator or part of a
//! number, is decided for the whole text.
use crate::cells::{is_missing, number_unit, quote, Cell};

pub struct Split {
    pub x: Vec<Cell>,
    pub y: Vec<Cell>,
    pub names: [Option<String>; 2],
    /// How the text was read, for the result.
    pub how: String,
    pub notes: Vec<String>,
    /// What `Cell::at` counts.
    pub place: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Sep {
    Tab,
    Semicolon,
    Pipe,
    Comma,
    Space,
}

impl Sep {
    fn name(self) -> &'static str {
        match self {
            Sep::Tab => "tab",
            Sep::Semicolon => "semicolon",
            Sep::Pipe => "|",
            Sep::Comma => "comma",
            Sep::Space => "space",
        }
    }
}

const PAIRS: &str = "Write one pair per line, such as 1.5, 2 or 1,5; 2";

/// Line ends of all systems, a byte order mark, and \n typed as two characters in a shell.
pub fn clean(text: &str) -> String {
    let t = text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n").replace('，', ",").replace('；', ";");
    let t: String = t.chars().map(|c| if ('０'..='９').contains(&c) { char::from(b'0' + (c as u32 - '０' as u32) as u8) } else { c }).collect();
    if t.contains('\n') || !t.contains("\\n") { t } else { t.replace("\\n", "\n").replace("\\t", "\t") }
}

fn starts_number(t: &str) -> bool {
    let t = t.trim_start_matches(['"', '-', '−', '–', '+', '$', '€', '£', '¥', '₹', '(', '[']);
    t.trim_start_matches(['.', ',']).starts_with(|c: char| c.is_ascii_digit())
}

fn has_number(line: &str) -> bool {
    line.split(['\t', ';', '|', ',', ' ']).any(starts_number)
}

/// Cells of one line. A cell in double quotes can have the separator in it.
fn split(line: &str, sep: Sep) -> Vec<String> {
    let mark = match sep {
        Sep::Tab => '\t',
        Sep::Semicolon => ';',
        Sep::Pipe => return line.trim().trim_start_matches('|').trim_end().split('|').map(|c| c.trim().to_string()).collect(),
        Sep::Comma => ',',
        Sep::Space => return line.split([' ', '\t']).filter(|c| !c.is_empty()).map(|c| c.trim_matches('"').to_string()).collect(),
    };
    let (mut out, mut cell, mut quoted) = (Vec::new(), String::new(), false);
    for c in line.chars() {
        if c == '"' && (quoted || cell.trim().is_empty()) {
            quoted = !quoted;
        } else if c == mark && !quoted {
            out.push(std::mem::take(&mut cell).trim().to_string());
        } else {
            cell.push(c);
        }
    }
    out.push(cell.trim().to_string());
    out
}

/// `1,000` or `1,050,2` split at commas leaves `000` and `050`.
fn cut_thousands(lines: &[(usize, &str)]) -> Result<(), String> {
    for (_, line) in lines.iter().filter(|l| !l.1.contains('"')) {
        let parts: Vec<&str> = line.split(',').map(str::trim_end).collect();
        for w in parts.windows(2) {
            let end = w[1].len() == 3 && w[1].starts_with('0') && w[1].bytes().all(|b| b.is_ascii_digit());
            let front = w[0].trim_start_matches(['-', '$', '€', '£', ' ']);
            if end && (1..=3).contains(&front.len()) && !front.starts_with('0') && front.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("“{},{}” looks like one number with a thousands separator, but the commas are also between the values. Write {front}{} without the comma, or put a semicolon between the values.", w[0].trim(), w[1], w[1]));
            }
        }
    }
    Ok(())
}

/// `1,500,2,300` can be 4 values or 1500 and 2300. In data around 100 (`98,100,105,110`) the
/// pattern comes by chance, so most of the first parts must be short.
fn alternating(cells: &[String]) -> bool {
    let digits = |c: &String, sizes: std::ops::RangeInclusive<usize>| sizes.contains(&c.len()) && !c.starts_with('0') && c.bytes().all(|b| b.is_ascii_digit());
    let pairs = cells.chunks(2).all(|p| p.len() == 2 && digits(&p[0], 1..=3) && digits(&p[1], 3..=3));
    let short = cells.iter().step_by(2).filter(|c| c.len() < 3).count();
    cells.len() >= 4 && pairs && 4 * short > cells.len()
}

/// Values that are not clear in only one of two lists are clear from the length of the other.
fn both_unclear(a: &[String], b: &[String]) -> Result<(), String> {
    if alternating(a) && (alternating(b) || a.len() != b.len()) {
        return Err(format!("It is not clear if {} and {} are two values or the number {}{}. Put each value on its own line, or write a semicolon between the values.", a[0], a[1], a[0], a[1]));
    }
    Ok(())
}

/// Decides between comma and space. `list` is for one column, where `1,5` on a line is one value.
fn comma_or_space(lines: &[(usize, &str)], list: bool) -> Result<Sep, String> {
    let with: Vec<&(usize, &str)> = lines.iter().filter(|l| l.1.contains(',')).collect();
    if 2 * with.len() < lines.len() || with.is_empty() {
        // Some commas in a table with spaces: 1 2,5
        return Ok(Sep::Space);
    }
    if with.iter().any(|l| l.1.contains('"')) {
        return Ok(Sep::Comma);
    }
    let mut spaced = false;
    for (at, line) in &with {
        let c: Vec<char> = line.trim().trim_end_matches(',').chars().collect();
        let tight = (1..c.len().saturating_sub(1)).any(|i| c[i] == ',' && c[i - 1].is_ascii_digit() && c[i + 1].is_ascii_digit());
        let loose = (0..c.len()).any(|i| c[i] == ',' && (c.get(i + 1).is_some_and(|n| n.is_whitespace()) || i > 0 && c[i - 1].is_whitespace()));
        if tight && loose {
            return Err(format!("Line {at} has commas with and without a space: {}. It is not clear which ones are inside a number. Put a semicolon between the values, and leave out thousands separators.", quote(line)));
        }
        spaced |= loose;
    }
    if spaced {
        return Ok(Sep::Comma);
    }
    // All commas are tight: 1,2 or 1,5 2,5
    let values = |l: &str| l.split_whitespace().filter(|t| starts_number(t)).count();
    let several = lines.iter().filter(|l| values(l.1) >= 2).count();
    if list {
        let tokens = || with.iter().flat_map(|l| l.1.split_whitespace());
        let most = tokens().map(|t| t.matches(',').count()).max().unwrap_or(0);
        if most >= 2 && lines.len() + several > 1 && tokens().all(|t| number_unit(t).is_some()) {
            return Err(format!("{} can be one number with thousands separators or several values. Put each value on its own line, without commas.", quote(with[0].1)));
        }
        let one = lines.len() == 1 && several == 0;
        return Ok(if most >= 2 || one { Sep::Comma } else { Sep::Space });
    }
    if 2 * several < lines.len() {
        return Ok(Sep::Comma);
    }
    // 1,5 200 can be 1.5 and 200, or 1 and 5200.
    let both = |l: &str| {
        let parts: Vec<&str> = l.split(',').collect();
        parts.len() == 2 && parts.iter().all(|p| number_unit(p).is_some())
    };
    if lines.iter().all(|l| both(l.1)) {
        return Err(format!("Line {}: {} can be split at the comma or at the space. Write a semicolon between x and y.", lines[0].0, quote(lines[0].1)));
    }
    Ok(Sep::Space)
}

/// Points such as (1, 2), (3, 4) or [[1, 2], [3, 4]] as lines.
fn points(t: &str) -> Option<String> {
    let t = t.trim();
    let inner = t.strip_prefix(['[', '(', '{']).map(str::trim_start).filter(|i| i.starts_with(['[', '(', '{'])).unwrap_or(t);
    if !inner.starts_with(['(', '[', '{']) {
        return None;
    }
    let mut out = String::new();
    for part in inner.split(['(', '[', '{']).skip(1) {
        let (point, after) = part.split_once([')', ']', '}'])?;
        if after.chars().any(|c| !(c.is_whitespace() || ",;)]}".contains(c))) {
            return None;
        }
        out += &point.replace('\n', " ");
        out.push('\n');
    }
    (out.matches('\n').count() > 1).then_some(out)
}

/// A name in front of values: `x: 1, 2`, `x <- c(1, 2)`, `Heights in 2020: 150, 160`.
/// A name with a number in it is only taken if it cannot be a value or a time.
fn label(t: &str) -> Option<(&str, &str)> {
    let (name, rest) = t.split_once("<-").or_else(|| t.split_once([':', '=']))?;
    let n = name.trim();
    if n.is_empty() || n.contains('\n') || n.chars().count() > 60 {
        return None;
    }
    if has_number(n) {
        let word = n.split_whitespace().next().unwrap_or("");
        let names_it = !starts_number(word) && !is_missing(word) && n.contains(char::is_alphabetic) && !n.contains(['\t', ';', '|', ',']);
        // “at 12:30, 13” and “a 1: 5, b 2: 6”
        let before = name.bytes().rev().take_while(u8::is_ascii_digit).count();
        let after = rest.bytes().take_while(u8::is_ascii_digit).count();
        if !names_it || (1..=2).contains(&before) && after == 2 || rest.contains([':', '=']) {
            return None;
        }
    }
    Some((n, rest.trim_start_matches(' ')))
}

/// “about 5” is a value and not a name.
fn rounded(cell: &str) -> bool {
    let low = cell.to_lowercase();
    low.split_once([' ', '.']).is_some_and(|(word, rest)| matches!(word, "about" | "approx" | "approximately" | "around" | "ca" | "circa" | "nearly" | "roughly" | "~") && has_number(rest))
}

/// Takes `x = [` and `]` off a list, and `c(` of R.
fn bare(t: &str) -> (&str, Option<String>) {
    let t = t.trim_matches(' ');
    let (name, t) = label(t).map_or((None, t), |(n, rest)| (Some(n.to_string()), rest));
    let open = ["c(", "[", "(", "{"].iter().find_map(|o| t.strip_prefix(o));
    match open.and_then(|o| o.trim_end().strip_suffix([')', ']', '}'])) {
        Some(inner) => (inner, name),
        None => (t, name),
    }
}

/// Takes remarks such as `# second run` off the ends of lines with numbers.
fn without_remarks(text: &str, notes: &mut Vec<String>) -> String {
    let mut removed: Vec<&str> = Vec::new();
    let lines: Vec<&str> = text
        .split('\n')
        .map(|line| match line.find(" #") {
            // Not “1 #N/A” and not “1 # 2”
            Some(i) if line[i + 2..].starts_with(' ') && line[i..].contains(char::is_alphabetic) && has_number(&line[..i]) => {
                removed.push(line[i..].trim());
                line[..i].trim_end_matches(' ')
            }
            _ => line,
        })
        .collect();
    if let Some(first) = removed.first() {
        notes.push(format!("Taken as a remark and not as a value: {}{}.", quote(first), if removed.len() > 1 { ", …" } else { "" }));
    }
    lines.join("\n")
}

/// Words at the first or last value of a list usually belong to the whole list
/// (`about 1, 2, 3`, `150, 160, 170 cm`). Leaving that value out would lose good data.
fn clear_ends(cells: &[String], field: &str) -> Result<(), String> {
    let number = |c: &str| number_unit(c).is_some();
    let with_unit = |c: &String| number_unit(c).is_some_and(|u| !u.is_empty());
    let (numbers, units) = (cells.iter().filter(|c| number(c)).count(), cells.iter().filter(|c| with_unit(c)).count());
    // Without any number there is a better message later.
    if numbers == 0 {
        return Ok(());
    }
    let unclear = |c: &String| {
        if number(c) {
            // The same as in cells.rs: a unit at less than half of the values is a remark.
            return with_unit(c) && 2 * units < numbers;
        }
        let parts: Vec<&str> = c.split([' ', '\t', ':', '=']).filter(|p| !p.is_empty()).collect();
        // “< 5” is no value.
        parts.len() > 1 && !c.starts_with(['<', '>', '≤', '≥']) && parts.iter().any(|p| number(p))
    };
    match [cells.first(), cells.last()].into_iter().flatten().find(|c| unclear(c)) {
        Some(c) => Err(format!("{field}: {} is not a plain number, and it is not clear if the rest belongs to this value or to the whole list. Write only the number, or NA to leave this value out. A name can stand in front with a colon if it does not start with a number, such as “Height 2020: 150, 160”.", quote(c))),
        None => Ok(()),
    }
}

/// A line of names: text, no number, and not only missing values.
fn heading(cells: &[String], next: Option<&Vec<String>>) -> bool {
    let number = |(i, c): (usize, &String)| match number_unit(c) {
        // “2nd test” above plain numbers is a name, “5 kg” above “6 kg” a value.
        Some(unit) => unit.is_empty() || next.and_then(|n| n.get(i)).and_then(|n| number_unit(n)).as_ref() == Some(&unit),
        None => false,
    };
    !cells.iter().enumerate().any(number) && cells.iter().any(|c| !is_missing(c))
}

fn heading_note(lines: &[String]) -> String {
    let shown: Vec<String> = lines.iter().take(3).map(|l| quote(l)).collect();
    format!("Taken as a heading and not as a value: {}{}.", shown.join(", "), if lines.len() > 3 { ", …" } else { "" })
}

/// Two columns, or two rows, in one text.
pub fn table(text: &str) -> Result<Split, String> {
    let mut notes = Vec::new();
    let text = without_remarks(&clean(text), &mut notes);
    let (text, place) = points(&text).map_or((text, "line"), |p| (p, "pair"));
    let rule = |l: &str| l.matches('-').count() > 2 && l.chars().all(|c| "|-:+= \t".contains(c));
    let lines: Vec<(usize, &str)> = text.lines().enumerate().map(|(i, l)| (i + 1, l)).filter(|l| !l.1.trim().is_empty() && !rule(l.1)).collect();
    let numeric: Vec<(usize, &str)> = lines.iter().copied().filter(|l| has_number(l.1)).collect();
    if numeric.is_empty() {
        return Err(format!("There are no numbers in the data. {PAIRS}."));
    }
    if numeric.len() == 1 {
        return Err(format!("All values are on one line: {}. {PAIRS}. For two separate lists use the fields x and y.", quote(numeric[0].1)));
    }
    let common = |c: char| 2 * numeric.iter().filter(|l| l.1.contains(c)).count() >= numeric.len();
    let sep = match ['\t', ';', '|'].into_iter().find(|c| common(*c)) {
        Some('\t') => Sep::Tab,
        Some(';') => Sep::Semicolon,
        Some(_) => Sep::Pipe,
        None => comma_or_space(&numeric, false)?,
    };
    if sep == Sep::Comma {
        cut_thousands(&numeric)?;
    }
    let mut rows: Vec<(usize, Vec<String>)> = lines.iter().map(|l| (l.0, split(l.1, sep))).collect();
    let mut names = [None, None];
    let count = (0..rows.len()).take_while(|i| heading(&rows[*i].1, rows.get(i + 1).map(|r| &r.1))).count();
    let heads: Vec<_> = rows.drain(..count).collect();
    if !heads.is_empty() {
        notes.push(heading_note(&lines[..count].iter().map(|l| l.1.trim().to_string()).collect::<Vec<_>>()));
    }
    let hint = match sep {
        Sep::Comma => " If a comma is part of a number, put a semicolon or tab between the columns.",
        Sep::Space if numeric.iter().any(|l| l.1.contains(',')) => " The lines were split at the spaces, with each comma as a part of a number. If that is wrong, put a semicolon or tab between the columns.",
        _ => "",
    };
    if let [(_, a), (_, b)] = &mut rows[..] {
        if a.len() > 2 && b.len() > 2 {
            return two_rows([std::mem::take(a), std::mem::take(b)], sep, notes);
        }
    }
    // “Heights in 2020: 150, 50” in front of the first pair only
    if rows.iter().skip(1).all(|r| r.1.iter().all(|c| !c.contains([':', '=']))) {
        if let Some((name, rest)) = rows.first().and_then(|r| label(r.1.first()?)).filter(|(_, rest)| number_unit(rest).is_some()) {
            notes.push(heading_note(&[name.to_string()]));
            let rest = rest.to_string();
            rows[0].1[0] = rest;
        }
    }
    // Columns without any content, such as after a last semicolon, do not count.
    let widest = rows.iter().map(|r| r.1.len()).max().unwrap_or(0);
    let mut filled = vec![false; widest];
    for (_, row) in &rows {
        for (f, c) in filled.iter_mut().zip(row) {
            *f |= !c.is_empty();
        }
    }
    let used: Vec<usize> = (0..widest).filter(|i| filled[*i]).collect();
    if used.len() > 2 {
        return Err(too_many(&rows, used.len(), hint));
    }
    let [i, j] = used[..] else {
        return Err(format!("There is only one column. {PAIRS}. For two separate lists use the fields x and y."));
    };
    if let Some((_, head)) = heads.last().filter(|h| h.1.len() == widest) {
        names = [i, j].map(|k| head.get(k).filter(|c| !is_missing(c)).cloned());
    }
    let cells = |k: usize| rows.iter().map(|r| Cell { text: r.1.get(k).cloned().unwrap_or_default(), at: r.0 }).collect::<Vec<_>>();
    let (x, y) = (cells(i), cells(j));
    comma_note(sep, &[&x, &y], &mut notes);
    let like_thousands = |(a, b): (&Cell, &Cell)| alternating(&[&a.text, &b.text, &a.text, &b.text].map(String::clone));
    if matches!(sep, Sep::Comma | Sep::Space) && x.iter().zip(&y).all(like_thousands) {
        notes.push(format!("Each line has two values: {} is x = {} and y = {}, not one number with a thousands separator.", quote(lines[count].1.trim()), x[0].text, y[0].text));
    }
    Ok(Split { x, y, names, how: format!("two columns, separated by a {}", sep.name()), notes, place })
}

/// The message for more than two columns. It says what most lines have.
fn too_many(rows: &[(usize, Vec<String>)], columns: usize, hint: &str) -> String {
    let counts: Vec<usize> = rows.iter().map(|r| r.1.iter().filter(|c| !c.is_empty()).count()).collect();
    let Some(i) = counts.iter().position(|n| *n > 2) else {
        return format!("The values are in {columns} different columns. Put x and y in the same two columns on every line.");
    };
    let most = |f: fn(usize) -> bool| 2 * counts.iter().filter(|n| f(**n)).count() > counts.len();
    let (what, advice) = if most(|n| n > 2) {
        ("The data have more than two columns", "Keep only the two columns to compare, one pair per line.")
    } else if most(|n| n == 2) {
        ("Most lines have two values, but not all", "Keep only the two columns to compare, one pair per line.")
    } else if most(|n| n == 1) {
        ("Most lines have only one value, but not all", "Write one pair per line, or put two separate lists in the fields x and y.")
    } else {
        ("The lines have different numbers of values", "Write one pair per line, or put two separate lists in the fields x and y.")
    };
    format!("{what}: line {} has {}. {advice}{hint}", rows[i].0, counts[i])
}

/// Says that 1,5 is 1.5 where the comma could also have been a separator.
fn comma_note(sep: Sep, cells: &[&[Cell]], notes: &mut Vec<String>) {
    let inside = |c: &&Cell| c.text.matches(',').count() == 1 && !c.text.contains('.') && number_unit(&c.text).is_some();
    let Some(c) = cells.iter().flat_map(|c| c.iter()).find(inside).filter(|_| sep == Sep::Space) else { return };
    let (whole, fraction) = c.text.split_once(',').unwrap_or((&c.text, ""));
    // 1,500 gets its own note, when it is clear how it was read.
    if fraction.bytes().take_while(u8::is_ascii_digit).count() != 3 || whole.trim_start_matches('-').starts_with('0') {
        notes.push(format!("The commas are inside the numbers: {} was read as {whole}.{fraction}, not as two values.", quote(&c.text)));
    }
}

/// Takes the name off the front of a row: “x: 1” or a name in a cell of its own, which is
/// left if `keep` is set.
fn row_name(row: &mut Vec<String>, keep: bool) -> Option<String> {
    if let Some((name, rest)) = label(&row[0]).filter(|(_, rest)| !keep || !rest.trim().is_empty()) {
        let (name, rest) = (name.to_string(), rest.trim().to_string());
        if rest.is_empty() {
            row.remove(0);
        } else {
            row[0] = rest;
        }
        return Some(name);
    }
    let named = !keep && number_unit(&row[0].replace(['[', '('], "")).is_none() && !is_missing(&row[0]) && !rounded(&row[0]);
    named.then(|| row.remove(0))
}

fn two_rows(mut rows: [Vec<String>; 2], sep: Sep, mut notes: Vec<String>) -> Result<Split, String> {
    while rows.iter().all(|r| r.len() > 1 && r.last().is_some_and(String::is_empty)) {
        rows.iter_mut().for_each(|r| r.truncate(r.len() - 1));
    }
    // A name in only one row would move the values against each other.
    let keep = rows[0].len() == rows[1].len() && rows.iter().any(|r| number_unit(&r[0]).is_some());
    let names = rows.each_mut().map(|r| row_name(r, keep));
    for row in &mut rows {
        for c in row.iter_mut() {
            *c = c.trim_matches(['[', ']', '(', ')']).to_string();
        }
    }
    if matches!(sep, Sep::Comma | Sep::Space) {
        both_unclear(&rows[0], &rows[1])?;
        both_unclear(&rows[1], &rows[0])?;
    }
    for (row, field) in rows.iter().zip(["x", "y"]) {
        clear_ends(row, field)?;
    }
    let [x, y] = rows.map(|r| r.into_iter().enumerate().map(|(i, text)| Cell { text, at: i + 1 }).collect::<Vec<_>>());
    if x.len() != y.len() {
        return Err(unequal(x.len(), y.len()));
    }
    comma_note(sep, &[&x, &y], &mut notes);
    Ok(Split { x, y, names, how: format!("two rows, first x and then y, separated by a {}", sep.name()), notes, place: "pair" })
}

fn unequal(x: usize, y: usize) -> String {
    format!("x has {x} values and y has {y}, but each x needs its y. Write NA for a missing value, so that the pairs stay together.")
}

struct List {
    cells: Vec<String>,
    name: Option<String>,
    /// One value per line: an empty line is an empty cell.
    lines: bool,
    sep: Sep,
}

/// One column: a value per line, or values with commas, semicolons, tabs or spaces.
fn list(text: &str, field: &str, notes: &mut Vec<String>) -> Result<List, String> {
    let in_field = |e: String| format!("{field}: {e}");
    let text = without_remarks(&clean(text), notes);
    let (body, name) = bare(text.trim_matches(' ').trim_end());
    let all: Vec<(usize, &str)> = body.lines().enumerate().map(|(i, l)| (i + 1, l)).collect();
    let full: Vec<(usize, &str)> = all.iter().copied().filter(|l| !l.1.trim().is_empty()).collect();
    let numeric: Vec<(usize, &str)> = full.iter().copied().filter(|l| has_number(l.1)).collect();
    if numeric.is_empty() {
        return Err(in_field("there are no numbers. Write for example 1.5; 2; 3.25, or one value per line.".into()));
    }
    let sep = match ['\t', ';', '|'].into_iter().find(|c| numeric.iter().any(|l| l.1.contains(*c))) {
        Some('\t') if !body.contains(';') => Sep::Tab,
        Some('|') => Sep::Pipe,
        Some(_) => Sep::Semicolon,
        None => comma_or_space(&numeric, true).map_err(in_field)?,
    };
    if sep == Sep::Comma {
        cut_thousands(&numeric).map_err(in_field)?;
    }
    let values = |l: &str| l.split([' ', '\t']).filter(|t| starts_number(t)).count();
    if sep == Sep::Space && full.len() > 1 {
        let several = numeric.iter().filter(|l| values(l.1) > 1).count();
        if several == 0 {
            return Ok(List { cells: all.iter().map(|l| l.1.trim().to_string()).collect(), name, lines: true, sep });
        }
        if let Some(l) = numeric.iter().find(|l| values(l.1) > 1 && number_unit(l.1).is_some()) {
            return Err(in_field(format!("{} can be one number or several. Write it without spaces, one value per line.", quote(l.1))));
        }
    }
    let mut cells: Vec<String> = Vec::new();
    for (_, line) in &full {
        let mut c = split(line, sep);
        // 1, 2, 3, at the end of a line
        if c.len() > 1 && c.last().is_some_and(String::is_empty) {
            c.pop();
        }
        cells.append(&mut c);
    }
    Ok(List { cells, name, lines: false, sep })
}

pub fn lists(x: &str, y: &str) -> Result<Split, String> {
    let mut notes = Vec::new();
    let mut l = [list(x, "x", &mut notes)?, list(y, "y", &mut notes)?];
    // Names in front, and empty lines before the first value, if the lengths agree without them.
    let front = |l: &List| {
        let text = |c: &String| !is_missing(c) && !starts_number(c) && !rounded(c);
        let blank = if l.lines { l.cells.iter().take_while(|c| c.is_empty()).count() } else { 0 };
        let names = l.cells[blank..].iter().take_while(|c| text(c)).count();
        (blank, names)
    };
    let (a, b) = (front(&l[0]), front(&l[1]));
    let (n, m) = (l[0].cells.len(), l[1].cells.len());
    for (i, field) in ["x", "y"].into_iter().enumerate() {
        let (one, other) = (&l[i], &l[1 - i]);
        if !one.lines && matches!(one.sep, Sep::Comma | Sep::Space) {
            both_unclear(&one.cells, &other.cells).map_err(|e| format!("{field}: {e}"))?;
        }
    }
    for l in &l {
        let cells: Vec<Cell> = l.cells.iter().map(|c| Cell { text: c.clone(), at: 0 }).collect();
        comma_note(l.sep, &[&cells], &mut notes);
    }
    let options = if a.1 > 0 && b.1 > 0 { [(a.0 + a.1, b.0 + b.1), (0, 0), (0, 0), (0, 0)] } else { [(0, 0), (a.0 + a.1, b.0 + b.1), (a.0 + a.1, 0), (0, b.0 + b.1)] };
    let Some(cut) = options.into_iter().find(|o| n - o.0 == m - o.1) else {
        return Err([vec![unequal(n - a.0 - a.1, m - b.0 - b.1)], notes].concat().join(" "));
    };
    for (l, cut) in l.iter_mut().zip([cut.0, cut.1]) {
        let heads: Vec<String> = l.cells.drain(..cut).filter(|c| !c.is_empty()).collect();
        if !heads.is_empty() {
            notes.push(heading_note(&heads));
            // Several words in a row of values are one name.
            l.name = if l.lines { heads.last().cloned() } else { Some(heads.join(" ")) };
        }
    }
    for (l, field) in l.iter().zip(["x", "y"]) {
        // Words on a line of their own value belong to that value.
        if !l.lines {
            clear_ends(&l.cells, field)?;
        }
    }
    let how = if l.iter().any(|l| l.lines && l.cells.iter().any(String::is_empty)) { "two lists, with an empty line as an empty cell" } else { "two lists" };
    let [a, b] = l;
    let cells = |c: Vec<String>| c.into_iter().enumerate().map(|(i, text)| Cell { text, at: i + 1 }).collect::<Vec<_>>();
    let (x, y) = (cells(a.cells), cells(b.cells));
    Ok(Split { x, y, names: [a.name, b.name], how: how.into(), notes, place: "pair" })
}
