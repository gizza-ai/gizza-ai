//! Reads a matrix from rows of numbers, nested lists, MATLAB syntax or LaTeX.
//! Same rules as blocks/matrix-inverse/core/src/parse.rs, whose parser is private.
use crate::{MAX_CHARS, MAX_DIGITS, MAX_EXPONENT, MAX_SIZE};
use num_bigint::BigInt;
use num_rational::BigRational as Q;
use num_traits::Zero;

/// Longest number that is accepted, counted as typed.
const MAX_ENTRY_CHARS: usize = 80;
const SEPARATE: &str = "Separate entries with a comma and a space, write decimals with a point, and leave out thousands separators.";
const EXAMPLE: &str = "Write one row per line, such as 4 1 on the first line and 6 3 on the second, or on one line as 4 1; 6 3.";

pub struct Parsed {
    pub values: Vec<Vec<Q>>,
    /// The entries as typed, to show how the input was read.
    pub texts: Vec<Vec<String>>,
}

pub fn parse(input: &str) -> Result<Parsed, String> {
    if input.chars().count() > MAX_CHARS {
        return Err(format!("The input is longer than {MAX_CHARS} characters."));
    }
    let text = unwrap(normalize(input)?.trim())?;
    let text = text.trim();
    if text.is_empty() {
        return Err(format!("Enter a square matrix. {EXAMPLE}"));
    }
    let texts = match bracketed(text)? {
        Some(rows) => {
            let rows: Vec<Vec<String>> = rows.iter().enumerate().map(|(i, r)| cells(r, i)).collect::<Result<_, _>>()?;
            check_shape(&rows, text)?;
            rows
        }
        None => plain(text)?,
    };
    let mut values = vec![];
    for (i, row) in texts.iter().enumerate() {
        let entry = |(j, t): (usize, &String)| entry(t).map_err(|e| format!("Row {}, column {}: {e}", i + 1, j + 1));
        values.push(row.iter().enumerate().map(entry).collect::<Result<Vec<Q>, String>>()?);
    }
    Ok(Parsed { values, texts })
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

/// Remove what can stand around a matrix: `A =`, `np.array(...)`, LaTeX.
fn unwrap(text: &str) -> Result<String, String> {
    if text.contains("\\begin") || text.contains("\\\\") || text.contains("\\frac") {
        return latex(text);
    }
    // A line break that arrived as the two characters \ and n.
    let text = text.replace("\\n", "\n");
    let mut text = text.trim_end_matches(';').trim();
    if let Some((name, rest)) = text.split_once('=') {
        let name = name.trim();
        if name.chars().next().is_some_and(char::is_alphabetic) && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
            text = rest.trim();
        }
    }
    for name in ["np.array", "numpy.array", "np.matrix", "numpy.matrix", "sympy.Matrix", "sp.Matrix", "Matrix", "matrix", "array"] {
        if let Some(inner) = text.strip_prefix(name).and_then(|t| t.trim().strip_prefix('(')).and_then(|t| t.strip_suffix(')')) {
            return Ok(inner.trim().trim_end_matches(',').to_string());
        }
    }
    Ok(text.to_string())
}

fn latex(text: &str) -> Result<String, String> {
    let mut body = text;
    if let Some((_, rest)) = text.split_once("\\begin{") {
        let bad = || "This LaTeX is not one complete matrix. Use an environment such as \\begin{bmatrix} 4 & 1 \\\\ 6 & 3 \\end{bmatrix}.".to_string();
        let (name, rest) = rest.split_once('}').ok_or_else(bad)?;
        if !matches!(name, "matrix" | "pmatrix" | "bmatrix" | "Bmatrix" | "smallmatrix") {
            return Err(format!("The LaTeX environment \"{}\" is not supported. Use bmatrix, pmatrix or matrix.", short(name)));
        }
        let (inside, after) = rest.split_once(&format!("\\end{{{name}}}")).ok_or_else(bad)?;
        if after.contains("\\begin") {
            return Err("There are several matrices. Enter only one.".into());
        }
        if after.contains('^') {
            return Err("Leave out the power after the matrix. Enter the matrix itself: the eigenvalues of a power are the powers of its eigenvalues.".into());
        }
        body = inside;
    }
    // Line breaks in LaTeX source mean nothing; only \\ ends a row.
    let mut out = body.replace(['\n', '$'], " ").replace("\\\\", "\n");
    for command in ["\\dfrac", "\\tfrac", "\\frac"] {
        while let Some((before, rest)) = out.split_once(command) {
            let parts = rest.trim_start().strip_prefix('{').and_then(|r| r.split_once('}')).and_then(|(a, r)| {
                let (b, after) = r.trim_start().strip_prefix('{')?.split_once('}')?;
                Some(format!("{}/{}{after}", a.trim(), b.trim()))
            });
            let Some(parts) = parts else {
                return Err("A LaTeX fraction must look like \\frac{1}{3}.".into());
            };
            out = format!("{before}{parts}");
        }
    }
    Ok(out)
}

