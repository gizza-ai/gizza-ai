//! Turns the text into two groups with events and non-events.
use crate::line::{self, quote, Counts};
use crate::names::{self, plain, Name, Role};
use crate::stats::Cells;
use crate::MAX_CHARS;

#[derive(Clone, Debug)]
pub struct Table {
    pub cells: Cells,
    /// Empty if there was none.
    pub names: [String; 2],
    pub events: String,
    pub non_events: String,
    pub read_as: String,
    pub notes: Vec<String>,
}

const REFERENCE: [&str; 9] = ["control", "controls", "controlgroup", "placebo", "unexposed", "notexposed", "nonexposed", "untreated", "reference"];

const EXAMPLE: &str = "Enter two groups, one per line, as events/total, such as:\nTreated: 20/100\nControl: 10/100";

/// Without marks that cannot be seen, and with ordinary spaces.
fn clean(text: &str) -> String {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    text.chars()
        .filter(|c| !matches!(c, '\u{feff}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .filter(|c| matches!(c, '\n' | '\t') || !c.is_control())
        .map(|c| match c {
            '\n' | '\t' => c,
            c if c.is_whitespace() => ' ',
            // Full-width digits and signs, as East Asian keyboards write them.
            '０'..='９' | '／' | '：' | '，' | '；' | '％' | '｜' | '（' | '）' | '．' | '＝' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
            c => c,
        })
        .collect()
}

/// A digit of another script, such as Arabic or Devanagari.
fn foreign_digit(c: char) -> bool {
    c.is_numeric() && matches!(c as u32, 0x660..=0x1fff | 0xa620..=0xabff | 0x1d7ce..=0x1d7ff)
}

/// `20/100 (20%)` becomes `20/100`, if the percentage fits. Other percentages stay.
fn drop_percentages(text: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('(') {
        let (before, tail) = rest.split_at(open);
        out.push_str(before);
        let inside = tail.find(')').map(|end| (&tail[1..end], &tail[end + 1..]));
        let percent = inside.and_then(|(t, after)| t.trim().strip_suffix('%').map(|p| (p.trim().replace(',', "."), after)));
        let fraction = line::join_fractions(out.rsplit('\n').next().unwrap_or(""));
        let last = fraction.split_whitespace().next_back().unwrap_or("");
        let found = last.rsplit_once('/').zip(percent).and_then(|((a, b), (p, after))| {
            let number = |t: &str| t.replace(',', "").parse::<u64>().ok();
            let valid = p.starts_with(|c: char| c.is_ascii_digit()) && p.chars().all(|c| c.is_ascii_digit() || c == '.');
            let a = a.rsplit(':').next().unwrap_or(a);
            // "A,20/100" has a name in front of the comma.
            let tops = [number(a), number(a.rsplit(',').next().unwrap_or(a))];
            Some((tops, number(b)?, p.parse::<f64>().ok().filter(|_| valid)?, p.split_once('.').map_or(0, |d| d.1.len()), after))
        });
        match found {
            Some((tops, all, percent, digits, after)) => {
                let fits = |top: &u64| (*top as f64 / all as f64 * 100.0 - percent).abs() <= 1.0001 * 0.1f64.powi(digits as i32);
                if !tops.iter().flatten().any(fits) {
                    return Err(format!("{} does not fit: {percent}% is not {last}. Check the counts, or remove the percentage.", quote(&format!("{last} ({percent}%)"))));
                }
                out.truncate(out.trim_end_matches(' ').len());
                rest = after;
                if notes.is_empty() {
                    notes.push("The percentages in brackets fit the counts and were left out.".into());
                }
            }
            None => {
                out.push('(');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    Ok(out)
}

/// `a=20 b=80 c=10 d=90` or `20 80 10 90`: two groups, but which two counts belong together?
fn four_cells(text: &str) -> Option<String> {
    let lower = text.trim().to_lowercase();
    let lettered = lower.starts_with('a') && lower.contains(['=', ':']);
    if lower.contains(';') && !lettered || lower.contains('\n') && !lettered {
        return None;
    }
    let spaced = lower.replace(['=', ':'], " ");
    let words: Vec<&str> = spaced.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '|')).filter(|w| !w.is_empty()).collect();
    let digits = |w: &&str| w.bytes().all(|b| b.is_ascii_digit());
    let cells: Vec<&str> = match words[..] {
        ["a", a, "b", b, "c", c, "d", d] if lettered => vec![a, b, c, d],
        [a, b, c, d] if !lettered => vec![a, b, c, d],
        _ => return None,
    };
    let [a, b, c, d] = cells[..] else { return None };
    cells.iter().all(digits).then(|| format!("There are four counts, and it is not clear which two belong to one group. If {a} and {b} are the events and non-events of group 1, write \"{a} {b}; {c} {d}\". If {a} and {b} are the events of the two groups, write \"{a} {c}; {b} {d}\"."))
}

/// `[[20, 80], [10, 90]]`, only with plain numbers.
fn nested_list(text: &str) -> Result<Vec<String>, String> {
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let inner = compact.strip_prefix("[[").and_then(|t| t.strip_suffix("]]"));
    match inner {
        Some(t) if t.chars().all(|c| c.is_ascii_digit() || matches!(c, ',' | '[' | ']')) => Ok(t.split("],[").map(|r| r.replace(',', " ")).collect()),
        _ => Err(format!("A list in brackets must look like [[20, 80], [10, 90]]: events and non-events of group 1, then of group 2. {EXAMPLE}")),
    }
}

fn is_rule(line: &str) -> bool {
    line.contains("--") && line.chars().all(|c| matches!(c, '-' | '|' | ':' | '+' | ' '))
}

/// The lines of the text. One line can hold both groups.
fn lines(text: &str) -> Result<Vec<String>, String> {
    if text.trim_start().starts_with('[') {
        return nested_list(text);
    }
    let all: Vec<&str> = text.split('\n').filter(|l| !l.trim().is_empty() && !is_rule(l)).collect();
    let [one] = all[..] else { return Ok(all.into_iter().map(str::to_string).collect()) };
    let parts = |separator: &str| one.split(separator).map(str::trim).filter(|p| !p.is_empty()).map(str::to_string).collect::<Vec<_>>();
    if one.contains(';') {
        return Ok(parts(";"));
    }
    // 20/100, 10/100 and 20/100 10/100
    let one = line::join_fractions(one);
    for separator in [" vs. ", " vs ", " versus ", ","] {
        let p: Vec<String> = one.split(separator).map(|p| p.trim().to_string()).collect();
        if p.len() == 2 && p.iter().all(|p| p.matches('/').count() == 1) {
            return Ok(p);
        }
    }
    let words: Vec<String> = one.split_whitespace().map(str::to_string).collect();
    if words.len() == 2 && words.iter().all(|w| w.matches('/').count() == 1 && w.chars().all(|c| c.is_ascii_digit() || c == '/')) {
        return Ok(words);
    }
    Ok(vec![one])
}

/// A first line without any numbers of its own. A mistyped line of counts is not one.
fn is_heading(line: &str) -> bool {
    let digit = |w: &str| w.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '.'));
    let cells = line::name_cells(line);
    let named = cells.iter().all(|c| {
        let c = line::unquoted(c);
        c.is_empty() || (c.chars().any(char::is_alphabetic) && !digit(c))
    });
    // With spaces only, "Group 1 Group 2" is fine and "Treated 20 8O" is not.
    let words: Vec<&str> = line.split_whitespace().collect();
    named && (cells.len() > 1 || (0..words.len()).all(|i| !digit(words[i]) || line::numbered(&words[..=i])))
}

/// The names in the heading, for `columns` columns of counts.
fn heading(line: &str, columns: usize) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = line::name_cells(line).iter().map(|c| line::unquoted(c).to_string()).collect();
    if names.len() == 1 {
        // Only spaces: "no" and "non" belong to the word behind them.
        let mut joined: Vec<String> = Vec::new();
        for word in line.split_whitespace() {
            match joined.last_mut() {
                Some(last) if ["no", "non", "not", "without", "with", "group"].contains(&last.to_lowercase().as_str()) && !(last.eq_ignore_ascii_case("group") && !word.bytes().all(|b| b.is_ascii_digit())) => {
                    last.push(' ');
                    last.push_str(word);
                }
                _ => joined.push(word.to_string()),
            }
        }
        names = joined;
    }
    if names.len() == columns + 1 {
        names.remove(0);
    }
    if names.len() != columns || names.iter().any(String::is_empty) {
        return Err(format!("The heading {} does not fit the {columns} numbers in the lines below it. Use one name per column, separated by commas, such as: group, events, no events. Or remove the heading.", quote(line)));
    }
    Ok(names)
}

