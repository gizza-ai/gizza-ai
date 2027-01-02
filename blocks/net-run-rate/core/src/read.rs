//! Reading the matches. Accepted for one innings: `287/6 in 50`, `287/6 (50 ov)`, `127 all out in
//! 25.1`, `150 not all out in 26.2`, and with the overs a side of a shortened match `149 in 44/44`. One match is two of those,
//! or the four columns runs, overs, runs, overs. Everything else is refused with an example.
use crate::{Problem, MAX_CHARS, MAX_LABEL, MAX_LINE, MAX_MATCHES};
use gizza_ai_number_text::shorten;

pub const FORMS: &str = "Write your team first, then the opponent: \"287/6 in 50, 243 all out in 47.2\", or the four columns runs, overs, runs, overs: \"287/6, 50, 243/8, 50\". Use no thousands separators, and a point in overs: 47.2.";

const TOTAL_ALONE: &str = "A \"Total:\" line must be the only line, because its matches would count twice. Remove it, or remove the matches.";

/// One innings as it was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Innings {
    pub runs: u32,
    pub wickets: Option<u32>,
    /// None if it was not said and no wickets were given.
    pub all_out: Option<bool>,
    /// Balls faced; only an all-out innings can do without.
    pub balls: Option<u32>,
    /// Balls a side of this match, from `25.1/42`.
    pub quota: Option<u32>,
}

#[derive(Debug)]
pub struct Entry {
    pub name: String,
    pub sides: [Innings; 2],
}

#[derive(Debug)]
pub enum Input {
    Matches { list: Vec<Entry>, left_out: usize },
    Totals([Innings; 2]),
}

enum Line {
    Match([Innings; 2]),
    NoResult,
}

/// Lower case, plain spaces and plain minus signs.
fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{2060}' | '\u{202a}'..='\u{202e}'))
        .map(|c| match c {
            '\u{2212}' | '\u{2010}'..='\u{2014}' => '-',
            '\u{a0}' | '\u{202f}' | '\u{2009}' | '\u{2007}' => ' ',
            '\u{2019}' => '\'',
            c => c,
        })
        .collect()
}

/// Takes off a pair of the same quotes.
fn unquote(text: &str) -> &str {
    let text = text.trim();
    for q in ['"', '\'', '`'] {
        if let Some(inner) = text.strip_prefix(q).and_then(|t| t.strip_suffix(q)) {
            if !inner.contains(q) {
                return inner.trim();
            }
        }
    }
    text
}

pub fn read(text: &str) -> Result<Input, Problem> {
    let invalid = |m: String| Problem::Invalid(m);
    if text.chars().count() > MAX_CHARS {
        return Err(invalid(format!("The matches are longer than {MAX_CHARS} characters. Enter at most {MAX_MATCHES} matches, one per line.")));
    }
    // On a command line, \n often arrives as two characters.
    let text = plain(text).replace("\\n", "\n");
    let mut text = unquote(&text);
    if let Some((name, rest)) = text.split_once(':') {
        if name.trim().eq_ignore_ascii_case("matches") {
            text = rest;
        }
    }
    let (mut list, mut left_out, mut totals, mut heading, mut first) = (Vec::new(), 0, None, false, true);
    for (i, raw) in text.lines().enumerate() {
        let line = unquote(raw.trim().trim_end_matches(['.', ',', ';']));
        if line.is_empty() {
            continue;
        }
        let fail = |m: String| invalid(format!("Line {} (\"{}\"): {m}", i + 1, shorten(line, 60)));
        if line.chars().count() > MAX_LINE {
            return Err(fail(format!("this line is longer than {MAX_LINE} characters. Write one match per line.")));
        }
        if std::mem::take(&mut first) && is_heading(line) {
            heading_order(line).map_err(fail)?;
            heading = true;
            continue;
        }
        let (label, body) = match line.split_once(':') {
            Some((l, b)) => (Some(label(l).map_err(fail)?), b.trim()),
            None => (None, line),
        };
        if label == Some(Label::Total) {
            if totals.replace(total(body).map_err(fail)?).is_some() {
                return Err(invalid(TOTAL_ALONE.into()));
            }
            continue;
        }
        let number = list.len() + left_out + 1;
        match one_match(body).map_err(fail)? {
            Line::NoResult => left_out += 1,
            Line::Match(sides) => {
                let name = match label {
                    Some(Label::Numbered(n)) => n,
                    Some(Label::Opponent(n)) => format!("Match {number}, {n}"),
                    _ => format!("Match {number}"),
                };
                list.push(Entry { name, sides });
            }
        }
        if list.len() + left_out > MAX_MATCHES {
            return Err(invalid(format!("There are more than {MAX_MATCHES} matches. Enter at most {MAX_MATCHES}, one per line.")));
        }
    }
    match totals {
        Some(_) if !list.is_empty() || left_out > 0 || heading => Err(invalid(TOTAL_ALONE.into())),
        Some(t) => Ok(Input::Totals(t)),
        None if list.is_empty() && left_out > 0 => Err(invalid("No match has a result, so there is no net run rate. Enter at least one match with a result, such as \"287/6 in 50, 243/8 in 50\".".into())),
        None if list.is_empty() => Err(Problem::Missing(format!("Enter at least one match, one per line. {FORMS}"))),
        None => Ok(Input::Matches { list, left_out }),
    }
}

