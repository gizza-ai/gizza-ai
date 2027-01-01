//! Reads the list of categories: a name, a score and a weight per line.
use crate::number::{int, is_letter_grade, is_number_like, letter_error, number, shorten, tidy, value, Kind, Value, Q};
use num_traits::{One, Zero};

pub const MAX_CHARS: usize = 20_000;
pub const MAX_ROWS: usize = 200;
const HOW: &str = "Write a name, the score and the weight, separated by commas, like \"Homework, 92, 20%\", or \"Final, -, 30%\" if it is not graded yet. Put each category on its own line or a semicolon between them.";
/// Stands for a weight in brackets that was taken out of the line.
const CUT: char = '\u{1}';

#[derive(Clone, Debug)]
pub struct Row {
    pub name: String,
    /// None: not graded yet.
    pub score: Option<Value>,
    /// None in every row if the points possible are the weights.
    pub weight: Option<Value>,
    /// Points possible, if known.
    pub out_of: Option<Q>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Column {
    Name,
    Score,
    Max,
    Weight,
}

/// The parts of one line as text.
#[derive(Clone, PartialEq, Debug)]
struct Parts {
    name: String,
    values: Vec<String>,
    /// From brackets: Homework (30%).
    weight: Option<String>,
}

fn is_marker(s: &str) -> bool {
    matches!(
        s.to_lowercase().as_str(),
        "" | "-" | "–" | "—" | "--" | "?" | "n/a" | "na" | "tbd" | "tba" | "ungraded" | "pending" | "none" | "not graded" | "not graded yet" | "not yet graded" | "not yet" | "to be graded" | "upcoming"
    )
}

/// "-/100": not graded, but the points possible are known.
fn marker_points(s: &str) -> Option<&str> {
    let (mark, max) = s.split_once('/')?;
    (is_marker(mark) && is_number_like(max)).then_some(max)
}

fn is_value(s: &str) -> bool {
    is_number_like(s) || is_marker(s) || marker_points(s).is_some()
}

/// Splits at commas that are not inside quotes. `inside`: a comma between two digits
/// belongs to the number.
fn split(line: &str, cells: bool, inside: bool) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let digit = |i: Option<usize>| i.and_then(|i| chars.get(i)).is_some_and(|c| c.is_ascii_digit());
    let mut out = vec![String::new()];
    let mut quoted = false;
    for (i, &c) in chars.iter().enumerate() {
        let in_number = inside && digit(i.checked_sub(1)) && digit(Some(i + 1));
        let cut = match c {
            CUT => true,
            '\t' | '|' => cells,
            ',' => !cells && !in_number,
            _ => false,
        };
        match out.last_mut() {
            Some(piece) if c == '"' && (quoted || piece.trim().is_empty()) => quoted = !quoted,
            Some(piece) if quoted || !cut => piece.push(c),
            _ => out.push(String::new()),
        }
    }
    out.iter().map(|p| tidy(p)).collect()
}

/// Takes "(30%)" out of a line.
fn take_brackets(line: &str) -> (String, Option<String>) {
    let mut from = 0;
    while let Some(open) = line.get(from..).and_then(|r| r.find('(')).map(|i| i + from) {
        let Some(close) = line.get(open..).and_then(|r| r.find(')')).map(|i| i + open) else { break };
        let inside = tidy(line.get(open + 1..close).unwrap_or(""));
        if inside.ends_with('%') && is_number_like(&inside) && !inside.contains('/') {
            let (before, after) = (line.get(..open).unwrap_or(""), line.get(close + 1..).unwrap_or(""));
            return (format!("{before}{CUT}{after}"), Some(inside));
        }
        from = close + 1;
    }
    (line.to_string(), None)
}

/// A number that may belong to the name, as in "Exam 1".
fn small(s: &str) -> bool {
    s.len() <= 2 && s.parse::<u32>().is_ok_and(|n| n <= 20)
}

