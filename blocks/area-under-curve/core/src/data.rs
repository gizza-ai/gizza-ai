//! Reads pasted x,y points and adds up the area below the lines between them.
use crate::parse::quote;
use gizza_ai_number_text::read;

pub const MAX_POINTS: usize = 10_000;
pub const MAX_CHARS: usize = 300_000;

pub struct Points {
    pub p: Vec<(f64, f64)>,
    pub notes: Vec<String>,
}

const FIX: &str = "Write one point per line, such as 0.5, 2 or 0,5; 2, or points such as (0, 1), (2, 5)";

struct Cell {
    line: usize,
    text: String,
    number: String,
    /// The 2 of 1/2.
    below: Option<f64>,
    unit: String,
}

/// Why this cannot be a unit: dropping it would change the number.
fn not_a_unit(unit: &str, spaced: bool) -> Option<&'static str> {
    let mut c = unit.chars();
    let (first, second) = (c.next()?, c.next());
    let slash = first == '/' && spaced && second.is_some_and(char::is_alphabetic);
    if !(first.is_alphabetic() || "°%‰€£¥$′″".contains(first) || slash) {
        return Some("is not clear");
    }
    // 0x10, 2d3, 5*10^3 and 2e
    let sign = |c: char| matches!(c, '+' | '-' | '−' | '^');
    let power = second.is_some_and(|d| d.is_ascii_digit() || sign(d));
    if "xX×dDeEbB".contains(first) && power || matches!(unit, "e" | "E" | "x" | "X" | "×") {
        return Some("is not clear. Write powers of ten as 2e3");
    }
    if matches!(unit, "O" | "o") {
        return Some("has the letter O. Write a zero");
    }
    if matches!(unit, "k" | "mn" | "mio" | "Mio" | "bn" | "tsd" | "Tsd") {
        return Some("has a short form of thousand or million. Write all digits, such as 2000");
    }
    None
}

/// Splits `5 m/s` into the number and the unit. A word in front is not possible.
fn cell(text: &str, line: usize) -> Result<Cell, String> {
    let t = text.trim().trim_matches('"').trim();
    let bad = |why: &str| Err(format!("Line {line}: {why}. {FIX}."));
    if t.is_empty() {
        return bad("a value is missing. Fill it in or delete the line");
    }
    let c: Vec<(usize, char)> = t.char_indices().collect();
    let digit = |i: usize| c.get(i).is_some_and(|c| c.1.is_ascii_digit());
    let sign = |i: usize| matches!(c.get(i), Some((_, '-' | '+' | '−')));
    let power = |i: usize| matches!(c[i].1, 'e' | 'E') && i > 0 && (digit(i + 1) || sign(i + 1) && digit(i + 2));
    let end = (0..c.len()).find(|i| !(c[*i].1.is_ascii_digit() || "+-−–.,'’ \u{a0}\u{202f}".contains(c[*i].1) || power(*i))).map_or(t.len(), |i| c[i].0);
    let (number, mut unit) = (t[..end].trim(), t[end..].trim());
    // 0, 5 split at the space has the cell “0,”
    if !number.chars().any(|c| c.is_ascii_digit()) || number.starts_with(',') || number.ends_with(',') {
        return bad(&format!("{} is not a number", quote(t)));
    }
    let mut spaced = t[..end].ends_with(char::is_whitespace);
    let mut below = None;
    if let Some(rest) = unit.strip_prefix('/').map(str::trim_start).filter(|r| r.starts_with(|c: char| c.is_ascii_digit())) {
        let size = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        let whole = number.trim_start_matches(['-', '+', '−', '–']).bytes().all(|b| b.is_ascii_digit());
        let value = rest[..size].parse::<f64>().unwrap_or(0.0);
        if !whole || value == 0.0 || rest[size..].starts_with(['/', '.', ',']) {
            return bad(&format!("{} is not a clear fraction. Write a decimal number, such as 0.5 for 1/2", quote(t)));
        }
        below = Some(value);
        unit = rest[size..].trim_start();
        spaced = rest[size..].len() > unit.len();
    }
    if unit.contains(char::is_whitespace) || unit.chars().count() > 12 || unit.chars().any(|c| "(),;=:<>±~_".contains(c)) {
        return bad(&format!("the words behind the number in {} are not clear. Leave only the number", quote(t)));
    }
    if let Some(why) = not_a_unit(unit, spaced) {
        return bad(&format!("{} {why}", quote(t)));
    }
    if let Err(e) = read(number) {
        return bad(e.trim_end_matches(" Write for example 1234.5.").trim_end_matches('.'));
    }
    Ok(Cell { line, text: t.into(), number: number.into(), below, unit: unit.into() })
}

