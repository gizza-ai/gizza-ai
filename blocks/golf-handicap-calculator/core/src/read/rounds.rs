//! Rounds: three or four numbers (score, Course Rating, Slope Rating, PCC), the same with names
//! in front (`Score 85, CR 71.2, Slope 131`), or a table with known headings.
use super::table::{header, labelled, table_row, Col, Table};
use super::{list_number, pipes, plain, quote, remarks_note, scaled, size, unwrap, without_remarks};
use crate::{Round, MAX_ROUNDS};

const EXAMPLE: &str = "Write one round per line as score, Course Rating, Slope Rating and, if known, PCC, for example 85 71.2 131.";

/// Behind every error about a round without headings or names. It never says which other order
/// would fit: more than one can, and the wrong one gives a wrong index.
const IN_ORDER: &str = "Each round is score, Course Rating, Slope Rating and, if known, PCC, in this order: 85 71.2 131. Leave out other values, such as a par, a row number or a date. For another order or more columns, put headings on a line above, such as Date, Score, Slope, Rating.";

const PLAIN_COLS: [Col; 4] = [Col::Score, Col::Rating, Col::Slope, Col::Pcc];

/// Whether a number is written with decimals, as a Course Rating is.
fn marked(cell: &str) -> bool {
    cell.contains(['.', ','])
}

fn number(cell: &str, name: &str) -> Result<String, String> {
    plain(cell).ok_or_else(|| format!("the {name} {} is not a number.", quote(cell)))
}

fn whole(cell: &str, name: &str, min: i64, max: i64, more: &str) -> Result<i64, String> {
    scaled(&number(cell, name)?, 0)
        .filter(|v| (min..=max).contains(v))
        .ok_or_else(|| format!("the {name} {} is not a whole number from {min} to {max}.{more}", quote(cell)))
}

/// Cells to a round, by range. `strict` is for a list without headings or names.
fn check(cells: &[String], cols: &[Col], strict: bool) -> Result<Round, String> {
    if let Some(cell) = cells.iter().find(|c| !c.is_empty() && !c.contains(|c: char| c.is_ascii_digit())) {
        return Err(format!("{} is not a number.", quote(cell)));
    }
    if let Some(cell) = cells.iter().find(|c| c.split_once('/').is_some_and(|(a, b)| plain(a.trim_start_matches('(').trim()).is_some() && plain(b.trim_end_matches(')').trim()).is_some())) {
        return Err(format!("{} with a slash is always Course Rating/Slope Rating. These two go behind the score, or under the heading Rating/Slope.", quote(cell)));
    }
    let optional = cols.last() == Some(&Col::Pcc);
    if cells.len() != cols.len() && !(optional && cells.len() + 1 == cols.len()) {
        let count = match cells.len() {
            0 => "there are no values".to_string(),
            1 => "there is 1 value".to_string(),
            n => format!("there are {n} values"),
        };
        let more = if cells.len() == 1 { " Ready differentials go in the field differentials." } else { "" };
        return Err(format!("{count}, and a round has {}.{more}", if optional { format!("{} or {}", cols.len() - 1, cols.len()) } else { cols.len().to_string() }));
    }
    let get = |col: Col| cols.iter().position(|c| *c == col).and_then(|i| cells.get(i)).map_or("", |s| s.as_str());
    let (score_cell, rating_cell, slope_cell) = (get(Col::Score), get(Col::Rating), get(Col::Slope));
    let score = whole(score_cell, "score", 40, 200, " Use the adjusted gross score of 18 holes; 9-hole scores are not supported.")?;
    let rating = scaled(&number(rating_cell, "Course Rating")?, 1).filter(|v| (400..=900).contains(v)).ok_or_else(|| {
        format!("the Course Rating {} is not from 40 to 90 with at most one decimal. Use the rating for 18 holes, such as 71.2.", quote(rating_cell))
    })?;
    let slope = whole(slope_cell, "Slope Rating", 55, 155, "")?;
    let pcc = match get(Col::Pcc) {
        "" => 0,
        cell => whole(cell, "PCC", -1, 3, " Leave it out if you do not know it; par is not needed.")?,
    };
    if rating - 10 * score > 200 {
        return Err(format!("the score {score} is more than 20 below the Course Rating {}. Check the values; 9-hole scores are not supported.", quote(rating_cell)));
    }
    // A whole number in the place of the rating: the other values can show that it is not one.
    if strict && !marked(rating_cell) {
        if rating > 800 {
            return Err(format!("{} in the place of the Course Rating looks like a score. A Course Rating above 80 needs its decimal, such as 81.0.", quote(rating_cell)));
        }
        for (cell, other) in [(slope_cell, slope), (score_cell, score)] {
            if marked(cell) && (400..=900).contains(&(10 * other)) {
                return Err(format!("{} has a decimal, as a Course Rating has, and it is not in the second place.", quote(cell)));
            }
        }
    }
    Ok(Round { score, rating, slope, pcc })
}

