//! The names of values: headings above a table, or names inside a line.
use super::quote;

const HEADINGS: &str = "Known headings: Score, Course Rating, Slope Rating, Rating/Slope, PCC, and Date, Course, Tees, Par, Differential and # (not used).";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Col {
    Score,
    Rating,
    Slope,
    Pcc,
    RatingSlope,
    /// Used in the field differentials only.
    Differential,
    Ignored,
}

fn heading(text: &str) -> Option<Col> {
    let text: String = text.to_lowercase().trim_matches('"').replace('.', "").replace(['_', '-'], " ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ").replace(" / ", "/");
    Some(match text.as_str() {
        "score" | "scores" | "gross" | "gross score" | "adjusted gross score" | "adjusted gross" | "adjusted score" | "adj gross score" | "adj gross" | "adj score" | "ags" => Col::Score,
        "rating" | "course rating" | "cr" => Col::Rating,
        "slope" | "slope rating" | "sr" => Col::Slope,
        "pcc" | "pcc adjustment" | "playing conditions calculation" => Col::Pcc,
        "rating/slope" | "course rating/slope rating" | "course rating/slope" | "cr/slope" | "cr/sr" => Col::RatingSlope,
        "date" | "course" | "course name" | "tee" | "tees" | "#" | "no" | "nr" | "round" | "par" | "course par" => Col::Ignored,
        "differential" | "differentials" | "score differential" | "score differentials" | "handicap differential" | "diff" | "diffs" => Col::Differential,
        _ => return None,
    })
}

pub struct Table {
    pub cols: Vec<Col>,
    pub separator: Option<char>,
    /// The names of the columns that are not used.
    pub ignored: Vec<String>,
}

/// The names in a line of headings, what they are, and the separator.
fn names(line: &str) -> Result<(Vec<String>, Vec<Col>, Option<char>), String> {
    let unknown = |h: &str| format!("the heading {} is not known. {HEADINGS} Remove the other columns.", quote(h));
    let separator = ['\t', ';', ','].into_iter().find(|s| line.contains(*s));
    let mut names: Vec<String> = Vec::new();
    match separator {
        Some(s) => names.extend(line.split(s).map(|n| n.trim().trim_matches('"').to_string())),
        None => {
            // Only spaces: take the longest known heading each time.
            let words: Vec<&str> = line.split_whitespace().collect();
            let mut at = 0;
            while at < words.len() {
                let end = (at + 1..=words.len().min(at + 5)).rev().find(|e| heading(&words[at..*e].join(" ")).is_some());
                let end = end.ok_or_else(|| unknown(words[at]))?;
                names.push(words[at..end].join(" "));
                at = end;
            }
        }
    }
    while names.last().is_some_and(|n| n.is_empty()) {
        names.pop();
    }
    let cols = names.iter().map(|n| heading(n).ok_or_else(|| unknown(n))).collect::<Result<Vec<_>, _>>()?;
    Ok((names, cols, separator))
}

fn ignored(names: &[String], cols: &[Col]) -> Vec<String> {
    names.iter().zip(cols).filter(|(_, c)| **c == Col::Ignored).map(|(n, _)| n.clone()).collect()
}

/// The headings of a table with ready differentials: that column, and the others are not used.
pub fn differential_header(line: &str) -> Result<Table, String> {
    let (names, mut cols, separator) = names(line)?;
    let count = cols.iter().filter(|c| **c == Col::Differential).count();
    if count != 1 {
        return Err(format!("the headings need one column Differential, and there are {count}. Use for example: Date, Differential. Scores with a rating and slope go in the field rounds."));
    }
    cols.iter_mut().filter(|c| **c != Col::Differential).for_each(|c| *c = Col::Ignored);
    Ok(Table { ignored: ignored(&names, &cols), cols, separator })
}

