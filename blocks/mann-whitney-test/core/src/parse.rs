//! Reads two samples from text. Only the forms in the parameter descriptions are accepted; the
//! rest is refused with advice.
use crate::{MAX_CHARS, MAX_VALUES, MIN_VALUES};
use gizza_ai_number_text as number_text;
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq)]
pub enum Comma {
    Auto,
    Separator,
    Decimal,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Layout {
    Auto,
    Lines,
    Columns,
    Groups,
}

#[derive(Debug)]
pub struct Samples {
    pub names: [String; 2],
    pub values: [Vec<f64>; 2],
    /// "lines", "columns", "groups" or "two_fields"
    pub layout: &'static str,
    pub notes: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Separator {
    Tab,
    Semicolon,
    Comma,
    Space,
}

struct Row {
    line: usize,
    /// `Control` in `Control: 5.1, 6.2`
    label: Option<String>,
    /// Without empty ones at the end.
    cells: Vec<String>,
}

struct Table {
    rows: Vec<Row>,
    separator: Separator,
    /// The comma is the decimal mark.
    decimal: bool,
    /// A digit, a comma and a digit, without a space, where the comma separates and nobody said so.
    tight: bool,
}

const FORMS: &str = "Write one sample per line, such as \"Control: 5.1, 6.2, 4.8\" and below it \"Treated: 7.3, 6.9, 8.1\".";

pub fn short(text: &str) -> String {
    number_text::shorten(text, 40)
}

/// More different names are not worth counting.
const MAX_NAMES: usize = 1000;

fn too_many() -> String {
    format!("There are more than {MAX_NAMES} different names in data. The Mann-Whitney test compares exactly two samples. {FORMS}")
}

fn names_list(names: &[String]) -> String {
    let more = if names.len() > 6 { format!(" and {} more", names.len() - 6) } else { String::new() };
    names.iter().take(6).map(|n| short(n)).collect::<Vec<_>>().join(", ") + &more
}

fn unquote(cell: &str) -> &str {
    let cell = cell.trim();
    ['"', '\''].iter().find_map(|q| cell.strip_prefix(*q)?.strip_suffix(*q)).map_or(cell, str::trim)
}

/// A name or a heading, not a number with a typing error. Words for a missing value are neither.
fn is_text(cell: &str) -> bool {
    cell.chars().next().is_some_and(char::is_alphabetic) && !is_missing(cell)
}

fn is_missing(cell: &str) -> bool {
    ["na", "n/a", "nan", "null", "inf", "infinity", "#n/a", "-", "--", "–", "—", "?", "."].contains(&cell.to_lowercase().as_str())
}

/// The digits around a comma: `1,5` but not `1, 5` or `A,5`.
fn tight_commas(text: &str) -> bool {
    text.as_bytes().windows(3).any(|w| w[0].is_ascii_digit() && w[1] == b',' && w[2].is_ascii_digit())
}

/// `1 2`, or `1, 2` if `comma`.
fn has_gap(text: &str, comma: bool) -> bool {
    let b = text.as_bytes();
    (1..b.len()).any(|i| {
        if !b[i - 1].is_ascii_digit() || b[i] != (if comma { b',' } else { b' ' }) {
            return false;
        }
        let rest = text[i..].trim_start_matches(',');
        let after = rest.trim_start_matches(' ');
        after.len() < rest.len() && after.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '+' | '.'))
    })
}

fn split(body: &str, separator: Separator, decimal: bool) -> Vec<String> {
    let parts: Vec<&str> = match separator {
        Separator::Tab => body.split('\t').collect(),
        Separator::Semicolon => body.split(';').collect(),
        // Not at other spaces: 1\u{a0}500 is one number in some countries.
        Separator::Space => body.split([' ', '\u{b}', '\u{c}']).filter(|p| !p.trim().is_empty()).collect(),
        Separator::Comma => {
            let b = body.as_bytes();
            let digit = |i: Option<usize>| i.and_then(|i| b.get(i)).is_some_and(u8::is_ascii_digit);
            let mut parts = Vec::new();
            let mut start = 0;
            for (i, _) in body.match_indices(',') {
                if decimal && digit(i.checked_sub(1)) && digit(Some(i + 1)) {
                    continue;
                }
                parts.push(&body[start..i]);
                start = i + 1;
            }
            parts.push(&body[start..]);
            parts
        }
    };
    let mut cells: Vec<String> = parts.into_iter().map(|p| unquote(p).to_string()).collect();
    while cells.last().is_some_and(String::is_empty) {
        cells.pop();
    }
    cells
}

