//! timesheet-calculator core — pure compute, shared by the chat skill block and
//! the web page. No wafer/wasm-bindgen deps.
//!
//! Parses a freeform work log of start–stop times tagged by project, then totals
//! hours per project and computes billable amounts. Each entry line looks like:
//!
//! ```text
//! [YYYY-MM-DD]  START-END  PROJECT  [notes...]
//! ```
//!
//! e.g. `9:00-12:30 Acme fixed login bug`, `2024-01-15 13:00-17:15 #Beta`,
//! `10pm-2am OnCall` (overnight — end < start rolls to the next day). Blank lines
//! and lines beginning with `#` or `//` are ignored as comments. When only one
//! side has am/pm, the other takes the reading that makes the entry 12 hours or
//! less (`1-5pm`, `9am-5`); `9-5` with neither is rejected as ambiguous.
//!
//! Durations can be rounded to a billing increment (6-minute / 0.1h is the legal
//! standard; 15-minute is common in payroll). A global hourly `rate` applies to
//! every entry, with optional per-project overrides via `rates`
//! (`Project=amount`, comma- or newline-separated). All arithmetic is
//! canonicalised through whole minutes so every surface is deterministic.

use serde::Serialize;
use std::collections::BTreeMap;

/// One parsed work-log entry after rounding + billing.
#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Entry {
    /// 1-based source line number.
    pub line: usize,
    /// Optional `YYYY-MM-DD` date prefix, if the line carried one.
    pub date: Option<String>,
    /// Start time, canonicalised to `HH:MM` (24-hour).
    pub start: String,
    /// End time, canonicalised to `HH:MM` (24-hour).
    pub end: String,
    /// Project/tag the entry was booked to.
    pub project: String,
    /// Billed duration in whole minutes (after any rounding).
    pub minutes: i64,
    /// Billed duration in decimal hours, rounded to 4 dp.
    pub hours: f64,
    /// Hourly rate applied to this entry.
    pub rate: f64,
    /// Billable amount for this entry, rounded to 2 dp.
    pub amount: f64,
    /// Free-text notes after the project token (empty if none).
    pub notes: String,
}

/// Per-project rollup.
#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct ProjectTotal {
    pub project: String,
    pub minutes: i64,
    pub hours: f64,
    pub rate: f64,
    pub amount: f64,
}

/// The full timesheet report returned from every surface.
#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Report {
    pub entries: Vec<Entry>,
    /// Projects sorted alphabetically by name.
    pub projects: Vec<ProjectTotal>,
    pub total_minutes: i64,
    pub total_hours: f64,
    pub total_amount: f64,
    pub currency: String,
    /// Rounding increment in minutes (0 = no rounding).
    pub round_minutes: i64,
    pub summary: String,
}

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}
fn round4(x: f64) -> f64 {
    (x * 10_000.0).round() / 10_000.0
}

/// `minutes` at an hourly `rate`, to the nearest cent (halves round up). The
/// tiny nudge undoes binary noise: 1 minute at 62.70 is exactly 1.045, so 1.05.
fn money(minutes: i64, rate: f64) -> f64 {
    let cents = minutes as f64 * rate * 100.0 / 60.0;
    (cents * (1.0 + 1e-15)).round() / 100.0
}

/// Shorten user text before echoing it back.
fn clip(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((i, _)) => format!("{}…", &s[..i]),
        None => s.to_string(),
    }
}

/// At most three items, then a count of the rest.
fn short_list(items: &[String]) -> String {
    let shown = items[..items.len().min(3)].join(", ");
    match items.len() {
        n if n > 3 => format!("{shown} and {} more", n - 3),
        _ => shown,
    }
}

/// One clock time as written.
#[derive(Clone, Copy)]
struct Clock {
    hour: i64,
    minute: i64,
    /// `Some(true)` = pm, `Some(false)` = am, `None` = not written.
    pm: Option<bool>,
}

impl Clock {
    /// Split `HH:MM` or a bare hour, plus an optional `am`/`pm`/`a`/`p` suffix,
    /// into its parts. `None` when it is not shaped like a time.
    fn read(tok: &str) -> Option<Clock> {
        let t = tok.to_ascii_lowercase();
        let (body, pm) = if let Some(b) = t.strip_suffix("am").or_else(|| t.strip_suffix('a')) {
            (b, Some(false))
        } else if let Some(b) = t.strip_suffix("pm").or_else(|| t.strip_suffix('p')) {
            (b, Some(true))
        } else {
            (t.as_str(), None)
        };
        let number = |s: &str| -> Option<i64> {
            let ok = (1..=2).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
            ok.then(|| s.parse().ok()).flatten()
        };
        let (hour, minute) = match body.split_once(':') {
            Some((h, m)) => (number(h)?, number(m)?),
            None => (number(body)?, 0),
        };
        Some(Clock { hour, minute, pm })
    }

