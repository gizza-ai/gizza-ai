//! Reads one line: a name and its counts.
use crate::MAX_COUNT;
use gizza_ai_number_text as number_text;

#[derive(Clone, Debug, PartialEq)]
pub enum Counts {
    /// `20/100`: events of total.
    Fraction(u64, u64),
    /// Two or three counts from separate cells.
    Cells(Vec<u64>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub name: String,
    pub counts: Counts,
    pub notes: Vec<String>,
    /// The counts were cut from text that is also one number, such as `1,500`.
    pub cut: bool,
}

pub fn quote(t: &str) -> String {
    format!("\"{}\"", number_text::shorten(t.trim(), 50))
}

/// Without one pair of quotes around it.
pub fn unquoted(t: &str) -> &str {
    let t = t.trim();
    t.strip_prefix('"').and_then(|r| r.strip_suffix('"')).unwrap_or(t).trim()
}

/// A whole count. Words, fractions and percentages are errors.
fn count(cell: &str, notes: &mut Vec<String>) -> Result<u64, String> {
    let cell = unquoted(cell);
    let shown = quote(cell);
    let example = "Enter whole numbers of people or things, such as 20/100.";
    if cell.starts_with(['-', '\u{2212}', '\u{2013}']) && cell.chars().any(|c| c.is_ascii_digit()) {
        return Err(format!("{shown} is negative. {example}"));
    }
    if cell.is_empty() || !cell.ends_with(|c: char| c.is_ascii_digit()) || !cell.starts_with(|c: char| c.is_ascii_digit()) || !cell.chars().all(|c| c.is_ascii_digit() || matches!(c, ',' | '.' | '\'' | '\u{2019}')) {
        return Err(format!("{shown} is not a count. {example}"));
    }
    let number = number_text::read(cell).map_err(|_| format!("{shown} is not a count. {example}"))?;
    let (commas, points) = (cell.matches(',').count(), cell.matches('.').count());
    if number.alternative.is_some() && points == 1 && commas == 0 {
        let whole: String = cell.chars().filter(char::is_ascii_digit).collect();
        return Err(format!("{shown} can mean {whole} or a number with decimals. Write counts without separators, such as {whole}."));
    }
    let fraction = number.plain.split_once('.').map_or("", |(_, f)| f);
    if fraction.bytes().any(|b| b != b'0') || (commas == 1 && points == 0 && number.alternative.is_none()) {
        return Err(format!("{shown} is not a whole count. Proportions, percentages and averages cannot be used, because the intervals depend on the number of people. {example}"));
    }
    let value = number.to_i64().ok().and_then(|v| u64::try_from(v).ok()).filter(|v| *v <= MAX_COUNT);
    let value = value.ok_or_else(|| format!("{shown} is too large. Counts can be at most {}.", number_text::group(&MAX_COUNT.to_string())))?;
    if !cell.bytes().all(|b| b.is_ascii_digit()) {
        notes.push(format!("{shown} as {value}"));
    }
    Ok(value)
}

fn fraction(text: &str, notes: &mut Vec<String>) -> Option<Result<Counts, String>> {
    let (top, bottom) = text.split_once('/')?;
    // "n/N" in a name is no fraction.
    if !top.trim_end().ends_with(|c: char| c.is_ascii_digit()) || !bottom.trim_start().starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let both = count(top, notes).and_then(|t| count(bottom, notes).map(|b| (t, b)));
    Some(both.and_then(|(events, total)| {
        if events > total {
            return Err(format!("{} has more events than people: {events} of {total}. Write events/total, such as 20/100. If these are events and non-events, put a space between them: {events} {total}.", quote(text)));
        }
        Ok(Counts::Fraction(events, total))
    }))
}

/// `20 of 100`, `20 out of 100` and `20 / 100` become `20/100`.
pub fn join_fractions(line: &str) -> String {
    let mut text = line.to_string();
    for word in [" out of ", " of ", " / ", "/ ", " /"] {
        let mut from = 0;
        while let Some(at) = text.get(from..).and_then(|t| t.find(word)).map(|i| i + from) {
            let end = at + word.len();
            let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
            if digit(text[..at].chars().next_back()) && digit(text[end..].chars().next()) {
                text.replace_range(at..end, "/");
            }
            from = at + 1;
        }
    }
    text
}

/// Cells separated by commas that are not inside quotes.
fn comma_cells(line: &str) -> Vec<&str> {
    let mut quoted = false;
    let split = |c: char| {
        if c == '"' {
            quoted = !quoted;
        }
        c == ',' && !quoted
    };
    line.split(split).map(str::trim).collect()
}

/// The cells of a line with tabs, | or semicolons. None if it has none of them.
pub fn strong_cells(line: &str) -> Option<Vec<&str>> {
    let line = line.trim_matches(' ');
    let separator = ['\t', '|', ';'].into_iter().find(|s| line.contains(*s))?;
    let line = if separator == '|' { line.strip_prefix('|').unwrap_or(line) } else { line };
    let mut cells: Vec<&str> = line.split(separator).map(str::trim).collect();
    while cells.last().is_some_and(|c| c.is_empty()) {
        cells.pop();
    }
    (cells.len() > 1).then_some(cells)
}

/// The cells of a line with names only.
pub fn name_cells(line: &str) -> Vec<&str> {
    strong_cells(line).unwrap_or_else(|| comma_cells(line))
}

/// `Group 1`, `Arm 2`: the number belongs to the name.
pub fn numbered(words: &[&str]) -> bool {
    let [.., word, number] = words else { return false };
    let known = ["group", "arm", "cohort", "sample", "type", "stage", "grade", "phase", "category", "class"];
    number.len() == 1 && number.bytes().all(|b| b.is_ascii_digit()) && known.contains(&word.to_lowercase().as_str())
}

/// Words in front of a number that say something about the number.
fn remark(name: &str) -> bool {
    let last = name.split_whitespace().next_back().unwrap_or("").to_lowercase();
    let first = name.split_whitespace().next().unwrap_or("").to_lowercase();
    let words = ["about", "approx", "approx.", "approximately", "ca", "ca.", "circa", "around", "roughly", "almost", "nearly", "over", "under", "than", "least", "most", "and", "of", "n", "plus", "minus"];
    words.contains(&last.as_str()) || words.contains(&first.as_str()) || name.ends_with(['=', '~', '≈', '<', '>', '+', '±'])
}

/// The same for a name that a comma, tab or colon ends: there "N" and "Total N" are names.
fn cell_remark(name: &str) -> bool {
    let words: Vec<&str> = name.split_whitespace().filter(|w| !w.eq_ignore_ascii_case("n")).collect();
    !words.is_empty() && remark(&words.join(" "))
}

/// `2O` with a letter O: a mistyped number and no name.
fn mistyped(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_digit()) && name.chars().all(|c| c.is_ascii_digit() || "OoIlS".contains(c))
}