/// `[1, 2, 3]`, `{1, 2, 3}`, `(1, 2, 3)` and R's `c(1, 2, 3)`
fn without_brackets(body: &str) -> &str {
    let inner = body.trim_matches(' ').trim_end_matches([',', ';']).trim_end();
    [("c(", ")"), ("(", ")"), ("[", "]"), ("{", "}")]
        .iter()
        .find_map(|(open, close)| inner.strip_prefix(open)?.strip_suffix(close))
        .filter(|inside| !inside.contains(['(', ')', '[', ']', '{', '}']))
        .unwrap_or(body)
}

fn table(field: &str, text: &str, comma: Comma) -> Result<Table, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{field} is longer than {MAX_CHARS} characters. Enter at most {MAX_VALUES} numbers per sample."));
    }
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");
    let mut lines: Vec<(usize, Option<String>, &str)> = Vec::new();
    for (i, line) in text.split('\n').enumerate() {
        if line.chars().all(|c| c.is_whitespace() || c == ',' || c == ';') {
            continue;
        }
        let named = line.split_once([':', '=']).filter(|(name, _)| name.chars().any(char::is_alphabetic) && !name.contains([',', ';', '\t']));
        lines.push(match named {
            Some((name, body)) => (i + 1, Some(tidy_name(unquote(name))), without_brackets(body.trim())),
            None => (i + 1, None, without_brackets(line)),
        });
    }
    let bodies = || lines.iter().map(|l| l.2);
    let separator = if bodies().any(|b| b.contains('\t')) {
        Separator::Tab
    } else if bodies().any(|b| b.trim_end_matches([';', ' ']).contains(';') || b.trim_start().starts_with(';')) {
        Separator::Semicolon
    } else if bodies().any(|b| b.contains(',')) {
        Separator::Comma
    } else {
        Separator::Space
    };
    let (separator, decimal, tight) = match separator {
        Separator::Space => (separator, comma == Comma::Decimal, false),
        Separator::Comma => {
            let tight = bodies().any(tight_commas);
            match comma {
                Comma::Separator => (separator, false, false),
                Comma::Decimal => {
                    let separates = |b: &str| split(b, Separator::Comma, true).len() > 1 || b.trim_start().starts_with(',') || b.trim_end().ends_with(',');
                    (if bodies().any(separates) { separator } else { Separator::Space }, true, false)
                }
                Comma::Auto => {
                    if tight && bodies().any(|b| has_gap(b, false) || has_gap(b, true)) {
                        return Err(format!(
                            "In {field} a comma can be a decimal mark or stand between two numbers. Write 1.5 with a point, and a comma and a space between numbers. Or set comma to decimal (1,5 is 1.5) or separator (1,5 is 1 and 5)."
                        ));
                    }
                    (separator, false, tight)
                }
            }
        }
        _ => {
            let with_comma: Vec<(usize, String)> = lines
                .iter()
                .flat_map(|(line, _, b)| split(b, separator, false).into_iter().map(move |c| (*line, c)))
                .filter(|(_, c)| c.contains(',') && !is_text(c))
                .collect();
            if let Some((line, cell)) = with_comma.iter().find(|(_, c)| comma == Comma::Separator || c.matches(',').count() > 1) {
                return Err(format!(
                    "Line {line} of {field}: \"{}\" has commas, but semicolons or tabs separate the other cells. Use one separator for all numbers. {FORMS}",
                    short(cell)
                ));
            }
            // 1,500 is a thousand and a half or one and a half; 1,25 and 0,500 can only be decimals.
            let unclear = |c: &str| number_text::read(c).map_or(true, |n| n.alternative.is_some());
            if let (Comma::Auto, Some((line, cell))) = (comma, with_comma.first()) {
                if with_comma.iter().all(|(_, c)| unclear(c)) {
                    return Err(format!(
                        "Line {line} of {field}: \"{}\" can have a decimal comma or a thousands separator. Write 1.5 or 1500, or set comma to decimal.",
                        short(cell)
                    ));
                }
            }
            (separator, comma == Comma::Decimal || !with_comma.is_empty(), false)
        }
    };
    let mut rows: Vec<Row> = lines.iter().map(|(line, label, body)| Row { line: *line, label: label.clone(), cells: split(body.trim_matches(' '), separator, decimal) }).collect();
    // A line of empty quotes or a pair of empty brackets
    rows.retain(|r| r.label.is_some() || !r.cells.is_empty());
    Ok(Table { rows, separator, decimal, tight })
}

