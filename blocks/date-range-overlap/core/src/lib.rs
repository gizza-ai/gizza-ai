//! Compares date or date-time ranges: which ones overlap, the shared time, the gaps and the
//! merged ranges.
//!
//! Every range becomes a stretch of time. A whole date as the end reaches to the end of that
//! day if the end counts, and to its beginning if not. An end time that counts adds that one
//! moment, which has no length. So two ranges overlap exactly when the later start comes
//! before the earlier end.

mod parse;
#[cfg(test)]
mod tests;

use parse::{Entry, Moment, DAY, SECOND};
use serde::Serialize;
use std::collections::HashMap;

pub const MAX_RANGES: usize = 200;
pub const MAX_CHARS: usize = 50_000;
pub const MAX_NAME_CHARS: usize = 100;
/// Overlapping pairs in the result. They are all counted.
pub const MAX_PAIRS: usize = 500;
pub const MIN_YEAR: i32 = 1583;
pub const MAX_YEAR: i32 = 9999;

#[derive(Default)]
pub struct Input<'a> {
    pub ranges: &'a str,
    /// auto, included or excluded.
    pub end: &'a str,
    /// auto, day_first or month_first.
    pub date_order: &'a str,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DateOrder {
    Auto,
    DayFirst,
    MonthFirst,
}

impl DateOrder {
    fn name(self) -> &'static str {
        match self {
            DateOrder::Auto => "auto",
            DateOrder::DayFirst => "day_first",
            DateOrder::MonthFirst => "month_first",
        }
    }
}

/// Which ends count.
#[derive(Clone, Copy, PartialEq)]
struct Ends {
    dates: bool,
    times: bool,
}

const AUTO: Ends = Ends { dates: true, times: false };
const INCLUDED: Ends = Ends { dates: true, times: true };
const EXCLUDED: Ends = Ends { dates: false, times: false };

#[derive(Clone, Copy, Debug)]
struct Point {
    /// Nanoseconds since 1970, in UTC if the input has offsets.
    t: i128,
    /// It is the edge of a whole day in the input.
    date: bool,
    /// Only for ends: the moment itself counts.
    closed: bool,
}

impl Point {
    /// Starts are even; an end that counts is a little later than one that does not.
    fn key(self) -> i128 {
        self.t * 2 + i128::from(self.closed)
    }
}

#[derive(Clone, Copy, Debug)]
struct Span {
    lo: Point,
    hi: Point,
}

impl Span {
    fn shared(self, other: Span) -> Option<Span> {
        // At the same moment, prefer a whole date, which is shown without a time.
        let lo = if (other.lo.key(), !other.lo.date) > (self.lo.key(), !self.lo.date) { other.lo } else { self.lo };
        let hi = if (other.hi.key(), !other.hi.date) < (self.hi.key(), !self.hi.date) { other.hi } else { self.hi };
        (lo.key() < hi.key()).then_some(Span { lo, hi })
    }
}

/// How times are shown.
#[derive(Clone, Copy)]
struct Show {
    ends: Ends,
    /// Minutes, if the input has UTC offsets.
    offset: Option<i32>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(untagged)]
pub enum Number {
    Whole(i64),
    Part(f64),
}

/// A stretch of time as shown to people.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Window {
    pub start: String,
    /// The last day that counts, or the day or time up to which it goes: see `reading`.
    pub end: String,
    pub length: String,
    /// For whole dates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    /// For times.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<Number>,
}

impl Window {
    fn to(&self) -> String {
        if self.start == self.end {
            return plain(&self.start);
        }
        format!("{} to {}", plain(&self.start), plain(&self.end))
    }
    fn is_moment(&self) -> bool {
        self.seconds == Some(Number::Whole(0))
    }
    fn full(&self) -> String {
        if self.is_moment() {
            return format!("only the moment {}", plain(&self.start));
        }
        format!("{} ({})", self.to(), self.length)
    }
}

