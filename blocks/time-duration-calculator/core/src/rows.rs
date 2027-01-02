//! Cuts the text into rows (a line, or a part of one between commas) of values and
//! operators, and decides which hyphens make a range.
use crate::lex::{lex, Kind, Op, Token};
use crate::show;
use crate::value::{is_day_name, is_unit, unknown, value, Shape, Value, DAY};
use crate::{Format, Mode, Notes, MAX_FACTORS, MAX_VALUES};

#[derive(Clone, Copy, Debug)]
pub struct Operator {
    pub op: Op,
    /// No space on either side
    tight: bool,
    /// This one makes a range of the values on both sides
    pub range: bool,
}

#[derive(Debug)]
pub struct Row {
    pub line: usize,
    pub source: String,
    /// A sign in front of the first value
    pub sign: Option<Op>,
    pub values: Vec<Value>,
    pub ops: Vec<Operator>,
    /// Shares its line with others, separated by commas
    listed: bool,
}

fn row(line: &str, number: usize, tokens: &[Token], listed: bool) -> Result<Row, String> {
    let mut at = 0;
    let mut sign = None;
    if let Some(Kind::Op(op)) = tokens.first().map(|t| &t.kind) {
        if matches!(op, Op::Times | Op::Divide | Op::To) {
            return Err(format!("nothing comes before \"{}\". Start with a time, such as 2:30 × 3, and remove list marks.", tokens[0].text));
        }
        sign = Some(*op);
        at = 1;
    }
    let (mut values, mut ops) = (Vec::new(), Vec::new());
    loop {
        if at >= tokens.len() {
            return Err(format!("a time is missing after \"{}\". Write a time on both sides, such as 1:30 + 2:45.", tokens[tokens.len() - 1].text));
        }
        let (v, next) = value(line, tokens, at)?;
        values.push(v);
        at = next;
        let Some(t) = tokens.get(at) else { break };
        let Kind::Op(op) = t.kind else {
            if let Kind::Word(word) = &t.kind {
                return Err(unknown(word));
            }
            return Err(side_by_side(&values[values.len() - 1], value(line, tokens, at).ok().map(|v| v.0), t.text));
        };
        let after = tokens.get(at + 1).is_some_and(|t| t.space_before);
        ops.push(Operator { op, tight: !t.space_before && !after, range: false });
        at += 1;
    }
    Ok(Row { line: number, source: line.to_string(), sign, values, ops, listed })
}

/// `9:00<TAB>17:30` from a spreadsheet can be a start and an end, or two durations.
fn side_by_side(a: &Value, b: Option<Value>, next: &str) -> String {
    let (at, bt) = (&a.text, b.as_ref().map_or(next, |v| &v.text));
    let advice = match &b {
        Some(b) if a.clock().is_ok() && b.clock().is_ok() && (a.surely_clock() || b.surely_clock()) => format!("Write \"{at} to {bt}\" for the time between them."),
        Some(b) if a.clock().is_ok() && b.clock().is_ok() => format!("Write \"{at} to {bt}\" for the time between them, or \"{at} + {bt}\" to add them."),
        _ => "Put +, -, \"to\" or a comma between them.".into(),
    };
    format!("\"{at}\" and \"{bt}\" stand next to each other. {advice}")
}

/// Takes off a day name in front of the times: `Mon 9:00-17:30`. It cannot change the
/// result there. `Mon-Fri 9:00-17:30` is refused, as it means five times as much.
fn without_day(line: &str) -> Result<(&str, bool), String> {
    let letters = line.find(|c: char| !c.is_alphabetic()).unwrap_or(line.len());
    let word = line[..letters].to_lowercase();
    if !is_day_name(&word) {
        return Ok((line, false));
    }
    let rest = line[letters..].strip_prefix('.').unwrap_or(&line[letters..]);
    let rest = rest.strip_prefix([':', ',']).unwrap_or(rest).trim_start();
    let lower = rest.get(..8).unwrap_or(rest).to_lowercase();
    if rest.starts_with(|c: char| c.is_ascii_digit() || c == '.') || lower.starts_with("noon") || lower.starts_with("midnight") {
        return Ok((rest, true));
    }
    Err(unknown(&word))
}

