//! Works out the rows: × and ÷ first, then + and −, then the sum of all rows.
use crate::lex::Op;
use crate::rows::{as_range, find_ranges, read, Row};
use crate::value::{point_note, too_large, Shape, Value, DAY, MAX_SECONDS};
use crate::{int, show, Format, Mode, Notes, MAX_CHARS, Q};
use num_traits::{Signed, Zero};

/// One added or subtracted part, with how it was read
#[derive(Clone, Debug)]
pub struct Item {
    pub sign: char,
    pub input: String,
    pub read_as: String,
    /// With its sign. Nothing for the clock time at the start.
    pub seconds: Option<Q>,
}

#[derive(Clone, Debug)]
pub enum Outcome {
    /// `between` if it is one range and nothing else
    Duration { seconds: Q, between: bool },
    /// Milliseconds after midnight, whole days moved, and the duration that was added
    Clock { time: i64, days: i64, added: Q },
}

#[derive(Clone, Debug)]
pub struct Answer {
    pub outcome: Outcome,
    pub items: Vec<Item>,
    pub notes: Vec<String>,
}

pub fn calculate(text: &str, mode: Mode, format: Format) -> Result<Answer, String> {
    answer(text, mode, format).map_err(|e| format!("expression: {e}"))
}

fn answer(text: &str, mode: Mode, format: Format) -> Result<Answer, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("the text is longer than {MAX_CHARS} characters. Calculate it in parts."));
    }
    let mut notes = Notes::default();
    let mut rows = read(text, &mut notes)?;
    if rows.is_empty() {
        return Err("there is nothing to calculate. Write for example 1:30 + 2:45, 9:15 PM to 6:40 AM, or 22:30 + 3 h 45 min.".into());
    }
    find_ranges(&mut rows, mode, format, &mut notes)?;
    for r in rows.iter().filter(|_| mode == Mode::Auto) {
        points_as_range(r)?;
    }
    let ms = format == Format::MinutesSeconds;
    let one = rows.len() == 1;
    let first = &rows[0];
    let shift = match mode {
        Mode::Clock => {
            if !one {
                return Err("the mode clock takes one clock time with durations on one line, such as 22:30 + 3 h 45 min.".into());
            }
            true
        }
        Mode::Auto => one && (later_clock(first).is_some() || clock_shift(first, ms)),
        _ => false,
    };
    if shift {
        return clock_answer(&rows[0], mode, format, notes);
    }
    let mut items = Vec::new();
    let mut sums = Vec::new();
    let ranges = rows.iter().flat_map(|r| &r.ops).any(|o| o.range);
    for r in &rows {
        let place = |e: String| if rows[rows.len() - 1].line != rows[0].line { format!("line {}: {e}", r.line) } else { e };
        if mode == Mode::Between && !r.ops.iter().any(|o| o.range) && (!ranges || !r.values[0].has_units() && r.sign.is_none()) {
            return Err(place(format!("the mode between needs a start and an end, such as 9:00 to 17:30. \"{}\" is not a range.", shorten(&r.values[0].text))));
        }
        sums.push(sum(r, None, format, &mut items, &mut notes).map_err(place)?);
    }
    let total = add(&sums);
    if total.abs() > int(MAX_SECONDS) {
        return Err(too_large());
    }
    let between = one && rows[0].values.len() == 2 && rows[0].ops[0].range && rows[0].sign.is_none();
    let outside = total.is_negative() || total >= int(DAY);
    if let (Mode::Auto, true, true, [a, _], None, false) = (mode, one, outside, &rows[0].values[..], rows[0].sign, between || notes.has("subtraction")) {
        let plus_minus = matches!(rows[0].ops[0].op, Op::Plus | Op::Hyphen | Op::Minus);
        if let (true, true, Some(_)) = (plus_minus, a.is_colon(), a.maybe_clock(ms).filter(|&s| s < DAY)) {
            let (time, days) = show::split_days(show::milliseconds(&total));
            notes.add("clock", format!("{} was read as a duration. If it is a clock time, the answer is {} {}: use the mode clock.", a.text, show::clock(time), show::day(days)));
        }
    }
    rounding(&total, &mut notes);
    Ok(Answer { outcome: Outcome::Duration { seconds: total, between }, items, notes: notes.list() })
}