    /// Why this is not a real time of day, if it is not.
    fn problem(self) -> Option<&'static str> {
        if self.minute > 59 {
            Some("minutes must be 0-59")
        } else if self.pm.is_some() && !(1..=12).contains(&self.hour) {
            Some("12-hour hour must be 1-12")
        } else if self.hour == 24 {
            Some("hour must be 0-23; write midnight as 0:00")
        } else if self.hour > 23 {
            Some("hour must be 0-23")
        } else {
            None
        }
    }

    /// No am/pm, and an hour that a 12-hour clock also has.
    fn bare_12h(self) -> bool {
        self.pm.is_none() && (1..=12).contains(&self.hour)
    }

    /// Minutes since midnight. Without am/pm the hour is a 24-hour one.
    fn minutes(self) -> i64 {
        let hour = match self.pm {
            Some(pm) => self.hour % 12 + if pm { 12 } else { 0 },
            None => self.hour,
        };
        hour * 60 + self.minute
    }
}

/// Parse one clock time: `HH:MM` / `H:MM` 24-hour, an optional `am`/`pm` (or
/// `a`/`p`) suffix, and a bare hour. The token must contain no spaces.
fn parse_time(tok: &str) -> Result<Clock, String> {
    let shown = clip(tok);
    match Clock::read(tok) {
        Some(c) => match c.problem() {
            Some(why) => Err(format!("'{shown}': {why}")),
            None => Ok(c),
        },
        None => Err(match respell(tok) {
            Some(fix) => format!("'{shown}' is not a valid time; write it as '{fix}'"),
            None => {
                format!("'{shown}' is not a valid time; write times like 9:30, 17:15 or 5:30pm")
            }
        }),
    }
}

/// The accepted spelling of a common near-miss: `1700`, `9.30`, `9h30`, `9a.m.`.
fn respell(tok: &str) -> Option<String> {
    let t = tok
        .to_ascii_lowercase()
        .replace("a.m.", "am")
        .replace("p.m.", "pm")
        .replace(['.', 'h'], ":");
    let digits = t.bytes().take_while(u8::is_ascii_digit).count();
    let fix = if (3..=4).contains(&digits) {
        format!("{}:{}", &t[..digits - 2], &t[digits - 2..])
    } else {
        t
    };
    Clock::read(&fix)
        .is_some_and(|c| c.problem().is_none())
        .then_some(fix)
}

fn fmt_hm(mins: i64) -> String {
    let m = mins.rem_euclid(1440);
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// Is `tok` a `YYYY-MM-DD` (or `YYYY-M-D`) date token? `Err` when it is shaped
/// like a date but is not one, or is a date in another order or style.
fn is_date(tok: &str) -> Result<bool, String> {
    let split = |sep: char| -> Option<Vec<&str>> {
        let parts: Vec<&str> = tok.splitn(4, sep).collect();
        parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_digit()))
            .then_some(parts)
    };
    if let Some([y, m, d]) = split('-').as_deref() {
        if y.len() == 4 {
            let num = |s: &str| s.parse::<u32>().unwrap_or(0);
            let year = num(y);
            let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
            let days = match num(m) {
                1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
                4 | 6 | 9 | 11 => 30,
                2 if leap => 29,
                2 => 28,
                _ => 0,
            };
            return if (1..=days).contains(&num(d)) {
                Ok(true)
            } else {
                Err(format!(
                    "'{}' is not a real calendar date (use YYYY-MM-DD)",
                    clip(tok)
                ))
            };
        }
    }
    let other_style = ['-', '.', '/']
        .into_iter()
        .any(|sep| split(sep).is_some_and(|p| p.len() == 3 || (sep == '/' && p.len() == 2)));
    if other_style {
        return Err(format!(
            "'{}': write dates as YYYY-MM-DD, such as 2024-01-15",
            clip(tok)
        ));
    }
    Ok(false)
}

/// Split a `START-END` range token on the separating dash. Handles ASCII `-`,
/// en dash `–` and em dash `—`.
fn split_range(tok: &str) -> Option<(String, String)> {
    let norm = tok.replace(['\u{2013}', '\u{2014}'], "-");
    let (a, b) = norm.split_once('-')?;
    if a.is_empty() || b.is_empty() {
        return None;
    }
    Some((a.to_string(), b.to_string()))
}

/// The first word of `s`, and everything after it.
fn split_word(s: &str) -> (&str, &str) {
    s.split_at(s.find(char::is_whitespace).unwrap_or(s.len()))
}

/// A resolved time range, in minutes since midnight.
struct Span {
    start: i64,
    end: i64,
    /// 0..=1439; an end before the start is on the next day.
    minutes: i64,
    /// The end was written without am/pm and could be on a 12-hour clock.
    end_bare: bool,
}

/// Work out what `start-end` means when am/pm may be missing.
fn parse_span(start_tok: &str, end_tok: &str) -> Result<Span, String> {
    let (a, b) = (parse_time(start_tok)?, parse_time(end_tok)?);
    let length = |start: i64, end: i64| (end - start).rem_euclid(1440);
    let (mut start, mut end) = (a.minutes(), b.minutes());
    // am and pm readings are 12 h apart, so exactly one gives 1..=720 minutes.
    let readings = |c: Clock| [0, 720].map(|half| c.hour % 12 * 60 + c.minute + half);
    if a.bare_12h() && b.pm.is_some() {
        let fits = |s: &i64| (1..=720).contains(&length(*s, end));
        start = readings(a).into_iter().find(fits).unwrap_or(start);
    } else if b.bare_12h() && a.pm.is_some() {
        let fits = |e: &i64| (1..=720).contains(&length(start, *e));
        end = readings(b).into_iter().find(fits).unwrap_or(end);
    } else if a.bare_12h() && b.bare_12h() && end < start {
        let long = length(start, end);
        return Err(format!(
            "'{start_tok}-{end_tok}' is ambiguous: read as 24-hour times it runs past midnight \
             for {} h {:02} min. Write {}-{}, or add am/pm to the times without a space, \
             as in 9am-5pm",
            long / 60,
            long % 60,
            fmt_hm(start),
            fmt_hm(end + 720),
        ));
    }
    Ok(Span {
        start,
        end,
        minutes: length(start, end),
        end_bare: b.bare_12h(),
    })
}