/// Whether commas and signs can be on one line: if the sum is the same however it is
/// read. `10:00 + 2 hours, 15 minutes` and `9:00 to 17:00 - 30 min, 15 min` are not clear.
fn clear_list(pieces: &[&Row]) -> bool {
    let plain = pieces.iter().flat_map(|r| &r.ops).all(|o| o.range || !matches!(o.op, Op::Times | Op::Divide));
    let calculates = |r: &Row| r.ops.iter().any(|o| !o.range);
    let starts_new = |r: &Row| r.sign.is_some() || r.ops.first().is_some_and(|o| o.range);
    pieces.iter().all(|r| !calculates(r)) || plain && pieces.windows(2).all(|w| !calculates(w[0]) || starts_new(w[1]))
}

pub fn read(text: &str, notes: &mut Notes) -> Result<Vec<Row>, String> {
    // `1:30 + 2:45 =`. Only at the very end, as all lines are added up.
    let text = text.trim_end();
    let text = text.strip_suffix('=').unwrap_or(text);
    let lines: Vec<(usize, &str)> = text.lines().enumerate().map(|(i, l)| (i + 1, l.trim())).filter(|(_, l)| !l.is_empty()).collect();
    let several = lines.len() > 1;
    let mut rows: Vec<Row> = Vec::new();
    let (mut values, mut factors) = (0, 0);
    for (number, line) in lines.iter().copied() {
        let place = |e: String| if several { format!("line {number}: {e}") } else { e };
        let (line, day) = without_day(line).map_err(place)?;
        if day {
            notes.add("day", "Day names at the start of a line were not used in the calculation.".into());
        }
        let tokens = lex(line, is_unit).map_err(place)?;
        decimal_comma(&tokens).map_err(place)?;
        let mut pieces: Vec<&[Token]> = tokens.split(|t| t.kind == Kind::Separator).collect();
        if pieces.len() > 1 && pieces.last().is_some_and(|p| p.is_empty()) {
            pieces.pop();
        }
        let listed = pieces.len() > 1;
        for piece in pieces {
            if piece.is_empty() {
                return Err(place("there is nothing between two commas, or before the first one. Remove the extra comma or add the missing time.".into()));
            }
            let r = row(line, number, piece, listed).map_err(place)?;
            if let Some(before) = rows.last().filter(|b| b.line == number && matches!(b.sign, Some(Op::Hyphen | Op::Minus))) {
                if r.sign.is_none() && r.values[0].has_units() && before.values[0].has_units() {
                    return Err(place(format!("\"-{}, {}\" can subtract one value or both. Write \"-{} {}\" for one value, or put + or - before each.", before.values[0].text, r.values[0].text, before.values[0].text, r.values[0].text)));
                }
            }
            values += r.values.len();
            factors += r.ops.iter().filter(|o| matches!(o.op, Op::Times | Op::Divide)).count();
            if values > MAX_VALUES {
                return Err(format!("there are more than {MAX_VALUES} values. Calculate them in parts."));
            }
            if factors > MAX_FACTORS {
                return Err(format!("there are more than {MAX_FACTORS} signs × and ÷. Calculate it in parts."));
            }
            rows.push(r);
        }
    }
    if several && lines.iter().all(|(_, l)| l.starts_with(['-', '–', '—', '−'])) {
        return Err("every line starts with \"-\", which can be a list mark or a minus sign. Remove the marks to add the times, or put a line 0:00 first to subtract them.".into());
    }
    Ok(rows)
}

/// `1,5 h` and `1,500 min`. Times with colons, as in `7:45,8:30`, are a list.
fn decimal_comma(tokens: &[Token]) -> Result<(), String> {
    for w in tokens.windows(3) {
        let whole = w[0].kind == Kind::Number && !w[0].text.contains('.');
        if whole && w[1].text == "," && w[2].kind == Kind::Number && !w[1].space_before && !w[2].space_before {
            let (a, b) = (w[0].text, w[2].text);
            return Err(format!("\"{a},{b}\" can be a decimal comma, a thousands separator or a list. Write {a}.{b} for a decimal number, {}or put a space after the comma for a list.", if b.len() == 3 { format!("{a}{b} for thousands, ") } else { String::new() }));
        }
    }
    Ok(())
}