fn shorten(text: &str) -> String {
    gizza_ai_number_text::shorten(text, 30)
}

fn rounding(seconds: &Q, notes: &mut Notes) {
    if show::is_rounded(seconds) {
        notes.add("rounded", "The result is not a whole number of thousandths of a second, so it is rounded to 0.001 s.".into());
    }
}

/// `9:15 PM + 1:30` is surely a clock time. `22:30 + 3 h 45 min` most likely is one, as the
/// first is noon or later and the others are written in another way.
fn clock_shift(r: &Row, ms: bool) -> bool {
    let plus_minus = r.ops.first().is_some_and(|o| matches!(o.op, Op::Plus | Op::Hyphen | Op::Minus) && !o.range);
    if !plus_minus || r.sign.is_some() {
        return false;
    }
    let a = &r.values[0];
    if a.surely_clock() {
        return true;
    }
    let afternoon = a.is_colon() && a.maybe_clock(ms).is_some_and(|s| (DAY / 2..DAY).contains(&s));
    let others = r.values[1..].iter().all(|v| v.has_units() || matches!(v.shape, Shape::Number { .. }));
    afternoon && others && r.ops.iter().all(|o| !o.range)
}

/// `2 h + 9 PM` is the same as `9 PM + 2 h`: a clock time that is added to durations. Only
/// with am, pm, noon or midnight, as in `7:45 + 0830` the last can be a duration.
fn later_clock(r: &Row) -> Option<usize> {
    let clocks: Vec<usize> = (0..r.values.len()).filter(|&i| r.values[i].has_half()).collect();
    let &[i] = &clocks[..] else { return None };
    let before = i > 0 && r.ops[i - 1].op == Op::Plus;
    let after = r.ops.get(i).is_none_or(|o| !o.range && !matches!(o.op, Op::Times | Op::Divide));
    (before && after && !r.values[0].surely_clock()).then_some(i)
}

fn clock_answer(r: &Row, mode: Mode, format: Format, mut notes: Notes) -> Result<Answer, String> {
    let position = later_clock(r).unwrap_or(0);
    let a = &r.values[position];
    if position == 0 && r.sign.is_some() {
        return Err("a clock time cannot have a sign in front. Write it first, such as 22:30 + 3 h 45 min.".into());
    }
    if r.ops.is_empty() {
        return Err(format!("there is only one clock time. Add or subtract a duration, such as {} + 3 h 45 min.", shorten(&a.text)));
    }
    if position == 0 && matches!(r.ops[0].op, Op::Times | Op::Divide) {
        return Err("a clock time cannot be multiplied or divided. Choose the mode durations if the first value is a duration.".into());
    }
    let start = clock_value(a, &mut notes)?;
    let item = Item { sign: '+', input: a.text.clone(), read_as: format!("clock time {} ({})", show::clock(start * 1000), show::clock_12(start * 1000)), seconds: None };
    let mut items = Vec::new();
    let added = sum(r, Some((position, item)), format, &mut items, &mut notes)?;
    if mode == Mode::Auto && a.is_colon() {
        notes.add("clock", format!("{} was read as a clock time. As a duration, the result is {}: use the mode durations.", a.text, show::hms(&(int(start) + &added))));
    }
    rounding(&added, &mut notes);
    let (time, days) = show::split_days(start * 1000 + show::milliseconds(&added));
    Ok(Answer { outcome: Outcome::Clock { time, days, added }, items, notes: notes.list() })
}

/// A start or a single clock time, so not 24:00
fn clock_value(v: &Value, notes: &mut Notes) -> Result<i64, String> {
    let s = v.clock()?;
    if s == DAY {
        return Err(format!("\"{}\" can only be the end of a range. Write 0:00 for midnight at the start of a day.", v.text));
    }
    digits_note(v, s, notes);
    Ok(s)
}

fn digits_note(v: &Value, s: i64, notes: &mut Notes) {
    if v.four_digits().is_some() {
        notes.add("digits", format!("{} was read as the clock time {}.", v.text, show::clock(s * 1000)));
    }
}