pub fn header(line: &str) -> Result<Table, String> {
    let (mut names, mut cols, separator) = names(line)?;
    // With only spaces, "Slope Rating" can be two headings. It is if there is no other Rating.
    if separator.is_none() && !cols.contains(&Col::Rating) && !cols.contains(&Col::RatingSlope) {
        if let Some(i) = names.iter().position(|n| n.eq_ignore_ascii_case("slope rating")) {
            cols.splice(i..=i, [Col::Slope, Col::Rating]);
            names.splice(i..=i, ["Slope".to_string(), "Rating".to_string()]);
        }
    }
    cols.iter_mut().filter(|c| **c == Col::Differential).for_each(|c| *c = Col::Ignored);
    let count = |c: Col| cols.iter().filter(|x| **x == c).count();
    let both = count(Col::RatingSlope);
    for (n, name) in [(count(Col::Score), "Score"), (count(Col::Rating) + both, "Course Rating"), (count(Col::Slope) + both, "Slope Rating")] {
        if n != 1 {
            return Err(format!("the headings need one column {name}, and there are {n}. Use for example: Score, Rating, Slope, PCC."));
        }
    }
    if count(Col::Pcc) > 1 {
        return Err("there are two columns PCC. Keep one.".into());
    }
    Ok(Table { ignored: ignored(&names, &cols), cols, separator })
}

/// A row of a table that also has columns that are not used. The number of cells must be right.
pub fn table_row(line: &str, table: &Table) -> Result<(Vec<String>, Vec<Col>), String> {
    let cols = &table.cols;
    let line = line.replace(" / ", "/");
    let all: Vec<&str> = match table.separator {
        Some(s) => line.split(s).map(|c| c.trim().trim_matches('"').trim()).collect(),
        None => line.split_whitespace().collect(),
    };
    // A PCC that is missing at the end, unless the last cell can be that of a column not used.
    let missing_pcc = all.len() + 1 == cols.len() && cols.ends_with(&[Col::Pcc]) && !cols.ends_with(&[Col::Ignored, Col::Pcc]);
    if all.len() != cols.len() && !missing_pcc {
        let advice = match table.separator {
            Some(_) => "Use the same separator in every line, and a decimal point.",
            None => "If a cell has a space in it, as a date can have, put commas or tabs between all columns.",
        };
        return Err(format!("there are {} cells under {} headings. {advice}", all.len(), cols.len()));
    }
    let (mut row, mut kinds) = (Vec::new(), Vec::new());
    for (cell, col) in all.into_iter().zip(cols) {
        match col {
            Col::Ignored => {}
            Col::RatingSlope => {
                let (a, b) = cell.split_once('/').ok_or_else(|| format!("{} is not a rating and a slope, such as 71.2/131.", quote(cell)))?;
                row.extend([a.trim().to_string(), b.trim().to_string()]);
                kinds.extend([Col::Rating, Col::Slope]);
            }
            _ => {
                row.push(cell.to_string());
                kinds.push(*col);
            }
        }
    }
    Ok((row, kinds))
}

pub struct Labelled {
    pub cells: Vec<String>,
    pub cols: Vec<Col>,
    pub ignored: Vec<String>,
}

/// `Score 85, CR 71.2, Slope 131`: a known name in front of every value, in any order.
pub fn labelled(text: &str) -> Option<Labelled> {
    if !text.contains(char::is_alphabetic) {
        return None;
    }
    // A comma stays only in front of a digit: 71,2.
    let chars: Vec<char> = text.chars().collect();
    let keep = |i: usize, c: char| !":=;".contains(c) && (c != ',' || chars.get(i + 1).is_some_and(|n| n.is_ascii_digit()));
    let text: String = chars.iter().enumerate().map(|(i, c)| if keep(i, *c) { *c } else { ' ' }).collect();
    let mut found = Labelled { cells: Vec::new(), cols: Vec::new(), ignored: Vec::new() };
    let mut label: Vec<&str> = Vec::new();
    for word in text.split_whitespace() {
        if !word.contains(|c: char| c.is_ascii_digit()) {
            label.push(word);
            if label.len() > 5 {
                return None;
            }
            continue;
        }
        let name = label.join(" ");
        label.clear();
        let col = heading(&name)?;
        let (cells, cols) = match col {
            Col::Ignored | Col::Differential => {
                found.ignored.push(name);
                continue;
            }
            Col::RatingSlope => {
                let (a, b) = word.split_once('/')?;
                (vec![a, b], vec![Col::Rating, Col::Slope])
            }
            _ => (vec![word], vec![col]),
        };
        if cols.iter().any(|c| found.cols.contains(c)) {
            return None;
        }
        found.cells.extend(cells.into_iter().map(String::from));
        found.cols.extend(cols);
    }
    (label.is_empty() && !found.cols.is_empty()).then_some(found)
}
