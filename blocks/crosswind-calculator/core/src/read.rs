//! Reads the three fields. Only the forms listed in the errors are accepted.

use gizza_ai_number_text::{plain, shorten};

/// Per field.
pub const MAX_CHARS: usize = 200;
pub const MAX_RUNWAYS: usize = 20;

const WIND_FORMS: &str = "Write the direction it comes from in degrees, then the speed, such as \"300 at 20\", \"300/20\", \"300 at 20 gusting 30\", \"300 at 10 m/s\", \"30020KT\", \"30020G30KT\" or \"VRB05KT\".";
const RUNWAY_FORMS: &str = "Write a number from 1 to 36, with L, R or C if it has one, such as 27, 09L or 09/27. Put a comma between several runways.";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Unit {
    Knots,
    MetresPerSecond,
    KilometresPerHour,
    MilesPerHour,
}

impl Unit {
    pub const ALL: [Unit; 4] = [Unit::Knots, Unit::MetresPerSecond, Unit::KilometresPerHour, Unit::MilesPerHour];

    pub fn name(self) -> &'static str {
        match self {
            Unit::Knots => "kt",
            Unit::MetresPerSecond => "m/s",
            Unit::KilometresPerHour => "km/h",
            Unit::MilesPerHour => "mph",
        }
    }

    /// About 100 kt in every unit. It also catches speed and direction in the wrong order.
    pub fn max(self) -> f64 {
        match self {
            Unit::Knots => 100.0,
            Unit::MetresPerSecond => 51.0,
            Unit::KilometresPerHour => 185.0,
            Unit::MilesPerHour => 115.0,
        }
    }

    fn read(word: &str) -> Option<Unit> {
        Some(match word {
            "kt" | "kts" | "kn" | "knot" | "knots" => Unit::Knots,
            "m/s" | "mps" => Unit::MetresPerSecond,
            "km/h" | "kmh" | "kph" => Unit::KilometresPerHour,
            "mph" | "mi/h" => Unit::MilesPerHour,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Speed {
    pub steady: f64,
    pub gust: Option<f64>,
    pub unit: Unit,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wind {
    /// In hundredths of a degree. None if it is variable, or calm without a direction.
    pub direction: Option<i64>,
    pub speed: Speed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Runway {
    /// `09L`, or `093.1°` for an exact heading.
    pub label: String,
    /// In hundredths of a degree.
    pub heading: i64,
    pub exact: bool,
}

/// `none` is for callers that must send every field.
pub fn filled(text: &str) -> bool {
    let t = text.trim();
    !t.is_empty() && !t.eq_ignore_ascii_case("none")
}

/// Small letters and single spaces, without quotes around it, one mark at the end and the
/// name of the field in front. Line breaks stay.
fn tidy(text: &str, field: &str, names: &[&str]) -> Result<String, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("The {field} is longer than {MAX_CHARS} characters."));
    }
    let hidden = |c: char| matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}');
    let text: String = text.chars().filter(|c| !hidden(*c)).map(|c| if c.is_whitespace() && c != '\n' { ' ' } else { c }).collect();
    let lines: Vec<String> = text.trim().split('\n').map(|l| l.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")).collect();
    let text = lines.join("\n").to_lowercase();
    let quotes = ['"', '\'', '“', '”', '„', '‘', '’', '`'];
    let mut t = text.trim_matches(quotes).trim();
    t = t.strip_suffix(['.', ',', '?']).unwrap_or(t).trim_end();
    Ok(without_name(t, names).trim_matches(quotes).trim().to_string())
}

/// `Runway: 27`, `runway 27` and `RWY27` are 27.
fn without_name<'a>(text: &'a str, names: &[&str]) -> &'a str {
    for name in names {
        if let Some(rest) = text.strip_prefix(name) {
            if !rest.starts_with(|c: char| c.is_alphabetic()) {
                let rest = rest.trim_start();
                return rest.strip_prefix(':').unwrap_or(rest).trim_start();
            }
        }
    }
    text
}