/// `2026-01-05T09:00:00+01:00` as `2026-01-05 09:00+01:00`.
fn plain(iso: &str) -> String {
    let Some((date, time)) = iso.split_once('T') else { return iso.to_string() };
    let time = match (time.get(..5), time.get(5..)) {
        (Some(hm), Some(rest)) => match rest.strip_prefix(":00") {
            Some(rest) if !rest.starts_with('.') => format!("{hm}{rest}"),
            _ => time.to_string(),
        },
        _ => time.to_string(),
    };
    format!("{date} {time}")
}

/// A total length.
#[derive(Serialize, Debug)]
pub struct Amount {
    pub length: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<Number>,
}

#[derive(Serialize, Debug)]
pub struct Range {
    pub name: String,
    #[serde(flatten)]
    pub window: Window,
}

#[derive(Serialize, Debug)]
pub struct Pair {
    pub a: String,
    pub b: String,
    /// Allen's name for how a lies relative to b.
    pub relation: &'static str,
    #[serde(flatten)]
    pub window: Window,
}

#[derive(Serialize, Debug)]
pub struct Outcome {
    /// The answer in a sentence or two.
    pub text: String,
    /// Whether any two ranges overlap.
    pub overlap: bool,
    /// Only for two ranges: Allen's name for how the first lies relative to the second.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relation: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relation_text: Option<String>,
    pub range_count: usize,
    pub pair_count: usize,
    pub overlapping_pair_count: usize,
    pub overlapping_pairs: Vec<Pair>,
    /// What all ranges have in common.
    pub shared_by_all: Option<Window>,
    pub merged: Vec<Window>,
    /// Length of the merged ranges together.
    pub covered: Amount,
    pub gaps: Vec<Window>,
    pub ranges: Vec<Range>,
    /// How dates, ends and UTC offsets were read.
    pub reading: String,
    pub notes: Vec<String>,
}

fn plural(n: i128, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

/// `1 day 2 hours`, with days of 24 hours.
fn duration(ns: i128) -> String {
    let mut parts = Vec::new();
    for (size, unit) in [(DAY, "day"), (3600 * SECOND, "hour"), (60 * SECOND, "minute")] {
        let n = ns / size % if unit == "day" { i128::MAX } else if unit == "hour" { 24 } else { 60 };
        if n > 0 {
            parts.push(plural(n, unit));
        }
    }
    let (s, fraction) = (ns / SECOND % 60, ns % SECOND);
    if fraction > 0 {
        parts.push(format!("{s}.{} seconds", format!("{fraction:09}").trim_end_matches('0')));
    } else if s > 0 || parts.is_empty() {
        parts.push(plural(s, "second"));
    }
    parts.join(" ")
}

fn seconds(ns: i128) -> Number {
    if ns % SECOND == 0 {
        return Number::Whole((ns / SECOND) as i64);
    }
    // From the decimal form, so that 0.3 stays 0.3.
    Number::Part(format!("{}.{:09}", ns / SECOND, ns % SECOND).parse().unwrap_or_default())
}

fn offset_name(minutes: i32) -> String {
    if minutes == 0 {
        return "Z".into();
    }
    let sign = if minutes < 0 { '-' } else { '+' };
    format!("{sign}{:02}:{:02}", minutes.abs() / 60, minutes.abs() % 60)
}

impl Show {
    fn local(self, t: i128) -> i128 {
        t + i128::from(self.offset.unwrap_or(0)) * 60 * SECOND
    }

    fn date(self, day: i128) -> String {
        let date = i32::try_from(day + 719_163).ok().and_then(chrono::NaiveDate::from_num_days_from_ce_opt);
        date.map(|d| d.format("%Y-%m-%d").to_string().trim_start_matches('+').to_string()).unwrap_or_default()
    }

    fn time(self, t: i128) -> String {
        let t = self.local(t);
        let ns = t.rem_euclid(DAY);
        let s = ns / SECOND;
        let mut out = format!("{}T{:02}:{:02}:{:02}", self.date(t.div_euclid(DAY)), s / 3600, s / 60 % 60, s % 60);
        if ns % SECOND > 0 {
            out.push('.');
            out.push_str(format!("{:09}", ns % SECOND).trim_end_matches('0'));
        }
        out + &self.offset.map(offset_name).unwrap_or_default()
    }

    fn window(self, span: Span) -> Window {
        let length = span.hi.t - span.lo.t;
        if span.lo.date && span.hi.date {
            let days = length / DAY;
            let last = self.local(span.hi.t).div_euclid(DAY) - i128::from(self.ends.dates);
            return Window {
                start: self.date(self.local(span.lo.t).div_euclid(DAY)),
                end: self.date(last),
                length: plural(days, "day"),
                days: Some(days as i64),
                seconds: None,
            };
        }
        Window {
            start: self.time(span.lo.t),
            end: self.time(span.hi.t),
            length: duration(length),
            days: None,
            seconds: Some(seconds(length)),
        }
    }
}

/// Allen's relation of a to b. Ends are compared as moments in time, so 1 to 5 January with the
/// end day counted meets 6 to 10 January.
fn relation(a: Span, b: Span) -> &'static str {
    use std::cmp::Ordering::{Equal, Greater, Less};
    let (starts, ends) = (a.lo.t.cmp(&b.lo.t), a.hi.t.cmp(&b.hi.t));
    match (starts, ends) {
        (Equal, Equal) => "equals",
        (Equal, Less) => "starts",
        (Equal, Greater) => "started_by",
        (Less, Equal) => "finished_by",
        (Greater, Equal) => "finishes",
        (Greater, Less) => "during",
        (Less, Greater) => "contains",
        (Less, Less) => match a.hi.t.cmp(&b.lo.t) {
            Less => "before",
            Equal => "meets",
            Greater => "overlaps",
        },
        (Greater, Greater) => match b.hi.t.cmp(&a.lo.t) {
            Less => "after",
            Equal => "met_by",
            Greater => "overlapped_by",
        },
    }
}

