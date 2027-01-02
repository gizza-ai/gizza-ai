//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.
use crate::show;
use std::f64::consts::LN_2;

/// Per field.
pub const MAX_CHARS: usize = 100;
/// Limits of every number, in the unit that was typed.
pub const MIN_VALUE: f64 = 1e-30;
pub const MAX_VALUE: f64 = 1e30;

const DAY: f64 = 86400.0;
const YEAR: f64 = 365.25 * DAY;

#[derive(Debug, PartialEq)]
pub struct Unit {
    /// In lower case. Units whose capitals matter are checked in `find`.
    names: &'static [&'static str],
    pub seconds: f64,
    pub singular: &'static str,
    pub plural: &'static str,
}

const fn unit(names: &'static [&'static str], seconds: f64, singular: &'static str, plural: &'static str) -> Unit {
    Unit { names, seconds, singular, plural }
}

const UNITS: &[Unit] = &[
    unit(&["fs", "femtosecond", "femtoseconds"], 1e-15, "fs", "fs"),
    unit(&["ps", "picosecond", "picoseconds"], 1e-12, "ps", "ps"),
    unit(&["ns", "nanosecond", "nanoseconds"], 1e-9, "ns", "ns"),
    unit(&["µs", "us", "microsecond", "microseconds"], 1e-6, "µs", "µs"),
    unit(&["ms", "msec", "millisecond", "milliseconds"], 1e-3, "ms", "ms"),
    unit(&["s", "sec", "secs", "second", "seconds"], 1.0, "s", "s"),
    unit(&["min", "mins", "minute", "minutes"], 60.0, "min", "min"),
    unit(&["h", "hr", "hrs", "hour", "hours"], 3600.0, "h", "h"),
    unit(&["d", "day", "days"], DAY, "day", "days"),
    unit(&["wk", "wks", "week", "weeks"], 7.0 * DAY, "week", "weeks"),
    unit(&["mo", "mos", "month", "months"], YEAR / 12.0, "month", "months"),
    unit(&["y", "yr", "yrs", "year", "years", "a"], YEAR, "year", "years"),
    unit(&["decade", "decades"], 10.0 * YEAR, "decade", "decades"),
    unit(&["century", "centuries"], 100.0 * YEAR, "century", "centuries"),
    unit(&["ky", "kyr", "ka", "thousand years"], 1e3 * YEAR, "thousand years", "thousand years"),
    unit(&["my", "myr", "ma", "million years"], 1e6 * YEAR, "million years", "million years"),
    unit(&["gy", "gyr", "ga", "byr", "billion years"], 1e9 * YEAR, "billion years", "billion years"),
];

impl Unit {
    /// None if there is no such unit. Err if only the capitals are wrong.
    fn find(typed: &str) -> Option<Result<&'static Unit, String>> {
        let text = typed.replace('\u{3bc}', "µ").split_whitespace().collect::<Vec<_>>().join(" ");
        let text = text.strip_suffix('.').unwrap_or(&text);
        let lower = text.to_lowercase();
        let found = UNITS.iter().find(|u| u.names.contains(&lower.as_str()))?;
        // Ms could be megaseconds, and ma is not a unit.
        let strict = match lower.as_str() {
            "fs" | "ps" | "ns" | "us" | "ms" => Some(lower.clone()),
            "ma" | "my" => Some(lower.replacen('m', "M", 1)),
            "ga" | "gy" => Some(lower.replacen('g', "G", 1)),
            _ => None,
        };
        Some(match strict {
            Some(right) if right != text => Err(format!("the unit \"{}\" is unclear, because capital letters matter here. If you mean {}, write {right}.", shorten(typed), found.long_plural())),
            _ => Ok(found),
        })
    }

    /// The largest of the usual units in which the time is at least 1.
    pub fn usual(seconds: f64) -> Option<&'static Unit> {
        UNITS.iter().rev().filter(|u| u.seconds <= YEAR && !matches!(u.singular, "week" | "month")).find(|u| show::round(seconds / u.seconds) >= 1.0)
    }

    /// For a rate: "per second" is easier to read than "per s".
    pub fn long(&self) -> &'static str {
        match self.singular {
            "s" => "second",
            "min" => "minute",
            "h" => "hour",
            other => other,
        }
    }

    fn long_plural(&self) -> &'static str {
        self.names.last().filter(|n| n.len() > 2).copied().unwrap_or(self.plural)
    }
}