/// `71.2/131` or `(71.2/131)`, as on a scorecard, is two cells, but only in the place of rating and
/// slope. `85/71.2/131` alone is a round.
fn expand(cells: Vec<String>, cols: &[Col]) -> Vec<String> {
    let pieces = |c: &str| c.split('/').map(|p| p.trim().to_string()).collect::<Vec<_>>();
    if let [only] = &cells[..] {
        if (2..=3).contains(&only.matches('/').count()) {
            return pieces(only);
        }
    }
    if cells.iter().filter(|c| c.contains('/')).count() != 1 {
        return cells;
    }
    let split = |(i, c): (usize, String)| {
        let inner = c.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(&c);
        let in_place = cols.get(i..i + 2) == Some(&[Col::Rating, Col::Slope]);
        if in_place && inner.matches('/').count() == 1 { pieces(inner) } else { vec![c] }
    };
    cells.into_iter().enumerate().flat_map(split).collect()
}

fn cells<'a>(parts: impl Iterator<Item = &'a str>, cols: &[Col]) -> Vec<String> {
    let mut all: Vec<String> = parts.map(|c| c.trim().to_string()).collect();
    while all.last().is_some_and(|c| c.is_empty()) {
        all.pop();
    }
    expand(all, cols)
}

/// The rounds on one line, as text.
fn segments<'a>(line: &'a str, cols: &[Col], strict: bool) -> Vec<&'a str> {
    if line.contains('\t') || labelled(line).is_some() {
        return vec![line];
    }
    let values = |p: &str| p.split(|c: char| c.is_whitespace() || c == '/').filter(|v| !v.is_empty()).count();
    let parts: Vec<&str> = line.split(';').map(str::trim).collect();
    // 85;71,2;131 is one round, as in a CSV file with decimal commas.
    if parts.len() > 1 && parts.iter().any(|p| !p.is_empty()) && parts.iter().all(|p| !p.contains(char::is_whitespace) && p.matches(',').count() < 2 && values(p) < 3) {
        return vec![line];
    }
    // 85 71,2 131 1 is one round with a decimal comma, and not 85 71 and 2 131 1.
    let one = |p: &str| check(&cells(p.split_whitespace().map(|v| v.strip_prefix("pcc").unwrap_or(v)), cols), cols, strict).is_ok();
    let mut all = Vec::new();
    // An empty place between two semicolons is skipped, as one at the end is.
    for part in parts.into_iter().filter(|p| !p.is_empty()) {
        let pieces: Vec<&str> = part.split(',').map(str::trim).filter(|p| !p.is_empty()).collect();
        let complete = pieces.iter().filter(|p| values(p) >= 3).count();
        let pcc_last = pieces.len() == 2 && values(pieces[1]) == 1;
        if pieces.len() > 1 && labelled(part).is_none() && !pcc_last && !one(part) && (complete == pieces.len() || (2 * complete >= pieces.len() && !pieces[0].contains('/'))) {
            all.extend(pieces);
        } else {
            all.push(part);
        }
    }
    all
}

/// The cells of one round without names.
fn row(text: &str, cols: &[Col], strict: bool) -> Result<Vec<String>, String> {
    if text.contains('\t') {
        return Ok(cells(text.split('\t'), cols));
    }
    if text.contains(';') {
        return Ok(cells(text.split(';'), cols));
    }
    if !text.contains(',') {
        return Ok(cells(text.split_whitespace(), cols));
    }
    // The comma separates the values, or it is a decimal mark between values with spaces.
    let separators = cells(text.strip_suffix(',').unwrap_or(text).split(','), cols);
    let decimals = cells(text.split_whitespace().map(|t| t.strip_suffix(',').unwrap_or(t)), cols);
    let fit = |c: &Vec<String>| check(c, cols, strict).ok();
    match (fit(&separators), fit(&decimals)) {
        (Some(a), Some(b)) if a != b => Err(format!("{} can be read in two ways. Use a decimal point, and spaces between the values: 85 71.2 131.", quote(text))),
        (None, Some(_)) => Ok(decimals),
        (None, None) if (3..=4).contains(&decimals.len()) => Ok(decimals),
        _ => Ok(separators),
    }
}