// ---- labels and headings ----

#[derive(Debug, PartialEq)]
enum Label {
    Numbered(String),
    Opponent(String),
    Total,
}

fn is_versus(word: &str) -> bool {
    ["v", "vs", "v.", "vs.", "versus", "against"].iter().any(|v| word.eq_ignore_ascii_case(v))
}

/// `Match 3:`, `v India:`, `Match 3 v India:` or `Total:`. A team name alone could be either side.
fn label(text: &str) -> Result<Label, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let bad = || "the text before the colon is not known. Use \"v India:\" for the opponent or \"Match 3:\", or leave it out. Your team always comes first.".to_string();
    let (first, rest) = words.split_first().ok_or_else(bad)?;
    let low = first.to_lowercase();
    if rest.is_empty() && (low == "total" || low == "totals") {
        return Ok(Label::Total);
    }
    let numbered = (low == "match" || low == "game") && rest.first().is_some_and(|n| n.len() <= 4 && n.bytes().all(|b| b.is_ascii_digit()));
    let opponent = if numbered { &rest[1..] } else { &words[..] };
    let number = numbered.then(|| format!("Match {}", rest[0]));
    let Some((versus, name)) = opponent.split_first() else {
        return number.map(Label::Numbered).ok_or_else(bad);
    };
    let name = name.join(" ");
    if !is_versus(versus) || name.is_empty() {
        return Err(bad());
    }
    if name.chars().count() > MAX_LABEL {
        return Err(format!("the name of the opponent is longer than {MAX_LABEL} characters. Shorten it."));
    }
    // A remark here could change what counts.
    const REMARKS: [&str; 15] = ["result", "nr", "abandoned", "washed", "rain", "dls", "target", "total", "tie", "out", "overs", "bat", "batting", "chasing", "walkover"];
    let low = name.to_lowercase();
    if !name.chars().all(|c| c.is_alphanumeric() || " -.&'".contains(c)) || low.split(' ').any(|w| REMARKS.contains(&w)) {
        return Err("only the name of the opponent can stand before the colon, such as \"v India:\". For a match without a result write \"v India: no result\".".into());
    }
    Ok(match number {
        Some(n) => Label::Numbered(format!("{n}, v {name}")),
        None => Label::Opponent(format!("v {name}")),
    })
}

fn is_heading(line: &str) -> bool {
    !line.contains(':') && !line.bytes().any(|b| b.is_ascii_digit()) && line.contains([',', ';', '\t'])
}

fn heading_order(line: &str) -> Result<(), String> {
    const KNOWN: [&[&str]; 4] = [
        &["runs", "runs for", "runs scored", "for"],
        &["overs", "overs for", "overs faced"],
        &["runs", "runs against", "runs conceded", "against"],
        &["overs", "overs against", "overs bowled"],
    ];
    let names: Vec<String> = line.split([',', ';', '\t']).map(|n| unquote(n).to_lowercase().replace('_', " ")).collect();
    if names.len() == 4 && names.iter().zip(KNOWN).all(|(n, k)| k.contains(&n.as_str())) {
        return Ok(());
    }
    Err("this line has no numbers, and it is not a known heading. Remove it, and put your team first on every line. The only heading that can stay is: runs for, overs for, runs against, overs against, in this order.".into())
}

// ---- one match ----

/// The parts between commas, semicolons, tabs and "v", and the parts that follow a "v".
fn parts(body: &str) -> (Vec<String>, Vec<usize>) {
    let spaced = body.replace(',', " , ").replace(';', " ; ").replace('\t', " \t ");
    let (mut parts, mut versus) = (vec![String::new()], Vec::new());
    let mut after_versus = false;
    for word in spaced.split(' ').filter(|w| !w.is_empty()) {
        let v = is_versus(word);
        if v || matches!(word, "," | ";" | "\t") {
            // "287 in 50, v 243 in 50" has one separator, not two.
            let empty = parts.last().is_some_and(String::is_empty);
            if !(empty && (after_versus && !v || v && parts.len() > 1 && !after_versus)) {
                parts.push(String::new());
            }
            if v {
                versus.push(parts.len() - 1);
            }
            after_versus = v;
        } else if let Some(last) = parts.last_mut() {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(word);
            after_versus = false;
        }
    }
    (parts, versus)
}