/// The rows of a bracketed matrix, or None if the text is flat. One pair of
/// brackets around flat text is left to `plain`.
fn bracketed(text: &str) -> Result<Option<Vec<String>>, String> {
    let mut open: Vec<char> = vec![];
    // Bracket groups at each level: (level, content).
    let mut rows: Vec<String> = vec![];
    let mut current = String::new();
    let mut outside = String::new();
    let mut previous = ' ';
    let nested = max_depth(text);
    if nested > 2 {
        return Err("There are more than two levels of brackets. Enter one matrix, such as [[4, 1], [6, 3]].".into());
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
        return Err(format!("\"{c}\" stands outside the rows. With brackets, every row needs its own pair, such as [[4, 1], [6, 3]]."));
    }
    if let Some(i) = rows.iter().position(|r| r.contains(';')) {
        return Err(format!("Row {} contains a semicolon. Inside a bracketed row, separate entries with commas.", i + 1));
    }
    if rows.is_empty() || rows.iter().all(|r| r.trim().is_empty()) {
        return Err(format!("The matrix is empty. {EXAMPLE}"));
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
fn plain(text: &str) -> Result<Vec<Vec<String>>, String> {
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
        return Err(format!("The matrix is empty. {EXAMPLE}"));
    }
    // One gap in the middle looks like two matrices. A gap after every line is only spacing.
    let gaps = (1..lines.len()).filter(|&i| lines[i].trim().is_empty() && !lines[i - 1].trim().is_empty()).count();
    if gaps > 0 && gaps + 1 < filled.len() {
        return Err("There is a blank line between some rows, which looks like two matrices. Enter only one, without blank lines.".into());
    }
    let inner = filled.iter().any(|l| l.trim_end_matches(';').contains(';'));
    let rows: Vec<Vec<String>> = if inner && filled.len() > 1 {
        // 1;2 and 3;4 on two lines: semicolons separate entries, as in some CSV files.
        if text.contains(',') || filled.iter().any(|l| l.split(';').any(|c| c.split_whitespace().count() > 1)) {
            return Err("Both line breaks and semicolons seem to separate rows. Use only one of them. If the commas are decimal commas, write decimals with a point.".into());
        }
        let split = |l: &&str| l.split(';').map(|c| c.trim().to_string()).collect();
        filled.iter().map(split).collect()
    } else {
        let rows: Vec<&str> = if inner {
            text.trim_end_matches(';').split(';').map(str::trim).collect()
        } else {
            filled.iter().map(|l| l.trim_end_matches(';')).collect()
        };
        rows.iter().enumerate().map(|(i, r)| cells(r, i)).collect::<Result<_, _>>()?
    };
    check_shape(&rows, text)?;
    Ok(rows)
}

fn cells(row: &str, index: usize) -> Result<Vec<String>, String> {
    let at = index + 1;
    if row.contains('|') {
        return Err("The bar \"|\" is not supported. Enter only the square matrix, without bars.".into());
    }
    let row = row.trim_matches(|c| c == ' ' || c == '\n');
    if row.trim().is_empty() {
        return Err(format!("Row {at} is empty."));
    }
    let separator = ['&', '\t', ','].into_iter().find(|s| row.contains(*s));
    let list: Vec<String> = match separator {
        Some(s) => row.split(s).map(|c| c.trim().to_string()).collect(),
        None => row.split_whitespace().map(str::to_string).collect(),
    };
    for (j, cell) in list.iter().enumerate() {
        let place = format!("Row {at}, column {}", j + 1);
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
    Ok(list)
}

/// Other readings of an input, such as 1,500 or 1 1/2 as one number, have fewer
/// entries in the same number of rows. If this one is square, they are not, so
/// only the errors have to mention them.
fn check_shape(rows: &[Vec<String>], text: &str) -> Result<(), String> {
    let width = rows[0].len();
    let mixed = |r: &Vec<String>| r.windows(2).any(|w| w[0].bytes().all(|b| b.is_ascii_digit()) && w[1].contains('/'));
    let hint = if text.contains(',') {
        " Commas separate entries, so write decimals with a point and leave out thousands separators."
    } else if rows.iter().any(mixed) {
        " Spaces separate entries, so write a mixed number such as 1 1/2 as 3/2."
    } else {
        " Spaces separate entries, so write numbers without spaces inside."
    };
    if let Some(i) = rows.iter().position(|r| r.len() != width) {
        return Err(format!("Every row needs the same number of entries: row 1 has {width} and row {} has {}.{hint}", i + 1, rows[i].len()));
    }
    if rows.len() == 1 && width > 1 {
        return Err(format!("There is only one row, with {width} entries. {EXAMPLE}{hint}"));
    }
    let plural = |n: usize, word: &str| format!("{n} {word}{}", if n == 1 { "" } else { "s" });
    if rows.len() != width {
        return Err(format!("This matrix has {} and {}. Only a square matrix, with as many rows as columns, has eigenvalues.{hint}", plural(rows.len(), "row"), plural(width, "column")));
    }
    if width > MAX_SIZE {
        return Err(format!("This is a {width} × {width} matrix. The largest supported size is {MAX_SIZE} × {MAX_SIZE}."));
    }
    Ok(())
}

fn short(token: &str) -> String {
    let start: String = token.chars().take(30).collect();
    if start.len() < token.len() { start + "..." } else { start }
}

/// A number or a fraction of two numbers, with an optional sign.
fn entry(token: &str) -> Result<Q, String> {
    let shown = short(token);
    let bad = || {
        let after = token.strip_prefix(['-', '+']).unwrap_or(token);
        let sum = after.strip_suffix(['+', '-']).is_none() && after.contains(['+', '-']) && !after.contains(|c: char| c.is_alphabetic());
        if sum {
            return format!("\"{shown}\" could be one sum or two entries. Put a space between entries, and work out sums first.");
        }
        let complex = after.strip_suffix(['i', 'j']).is_some_and(|r| r.is_empty() || r.ends_with(|c: char| c.is_ascii_digit()));
        if complex {
            return format!("\"{shown}\" looks like a complex number. The entries must be real numbers; the eigenvalues can still be complex.");
        }
        format!("\"{shown}\" is not a number. Use numbers such as -6, 0.25, 1/3 or 2e-5, without letters or units. Enter the matrix A itself, not A - λI.")
    };
    if token.chars().count() > MAX_ENTRY_CHARS {
        return Err(format!("\"{shown}\" is longer than {MAX_ENTRY_CHARS} characters."));
    }
    let (negative, rest) = match token.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, token.strip_prefix('+').unwrap_or(token)),
    };
    let mut parts = rest.split('/');
    let mut value = number(parts.next().unwrap_or(""))?.ok_or_else(bad)?;
    if let Some(d) = parts.next() {
        let (minus, d) = d.strip_prefix('-').map_or((false, d), |r| (true, r));
        let d = number(d)?.ok_or_else(bad)?;
        if d.is_zero() {
            return Err(format!("\"{shown}\" divides by zero."));
        }
        value /= if minus { -d } else { d };
    }
    if parts.next().is_some() {
        return Err(bad());
    }
    Ok(if negative { -value } else { value })
}