fn tidy_name(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Reads the cells of one call and remembers what a note must say.
struct Reader<'a> {
    field: &'a str,
    decimal: bool,
    commas: usize,
    points: usize,
    like_thousands: usize,
    example: Option<(String, f64)>,
}

impl<'a> Reader<'a> {
    fn new(field: &'a str, decimal: bool) -> Self {
        Reader { field, decimal, commas: 0, points: 0, like_thousands: 0, example: None }
    }

    fn number(&mut self, cell: &str, line: usize) -> Result<f64, String> {
        let at = format!("Line {line} of {}: \"{}\"", self.field, short(cell));
        if is_missing(cell) {
            return Err(format!("{at} is not a number. Leave missing values out; in a table, leave the cell empty."));
        }
        if cell.chars().any(char::is_whitespace) {
            return Err(format!("{at} is not one number. Use the same separator between all numbers, and no spaces, names or units inside one."));
        }
        let commas = cell.matches(',').count();
        if self.decimal && (commas > 1 || cell.contains('.')) || commas > 0 && !self.decimal {
            return Err(format!("{at}: the comma is the decimal mark here. Write every number like 1234,5, without points or a thousands separator."));
        }
        if cell.contains(['\'', '\u{2019}']) {
            return Err(format!("{at} has an apostrophe. Write numbers like 1234.5, without a thousands separator."));
        }
        // "1." is the number of a line in a list, or the end of a sentence.
        if cell.ends_with('.') {
            return Err(format!("{at} ends with a point. Leave out the numbers of the lines, and write 1 or 1.0 for a value."));
        }
        let read = number_text::read(&cell.replace(',', ".")).map_err(|_| format!("{at} is not a number. Write numbers like 1234.5, without units or remarks. {FORMS}"))?;
        let value = read.to_f64().map_err(|e| format!("{at}: {e}"))?;
        if read.plain.trim_start_matches(['-', '0', '.']).trim_end_matches('0').bytes().filter(u8::is_ascii_digit).count() > 17 {
            return Err(format!("{at} has more than 17 digits, which is more than this test can compare. Round it."));
        }
        self.commas += commas;
        if cell.contains('.') {
            self.points += 1;
            if read.alternative.is_some() {
                self.like_thousands += 1;
                self.example.get_or_insert((cell.to_string(), value));
            }
        }
        Ok(value)
    }

    fn numbers<'b>(&mut self, cells: impl IntoIterator<Item = &'b String>, line: usize) -> Result<Vec<f64>, String> {
        cells.into_iter().filter(|c| !c.is_empty()).map(|c| self.number(c, line)).collect()
    }

    fn notes(self, chosen: Comma) -> Vec<String> {
        let mut notes = Vec::new();
        if self.commas > 0 && chosen == Comma::Auto {
            notes.push(format!("The comma was read as the decimal mark in {}.", self.field));
        }
        if let (true, Some((text, value))) = (self.points == self.like_thousands, self.example) {
            let thousands = text.replace('.', "");
            notes.push(format!("\"{text}\" was read as {}, with a decimal point. If you mean {thousands}, leave the point out.", number_text::plain(value, 15)));
        }
        notes
    }
}