pub fn parse(text: &str, groups_in_columns: bool) -> Result<Table, String> {
    if text.len() > MAX_CHARS * 4 || text.chars().count() > MAX_CHARS {
        return Err(format!("The text is longer than {MAX_CHARS} characters. {EXAMPLE}"));
    }
    let text = clean(text);
    if text.trim().is_empty() {
        return Err(format!("The table is empty. {EXAMPLE}"));
    }
    if let Some(c) = text.chars().find(|c| foreign_digit(*c)) {
        return Err(format!("\"{c}\" is a digit of another script. Write the counts with the digits 0 to 9. {EXAMPLE}"));
    }
    let mut dropped = Vec::new();
    let text = drop_percentages(&text, &mut dropped)?;
    if text.contains(['%', '\u{ff05}', '\u{2030}']) {
        return Err(format!("Percentages cannot be used, because the intervals and p-values depend on the number of people. Remove everything with a percent sign, also in names, and enter counts. {EXAMPLE}"));
    }
    if let Some(e) = four_cells(&text) {
        return Err(e);
    }
    let mut lines = lines(&text)?;
    let title = (lines.len() > 1 && line::read(&lines[0]).is_err() && is_heading(&lines[0])).then(|| lines.remove(0));
    if lines.is_empty() {
        return Err(format!("There are no counts in the table. {EXAMPLE}"));
    }
    if lines.len() > 3 {
        return Err(format!("The table has {} lines with counts, but only two groups can be compared (and a line with totals). {EXAMPLE}", lines.len()));
    }
    let rows = lines.iter().map(|l| line::read(l)).collect::<Result<Vec<_>, _>>()?;
    if rows.len() < 2 {
        return Err(format!("There is only one line with counts: {}. {EXAMPLE}", quote(&lines[0])));
    }
    if let Some(i) = rows.iter().position(|r| r.cut).filter(|_| title.is_none()) {
        return Err(line::one_or_two(&lines[i]));
    }
    let mut read: Vec<String> = Vec::new();
    for note in rows.iter().flat_map(|r| &r.notes) {
        if !read.contains(note) {
            read.push(note.clone());
        }
    }
    let mut notes = dropped;
    if !read.is_empty() {
        notes.push(format!("How numbers were read: {}.", read.join("; ")));
    }
    let names: Vec<String> = rows.iter().map(|r| r.name.clone()).collect();

    if let Counts::Fraction(..) = rows[0].counts {
        return fractions(&rows, names, title, groups_in_columns, notes);
    }
    let mut grid: Vec<Vec<u64>> = Vec::new();
    for (row, text) in rows.iter().zip(&lines) {
        match &row.counts {
            Counts::Cells(c) if grid.first().map_or(true, |f| f.len() == c.len()) => grid.push(c.clone()),
            _ => return Err(format!("The line {} has another form than the line before it. Write all groups the same way. {EXAMPLE}", quote(text))),
        }
    }
    let columns = match &title {
        Some(t) => heading(t, grid[0].len())?,
        None => vec![String::new(); grid[0].len()],
    };
    if groups_in_columns {
        let turned = (0..grid[0].len()).map(|c| grid.iter().map(|r| r[c]).collect()).collect();
        classify(turned, columns, names, true, notes)
    } else {
        classify(grid, names, columns, false, notes)
    }
}