impl Row {
    fn is_factor(&self, i: usize) -> bool {
        let times = |o: &Operator| matches!(o.op, Op::Times | Op::Divide);
        matches!(self.values[i].shape, Shape::Number { .. }) && (self.ops.get(i).is_some_and(times) || i > 0 && times(&self.ops[i - 1]))
    }

    fn surely_clock(&self, i: usize) -> bool {
        self.values[i].surely_clock() && !self.is_factor(i)
    }

    fn pair(&self, i: usize) -> String {
        format!("{}{}{}", self.values[i].text, &self.source[self.values[i].end..self.values[i + 1].start], self.values[i + 1].text)
    }

    /// `9:00 - 11:30 + 12:00 - 17:00`: pairs of later and later times with spaces
    fn day_pairs(&self, minutes_seconds: bool) -> Vec<(usize, i64)> {
        let mut out: Vec<(usize, i64)> = Vec::new();
        let mut i = 0;
        while i < self.ops.len() {
            let chained = i == 0 || self.ops[i - 1].op == Op::Plus && out.last().is_some_and(|l| l.0 + 2 == i);
            let times = (self.values[i].maybe_clock(minutes_seconds), self.values[i + 1].maybe_clock(minutes_seconds));
            let (Op::Hyphen, false, true, (Some(a), Some(b))) = (self.ops[i].op, self.ops[i].tight, chained, times) else { break };
            if b <= a || out.last().is_some_and(|l| a < l.1) {
                break;
            }
            out.push((i, b));
            i += 2;
        }
        out
    }
}