fn describe(relation: &str, a: &str, b: &str) -> String {
    match relation {
        "equals" => format!("{a} and {b} cover the same time"),
        "starts" => format!("{a} starts together with {b} and ends earlier"),
        "started_by" => format!("{a} starts together with {b} and ends later"),
        "finishes" => format!("{a} starts later than {b} and ends together with it"),
        "finished_by" => format!("{a} starts earlier than {b} and ends together with it"),
        "during" => format!("{a} lies inside {b}"),
        "contains" => format!("{b} lies inside {a}"),
        "before" => format!("{a} ends before {b} starts"),
        "after" => format!("{a} starts after {b} ends"),
        "meets" => format!("{b} starts right where {a} ends"),
        "met_by" => format!("{a} starts right where {b} ends"),
        "overlaps" => format!("{a} starts first and ends during {b}"),
        _ => format!("{b} starts first and ends during {a}"),
    }
}

fn choice<T: Copy>(name: &str, value: &str, options: &[(&str, T)]) -> Result<T, String> {
    let wanted = value.trim().to_lowercase().replace([' ', '-'], "_");
    let wanted = if wanted.is_empty() { "auto" } else { &wanted };
    options.iter().find(|(n, _)| *n == wanted).map(|(_, v)| *v).ok_or_else(|| {
        let all: Vec<&str> = options.iter().map(|(n, _)| *n).collect();
        format!("{name} must be one of {}, not {}.", all.join(", "), parse::quote(value))
    })
}

/// The offset in which results are shown, or `None` if the input has no offsets.
fn common_offset(list: &[Entry], notes: &mut Vec<String>) -> Result<Option<i32>, String> {
    let moments = || list.iter().flat_map(|e| [(e, e.start), (e, e.end)]);
    let mut offsets: Vec<i32> = moments().filter_map(|(_, m)| m.clock?.offset).collect();
    let Some(&first) = offsets.first() else { return Ok(None) };
    offsets.sort_unstable();
    offsets.dedup();
    if let Some((e, _)) = moments().find(|(_, m)| m.clock.is_some_and(|c| c.offset.is_none())) {
        return Err(format!("{}: this time has no UTC offset, but others have one, so they cannot be compared. Add an offset such as Z or +02:00 to every time, or to none.", e.label));
    }
    if let Some((e, _)) = moments().find(|(_, m)| m.clock.is_none()) {
        if offsets.len() > 1 {
            return Err(format!("{}: a whole date has no UTC offset, and the times have different ones, so it is not clear when that day starts. Write it as a time with an offset, such as 2026-01-05T00:00+02:00.", e.label));
        }
        notes.push(format!("Whole dates were read as days at the UTC offset of the times, {}.", if first == 0 { "Z (UTC)".into() } else { offset_name(first) }));
    }
    Ok(Some(first))
}