fn fractions(rows: &[line::Line], names: Vec<String>, title: Option<String>, turned: bool, mut notes: Vec<String>) -> Result<Table, String> {
    if turned {
        return Err("A fraction such as 20/100 is already one group per line. Set groups_in to \"rows\".".into());
    }
    let mut pairs = Vec::new();
    for r in rows {
        match r.counts {
            Counts::Fraction(a, n) => pairs.push((a, n)),
            _ => return Err(format!("Some lines have a fraction and others do not. Write all groups the same way. {EXAMPLE}")),
        }
    }
    let mut events = String::new();
    if let Some(t) = title {
        let cells = line::name_cells(&t);
        let last = cells.last().map_or("", |c| line::unquoted(c));
        // "Events/Total", "Died/N" or "n/N"
        let role = |n: &str| Name::new(n).role;
        let pair = last.rsplit_once('/').filter(|(a, b)| role(b) == Role::Total && !matches!(role(a), Role::NonEvent | Role::Measure) && !names::yes_no_letters([a, b]));
        let Some((a, _)) = pair.filter(|_| cells.len() <= 2) else {
            if !t.contains('/') {
                return Err(format!("The first line {} has no counts and is not a heading for events/total. Remove it, or use the heading \"group, events/total\".", quote(&t)));
            }
            return Err(format!("The heading {} does not fit: 20/100 always means 20 events of 100 people in total. Use the heading \"group, events/total\" or remove it.", quote(&t)));
        };
        if role(a) != Role::Total {
            events = a.trim().to_string();
        }
    }
    if pairs.len() == 3 {
        let sum = (pairs[0].0 + pairs[1].0, pairs[0].1 + pairs[1].1);
        drop_total(pairs[2] == sum, &names[2], "line", &mut notes)?;
    }
    let lines = [names[0].as_str(), names[1].as_str()];
    let level = names::outcome_level(lines);
    if level > names::UNKNOWN && level >= Name::new(&events).level {
        let shown = format!("{} and {}", quote(lines[0]), quote(lines[1]));
        if level >= names::FINAL {
            return Err(format!("The lines {shown} are not two groups but outcomes or totals. Write one line for each group with its events and its total. {EXAMPLE}"));
        }
        if level == names::HEALTH {
            notes.push(format!("{shown} were read as the two groups, and {}/{} as events among the people in the first one. If they are the outcome that you want to compare, the relative risk, the risk difference and the number needed are wrong: write one line per group instead.", pairs[0].0, pairs[0].1));
        }
    }
    table(names, [pairs[0].0, pairs[0].1 - pairs[0].0, pairs[1].0, pairs[1].1 - pairs[1].0], [events, String::new()], "events/total".into(), notes)
}