fn one_match(body: &str) -> Result<Line, String> {
    let low = body.to_lowercase();
    const NONE: [&str; 4] = ["no result", "no-result", "nr", "n/r"];
    if NONE.contains(&low.as_str()) {
        return Ok(Line::NoResult);
    }
    if low.contains("no result") || low.contains("no-result") {
        return Err("a match without a result does not count. Write only \"no result\" on this line.".into());
    }
    if low.contains("abandon") {
        return Err("an abandoned match counts only if it got a result (DLS). Write \"no result\" to leave it out. If it got a result, enter for the side that batted first the par score, for the other side its real score, and for both the overs of the side that batted second, twice: \"140 in 30.2/30.2, 150/3 in 30.2/30.2\".".into());
    }
    let (parts, versus) = parts(&low);
    let sides = match (parts.len(), versus.as_slice()) {
        (2, [] | [1]) => [innings(&parts[0])?, innings(&parts[1])?],
        (4, [] | [2]) => {
            let side = |i: usize| columns(&parts[i], &parts[i + 1]).map_err(|e| format!("four parts on one line are the columns runs, overs, runs, overs of one match, and a second match needs its own line. {e}"));
            [side(0)?, side(2)?]
        }
        (1, _) => return Err(format!("there is only one innings, or no comma or \"v\" between the two. Team names and other words cannot be in the line. {FORMS}")),
        (n, _) => return Err(format!("this line has {n} parts, but one match is two innings or four columns. Put each match on its own line. {FORMS}")),
    };
    Ok(Line::Match(sides))
}

fn total(body: &str) -> Result<[Innings; 2], String> {
    const FORM: &str = "Write totals as runs and overs of all matches: \"Total: 1016 in 238.2, 851 in 250\".";
    let (parts, versus) = parts(&body.to_lowercase());
    let sides = match (parts.len(), versus.as_slice()) {
        (2, [] | [1]) => [innings(&parts[0])?, innings(&parts[1])?],
        _ => return Err(format!("this is not two totals. {FORM}")),
    };
    if sides.iter().any(|s| s.all_out.is_some() || s.quota.is_some()) {
        return Err(format!("totals have no wickets, no \"all out\" and no overs a side. Count an all-out innings as its full overs before you add it. {FORM}"));
    }
    Ok(sides)
}

/// Two columns: `287/6` and `50`.
fn columns(score: &str, overs: &str) -> Result<Innings, String> {
    let (overs, out) = strip_all_out(overs);
    let mut side = score_only(score)?;
    if out {
        side.all_out = Some(true);
    }
    (side.balls, side.quota) = read_overs(overs).map(|(b, q)| (Some(b), q))?;
    Ok(side)
}

/// "X" is not a score, or: a score is missing.
fn not(text: &str, what: &str) -> String {
    if text.is_empty() { format!("{what} is missing") } else { format!("\"{}\" is not {what}", shorten(text, 40)) }
}

/// Takes "all out" off the end.
fn strip_all_out(text: &str) -> (&str, bool) {
    for words in ["(all out)", "(ao)", "all out", "all-out", "a/o", "ao"] {
        if let Some(rest) = text.strip_suffix(words) {
            if rest.ends_with("not ") {
                break;
            }
            if rest.ends_with([' ', ')']) || rest.ends_with(|c: char| c.is_ascii_digit()) {
                return (rest.trim_end(), true);
            }
        }
    }
    (text, false)
}

fn innings(text: &str) -> Result<Innings, String> {
    let shown = shorten(text, 40);
    let (rest, first) = text.strip_prefix("all out for ").map_or((text, false), |r| (r.trim_start(), true));
    let (rest, last) = strip_all_out(rest);
    let words: Vec<&str> = rest.split(' ').collect();
    let joined;
    let (score, overs) = if let Some(i) = words.iter().position(|w| ["in", "off", "from"].contains(w)) {
        joined = (words[..i].join(" "), words[i + 1..].join(" "));
        (joined.0.as_str(), Some(joined.1.as_str()))
    } else if let Some((head, inside)) = rest.strip_suffix(')').and_then(|r| r.rsplit_once('(')) {
        (head.trim_end(), Some(inside.trim()))
    } else {
        (rest, None)
    };
    let mut side = score_only(score)?;
    if first || last {
        side.all_out = Some(true);
    }
    match overs {
        Some(o) => (side.balls, side.quota) = read_overs(o).map(|(b, q)| (Some(b), q))?,
        None if side.all_out == Some(true) => {}
        None => return Err(format!("\"{shown}\" has no overs. Write them after \"in\", such as \"287/6 in 50\". Only a side that was all out can do without, because it counts as its full overs.")),
    }
    Ok(side)
}