/// The digits before the power of ten: in 1.500e3 the mark is a decimal mark.
fn mantissa(t: &str) -> (&str, Option<&str>) {
    t.split_once(['e', 'E']).map_or((t, None), |(m, e)| (m, Some(e)))
}

/// Numbers, with one decimal mark for the whole table.
fn numbers(cells: &[Cell], notes: &mut Vec<String>) -> Result<Vec<f64>, String> {
    // 2000,000 is as unclear as 2,000
    let odd = |t: &str| t.matches(',').count() == 1 && !t.contains('.') && t.split_once(',').is_some_and(|(w, f)| f.len() == 3 && w.trim_start_matches(['-', '+', '−']).len() > 3);
    let mut comma = None;
    let mut point = None;
    for c in cells {
        let (number, power) = mantissa(&c.number);
        let n = read(number)?;
        if power.is_none() && (n.alternative.is_some() || odd(number)) {
            continue;
        }
        match (number.matches(',').count(), number.matches('.').count()) {
            (0, 0) => {}
            // 0.5, 1. and 1,234.5
            (0, 1) => point = point.or(Some(c)),
            (1, 0) => comma = comma.or(Some(c)),
            (k, 1) if k > 1 || number.rfind('.') > number.rfind(',') => point = point.or(Some(c)),
            (1, _) => comma = comma.or(Some(c)),
            // 1,234,567 or 1.234.567
            (_, 0) => point = point.or(Some(c)),
            _ => comma = comma.or(Some(c)),
        }
    }
    if let (Some(a), Some(b)) = (comma, point) {
        return Err(format!("{} in line {} and {} in line {} have different decimal marks. Use the point or the comma for all numbers.", quote(&a.text), a.line, quote(&b.text), b.line));
    }
    let (mut noted, mut grouped, mut divided) = (false, false, false);
    let mut out = Vec::with_capacity(cells.len());
    for c in cells {
        let (number, power) = mantissa(&c.number);
        // 1,500e3: with a power of ten, the only mark is a decimal mark
        let n = if power.is_some() && number.matches(',').count() == 1 && !number.contains('.') { read(&c.number.replace(',', "."))? } else { read(&c.number)? };
        let mut plain = n.plain.clone();
        let other = n.alternative.clone().filter(|_| power.is_none()).or_else(|| (power.is_none() && odd(&c.number)).then(|| c.number.replace(',', "").replace('−', "-")));
        if let Some(other) = other {
            let has_comma = c.number.contains(',');
            // number-text takes the comma for thousands and the point for decimals
            let as_decimal = if has_comma && n.alternative.is_some() { other.clone() } else { n.plain.clone() };
            let as_thousands = if as_decimal == other { n.plain.clone() } else { other };
            plain = match (has_comma, comma, point) {
                (true, None, None) => return Err(format!("Line {}: {} could be {} or {as_thousands}. Write it like that.", c.line, quote(&c.text), bare(&as_decimal))),
                (true, Some(_), _) | (false, None, _) => as_decimal,
                _ => as_thousands,
            };
            if !noted && (has_comma || point.is_none()) {
                let why = match (comma, point) {
                    (Some(o), _) => format!(", because {} has a decimal comma", quote(&o.text)),
                    (_, Some(o)) => format!(", because {} has a decimal point", quote(&o.text)),
                    _ => ", with the point as the decimal mark".into(),
                };
                notes.push(format!("{} was read as {}{why}.", quote(&c.text), bare(&plain)));
                noted = true;
            }
        } else if !grouped && (number.trim().contains([' ', '\'', '’', '\u{a0}', '\u{202f}']) || number.matches(',').count() + number.matches('.').count() > 1) {
            let inner = number.trim_start_matches(['-', '+', '−', '–']).trim();
            if inner.contains([' ', '\'', '’', '\u{a0}', '\u{202f}', ',', '.']) {
                notes.push(format!("{} was read as the one number {}, with separators for thousands.", quote(&c.text), bare(&plain)));
                grouped = true;
            }
        }
        let mut v: f64 = plain.parse().map_err(|_| format!("Line {}: {} could not be read.", c.line, quote(&c.text)))?;
        if let Some(below) = c.below {
            v /= below;
            if !divided {
                notes.push(format!("{} was read as a fraction: {}.", quote(&c.text), crate::show::number(v)));
                divided = true;
            }
        }
        if v.abs() > 1e100 || v != 0.0 && v.abs() < 1e-100 {
            return Err(format!("Line {}: {} is out of range (1e-100 to 1e100).", c.line, quote(&c.text)));
        }
        out.push(v);
    }
    if let Some(c) = comma {
        notes.push(format!("The comma was read as the decimal mark: {} is {}.", quote(&c.text), bare(&read(&if mantissa(&c.number).1.is_some() { c.number.replace(',', ".") } else { c.number.clone() })?.plain)));
    }
    Ok(out)
}