/// The time from one clock time to the next, and how it was read
fn between(a: &Value, b: &Value, notes: &mut Notes) -> Result<(Q, String), String> {
    let (at, bt) = (&a.text, &b.text);
    if let (Some(x), Some(y)) = (a.loose_clock(), b.loose_clock()) {
        unclear_clock(a, b, x, y)?;
    }
    let start = clock_value(a, notes)?;
    let end = b.clock()?;
    digits_note(b, end, notes);
    let length = if end >= start { end - start } else { end - start + DAY };
    if end < start && a.half_unknown() && b.half_unknown() {
        let afternoon = end % (DAY / 2) + DAY / 2;
        let other = (afternoon - start).rem_euclid(DAY);
        return Err(format!("the end {bt} is earlier than the start {at}. Write \"{at} to {}\" if the end is in the afternoon ({}), or \"{} to {}\" if it is the next morning ({}).",
            show::clock(afternoon * 1000), show::hms(&int(other)), show::clock_12(start * 1000), show::clock_12(end * 1000), show::hms(&int(length))));
    }
    if end == start {
        notes.add("equal", format!("{at} and {bt} are the same time, so the time between them is 0. If the end is one day later, it is 24 hours."));
    }
    let next = if end < start { " the next day" } else { "" };
    Ok((int(length), format!("{} to {}{next}", show::clock(start * 1000), show::clock(end * 1000))))
}

/// `9.00-17.30`: as decimal hours the result would be negative, so clock times are meant
fn points_as_range(r: &Row) -> Result<(), String> {
    let ([a, b], [op]) = (&r.values[..], &r.ops[..]) else { return Ok(()) };
    let points = |v: &Value| matches!(v.shape, Shape::Number { .. }) && v.text.split_once('.').is_some_and(|(_, m)| m.len() == 2);
    if op.op != Op::Hyphen || op.range || r.sign.is_some() || !points(a) || !points(b) {
        return Ok(());
    }
    match (a.loose_clock(), b.loose_clock()) {
        (Some(x), Some(y)) if x < y => Err(format!("\"{}-{}\" can be the time between two clock times or a subtraction of decimal hours. Write {}, or choose the mode durations to subtract.",
            a.text, b.text, as_range(&show::clock(x * 1000), &show::clock(y * 1000), x, y))),
        _ => Ok(()),
    }
}

/// `9:00 to 5 PM`, `9 to 17` and `9.00 to 17.30`: refused, with what to write instead
fn unclear_clock(a: &Value, b: &Value, x: i64, y: i64) -> Result<(), String> {
    let (at, bt) = (&a.text, &b.text);
    let twelve = |s: i64| (3600..13 * 3600).contains(&s);
    let length = |from: i64, to: i64| show::hms(&int((to - from).rem_euclid(DAY)));
    let halves = |s: i64| [s % (DAY / 2), s % (DAY / 2) + DAY / 2];
    let both = |other: &Value, one: &Value, [am, pm]: [String; 2]| Err(format!("\"{}\" has no am or pm, but \"{}\" has. Write {am} or {pm}.", other.text, one.text));
    if a.has_half() && !b.has_half() && twelve(y) {
        return both(b, a, halves(y).map(|y| format!("\"{at} to {}\" ({})", show::clock_12(y * 1000), length(x, y))));
    }
    if b.has_half() && !a.has_half() && twelve(x) {
        return both(a, b, halves(x).map(|x| format!("\"{} to {bt}\" ({})", show::clock_12(x * 1000), length(x, y))));
    }
    let Some(unclear) = [a, b].into_iter().find(|v| v.clock().is_err()).filter(|_| x < DAY) else { return Ok(()) };
    let write = |v: &Value, s: i64| if v.clock().is_ok() { v.text.clone() } else { show::clock(s * 1000) };
    Err(format!("\"{}\" is not a clear clock time. Write {}.", unclear.text, as_range(&write(a, x), &write(b, y), x, y)))
}

/// Adds in halves, so that few additions have to handle the long denominators.
fn add(parts: &[Q]) -> Q {
    match parts {
        [] => Q::zero(),
        [one] => one.clone(),
        _ => {
            let (a, b) = parts.split_at(parts.len() / 2);
            add(a) + add(b)
        }
    }
}