/// Units that can be converted into each other: what they measure, and their size.
const AMOUNTS: &[(char, &[(&str, f64)])] = &[
    ('m', &[("kg", 1e3), ("g", 1.0), ("mg", 1e-3), ("µg", 1e-6), ("ng", 1e-9), ("pg", 1e-12), ("lb", 453.59237), ("oz", 28.349523125)]),
    ('n', &[("kmol", 1e3), ("mol", 1.0), ("mmol", 1e-3), ("µmol", 1e-6), ("nmol", 1e-9), ("pmol", 1e-12)]),
    ('a', &[
        ("mBq", 1e-3), ("Bq", 1.0), ("kBq", 1e3), ("MBq", 1e6), ("GBq", 1e9), ("TBq", 1e12), ("PBq", 1e15),
        ("pCi", 3.7e-2), ("nCi", 37.0), ("µCi", 3.7e4), ("mCi", 3.7e7), ("Ci", 3.7e10), ("kCi", 3.7e13), ("MCi", 3.7e16), ("dpm", 1.0 / 60.0),
    ]),
    ('c', &[
        ("g/L", 1.0), ("mg/L", 1e-3), ("µg/L", 1e-6), ("ng/L", 1e-9), ("mg/mL", 1.0), ("µg/mL", 1e-3), ("ng/mL", 1e-6), ("pg/mL", 1e-9),
        ("g/dL", 10.0), ("mg/dL", 1e-2), ("µg/dL", 1e-5), ("ng/dL", 1e-8),
    ]),
    ('v', &[("L", 1.0), ("mL", 1e-3), ("µL", 1e-6)]),
    ('M', &[("mol/L", 1.0), ("mmol/L", 1e-3), ("µmol/L", 1e-6), ("nmol/L", 1e-9), ("pmol/L", 1e-12), ("M", 1.0), ("mM", 1e-3), ("µM", 1e-6), ("nM", 1e-9), ("pM", 1e-12)]),
];

#[derive(Clone, Debug)]
pub struct Amount {
    pub value: f64,
    pub label: String,
    /// What it measures and the size of its unit, for units that are known.
    pub scale: Option<(char, f64)>,
}

impl Amount {
    pub fn text(&self) -> String {
        show::with_unit(self.value, &self.label)
    }
}

pub enum Remaining {
    Amount(Amount),
    /// Of the start amount. Both parts, because 1 - left loses digits.
    /// `percent` is set if only "25%" was entered.
    Share { left: f64, gone: f64, percent: Option<f64> },
}

/// The value counts units. Without a unit, only times without a unit fit.
#[derive(Clone, Debug)]
pub struct Time {
    pub value: f64,
    pub unit: Option<&'static Unit>,
    pub text: String,
}

pub enum Elapsed {
    Time(Time),
    /// "3 half-lives"
    Count(f64),
}

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// Superscripts as ordinary digits.
fn plain_digit(c: char) -> char {
    match c {
        '\u{2070}' | '\u{2074}'..='\u{2079}' => char::from_digit(c as u32 - 0x2070, 10).unwrap_or(c),
        '¹' => '1',
        '²' => '2',
        '³' => '3',
        '\u{207b}' | '\u{2212}' | '\u{2013}' => '-',
        '\u{207a}' => '+',
        _ => c,
    }
}

fn is_raised(s: &str) -> bool {
    s.starts_with(|c| matches!(c, '¹' | '²' | '³' | '\u{2070}' | '\u{2074}'..='\u{2079}' | '\u{207a}' | '\u{207b}'))
}

pub fn is_unknown(text: &str) -> bool {
    let text = text.trim();
    text.is_empty() || text == "?" || text.eq_ignore_ascii_case("solve")
}

/// "e-3", "x 10^-3" and "×10⁻³" after a number: the exponent, and what follows it.
fn exponent(rest: &str) -> Option<(String, &str)> {
    let after = if let Some(r) = rest.strip_prefix(['e', 'E']) {
        r
    } else {
        let r = rest.trim_start().strip_prefix(['x', 'X', '×', '*', '·', '\u{22c5}'])?.trim_start().strip_prefix("10")?;
        match r.strip_prefix('^') {
            Some(r) => r,
            // "x 10-3" lost its superscript in copying. "x 103" could be anything.
            None if is_raised(r) || r.starts_with(['-', '\u{2212}', '\u{2013}']) => r,
            None => return None,
        }
    };
    leading_integer(after)
}