/// The same unit in a whole column, or none.
fn units(cells: &[&Cell], name: &str) -> Result<Option<String>, String> {
    let mut first: Option<&Cell> = None;
    if let (Some(a), Some(b)) = (cells.iter().find(|c| !c.unit.is_empty()), cells.iter().find(|c| c.unit.is_empty())) {
        return Err(format!("{} in line {} has something behind the number, but {} in line {} has not. Write the same unit behind every {name} value, or only numbers.", quote(&a.text), a.line, quote(&b.text), b.line));
    }
    for c in cells.iter().filter(|c| !c.unit.is_empty()) {
        match first {
            Some(f) if f.unit != c.unit => {
                return Err(format!("The {name} values have different units: {} in line {} and {} in line {}. Convert them to one unit.", quote(&f.text), f.line, quote(&c.text), c.line))
            }
            None => first = Some(c),
            _ => {}
        }
    }
    Ok(first.map(|c| c.unit.clone()))
}

/// (0, 1), (2, 5) or [[0, 1], [2, 5]]
fn groups(text: &str) -> Result<Vec<Vec<Cell>>, String> {
    let mut out = Vec::new();
    let mut inner: Option<String> = None;
    let mut line = 1;
    for c in text.chars() {
        match (c, &mut inner) {
            ('(' | '[' | '{', _) => inner = Some(String::new()),
            (')' | ']' | '}', Some(s)) => {
                let commas = s.matches(',').count();
                let parts: Vec<&str> = if s.contains(';') {
                    s.split(';').collect()
                } else if commas == 1 {
                    s.split(',').collect()
                } else if commas == 0 {
                    s.split_whitespace().collect()
                } else {
                    return Err(format!("Line {line}: ({s}) has more than one comma. With decimal commas write a semicolon between x and y: (0,5; 1,25)."));
                };
                if parts.len() != 2 {
                    return Err(format!("Line {line}: {} is not a point with x and y. {FIX}.", quote(&format!("({s})"))));
                }
                out.push(vec![cell(parts[0], line)?, cell(parts[1], line)?]);
                inner = None;
            }
            ('\n', s) => {
                line += 1;
                if let Some(s) = s {
                    s.push(' ');
                }
            }
            (c, Some(s)) => s.push(c),
            (c, None) if c.is_whitespace() || ",;)]}".contains(c) => {}
            (c, None) => return Err(format!("Line {line}: {} stands between the points. {FIX}.", quote(&c.to_string()))),
        }
    }
    if inner.is_some() {
        return Err("The last point has no closing bracket.".into());
    }
    Ok(out)
}

