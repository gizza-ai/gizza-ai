//! Reads rows of numbers: plain rows, nested lists, MATLAB or NumPy syntax.
use crate::number::short;

pub const FUNCTIONS: [&str; 9] = ["np.array", "numpy.array", "np.matrix", "numpy.matrix", "sympy.Matrix", "sp.Matrix", "Matrix", "matrix", "array"];
const SEPARATE: &str = "Separate entries with a comma and a space, write decimals with a point, and leave out thousands separators.";
const EXAMPLE: &str = "Write one row per line, such as 2 1 on the first line and 1 3 on the second, or on one line as 2 1; 1 3.";

struct Row {
    cells: Vec<String>,
    /// How many cells stand before a bar.
    bar: Option<usize>,
    /// Only spaces separate the cells, apart from the bar.
    spaces: bool,
}

pub struct Grid {
    /// At least one row, all of the same length, at least 1.
    pub rows: Vec<Vec<String>>,
    pub bar: Option<usize>,
    /// Two entries such as 1 1/2 that could be one number.
    pub spaced: Option<String>,
    pub notes: Vec<String>,
}

/// `name` is A or b, for messages.
pub fn grid(text: &str, name: &str) -> Result<Grid, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err(format!("{name} is empty. {EXAMPLE}"));
    }
    let read: Vec<Row> = match bracketed(text, name)? {
        Some(rows) => rows.iter().enumerate().map(|(i, r)| cells(r, i, name)).collect::<Result<_, _>>()?,
        None => plain(text, name)?,
    };
    let bar = read[0].bar;
    let width = read[0].cells.len();
    let spaced = spaced(&read);
    let unlike = read.iter().position(|r| r.bar != bar);
    let rows: Vec<Vec<String>> = read.into_iter().map(|r| r.cells).collect();
    if let Some(i) = rows.iter().position(|r| r.len() != width) {
        let hint = separator_hint(spaced.as_deref(), text);
        return Err(format!("Every row of {name} needs the same number of entries: row 1 has {width} and row {} has {}. Write 0 for an unknown that is missing.{hint}", i + 1, rows[i].len()));
    }
    if let Some(i) = unlike {
        return Err(format!("The bar before the right-hand side must be at the same place in every row, but row {} differs from row 1.", i + 1));
    }
    let mut notes = vec![];
    if let Some(t) = thousands(text) {
        notes.push(format!("Commas separate entries, so \"{t}\" was read as two entries. If it is one number, leave out the comma."));
    } else if let Some(t) = spaced.as_ref().filter(|_| name != "b") {
        notes.push(format!("Spaces separate entries, so \"{t}\" was read as two entries. If it is one number, write it without a space, such as 1500 or 3/2."));
    }
    Ok(Grid { rows, bar, spaced, notes })
}

/// What may have gone wrong if the number of entries is not as expected.
pub fn separator_hint(spaced: Option<&str>, text: &str) -> &'static str {
    if text.contains(',') {
        " Commas separate entries, so write decimals with a point and leave out thousands separators."
    } else if spaced.is_some_and(|t| t.contains('/')) {
        " Spaces separate entries, so write a mixed number such as 1 1/2 as 3/2."
    } else {
        ""
    }
}

/// The first text such as 1,500 that could also be one number.
fn thousands(text: &str) -> Option<String> {
    let token = |c: char| c.is_ascii_digit() || matches!(c, ',' | '.');
    text.split(|c| !token(c)).find_map(|t| {
        let parts: Vec<&str> = t.split(',').collect();
        parts.windows(2).find(|w| (1..=3).contains(&w[0].len()) && !w[0].contains('.') && w[1].split('.').next().is_some_and(|d| d.len() == 3)).map(|w| w.join(","))
    })
}

/// The first pair of entries such as 1 1/2, or 1 500 if every row has one there.
/// Only a space may separate them: in 9 | 2/11 the bar shows that they are two.
fn spaced(rows: &[Row]) -> Option<String> {
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    // The fraction of a mixed number is below 1, so 5 3/2 is not one.
    let below_one = |t: &str| t.split_once('/').is_some_and(|(a, b)| matches!((a.parse::<u128>(), b.parse::<u128>()), (Ok(a), Ok(b)) if 0 < a && a < b) && digits(a) && digits(b));
    let mixed = |w: &[String]| digits(&w[0]) && w[0] != "0" && below_one(&w[1]);
    let thousand = |w: &[String]| digits(&w[0]) && w[0].len() < 3 && w[0] != "0" && digits(&w[1]) && w[1].len() == 3;
    let pair = |r: &Row, j: usize| r.cells.get(j..j + 2).filter(|_| r.spaces && r.bar != Some(j + 1)).map(<[String]>::to_vec);
    let everywhere = |j: &usize| rows.iter().all(|r| pair(r, *j).is_some_and(|w| thousand(&w)));
    let found = rows.iter().find_map(|r| (0..r.cells.len()).filter_map(|j| pair(r, j)).find(|w| mixed(w)));
    found.or_else(|| (0..rows[0].cells.len()).find(everywhere).and_then(|j| pair(&rows[0], j))).map(|w| w.join(" "))
}