/// Takes `PCC 1`, `pcc: 1` or `PCC=1` behind the other values together to `pcc1`, without a comma
/// in front, so that it stays one value of this round.
fn with_pcc(line: &str) -> String {
    let lower = line.to_ascii_lowercase();
    let mut kept = String::new();
    let mut from = 0;
    while let Some(at) = lower[from..].find("pcc").map(|i| from + i) {
        kept.push_str(&line[from..at]);
        let rest = &line[at + 3..];
        let value = rest.trim_start().trim_start_matches([':', '=']).trim_start();
        let end = value.find(|c: char| c.is_whitespace() || ",;".contains(c)).unwrap_or(value.len());
        let after = value[end..].trim_start();
        from = at + 3;
        if kept.ends_with(|c: char| c.is_whitespace() || c == ',') && end > 0 && (after.is_empty() || after.starts_with([',', ';'])) {
            kept.truncate(kept.trim_end_matches(|c: char| c.is_whitespace() || c == ',').len());
            kept.push_str(" pcc");
            kept.push_str(&value[..end]);
            from = line.len() - value.len() + end;
        } else {
            kept.push_str(&line[at..at + 3]);
        }
    }
    kept.push_str(&line[from..]);
    kept
}

/// Takes a bullet or the list number of this round (`2.`, `2)`) from the front.
fn without_mark(text: &str, number: usize) -> Option<&str> {
    let (word, rest) = text.trim().split_once(char::is_whitespace)?;
    (matches!(word, "-" | "–" | "•" | "·" | "*") || list_number(word) == Some(number)).then(|| rest.trim_start())
}

/// The other places of score, rating and slope. The last one changes score and slope.
const OTHER: [[usize; 3]; 5] = [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];

/// Which other orders fit every round so far. One list has one order, so a round that does not
/// fit rules the order out for all. This gives a note and never changes how a round is read.
struct Order {
    possible: [bool; 5],
    /// The first round that is another one in that order.
    first: [Option<(usize, Round)>; 5],
}

impl Order {
    /// `pair` is for `71.2/131`, which is always rating and slope.
    fn add(&mut self, number: usize, row: &[String], round: Round, pair: bool) {
        // 72.0 85.0 113.0: a decimal in every place says nothing about which one is the rating.
        let only_rating = marked(&row[1]) && !marked(&row[0]) && !marked(&row[2]);
        let whole = round.rating % 10 == 0 && !only_rating;
        let cells = if whole { [round.score, round.rating / 10, round.slope].map(|v| v.to_string()) } else { [0, 1, 2].map(|i| row[i].clone()) };
        for (k, places) in OTHER.iter().enumerate() {
            let other = check(&places.map(|i| cells[i].clone()), &PLAIN_COLS, true).ok();
            // With a clear rating only score and slope can change places. That is likely only if
            // the score is the higher one; otherwise every ordinary list would get the note.
            let other = other.filter(|_| !pair && (whole || round.score > round.slope));
            self.possible[k] &= other.is_some();
            if other.is_some_and(|o| (o.score, o.rating, o.slope) != (round.score, round.rating, round.slope)) {
                self.first[k].get_or_insert((number, round));
            }
        }
    }

    fn note(&self) -> Option<String> {
        let (n, r) = self.possible.iter().zip(self.first).filter(|(possible, _)| **possible).find_map(|(_, first)| first)?;
        Some(format!("Every round was read in the order score, Course Rating, Slope Rating. In round {n} that is score {}, rating {} and slope {}, but these numbers also fit in another order. If yours is different, put headings on a line above, such as Score, Slope, Rating.", r.score, crate::report::rating(r.rating), r.slope))
    }
}