/// "Exam 1 90": exam 1, or an exam with the score 1?
fn check_numbered<S: AsRef<str>>(name: &[S], values: &[S], text: &str) -> Result<(), String> {
    match values.first().map(S::as_ref) {
        Some(n) if small(n) && !name.last().is_some_and(|w| is_number_like(w.as_ref())) => {
            let name = shorten(&name.iter().map(S::as_ref).collect::<Vec<_>>().join(" "));
            Err(format!(
                "\"{}\" can be read in two ways: a category called \"{name} {n}\", or \"{name}\" with the number {n}. Put commas around the name and each number, like \"{name} {n}, 85, 30%\" or \"{name}, {n}%, 30%\".",
                shorten(text)
            ))
        }
        _ => Ok(()),
    }
}

/// The values at the end of a text without commas, and the name before them.
fn from_words(text: &str, want: usize) -> Result<(String, Vec<String>), String> {
    let mut words: Vec<String> = text.split(' ').filter(|w| !w.is_empty()).map(String::from).collect();
    // "Final not graded yet 30%"
    for i in 0..words.len() {
        for len in [3, 2] {
            if words.get(i..i + len).is_some_and(|w| is_marker(&w.join(" "))) {
                words.splice(i..i + len, ["n/a".to_string()]);
            }
        }
    }
    let mut values: Vec<String> = Vec::new();
    while values.len() < want && words.last().is_some_and(|w| is_value(w)) {
        values.insert(0, words.pop().unwrap_or_default());
    }
    let named = words.iter().any(|w| w.chars().any(char::is_alphabetic));
    if let [first, second] = &values[..] {
        // "Quiz - 45/50" and "Exam 1 45/50" have one value.
        let points = second.contains('/');
        if named && !points && matches!(first.as_str(), "-" | "–" | "—") && !words.last().is_some_and(|w| is_number_like(w)) {
            let name = words.join(" ");
            return Err(format!(
                "\"{}\" can be read in two ways: {second} is the score, or the weight of something not graded yet. Use commas, like \"{name}, 92, 30%\" or \"{name}, -, 30%\".",
                shorten(text)
            ));
        }
        if named && points && (is_marker(first) || small(first)) {
            words.push(values.remove(0));
        }
    }
    if named {
        check_numbered(&words, &values, text)?;
    }
    if let Some(extra) = words.iter().find(|w| is_number_like(w) && (w.contains('%') || w.contains('/') || w.parse::<f64>().map_or(true, |n| n > 20.0 || n.fract() != 0.0))) {
        return Err(format!(
            "\"{}\" has too many numbers: it is not clear what {extra} is. {HOW}",
            shorten(text)
        ));
    }
    if !named && !words.is_empty() && words.iter().any(|w| is_number_like(w)) {
        return Err(format!("\"{}\" has too many numbers. {HOW}", shorten(text)));
    }
    while words.last().is_some_and(|w| is_marker(w)) {
        words.pop();
    }
    Ok((words.join(" "), values))
}