enum Element {
    Number(Q, String),
    Duration(Q, String),
}

/// The sum of a row, without the clock time that the durations are added to. Adds one item for each part between + and −.
fn sum(r: &Row, mut clock: Option<(usize, Item)>, format: Format, items: &mut Vec<Item>, notes: &mut Notes) -> Result<Q, String> {
    let mut parts = Vec::new();
    let mut i = 0;
    let (mut plus_minus, mut times) = (clock.is_some(), false);
    while i < r.values.len() {
        if let Some((_, item)) = clock.take_if(|c| c.0 == i) {
            items.push(item);
            i += 1;
            continue;
        }
        let sign = if i == 0 { r.sign } else { Some(r.ops[i - 1].op) };
        let negative = matches!(sign, Some(Op::Hyphen | Op::Minus));
        plus_minus |= i > 0;
        // To the next + or −
        let begin = i;
        let mut elements = Vec::new();
        loop {
            let op = (i > begin).then(|| r.ops[i - 1].op);
            let range = r.ops.get(i).is_some_and(|o| o.range);
            let element = if range {
                let (q, text) = between(&r.values[i], &r.values[i + 1], notes)?;
                i += 1;
                Element::Duration(q.clone(), format!("{text} = {}", show::words(&q)))
            } else if let (Shape::Number { value, .. }, true) = (&r.values[i].shape, op.is_some() || r.ops.get(i).is_some_and(|o| matches!(o.op, Op::Times | Op::Divide))) {
                factor_note(&r.values[i], notes);
                Element::Number(value.clone(), r.values[i].text.clone())
            } else {
                let q = duration(&r.values[i], format, notes)?;
                Element::Duration(q.clone(), show::words(&q))
            };
            elements.push((op, element, r.values[i].text.as_str()));
            i += 1;
            if !r.ops.get(i - 1).is_some_and(|o| matches!(o.op, Op::Times | Op::Divide)) {
                break;
            }
        }
        times |= elements.len() > 1;
        let (q, read_as) = product(elements)?;
        let input = r.source[r.values[begin].start..r.values[i - 1].end].to_string();
        let q = if negative { -q } else { q };
        items.push(Item { sign: if negative { '-' } else { '+' }, input, read_as, seconds: Some(q.clone()) });
        parts.push(q);
    }
    let total = add(&parts);
    if plus_minus && times {
        notes.add("order", "× and ÷ were calculated before + and −.".into());
    }
    if total.abs() > int(MAX_SECONDS) {
        return Err(too_large());
    }
    Ok(total)
}

fn product(elements: Vec<(Option<Op>, Element, &str)>) -> Result<(Q, String), String> {
    if let [(_, Element::Duration(q, text), _)] = &elements[..] {
        return Ok((q.clone(), text.clone()));
    }
    let durations: Vec<&str> = elements.iter().filter(|e| matches!(e.1, Element::Duration(..))).map(|e| e.2).collect();
    match durations[..] {
        [_] => {}
        [] => return Err(format!("\"{}\" has no unit, so there is no time to multiply or divide. Write \"{} h × 3\" or \"{} min × 3\".", elements[0].2, elements[0].2, elements[0].2)),
        _ => return Err(format!("\"{}\" and \"{}\" are both times. A time can only be multiplied or divided by a plain number, such as 2:30 × 3.", durations[0], durations[1])),
    }
    let mut total = int(1);
    let mut reading = String::new();
    for (op, element, text) in elements {
        let (Element::Number(q, words) | Element::Duration(q, words)) = &element;
        let words = if words.contains('=') { format!("({words})") } else { words.clone() };
        match op {
            Some(Op::Divide) => {
                if matches!(element, Element::Duration(..)) {
                    return Err(format!("a number cannot be divided by the time \"{text}\". Write the time first, such as 7:30 ÷ 3."));
                }
                if q.is_zero() {
                    return Err("division by zero is not possible. Divide by another number.".into());
                }
                total /= q;
                reading += &format!(" ÷ {words}");
            }
            Some(_) => {
                total *= q;
                reading += &format!(" × {words}");
            }
            None => {
                total *= q;
                reading = words;
            }
        }
    }
    if total > int(MAX_SECONDS) {
        return Err(too_large());
    }
    reading += &format!(" = {}", show::words(&total));
    Ok((total, reading))
}