/// If `words` begin with a time range that has spaces in it (`9:00 - 12:30`,
/// `9 am to 5 pm`), return it without the spaces.
fn spaced_range(words: &[&str], allow_to: bool) -> Option<String> {
    let mut joined = String::new();
    let mut found = None;
    for (i, word) in words.iter().take(5).enumerate() {
        let piece = match word.to_ascii_lowercase().as_str() {
            "to" | "until" | "till" if allow_to => "-".to_string(),
            "am" | "a.m." => "am".to_string(),
            "pm" | "p.m." => "pm".to_string(),
            w => w.replace(['\u{2013}', '\u{2014}'], "-"),
        };
        let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
        if digit(joined.chars().last()) && digit(piece.chars().next()) || piece.len() > 20 {
            break;
        }
        joined.push_str(&piece);
        if i > 0 && is_range(&joined) {
            found = Some(joined.clone());
        }
    }
    found
}

/// Is `tok` exactly two times of day joined by a dash?
fn is_range(tok: &str) -> bool {
    let valid = |t: &str| Clock::read(t).is_some_and(|c| c.problem().is_none());
    split_range(tok).is_some_and(|(a, b)| valid(&a) && valid(&b))
}

/// Find a second time range in the text after an entry's own range: usually a
/// second entry on the same line, whose hours would be lost as notes. Plain
/// numbers (`pages 3-5`) count only right after `;`, `|` or a typed `\n`, and
/// anything in brackets is left alone.
fn second_range(rest: &str) -> Option<String> {
    let spaced = rest
        .replace("\\r", " ")
        .replace("\\n", " ; ")
        .replace([';', '|'], " ; ")
        .replace(',', " ");
    let words: Vec<&str> = spaced.split_whitespace().collect();
    let mut after_break = false;
    let mut depth = 0i64;
    for (i, word) in words.iter().enumerate() {
        if *word == ";" {
            after_break = true;
            continue;
        }
        let opened = word.matches(['(', '[']).count() as i64;
        let closed = word.matches([')', ']']).count() as i64;
        if depth == 0 && opened == 0 && word.starts_with(|c: char| c.is_ascii_digit()) {
            let tok = word.trim_end_matches(['.', ':', '!', '?']);
            let range = if is_range(tok) {
                Some(tok.to_string())
            } else {
                spaced_range(&words[i..], false)
            };
            // Minutes or am/pm show that it is a time and not a page range.
            let clock_like = |r: &str| r.contains(':') || r.contains(['a', 'p', 'A', 'P']);
            if let Some(r) = range.filter(|r| after_break || clock_like(r)) {
                return Some(r);
            }
        }
        depth = (depth + opened - closed).max(0);
        // `; 2024-01-15 10-11 Beta`: the date does not end the break.
        after_break = after_break && is_date(word) == Ok(true);
    }
    None
}

const NO_PROJECT: &str = "(no project)";

/// Parse the optional `rates` overrides string: `Project=amount` pairs separated
/// by newlines or commas. Later entries win. Blank entries are ignored.
fn parse_rates(s: &str) -> Result<BTreeMap<String, f64>, String> {
    let mut map = BTreeMap::new();
    for raw in s.split(['\n', ',']) {
        let pair = raw.trim();
        if pair.is_empty() {
            continue;
        }
        let shown = clip(pair);
        let (k, v) = pair.split_once('=').ok_or_else(|| {
            format!(
                "rate override '{shown}' must be 'Project=amount' \
                 (write amounts without thousands separators)"
            )
        })?;
        let key = k.trim().trim_start_matches('#').trim_start();
        let val = v.trim().trim_start_matches(['$', '£', '€']).trim();
        let rate: f64 = val
            .parse()
            .ok()
            .filter(|r: &f64| r.is_finite())
            .ok_or_else(|| format!("rate override '{shown}': '{}' is not a number", clip(v)))?;
        if rate < 0.0 {
            return Err(format!(
                "rate override '{shown}': rate must not be negative"
            ));
        }
        if key.is_empty() {
            return Err(format!("rate override '{shown}' has an empty project name"));
        }
        if key != NO_PROJECT && key.contains(char::is_whitespace) {
            let first = clip(key.split_whitespace().next().unwrap_or(key));
            return Err(format!(
                "rate override '{shown}': a project is the one word after the time range, so \
                 '{}' cannot match; use that word, such as '{first}={val}'",
                clip(key)
            ));
        }
        map.insert(key.to_string(), rate + 0.0); // + 0.0 turns -0 into 0
    }
    Ok(map)
}

