//! Reads one matrix: plain rows, nested lists, MATLAB or NumPy syntax, or LaTeX.
use crate::number::{entry, short};
use crate::{MAX_CHARS, MAX_SIZE};
use num_rational::BigRational as Q;

const SEPARATE: &str = "Separate entries with a comma and a space, write decimals with a point, and leave out thousands separators.";
pub const EXAMPLE: &str = "Write one row per line, such as 1 2 on the first line and 3 4 on the second, or on one line as 1 2; 3 4.";

pub struct Matrix {
    /// At least one row, all of the same length, at least 1.
    pub values: Vec<Vec<Q>>,
    /// The entries as typed, to show how the input was read.
    pub texts: Vec<Vec<String>>,
    /// Two entries that could also be meant as one number, as a sentence.
    pub doubt: Option<String>,
    /// The doubt is about decimal commas, such as 1,5.
    pub decimal_commas: bool,
    /// Commas without spaces separate the entries of every row.
    pub tight: bool,
}

impl Matrix {
    pub fn transposed(&self) -> Vec<Vec<Q>> {
        crate::flip(&self.values)
    }
    pub fn hint(&self) -> String {
        self.doubt.as_ref().map(|d| format!(" In A, {d}")).unwrap_or_default()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    /// No brackets.
    Plain,
    /// One pair of brackets around everything, such as [1 2; 3 4].
    Outer,
    /// A pair of brackets around each row, or LaTeX: the entries are certain.
    Code,
}

struct Row {
    cells: Vec<String>,
    separator: Option<char>,
    /// No comma is followed by a space.
    tight: bool,
}

pub fn parse(input: &str, name: &str) -> Result<Matrix, String> {
    if input.chars().count() > MAX_CHARS {
        return Err(format!("{name} is longer than {MAX_CHARS} characters. Use entries with fewer digits, or a smaller matrix."));
    }
    let text = normalize(input)?;
    let (text, is_latex) = unwrap(text.trim(), name)?;
    let text = text.trim();
    if text.is_empty() {
        return Err(format!("Matrix {name} is empty. {EXAMPLE}"));
    }
    let (read, mut style) = match bracketed(text, name)? {
        Some(rows) => (rows.iter().enumerate().map(|(i, r)| cells(r, i, name, true)).collect::<Result<Vec<_>, _>>()?, Style::Code),
        None => plain(text, name)?,
    };
    if is_latex {
        style = Style::Code;
    }
    let tight = read.iter().all(|r| r.tight);
    let (doubt, decimal_commas) = match doubt(&read, style) {
        Some((text, decimal)) => (Some(text), decimal),
        None => (None, false),
    };
    let texts: Vec<Vec<String>> = read.into_iter().map(|r| r.cells).collect();
    let width = texts[0].len();
    if let Some(i) = texts.iter().position(|r| r.len() != width) {
        let hint = doubt.map(|d| format!(" Also, {d}")).unwrap_or_default();
        return Err(format!("Every row of {name} needs the same number of entries: row 1 has {width} and row {} has {}. Write 0 for a zero.{hint}", i + 1, texts[i].len()));
    }
    if texts.len() > MAX_SIZE || width > MAX_SIZE {
        return Err(format!("{name} is {} × {width} (rows × columns). The largest supported size is {MAX_SIZE} × {MAX_SIZE}.", texts.len()));
    }
    let mut values = vec![];
    for (i, row) in texts.iter().enumerate() {
        let entry = |(j, t): (usize, &String)| entry(t).map_err(|e| format!("{name}, row {}, column {}: {e}", i + 1, j + 1));
        values.push(row.iter().enumerate().map(entry).collect::<Result<Vec<Q>, String>>()?);
    }
    Ok(Matrix { values, texts, doubt, decimal_commas, tight })
}

/// Replace typographic signs with plain ones.
fn normalize(input: &str) -> Result<String, String> {
    let c: Vec<char> = input.chars().collect();
    let mut out = String::new();
    for (i, &ch) in c.iter().enumerate() {
        match ch {
            '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' => out.push('-'),
            '⁄' | '∕' | '÷' => out.push('/'),
            '\u{feff}' | '\u{200b}' => {}
            '\r' if c.get(i + 1) == Some(&'\n') => {}
            '\r' => out.push('\n'),
            // Spaces that are also used inside numbers: 1 500.
            '\u{a0}' | '\u{202f}' | '\u{2009}' => {
                let digits = c[i + 1..].iter().take_while(|d| d.is_ascii_digit()).count();
                if i > 0 && c[i - 1].is_ascii_digit() && digits == 3 {
                    let around: String = c[i - 1..i + 4].iter().collect();
                    return Err(format!("The fixed space in \"{around}\" could separate two entries or belong to one number. {SEPARATE}"));
                }
                out.push(' ');
            }
            _ => out.push(ch),
        }
    }
    Ok(out)
}

/// Remove what can stand around a matrix: `A =`, `np.array(...)`, LaTeX. The flag is for LaTeX.
fn unwrap(text: &str, name: &str) -> Result<(String, bool), String> {
    if text.contains("\\begin") || text.contains("\\\\") || text.contains("\\frac") || text.contains("\\dfrac") || text.contains("\\tfrac") {
        return latex(text, name).map(|t| (t, true));
    }
    // A line break that arrived as the two characters \ and n.
    let text = text.replace("\\n", "\n");
    let mut text = text.trim_end_matches([';', ',']).trim();
    if let Some((variable, rest)) = text.split_once('=') {
        let variable = variable.trim();
        if variable.chars().next().is_some_and(char::is_alphabetic) && variable.chars().all(|c| c.is_alphanumeric() || c == '_') {
            text = rest.trim();
        }
    }
    // A × B in one field
    let mut closed = false;
    for c in text.chars().filter(|c| !c.is_whitespace()) {
        if closed && matches!(c, '*' | '@' | 'x' | '×' | '·' | '⋅') {
            return Err(two(name));
        }
        closed = matches!(c, ']' | ')' | '}');
    }
    if text.contains('#') || text.contains("//") || text.split('%').skip(1).any(|after| after.trim_start().starts_with(char::is_alphabetic)) {
        return Err(format!("{name} seems to contain a comment. Enter only the numbers."));
    }
    if text.contains('^') {
        return Err(format!("{name} contains \"^\". Use the transpose or power option for the whole matrix, and write 10^3 as 1e3."));
    }
    if text.ends_with(".T") || text.ends_with(['\'', 'ᵀ']) {
        return Err(format!("{name} ends with a transpose sign. Leave it out and use the transpose option instead."));
    }
    for function in ["np.array", "numpy.array", "np.matrix", "numpy.matrix", "sympy.Matrix", "sp.Matrix", "Matrix", "matrix", "array"] {
        if let Some(inner) = text.strip_prefix(function).and_then(|t| t.trim().strip_prefix('(')).and_then(|t| t.strip_suffix(')')) {
            let inner = inner.split_once("dtype").map_or(inner, |(values, _)| values);
            text = inner.trim().trim_end_matches(',');
            break;
        }
    }
    // JSON with numbers as strings: [["1/2", "3"]]
    let text = if text.starts_with('[') { text.replace('"', "") } else { text.to_string() };
    Ok((text, false))
}

fn latex(text: &str, name: &str) -> Result<String, String> {
    let mut body = text.to_string();
    if let Some((_, rest)) = text.split_once("\\begin{") {
        let bad = || format!("{name} is not one complete LaTeX matrix. Use an environment such as \\begin{{bmatrix}} 1 & 2 \\\\ 3 & 4 \\end{{bmatrix}}.");
        let (environment, rest) = rest.split_once('}').ok_or_else(bad)?;
        if !matches!(environment, "matrix" | "pmatrix" | "bmatrix" | "Bmatrix" | "smallmatrix" | "array") {
            return Err(format!("The LaTeX environment \"{}\" is not supported. Use bmatrix, pmatrix or matrix.", short(environment)));
        }
        let (mut inside, after) = rest.split_once(&format!("\\end{{{environment}}}")).ok_or_else(bad)?;
        if after.contains("\\begin") {
            return Err(two(name));
        }
        if after.contains('^') {
            return Err(format!("There is a power or transpose sign after {name}. Leave it out and use the transpose or power option instead."));
        }
        if environment == "array" {
            // The column layout, such as {cc}
            inside = inside.trim().strip_prefix('{').and_then(|t| t.split_once('}')).map(|(_, t)| t).ok_or_else(bad)?;
        }
        body = inside.to_string();
    }
    // Line breaks in LaTeX source mean nothing; only \\ ends a row.
    let mut out = body.replace(['\n', '$'], " ").replace("\\\\", "\n").replace("\\dfrac", "\\frac").replace("\\tfrac", "\\frac");
    // From the last one, so that each pass has less to copy.
    while let Some((before, rest)) = out.rsplit_once("\\frac") {
        let parts = rest.trim_start().strip_prefix('{').and_then(|r| r.split_once('}')).and_then(|(a, r)| {
            let (b, after) = r.trim_start().strip_prefix('{')?.split_once('}')?;
            Some(format!("{}/{}{after}", a.trim(), b.trim()))
        });
        let Some(parts) = parts else {
            return Err("A LaTeX fraction must look like \\frac{1}{3}.".into());
        };
        // In 2\frac{1}{3} the fraction belongs to the 2.
        if before.trim_end_matches(' ').ends_with(|c: char| c.is_ascii_digit()) {
            return Err("A number stands directly before a LaTeX fraction. Write a mixed number as one fraction, such as \\frac{7}{3}.".into());
        }
        out = format!("{before}{parts}");
    }
    Ok(out)
}

fn two(name: &str) -> String {
    format!("There seems to be more than one matrix in {name}. Enter A and B separately, each in its own field.")
}

/// The rows of a bracketed matrix, or None if the text is flat. One pair of
/// brackets around flat text is left to `plain`.
fn bracketed(text: &str, name: &str) -> Result<Option<Vec<String>>, String> {
    let mut open: Vec<char> = vec![];
    let mut rows: Vec<String> = vec![];
    let mut current = String::new();
    let mut outside = String::new();
    let mut previous = ' ';
    // Closed groups of rows; two of them are two matrices.
    let mut groups = 0;
    let nested = max_depth(text);
    if nested > 2 {
        return Err(format!("{name} has more than two levels of brackets. Enter one matrix, such as [[1, 2], [3, 4]]."));
    }
    if nested == 0 || (nested == 1 && single_group(text)) {
        if nested == 0 && text.contains([']', ')', '}']) {
            return Err(format!("A closing bracket in {name} has no opening bracket."));
        }
        return Ok(None);
    }
    for c in text.chars() {
        match c {
            '[' | '(' | '{' => {
                if previous.is_alphanumeric() || previous == '.' {
                    return Err(format!("In {name}, a bracket follows directly after a letter or number. Functions such as sqrt(2) and repeating decimals such as 0.(3) are not supported. Enter plain numbers, such as 1/3."));
                }
                open.push(c);
            }
            ']' | ')' | '}' => {
                let expected = match open.pop() {
                    Some('[') => ']',
                    Some('(') => ')',
                    Some(_) => '}',
                    None => return Err(format!("A closing bracket in {name} has no opening bracket.")),
                };
                if c != expected {
                    return Err(format!("A bracket in {name} is closed with \"{c}\" where \"{expected}\" was expected."));
                }
                if open.len() + 1 == nested {
                    if c == ')' && nested == 1 && !current.contains([',', ' ']) {
                        return Err(format!("\"({})\" in {name} could be a negative number or a row with one entry. Write -5 for a negative number, and leave the round brackets out.", short(&current)));
                    }
                    rows.push(std::mem::take(&mut current));
                }
                groups += usize::from(open.is_empty());
            }
            _ if open.len() == nested => current.push(c),
            _ => outside.push(c),
        }
        previous = c;
    }
    if !open.is_empty() {
        return Err(format!("A bracket in {name} is not closed."));
    }
    if (nested == 2 && groups > 1) || (nested == 1 && rows.iter().any(|r| r.contains([';', '\n']))) {
        return Err(two(name));
    }
    if let Some(c) = outside.chars().find(|c| !c.is_whitespace() && !matches!(c, ',' | ';')) {
        return Err(format!("In {name}, \"{c}\" stands outside the rows. With brackets, every row needs its own pair, such as [[1, 2], [3, 4]]."));
    }
    if let Some(i) = rows.iter().position(|r| r.contains(';')) {
        return Err(format!("Row {} of {name} contains a semicolon. Inside a bracketed row, separate entries with commas.", i + 1));
    }
    if rows.iter().all(|r| r.trim().is_empty()) {
        return Err(format!("Matrix {name} is empty. {EXAMPLE}"));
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
fn plain(text: &str, name: &str) -> Result<(Vec<Row>, Style), String> {
    let (mut text, mut style) = (text, Style::Plain);
    if single_group(text) {
        if text.starts_with('(') && !text.contains([',', ';', ' ', '\n', '\t']) {
            return Err(format!("\"{}\" in {name} could be a negative number or a row with one entry. Write -5 for a negative number, and leave the round brackets out.", short(text)));
        }
        let mut c = text.chars();
        c.next();
        c.next_back();
        text = c.as_str().trim();
        style = Style::Outer;
    }
    let lines: Vec<&str> = text.lines().map(|l| l.trim_matches([' ', '\u{b}', '\u{c}'])).collect();
    let filled: Vec<&str> = lines.iter().copied().filter(|l| !l.trim().is_empty()).collect();
    if filled.is_empty() {
        return Err(format!("Matrix {name} is empty. {EXAMPLE}"));
    }
    // A gap after every line is only spacing, but one gap can also separate two matrices.
    let gaps = (1..lines.len()).filter(|&i| lines[i].trim().is_empty() && !lines[i - 1].trim().is_empty()).count();
    if gaps > 0 && (filled.len() == 2 || gaps + 1 < filled.len()) {
        return Err(format!("There is a blank line between some rows of {name}, which looks like two matrices. Leave out blank lines, and enter A and B separately."));
    }
    let inner = filled.iter().any(|l| l.trim_end_matches(';').contains(';'));
    if inner && filled.len() > 1 {
        return Err(format!("Both line breaks and semicolons seem to separate the rows of {name}. Use only one of them. If the semicolons separate entries, replace them with spaces, and write decimals with a point."));
    }
    let rows: Vec<&str> = if inner {
        text.trim_end_matches(';').split(';').map(str::trim).collect()
    } else {
        filled.iter().map(|l| l.trim_end_matches(';')).collect()
    };
    Ok((rows.iter().enumerate().map(|(i, r)| cells(r, i, name, false)).collect::<Result<_, _>>()?, style))
}

fn cells(row: &str, index: usize, name: &str, code: bool) -> Result<Row, String> {
    let at = format!("{name}, row {}", index + 1);
    if row.contains('|') {
        return Err(format!("{at}: the bar \"|\" is not supported. Leave the bars out."));
    }
    let row = row.trim_matches([' ', '\n']);
    if row.trim().is_empty() {
        return Err(format!("{at} is empty."));
    }
    let separator = ['&', '\t', ','].into_iter().find(|s| row.contains(*s));
    let list: Vec<String> = match separator {
        Some(s) => row.split(s).map(|c| c.trim().to_string()).collect(),
        None => row.split_whitespace().map(str::to_string).collect(),
    };
    if separator == Some(',') && !code {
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
        if matches!(cell.as_str(), "*" | "@" | "×" | "·") {
            return Err(two(name));
        }
        if cell.contains(',') || cell.split_whitespace().count() > 1 {
            return Err(format!("{place}: \"{}\" is not one number. {SEPARATE} Put rows on separate lines or separate them with semicolons.", short(cell)));
        }
        let digits = cell.trim_start_matches(['-', '+']);
        if j > 0 && digits.len() == 3 && digits.starts_with('0') && digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("{place}: \"{cell}\" looks like the end of a number with a thousands separator. {SEPARATE}"));
        }
    }
    let tight = separator == Some(',') && !row.contains(", ");
    Ok(Row { cells: list, separator, tight })
}

/// The first pair of entries that could also be one number, such as 1,500 or 1 1/2.
/// The flag is for decimal commas.
fn doubt(rows: &[Row], style: Style) -> Option<(String, bool)> {
    if style == Style::Code {
        return None;
    }
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    let unsigned = |t: &str| t.trim_start_matches(['-', '+']).to_string();
    let thousands = |w: &[String]| {
        let (left, right) = (unsigned(&w[0]), w[1].split('.').next().unwrap_or(""));
        digits(&left) && left.len() <= 3 && !left.starts_with('0') && digits(right) && right.len() == 3
    };
    let below_one = |t: &str| t.split_once('/').is_some_and(|(a, b)| matches!((a.parse::<u128>(), b.parse::<u128>()), (Ok(a), Ok(b)) if 0 < a && a < b));
    let mixed = |w: &[String]| digits(&unsigned(&w[0])) && unsigned(&w[0]) != "0" && below_one(&w[1]);
    // 1,5 or 1.234,56
    let decimal = |w: &[String]| {
        let left = unsigned(&w[0]);
        let mut groups = left.split('.');
        digits(groups.next().unwrap_or("")) && groups.all(|g| digits(g) && g.len() == 3) && digits(&w[1])
    };
    let pairs = |r: &Row| r.cells.windows(2).map(<[String]>::to_vec).collect::<Vec<_>>();

    if let Some(w) = rows.iter().filter(|r| r.tight).flat_map(pairs).find(|w| thousands(w)) {
        return Some((format!("\"{0},{1}\" was read as two entries, because commas separate entries. If it is one number, write {0}{1}.", w[0], w[1]), false));
    }
    if style == Style::Plain && rows.iter().all(|r| r.tight && r.cells.len() % 2 == 0 && r.cells.chunks(2).all(decimal)) {
        let w = &rows[0].cells;
        return Some((format!("\"{},{}\" was read as two entries, because commas separate entries. If it is one number, write {}.{}.", w[0], w[1], w[0].replace('.', ""), w[1]), true));
    }
    let spaced = |r: &&Row| r.separator.is_none();
    if let Some(w) = rows.iter().filter(spaced).flat_map(pairs).find(|w| mixed(w)) {
        return Some((format!("\"{0} {1}\" was read as two entries, because spaces separate entries. If it is a mixed number, write it as one fraction, such as 3/2 for 1 1/2.", w[0], w[1]), false));
    }
    let width = rows.iter().map(|r| r.cells.len()).min().unwrap_or(0);
    let column = (1..width).find(|&j| rows.iter().all(|r| r.separator.is_none() && thousands(&r.cells[j - 1..=j])));
    column.map(|j| {
        let w = &rows[0].cells[j - 1..=j];
        (format!("\"{0} {1}\" was read as two entries, because spaces separate entries. If it is one number, write {0}{1}.", w[0], w[1]), false)
    })
}