fn factor_note(v: &Value, notes: &mut Notes) {
    if let Shape::Number { thousands: Some(n), .. } = &v.shape {
        notes.add("number", point_note(&v.text, n));
    }
}

fn duration(v: &Value, format: Format, notes: &mut Notes) -> Result<Q, String> {
    let q = v.duration(format == Format::MinutesSeconds)?;
    let text = &v.text;
    if v.two_parts() {
        notes.add("colon", match format {
            Format::HoursMinutes => "Durations with one colon were read as hours and minutes (h:mm): 1:30 is 1 h 30 min. For minutes and seconds, set the colon format (colon_format) to mm:ss.".into(),
            Format::MinutesSeconds => "Durations with one colon were read as minutes and seconds (mm:ss): 1:30 is 1 min 30 s. For hours and minutes, set the colon format (colon_format) to h:mm.".into(),
        });
    }
    let hours = match &v.shape {
        Shape::Number { .. } => Some(text.as_str()),
        Shape::Units { hours_only, .. } => hours_only.as_deref(),
        _ => None,
    };
    if let Some(hours) = hours {
        let (whole, decimals) = hours.split_once('.').unwrap_or((hours, ""));
        let whole = if whole.is_empty() { "0" } else { whole };
        let bare = matches!(v.shape, Shape::Number { .. });
        let like_minutes = decimals.len() == 2 && decimals < "60";
        if bare || like_minutes {
            let instead = if like_minutes { format!(", not {whole}:{decimals}. For {whole} h {decimals} min, write {whole}:{decimals}") } else { String::new() };
            notes.add("decimal", format!("{text} was read as decimal hours: {}{instead}.", show::words(&q)));
        }
        if hours.len() == 4 && decimals.is_empty() && !bare && hours.parse::<i64>().is_ok_and(|n| n < 2400 && n % 100 < 60) {
            notes.add("military", format!("{text} was read as a duration. For the clock time, write {}:{}.", &hours[..2], &hours[2..]));
        }
    }
    match &v.shape {
        Shape::Number { thousands: Some(n), .. } => notes.add("number", point_note(text, &format!("{n} h"))),
        Shape::Units { note: Some(note), .. } => notes.add("number", note.clone()),
        _ => {}
    }
    if let Shape::Units { days: true, .. } = &v.shape {
        notes.add("days", "A day was counted as 24 hours and a week as 7 days, not as working time.".into());
    }
    Ok(q)
}

impl Answer {
    /// The result as text, for the page
    pub fn report(&self) -> String {
        let mut out = match &self.outcome {
            Outcome::Duration { seconds, .. } => {
                let days = show::day_words(seconds).map(|d| format!(" = {d}")).unwrap_or_default();
                format!("Result: {} ({}{days})\n\nDecimal hours: {}\nTotal minutes: {}\nTotal seconds: {}\n",
                    show::hms(seconds), show::words(seconds), show::short(&(seconds / int(3600))), show::short(&(seconds / int(60))), show::decimal(seconds, 3))
            }
            Outcome::Clock { time, days, added } => format!("Result: {} ({}), {}\n\n{}: {} ({})\n", show::clock(*time), show::clock_12(*time), show::day(*days),
                if added.is_negative() { "Moved back" } else { "Moved forward" }, show::hms(&added.abs()), show::words(&added.abs())),
        };
        out += "\nHow it was read:\n";
        for (i, item) in self.items.iter().enumerate() {
            let sign = match (i, item.sign) {
                (0, '+') => "",
                (_, '+') => "+ ",
                _ => "- ",
            };
            out += &format!("{sign}{}: {}\n", item.input, item.read_as);
        }
        if !self.notes.is_empty() {
            out += "\nNotes:\n";
            for n in &self.notes {
                out += &format!("- {n}\n");
            }
        }
        out.truncate(out.trim_end().len());
        out
    }
}