pub fn rounds(text: &str, notes: &mut Vec<String>) -> Result<Vec<Round>, String> {
    size("rounds", text)?;
    let text = pipes(unwrap(text, &["rounds", "scores"], notes)).map_err(|e| format!("rounds: {e}"))?;
    let mut table: Option<Table> = None;
    let mut all: Vec<Round> = Vec::new();
    let mut order = Order { possible: [true; 5], first: [None; 5] };
    let mut remarks: Vec<String> = Vec::new();
    let mut marks = false;
    let mut ignored: Vec<String> = Vec::new();
    for (i, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let at = |e: String| format!("rounds: Line {}: {e}", i + 1);
        if all.is_empty() && table.is_none() && line.chars().any(char::is_alphabetic) && !line.chars().any(|c| c.is_ascii_digit()) {
            let found = header(line).map_err(at)?;
            ignored.extend(found.ignored.iter().cloned());
            table = Some(found);
            continue;
        }
        if line.contains("\\n") {
            return Err(at("\\n is not a line break here. Put a semicolon between two rounds: 85 71.2 131; 90 70.1 125.".into()));
        }
        if let Some(t) = table.as_ref().filter(|t| !t.ignored.is_empty()) {
            let (row, kinds) = table_row(line, t).map_err(at)?;
            all.push(check(&row, &kinds, false).map_err(at)?);
        } else {
            let cols: Vec<Col> = match &table {
                Some(t) => t.cols.iter().flat_map(|c| if *c == Col::RatingSlope { vec![Col::Rating, Col::Slope] } else { vec![*c] }).collect(),
                None => PLAIN_COLS.to_vec(),
            };
            let strict = table.is_none();
            let mut line = line.replace(" / ", "/");
            if labelled(&line).is_none() {
                line = without_remarks(&line, &mut remarks).map_err(at)?;
                if strict && labelled(&line).is_none() {
                    line = with_pcc(&line);
                }
            }
            let parts = segments(&line, &cols, strict);
            for part in &parts {
                let number = all.len() + 1;
                let at = |e: String| if parts.len() > 1 { format!("rounds: Round {number} ({}): {e}", quote(part)) } else { at(e) };
                let bare = without_mark(part, number);
                marks |= bare.is_some();
                let bare = bare.unwrap_or(part).trim_end();
                let bare = bare.strip_suffix('.').unwrap_or(bare);
                if let Some(found) = labelled(bare).filter(|_| strict) {
                    for (col, name) in [(Col::Score, "score"), (Col::Rating, "Course Rating"), (Col::Slope, "Slope Rating")] {
                        if !found.cols.contains(&col) {
                            return Err(at(format!("there is no {name}. Write for example Score 85, CR 71.2, Slope 131.")));
                        }
                    }
                    all.push(check(&found.cells, &found.cols, false).map_err(at)?);
                    for name in found.ignored {
                        if !ignored.contains(&name) {
                            ignored.push(name);
                        }
                    }
                    continue;
                }
                let (values, pcc) = match bare.rsplit_once(" pcc").filter(|(_, pcc)| strict && !pcc.is_empty() && !pcc.contains(char::is_whitespace)) {
                    Some((values, pcc)) => (values, Some(pcc)),
                    None => (bare, None),
                };
                let mut row = row(values, &cols, strict).map_err(at)?;
                if let Some(pcc) = pcc {
                    if row.len() != 3 {
                        return Err(at(format!("the PCC goes behind score, Course Rating and Slope Rating: 85 71.2 131 PCC 1. In front of it there are not 3 values. {IN_ORDER}")));
                    }
                    row.push(pcc.to_string());
                }
                match check(&row, &cols, strict) {
                    Ok(round) => {
                        if strict {
                            order.add(number, &row, round, values.matches('/').count() == 1);
                        }
                        all.push(round);
                    }
                    Err(_) if strict && looks_like_differentials(&text) => return Err("rounds: These look like ready differentials. Put them in the field differentials.".into()),
                    Err(e) => return Err(at(if strict { format!("{e} {IN_ORDER}") } else { e })),
                }
                if all.len() > MAX_ROUNDS {
                    break;
                }
            }
        }
        if all.len() > MAX_ROUNDS {
            return Err(format!("rounds: There are more than {MAX_ROUNDS} rounds. Only the latest 20 count, so enter those."));
        }
    }
    if all.is_empty() {
        return Err(format!("rounds: There are no rounds. {EXAMPLE}"));
    }
    if !ignored.is_empty() {
        let list = ignored.join(", ");
        let dates = if ignored.iter().any(|n| n.eq_ignore_ascii_case("date")) { " The order of the rounds is not taken from a date." } else { "" };
        let ready = if ignored.iter().any(|n| n.to_lowercase().contains("diff")) { " The differentials are calculated here." } else { "" };
        notes.push(format!("Not used: {}{list}.{dates}{ready}", if table.is_none() { "" } else if ignored.len() == 1 { "the column " } else { "the columns " }));
    }
    if marks {
        notes.push("Not used: the list numbers or bullets in front of the rounds.".into());
    }
    remarks_note(&remarks, notes);
    notes.extend(order.note());
    Ok(all)
}

/// Numbers only, and none above 54: no score or slope among them.
fn looks_like_differentials(text: &str) -> bool {
    let all: Vec<&str> = text.split(|c: char| c.is_whitespace() || ",;".contains(c)).filter(|t| !t.is_empty()).collect();
    !all.is_empty() && all.iter().all(|t| t.replace('−', "-").parse::<f64>().is_ok_and(|v| v <= 54.0))
}