/// Takes the longest start of `rest` that fits.
fn take<'a>(rest: &mut &'a str, fits: impl Fn(char) -> bool) -> &'a str {
    let end = rest.find(|c| !fits(c)).unwrap_or(rest.len());
    let (start, after) = rest.split_at(end);
    *rest = after;
    start
}

fn eat(rest: &mut &str, options: &[&str]) -> bool {
    for o in options {
        if let Some(after) = rest.strip_prefix(o) {
            *rest = after;
            return true;
        }
    }
    false
}

/// `20`, `020` or `12.5`, as hundredths, and how many digits are before the point.
fn number(rest: &mut &str) -> Option<(i64, usize)> {
    let whole = take(rest, |c| c.is_ascii_digit());
    if whole.is_empty() || whole.len() > 6 {
        return None;
    }
    let mut value = whole.parse::<i64>().ok()? * 100;
    if let Some(after) = rest.strip_prefix('.') {
        *rest = after;
        let part = take(rest, |c| c.is_ascii_digit());
        value += match part.len() {
            1 => part.parse::<i64>().ok()? * 10,
            2 => part.parse::<i64>().ok()?,
            _ => return None,
        };
    }
    Some((value, whole.len()))
}

fn degree_sign(rest: &mut &str) {
    *rest = rest.trim_start();
    if eat(rest, &["°", "º", "degrees", "degree", "deg"]) {
        *rest = rest.trim_start();
    }
}

pub fn wind(input: &str, notes: &mut Vec<String>) -> Result<Wind, String> {
    let shown = shorten(input.trim(), 40);
    let text = tidy(input, "wind", &["wind"])?;
    let unread = || format!("\"{shown}\" could not be read as a wind. {WIND_FORMS}");
    if text.contains(',') {
        return Err(format!("\"{shown}\" has a comma. Use a point for decimals, such as \"300 at 12.5\", and \"gusting\" for a gust, such as \"300 at 20 gusting 30\"."));
    }
    if text == "calm" {
        return Ok(Wind { direction: None, speed: Speed { steady: 0.0, gust: None, unit: Unit::Knots } });
    }
    let mut rest = text.as_str();
    let mut metar = false;
    let steady;
    let mut direction = None;
    if eat(&mut rest, &["vrb", "variable"]) {
        rest = rest.trim_start();
        eat(&mut rest, &["at", "/"]);
        rest = rest.trim_start();
        steady = number(&mut rest).ok_or_else(unread)?.0;
    } else {
        let (first, digits) = number(&mut rest).ok_or_else(unread)?;
        let whole = first / 100;
        if digits > 3 {
            // dddff or dddfff, where a third digit is only for 100 and more
            metar = true;
            let size = if digits == 5 { 100 } else { 1000 };
            if digits == 4 || first % 100 != 0 || (digits == 6 && whole % size < 100) {
                return Err(unread());
            }
            direction = Some(whole / size * 100);
            steady = whole % size * 100;
        } else {
            degree_sign(&mut rest);
            let slash = eat(&mut rest, &["/"]);
            if !slash && !eat(&mut rest, &["at"]) {
                return Err(unread());
            }
            rest = rest.trim_start();
            if slash && digits < 3 {
                return Err(format!("In \"{shown}\" the direction before the slash must have three digits, as in \"090/15\": from 90 degrees, with a speed of 15. Or write it as \"90 at 15\"."));
            }
            direction = Some(first);
            steady = number(&mut rest).ok_or_else(unread)?.0;
            if digits < 3 && (100..=3600).contains(&first) {
                let d = plain(first as f64 / 100.0, 12);
                notes.push(format!("The wind direction {d} was read as {d}°, not as {}°.", plain(first as f64 / 10.0, 12)));
            }
        }
    }
    let (gust, unit) = gust_and_unit(rest, &shown).ok_or_else(unread)??;
    if metar && unit.is_none() {
        return Err(format!("\"{shown}\" has no unit. Add KT, MPS or KMH, as in \"30020KT\", or write it as \"300 at 20\"."));
    }
    if direction.is_some_and(|d| d > 36_000) {
        return Err(format!("The wind direction in \"{shown}\" is above 360 degrees. {WIND_FORMS}"));
    }
    let used = unit.unwrap_or(Unit::Knots);
    for speed in [Some(steady), gust].into_iter().flatten() {
        if speed as f64 > used.max() * 100.0 {
            return Err(format!(
                "The speed {} {} in \"{shown}\" is above the limit of {} {}. The direction comes first, then the speed, such as \"300 at 20\".",
                plain(speed as f64 / 100.0, 12), used.name(), used.max(), used.name()
            ));
        }
    }
    if let Some(g) = gust {
        if steady == 0 {
            return Err(format!("\"{shown}\" has a gust but a steady speed of 0. To calculate only the gust, write it as the speed, as in \"300 at 20\"."));
        }
        if g <= steady {
            return Err(format!("The gust in \"{shown}\" must be above the steady speed. Write the full speed of the gust, such as \"300 at 20 gusting 30\"."));
        }
    }
    if steady > 0 {
        if unit.is_none() {
            notes.push("The speed has no unit, so it was read as knots (kt).".into());
        }
        if direction == Some(0) {
            direction = Some(36_000);
            notes.push("The wind direction 0 was read as north, 360°.".into());
        }
    }
    let speed = Speed { steady: steady as f64 / 100.0, gust: gust.map(|g| g as f64 / 100.0), unit: used };
    Ok(Wind { direction, speed })
}