fn parts(line: &str, cells: bool, inside: bool) -> Result<Parts, String> {
    let (line, weight) = take_brackets(line);
    let want = if weight.is_some() { 1 } else { 2 };
    // "Homework: 92, 30%"
    if let Some((name, rest)) = line.rsplit_once(':') {
        let pieces = split(rest, cells, inside);
        let words: Vec<&str> = pieces.iter().flat_map(|p| if is_value(p) { vec![p.as_str()] } else { p.split(' ').collect() }).filter(|w| !w.is_empty()).collect();
        if !words.is_empty() && words.iter().all(|w| is_value(w)) {
            if words.len() > want {
                return Err(format!("\"{}\" has too many numbers. {HOW}", shorten(&line.replace(CUT, " "))));
            }
            let name = tidy(&name.replace(CUT, " "));
            return Ok(Parts { name, values: words.iter().map(|w| w.to_string()).collect(), weight });
        }
    }
    let mut pieces = split(&line, cells, inside);
    if cells && line.trim_start().starts_with('|') {
        pieces.remove(0);
    }
    if weight.is_some() {
        // The cut leaves empty pieces next to the commas.
        pieces.retain(|p| !p.is_empty());
    }
    // A comma or bar at the end of the line.
    if pieces.len() > 1 && pieces.last().is_some_and(String::is_empty) {
        pieces.pop();
    }
    let shown = shorten(&line.replace(CUT, " "));
    let values_at_end = pieces.iter().rev().take(want).take_while(|p| is_value(p)).count();
    if values_at_end == want && pieces.len() == want + 1 {
        // A name may be a number here, but "90, 30, 20" is more likely a mistake.
        if is_number_like(&pieces[0]) {
            return Err(format!("\"{shown}\" has too many numbers. {HOW}"));
        }
        return Ok(Parts { name: pieces[0].clone(), values: pieces[1..].to_vec(), weight });
    }
    if values_at_end == pieces.len() {
        return Ok(Parts { name: String::new(), values: pieces, weight });
    }
    if pieces.len() == 1 {
        let (name, values) = from_words(&pieces[0], want)?;
        return Ok(Parts { name, values, weight });
    }
    if pieces.len() == 2 && want == 2 && values_at_end == 1 {
        let (name, mut values) = from_words(&pieces[0], 1)?;
        values.push(pieces[1].clone());
        return Ok(Parts { name, values, weight });
    }
    if let Some(letter) = pieces.iter().skip(1).find(|p| is_letter_grade(p)) {
        return Err(letter_error(letter));
    }
    let numbers = pieces.iter().filter(|p| is_number_like(p)).count();
    if numbers > 2 {
        return Err(format!("\"{shown}\" has {numbers} numbers. {HOW} Write points as 45/50."));
    }
    Err(format!("\"{shown}\" is not clear. {HOW}"))
}

/// A score such as 234/1, which only appears if a comma was split wrongly.
fn plausible(p: &Parts) -> bool {
    p.values.iter().all(|v| {
        let mut ignored = Vec::new();
        !v.contains('/') || marker_points(v).is_some() || value(v, "", &mut ignored).is_ok_and(|v| v.q <= int(200))
    })
}

fn read_line(line: &str, notes: &mut Vec<String>) -> Result<Parts, String> {
    if line.contains('\t') || line.contains('|') {
        return parts(line, true, true);
    }
    let split = parts(line, false, false).and_then(|p| {
        if plausible(&p) { Ok(p) } else { Err(format!("\"{}\" is not clear. {HOW}", shorten(line))) }
    });
    let whole = parts(line, false, true);
    if split == whole {
        return whole;
    }
    let count = |r: &Result<Parts, String>| r.as_ref().map_or(0, |p| p.values.len() + usize::from(p.weight.is_some()));
    let shown = shorten(line);
    match (count(&split), count(&whole)) {
        (2, 2) => Err(format!("\"{shown}\" can be read in two ways, because a comma can separate numbers or be a decimal comma. Use a decimal point and put a space after commas between numbers.")),
        // "Homework, 87,5": the other comma has a space, so this one may be a decimal comma.
        (2, 1) if line.contains(", ") => Err(format!("\"{shown}\" can be read in two ways: is the comma without a space a decimal comma? Use a decimal point, and put a space after commas between numbers. Each category needs a score and a weight.")),
        (2, _) => {
            // Not for "Homework,87,30", where the first comma shows what commas mean.
            if whole.is_ok() && self::split(line, false, true).len() == 1 {
                if let Ok(Parts { values, .. }) = &split {
                    notes.push(format!("\"{shown}\" was read as the score {} and the weight {}.", values[0], values.get(1).map_or("", |v| v)));
                }
            }
            split
        }
        (_, 1 | 2) => whole,
        (1, _) => split,
        _ => whole.or(split),
    }
}