/// `1 500 2 300` and `1,500,2,300` are perhaps 1500 and 2300, and `000` is never a number of its own.
fn check_thousands(t: &Table, field: &str, rows: &[Row], headed: bool) -> Result<(), String> {
    if t.separator != Separator::Space && !t.tight {
        return Ok(());
    }
    let digits = |c: &str| c.bytes().all(|b| b.is_ascii_digit());
    let pair = |p: &[String]| {
        let first = p[0].trim_start_matches(['-', '\u{2212}']);
        p.len() == 2 && digits(first) && (1..=2).contains(&first.len()) && !first.starts_with('0') && digits(&p[1]) && p[1].len() == 3
    };
    let between = if t.separator == Separator::Space { ' ' } else { ',' };
    let advice = "Write 1500 without a separator, or put a comma and a space between two numbers: 1, 500.";
    for row in rows {
        if let Some(cell) = row.cells.iter().find(|c| c.len() > 1 && c.starts_with('0') && digits(c)) {
            return Err(format!("Line {} of {field}: \"{}\" starts with 0. Is it a part of a larger number? {advice}", row.line, short(cell)));
        }
        if row.cells.len() >= 4 && row.cells.chunks(2).all(pair) {
            return Err(format!("Line {} of {field}: \"{}{between}{}\" can be one number or two. {advice}", row.line, row.cells[0], row.cells[1]));
        }
    }
    if !headed && rows.len() > 1 && rows.iter().all(|r| r.cells.len() == 2 && pair(&r.cells)) {
        return Err(format!("Line {} of {field}: \"{}{between}{}\" can be one number or two. {advice}", rows[0].line, rows[0].cells[0], rows[0].cells[1]));
    }
    Ok(())
}

/// One sample in a field of its own. All numbers count, on one line or on several.
fn single(field: &str, text: &str, comma: Comma) -> Result<(Option<String>, Vec<f64>, Vec<String>), String> {
    let mut t = table(field, text, comma)?;
    if t.rows.is_empty() {
        return Err(format!("{field} is empty."));
    }
    let mut name = t.rows[0].label.take();
    if name.is_some() && t.rows[0].cells.is_empty() || name.is_none() && t.rows[0].cells.len() == 1 && is_text(&t.rows[0].cells[0]) {
        name = name.or_else(|| Some(tidy_name(&t.rows[0].cells[0])));
        t.rows.remove(0);
    }
    if let Some(row) = t.rows.iter().find(|r| r.label.is_some()) {
        return Err(format!("Line {} of {field} starts a second sample, but there is also one in the other field. Leave data2 empty if data has both samples.", row.line));
    }
    check_thousands(&t, field, &t.rows, false)?;
    let wide = t.rows.len() > 1 && t.rows.iter().all(|r| r.cells.len() == 2);
    if t.tight && wide {
        return Err(format!("In {field} every line looks like \"{},{}\": one number with a decimal comma, or two numbers? Write a decimal point, or set comma to decimal or separator.", t.rows[0].cells[0], t.rows[0].cells[1]));
    }
    if wide && comma != Comma::Separator && t.rows.iter().enumerate().all(|(i, r)| r.cells[0].parse() == Ok(i + 1)) {
        return Err(format!("The first column of {field} is 1, 2, 3 and so on, like row numbers. Leave that column out. If these are values of the sample, write all values on one line."));
    }
    let mut reader = Reader::new(field, t.decimal);
    let mut values = Vec::new();
    for row in &t.rows {
        values.extend(reader.numbers(&row.cells, row.line)?);
    }
    let mut notes = reader.notes(comma);
    if wide {
        notes.push(format!("All numbers in {field} were read as one sample, although they are in two columns. If the columns are the two samples, leave data2 empty."));
    }
    Ok((name, values, notes))
}

pub fn samples(data: &str, data2: &str, layout: Layout, comma: Comma) -> Result<Samples, String> {
    let blank = |t: &str| t.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}').is_empty();
    if blank(data) {
        return Err(format!("Enter two samples in data. {FORMS}"));
    }
    let mut found = if blank(data2) || data2.trim().eq_ignore_ascii_case("none") {
        both(data, layout, comma)?
    } else if layout != Layout::Auto {
        return Err("layout is for two samples in data. Leave data2 empty, or set layout to auto.".into());
    } else {
        let (name1, first, mut notes) = single("data", data, comma)?;
        let (name2, second, more) = single("data2", data2, comma)?;
        notes.extend(more);
        Samples { names: [name1.unwrap_or_default(), name2.unwrap_or_default()], values: [first, second], layout: "two_fields", notes }
    };
    for (i, name) in found.names.iter_mut().enumerate() {
        if name.is_empty() {
            *name = format!("Sample {}", i + 1);
        }
        *name = short(name);
    }
    if found.names[0].to_lowercase() == found.names[1].to_lowercase() {
        return Err(format!("Both samples are called {}. Give them different names.", found.names[0]));
    }
    for (name, values) in found.names.iter().zip(&found.values) {
        if values.len() < MIN_VALUES {
            return Err(format!("{name} has {}. Each sample needs at least {MIN_VALUES} numbers. {FORMS}", if values.len() == 1 { "only 1 number" } else { "no numbers" }));
        }
        if values.len() > MAX_VALUES {
            return Err(format!("{name} has {} numbers. Each sample can have at most {MAX_VALUES}.", values.len()));
        }
    }
    Ok(found)
}