/// Remove what can stand around a matrix: `np.array(...)`, a final semicolon.
pub fn unwrap(text: &str) -> String {
    let text = text.trim().trim_end_matches(';').trim();
    for name in FUNCTIONS {
        if let Some(inner) = text.strip_prefix(name).and_then(|t| t.trim().strip_prefix('(')).and_then(|t| t.strip_suffix(')')) {
            return inner.trim().trim_end_matches(',').to_string();
        }
    }
    text.to_string()
}

/// The rows of a bracketed matrix, or None if the text is flat. One pair of
/// brackets around flat text is left to `plain`.
fn bracketed(text: &str, name: &str) -> Result<Option<Vec<String>>, String> {
    let mut open: Vec<char> = vec![];
    // Bracket groups at each level: (level, content).
    let mut rows: Vec<String> = vec![];
    let mut current = String::new();
    let mut outside = String::new();
    let mut previous = ' ';
    let nested = max_depth(text);
    if nested > 2 {
        return Err("There are more than two levels of brackets. Enter one matrix, such as [[2, 1], [1, 3]].".into());
    }
    if nested == 0 || (nested == 1 && single_group(text)) {
        if text.contains(['(', ')', '[', ']', '{', '}']) && nested == 0 {
            return Err("A closing bracket has no opening bracket.".into());
        }
        return Ok(None);
    }
    for c in text.chars() {
        match c {
            '[' | '(' | '{' => {
                if previous.is_alphanumeric() || previous == '.' {
                    return Err("A bracket follows directly after a letter or number. Functions such as sqrt(2) and repeating decimals such as 0.(3) are not supported. Enter plain numbers, such as 1/3.".into());
                }
                open.push(c);
            }
            ']' | ')' | '}' => {
                let expected = match open.pop() {
                    Some('[') => ']',
                    Some('(') => ')',
                    Some(_) => '}',
                    None => return Err("A closing bracket has no opening bracket.".into()),
                };
                if c != expected {
                    return Err(format!("A bracket is closed with \"{c}\" where \"{expected}\" was expected."));
                }
                if open.len() + 1 == nested {
                    rows.push(std::mem::take(&mut current));
                }
            }
            _ if open.len() == nested => current.push(c),
            _ => outside.push(c),
        }
        previous = c;
    }
    if !open.is_empty() {
        return Err("A bracket is not closed.".into());
    }
    if let Some(c) = outside.chars().find(|c| !c.is_whitespace() && !matches!(c, ',' | ';')) {
        return Err(format!("\"{c}\" stands outside the rows. With brackets, every row needs its own pair, such as [[2, 1], [1, 3]]."));
    }
    if let Some(i) = rows.iter().position(|r| r.contains(';')) {
        return Err(format!("Row {} contains a semicolon. Inside a bracketed row, separate entries with commas.", i + 1));
    }
    if rows.is_empty() || rows.iter().all(|r| r.trim().is_empty()) {
        return Err(format!("{name} is empty. {EXAMPLE}"));
    }
    // NumPy wraps long rows over several lines.
    Ok(Some(rows.iter().map(|r| r.replace('\n', " ")).collect()))
}