fn whole(text: &str) -> Option<u32> {
    let good = !text.is_empty() && text.len() <= 6 && text.bytes().all(|b| b.is_ascii_digit()) && (text.len() == 1 || !text.starts_with('0'));
    if good { text.parse().ok() } else { None }
}

/// `287`, `287/6`, `6/287`, `287-6`, `287 for 6`, `243/10`, `243 all out`, `243 not all out`.
fn score_only(text: &str) -> Result<Innings, String> {
    let shown = shorten(text, 40);
    let (rest, out) = strip_all_out(text);
    let rest = rest.strip_suffix(" runs").or_else(|| rest.strip_suffix(" run")).unwrap_or(rest).trim_end();
    let bad = || format!("{}. Write for example 287, 287/6, 243/10 or \"243 all out\", without team names or other words.", not(text, "a score"));
    if let Some(runs) = text.strip_suffix(" not all out") {
        return Ok(Innings { runs: whole(runs).ok_or_else(bad)?, wickets: None, all_out: Some(false), balls: None, quota: None });
    }
    let pair = rest.split_once('/').or_else(|| rest.split_once('-')).or_else(|| rest.split_once(" for "));
    let Some((a, b)) = pair else {
        let runs = whole(rest).ok_or_else(bad)?;
        return Ok(Innings { runs, wickets: None, all_out: out.then_some(true), balls: None, quota: None });
    };
    let (a, b) = (whole(a.trim()).ok_or_else(bad)?, whole(b.trim()).ok_or_else(bad)?);
    let (runs, wickets) = match (a > 10, b > 10) {
        (true, false) => (a, b),
        (false, true) => (b, a),
        (false, false) => return Err(format!("in \"{shown}\" both numbers are 10 or less, so it is not clear which are the runs. Write the runs alone, such as \"8 all out in 2.3\" or \"8 not all out in 2.3\".")),
        (true, true) => return Err(format!("\"{shown}\" has more than 10 wickets. Write runs and wickets, such as 287/6.")),
    };
    Ok(Innings { runs, wickets: Some(wickets), all_out: Some(out || wickets == 10), balls: None, quota: None })
}

/// `47.2`, `47.2 overs`, `47.2/50` and `47.2 of 50`, as balls faced and balls a side.
fn read_overs(text: &str) -> Result<(u32, Option<u32>), String> {
    let bare = ["overs", "over", "ovs", "ov.", "ov"].iter().find_map(|u| text.strip_suffix(u)).unwrap_or(text).trim_end();
    match bare.split_once('/').or_else(|| bare.split_once(" of ")) {
        Some((faced, quota)) => Ok((balls(faced.trim_end(), text)?, Some(balls(quota.trim_start(), text)?))),
        None => Ok((balls(bare, text)?, None)),
    }
}

/// `47.2` as 284. `text` is what the error shows.
fn balls(overs: &str, text: &str) -> Result<u32, String> {
    let bad = || format!("{}. Write for example 50, 47.2 for 47 overs and 2 balls, or 25.1/42 for 25.1 of 42 overs a side, without a remark after it.", not(text, "a number of overs"));
    let (overs, rest) = overs.split_once('.').unwrap_or((overs, "0"));
    let overs = whole(overs).ok_or_else(bad)?;
    let shown = shorten(text, 40);
    match rest.as_bytes() {
        [b'0'] if overs == 0 => Err("an innings of 0 overs has no run rate. For a match without a result write only \"no result\".".into()),
        [d @ b'0'..=b'5'] => Ok(overs * 6 + u32::from(d - b'0')),
        [b'6'..=b'9'] => Err(format!("\"{shown}\" is not possible: the digit after the point is the number of balls, 0 to 5, because an over has 6 balls. 47.2 is 47 overs and 2 balls, and after 47.5 comes 48.")),
        [_, _, ..] if rest.bytes().all(|d| d.is_ascii_digit()) => Err(format!("\"{shown}\" has more than one digit after the point. That digit is the number of balls: write 47.2 for 47 overs and 2 balls (47.333 overs).")),
        _ => Err(bad()),
    }
}