type Tail = (Option<i64>, Option<Unit>);

/// What follows the steady speed: `kt`, `G30`, `G30KT`, `kt gusting 30 kt` or nothing.
/// None if it is anything else.
fn gust_and_unit(mut rest: &str, shown: &str) -> Option<Result<Tail, String>> {
    let word = |rest: &mut &str| {
        *rest = rest.trim_start();
        let w = take(rest, |c| c.is_ascii_alphabetic() || c == '/').to_string();
        *rest = rest.trim_start();
        w
    };
    let mut next = word(&mut rest);
    let before = Unit::read(&next);
    if before.is_some() {
        next = word(&mut rest);
    }
    if next.is_empty() {
        return rest.is_empty().then_some(Ok((None, before)));
    }
    if !matches!(next.as_str(), "g" | "gust" | "gusts" | "gusting") {
        return None;
    }
    if next != "g" && eat(&mut rest, &["to "]) {
        rest = rest.trim_start();
    }
    let gust = number(&mut rest)?.0;
    let last = word(&mut rest);
    let after = Unit::read(&last);
    if !rest.is_empty() || (after.is_none() && !last.is_empty()) {
        return None;
    }
    if let (Some(a), Some(b)) = (before, after) {
        if a != b {
            return Some(Err(format!("\"{shown}\" has two units, {} and {}. Write the wind and the gust in the same unit.", a.name(), b.name())));
        }
    }
    Some(Ok((Some(gust), before.or(after))))
}

const RUNWAY_NAMES: [&str; 3] = ["runways", "runway", "rwy"];