/// An unsigned decimal number, exactly. None if it is not one.
fn number(text: &str) -> Result<Option<Q>, String> {
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((m, e)) => (m, Some(e)),
        None => (text, None),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let plain = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if !plain(whole) || !plain(fraction) || whole.len() + fraction.len() == 0 {
        return Ok(None);
    }
    let power = match exponent {
        None => 0,
        Some(e) => {
            let digits = e.strip_prefix(['+', '-']).unwrap_or(e);
            if digits.is_empty() || !plain(digits) {
                return Ok(None);
            }
            let size = digits.parse::<i64>().unwrap_or(i64::MAX);
            if e.starts_with('-') { -size } else { size }
        }
    };
    let joined = format!("{whole}{fraction}");
    let digits = joined.trim_start_matches('0');
    if digits.is_empty() {
        return Ok(Some(Q::zero()));
    }
    if digits.trim_end_matches('0').len() > MAX_DIGITS {
        return Err(format!("\"{}\" has more than {MAX_DIGITS} significant digits.", short(text)));
    }
    // The power of ten of the first digit.
    let shift = power.saturating_sub(fraction.len() as i64);
    let first = shift.saturating_add(digits.len() as i64 - 1);
    if !(-MAX_EXPONENT..MAX_EXPONENT).contains(&first) {
        return Err(format!("\"{}\" is too large or too small. Numbers other than 0 must be from 1e-{MAX_EXPONENT} to below 1e{MAX_EXPONENT} in size.", short(text)));
    }
    let m = digits.parse::<BigInt>().unwrap_or_default();
    let scale = BigInt::from(10).pow(shift.unsigned_abs() as u32);
    Ok(Some(if shift < 0 { Q::new(m, scale) } else { Q::from(m * scale) }))
}