fn three(what: &str, names: &[String]) -> String {
    format!(
        "There are {} {what}: {}. The Mann-Whitney test compares exactly two; leave out the others, or use a Kruskal-Wallis test for all of them.",
        names.len(),
        names_list(names)
    )
}

fn both(text: &str, layout: Layout, comma: Comma) -> Result<Samples, String> {
    let t = table("data", text, comma)?;
    if t.rows.is_empty() {
        return Err(format!("Enter two samples in data. {FORMS}"));
    }
    if t.rows.iter().any(|r| r.label.is_some()) {
        return labelled(&t, layout, comma);
    }
    let filled = |r: &Row| r.cells.iter().filter(|c| !c.is_empty()).count();
    let texts = |r: &Row| r.cells.iter().filter(|c| is_text(c)).count();
    let headed = texts(&t.rows[0]) == filled(&t.rows[0]);
    let (header, rows) = if headed { (Some(&t.rows[0]), &t.rows[1..]) } else { (None, &t.rows[..]) };
    if rows.is_empty() {
        return Err(format!("There are no numbers in data. {FORMS}"));
    }
    let columns = rows.iter().chain(header).map(|r| r.cells.len()).max().unwrap_or(0);
    let named_lines = rows.iter().all(|r| r.cells.len() > 2 && is_text(&r.cells[0]));
    if let (true, None, false) = (named_lines, header, layout == Layout::Columns || layout == Layout::Groups) {
        if t.separator == Separator::Space {
            return Err(format!(
                "Line {} of data: put a colon after the name of the sample, so that no number in the name is counted. {FORMS} If each line has one value, put a comma after the name: \"Group 1, 5.1\".",
                rows[0].line
            ));
        }
        return lines(&t, rows, comma);
    }
    if rows.iter().any(|r| texts(r) > 0) || layout == Layout::Groups {
        if layout == Layout::Lines || layout == Layout::Columns {
            let row = rows.iter().find(|r| texts(r) > 0).unwrap_or(&rows[0]);
            let text = row.cells.iter().find(|c| is_text(c)).map_or("", String::as_str);
            return Err(format!("Line {} of data: \"{}\" is not a number. For a name and a value on each line, set layout to groups.", row.line, short(text)));
        }
        // 1, 2, l3
        let from = usize::from(rows.iter().all(|r| is_text(&r.cells[0])));
        if let Some((row, text)) = rows.iter().filter(|r| r.cells.len() > 2).find_map(|r| Some((r, r.cells[from..].iter().find(|c| is_text(c))?))) {
            return Err(format!("Line {} of data: \"{}\" is not a number. {FORMS} Or write a name and one number on each line, such as A,5.1, without other columns.", row.line, short(text)));
        }
        return groups(&t, header, rows, columns, comma);
    }
    if layout == Layout::Lines {
        return match header {
            Some(h) => Err(format!("Line {} of data has no numbers. With layout = lines, write names like this: \"Control: 5.1, 6.2, 4.8\".", h.line)),
            None => lines(&t, rows, comma),
        };
    }
    if columns == 1 || layout == Layout::Auto && rows.len() == 1 && header.is_none() {
        return Err(format!("There is only one sample in data. Put the second sample in data2, or on a second line. {FORMS}"));
    }
    if layout == Layout::Auto && header.is_none() {
        if rows.len() == 2 && columns > 2 {
            return lines(&t, rows, comma);
        }
        if rows.len() == 2 {
            return Err("Two lines with two numbers can be read by line or by column. Set layout to lines or columns, or put the second sample in data2.".into());
        }
    }
    if columns > 2 {
        let names: Vec<String> = match header {
            Some(h) if h.cells.len() != columns => return Err(format!("Line {} of data has {} names, but there are {columns} columns. This test needs two columns, each with its name.", h.line, h.cells.len())),
            Some(h) => h.cells.clone(),
            None if layout == Layout::Auto => {
                return Err(format!(
                    "data has {} lines with up to {columns} numbers, so it is not clear which are the two samples. The Mann-Whitney test compares exactly two. {FORMS}",
                    rows.len()
                ))
            }
            None => (1..=columns).map(|i| format!("column {i}")).collect(),
        };
        return Err(three("columns", &names));
    }
    two_columns(&t, header, rows, layout, comma)
}