/// The number of a runway and its letter, `l`, `r`, `c` or none.
fn end(item: &str, whole: &str) -> Result<(i64, Option<char>), String> {
    let shown = shorten(item, 20);
    let unread = || {
        let place = if item == whole { String::new() } else { format!(" in \"{}\"", shorten(whole, 20)) };
        format!("\"{shown}\"{place} could not be read as a runway. {RUNWAY_FORMS}")
    };
    let mut rest = item;
    let digits = take(&mut rest, |c| c.is_ascii_digit());
    rest = rest.trim_start();
    let mut letters = rest.chars();
    let side = match (letters.next(), letters.next()) {
        (None, _) => None,
        (Some(c @ ('l' | 'r' | 'c')), None) => Some(c),
        _ => return Err(unread()),
    };
    if digits.is_empty() {
        return Err(unread());
    }
    match digits.parse::<i64>() {
        Ok(0) => Err(format!("There is no runway \"{shown}\": numbers go from 1 to 36, and north is runway 36.")),
        Ok(n @ 1..=36) if digits.len() <= 2 => Ok((n, side)),
        Ok(n @ 1..=360) => Err(format!(
            "\"{shown}\" is not a runway number: these have one or two digits, from 1 to 36. If {n} is the heading in degrees, write {n} in the heading field (0 to 360) and leave the runway empty or \"none\"."
        )),
        _ => Err(format!("\"{shown}\" is not a runway number: these go from 1 to 36. A heading in degrees belongs in the heading field (0 to 360).")),
    }
}

fn label(number: i64, side: Option<char>) -> String {
    format!("{number:02}{}", side.map_or(String::new(), |c| c.to_ascii_uppercase().to_string()))
}

pub fn runways(input: &str, notes: &mut Vec<String>) -> Result<Vec<Runway>, String> {
    let text = tidy(input, "list of runways", &RUNWAY_NAMES)?;
    let mut ends = Vec::new();
    for item in text.split([',', ';', '\n']) {
        let item = without_name(item.trim(), &RUNWAY_NAMES);
        if item.is_empty() {
            return Err(format!("There is an empty place in the list of runways. {RUNWAY_FORMS}"));
        }
        let Some((a, b)) = item.split_once('/') else {
            ends.push(end(item, item)?);
            continue;
        };
        let (a, b) = (end(a.trim(), item)?, end(b.trim(), item)?);
        let other = (
            (a.0 + 17) % 36 + 1,
            a.1.map(|c| match c {
                'l' => 'r',
                'r' => 'l',
                c => c,
            }),
        );
        if b != other {
            return Err(format!(
                "\"{}\" is not one runway: the other end of {} is {}. Put a comma between different runways, such as \"09, 18\".",
                shorten(item, 20).to_uppercase(), label(a.0, a.1), label(other.0, other.1)
            ));
        }
        ends.extend([a, b]);
    }
    let mut found: Vec<Runway> = Vec::new();
    let mut twice: Vec<String> = Vec::new();
    for (number, side) in ends {
        let label = label(number, side);
        if !found.iter().any(|r| r.label == label) {
            found.push(Runway { label, heading: number * 1000, exact: false });
        } else if !twice.contains(&label) {
            twice.push(label);
        }
    }
    if found.len() > MAX_RUNWAYS {
        return Err(format!("There are {} runways, and the limit is {MAX_RUNWAYS}. 09/27 counts as two.", found.len()));
    }
    if !twice.is_empty() {
        notes.push(format!("Entered more than once and shown once: {}.", twice.join(", ")));
    }
    Ok(found)
}

pub fn heading(input: &str, notes: &mut Vec<String>) -> Result<Runway, String> {
    let shown = shorten(input.trim(), 40);
    let text = tidy(input, "heading", &["runway heading", "heading"])?;
    let unread = || format!("\"{shown}\" could not be read as a heading. Write one number of degrees from 0 to 360, with a point for at most two decimals, such as 274 or 274.3. Several runways go in the runway field, by their numbers.");
    let mut rest = text.as_str();
    let (value, digits) = number(&mut rest).ok_or_else(unread)?;
    let after = rest.len();
    degree_sign(&mut rest);
    if !rest.is_empty() || value > 36_000 {
        return Err(unread());
    }
    if digits < 3 && after == 0 && value % 100 == 0 && (100..=3600).contains(&value) {
        let n = value / 100;
        notes.push(format!("The heading {n} was read as {n}°, not as runway {n}. A runway number goes in the runway field."));
    }
    Ok(Runway { label: crate::degrees(value), heading: value, exact: true })
}
