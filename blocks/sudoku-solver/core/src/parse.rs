//! Reads the many ways people write a 9x9 grid. A layout is accepted only if
//! it gives exactly 81 cells in rows of 9; anything else is an error that says
//! what to change, because one shifted cell would solve a different puzzle.

pub const MAX_CHARS: usize = 10_000;

const HOW: &str = "Write 9 rows of 9 cells, with 0 or . for each empty cell";

/// `Some(d)` for a clue, `Some(0)` for a mark that means "empty".
fn cell(c: char) -> Option<u8> {
    match c {
        '1'..='9' => Some(c as u8 - b'0'),
        '0' | '.' | '_' | '*' | '?' | 'x' | 'X' | '·' => Some(0),
        _ => None,
    }
}

/// Folds look-alike characters, so the rest only deals with ASCII and `·`.
fn fold(c: char) -> char {
    match c {
        '０'..='９' => char::from(b'0' + (c as u32 - '０' as u32) as u8),
        '│' | '┃' | '║' => '|',
        '\u{2500}'..='\u{257F}' => '+', // the other box-drawing characters
        '/' | '\r' => '\n',
        '\t' | '\n' => c,
        c if c.is_whitespace() => ' ',
        c => c,
    }
}

fn quote(s: &str) -> String {
    let mut shown: String = s.trim().chars().take(24).flat_map(char::escape_debug).collect();
    if s.trim().chars().count() > 24 {
        shown.push('…');
    }
    format!("\"{shown}\"")
}

/// A line between rows of boxes, such as `------+-------+------` or `|---|---|`.
fn is_border(line: &str) -> bool {
    line.contains(['-', '+', '='])
        && line.chars().all(|c| matches!(c, '-' | '+' | '=' | ':' | '|' | ' '))
        && (line.contains(['+', '=']) || line.contains("--"))
}

/// A row and the cells read from it.
struct Row<'a> {
    text: &'a str,
    cells: Vec<u8>,
}

/// Every digit and mark is a cell; everything else only separates.
fn marked<'a>(lines: &[&'a str], dash_is_empty: bool) -> Vec<Row<'a>> {
    lines
        .iter()
        .filter(|l| !(dash_is_empty && l.contains(['+', '='])))
        .map(|l| Row {
            text: l,
            cells: l
                .chars()
                .filter_map(|c| if dash_is_empty && c == '-' { Some(0) } else { cell(c) })
                .collect(),
        })
        .filter(|r| !r.cells.is_empty())
        .collect()
}

/// Spreadsheet rows, where a field may be left empty: `5,3,,,7,,,,`.
fn delimited<'a>(lines: &[&'a str]) -> Option<Vec<Row<'a>>> {
    let delimiter = ['\t', ',', ';', '|'].into_iter().find(|d| lines.iter().any(|l| l.contains(*d)))?;
    lines
        .iter()
        .filter(|l| !l.trim_matches(' ').is_empty() && !is_border(l))
        .map(|l| {
            let mut fields: Vec<&str> = l.split(delimiter).map(str::trim).collect();
            // A table row has a bar at both ends as well.
            if delimiter == '|' && fields.len() > 2 && l.trim().starts_with('|') && l.trim().ends_with('|') {
                fields = fields[1..fields.len() - 1].to_vec();
            }
            let cells = fields
                .into_iter()
                .map(|f| {
                    let mut chars = f.chars();
                    match (chars.next(), chars.next()) {
                        (None, _) | (Some('-'), None) => Some(0),
                        (Some(c), None) => cell(c),
                        _ => None,
                    }
                })
                .collect::<Option<Vec<u8>>>()?;
            Some(Row { text: l, cells })
        })
        .collect()
}

/// Rows of exactly 9 characters where a space is an empty cell. Shorter rows
/// are refused: they may have lost spaces at either end.
fn spaced<'a>(lines: &[&'a str]) -> Option<Vec<Row<'a>>> {
    lines
        .iter()
        .filter(|l| !l.is_empty() && !is_border(l))
        .map(|l| {
            let cells: Vec<u8> = l
                .chars()
                .filter(|&c| c != '|')
                .map(|c| if c == ' ' { Some(0) } else { cell(c).filter(|&d| d > 0) })
                .collect::<Option<_>>()?;
            Some(Row { text: l, cells })
        })
        .collect()
}

fn total(rows: &[Row]) -> usize {
    rows.iter().map(|r| r.cells.len()).sum()
}

fn grid(rows: &[Row]) -> Option<[u8; 81]> {
    let whole_rows = rows.iter().all(|r| r.cells.len() % 9 == 0);
    let one_per_line = rows.iter().all(|r| r.cells.len() == 1);
    if !(whole_rows || one_per_line) {
        return None;
    }
    let cells: Vec<u8> = rows.iter().flat_map(|r| r.cells.iter().copied()).collect();
    cells.try_into().ok()
}