/// The overrides that differ only by case, as one group.
struct SameName {
    /// Name and rate of the first one.
    first: (String, f64),
    /// Another one with a different rate, if any.
    conflict: Option<String>,
    used: bool,
}

/// The per-project overrides, looked up by exact name and then ignoring case.
struct Overrides {
    /// Name → rate, and whether an entry used it.
    exact: BTreeMap<String, (f64, bool)>,
    /// Keyed by lowercase name.
    folded: BTreeMap<String, SameName>,
}

impl Overrides {
    fn new(rates: BTreeMap<String, f64>) -> Self {
        let mut folded: BTreeMap<String, SameName> = BTreeMap::new();
        for (name, rate) in &rates {
            let group = folded.entry(name.to_lowercase()).or_insert(SameName {
                first: (name.clone(), *rate),
                conflict: None,
                used: false,
            });
            if group.first.1 != *rate {
                group.conflict = Some(name.clone());
            }
        }
        Overrides {
            exact: rates.into_iter().map(|(k, r)| (k, (r, false))).collect(),
            folded,
        }
    }

    fn rate_for(&mut self, project: &str) -> Result<Option<f64>, String> {
        if let Some((rate, used)) = self.exact.get_mut(project) {
            *used = true;
            return Ok(Some(*rate));
        }
        let Some(group) = self.folded.get_mut(&project.to_lowercase()) else {
            return Ok(None);
        };
        if let Some(other) = &group.conflict {
            return Err(format!(
                "rates has different amounts for '{}' and '{}', and project '{}' could be \
                 either; add a rate with that exact name",
                clip(&group.first.0),
                clip(other),
                clip(project)
            ));
        }
        group.used = true;
        Ok(Some(group.first.1))
    }

    /// Names that no entry was billed under.
    fn unused(&self) -> Vec<String> {
        self.exact
            .iter()
            .filter(|(name, (_, used))| {
                !used
                    && !self
                        .folded
                        .get(&name.to_lowercase())
                        .is_some_and(|g| g.used)
            })
            .map(|(name, _)| clip(name))
            .collect()
    }
}

/// Parse the `round` option: whole minutes, blank = 0 (no rounding).
pub fn parse_round(s: &str) -> Result<i64, String> {
    let t = s.trim();
    if t.is_empty() {
        return Ok(0);
    }
    t.parse()
        .ok()
        .filter(|n| (0..=1440).contains(n))
        .ok_or_else(|| {
            format!(
                "round must be a number of minutes: 0, 6, 10, 15, 30 or 60 (got '{}')",
                clip(t)
            )
        })
}

/// Round `minutes` to the nearest `inc` (ties round up). `inc <= 1` is a no-op.
fn round_minutes(minutes: i64, inc: i64) -> i64 {
    if inc <= 1 {
        return minutes;
    }
    ((minutes as f64) / (inc as f64)).round() as i64 * inc
}

