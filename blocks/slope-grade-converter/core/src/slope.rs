//! Reads one slope: percent, per mille, degrees, a ratio, or a length per length.

use crate::parse::{cleaned, decimal, is_number, length, length_unit, shorten, written, Length, Style};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Order {
    RiseToRun,
    RunToRise,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reading {
    /// Rise over the second length, which is the run or the slope length.
    Over(f64),
    Degrees(f64),
}

#[derive(Debug, PartialEq)]
pub struct Slope {
    /// Without the sign.
    pub reading: Reading,
    pub is_down: bool,
    pub shown: String,
    /// The two parts of a ratio, for the words that say which is the rise.
    pub ratio: Option<Ratio>,
}

#[derive(Debug, PartialEq)]
pub struct Ratio {
    pub rise: String,
    pub run: String,
    /// Only the parameter says which part is the rise.
    pub by_order: bool,
}

const PERCENT: [&str; 4] = ["per cent", "percent", "pct", "%"];
const PER_MILLE: [&str; 6] = ["per thousand", "per mille", "permille", "promille", "per mil", "‰"];
const DEGREES: [&str; 4] = ["degrees", "degree", "deg", "°"];

const HELP: &str = "Write a slope as 5%, 5 deg, 50‰, 1:20, 4/12 or 1/4 in per ft.";

fn strip_unit<'a>(s: &'a str, units: &[&str]) -> Option<&'a str> {
    units.iter().find_map(|u| s.strip_suffix(u)).map(str::trim_end)
}

/// What stands between the two parts of a ratio.
#[derive(Clone, Copy, PartialEq)]
enum Between {
    /// 1:20 and 1 to 20, whose order differs between trades.
    Colon,
    /// 1 in 20 and 1/4 in per ft.
    Per,
    /// 4/12.
    Slash,
}

/// The place of an "in" that means "to each", as in "1 in 20", and not inches.
fn between_in(s: &str) -> Option<usize> {
    s.match_indices("in")
        .filter(|(i, _)| {
            let before = s[..*i].chars().next_back();
            let after = &s[i + 2..];
            before.is_some_and(|c| !c.is_alphabetic()) && after.trim_start().starts_with(is_number)
        })
        .map(|(i, _)| i)
        .last()
}

fn split(s: &str) -> Result<Option<(&str, Between, &str)>, String> {
    if let Some((a, b)) = s.split_once(':') {
        if b.contains(':') {
            return Err("has more than one colon. Write a ratio with two numbers, such as 1:20".into());
        }
        return Ok(Some((a, Between::Colon, b)));
    }
    if let Some((a, b)) = s.split_once(" per ") {
        return Ok(Some((a, Between::Per, b)));
    }
    if let Some((a, b)) = s.split_once(" to ") {
        return Ok(Some((a, Between::Colon, b)));
    }
    if let Some(i) = between_in(s) {
        return Ok(Some((&s[..i], Between::Per, &s[i + 2..])));
    }
    // The slash of 1/4 in/ft, not that of 1/4.
    if let Some((i, _)) = s.match_indices('/').find(|(i, _)| s[..*i].trim_end().chars().next_back().is_some_and(|c| !c.is_ascii_digit())) {
        return Ok(Some((&s[..i], Between::Per, &s[i + 1..])));
    }
    if s.contains('/') && s.chars().all(|c| is_number(c) || matches!(c, ' ' | '/')) {
        let (a, b) = s.split_once('/').unwrap_or((s, ""));
        if b.contains('/') {
            return Err("has more than one slash. Write the ratio with a colon, such as 4 1/2:12".into());
        }
        // "4 1/2" is a number and not a ratio.
        if !a.trim().contains(' ') {
            return Ok(Some((a, Between::Slash, b)));
        }
    }
    Ok(None)
}

#[derive(PartialEq)]
enum Kind {
    Number,
    Length,
    Horizontal,
    Vertical,
}

struct Side {
    value: f64,
    kind: Kind,
    length: Length,
}

/// One part of a ratio.
fn side(text: &str, between: Between, is_second: bool, notes: &mut Vec<String>) -> Result<Side, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("has a ratio with one part missing. Write two numbers, such as 1:20".into());
    }
    // "per ft" is "per 1 ft".
    if is_second && between == Between::Per {
        if let Some((unit, factor)) = length_unit(text.trim_end_matches('.')) {
            return Ok(Side { value: factor, kind: Kind::Length, length: Length { value: factor, unit: Some((unit, factor)), shown: format!("1 {unit}") } });
        }
    }
    for (names, kind) in [(["horizontal", "h"], Kind::Horizontal), (["vertical", "v"], Kind::Vertical)] {
        if let Some(number) = strip_unit(text, &names) {
            if let Ok((n, "")) = written(number) {
                let value = n.value(Style::Plain, notes)?;
                return Ok(Side { value, kind, length: Length { value, unit: None, shown: number.to_string() } });
            }
        }
    }
    if between == Between::Slash {
        let value = decimal(text, Style::Plain, notes)?;
        return Ok(Side { value, kind: Kind::Number, length: Length { value, unit: None, shown: text.to_string() } });
    }
    let l = length(text, notes)?;
    Ok(Side { value: l.value, kind: if l.unit.is_some() { Kind::Length } else { Kind::Number }, length: l })
}