fn max_depth(text: &str) -> usize {
    let (mut depth, mut deepest) = (0usize, 0);
    for c in text.chars() {
        match c {
            '[' | '(' | '{' => depth += 1,
            ']' | ')' | '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        deepest = deepest.max(depth);
    }
    deepest
}

/// True for text such as [4 7; 2 6]: one pair of matching brackets around everything.
fn single_group(text: &str) -> bool {
    let pairs = [('[', ']'), ('(', ')'), ('{', '}')];
    pairs.iter().any(|&(a, b)| text.strip_prefix(a).and_then(|t| t.strip_suffix(b)).is_some_and(|t| max_depth(t) == 0 && !t.contains([']', ')', '}'])))
}

/// Rows on lines or separated by semicolons.
fn plain(text: &str, name: &str) -> Result<Vec<Row>, String> {
    let mut text = text;
    if single_group(text) {
        let mut c = text.chars();
        c.next();
        c.next_back();
        text = c.as_str().trim();
    }
    let lines: Vec<&str> = text.lines().map(|l| l.trim_matches([' ', '\u{b}', '\u{c}'])).collect();
    let filled: Vec<&str> = lines.iter().copied().filter(|l| !l.trim().is_empty()).collect();
    if filled.is_empty() {
        return Err(format!("{name} is empty. {EXAMPLE}"));
    }
    // One gap in the middle looks like two matrices. A gap after every line is only spacing.
    let gaps = (1..lines.len()).filter(|&i| lines[i].trim().is_empty() && !lines[i - 1].trim().is_empty()).count();
    if gaps > 0 && gaps + 1 < filled.len() {
        return Err("There is a blank line between some rows, which looks like two matrices. Leave out blank lines, and enter b in its own field.".into());
    }
    let inner = filled.iter().any(|l| l.trim_end_matches(';').contains(';'));
    if inner && filled.len() > 1 {
        // 1;2 and 3;4 on two lines: semicolons separate entries, as in some CSV files.
        if text.contains(',') || filled.iter().any(|l| l.split(';').any(|c| c.split_whitespace().count() > 1)) {
            return Err("Both line breaks and semicolons seem to separate rows. Use only one of them. If the commas are decimal commas, write decimals with a point.".into());
        }
        let split = |l: &&str| Row { cells: l.split(';').map(|c| c.trim().to_string()).collect(), bar: None, spaces: false };
        return Ok(filled.iter().map(split).collect());
    }
    let rows: Vec<&str> = if inner {
        text.trim_end_matches(';').split(';').map(str::trim).collect()
    } else {
        filled.iter().map(|l| l.trim_end_matches(';')).collect()
    };
    rows.iter().enumerate().map(|(i, r)| cells(r, i, name)).collect()
}

fn cells(row: &str, index: usize, name: &str) -> Result<Row, String> {
    let at = format!("{name}, row {}", index + 1);
    if let Some((left, right)) = row.split_once('|') {
        if left.trim().is_empty() || right.trim().is_empty() || right.contains('|') {
            return Err(format!("{at}: use only one bar \"|\", between the coefficients and the right-hand side, such as 2 1 | 5."));
        }
        let (mut left, right) = (cells(left, index, name)?, cells(right, index, name)?);
        left.bar = Some(left.cells.len());
        left.spaces &= right.spaces;
        left.cells.extend(right.cells);
        return Ok(left);
    }
    let row = row.trim_matches(|c| c == ' ' || c == '\n');
    if row.trim().is_empty() {
        return Err(format!("{at} is empty."));
    }
    let separator = ['&', '\t', ','].into_iter().find(|s| row.contains(*s));
    let list: Vec<String> = match separator {
        Some(s) => row.split(s).map(|c| c.trim().to_string()).collect(),
        None => row.split_whitespace().map(str::to_string).collect(),
    };
    if separator == Some(',') {
        // 1,500, 2 or 1,5, 2,5: the commas without a space seem to belong to numbers.
        let after: Vec<&str> = row.split(',').skip(1).collect();
        let tight = after.iter().any(|t| t.starts_with(|c: char| c.is_ascii_digit()));
        if tight && after.iter().any(|t| t.starts_with(char::is_whitespace)) {
            return Err(format!("{at}: some commas are followed by a space and some are not, so it is unclear which ones belong to numbers. {SEPARATE}"));
        }
    }
    for (j, cell) in list.iter().enumerate() {
        let place = format!("{at}, column {}", j + 1);
        if cell.is_empty() {
            return Err(format!("{place} is empty. Write 0 for a zero, and leave out separators at the end of a row."));
        }
        if matches!(cell.as_str(), "-" | "+" | "/") {
            return Err(format!("{place}: the sign \"{cell}\" stands alone. Write -2 and 1/3 without spaces, and work out sums first."));
        }
        if cell.contains(',') || cell.split_whitespace().count() > 1 {
            return Err(format!("{place}: \"{}\" is not one number. {SEPARATE} Put rows on separate lines or separate them with semicolons.", short(cell)));
        }
        let digits = cell.trim_start_matches(['-', '+']);
        if j > 0 && digits.len() == 3 && digits.starts_with('0') && digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("{place}: \"{cell}\" looks like the end of a number with a thousands separator. {SEPARATE}"));
        }
    }
    Ok(Row { cells: list, bar: None, spaces: separator.is_none() })
}