fn split<'a>(line: &'a str, sep: char) -> Vec<&'a str> {
    match sep {
        ' ' => line.split_whitespace().collect(),
        '|' => line.trim().trim_matches('|').split('|').collect(),
        s => {
            let mut v: Vec<&'a str> = line.split(s).collect();
            // a separator at the end of every line is common in exports
            if v.len() > 2 && v[v.len() - 1].trim().is_empty() {
                v.pop();
            }
            v
        }
    }
}

/// 0,1,000: x = 0 and y = 1000, or three values?
fn thousands(parts: &[&str]) -> bool {
    let [_, a, b] = parts else { return false };
    let (a, b) = (a.trim().trim_start_matches(['-', '+', '−']), b.trim());
    (1..=3).contains(&a.len()) && b.len() == 3 && [a, b].iter().all(|t| t.bytes().all(|b| b.is_ascii_digit())) && !a.starts_with('0')
}

/// Two rows, the first with x and the second with y.
fn rows(lines: &[(usize, &str)]) -> Result<Option<(Vec<Vec<Cell>>, String)>, String> {
    let [a, b] = lines else { return Ok(None) };
    let Some(sep) = ['\t', ';', '|', ',', ' '].into_iter().find(|s| a.1.contains(*s) && b.1.contains(*s)) else { return Ok(None) };
    let read = |l: &(usize, &str)| -> Option<(Vec<Cell>, bool)> {
        let mut parts = split(l.1, sep);
        let label = parts.first().is_some_and(|p| !starts_number(p));
        if label {
            // “x: 0” before the first comma holds the first value, too
            match parts[0].rsplit_once([':', '=']).filter(|(_, v)| starts_number(v)) {
                Some((_, value)) => parts[0] = value,
                None if parts[0].split_whitespace().any(starts_number) => return None,
                None => drop(parts.remove(0)),
            }
        }
        let cells: Result<Vec<Cell>, String> = parts.iter().map(|p| cell(p, l.0)).collect();
        // 0,5 1,0 1,5
        cells.ok().filter(|c| c.len() >= 3 && !(sep == ' ' && c.iter().any(|c| c.number.contains(',')))).map(|c| (c, label))
    };
    let (Some((x, p)), Some((y, q))) = (read(a), read(b)) else { return Ok(None) };
    // Without names, 0 1 500 over 1 2 000 can be a table with a space for the thousands
    let spaces = |r: &[Cell]| sep == ' ' && r.len() == 3 && r[2].number.len() == 3 && r[1].number.len() <= 3;
    if x.len() != y.len() || p != q || !p && (spaces(&x) || spaces(&y)) {
        return Ok(None);
    }
    if !p && sep == ',' && thousands(&split(a.1, ',')) && thousands(&split(b.1, ',')) {
        // 000 is not a value of its own
        if [a.1, b.1].iter().any(|l| l.ends_with("000")) {
            return Ok(None);
        }
        return Err(format!("Line {}: {1} could be two values with a comma for the thousands, or a row of three values. Write thousands without a comma ({2}), or put names in front of the two rows (x: {1}).", a.0, quote(a.1).trim_matches(['“', '”']), a.1.trim().split_once(',').map_or(String::new(), |(x, y)| format!("{x},{}", y.replace(',', "")))));
    }
    let pairs = x.into_iter().zip(y).map(|(x, y)| vec![x, y]).collect();
    Ok(Some((pairs, "The first row was read as x and the second row as y.".into())))
}

/// 1.500 as 1.5
fn bare(plain: &str) -> &str {
    if plain.contains('.') { plain.trim_end_matches('0').trim_end_matches('.') } else { plain }
}

fn starts_number(t: &str) -> bool {
    let t = t.trim().trim_matches('"').trim_start_matches(['-', '+', '−', '.', ',', ' ']);
    t.starts_with(|c: char| c.is_ascii_digit())
}