/// "4°45'49\"" after the degrees.
fn minutes(degrees: &str, rest: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let bad = || "has an angle that cannot be read. Write 4.76 deg, or degrees, minutes and seconds as 4°45'49\"".to_string();
    let whole = |s: &str| s.trim().parse::<u32>().ok().filter(|_| s.trim().bytes().all(|b| b.is_ascii_digit())).map(f64::from).ok_or_else(bad);
    let mut part = |s: &str| -> Result<f64, String> {
        let s = s.trim();
        if s.is_empty() || !s.chars().all(is_number) {
            return Err(bad());
        }
        let v = decimal(s, Style::Plain, notes)?;
        if v < 60.0 { Ok(v) } else { Err("has an angle with 60 or more minutes or seconds".into()) }
    };
    let (m, s) = match rest.split_once('\'') {
        Some((m, "")) => (part(m)?, 0.0),
        Some((m, s)) => (whole(m).and_then(|_| part(m))?, part(s.trim().strip_suffix('"').ok_or_else(bad)?)?),
        None => return Err(bad()),
    };
    Ok(whole(degrees)? + m / 60.0 + s / 3600.0)
}

/// The errors complete `"text" ...`.
fn read(s: &str, order: Order, notes: &mut Vec<String>) -> Result<(Reading, Option<Ratio>), String> {
    let mut s = s;
    let mut is_pitch = false;
    while let Some(r) = ["grade", "slope", "gradient", "incline", "pitch"].iter().find_map(|w| {
        let r = s.strip_suffix(w).filter(|r| r.ends_with(' ')).or_else(|| s.strip_prefix(w).filter(|r| r.starts_with(' ')))?;
        is_pitch |= *w == "pitch";
        Some(r)
    }) {
        s = r.trim();
    }
    let s = s.trim_end_matches('.');

    // A number with a unit.
    for (units, unit) in [(&PER_MILLE[..], "‰"), (&PERCENT[..], "%"), (&DEGREES[..], "°")] {
        let Some(number) = strip_unit(s, units) else { continue };
        let (n, rest) = written(number)?;
        if !rest.trim().is_empty() {
            return Err("has more than one value or extra text. Write one value".into());
        }
        // 1/4% is a quarter of a percent, but 4/12% is probably a ratio.
        if n.digits.is_empty() && n.denominator > 8 {
            return Err(format!("could be the ratio {number} or a part of 1{unit}. Leave out the unit for the ratio, or write a decimal number"));
        }
        let v = n.value(Style::Plain, notes)?;
        return Ok((match unit { "%" => Reading::Over(v / 100.0), "‰" => Reading::Over(v / 1000.0), _ => Reading::Degrees(v) }, None));
    }
    if let Some((d, rest)) = s.split_once('°').or_else(|| s.split_once("deg")) {
        return Ok((Reading::Degrees(minutes(d, rest, notes)?), None));
    }

    // "2:1 (H:V)" says the order after the numbers.
    let mut label = None;
    let bare = s.replace(['(', ')'], " ");
    let mut s = bare.trim();
    for (text, o) in [("h:v", Order::RunToRise), ("v:h", Order::RiseToRun)] {
        if let Some(r) = s.strip_suffix(text).or_else(|| s.strip_prefix(text)) {
            (s, label) = (r.trim(), Some(o));
        }
    }

    if let Some((a, between, b)) = split(s)? {
        // "4 to 12 degrees" and "5:8%" ended in the units above; "5% to 8" ends here.
        if a.contains(['%', '‰']) {
            return Err("has more than one value. Write one value".into());
        }
        let (first, second) = (side(a, between, false, notes)?, side(b, between, true, notes)?);
        let by_letter = match (&first.kind, &second.kind) {
            (Kind::Horizontal, Kind::Vertical) => Some(Order::RunToRise),
            (Kind::Vertical, Kind::Horizontal) => Some(Order::RiseToRun),
            (Kind::Number, Kind::Number) | (Kind::Length, Kind::Length) => None,
            (Kind::Horizontal | Kind::Vertical, _) | (_, Kind::Horizontal | Kind::Vertical) => return Err("needs one H (horizontal) and one V (vertical), such as 2H:1V".into()),
            // "1 in 20 ft" is an inch or a foot in 20 ft; "1 in 20 in" is the same either way.
            (Kind::Number, Kind::Length) if between == Between::Per => {
                let (n, l) = (&first.length.shown, &second.length.shown);
                let (unit, factor) = second.length.unit.unwrap_or(("ft", 1.0));
                if unit != "in" {
                    return Err(format!("could be {n} in or {n} {unit} for each {l}. Write {n} in per {l}, or {n} {unit} per {l}"));
                }
                let run = second.length.value / factor;
                return finish(first.value, run, Ratio { rise: format!("{n} in"), run: l.clone(), by_order: false }, is_pitch);
            }
            _ => return Err("has a unit on only one side. Write a unit on both, such as 1 in per 4 ft, or on neither, such as 1:48".into()),
        };
        if between == Between::Slash && order == Order::RunToRise {
            return Err(format!("is written with a slash, which means rise over run, but ratio_order is run_to_rise. Write {}:{} for run to rise, or change ratio_order to rise_to_run", a.trim(), b.trim()));
        }
        if between == Between::Per && order == Order::RunToRise {
            notes.push("This way of writing always has the rise first, so ratio_order was not used.".into());
        }
        let by_order = between == Between::Colon && by_letter.or(label).is_none();
        let o = by_letter.or(label).unwrap_or(if by_order { order } else { Order::RiseToRun });
        let (rise, run) = if o == Order::RiseToRun { (first, second) } else { (second, first) };
        if between == Between::Slash && matches!(b.trim(), "2" | "4" | "8" | "16") && rise.value < run.value {
            notes.push(format!("{s} was read as a ratio. For inches in each foot, write {} in per ft.", s.replace(' ', "")));
        }
        return finish(rise.value, run.value, Ratio { rise: rise.length.shown, run: run.length.shown, by_order }, is_pitch);
    }

    // Everything else is an error, except 0.
    if let Some((a, b)) = s.split_once('-') {
        if !a.is_empty() && [a, b].iter().all(|p| p.trim().bytes().all(|c| c.is_ascii_digit())) {
            return Err(format!("could be the ratio {0}:{1} or a range from {0} to {1}. Write {0}:{1} for the ratio, or one value with a unit", a.trim(), b.trim()));
        }
    }
    let (n, rest) = written(s)?;
    let rest = rest.trim();
    if rest.is_empty() {
        let v = n.value(Style::Plain, notes)?;
        if v == 0.0 {
            return Ok((Reading::Over(0.0), None));
        }
        let more = if v < 1.0 { format!(". If it is rise divided by run, write {}%", crate::show(v * 100.0, 2)) } else { String::new() };
        return Err(format!("has no unit. Write {s}% (percent), {s} deg (degrees), {s}‰ (per mille) or a ratio such as 1:{s}{more}"));
    }
    if length(s, &mut Vec::new()).is_ok() {
        return Err("is a length, not a slope. Enter lengths as rise, run or slope_length".into());
    }
    if ["grad", "grads", "gon", "gons", "g"].contains(&rest) {
        return Err(format!("could mean degrees (\"Grad\" in German) or gradians (400 in a circle). Write {0} deg for degrees; for gradians, multiply by 0.9 and write deg", n.digits));
    }
    Err(format!("has \"{}\" where a unit should be", shorten(rest)))
}