/// May this stand in front of numbers without a colon or comma?
fn clear_name(words: &[&str]) -> bool {
    let Some(last) = words.last() else { return true };
    let starts = last.chars().find(|c| c.is_alphanumeric()).is_some_and(char::is_alphabetic);
    (starts || numbered(words)) && !remark(&words.join(" "))
}

#[derive(Clone, PartialEq)]
struct Reading {
    name: String,
    counts: Counts,
    notes: Vec<String>,
}

impl Reading {
    /// Two counts, a fraction, or three counts of which one is the sum of the others.
    fn adds_up(&self) -> bool {
        match &self.counts {
            Counts::Fraction(..) => true,
            Counts::Cells(c) => match c[..] {
                [_, _] => true,
                [a, b, c] => a + b == c || b + c == a || a + c == b,
                _ => false,
            },
        }
    }
}

/// The ways to read words of which the last ones are counts.
fn from_words(words: &[&str], name: Option<&str>, found: &mut Vec<Reading>) {
    let mut add = |split: usize| {
        let (before, numbers) = words.split_at(split);
        if name.is_some() && !before.is_empty() || !clear_name(before) {
            return;
        }
        let mut notes = Vec::new();
        let Ok(cells) = numbers.iter().map(|w| count(w, &mut notes)).collect::<Result<Vec<_>, _>>() else { return };
        let name = name.map_or_else(|| before.join(" "), str::to_string);
        let reading = Reading { name, counts: Counts::Cells(cells), notes };
        if !found.iter().any(|r| r.name == reading.name && r.counts == reading.counts) {
            found.push(reading);
        }
    };
    let run = words.iter().rev().take_while(|w| count(w, &mut Vec::new()).is_ok()).count();
    for k in [2, 3] {
        // "Group 1 20" lacks a count, and "Group 1 20 80" has two.
        let split = words.len().saturating_sub(k);
        let cut_name = numbered(words.get(..split + 1).unwrap_or(&[]));
        if run == k && !(k == 2 && cut_name) || (run == k + 1 && k == 2 && numbered(&words[..split])) {
            add(split);
        }
    }
}