/// `Control: 5.1, 6.2`, `A: 5.1` many times, or `Control:` with the numbers below it
fn labelled(t: &Table, layout: Layout, comma: Comma) -> Result<Samples, String> {
    if layout == Layout::Columns {
        return Err("With layout = columns, write the two names on the first line, without a colon, and two numbers on each line below it.".into());
    }
    check_thousands(t, "data", &t.rows, false)?;
    let mut reader = Reader::new("data", t.decimal);
    let mut names: Vec<String> = Vec::new();
    let mut values: Vec<Vec<f64>> = Vec::new();
    let (mut at, mut repeated, mut open) = (0, false, false);
    for row in &t.rows {
        if let Some(label) = &row.label {
            at = names.iter().position(|n| n == label).unwrap_or(names.len());
            repeated |= at < names.len();
            if at == names.len() {
                if at == MAX_NAMES {
                    return Err(too_many());
                }
                names.push(label.clone());
                values.push(Vec::new());
            }
            open = row.cells.is_empty();
        } else if !open {
            return Err(format!("Line {} of data has no name, but other lines do. {FORMS}", row.line));
        }
        if let Some(cell) = row.cells.iter().find(|c| c.contains([':', '='])) {
            return Err(format!("Line {} of data: \"{}\" is not a number. {FORMS}", row.line, short(cell)));
        }
        values[at].extend(reader.numbers(&row.cells, row.line)?);
    }
    match names.len() {
        1 => Err(format!("There is only one sample in data: {}. {FORMS}", short(&names[0]))),
        2 => pair(names, values, if repeated { "groups" } else { "lines" }, reader.notes(comma)),
        _ => Err(three("samples", &names)),
    }
}

fn pair(names: Vec<String>, values: Vec<Vec<f64>>, layout: &'static str, notes: Vec<String>) -> Result<Samples, String> {
    match (<[String; 2]>::try_from(names), <[Vec<f64>; 2]>::try_from(values)) {
        (Ok(names), Ok(values)) => Ok(Samples { names, values, layout, notes }),
        _ => Err(format!("Enter exactly two samples. {FORMS}")),
    }
}

fn empty_note(count: usize, notes: &mut Vec<String>) {
    if count > 0 {
        notes.push(format!("{count} empty {} left out, not counted as zero.", if count == 1 { "cell was" } else { "cells were" }));
    }
}

/// One sample per line, perhaps with the name in the first cell.
fn lines(t: &Table, rows: &[Row], comma: Comma) -> Result<Samples, String> {
    let named = rows.iter().all(|r| r.cells.first().is_some_and(|c| is_text(c)));
    let names: Vec<String> = rows.iter().enumerate().map(|(i, r)| if named { tidy_name(&r.cells[0]) } else { format!("line {}", i + 1) }).collect();
    if let Some(i) = (1..names.len().min(MAX_NAMES)).find(|i| names[..*i].contains(&names[*i])) {
        return Err(format!(
            "Line {} of data: {} comes back, with more than one number on a line. Write one value per line (A,5.1), or all values of a sample on one line. For decimal commas use a semicolon: A;5,1.",
            rows[i].line,
            short(&names[i])
        ));
    }
    if rows.len() == 1 {
        return Err(format!("There is only one sample in data. Put the second sample in data2, or on a second line. {FORMS}"));
    }
    if rows.len() > 2 {
        return Err(three("lines", &names));
    }
    check_thousands(t, "data", rows, false)?;
    let mut reader = Reader::new("data", t.decimal);
    let mut values = Vec::new();
    let mut empty = 0;
    for row in rows {
        empty += row.cells.iter().filter(|c| c.is_empty()).count();
        values.push(reader.numbers(&row.cells[usize::from(named)..], row.line)?);
    }
    let year = |v: &f64| v.fract() == 0.0 && (1900.0..=2100.0).contains(v);
    if !named && values.iter().all(|v| v.len() > 1 && year(&v[0]) && !v[1..].iter().any(year)) {
        return Err(format!("Both lines of data begin with a year. If these are the names of the samples, put a colon after them, such as \"{}: {}\". If they are values, do not put them first.", values[0][0], values[0][1]));
    }
    let mut notes = reader.notes(comma);
    empty_note(empty, &mut notes);
    pair(if named { names } else { vec![String::new(); 2] }, values, "lines", notes)
}