fn finish(rise: f64, run: f64, ratio: Ratio, is_pitch: bool) -> Result<(Reading, Option<Ratio>), String> {
    // As a word, "1/4 pitch" is rise over the whole span: 6 in 12.
    if is_pitch && ratio.run != "12" && ratio.run != "12 in" && ratio.run != "1 ft" {
        return Err("is unclear: a pitch such as 1/4 can be rise over run, or rise over the whole width of the roof (1/4 is then 6/12). Write it as rise over 12, such as 4/12".into());
    }
    if run == 0.0 {
        return Err("has a run of 0. That is vertical, and a vertical line has no grade".into());
    }
    Ok((Reading::Over(rise / run), Some(ratio)))
}

/// None if the text is empty.
pub fn slope(text: &str, order: Order, notes: &mut Vec<String>) -> Result<Option<Slope>, String> {
    let s = cleaned("slope", text)?;
    if s.is_empty() {
        return Ok(None);
    }
    let (is_down, unsigned) = match s.strip_prefix('-') {
        Some(r) => (true, r.trim_start()),
        None => (false, s.strip_prefix('+').unwrap_or(&s).trim_start()),
    };
    let (reading, ratio) = read(unsigned, order, notes).map_err(|e| {
        let help = if e.contains("Write") || e.contains("Enter") || e.contains("vertical") { String::new() } else { format!(" {HELP}") };
        format!("slope: \"{}\" {e}.{help}", shorten(&s))
    })?;
    Ok(Some(Slope { reading, is_down, shown: s, ratio }))
}