/// A line that has counts. The error says what is wrong with it.
pub fn read(line: &str) -> Result<Line, String> {
    let line = join_fractions(line);
    let advice = "Write one group per line: a name with a colon if you want one, then events/total or events and non-events, such as \"Treated: 20/100\" or \"Treated: 20 80\".";
    let mut notes = Vec::new();
    if let Some(cells) = strong_cells(&line) {
        let named = count(cells[0], &mut Vec::new()).is_err() && !cells[0].contains('/');
        let (name, numbers) = if named { (unquoted(cells[0]).trim_end_matches(':').trim(), &cells[1..]) } else { ("", &cells[..]) };
        if named && cells[0].starts_with(['-', '\u{2212}', '~']) || cell_remark(name) || mistyped(name) {
            return Err(format!("The cell {} in the line {} is neither a count nor a name. {advice}", quote(cells[0]), quote(&line)));
        }
        if let [one] = numbers {
            if let Some(f) = fraction(one, &mut notes) {
                return Ok(Line { name: name.into(), counts: f?, notes, cut: false });
            }
        }
        let counts = numbers.iter().map(|c| count(c, &mut notes)).collect::<Result<Vec<_>, _>>();
        let counts = counts.map_err(|e| format!("In the line {}: {e}", quote(&line)))?;
        if !(2..=3).contains(&counts.len()) {
            return Err(format!("The line {} has {} numbers; 2 are needed, or 3 with the total. {advice}", quote(&line), counts.len()));
        }
        return Ok(Line { name: name.into(), counts: Counts::Cells(counts), notes, cut: false });
    }

    // A colon ends the name.
    let (name, rest) = match line.rsplit_once(':') {
        Some((n, r)) if !n.trim().is_empty() => (Some(unquoted(n)), r),
        _ => (None, line.as_str()),
    };
    if name.is_some_and(cell_remark) {
        return Err(format!("The line {} is not clear. {advice}", quote(&line)));
    }
    let by_space: Vec<&str> = rest.split_whitespace().map(|w| w.trim_end_matches(',')).filter(|w| !w.is_empty()).collect();

    if rest.contains('/') {
        if let Some((last, before)) = by_space.split_last() {
            // "Treated,20/100", but not "Treated 1,500/12,000".
            let (last, before): (&str, Vec<&str>) = match last.split_once(',') {
                // "A1,500/900" can be A1 or 1,500.
                Some((n, f)) if name.is_none() && n.chars().any(char::is_alphabetic) && !n.contains('/') && !mistyped(n) && f.contains('/') && !(n.ends_with(|c: char| c.is_ascii_digit()) && f.find(|c: char| !c.is_ascii_digit()) == Some(3)) => (f, before.iter().copied().chain([n]).collect()),
                _ => (last, before.to_vec()),
            };
            let comma_name = rest.trim_end().strip_suffix(last).is_some_and(|b| b.trim_end().ends_with(','));
            if let Some(f) = fraction(last, &mut notes) {
                // "Group 1,500/9000" can be group 1.
                let head = last.split(',').next().unwrap_or("");
                let in_name = last.contains(',') && numbered(&before.iter().copied().chain([head]).collect::<Vec<_>>());
                let clear = !in_name && clear_name(&before) || (comma_name && before.iter().any(|w| w.chars().any(char::is_alphabetic)) && !remark(&before.join(" ")));
                // Another number in front of the fraction belongs to the name only if that is clear.
                if if name.is_some() { before.is_empty() } else { clear } {
                    let name = name.map_or_else(|| unquoted(&before.join(" ")).to_string(), str::to_string);
                    return Ok(Line { name, counts: f.map_err(|e| format!("In the line {}: {e}", quote(&line)))?, notes, cut: false });
                }
            }
        }
        return Err(beside_fraction(&line).unwrap_or_else(|| format!("The line {} is not clear. {advice}", quote(&line))));
    }

    let mut found = Vec::new();
    let cells = comma_cells(rest);
    let mut settled = false;
    if name.is_none() && cells.len() > 2 && cells[0].chars().any(char::is_alphabetic) && !cell_remark(unquoted(cells[0])) && !mistyped(cells[0]) {
        // Name, 20, 80
        from_words(&cells[1..], Some(unquoted(cells[0])), &mut found);
        settled = !found.is_empty() && (numbered(&cells[0].split_whitespace().collect::<Vec<_>>()) || cells[0].starts_with('"'));
    }
    if !settled {
        // A comma belongs to the number (1,500 8,500) ...
        from_words(&by_space, name, &mut found);
        // ... or separates two of them.
        let apart: Vec<&str> = rest.split(|c: char| c == ',' || c.is_whitespace()).filter(|w| !w.is_empty()).collect();
        from_words(&apart, name, &mut found);
    }
    let good: Vec<&Reading> = found.iter().filter(|r| r.adds_up()).collect();
    let reading = match (&good[..], &found[..]) {
        ([one], _) => (*one).clone(),
        ([], [one]) => one.clone(),
        ([], []) => return Err(problem(&line, rest, advice)),
        _ => {
            let show = |r: &Reading| match &r.counts {
                Counts::Cells(c) => format!("{}{}", if r.name.is_empty() { String::new() } else { format!("{}: ", number_text::shorten(&r.name, 30)) }, c.iter().map(u64::to_string).collect::<Vec<_>>().join(" ")),
                Counts::Fraction(a, b) => format!("{a}/{b}"),
            };
            let shown: Vec<String> = (if good.is_empty() { found.iter().collect() } else { good }).into_iter().map(|r| format!("\"{}\"", show(r))).collect();
            return Err(format!("The line {} can be read in more than one way: {}. Write the one you mean.", quote(&line), shown.join(" or ")));
        }
    };
    notes.extend(reading.notes);
    // "1,500" alone: as one number there is only one count.
    let cut = notes.is_empty() && by_space.iter().any(|w| w.contains(',') && count(w, &mut Vec::new()).is_ok());
    if cut && (by_space.len() > 1 || name.is_some()) {
        return Err(one_or_two(&line));
    }
    Ok(Line { name: reading.name, counts: reading.counts, notes, cut })
}