fn spans(list: &[Entry], ends: Ends, offset: Option<i32>) -> Vec<Span> {
    let start_of = |m: Moment| {
        let local = m.day * DAY + m.clock.map_or(0, |c| c.ns);
        local - i128::from(m.clock.and_then(|c| c.offset).or(offset).unwrap_or(0)) * 60 * SECOND
    };
    list.iter()
        .map(|e| {
            let (from, to) = (e.start.clock.is_none(), e.end.clock.is_none());
            let extra = if to && ends.dates { DAY } else { 0 };
            Span {
                lo: Point { t: start_of(e.start), date: from, closed: false },
                hi: Point { t: start_of(e.end) + extra, date: to, closed: !to && ends.times },
            }
        })
        .collect()
}

/// An end before the start, and ranges that cover nothing.
fn check_order(list: &[Entry], spans: &[Span], ends: Ends) -> Result<(), String> {
    // With whole dates, the end is before the start even if the last day would count.
    for (e, s) in list.iter().zip(spans) {
        let whole = s.hi.date;
        let end = if whole && ends.dates { s.hi.t - DAY } else { s.hi.t };
        let backwards = if whole && !s.lo.date { s.hi.t <= s.lo.t && e.end.day < e.start.day } else { end < s.lo.t };
        if backwards {
            return Err(format!("{}: the end is before the start. Swap them, or correct the date that is wrong.", e.label));
        }
        if s.lo.key() >= s.hi.key() {
            return Err(if whole {
                format!("{}: this range covers nothing, because the end day does not count. Write the day after the last one as the end, or set end to included.", e.label)
            } else {
                format!("{}: this range covers nothing, because it ends at the moment it starts. Correct it, or set end to included to treat it as a single moment.", e.label)
            });
        }
    }
    Ok(())
}

/// Names for the result: the given ones, or the position in the list.
fn names(list: &[Entry]) -> Vec<String> {
    let mut count: HashMap<String, usize> = HashMap::new();
    let mut all: Vec<String> = list.iter().enumerate().map(|(i, e)| if e.name.is_empty() { format!("Range {}", i + 1) } else { e.name.clone() }).collect();
    for name in &all {
        *count.entry(name.clone()).or_default() += 1;
    }
    for (i, name) in all.iter_mut().enumerate() {
        if count[name] > 1 {
            *name = format!("{name} (no. {})", i + 1);
        }
    }
    all
}

fn overlapping(spans: &[Span]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for (i, a) in spans.iter().enumerate() {
        for (j, b) in spans.iter().enumerate().skip(i + 1) {
            // Ranges that cover nothing under this rule overlap with nothing.
            if a.lo.key() < a.hi.key() && b.lo.key() < b.hi.key() && a.shared(*b).is_some() {
                pairs.push((i, j));
            }
        }
    }
    pairs
}

/// Says if the answer would be another one if the ends were read in another way.
fn other_rule(list: &[Entry], names: &[String], ends: Ends, offset: Option<i32>, pairs: &[(usize, usize)]) -> Option<String> {
    for (other, value) in [(EXCLUDED, "excluded"), (INCLUDED, "included")] {
        if other == ends {
            continue;
        }
        let would = overlapping(&spans(list, other, offset));
        // Both lists are sorted.
        let only_in = |x: &[(usize, usize)], y: &[(usize, usize)]| -> Vec<(usize, usize)> { x.iter().filter(|p| y.binary_search(p).is_err()).copied().collect() };
        for (changed, verb) in [(only_in(pairs, &would), "would not overlap"), (only_in(&would, pairs), "would overlap too")] {
            let Some(&(a, b)) = changed.first() else { continue };
            let more = match changed.len() - 1 {
                0 => String::new(),
                n => format!(", and the same goes for {} more", plural(n as i128, "pair")),
            };
            return Some(format!("This depends on how the end is read: with end set to {value}, {} and {} {verb}{more}.", names[a], names[b]));
        }
    }
    None
}