const GROUP_HEADINGS: [&str; 7] = ["group", "groups", "grp", "gruppe", "groupe", "grupo", "gender"];
const ROW_HEADINGS: [&str; 15] = ["id", "no", "no.", "nr", "nr.", "row", "index", "subject", "patient", "participant", "person", "obs", "observation", "name", "date"];

fn is_heading(cell: Option<&String>, list: &[&str]) -> bool {
    cell.is_some_and(|c| list.contains(&c.to_lowercase().as_str()))
}

fn two_columns(t: &Table, header: Option<&Row>, rows: &[Row], layout: Layout, comma: Comma) -> Result<Samples, String> {
    if let Some(h) = header {
        if let Some(c) = h.cells.iter().find(|c| is_heading(Some(c), &ROW_HEADINGS)) {
            return Err(format!("The column {} does not look like a sample. Leave that column out, so that only the two samples are left.", short(c)));
        }
        if h.cells.len() != 2 || h.cells.iter().any(String::is_empty) {
            return Err(format!("Line {} of data needs two names, one for each column, separated in the same way as the numbers.", h.line));
        }
        let group = |i: usize| is_heading(h.cells.get(i), &GROUP_HEADINGS);
        if layout == Layout::Auto && group(0) != group(1) {
            return groups(t, header, rows, 2, comma);
        }
    }
    check_thousands(t, "data", rows, header.is_some() || layout == Layout::Columns)?;
    let mut reader = Reader::new("data", t.decimal);
    let mut values = vec![Vec::new(), Vec::new()];
    for row in rows {
        if t.separator == Separator::Space && row.cells.len() == 1 {
            return Err(format!("Line {} of data has one number, and it is not clear in which column. Separate the columns with a comma, a semicolon or a tab: \"5.1,\" or \",5.1\".", row.line));
        }
        for (i, cell) in row.cells.iter().enumerate().filter(|(_, c)| !c.is_empty()) {
            values[i].push((row.line, reader.number(cell, row.line)?));
        }
    }
    let columns: Vec<Vec<f64>> = values.iter().map(|c| c.iter().map(|v| v.1).collect()).collect();
    if layout == Layout::Auto {
        check_columns(&columns, rows, header)?;
    }
    let mut notes = reader.notes(comma);
    if t.tight && header.is_none() && layout == Layout::Auto && rows.iter().all(|r| r.cells.iter().all(|c| !c.contains('.'))) {
        let (a, b) = (&rows[0].cells[0], rows[0].cells.get(1).map_or("", String::as_str));
        notes.push(format!("\"{a},{b}\" was read as {a} in the first sample and {b} in the second. If it is one number with a decimal comma, put each sample in its own field and set comma to decimal."));
    }
    for (i, column) in columns.iter().enumerate() {
        if layout == Layout::Auto && column.len() > 2 && column.iter().enumerate().all(|(k, v)| *v == (k + 1) as f64) {
            notes.push(format!("Column {} is 1, 2, 3 and so on. If these are row numbers and not measurements, leave the column out.", i + 1));
        }
    }
    // A shorter column just ends earlier; only gaps are worth a word.
    let gaps = values.iter().map(|c| c.last().map_or(0, |last| rows.iter().filter(|r| r.line <= last.0).count() - c.len())).sum();
    empty_note(gaps, &mut notes);
    pair(header.map_or_else(|| vec![String::new(); 2], |h| h.cells.iter().map(|c| tidy_name(c)).collect()), columns, "columns", notes)
}