fn header(line: &str) -> Result<Option<Vec<Column>>, String> {
    if line.contains(|c: char| c.is_ascii_digit()) {
        return Ok(None);
    }
    let cells = line.contains('\t') || line.contains('|');
    let mut names = split(line, cells, true);
    if names.len() == 1 {
        names = names[0].split(' ').map(String::from).collect();
    }
    names.retain(|n| !n.is_empty());
    let column = |name: &String| {
        let name = name.to_lowercase();
        let name = name.trim_end_matches([')', '%', ' ']).trim_end_matches([' ', '(']);
        Some(match name {
            "name" | "category" | "categories" | "item" | "assignment" | "assessment" | "task" | "component" | "course work" | "coursework" | "type" | "exam" | "assignment/exam" | "description" => Column::Name,
            "score" | "scores" | "grade" | "grades" | "mark" | "marks" | "result" | "percent" | "percentage" | "earned" | "points earned" | "average" | "your score" | "your grade" => Column::Score,
            "max" | "maximum" | "out of" | "possible" | "points possible" | "total" | "total points" | "max points" | "max score" => Column::Max,
            "weight" | "weights" | "worth" | "weighting" | "weightage" | "% of grade" | "percent of grade" => Column::Weight,
            _ => return None,
        })
    };
    let columns: Vec<Option<Column>> = names.iter().map(column).collect();
    let has = |c: Column| columns.iter().filter(|x| **x == Some(c)).count();
    if has(Column::Weight) == 0 && has(Column::Max) == 0 || columns.len() < 2 {
        return Ok(None);
    }
    if let Some(i) = columns.iter().position(Option::is_none) {
        return Err(format!("The header line has a column \"{}\" that I do not know. Use Name, Score, Weight and, for points, Max.", shorten(&names[i])));
    }
    let columns: Vec<Column> = columns.into_iter().flatten().collect();
    if has_twice(&columns) || !columns.contains(&Column::Score) {
        return Err("The header line needs one Score column and one Weight column, like \"Name, Score, Weight\".".into());
    }
    Ok(Some(columns))
}

fn has_twice(columns: &[Column]) -> bool {
    columns.iter().enumerate().any(|(i, c)| columns[..i].contains(c))
}

/// A line under a header: one cell per column.
fn by_header(line: &str, columns: &[Column]) -> Result<Parts, String> {
    let cells = line.contains('\t') || line.contains('|');
    let n = columns.len();
    let mut numbered = Ok(());
    let options = [true, false].map(|inside| {
        let mut pieces = split(line, cells, inside);
        if line.trim_start().starts_with('|') {
            pieces.remove(0);
        }
        if pieces.len() > n && pieces.last().is_some_and(String::is_empty) {
            pieces.pop();
        }
        if pieces.len() == 1 && n > 1 && columns[0] == Column::Name {
            let words: Vec<&str> = pieces[0].split(' ').collect();
            if words.len() >= n {
                let (name, rest) = words.split_at(words.len() - (n - 1));
                numbered = check_numbered(name, rest, line);
                pieces = std::iter::once(name.join(" ")).chain(rest.iter().map(|w| w.to_string())).collect();
            }
        }
        (pieces.len() == n).then_some(pieces)
    });
    numbered?;
    let pieces = match options {
        [Some(a), Some(b)] if a != b => return Err(format!("\"{}\" can be read in two ways. Use a decimal point instead of a decimal comma.", shorten(line))),
        [Some(p), _] | [_, Some(p)] => p,
        _ => return Err(format!("\"{}\" does not have {n} parts like the header line. Separate them with commas, and write - for a score that is missing.", shorten(line))),
    };
    let get = |c: Column| columns.iter().position(|x| *x == c).map(|i| pieces[i].clone());
    let mut score = get(Column::Score).unwrap_or_default();
    if let Some(max) = get(Column::Max).filter(|m| !is_marker(m)) {
        if score.contains(['/', '%']) || max.contains(['/', '%']) {
            return Err(format!("\"{}\": with a Max column, the score and the maximum must be plain points.", shorten(line)));
        }
        score = format!("{}/{max}", if is_marker(&score) { "-" } else { &score });
    }
    if let Some(bad) = [Some(&score), get(Column::Weight).as_ref()].into_iter().flatten().find(|v| !is_value(v)) {
        if is_letter_grade(bad) {
            return Err(letter_error(bad));
        }
        return Err(format!("\"{}\" is not a score or weight. Write a number, or - for a score that is missing.", shorten(bad)));
    }
    let mut values = vec![score];
    values.extend(get(Column::Weight));
    Ok(Parts { name: get(Column::Name).unwrap_or_default(), values, weight: None })
}