/// "-3 g" is "-3" and " g".
fn leading_integer(after: &str) -> Option<(String, &str)> {
    let mut text = String::new();
    let mut end = 0;
    for (i, c) in after.char_indices() {
        let p = plain_digit(c);
        let sign = text.is_empty() && matches!(p, '-' | '+');
        if !p.is_ascii_digit() && !sign {
            break;
        }
        text.push(p);
        end = i + c.len_utf8();
    }
    text.ends_with(|c: char| c.is_ascii_digit()).then(|| (text, &after[end..]))
}

/// "1,234,567": groups of three. The text is ASCII.
fn is_grouped(s: &str, mark: char) -> bool {
    let mut parts = s.split(mark);
    let first = parts.next().unwrap_or("");
    (1..=3).contains(&first.len()) && !first.starts_with('0') && parts.all(|p| p.len() == 3)
}

struct Field {
    name: &'static str,
    example: &'static str,
}

const START: Field = Field { name: "start_amount", example: "80 mg or 100%" };
const REMAINING: Field = Field { name: "remaining_amount", example: "20 mg or 25%" };
const ELAPSED: Field = Field { name: "elapsed_time", example: "24 h or 15 years" };
const HALF_LIFE: Field = Field { name: "half_life", example: "8 days or 5730 years" };

/// A number, its digits as typed (with a dot), and what follows it.
struct Number<'a> {
    value: f64,
    digits: String,
    rest: &'a str,
}

/// Reads the fields one after the other and collects what has to be said about them.
#[derive(Default)]
pub struct Reader {
    notes: Vec<String>,
    /// "12,5": the comma is a decimal mark.
    decimal_comma: Option<String>,
    /// "5,730" or "5.730": the mark could be either.
    unclear: Option<String>,
}

impl Reader {
    /// The notes, or an error if the commas of the fields contradict each other.
    pub fn finish(self) -> Result<Vec<String>, String> {
        if let (Some(a), Some(b)) = (&self.decimal_comma, &self.unclear) {
            return Err(format!("{a} has a decimal comma, so it is unclear if {b} is a small number with three decimals or has a thousands separator. Write all numbers with a dot for decimals and without thousands separators, such as 1234.5."));
        }
        Ok(self.notes)
    }