/// Marks the operators that make a range.
pub fn find_ranges(rows: &mut [Row], mode: Mode, format: Format, notes: &mut Notes) -> Result<(), String> {
    let several = rows.last().map_or(0, |r| r.line) != rows.first().map_or(0, |r| r.line);
    let ms = format == Format::MinutesSeconds;
    let pairs: Vec<_> = rows.iter().map(|r| r.day_pairs(ms)).collect();
    // Other ranges, or an end in the afternoon, show that these are times of day.
    let clocks = rows.iter().any(|r| r.ops.iter().enumerate().any(|(i, o)| {
        o.op == Op::To || o.op == Op::Hyphen && o.tight && matches!((r.values[i].maybe_clock(ms), r.values[i + 1].maybe_clock(ms)), (Some(a), Some(b)) if a < b)
            || o.op == Op::Hyphen && r.surely_clock(i) && r.surely_clock(i + 1)
    })) || pairs.iter().flatten().any(|p| p.1 >= DAY / 2);
    for (r, pairs) in rows.iter_mut().zip(pairs) {
        for i in 0..r.ops.len() {
            let after_range = i > 0 && r.ops[i - 1].range;
            let day_pair = clocks && pairs.iter().any(|p| p.0 == i);
            let found = range(r, i, after_range, mode, ms, clocks, day_pair, notes);
            r.ops[i].range = found.map_err(|e| if several { format!("line {}: {e}", r.line) } else { e })?;
        }
    }
    let all: Vec<&Row> = rows.iter().collect();
    if let Some(pieces) = all.chunk_by(|a, b| a.line == b.line).find(|p| p.len() > 1 && !clear_list(p)) {
        let e = "commas and the signs +, -, × or ÷ on this line can be read in more than one way. Put each calculation on its own line, or use only commas, as in \"7:45, 8:30, -0:30\".".to_string();
        return Err(if several { format!("line {}: {e}", pieces[0].line) } else { e });
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn range(r: &Row, i: usize, after_range: bool, mode: Mode, ms: bool, clocks: bool, day_pair: bool, notes: &mut Notes) -> Result<bool, String> {
    let Operator { op, tight, .. } = r.ops[i];
    let (a, b) = (&r.values[i], &r.values[i + 1]);
    if op == Op::To {
        if matches!(mode, Mode::Durations | Mode::Clock) {
            return Err(format!("\"{}\" is the time between two clock times. Choose the mode between or auto for it.", r.pair(i)));
        }
        if after_range {
            return Err("\"to\" stands between two clock times only. Write several ranges on separate lines or with commas.".into());
        }
        return Ok(true);
    }
    if !matches!(op, Op::Hyphen | Op::Minus) || matches!(mode, Mode::Durations | Mode::Clock) {
        return Ok(false);
    }
    let (at, bt) = (&a.text, &b.text);
    if after_range {
        if op == Op::Hyphen && tight && (b.maybe_clock(ms).is_some() || r.surely_clock(i + 1)) {
            return Err(format!("\"{}\" follows a range. To subtract {bt}, put spaces around the \"-\" before it; for another range, use a comma or a new line.", r.pair(i)));
        }
        return Ok(false);
    }
    let (sure_a, sure_b) = (r.surely_clock(i), r.surely_clock(i + 1));
    // With am or pm on one side and a number such as 9 or 9:00 on the other, nothing but a
    // range is possible. The calculation asks for the missing am or pm.
    let loose = |i: usize| matches!(r.values[i].shape, Shape::Number { .. }) && !r.is_factor(i) && r.values[i].loose_clock().is_some();
    if op == Op::Hyphen && (sure_b && !sure_a && loose(i) || tight && sure_a && !sure_b && loose(i + 1)) {
        return Ok(true);
    }
    let both = match (a.clock(), b.clock()) {
        (Ok(x), Ok(y)) if !r.is_factor(i) && !r.is_factor(i + 1) => Some((x, y)),
        _ => None,
    };
    if op == Op::Minus {
        if let (true, Some((x, y))) = (sure_b, both) {
            return Err(difference(r, i, x, y));
        }
        if let (true, Some((x, y))) = (sure_a, both) {
            // 5:30 PM − 9:00 goes back 9 hours, but 9:00 can be meant as 9 AM.
            let mut clocks = [(x, at.clone()), (y, if b.half_unknown() && a.has_half() { show::clock_12(y * 1000) } else { bt.clone() })];
            clocks.sort_by_key(|c| c.0);
            notes.add("subtraction", format!("{bt} was subtracted from the clock time {at} as a duration. If {bt} is a clock time too, write \"{} to {}\" ({}).", clocks[0].1, clocks[1].1, show::hms(&crate::int(clocks[1].0 - clocks[0].0))));
        }
        // A real minus sign always subtracts.
        if let (None | Some(Op::Plus), true, Some(x), Some(y)) = (r.sign, i == 0, a.maybe_clock(ms), b.maybe_clock(ms)) {
            subtracted(at, bt, x, y, notes);
        }
        return Ok(false);
    }
    if let (true, Some((x, y))) = (sure_b, both) {
        // 5:30 PM - 9:00 AM: the night until 9:00, or the hours since 9:00. 24:00 cannot
        // be a start, and a missing am or pm comes first; the calculation refuses both.
        let half_missing = a.has_half() && b.half_unknown() || b.has_half() && a.half_unknown();
        if y < x && x < DAY && !half_missing {
            if mode != Mode::Between {
                return Err(difference(r, i, x, y));
            }
            next_day(r, i, x, y, notes);
        }
        return Ok(true);
    }
    if sure_a && b.maybe_clock(false).is_some() {
        if mode == Mode::Between {
            if let Some((x, y)) = both.filter(|(x, y)| y < x) {
                next_day(r, i, x, y, notes);
            }
            return Ok(true);
        }
        let to = match b.clock() {
            Ok(y) if a.has_half() && b.half_unknown() => format!("\"{at} to {}\" or \"{at} to {}\"", show::clock_12(y % (DAY / 2) * 1000), show::clock_12((y % (DAY / 2) + DAY / 2) * 1000)),
            _ => format!("\"{at} to {bt}\""),
        };
        return Err(format!("\"{}\" can be a range or a subtraction. Write {to} for the time between them, or \"{at} - {}\" to go back in time.", r.pair(i), b.duration(ms).map_or(bt.clone(), |d| show::words(&d))));
    }
    if mode == Mode::Between {
        if a.maybe_clock(false).is_none() || b.maybe_clock(false).is_none() {
            return Ok(false);
        }
        if i == 0 || tight && !r.ops[i - 1].tight {
            if let Some((x, y)) = both.filter(|(x, y)| y < x) {
                next_day(r, i, x, y, notes);
            }
            return Ok(true);
        }
        return Err(format!("\"{}\" can be a range or a subtraction here. Write \"{at} to {bt}\" for a range, or a duration with units, such as \"30 min\", to subtract it.", r.pair(i)));
    }
    let (Some(x), y) = (a.maybe_clock(ms), b.maybe_clock(ms)) else { return Ok(false) };
    let Some(y) = y else {
        if tight && b.is_colon() && i == 0 {
            return Err(format!("\"{}\" looks like a range, but {bt} is not a clock time (0:00 to 23:59). To subtract, put spaces around the \"-\".", r.pair(i)));
        }
        return Ok(false);
    };
    let inside = i > 0 && (!tight || r.ops[i - 1].tight);
    if inside && !day_pair {
        // 9:00 - 12:30 + 17:30 - 13:00
        if clocks && r.ops[i - 1].op == Op::Plus {
            subtracted(at, bt, x, y, notes);
        }
        return Ok(false);
    }
    if x == DAY {
        return Ok(false);
    }
    // -1:30-2:45
    if matches!(r.sign, Some(Op::Hyphen | Op::Minus)) && i == 0 && !r.listed {
        if tight && y > x {
            return Err(format!("\"-{}\" can subtract a range or two times. Write \"-{at} to {bt}\" for a range, or \"-{at} - {bt}\" with spaces to subtract both.", r.pair(i)));
        }
        return Ok(false);
    }
    if day_pair || tight && y > x {
        notes.add("range", format!("\"{}\" was read as the time from {at} to {bt}. To subtract {bt} instead, use the mode durations.", r.pair(i)));
        return Ok(true);
    }
    if tight || clocks {
        return Err(format!("\"{}\" can be a range or a subtraction. For the time between clock times, write {}. To subtract, write \"{at} - {}\" ({}).", r.pair(i), as_range(at, bt, x, y), show::words(&crate::int(y)), show::hms(&crate::int(x - y))));
    }
    subtracted(at, bt, x, y, notes);
    Ok(false)
}

/// Two clock times with a "-" between them and the later one first
fn difference(r: &Row, i: usize, x: i64, y: i64) -> String {
    let (a, b) = (&r.values[i], &r.values[i + 1]);
    let (at, bt) = (&a.text, &b.text);
    let length = |from: i64, to: i64| show::hms(&crate::int((to - from).rem_euclid(DAY)));
    if y >= x {
        return format!("clock times cannot be subtracted from each other. For the time between them, write \"{at} to {bt}\" ({}).", length(x, y));
    }
    let range = if a.half_unknown() && b.half_unknown() { as_range(at, bt, x, y) } else { format!("\"{at} to {bt}\" ({}) if {bt} is on the next day", length(x, y)) };
    format!("\"{}\" can be a range or a subtraction. Write {range}, or \"{bt} to {at}\" ({}) if {bt} is the start.", r.pair(i), length(y, x))
}

/// For the mode between, where an earlier end is always on the next day
fn next_day(r: &Row, i: usize, x: i64, y: i64, notes: &mut Notes) {
    let (at, bt) = (&r.values[i].text, &r.values[i + 1].text);
    notes.add("range", format!("\"{}\" was read as the time from {at} to {bt} the next day. If {bt} is the start, write \"{bt} to {at}\" ({}).", r.pair(i), show::hms(&crate::int(x - y))));
}

/// The same two times written as a range that is accepted, with its length
pub fn as_range(a: &str, b: &str, x: i64, y: i64) -> String {
    let hour = |s: i64| (3600..13 * 3600).contains(&s);
    let length = |y: i64| show::hms(&crate::int((y - x).rem_euclid(DAY)));
    if y < x && hour(x) && hour(y) {
        let afternoon = y % (DAY / 2) + DAY / 2;
        return format!("\"{a} to {}\" ({}) or \"{} to {}\" ({})", show::clock(afternoon * 1000), length(afternoon), show::clock_12(x * 1000), show::clock_12(y * 1000), length(y));
    }
    if y == DAY {
        return format!("\"{a} to {b}\" ({})", show::hms(&crate::int(y - x)));
    }
    format!("\"{a} to {b}\" ({})", length(y))
}

/// No note for 7:45 - 0:30, which nobody means as clock times.
fn subtracted(a: &str, b: &str, x: i64, y: i64, notes: &mut Notes) {
    if x < DAY && (y > x || x >= DAY / 2 || y >= 3600) {
        notes.add("subtraction", format!("{b} was subtracted from {a}. If they are clock times, write {}.", as_range(a, b, x, y)));
    }
}