fn reading(list: &[Entry], ends: Ends, offset: Option<i32>) -> String {
    let moments = || list.iter().flat_map(|e| [e.start, e.end]);
    let mut out = Vec::new();
    if moments().any(|m| m.clock.is_none()) {
        out.push(if ends.dates {
            "Whole dates: the end day is included, so 5 to 7 January is 3 days."
        } else {
            "Whole dates: the end day is not included, like the check-out day of a hotel, so 5 to 7 January is 2 days (2 nights)."
        }.to_string());
    }
    if moments().any(|m| m.clock.is_some()) {
        out.push(if ends.times {
            "Times: the end time is included, so a range that ends at 10:00 and one that starts at 10:00 share that moment."
        } else {
            "Times: the end time is not included, so a range that ends at 10:00 and one that starts at 10:00 do not overlap."
        }.to_string());
        out.push(match offset {
            Some(o) => format!("Times were compared as real moments and are shown at UTC offset {}.", offset_name(o)),
            None => "Times have no UTC offset, so they were compared as written, all in one time zone and without clock changes.".into(),
        });
    }
    out.join(" ")
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    let ends = choice("end", input.end, &[("auto", AUTO), ("included", INCLUDED), ("excluded", EXCLUDED)])?;
    let order = choice("date_order", input.date_order, &[("auto", DateOrder::Auto), ("day_first", DateOrder::DayFirst), ("month_first", DateOrder::MonthFirst)])?;
    let mut notes = Vec::new();
    let list = parse::entries(input.ranges, order, &mut notes)?;
    if list.len() < 2 {
        return Err(format!("Enter at least two ranges, one per line, such as \"Anna, 2026-01-05, 2026-01-10\".{}", if list.len() == 1 { " There is only one." } else { "" }));
    }
    let offset = common_offset(&list, &mut notes)?;
    let spans_ = spans(&list, ends, offset);
    check_order(&list, &spans_, ends)?;
    let show = Show { ends, offset };
    let names = names(&list);

    let pairs = overlapping(&spans_);
    notes.extend(other_rule(&list, &names, ends, offset, &pairs));
    time_notes(&list, ends, &mut notes);
    let overlapping_pairs: Vec<Pair> = pairs
        .iter()
        .take(MAX_PAIRS)
        .filter_map(|&(i, j)| {
            Some(Pair {
                a: names[i].clone(),
                b: names[j].clone(),
                relation: relation(spans_[i], spans_[j]),
                window: show.window(spans_[i].shared(spans_[j])?),
            })
        })
        .collect();
    if pairs.len() > MAX_PAIRS {
        notes.push(format!("Only the first {MAX_PAIRS} of {} overlapping pairs are listed.", pairs.len()));
    }

    let shared = spans_.iter().skip(1).try_fold(spans_[0], |all, s| all.shared(*s));

    // Merged ranges: joined if they overlap or if one starts right where the other ends.
    let mut sorted = spans_.clone();
    sorted.sort_by_key(|s| (s.lo.key(), !s.lo.date));
    let mut merged: Vec<Span> = Vec::new();
    for s in sorted {
        match merged.last_mut() {
            Some(last) if s.lo.key() <= last.hi.key() => {
                if (s.hi.key(), s.hi.date) > (last.hi.key(), last.hi.date) {
                    last.hi = s.hi;
                }
            }
            _ => merged.push(s),
        }
    }
    let gaps: Vec<Window> = merged.windows(2).map(|w| show.window(Span { lo: w[0].hi, hi: w[1].lo })).collect();
    let covered: i128 = merged.iter().map(|s| s.hi.t - s.lo.t).sum();
    let all_dates = spans_.iter().all(|s| s.lo.date && s.hi.date);

    let two = (list.len() == 2).then(|| relation(spans_[0], spans_[1]));
    let mut outcome = Outcome {
        text: String::new(),
        overlap: !pairs.is_empty(),
        relation: two,
        relation_text: two.map(|r| describe(r, &names[0], &names[1]) + "."),
        range_count: list.len(),
        pair_count: list.len() * (list.len() - 1) / 2,
        overlapping_pair_count: pairs.len(),
        overlapping_pairs,
        shared_by_all: shared.map(|s| show.window(s)),
        merged: merged.iter().map(|s| show.window(*s)).collect(),
        covered: if all_dates {
            Amount { length: plural(covered / DAY, "day"), days: Some((covered / DAY) as i64), seconds: None }
        } else {
            Amount { length: duration(covered), days: None, seconds: Some(seconds(covered)) }
        },
        gaps,
        ranges: names.into_iter().zip(&spans_).map(|(name, s)| Range { name, window: show.window(*s) }).collect(),
        reading: reading(&list, ends, offset),
        notes,
    };
    outcome.text = outcome.sentence();
    Ok(outcome)
}