    fn text<'a>(&self, input: &'a str, field: &Field) -> Result<Option<&'a str>, String> {
        if input.chars().nth(MAX_CHARS).is_some() {
            return Err(format!("{} is too long. Enter one value, at most {MAX_CHARS} characters.", field.name));
        }
        Ok(Some(input.trim()).filter(|t| !is_unknown(t)))
    }

    /// "1.5", "1,234.5" or "12,5" with a dot as decimal mark.
    fn decimal(&mut self, typed: &str, name: &str) -> Result<String, String> {
        let (dots, commas) = (typed.matches('.').count(), typed.matches(',').count());
        if commas == 0 && dots <= 1 {
            if dots == 1 && is_grouped(typed, '.') {
                self.unclear.get_or_insert(typed.into());
            }
            return Ok(typed.to_string());
        }
        let bad = || format!("{name}: \"{}\" is not a number. Write it with a dot for decimals and without separators, such as 1234.5.", shorten(typed));
        if dots == 0 && is_grouped(typed, ',') {
            let value = typed.replace(',', "");
            if commas == 1 {
                self.unclear.get_or_insert(typed.into());
                self.notes.push(format!("{name}: {typed} was read as {value}. If the comma is a decimal mark, write {}.", typed.replace(',', ".")));
            }
            return Ok(value);
        }
        let (marks, last) = if typed.rfind('.') > typed.rfind(',') { (',', '.') } else { ('.', ',') };
        let (whole, fraction) = typed.rsplit_once(last).ok_or_else(bad)?;
        if whole.is_empty() || fraction.is_empty() || whole.contains(last) || (whole.contains(marks) && !is_grouped(whole, marks)) {
            return Err(bad());
        }
        let value = format!("{}.{fraction}", whole.replace(marks, ""));
        if last == ',' {
            self.decimal_comma.get_or_insert(typed.into());
            self.notes.push(format!("{name}: {typed} was read as {value}."));
        }
        Ok(value)
    }

    /// The number at the start of the text. `zero` allows 0.
    fn number<'a>(&mut self, text: &'a str, field: &Field, zero: bool) -> Result<Number<'a>, String> {
        let name = field.name;
        let shown = shorten(text);
        let invalid = || format!("{name}: \"{shown}\" is not a number with a unit. Enter for example {}, or leave the field empty to calculate it.", field.example);
        let unsigned = text.strip_prefix('+').unwrap_or(text).trim_start();
        if unsigned.starts_with(['-', '\u{2212}', '\u{2013}']) {
            let hint = if name == ELAPSED.name { " To find an earlier amount, enter the later one as remaining_amount and leave start_amount empty." } else { "" };
            return Err(format!("{name} cannot be negative. Enter for example {}.{hint}", field.example));
        }
        let end = unsigned.find(|c: char| !c.is_ascii_digit() && c != '.' && c != ',').unwrap_or(unsigned.len());
        let (typed, rest) = unsigned.split_at(end);
        if !typed.contains(|c: char| c.is_ascii_digit()) {
            return Err(invalid());
        }
        let mut digits = self.decimal(typed, name)?;
        let (exp, rest) = if typed == "10" && (rest.starts_with('^') || is_raised(rest)) {
            digits = "1".into();
            leading_integer(rest.strip_prefix('^').unwrap_or(rest)).ok_or_else(invalid)?
        } else {
            exponent(rest).unwrap_or(("0".into(), rest))
        };
        if rest.trim_start().starts_with(|c: char| c.is_ascii_digit()) && !rest.trim_start().starts_with("1/") {
            return Err(format!("{name}: \"{shown}\" has a space between digits. Enter one number without spaces, such as 5730, then the unit."));
        }
        if rest.trim_start().starts_with([':', '-', '\u{2013}', '\u{2212}', '+', '*', '±', '^']) {
            let hint = if name == ELAPSED.name || name == HALF_LIFE.name { " Write a time as 1 h 30 min, and a period between two dates as its length, such as 45 days." } else { "" };
            return Err(format!("{name}: \"{shown}\" is not one number. Enter a single value without ranges, tolerances or calculations.{hint}"));
        }
        let value: f64 = format!("{digits}e{exp}").parse().unwrap_or(0.0);
        if !digits.contains(|c: char| ('1'..='9').contains(&c)) {
            if zero {
                return Ok(Number { value: 0.0, digits, rest });
            }
            return Err(match name {
                "remaining_amount" => "remaining_amount is 0, but a decay never reaches exactly 0. Enter the smallest amount that can be measured, or a small share such as 0.1%.".into(),
                _ => format!("{name} is 0. Enter a value above 0, or leave the field empty to calculate it."),
            });
        }
        if !(MIN_VALUE..=MAX_VALUE).contains(&value) {
            return Err(format!("{name} is out of range. Numbers from {MIN_VALUE:e} to {MAX_VALUE:e} are possible."));
        }
        if exp != "0" {
            digits.clear();
        }
        Ok(Number { value, digits, rest })
    }

    fn amount(&mut self, text: &str, field: &Field) -> Result<(Amount, String), String> {
        let name = field.name;
        let n = self.number(text, field, false)?;
        let label = n.rest.split_whitespace().collect::<Vec<_>>().join(" ").replace('\u{3bc}', "µ");
        let lower = label.to_lowercase();
        let shown = shorten(text);
        if label.starts_with('/') {
            return Err(format!("{name}: \"{shown}\" is not one number. Write a fraction as a decimal number, such as 0.5 for 1/2."));
        }
        if let Some(unit) = Unit::find(&label) {
            // M is molar and not a time.
            unit.map_err(|e| format!("{name}: {e}"))?;
            return Err(format!("{name}: \"{shown}\" is a time. Enter an amount here, such as {}. Times belong in elapsed_time and half_life.", field.example));
        }
        if lower == "ph" || lower == "db" || lower.starts_with("log") || label.contains('°') {
            return Err(format!("{name}: {label} does not halve in a decay, because this scale does not start at 0 or is logarithmic. Enter an amount, a concentration or an activity."));
        }
        if ["%", "percent", "pct"].contains(&lower.as_str()) {
            return Ok((Amount { value: n.value, label: "%".into(), scale: None }, n.digits));
        }
        let words: Vec<&str> = lower.split(' ').collect();
        if ["decayed", "gone", "lost", "eliminated", "used"].iter().any(|w| words.contains(w)) {
            return Err(format!("{name}: \"{shown}\" is the amount that is gone. Enter what is left, which is the start amount minus the decayed amount, or a share such as 75% decayed in remaining_amount."));
        }
        if label.contains('%') || label.contains(|c: char| !(c.is_alphanumeric() || " /·.-²³⁻¹()^".contains(c))) || words.iter().any(|w| w.starts_with(|c: char| c.is_ascii_digit())) {
            return Err(format!("{name}: \"{shown}\" is not one number with a unit. Enter for example {}.", field.example));
        }
        // One spelling: "ug/ml" is "µg/mL".
        let tidy = |s: &str| {
            let s = s.strip_suffix("/ml").map(|r| format!("{r}/mL")).or_else(|| s.strip_suffix("/l").map(|r| format!("{r}/L"))).or_else(|| s.strip_suffix("/dl").map(|r| format!("{r}/dL"))).unwrap_or_else(|| s.to_string());
            match (s.strip_prefix("mcg"), s.strip_prefix('u')) {
                (Some(r), _) if r.is_empty() || r.starts_with('/') => format!("µ{}", s.replacen("mc", "", 1)),
                (_, Some(r)) if ["g", "g/L", "g/mL", "g/dL", "mol", "mol/L", "Ci", "M", "L", "l"].contains(&r) => format!("µ{r}"),
                _ => s,
            }
        };
        let label = match tidy(&label).as_str() {
            "ml" => "mL".to_string(),
            "µl" => "µL".into(),
            "lbs" => "lb".into(),
            other => other.to_string(),
        };
        let scale = AMOUNTS.iter().find_map(|(kind, units)| units.iter().find(|(u, _)| *u == label).map(|(_, size)| (*kind, *size)));
        Ok((Amount { value: n.value, label, scale }, n.digits))
    }

    pub fn start_amount(&mut self, input: &str) -> Result<Option<Amount>, String> {
        let Some(text) = self.text(input, &START)? else { return Ok(None) };
        let (a, _) = self.amount(text, &START)?;
        if a.label == "%" && a.value > 100.0 {
            return Err(format!("start_amount: {} is more than 100%. Enter 100%, or the amount in a unit such as mg.", a.text()));
        }
        Ok(Some(a))
    }

    pub fn remaining_amount(&mut self, input: &str) -> Result<Option<Remaining>, String> {
        let field = &REMAINING;
        let Some(text) = self.text(input, field)? else { return Ok(None) };
        // "20 mg left", "75% decayed"
        let lower = text.to_ascii_lowercase();
        let word = |words: &[&str]| words.iter().find_map(|w| lower.strip_suffix(w).filter(|r| r.ends_with([' ', '%'])).and_then(|r| text.get(..r.len()))).map(str::trim_end);
        if let Some(share) = word(&["decayed", "gone", "lost", "eliminated"]) {
            if share.ends_with('%') || share.to_ascii_lowercase().ends_with("percent") {
                let (a, digits) = self.amount(share, field)?;
                let left = remainder(&digits, a.value) / 100.0;
                if left <= 0.0 {
                    return Err(format!("remaining_amount: {} decayed leaves nothing, but a decay never reaches exactly 0. Enter a share below 100%, such as 99.9% decayed.", a.text()));
                }
                self.notes.push(format!("{} decayed means that {} remains.", a.text(), show::near_whole(left * 100.0, false)));
                return Ok(Some(Remaining::Share { left, gone: a.value / 100.0, percent: None }));
            }
        }
        let left = word(&["left", "remaining", "remains", "remain"]);
        let text = left.unwrap_or(text);
        if let Some((a, b)) = text.split_once('/') {
            let whole = |s: &str| Some(s.trim()).filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())).and_then(|s| s.parse::<f64>().ok());
            if let (Some(a), Some(b)) = (whole(a), whole(b)) {
                if a == 0.0 || b == 0.0 || a > b || a / b < MIN_VALUE {
                    return Err(format!("remaining_amount: {} is not a possible share. Enter a fraction above 0 and up to 1, such as 1/8.", shorten(text)));
                }
                self.notes.push(format!("{} was read as the share of the start amount that remains, which is {}.", shorten(text), show::percent(a / b * 100.0)));
                return Ok(Some(Remaining::Share { left: a / b, gone: (b - a) / b, percent: None }));
            }
        }
        let (a, digits) = self.amount(text, field)?;
        if a.label != "%" {
            return Ok(Some(Remaining::Amount(a)));
        }
        if a.value > 100.0 {
            return Err(format!("remaining_amount: {} is more than 100%. In a decay the amount only gets smaller.", a.text()));
        }
        Ok(Some(Remaining::Share { left: a.value / 100.0, gone: remainder(&digits, a.value) / 100.0, percent: Some(a.value).filter(|_| left.is_none()) }))
    }

    /// "5 days", "1 h 30 min" or "2.5"
    fn time(&mut self, text: &str, field: &Field, zero: bool) -> Result<Time, String> {
        let name = field.name;
        let shown = shorten(text);
        let mut parts: Vec<(f64, &'static Unit)> = Vec::new();
        let mut rest = text;
        loop {
            let n = self.number(rest, field, zero || !parts.is_empty())?;
            let end = n.rest.find(|c: char| c.is_ascii_digit()).unwrap_or(n.rest.len());
            let (typed, next) = n.rest.split_at(end);
            let mut typed = typed.trim();
            if !next.is_empty() {
                typed = typed.strip_suffix("and").unwrap_or(typed).trim_end().trim_end_matches(',').trim_end();
            }
            if typed.is_empty() {
                if parts.is_empty() && next.is_empty() {
                    return Ok(Time { value: n.value, unit: None, text: show::entered(n.value) });
                }
                return Err(format!("{name}: \"{shown}\" has a number without a unit. Write for example 1 h 30 min."));
            }
            if matches!(typed, "m" | "M") {
                return Err(format!("{name}: \"{shown}\" is unclear, because m could be minutes or months. Write {0} min, {0} months or {0} million years.", show::entered(n.value)));
            }
            let found = Unit::find(typed).ok_or_else(|| time_error(name, &shown, typed))?.map_err(|e| format!("{name}: {e}"))?;
            if parts.last().is_some_and(|(_, u)| u.seconds <= found.seconds) {
                return Err(format!("{name}: \"{shown}\" is not one time. Write the larger unit first, such as 1 h 30 min."));
            }
            parts.push((n.value, found));
            if next.is_empty() {
                break;
            }
            rest = next;
        }
        let first = parts[0].1;
        let value = parts.iter().map(|(v, u)| v * (u.seconds / first.seconds)).sum::<f64>();
        if value == 0.0 && !zero {
            return Err(format!("{name} is 0. Enter a value above 0, or leave the field empty to calculate it."));
        }
        let text = parts.iter().map(|(v, u)| format!("{} {}", show::entered(*v), if *v == 1.0 { u.singular } else { u.plural })).collect::<Vec<_>>().join(" ");
        Ok(Time { value, unit: Some(first), text })
    }

    pub fn elapsed_time(&mut self, input: &str) -> Result<Option<Elapsed>, String> {
        let field = &ELAPSED;
        let Some(text) = self.text(input, field)? else { return Ok(None) };
        let lower = text.to_ascii_lowercase();
        let count = ["half-lives", "half lives", "halflives", "half-life", "half life"].iter().find_map(|w| lower.strip_suffix(w)).and_then(|r| text.get(..r.len()));
        if let Some(count) = count {
            let n = self.number(count.trim_end(), field, true)?;
            if !n.rest.trim().is_empty() {
                return Err(format!("elapsed_time: \"{}\" is not a number of half-lives. Enter for example 3 half-lives.", shorten(text)));
            }
            return Ok(Some(Elapsed::Count(n.value)));
        }
        if rate_unit(text).and_then(Unit::find).is_some() {
            return Err(format!("elapsed_time: \"{}\" is a rate. Enter a decay constant as half_life, and a time such as {} here.", shorten(text), field.example));
        }
        self.time(text, field, true).map(|t| Some(Elapsed::Time(t)))
    }

    /// Also takes a decay constant ("0.132 per year") or a mean lifetime ("mean 8267 years").
    pub fn half_life(&mut self, input: &str) -> Result<Option<Time>, String> {
        let field = &HALF_LIFE;
        let Some(text) = self.text(input, field)? else { return Ok(None) };
        let lower = text.to_ascii_lowercase();
        let mean = ["mean lifetime", "mean life", "mean", "tau", "τ"].iter().find_map(|w| lower.strip_prefix(w)).and_then(|r| text.get(text.len() - r.len()..));
        if let Some(mean) = mean {
            let t = self.time(mean.trim_start_matches([' ', '=', ':']), field, false)?;
            let value = t.value * LN_2;
            let text = show::time(value, t.unit);
            self.notes.push(format!("{} was read as the mean lifetime, so the half-life is {} × ln 2 = {text}.", t.text, t.text));
            return Ok(Some(Time { value, unit: t.unit, text }));
        }
        if let Some(unit_text) = rate_unit(text) {
            let n = self.number(text, field, false)?;
            let shown = shorten(text);
            let typed = n.rest.trim();
            if typed.contains('%') || typed.to_ascii_lowercase().contains("percent") {
                return Err(format!("half_life: \"{shown}\" is unclear, because a loss in percent can mean a decay constant or the loss after one whole period. Instead enter what remains after one period as remaining_amount (such as 95%), the period as elapsed_time (such as 1 year), and leave half_life empty."));
            }
            let bare = matches!(typed.strip_suffix(unit_text).map(|s| s.trim().to_ascii_lowercase()).as_deref(), Some("/" | "per" | "1/")) || typed.starts_with(unit_text);
            let unit = Unit::find(unit_text).filter(|_| bare && !matches!(unit_text, "m" | "M")).ok_or_else(|| {
                format!("half_life: \"{shown}\" is not a decay constant. Enter one as 0.132 per year or 0.132 /year, or the half-life as a time such as {}.", field.example)
            })?.map_err(|e| format!("half_life: {e}"))?;
            let value = LN_2 / n.value;
            let text = show::time(value, Some(unit));
            let rate = format!("{} per {}", show::entered(n.value), unit.long());
            self.notes.push(format!("{rate} was read as the decay constant, so the half-life is ln 2 ÷ {rate} = {text}."));
            return Ok(Some(Time { value, unit: Some(unit), text }));
        }
        self.time(text, field, false).map(Some)
    }
}