fn table(text: &str, notes: &mut Vec<String>) -> Result<Vec<Vec<Cell>>, String> {
    let ruler = |l: &str| l.contains('-') && l.chars().all(|c| "|-: ".contains(c));
    let mut lines: Vec<(usize, &str)> = text.lines().enumerate().map(|(i, l)| (i + 1, l.trim_matches([' ', '\r', '\u{feff}']))).filter(|(_, l)| !l.trim().is_empty() && !ruler(l)).collect();
    if let Some((r, note)) = rows(&lines)? {
        notes.push(note);
        return Ok(r);
    }
    // Lines without any value in front are headings
    let sep = |l: &str| ['\t', ';', '|', ','].into_iter().find(|s| l.contains(*s)).unwrap_or(' ');
    let headings = lines.iter().take_while(|(_, l)| !split(l, sep(l)).iter().any(|c| starts_number(c))).count();
    if headings == lines.len() {
        return Err(format!("There are no numbers in the data. {FIX}."));
    }
    if headings > 3 {
        return Err(format!("The first {headings} lines have no numbers. Delete everything but the values."));
    }
    for (n, l) in lines.drain(..headings) {
        notes.push(format!("Line {n} was taken as a heading and left out: {}.", quote(l)));
    }
    let all = |sep: char| -> Result<Vec<Vec<Cell>>, String> {
        lines
            .iter()
            .map(|(n, l)| {
                let parts = split(l, sep);
                match parts.len() {
                    2 => parts.iter().map(|p| cell(p, *n)).collect(),
                    1 => Err(format!("Line {n}: {} has only one value. Each line needs x and y. {FIX}.", quote(l))),
                    3 if sep == ',' && thousands(&parts) => Err(format!("Line {n}: {} has 3 values. If the last comma separates thousands, write the number without it: {},{}{}. Otherwise delete the third column.", quote(l), parts[0].trim(), parts[1].trim(), parts[2].trim())),
                    k => Err(format!("Line {n}: {} has {k} values. Each line needs exactly two, x and y: delete the other columns{}. {FIX}.", quote(l), if l.contains(',') { ", and with decimal commas write a semicolon between x and y" } else { "" })),
                }
            })
            .collect()
    };
    if let Some(s) = ['\t', ';', '|'].into_iter().find(|s| lines.iter().any(|(_, l)| l.contains(*s))) {
        return all(s);
    }
    if !lines.iter().any(|(_, l)| l.contains(',')) {
        return all(' ');
    }
    let (by_comma, by_space) = (all(','), all(' '));
    let both = lines.iter().all(|(_, l)| l.split_whitespace().all(|t| t.trim_matches(',').contains(',')));
    match (by_comma, by_space) {
        (Ok(_), Ok(_)) | (Err(_), Ok(_)) if both || lines.iter().all(|(_, l)| l.matches(',').count() == 1 && split(l, ',').iter().all(|p| cell(p, 1).is_ok())) => {
            let l = lines[0].1;
            Err(format!("Line {}: {} could be decimal commas or several values. Write a semicolon between x and y, such as 0,5; 1,25, or use decimal points.", lines[0].0, quote(l)))
        }
        (Ok(r), _) | (Err(_), Ok(r)) => Ok(r),
        (Err(e), Err(_)) => Err(e),
    }
}