/// A square grid of another size, such as 4x4 or 6x6.
fn other_size(rows: &[Row]) -> bool {
    rows.len() > 1 && rows.len() != 9 && rows.iter().all(|r| r.cells.len() == rows.len())
}

fn explain(rows: &[Row]) -> String {
    let cells = total(rows);
    if cells > 81 && cells % 81 == 0 && rows.iter().all(|r| r.cells.len() % 9 == 0) {
        return format!("This looks like {} puzzles. Give one puzzle of 81 cells at a time.", cells / 81);
    }
    if other_size(rows) {
        return format!("This is a {0}x{0} grid. Only 9x9 Sudoku with the digits 1 to 9 is supported.", rows.len());
    }
    if rows.len() == 1 {
        return format!("Found {cells} cells, but a 9x9 Sudoku has 81. {HOW}, or all 81 cells on one line.");
    }
    let wrong: Vec<String> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.cells.len() != 9)
        .map(|(i, r)| format!("row {} ({}) has {}", i + 1, quote(r.text), r.cells.len()))
        .collect();
    if wrong.is_empty() {
        return format!("Found {} rows, but a 9x9 Sudoku has 9. {HOW}.", rows.len());
    }
    let more = if wrong.len() > 3 { format!(" and {} more rows are wrong", wrong.len() - 3) } else { String::new() };
    format!("Every row needs 9 cells, but {}{more}. {HOW}.", wrong[..wrong.len().min(3)].join(", "))
}

/// 81 cells, row by row, 0 for empty.
pub fn parse(input: &str) -> Result<[u8; 81], String> {
    let chars = input.chars().count();
    if chars > MAX_CHARS {
        return Err(format!("The puzzle is {chars} characters long; the limit is {MAX_CHARS}. Give one 9x9 grid of 81 cells."));
    }
    if input.trim().is_empty() {
        return Err(format!("The puzzle is empty. {HOW}, for example 53..7.... for the first row."));
    }
    // Shells and agents often send a line break as the two characters \n; JSON
    // grids may use null for an empty cell.
    let text = input.replace("\\r", "").replace("\\n", "\n").replace("\r\n", "\n").replace("null", "0").replace("None", "0");

    let mut clean = String::with_capacity(text.len());
    let mut rest = text.chars().filter(|c| !matches!(c, '\u{200B}' | '\u{FEFF}')).map(fold).peekable();
    let mut line = 1;
    while let Some(c) = rest.next() {
        match c {
            '\n' => {
                line += 1;
                clean.push(c);
            }
            // The end of a row in [[5, 3, ...], [6, ...]].
            ']' => {
                clean.push('\n');
                while rest.peek().is_some_and(|c| matches!(c, ' ' | ',' | '\n')) {
                    line += usize::from(rest.next() == Some('\n'));
                }
            }
            '[' | '"' | '\'' | '(' | ')' | '{' | '}' => {}
            c if cell(c).is_some() || matches!(c, ' ' | '\t' | ',' | ';' | '|' | '-' | '+' | '=' | ':') => clean.push(c),
            c => {
                return Err(format!(
                    "Unexpected character {} in line {line}. Use the digits 1 to 9 for clues and 0 or . for empty cells.",
                    quote(&c.to_string())
                ))
            }
        }
    }

    let lines: Vec<&str> = clean.split('\n').collect();
    let plain = marked(&lines, false);
    if let Some(g) = grid(&plain) {
        return Ok(g);
    }
    let dashed = marked(&lines, true);
    let table = delimited(&lines);
    for rows in [Some(&dashed), table.as_ref()].into_iter().flatten() {
        if let Some(g) = grid(rows) {
            return Ok(g);
        }
    }

    let has_marks = clean.chars().any(|c| cell(c) == Some(0));
    if !has_marks && !clean.contains(['\t', ',', ';']) {
        if let Some(g) = spaced(&lines).and_then(|rows| grid(&rows)) {
            return Ok(g);
        }
    }

    // Explain with the reading that fits the text best.
    let digits = plain.iter().flat_map(|r| &r.cells).filter(|&&d| d > 0).count();
    if digits == 0 && !has_marks {
        return Err(format!("There are no digits in the puzzle. {HOW}."));
    }
    if let Some(rows) = table.filter(|rows| !clean.contains('|') && total(rows) > total(&plain)) {
        return Err(explain(&rows));
    }
    let dash_in_row = lines.iter().any(|l| l.contains('-') && l.chars().any(|c| cell(c).is_some()));
    if dash_in_row && !has_marks {
        return Err(explain(&dashed));
    }
    if !has_marks && digits < 81 && !other_size(&plain) {
        return Err(format!(
            "Found {digits} digits, but the empty cells are not marked, so their positions are unclear. Write 0 or . for each empty cell, for example 53..7.... for the first row."
        ));
    }
    Err(explain(&plain))
}