/// The third group is a total, or an error.
fn drop_total(sums: bool, name: &str, what: &str, notes: &mut Vec<String>) -> Result<(), String> {
    let named = Name::new(name).role == Role::Total;
    match (named, sums) {
        (true, true) => notes.push(format!("The {what} {} holds the totals and was not counted as a group.", quote(name))),
        (false, true) if name.is_empty() => notes.push(format!("The third {what} is the sum of the other two. It was read as the totals and not counted as a group.")),
        (true, false) => return Err(format!("The {what} {} is not the sum of the two groups. Check the counts, or leave the totals out.", quote(name))),
        _ => return Err(format!("There are three groups, but only two can be compared. Keep the two you want. {EXAMPLE}")),
    }
    Ok(())
}

enum Fault {
    /// The names do not show that this is the right way round.
    Direction { strong: bool },
    /// Right way round, but the events come second.
    Order(String),
    Other(String),
}

/// Checks only the names. Gives the position of the total, if a name says so.
fn check_names(groups: &[String], outcomes: &[String], turned: bool) -> Result<Option<usize>, Fault> {
    let rows = [groups[0].as_str(), groups[1].as_str()];
    let roles: Vec<Role> = outcomes.iter().map(|o| Name::new(o).role).collect();
    let measure = outcomes.iter().zip(&roles).find(|(_, r)| **r == Role::Measure).map(|(o, _)| o.as_str());
    let measure = measure.or_else(|| rows.into_iter().find(|g| !g.contains(' ') && Name::new(g).role == Role::Measure));
    if let Some(name) = measure {
        return Err(Fault::Other(format!("{} is not a count of people. Percentages and rates, averages, standard deviations and person-years cannot be used. Remove them and enter counts. {EXAMPLE}", quote(name))));
    }
    let group_level = names::outcome_level(rows);
    let unnamed = rows.iter().all(|g| g.is_empty());
    if outcomes.iter().all(String::is_empty) {
        // With "columns" somebody has decided on the direction; "rows" can be just the default.
        let most = if turned { names::ANSWER } else { names::UNKNOWN };
        return if unnamed || group_level <= most { Ok(None) } else { Err(Fault::Direction { strong: group_level >= names::HEALTH }) };
    }
    let strong = group_level >= names::HEALTH;
    if outcomes.len() == 2 && names::yes_no_letters([&outcomes[0], &outcomes[1]]) {
        return Err(Fault::Other(format!("The names {} and {} are not clear: N can mean \"no\" or the total number. Write \"yes, no\" or \"events, total\".", quote(&outcomes[0]), quote(&outcomes[1]))));
    }
    let mut totals: Vec<usize> = (0..roles.len()).filter(|i| roles[*i] == Role::Total).collect();
    if totals.is_empty() && roles.len() == 2 {
        // "Events, Number treated"
        totals.extend((0..2).filter(|i| roles[1 - i] == Role::Event && Name::new(&outcomes[*i]).number_of_people()));
    }
    if totals.len() > 1 {
        return Err(Fault::Other("Two headings mean a total. Use the headings \"group, events, total\" or \"group, events, no events\".".into()));
    }
    let total = totals.first().copied();
    let rest: Vec<&str> = (0..outcomes.len()).filter(|i| Some(*i) != total).map(|i| outcomes[i].as_str()).collect();
    let level = rest.iter().take(2).map(|n| Name::new(n).level).max().unwrap_or(0);
    let level = if let [event] = rest[..] {
        let role = Name::new(event).role;
        if role == Role::Group || event.is_empty() {
            return Err(Fault::Direction { strong: role == Role::Group || strong });
        }
        if role == Role::NonEvent {
            return Err(Fault::Order(format!("{} is the number of people without the event, but the number with the event is needed. Enter the events and the total. If {} is the event that you want to compare, call it \"events\".", quote(event), quote(event))));
        }
        if total.is_some_and(|t| plain(&outcomes[t]) == "n") && names::unclear_letter(event) {
            return Err(Fault::Direction { strong: false });
        }
        level.max(names::ANSWER)
    } else {
        let pair = [rest[0], rest[1]];
        match names::event_first(pair) {
            None => {
                let group = pair.iter().any(|n| Name::new(n).role == Role::Group) && !pair.iter().any(|n| Name::new(n).role == Role::Event);
                return Err(Fault::Direction { strong: group || strong });
            }
            Some(false) => return Err(Fault::Order(format!("The events must come before the non-events, but {} comes first. Change the order. If {} is the event that you want to compare, call them \"events\" and \"no events\".", quote(pair[0]), quote(pair[0])))),
            Some(true) => level.max(names::PAIR),
        }
    };
    // Without names the lines could be outcomes as well.
    let other = if !unnamed { group_level } else if turned { names::UNKNOWN } else { names::PAIR };
    if level > other || (turned && level == other) { Ok(total) } else { Err(Fault::Direction { strong: strong && level < other }) }
}