/// Columns of numbers that are perhaps not two samples: group codes, or years as headings.
fn check_columns(columns: &[Vec<f64>], rows: &[Row], header: Option<&Row>) -> Result<(), String> {
    let distinct = |c: &[f64]| c.iter().map(|v| v.to_bits()).collect::<HashSet<_>>().len();
    let whole = |c: &[f64]| c.iter().all(|v| v.fract() == 0.0);
    // 1, 1, 1, 2, 2, 2, 3, 3, 3
    let blocks = |c: &[f64]| c.first().is_some_and(|v| *v == 0.0 || *v == 1.0) && c.windows(2).all(|w| w[1] == w[0] || w[1] == w[0] + 1.0);
    if rows.len() >= 4 && columns[0].len() == columns[1].len() {
        for (i, c) in columns.iter().enumerate() {
            if whole(c) && (distinct(c) == 2 || distinct(c) > 1 && distinct(c) * 2 <= c.len() && blocks(c)) {
                let codes = if i == 0 { "set layout to groups" } else { "put that column first and set layout to groups" };
                return Err(format!("Column {} has only a few different whole numbers. If they are group codes, {codes}. If the two columns are the two samples, set layout to columns.", i + 1));
            }
        }
    }
    let year = |v: f64| v.fract() == 0.0 && (1900.0..=2100.0).contains(&v);
    if header.is_none() && columns.iter().all(|c| c.first().is_some_and(|v| year(*v)) && !c[1..].iter().any(|v| year(*v))) && columns[0][0] != columns[1][0] {
        return Err(format!(
            "Line {} of data looks like two years as headings. Write a letter in front of them, such as Y{}, so that they are not counted as values. If they are values, set layout to columns.",
            rows[0].line, columns[0][0]
        ));
    }
    Ok(())
}

/// `group,value` rows, or `value,group`
fn groups(t: &Table, header: Option<&Row>, rows: &[Row], columns: usize, comma: Comma) -> Result<Samples, String> {
    let wanted = "Write a name and one number on each line, such as A,5.1 or A;5,1.";
    if let Some(row) = rows.iter().find(|r| r.cells.len() > 2) {
        return Err(format!("Line {} of data has {} cells. {wanted} Leave other columns out.", row.line, row.cells.len()));
    }
    if columns != 2 || header.is_some_and(|h| h.cells.len() != 2) {
        return Err(format!("Every line of data needs two cells. {wanted}"));
    }
    let text_in = |i: usize| rows.iter().filter(|r| r.cells.get(i).is_some_and(|c| is_text(c))).count();
    let (first, second) = (text_in(0), text_in(1));
    if first > 0 && second > 0 {
        let row = rows.iter().find(|r| r.cells.get(usize::from(first >= second)).is_some_and(|c| is_text(c))).unwrap_or(&rows[0]);
        return Err(format!("Line {} of data does not fit the other lines. {wanted}", row.line));
    }
    let heading = |i: usize| header.is_some_and(|h| is_heading(h.cells.get(i), &GROUP_HEADINGS));
    let name_at = usize::from(second > 0 || first == 0 && heading(1) && !heading(0));
    // A number among the names is a mistake, or a value without its name.
    if first + second > 0 {
        if let Some(row) = rows.iter().find(|r| !r.cells.get(name_at).is_some_and(|c| is_text(c))) {
            return Err(format!("Line {} of data has no name of a group. {wanted}", row.line));
        }
    }
    let mut reader = Reader::new("data", t.decimal);
    let mut names: Vec<String> = Vec::new();
    let mut values: Vec<Vec<f64>> = Vec::new();
    let mut empty = 0;
    for row in rows {
        let name = row.cells.get(name_at).map(|c| tidy_name(c)).unwrap_or_default();
        if name.is_empty() {
            return Err(format!("Line {} of data has no name of a group. {wanted}", row.line));
        }
        let at = names.iter().position(|n| *n == name).unwrap_or(names.len());
        if at == names.len() {
            if at == MAX_NAMES {
                return Err(too_many());
            }
            names.push(name);
            values.push(Vec::new());
        }
        match row.cells.get(1 - name_at).filter(|c| !c.is_empty()) {
            Some(cell) => values[at].push(reader.number(cell, row.line)?),
            None => empty += 1,
        }
    }
    let mut notes = reader.notes(comma);
    empty_note(empty, &mut notes);
    match names.len() {
        1 => Err(format!("There is only one group in data: {}. {wanted}", short(&names[0]))),
        2 => {
            if first + second == 0 {
                notes.push(format!("Column {} was read as the group and column {} as the value.", name_at + 1, 2 - name_at));
                names = names.iter().map(|n| format!("Group {n}")).collect();
            }
            pair(names, values, "groups", notes)
        }
        _ => Err(three("groups", &names)),
    }
}