/// Midnight and 23:59 at the end of a range are often meant as the whole day.
fn time_notes(list: &[Entry], ends: Ends, notes: &mut Vec<String>) {
    let clocks: Vec<_> = list.iter().flat_map(|e| [e.start.clock, e.end.clock]).collect();
    if !ends.times && clocks.iter().all(|c| c.is_some_and(|c| c.ns == 0)) {
        notes.push("All times are 00:00, so the last day of each range is not covered. If whole days are meant, leave the times out.".into());
    }
    if let Some(e) = list.iter().find(|e| e.end.clock.is_some_and(|c| c.ns >= DAY - 60 * SECOND && c.ns < DAY)) {
        notes.push(format!("{}: a range that ends at 23:59 stops just before midnight, which can leave a gap to the next day. Write 24:00 for the end of the day.", e.label));
    }
}

impl Outcome {
    fn sentence(&self) -> String {
        if let [a, b] = &self.ranges[..] {
            let (a, b) = (&a.name, &b.name);
            if let Some(w) = &self.shared_by_all {
                return if w.is_moment() {
                    format!("{a} and {b} touch: they share only the moment {}.", plain(&w.start))
                } else {
                    format!("Yes, {a} and {b} overlap for {}: {}.", w.length, w.to())
                };
            }
            return match self.gaps.first() {
                Some(g) => format!("No, {a} and {b} do not overlap. The gap between them is {}: {}.", g.length, g.to()),
                None => format!("No, {a} and {b} do not overlap, but there is no gap either: one starts right where the other ends."),
            };
        }
        let n = self.range_count;
        let Some(first) = self.overlapping_pairs.first() else {
            return format!("None of the {n} ranges overlap.");
        };
        let all = match &self.shared_by_all {
            Some(w) => format!(" All {n} ranges share {}.", w.full()),
            None => format!(" No time is shared by all {n} ranges."),
        };
        let pairs = self.overlapping_pair_count;
        if pairs == 1 {
            return format!("1 of {} pairs overlaps: {} and {} share {}.{all}", self.pair_count, first.a, first.b, first.window.full());
        }
        format!("{pairs} of {} pairs overlap.{all}", self.pair_count)
    }

    /// The result as text for the page.
    pub fn report(&self) -> String {
        let mut out = vec![self.text.clone()];
        let mut block = |title: String, lines: Vec<String>| {
            if !lines.is_empty() {
                out.push(format!("{title}\n{}", lines.join("\n")));
            }
        };
        if let Some(text) = &self.relation_text {
            let name = self.relation.unwrap_or_default().replace('_', " ");
            block("Relation".into(), vec![format!("{text} (Allen's interval relation: {name})")]);
        } else {
            let pair = |p: &Pair| format!("{} and {}: {}", p.a, p.b, p.window.full());
            block("Overlapping pairs".into(), self.overlapping_pairs.iter().map(pair).collect());
        }
        block("Ranges".into(), self.ranges.iter().map(|r| format!("{}: {}", r.name, r.window.full())).collect());
        let covered = if self.merged.len() > 1 { format!(", {} in total", self.covered.length) } else { String::new() };
        block(format!("Merged{covered}"), self.merged.iter().map(Window::full).collect());
        block("Gaps".into(), self.gaps.iter().map(Window::full).collect());
        block("How it was read".into(), vec![self.reading.clone()]);
        block("Notes".into(), self.notes.clone());
        out.join("\n\n")
    }
}