/// `grid` has one row per group and one column per outcome.
fn classify(grid: Vec<Vec<u64>>, groups: Vec<String>, outcomes: Vec<String>, turned: bool, mut notes: Vec<String>) -> Result<Table, String> {
    let total_at = match check_names(&groups, &outcomes, turned) {
        Ok(total) => total,
        Err(Fault::Order(e) | Fault::Other(e)) => return Err(e),
        Err(Fault::Direction { strong }) => {
            let other = if turned { "rows" } else { "columns" };
            if strong && matches!(check_names(&outcomes, &groups, !turned), Ok(_) | Err(Fault::Order(_))) {
                return Err(format!("The groups seem to be in the {other} of this table. Set groups_in to \"{other}\". (Or rename what looks like an outcome in place of a group, or the other way round.)"));
            }
            let named: Vec<String> = groups.iter().take(2).chain(&outcomes).filter(|n| !n.is_empty()).map(|n| quote(n)).collect();
            let advice = if turned {
                "With the groups in columns, call the first line \"Events\" and the second one \"No events\" or \"Total\"."
            } else {
                "If each line is one group, put the heading \"group, events, no events\" or \"group, events, total\" above the lines, or write events/total. If each column is one group, call the lines \"Events\" and \"No events\". Set groups_in to \"columns\" for that."
            };
            return Err(format!("It is not clear which names are groups and which are outcomes: {}. {advice} If the first line is only a title, remove it.", named.join(", ")));
        }
    };
    let named = outcomes.iter().any(|o| !o.is_empty());
    let side = if turned { "line" } else { "number" };

    if grid.len() == 3 {
        let sums = (0..grid[0].len()).all(|c| grid[0][c] + grid[1][c] == grid[2][c]);
        drop_total(sums, &groups[2], if turned { "column" } else { "line" }, &mut notes)?;
    }
    // No list of outcomes is complete ("Lived" and "Perished"), so the reading is shown.
    if !turned && !named && groups.iter().take(2).all(|g| !g.is_empty() && Name::new(g).role == Role::Unknown) {
        notes.push(format!("{} and {} were read as the two groups. If they are the two outcomes, the groups are in the columns. Set groups_in to \"columns\" then.", quote(&groups[0]), quote(&groups[1])));
    }
    let pick = |i: usize| [grid[0][i], grid[1][i]];
    let (first, second, total, read_as);
    if outcomes.len() == 3 {
        let at = match total_at {
            Some(t) => t,
            None => {
                let sum = |r: &[u64], t: usize| r.iter().sum::<u64>() - r[t] == r[t];
                let fits = |t: usize| grid.iter().all(|r| sum(r, t));
                if fits(2) && fits(0) {
                    return Err("It is not clear which number is the total, the first or the last. Add a heading, such as: events, no events, total.".into());
                }
                if !fits(2) {
                    let r = grid.iter().find(|r| !sum(r, 2)).unwrap_or(&grid[0]);
                    return Err(format!("With three numbers the last one must be the total, but {} + {} is not {}. Check the counts. If the first number belongs to the name, put a colon after the name. If the order is another one, add a heading, such as: total, events, no events.", r[0], r[1], r[2]));
                }
                2
            }
        };
        if let Some(r) = grid.iter().find(|r| r.iter().sum::<u64>() - r[at] != r[at]) {
            return Err(format!("The total {} does not fit the other two counts, which add up to {}. Check the counts.", r[at], r.iter().sum::<u64>() - r[at]));
        }
        let rest: Vec<usize> = (0..3).filter(|i| *i != at).collect();
        (first, second, total) = (rest[0], rest[1], false);
        read_as = format!("events, non-events and total. The {} {side} is the sum of the other two, so it was read as the total", ["first", "second", "third"][at]);
    } else if let Some(t) = total_at {
        (first, second, total) = (1 - t, t, true);
        if Name::new(&outcomes[first]).role == Role::Unknown {
            notes.push(format!("{} was read as the number of events, because {} is the total.", quote(&outcomes[first]), quote(&outcomes[t])));
        }
        read_as = "events and total, because of the heading".to_string();
    } else {
        (first, second, total) = (0, 1, false);
        let ([a1, a2], [b1, b2]) = (pick(0), pick(1));
        if !named && b1 == b2 && b1 > 0 && a1 <= b1 && a2 <= b2 {
            if turned {
                return Err(format!("The second line is {b1} in both columns. Is it the total of each group or the number of non-events? Put a name in front of the lines: \"Events: {a1} {a2}\" and then \"Total: {b1} {b2}\" or \"No events: {b1} {b2}\"."));
            }
            return Err(format!("The second number is {b1} in both lines. Is it the total of each group or the number of non-events? For totals write {a1}/{b1} and {a2}/{b2}. For non-events put the line \"events, no events\" above the numbers."));
        }
        read_as = if named {
            "events and non-events, not as events and total".to_string()
        } else {
            format!("events and non-events. If the second {side} is the total of a group, {}", if turned { "call it \"Total\"".to_string() } else if a1 <= b1 { format!("write {a1}/{b1}") } else { "write events/total".to_string() })
        };
    }
    let (event, non_event) = (&outcomes[first], if total { "" } else { outcomes[second].as_str() });
    let ([a, c], [b, d]) = (pick(first), pick(second));
    let names_out = [event.clone(), non_event.to_string()];
    if total {
        for (events, all) in [(a, b), (c, d)] {
            if events > all {
                return Err(format!("{events} events are more than the total of {all}. Check the order of the columns."));
            }
        }
        return table(groups, [a, b - a, c, d - c], names_out, read_as, notes);
    }
    table(groups, [a, b, c, d], names_out, read_as, notes)
}