/// Compute the full timesheet report.
///
/// * `log` — the work log, one entry per line.
/// * `rate` — fallback hourly rate for every project (0 = no billing).
/// * `rates` — optional `Project=amount` per-project overrides.
/// * `currency` — currency symbol/prefix for amounts (e.g. `$`).
/// * `round_min` — billing increment in minutes (0 or 1 = exact).
pub fn compute(
    log: &str,
    rate: f64,
    rates: &str,
    currency: &str,
    round_min: i64,
) -> Result<Report, String> {
    if !rate.is_finite() {
        return Err("rate must be a number".into());
    }
    if rate < 0.0 {
        return Err("rate must not be negative".into());
    }
    let rate = rate + 0.0; // turns -0 into 0
    let inc = round_min.max(0);
    let mut overrides = Overrides::new(parse_rates(rates)?);
    let currency = if currency.trim().is_empty() {
        "$"
    } else {
        currency.trim()
    };

    let mut entries: Vec<Entry> = Vec::new();
    // Readings worth a second look, reported at the end of the summary.
    let mut notices: Vec<String> = Vec::new();
    let mut zero_lines: Vec<String> = Vec::new();
    let mut meridiem_lines: Vec<String> = Vec::new();
    for (i, raw) in log.lines().enumerate() {
        let line_no = i + 1;
        let at_line = |e: String| format!("line {line_no}: {e}");
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        let (mut range_tok, mut rest) = split_word(line);
        // Optional leading date.
        let mut date: Option<String> = None;
        if is_date(range_tok).map_err(at_line)? {
            date = Some(range_tok.to_string());
            let after = rest.trim_start();
            if after.is_empty() {
                return Err(at_line(
                    "expected a START-END time range after the date".into(),
                ));
            }
            (range_tok, rest) = split_word(after);
        }
        let span = match split_range(range_tok) {
            Some((a, b)) => parse_span(&a, &b).map_err(at_line)?,
            None => {
                let words: Vec<&str> = std::iter::once(range_tok)
                    .chain(rest.split_whitespace().take(4))
                    .collect();
                return Err(at_line(match spaced_range(&words, true) {
                    Some(fix) => {
                        // Report an ambiguous range now, not on the next try.
                        let (a, b) = split_range(&fix).unwrap_or_default();
                        parse_span(&a, &b).map_err(at_line)?;
                        format!("write the time range without spaces, as '{fix}'")
                    }
                    None => format!(
                        "'{}' is not a START-END time range; write each entry like \
                         '9:00-12:30 Acme notes'",
                        clip(range_tok)
                    ),
                }));
            }
        };
        if let Some(extra) = second_range(rest) {
            let typed = if rest.contains("\\n") {
                " (a typed \\n is not a line break)"
            } else {
                ""
            };
            return Err(at_line(format!(
                "found a second time range, '{extra}'. Start each entry on its own line{typed}; \
                 if it is only a note, put it in brackets: ({extra})"
            )));
        }
        if span.minutes == 0 {
            zero_lines.push(line_no.to_string());
        }
        let dur = round_minutes(span.minutes, inc);

        let mut toks = rest.split_whitespace();
        let tag = toks.next().unwrap_or(NO_PROJECT);
        if span.end_bare
            && ["am", "pm", "a.m.", "p.m."].contains(&tag.to_ascii_lowercase().as_str())
        {
            meridiem_lines.push(line_no.to_string());
        }
        let project = tag.trim_start_matches('#');
        let project = if project.is_empty() {
            NO_PROJECT
        } else {
            project
        };
        let notes: Vec<&str> = toks.collect();
        let notes = notes.join(" ");

        let ent_rate = overrides
            .rate_for(project)
            .map_err(at_line)?
            .unwrap_or(rate);
        entries.push(Entry {
            line: line_no,
            date,
            start: fmt_hm(span.start),
            end: fmt_hm(span.end),
            project: project.to_string(),
            minutes: dur,
            hours: round4(dur as f64 / 60.0),
            rate: ent_rate,
            amount: money(dur, ent_rate),
            notes,
        });
    }

    if entries.is_empty() {
        return Err("no entries found — add at least one 'START-END Project' line".into());
    }

    // Per-project rollup (alphabetical, stable).
    let mut by_project: BTreeMap<String, (i64, f64)> = BTreeMap::new();
    for e in &entries {
        let slot = by_project.entry(e.project.clone()).or_insert((0, e.rate));
        slot.0 += e.minutes;
    }
    let mut projects: Vec<ProjectTotal> = Vec::new();
    for (project, (minutes, rate)) in by_project {
        let hours = minutes as f64 / 60.0;
        projects.push(ProjectTotal {
            project,
            minutes,
            hours: round4(hours),
            rate,
            amount: money(minutes, rate),
        });
    }

    let total_minutes: i64 = entries.iter().map(|e| e.minutes).sum();
    // The project amounts are the invoice lines, so the total is their sum: adding
    // the per-entry amounts would add up one rounding error per entry.
    let total_amount: f64 = round2(projects.iter().map(|p| p.amount).sum());
    if !total_amount.is_finite() {
        return Err("the amounts are too large; use a smaller rate".into());
    }
    let total_hours = round4(total_minutes as f64 / 60.0);

    if !zero_lines.is_empty() {
        notices.push(format!(
            "0 minutes counted where start and end are the same (line {})",
            short_list(&zero_lines)
        ));
    }
    if !meridiem_lines.is_empty() {
        notices.push(format!(
            "am/pm after a space was read as the project (line {}); write 5:00pm",
            short_list(&meridiem_lines)
        ));
    }
    let unused = overrides.unused();
    if !unused.is_empty() {
        notices.push(format!(
            "rates not used, no such project in the log: {}",
            short_list(&unused)
        ));
    }

    let mut summary = format!(
        "{} {} across {} project(s) · {:.2} h",
        entries.len(),
        if entries.len() == 1 {
            "entry"
        } else {
            "entries"
        },
        projects.len(),
        total_hours
    );
    if total_amount > 0.0 {
        summary.push_str(&format!(" · {currency}{total_amount:.2}"));
    }
    for notice in &notices {
        summary.push_str(&format!(" · note: {notice}"));
    }

    Ok(Report {
        entries,
        projects,
        total_minutes,
        total_hours,
        total_amount,
        currency: currency.to_string(),
        round_minutes: inc,
        summary,
    })
}