/// What to do about other text beside the only fraction of a line.
fn beside_fraction(line: &str) -> Option<String> {
    let slash = line.find('/').filter(|_| line.matches('/').count() == 1)?;
    let digits = |c: char| !c.is_ascii_digit();
    let start = line[..slash].rfind(digits).map_or(0, |i| i + line[i..].chars().next().map_or(1, char::len_utf8));
    let end = line[slash + 1..].find(digits).map_or(line.len(), |i| slash + 1 + i);
    if start == slash || end == slash + 1 {
        return None;
    }
    let (before, fraction, after) = (line[..start].trim(), &line[start..end], line[end..].trim());
    let name = before.trim_end_matches([' ', ':', '=', '-', '\u{2013}', '\u{2014}']);
    let plain_name = |n: &str| !n.is_empty() && n.chars().all(|c| c.is_alphabetic() || c == ' ') && !remark(n);
    if after.is_empty() {
        return (plain_name(name) && name != before).then(|| format!("The line {} is not clear. Put a colon between the name and the counts. Write \"{name}: {fraction}\".", quote(line)));
    }
    if before.is_empty() && plain_name(after) {
        return Some(format!("In the line {} there is text after the counts. If it is the name of the group, put it first, such as \"{after}: {fraction}\". If not, remove it.", quote(line)));
    }
    Some(format!("In the line {} there is text after the counts. Remove {}.", quote(line), quote(after)))
}

pub fn one_or_two(line: &str) -> String {
    format!("The line {} can have one large number or two counts at the end. For two counts put a space after the comma, such as \"Treated: 20, 180\". For one large count leave the comma out and add the second count, such as \"Treated: 1500 8500\".", quote(line))
}

/// Why no reading was found.
fn problem(line: &str, rest: &str, advice: &str) -> String {
    let numeric = |w: &&str| w.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '.' | '\u{2212}'));
    let words: Vec<&str> = rest.split_whitespace().map(|w| w.trim_end_matches(',')).filter(numeric).collect();
    let bad = words.iter().find_map(|w| {
        let sign_only = !w.chars().any(|c| c.is_ascii_digit());
        count(w, &mut Vec::new()).err().filter(|_| !sign_only && !w.contains(','))
    });
    match bad {
        Some(e) => format!("In the line {}: {e}", quote(line)),
        None if words.len() > 2 => format!("The line {} has too many numbers. {advice} Write large numbers without separators: 1500, not 1,500 or 1 500. If a number is part of the name, put a colon after the name.", quote(line)),
        None => format!("The line {} does not have two counts. {advice}", quote(line)),
    }
}