fn table(groups: Vec<String>, [a, b, c, d]: [u64; 4], [events, non_events]: [String; 2], read_as: String, mut notes: Vec<String>) -> Result<Table, String> {
    let cells = Cells { a, b, c, d };
    for (n, i) in [(cells.n1(), 1), (cells.n2(), 2)] {
        if n == 0 {
            return Err(format!("Group {i} has nobody in it, so there is nothing to compare. {EXAMPLE}"));
        }
    }
    let mut groups = groups.into_iter();
    let names = [groups.next().unwrap_or_default(), groups.next().unwrap_or_default()];
    let reference = |n: &str| REFERENCE.contains(&plain(n).as_str()) || Name::new(n).negated_group();
    if reference(&names[0]) && !names[1].is_empty() && !reference(&names[1]) {
        notes.push(format!("{} comes first, so it is group 1 and is divided by {}. Change the order of the groups for the usual comparison with {} as the reference.", quote(&names[0]), quote(&names[1]), quote(&names[0])));
    }
    let any = |w: [&str; 2]| names.iter().chain([&events, &non_events]).any(|n| w.contains(&plain(n).as_str()));
    if any(["case", "cases"]) && any(["control", "controls"]) {
        notes.push("This looks like a case-control study. There the numbers of cases and controls are chosen, so only the odds ratio has a meaning, and not the risks, the relative risk, the risk difference and the number needed.".into());
    }
    Ok(Table { cells, names, events, non_events, read_as, notes })
}
