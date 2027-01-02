//! ISO 8601 durations: what they say, how long they are, and plain text turned into them.
use gizza_ai_number_text::shorten;
use serde::Serialize;

mod amount;
mod duration;
mod iso;
mod plain;
mod report;

pub use amount::{MAX_DECIMALS, MAX_WHOLE};
use duration::{iso as show_iso, Parts, Span, Written};

pub const MAX_TEXT: usize = 50_000;
pub const MAX_LINES: usize = 500;
pub const MAX_LINE: usize = 200;

const INTERVAL: &str = "This is an interval or a repeating interval (with a /), and only durations can be read here, such as P1DT12H. For the time between two dates use date-diff, and to add a duration to a date use date-add-subtract.";
const DATE: &str = "This looks like a date, and only durations can be read here, such as P1DT12H. For the time between two dates use date-diff, and to add a duration to a date use date-add-subtract.";

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub text: String,
    pub results: Vec<Item>,
    /// All lines added up. Null with one line, with an error, or if ISO 8601 cannot write it.
    pub sum: Option<Length>,
    /// Lines that could not be read.
    pub errors: usize,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Item {
    /// Counted from 1, with empty lines.
    pub line: usize,
    pub input: String,
    pub result: Option<Reading>,
    pub error: Option<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Reading {
    #[serde(flatten)]
    pub length: Length,
    /// The parts as written, in words.
    pub words: String,
    pub parts: Parts,
    #[serde(skip)]
    from_iso: bool,
}

#[derive(Debug, Serialize)]
pub struct Length {
    /// Carried over: PT36H is P1DT12H.
    pub iso: String,
    pub negative: bool,
    /// Null with years or months.
    pub total_seconds: Option<f64>,
    /// d:hh:mm:ss, null with years or months.
    pub clock: Option<String>,
    /// With years or months: the shortest and longest it can be. Null otherwise, and for a fraction of a month.
    pub shortest: Option<String>,
    pub longest: Option<String>,
    #[serde(skip)]
    span: Span,
    #[serde(skip)]
    carried: Written,
}

impl Length {
    fn new(span: Span) -> Option<Self> {
        let carried = span.carried()?;
        let range = span.range();
        let end = |s: Span| s.carried().map(|w| show_iso(&w));
        Some(Length {
            iso: show_iso(&carried),
            negative: span.months < 0 || span.seconds < 0,
            total_seconds: (span.months == 0).then(|| amount::float(span.seconds)),
            clock: span.clock(),
            shortest: range.and_then(|r| end(r.0)),
            longest: range.and_then(|r| end(r.1)),
            span,
            carried,
        })
    }
}

fn hidden(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Takes off quotes, one mark at the end, and the name of the field.
fn unwrap(line: &str) -> &str {
    let mut text = line.trim_matches(hidden);
    text = text.strip_suffix([',', ';', '.', '?']).unwrap_or(text).trim_end();
    text = text.get(..9).filter(|n| n.eq_ignore_ascii_case("duration:")).and_then(|_| text.get(9..)).unwrap_or(text).trim_start();
    for (open, close) in [('"', '"'), ('\'', '\''), ('`', '`'), ('\u{201c}', '\u{201d}'), ('\u{2018}', '\u{2019}')] {
        if let Some(inner) = text.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
            return inner.trim_matches(hidden);
        }
    }
    text
}

fn is_heading(text: &str) -> bool {
    ["duration", "durations", "duration:", "durations:"].iter().any(|h| text.eq_ignore_ascii_case(h))
}

fn read_line(line: &str, notes: &mut Vec<String>) -> Result<Reading, String> {
    if line.chars().count() > MAX_LINE {
        return Err(format!("This line is longer than {MAX_LINE} characters. Write one duration per line, such as PT1H30M."));
    }
    let mut text = unwrap(line);
    for word in ["approximately ", "approx. ", "approx ", "about ", "~"] {
        if let Some(rest) = text.get(..word.len()).filter(|t| t.eq_ignore_ascii_case(word)).and_then(|_| text.get(word.len()..)) {
            notes.push(format!("\"{}\" was left out: the result is for exactly this duration.", word.trim()));
            text = rest.trim_start();
            break;
        }
    }
    let shown = shorten(text, 60);
    let mut negative = false;
    let mut body = text;
    if let Some(rest) = text.strip_prefix(['-', '\u{2212}', '\u{2013}', '+']) {
        negative = !text.starts_with('+');
        if rest.starts_with(char::is_whitespace) {
            return Err(format!("\"{shown}\" has a sign with a space behind it. For a negative duration write it without the space, as in -PT1H. If it is a list mark, take it off."));
        }
        body = rest;
    }
    if body.is_empty() {
        return Err("There is no duration on this line. Write for example PT1H30M, 1h 30m or 5400.".into());
    }
    if body.contains('/') {
        // 2024-01-01/P1D and R5/PT1H, but not 1/2 hour.
        let interval = body.contains(['P', 'p']) || body.starts_with(['R', 'r']);
        return Err(if interval { INTERVAL.to_string() } else { format!("\"{shown}\" has a /, which cannot be read here. Write a fraction as a decimal number, such as 1.5 h. For the time between two dates use date-diff.") });
    }
    let from_iso = body.starts_with(['P', 'p']);
    let mut start = body.chars();
    if !from_iso && start.by_ref().take(4).filter(char::is_ascii_digit).count() == 4 && start.next() == Some('-') {
        return Err(DATE.into());
    }
    let written = if from_iso {
        let mut w = iso::read(body, notes)?;
        w.negative = negative;
        w
    } else {
        plain::read(body, negative, notes)?
    };
    if negative && written.parts.iter().any(|p| p.1 != 0) {
        notes.push("A minus in front is an extension (ISO 8601-2). ISO 8601-1 has no negative durations, and some programs refuse them.".into());
    } else if text.starts_with('+') && from_iso {
        notes.push("A plus in front is an extension (ISO 8601-2). Leave it out to be safe.".into());
    }
    let length = Length::new(written.span()).ok_or_else(|| format!("\"{shown}\" cannot be written as one ISO 8601 duration."))?;
    Ok(Reading { words: written.words(), parts: Parts::from(&written), length, from_iso })
}

pub fn calculate(text: &str) -> Result<Outcome, String> {
    if text.chars().count() > MAX_TEXT {
        return Err(format!("The text is longer than {MAX_TEXT} characters. Split it into smaller pieces."));
    }
    let mut lines: Vec<(usize, &str)> = text.lines().enumerate().map(|(i, l)| (i + 1, l.trim_matches(hidden))).filter(|(_, l)| !l.is_empty()).collect();
    let mut notes = Vec::new();
    if lines.len() > 1 && is_heading(lines[0].1) {
        notes.push(format!("The first line, \"{}\", was taken as a heading.", lines[0].1));
        lines.remove(0);
    }
    if lines.is_empty() {
        return Err("Enter a duration, such as PT1H30M, P1DT12H, 1h 30m, 1:30:00 or a number of seconds. One per line.".into());
    }
    if lines.len() > MAX_LINES {
        return Err(format!("There are {} durations, and at most {MAX_LINES} can be read at once. Split the list.", lines.len()));
    }
    let single = lines.len() == 1;
    let mut results = Vec::new();
    for (line, input) in lines {
        let mut notes = Vec::new();
        let (result, error) = match read_line(input, &mut notes) {
            Ok(r) => (Some(r), None),
            Err(e) if single => return Err(e),
            Err(e) => {
                notes.clear();
                (None, Some(e))
            }
        };
        results.push(Item { line, input: shorten(input, MAX_LINE), result, error, notes });
    }
    let readings: Vec<&Reading> = results.iter().filter_map(|r| r.result.as_ref()).collect();
    let errors = results.len() - readings.len();
    if readings.is_empty() {
        let first: Vec<String> = results.iter().take(5).filter_map(|r| r.error.as_ref().map(|e| format!("Line {}: {e}", r.line))).collect();
        let more = if errors > 5 { format!("\n{} more lines could not be read either.", errors - 5) } else { String::new() };
        return Err(format!("No line could be read.\n{}{more}", first.join("\n")));
    }
    let mut sum = None;
    if errors > 0 {
        let lines = if errors == 1 { "1 line".to_string() } else { format!("{errors} lines") };
        notes.push(format!("{lines} could not be read, so there is no sum."));
    } else if !single {
        let all = readings.iter().map(|r| r.length.span).fold(Span { months: 0, seconds: 0, weeks: true }, |a, b| Span {
            months: a.months + b.months,
            seconds: a.seconds + b.seconds,
            weeks: a.weeks && b.weeks,
        });
        sum = Length::new(all);
        if sum.is_none() {
            notes.push("There is no sum: months and days cannot be converted into each other, and here one ISO 8601 duration cannot hold both (they have different signs, or the months have a fraction).".into());
        }
    }
    // Any whole day, written or carried over from hours.
    let days = readings.iter().any(|r| r.length.span.seconds.abs() >= amount::DAY * amount::ONE || r.parts.days.is_some_and(|d| d != 0.0) || r.parts.weeks.is_some_and(|w| w != 0.0))
        || sum.as_ref().is_some_and(|s| s.span.seconds.abs() >= amount::DAY * amount::ONE);
    if days {
        notes.push("A day is counted as 24 hours here. On the day when clocks change it has 23 or 25 hours, and then P1D added to a local time is not the same as PT24H.".into());
    }
    let mut outcome = Outcome { text: String::new(), results, sum, errors, notes };
    outcome.text = report::text(&outcome);
    Ok(outcome)
}

#[cfg(test)]
mod tests;