pub fn parse(text: &str) -> Result<Points, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("The data have more than {MAX_CHARS} characters."));
    }
    let mut notes = Vec::new();
    let t = text.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let pairs = if t.starts_with(['(', '[', '{']) { groups(t)? } else { table(text, &mut notes)? };
    if pairs.len() > MAX_POINTS {
        return Err(format!("There are {} points; at most {MAX_POINTS} are possible. Leave out every second one.", pairs.len()));
    }
    for (i, name) in ["x", "y"].into_iter().enumerate() {
        let column: Vec<&Cell> = pairs.iter().map(|p| &p[i]).collect();
        if let Some(u) = units(&column, name)? {
            notes.push(format!("The unit {} of the {name} values was not used: the area is in units of x times units of y.", quote(&u)));
        }
    }
    let cells: Vec<Cell> = pairs.into_iter().flatten().collect();
    let v = numbers(&cells, &mut notes)?;
    let mut p: Vec<(f64, f64)> = v.chunks(2).map(|c| (c[0], c[1])).collect();
    let sorted = p.windows(2).all(|w| w[0].0 <= w[1].0);
    if !sorted {
        p.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    let before = p.len();
    p.dedup();
    if p.len() < before {
        let n = before - p.len();
        notes.push(format!("{n} repeated point{} left out.", if n == 1 { " was" } else { "s were" }));
    }
    if let Some(w) = p.windows(2).find(|w| w[0].0 == w[1].0) {
        if !sorted {
            return Err(format!("x = {} has several y values, and the x values are not in order, so it is not clear which y comes first. Sort the points, or replace repeated measurements by their mean.", w[0].0));
        }
        notes.push(format!("x = {} has several y values. They were used as a vertical step, in the order given. If they are repeated measurements, replace them by their mean.", w[0].0));
    }
    if !sorted {
        notes.push("The points were not in order of x. They were sorted.".into());
    }
    if p.len() < 2 || p[0].0 == p[p.len() - 1].0 {
        return Err(format!("At least two points with different x are needed. {FIX}."));
    }
    Ok(Points { p, notes })
}

#[derive(Debug, PartialEq)]
pub struct Areas {
    pub signed: f64,
    pub above: f64,
    pub below: f64,
}

pub fn trapezoid(p: &[(f64, f64)]) -> Areas {
    let mut a = Areas { signed: 0.0, above: 0.0, below: 0.0 };
    for w in p.windows(2) {
        let ((x, u), (y, v)) = (w[0], w[1]);
        let h = y - x;
        a.signed += h * (u / 2.0 + v / 2.0);
        // A line that crosses the axis makes two triangles
        if (u > 0.0 && v < 0.0) || (u < 0.0 && v > 0.0) {
            let t = h * (u / (u - v));
            let (first, second) = (t * u / 2.0, (h - t) * v / 2.0);
            a.above += first.max(second);
            a.below -= first.min(second);
        } else {
            let s = h * (u / 2.0 + v / 2.0);
            if s > 0.0 { a.above += s } else { a.below -= s }
        }
    }
    a
}

pub enum Simpson {
    Value { value: f64, even: bool, odd_end: bool, uneven_pair: bool },
    No(&'static str),
}

/// Parabolas through three points each, also for uneven spacing. With an odd number of intervals
/// the last one gets the parabola through the last three points (Cartwright 2017), as in SciPy.
pub fn simpson(p: &[(f64, f64)]) -> Simpson {
    if p.len() < 3 {
        return Simpson::No("it needs at least 3 points");
    }
    let h: Vec<f64> = p.windows(2).map(|w| w[1].0 - w[0].0).collect();
    if h.contains(&0.0) {
        return Simpson::No("it is not possible with a vertical step");
    }
    let n = h.len();
    let mut s = 0.0;
    let mut uneven_pair = false;
    let pair = |i: usize| {
        let (a, b) = (h[i], h[i + 1]);
        (a + b) / 6.0 * ((2.0 - b / a) * p[i].1 + (a + b) / a * ((a + b) / b) * p[i + 1].1 + (2.0 - a / b) * p[i + 2].1)
    };
    for i in (0..n - n % 2).step_by(2) {
        s += pair(i);
        uneven_pair |= h[i] / h[i + 1] > 2.0 || h[i + 1] / h[i] > 2.0;
    }
    if n % 2 == 1 {
        let (a, b) = (h[n - 2], h[n - 1]);
        s += (2.0 * b * b + 3.0 * a * b) / (6.0 * (a + b)) * p[n].1 + (b * b + 3.0 * a * b) / (6.0 * a) * p[n - 1].1 - b * b * b / (6.0 * a * (a + b)) * p[n - 2].1;
        uneven_pair |= b / a > 2.0;
    }
    let mean = (p[n].0 - p[0].0) / n as f64;
    Simpson::Value { value: s, even: h.iter().all(|h| (h - mean).abs() <= 1e-6 * mean), odd_end: n % 2 == 1, uneven_pair }
}