fn check_words(line: &str) -> Result<(), String> {
    let lower = tidy(line).to_lowercase();
    let unclear = |w: &str| matches!(w.trim(), "missing" | "absent" | "excused" | "exempt" | "dropped");
    if lower.split([',', '|', ':']).any(unclear) || lower.split(' ').next_back().is_some_and(unclear) {
        return Err(format!(
            "\"{}\": say how it counts. Write 0 if it counts as zero, - if it is not graded yet, or leave the line out if it does not count.",
            shorten(line)
        ));
    }
    Ok(())
}

/// `settled`: a highest grade or a weight total is set, so large weights and small
/// scores are no sign of a wrong order.
pub fn read(text: &str, settled: bool, notes: &mut Vec<String>) -> Result<Vec<Row>, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("categories is longer than {MAX_CHARS} characters."));
    }
    let text = text.replace("\r\n", "\n").replace("\\n", "\n").replace(['\r', '\u{2028}', CUT], "\n");
    let text = text.trim_start_matches('\u{feff}');
    if text.trim_start().starts_with(['[', '{']) {
        return Err(format!("categories must be text, not JSON. {HOW}"));
    }
    let ruler = |l: &str| l.contains('|') && l.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '));
    let lines: Vec<&str> = text
        .split(['\n', ';'])
        .map(|l| {
            let l = l.trim_matches(|c: char| c.is_whitespace() && c != '\t').trim_start_matches(['*', '•']).trim_matches(' ');
            // A list dash, not a missing score.
            l.strip_prefix("- ").filter(|r| r.starts_with(char::is_alphabetic)).unwrap_or(l)
        })
        .filter(|l| !l.trim().is_empty() && !ruler(l))
        .collect();
    if lines.is_empty() {
        return Err(format!("categories is empty. {HOW}"));
    }
    let columns = header(lines[0])?;
    let body = if columns.is_some() { &lines[1..] } else { &lines[..] };
    if body.is_empty() {
        return Err(format!("There is only a header line. {HOW}"));
    }
    if body.len() > MAX_ROWS {
        return Err(format!("categories has {} lines, more than the limit of {MAX_ROWS}.", body.len()));
    }
    let mut table = Vec::new();
    for (i, line) in body.iter().enumerate() {
        let at = |e: String| format!("categories, line {}: {e}", i + 1 + usize::from(columns.is_some()));
        check_words(line).map_err(at)?;
        table.push(match &columns {
            Some(c) => by_header(line, c),
            None => read_line(line, notes),
        }
        .map_err(at)?);
    }

    // Without weights, the points possible are the weights.
    let one_value = |p: &Parts| p.values.len() == 1 && p.weight.is_none();
    let has_points = |v: &String| v.contains('/') && !is_marker(v);
    if table.iter().all(|p| one_value(p) && p.values.iter().all(has_points)) {
        notes.push("No weights were given, so each category counts by its points possible.".into());
    } else if let Some(i) = table.iter().position(|p| p.values.len() + usize::from(p.weight.is_some()) < 2) {
        let line = body[i];
        return Err(format!(
            "categories, line {}: \"{}\" needs both a score and a weight. {HOW}{}",
            i + 1 + usize::from(columns.is_some()),
            shorten(line),
            if text.contains(';') { " A semicolon ends a category; use commas inside it." } else { "" }
        ));
    }
    if columns.is_none() {
        find_order(&mut table, settled, notes)?;
    }

    let mut rows = Vec::new();
    for (i, p) in table.into_iter().enumerate() {
        if matches!(p.name.to_lowercase().as_str(), "total" | "sum" | "subtotal" | "overall" | "grand total" | "course total" | "total grade" | "overall grade") {
            return Err(format!("\"{}\" looks like a line with the total. Leave it out.", p.name));
        }
        let name = if p.name.is_empty() { format!("Category {}", i + 1) } else { shorten(&p.name) };
        let score = &p.values[0];
        let (score, out_of) = if let Some(max) = marker_points(score) {
            let max = number(max, &name, true, notes)?;
            if max.is_zero() {
                return Err(format!("{name}: the points possible must be above 0."));
            }
            (None, Some(max))
        } else if is_marker(score) {
            (None, None)
        } else {
            let score = value(score, &name, notes)?;
            let out_of = score.out_of.clone();
            (Some(score), out_of)
        };
        let weight = match p.weight.as_ref().or(p.values.get(1)) {
            None => None,
            Some(w) if is_marker(w) => return Err(format!("{name}: the weight is missing. {HOW}")),
            Some(w) if w.contains('/') => {
                return Err(format!("{name}: the weight \"{}\" must be one number, like 30 or 30%.", shorten(w)))
            }
            Some(w) => Some(value(w, &format!("{name}, weight"), notes)?),
        };
        rows.push(Row { name, score, weight, out_of });
    }
    Ok(rows)
}