/// JSON string form used by the web page + CLI.
pub fn compute_json(
    log: &str,
    rate: f64,
    rates: &str,
    currency: &str,
    round_min: i64,
) -> Result<String, String> {
    let report = compute(log, rate, rates, currency, round_min)?;
    serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path_totals_and_billing() {
        let log = "\
9:00-12:30 Acme kickoff call
13:00-17:15 Acme build feature
2024-01-15 10:00-11:00 #Beta review
";
        let r = compute(log, 100.0, "", "$", 0).unwrap();
        assert_eq!(r.entries.len(), 3);
        // Acme: 3h30 + 4h15 = 7h45 = 465 min; Beta: 60 min.
        let acme = r.projects.iter().find(|p| p.project == "Acme").unwrap();
        assert_eq!(acme.minutes, 465);
        assert_eq!(acme.hours, 7.75);
        assert_eq!(acme.amount, 775.0);
        let beta = r.projects.iter().find(|p| p.project == "Beta").unwrap();
        assert_eq!(beta.minutes, 60);
        assert_eq!(beta.amount, 100.0);
        assert_eq!(r.total_minutes, 525);
        assert_eq!(r.total_hours, 8.75);
        assert_eq!(r.total_amount, 875.0);
        assert_eq!(r.entries[2].date.as_deref(), Some("2024-01-15"));
        assert_eq!(r.entries[0].notes, "kickoff call");
    }

    #[test]
    fn overnight_and_meridiem() {
        let r = compute("10pm-2am OnCall", 0.0, "", "$", 0).unwrap();
        assert_eq!(r.entries[0].start, "22:00");
        assert_eq!(r.entries[0].end, "02:00");
        assert_eq!(r.total_minutes, 240);
    }

    #[test]
    fn per_project_rate_override() {
        let log = "9:00-10:00 Acme\n9:00-10:00 Beta";
        let r = compute(log, 50.0, "Acme=200", "$", 0).unwrap();
        let acme = r.projects.iter().find(|p| p.project == "Acme").unwrap();
        let beta = r.projects.iter().find(|p| p.project == "Beta").unwrap();
        assert_eq!(acme.amount, 200.0);
        assert_eq!(beta.amount, 50.0);
        assert_eq!(r.total_amount, 250.0);
    }

    #[test]
    fn rounding_to_six_minutes() {
        // 9:00-9:04 = 4 min → nearest 6-min increment = 6 min = 0.1 h.
        let r = compute("9:00-9:04 Legal", 300.0, "", "$", 6).unwrap();
        assert_eq!(r.entries[0].minutes, 6);
        assert_eq!(r.entries[0].hours, 0.1);
        assert_eq!(r.total_amount, 30.0);
        assert_eq!(r.round_minutes, 6);
    }

    #[test]
    fn error_on_empty_log() {
        assert!(compute("   \n# just a comment", 0.0, "", "$", 0).is_err());
    }

    #[test]
    fn error_on_bad_time() {
        let e = compute("25:00-26:00 Acme", 0.0, "", "$", 0).unwrap_err();
        assert!(e.contains("line 1"), "got: {e}");
    }

    #[test]
    fn error_on_missing_range() {
        let e = compute("Acme did some work", 0.0, "", "$", 0).unwrap_err();
        assert!(e.contains("time range"), "got: {e}");
    }

    #[test]
    fn json_shape() {
        let j = compute_json("9:00-10:00 Acme", 10.0, "", "$", 0).unwrap();
        assert!(j.contains("\"total_hours\": 1.0"));
        assert!(j.contains("\"summary\""));
    }

    // ---- Regression tests. Unless a test says otherwise, expected amounts come
    // from Python 3 `decimal` (minutes * rate / 60, ROUND_HALF_UP to 0.01) and
    // expected durations from subtracting two Python `datetime` values.

    fn run(log: &str) -> Report {
        compute(log, 0.0, "", "$", 0).unwrap()
    }

    fn fails(log: &str) -> String {
        compute(log, 0.0, "", "$", 0).unwrap_err()
    }

    /// (start, end, minutes) of a one-line log.
    fn span(range: &str) -> (String, String, i64) {
        let e = run(&format!("{range} Acme")).entries.remove(0);
        (e.start, e.end, e.minutes)
    }

    fn spans(cases: &[(&str, &str, &str, i64)]) {
        for (range, start, end, minutes) in cases {
            let want = (start.to_string(), end.to_string(), *minutes);
            assert_eq!(span(range), want, "{range}");
        }
    }

    #[test]
    fn total_is_not_off_by_a_rounding_error_per_entry() {
        // 3 x 20 min and 6 x 10 min are one hour: 60 / 60 x 100 = 100.00.
        for (n, len) in [(3, 20), (6, 10)] {
            let log: String = (0..n)
                .map(|i| format!("{}:00-{}:{len} Acme\n", 9 + i, 9 + i))
                .collect();
            let r = compute(&log, 100.0, "", "$", 0).unwrap();
            assert_eq!(r.total_amount, 100.0);
            assert_eq!(r.projects[0].amount, 100.0);
            assert!(r.summary.ends_with("1.00 h · $100.00"), "{}", r.summary);
        }
    }

    #[test]
    fn total_is_the_sum_of_the_project_amounts() {
        // An invoice total is the sum of its rounded lines (EN 16931, rule
        // BR-CO-10), and the projects are the lines here.
        let log = "9:00-9:20 Acme\n10:00-10:20 Acme\n11:00-11:20 Beta";
        let r = compute(log, 50.0, "", "$", 0).unwrap();
        assert_eq!(r.projects[0].amount, 33.33);
        assert_eq!(r.projects[1].amount, 16.67);
        assert_eq!(r.total_amount, 50.0);
        // Three lines of 16.67 add up to 50.01, as on paper.
        let r = compute("9:00-9:20 A\n9:00-9:20 B\n9:00-9:20 C", 50.0, "", "$", 0).unwrap();
        assert_eq!(r.total_amount, 50.01);
    }

    #[test]
    fn half_cents_round_up_despite_binary_noise() {
        // Exactly 1.045, 1.675 and 0.285.
        for (log, rate, want) in [
            ("9:00-9:01 A", 62.70, 1.05),
            ("9:00-9:03 A", 33.50, 1.68),
            ("9:00-9:03 A", 5.70, 0.29),
        ] {
            assert_eq!(compute(log, rate, "", "$", 0).unwrap().total_amount, want);
        }
    }

    #[test]
    fn am_pm_on_one_side_applies_to_the_other() {
        spans(&[
            ("1-5pm", "13:00", "17:00", 240),
            ("1:00-5:00pm", "13:00", "17:00", 240),
            ("8-9pm", "20:00", "21:00", 60),
            ("9am-5", "09:00", "17:00", 480),
            ("1pm-5", "13:00", "17:00", 240),
            ("9pm-12", "21:00", "00:00", 180),
            ("10-2am", "22:00", "02:00", 240),
            ("12-8am", "00:00", "08:00", 480),
            ("12:30-1pm", "12:30", "13:00", 30),
        ]);
        let r = compute("1-5pm Acme", 100.0, "", "$", 0).unwrap();
        assert_eq!(r.total_amount, 400.0);
    }

    #[test]
    fn ranges_that_were_read_correctly_stay_the_same() {
        spans(&[
            ("9-5pm", "09:00", "17:00", 480),
            ("11-1pm", "11:00", "13:00", 120),
            ("12-5pm", "12:00", "17:00", 300),
            ("5-5pm", "05:00", "17:00", 720),
            ("9am-11", "09:00", "11:00", 120),
            ("9am-17:00", "09:00", "17:00", 480),
            ("13:00-5pm", "13:00", "17:00", 240),
            ("22:00-02:00", "22:00", "02:00", 240),
            ("22:00-2am", "22:00", "02:00", 240),
            ("0:30-5pm", "00:30", "17:00", 990),
            ("9:00-0:30", "09:00", "00:30", 930),
            ("1:00-5:00", "01:00", "05:00", 240),
            ("9a-5p", "09:00", "17:00", 480),
            // am/pm on both sides says it outright, however long it is.
            ("9am-5am", "09:00", "05:00", 1200),
        ]);
    }

    #[test]
    fn no_am_pm_and_a_shift_over_12_hours_is_rejected() {
        for (range, fix) in [
            ("9-5", "09:00-17:00"),
            ("9:00-5:00", "09:00-17:00"),
            ("8:30-4:30", "08:30-16:30"),
            ("12:00-1:00", "12:00-13:00"),
            ("11-1", "11:00-13:00"),
        ] {
            let e = fails(&format!("8:00-8:30 Acme\n{range} Acme"));
            assert!(e.starts_with("line 2: ") && e.contains("ambiguous"), "{e}");
            assert!(e.contains(fix) && e.contains("am/pm"), "{e}");
        }
        assert!(fails("9-5 Acme").contains("20 h 00 min"));
    }

    #[test]
    fn detached_am_pm_is_reported() {
        let r = run("1:00-5:00 pm Acme");
        assert!(r.summary.contains("read as the project (line 1)"));
        // A project really called PM.
        for log in ["1:00-5:00 #PM Acme", "13:00-17:00 PM", "1-5pm PM"] {
            assert!(!run(log).summary.contains("note:"), "{log}");
        }
    }

    #[test]
    fn rate_overrides_ignore_case_and_hash() {
        let log = "9:00-10:00 Acme\n10:00-11:00 acme\n11:00-12:00 #ACME";
        for rates in ["acme=150", "#Acme=150", "ACME = $150"] {
            let r = compute(log, 10.0, rates, "$", 0).unwrap();
            assert_eq!(r.total_amount, 450.0, "{rates}"); // 3 x 150
            assert!(!r.summary.contains("note:"), "{}", r.summary);
        }
        let r = compute("9:00-10:00 École", 10.0, "éCOLE=150", "$", 0).unwrap();
        assert_eq!(r.total_amount, 150.0);
    }

    #[test]
    fn exact_rate_name_wins_and_a_tie_is_rejected() {
        let rates = "Acme=100, acme=150";
        let r = compute("9:00-10:00 Acme\n9:00-10:00 acme", 0.0, rates, "$", 0).unwrap();
        assert_eq!(r.total_amount, 250.0); // 100 + 150
        let e = compute("9:00-10:00 ACME", 0.0, rates, "$", 0).unwrap_err();
        assert!(e.contains("different amounts"), "{e}");
    }

    #[test]
    fn unused_rate_overrides_are_reported() {
        let r = compute("9:00-10:00 Acme", 10.0, "Acne=150, Acme=20", "$", 0).unwrap();
        assert_eq!(r.total_amount, 20.0);
        assert!(r.summary.contains("no such project in the log: Acne"));
        let r = compute("9:00-10:00 Acme", 10.0, "a=1,b=1,c=1,d=1,e=1", "$", 0).unwrap();
        assert!(r.summary.ends_with("a, b, c and 2 more"), "{}", r.summary);
        // Two words can never match a one-word project.
        let e = compute("9:00-10:00 Acme", 10.0, "Acme Corp=150", "$", 0).unwrap_err();
        assert!(e.contains("such as 'Acme=150'"), "{e}");
        let r = compute("9:00-10:00", 10.0, "(no project)=50", "$", 0).unwrap();
        assert_eq!(r.total_amount, 50.0);
    }

    #[test]
    fn invalid_rates_are_rejected() {
        // The `rate` parameter's own rule: a number, minimum 0.
        for bad in ["-50", "$-50", "nan", "inf", "-inf", "1e999", "abc"] {
            let e = compute("9:00-10:00 Acme", 1.0, &format!("Acme={bad}"), "$", 0);
            assert!(e.unwrap_err().contains("rate override 'Acme="), "{bad}");
        }
        for bad in [f64::NAN, f64::INFINITY, -5.0, 1e308] {
            assert!(
                compute("9:00-10:00 Acme", bad, "", "$", 0).is_err(),
                "{bad}"
            );
        }
        let e = compute("9:00-10:00 Acme", 1.0, "Acme=1,500", "$", 0).unwrap_err();
        assert!(e.contains("thousands separators"), "{e}");
    }

    #[test]
    fn impossible_dates_are_rejected() {
        // Checked with Python's datetime.date (Gregorian calendar).
        for bad in [
            "2024-02-30",
            "2023-02-29",
            "1900-02-29",
            "2024-13-45",
            "2024-04-31",
            "2024-01-0",
        ] {
            let e = fails(&format!("{bad} 9:00-12:30 Acme"));
            assert!(e.contains("not a real calendar date"), "{e}");
        }
        for good in ["2024-02-29", "2000-02-29", "2024-12-31", "2024-1-5"] {
            let r = run(&format!("{good} 9:00-12:30 Acme"));
            assert_eq!(r.entries[0].date.as_deref(), Some(good));
        }
    }

    #[test]
    fn format_errors_say_what_to_write() {
        for (log, hint) in [
            ("9:00 - 12:30 Acme", "without spaces, as '9:00-12:30'"),
            ("9am - 5pm Acme", "without spaces, as '9am-5pm'"),
            ("9:00 to 12:30 Acme", "without spaces, as '9:00-12:30'"),
            (
                "9:00 AM – 5:00 PM Acme",
                "without spaces, as '9:00am-5:00pm'",
            ),
            ("9:00- 12:30 Acme", "without spaces, as '9:00-12:30'"),
            ("9 - 5 Acme", "Write 09:00-17:00"),
            ("1700-1800 Acme", "write it as '17:00'"),
            ("9.30-12.30 Acme", "write it as '9:30'"),
            ("9a.m.-5p.m. Acme", "write it as '9am'"),
            ("16:00-24:00 Acme", "write midnight as 0:00"),
            ("+9:00-+10:00 Acme", "is not a valid time"),
            ("01/15/2024 9:00-12:30 Acme", "YYYY-MM-DD"),
            ("15.01.2024 9:00-12:30 Acme", "YYYY-MM-DD"),
            ("Acme 9:00-12:30", "write each entry like"),
        ] {
            let e = fails(log);
            assert!(e.starts_with("line 1: ") && e.contains(hint), "{log}: {e}");
        }
    }

    #[test]
    fn second_time_range_on_a_line_is_an_error() {
        for (log, extra) in [
            ("9:00-10:00 A; 10:00-11:00 B", "'10:00-11:00'"),
            ("9:00-10:00 A\\n10:00-11:00 B", "'10:00-11:00'"),
            ("9:00-10:00 A\\n2024-01-15 10-11 B", "'10-11'"),
            ("9:00-10:00 A;10:00 - 11:00 B", "'10:00-11:00'"),
            ("9-10 A; 10-11 B", "'10-11'"),
            ("9:00-10:00 13:00-17:00 A", "'13:00-17:00'"),
            ("9:00-10:00 A, 1-2pm B", "'1-2pm'"),
        ] {
            let e = fails(log);
            assert!(
                e.contains("second time range") && e.contains(extra),
                "{log}: {e}"
            );
        }
        assert!(fails("9:00-10:00 A\\n10:00-11:00 B").contains("not a line break"));
        for notes in [
            "read pages 3-5",
            "sprint 2024-01-15, items 10-12",
            "(moved from 10:00-11:00 to today)",
            "10:00 standup - 3 people",
            "fix; tests",
        ] {
            assert_eq!(
                run(&format!("9:00-10:00 A {notes}")).entries[0].notes,
                notes
            );
        }
    }

    #[test]
    fn equal_start_and_end_is_flagged() {
        let r = run("9:00-9:00 A\n9:00-10:00 A");
        assert_eq!(r.total_minutes, 60);
        assert!(r.summary.contains("0 minutes counted"), "{}", r.summary);
        assert!(r.summary.contains("(line 1)"), "{}", r.summary);
        assert_eq!(span("9:00-8:59pm").2, 719);
        assert_eq!(span("9am-8:59am").2, 1439); // the longest entry
    }

    #[test]
    fn summary_counts_one_entry() {
        assert_eq!(
            run("9:00-10:00 A").summary,
            "1 entry across 1 project(s) · 1.00 h"
        );
        assert!(run("9:00-10:00 A\n9:00-10:00 B")
            .summary
            .starts_with("2 entries across 2 "));
    }

    #[test]
    fn round_must_be_minutes() {
        assert_eq!(parse_round(""), Ok(0));
        assert_eq!(parse_round(" 15 "), Ok(15));
        for bad in ["abc", "-6", "6.5", "1441"] {
            assert!(parse_round(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn long_text_is_not_echoed_in_full() {
        let long = "é".repeat(5000);
        for log in [
            long.clone(),
            format!("{long}-{long} A"),
            format!("9:00-{long} A"),
        ] {
            assert!(fails(&log).len() < 400);
        }
    }
}