/// 100 minus a percentage. With the typed digits, 99.9999999999 leaves 1e-10 exactly.
fn remainder(digits: &str, value: f64) -> f64 {
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let exact = || {
        let scale = 10u128.checked_pow(fraction.len() as u32)?;
        let typed: u128 = format!("{whole}{fraction}").parse().ok()?;
        let left = scale.checked_mul(100)?.checked_sub(typed)?;
        format!("{left}e-{}", fraction.len()).parse::<f64>().ok()
    };
    exact().unwrap_or(100.0 - value)
}

/// The unit in "0.132 /year", "0.132 per year", "0.132 1/year", "0.132 year^-1" or "0.132 year⁻¹".
fn rate_unit(text: &str) -> Option<&str> {
    let text = text.trim();
    for end in ["^-1", "^(-1)", "⁻¹", "-1"] {
        if let Some(r) = text.strip_suffix(end) {
            let r = r.trim_end();
            let start = r.char_indices().rev().take_while(|(_, c)| c.is_alphabetic()).last().map(|(i, _)| i)?;
            return r.get(start..);
        }
    }
    let after = text.rsplit_once('/').map(|(_, b)| b).or_else(|| text.rsplit_once(" per ").map(|(_, b)| b))?;
    Some(after.trim())
}

fn time_error(name: &str, shown: &str, typed: &str) -> String {
    let hint = if typed.contains('%') || AMOUNTS.iter().any(|(_, units)| units.iter().any(|(u, _)| *u == typed)) { " That is an amount and not a time." } else { "" };
    format!("{name}: \"{shown}\" is not a time.{hint} Use a number with s, min, h, days, weeks, months, years, thousand years, million years, billion years, ms, µs (or us) or ns, such as 1.5 h or 1 h 30 min, without other words.")
}