/// The score comes first. If the numbers show that the weight does, swap them; if
/// they only hint at it, ask.
fn find_order(table: &mut [Parts], settled: bool, notes: &mut Vec<String>) -> Result<(), String> {
    let pairs: Vec<(&String, &String)> = table.iter().filter(|p| p.values.len() == 2).map(|p| (&p.values[0], &p.values[1])).collect();
    if pairs.is_empty() {
        return Ok(());
    }
    // Only a score can be missing or have points.
    let score_only = |v: &str| v.contains('/') || is_marker(v);
    let score_first = pairs.iter().any(|(a, b)| score_only(a) && !score_only(b));
    let weight_first = pairs.iter().any(|(a, b)| score_only(b) && !score_only(a));
    let ask = |why: String| {
        Err(format!(
            "{why} It is not clear which number is the score and which the weight. Add a first line that says it, \"Name, Score, Weight\" or \"Name, Weight, Score\"."
        ))
    };
    if score_first && weight_first {
        return ask("The score and the weight are not in the same order in every line.".into());
    }
    // 45/50 is most likely the score, but 100/500 may be how much it counts.
    if weight_first && !pairs.iter().any(|(_, b)| is_marker(b) || marker_points(b).is_some()) {
        return ask("Points like 45/50 come second here.".into());
    }
    if weight_first {
        for p in table.iter_mut().filter(|p| p.values.len() == 2) {
            p.values.swap(0, 1);
        }
        notes.push("Each line was read as the weight, then the score.".into());
        return Ok(());
    }
    if score_first {
        return Ok(());
    }
    let mut ignored = Vec::new();
    let mut read = |v: &String| value(v, "", &mut ignored).ok();
    let (mut first, mut second) = (Vec::new(), Vec::new());
    for (a, b) in &pairs {
        let (Some(a), Some(b)) = (read(a), read(b)) else { return Ok(()) };
        first.push(a);
        second.push(b);
    }
    let sum = |v: &[Value]| v.iter().map(|x| x.q.clone()).sum::<Q>();
    let (one, two, full) = (sum(&first), sum(&second), int(100));
    let is_full = |s: &Q| *s == full || s.is_one();
    let several = first.len() > 1;
    if several && one == two && is_full(&one) {
        notes.push("Each line was read as the score, then the weight.".into());
        return Ok(());
    }
    let only_first_percent = first.iter().all(|v| v.kind == Kind::Percent) && second.iter().all(|v| v.kind == Kind::Plain);
    let bigger = first.iter().zip(&second).all(|(a, b)| b.q > a.q);
    if several && is_full(&one) && !is_full(&two) {
        return ask(format!("The first numbers add up to {}, as weights do.", crate::number::decimal(&one, 2, crate::number::Round::Nearest)));
    }
    if (!settled && two > full && one <= full) || (only_first_percent && bigger) {
        return ask("The first numbers look like weights and the second like scores.".into());
    }
    Ok(())
}
