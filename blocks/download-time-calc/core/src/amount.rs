//! Reads a file size or a speed: one number and one unit, with bits and bytes kept apart.
use crate::show::{ratio, symbol, PREFIXES};
use gizza_ai_number_text::{read, shorten, Number};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Signed, Zero};

pub const MAX_CHARS: usize = 60;

/// A remark about how the input was read. With `other`, the sentence ends with the
/// answer for that other reading.
#[derive(Clone, Debug)]
pub struct Note {
    pub text: String,
    pub other: Option<BigRational>,
}

impl Note {
    pub fn plain(text: String) -> Self {
        Note { text, other: None }
    }
}

/// Bits, bits per second or seconds.
#[derive(Clone, Debug)]
pub struct Reading {
    pub value: BigRational,
    /// Given in KiB, MiB, GiB and so on.
    pub iec: bool,
    pub notes: Vec<Note>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Style {
    /// `MB`, `Mb`, `mb`
    Letters { capital_prefix: bool },
    /// `Mbit`, `megabytes`
    Word,
    /// `megs`, `gig`
    Slang,
}

#[derive(Clone, Copy, Debug)]
struct Unit {
    bytes: bool,
    prefix: usize,
    iec: bool,
    style: Style,
}

impl Unit {
    fn bits(self) -> BigRational {
        let base = BigInt::from(if self.iec { 1024 } else { 1000 });
        BigRational::from_integer(base.pow(self.prefix as u32)) * ratio(if self.bytes { 8 } else { 1 })
    }

    /// `megabytes (MB)`, `megabits per second (Mbit/s)`
    fn name(self, per_second: bool) -> String {
        const SI: [&str; 7] = ["", "kilo", "mega", "giga", "tera", "peta", "exa"];
        const IEC: [&str; 7] = ["", "kibi", "mebi", "gibi", "tebi", "pebi", "exbi"];
        let word = if self.iec { IEC[self.prefix] } else { SI[self.prefix] };
        let (plural, short) = if self.bytes { ("bytes", "B") } else { ("bits", "bit") };
        let (long_per, short_per) = if per_second { (" per second", "/s") } else { ("", "") };
        format!("{word}{plural}{long_per} ({}{short}{short_per})", symbol(self.prefix, self.iec))
    }
}

/// The number at the start and the text after it.
pub fn split_number(text: &str) -> (&str, &str) {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let digit = |i: usize| chars.get(i).is_some_and(|(_, c)| c.is_ascii_digit());
    let sign = |i: usize| chars.get(i).is_some_and(|(_, c)| matches!(c, '+' | '-' | '\u{2212}'));
    let mut i = usize::from(sign(0));
    while digit(i) || chars.get(i).is_some_and(|(_, c)| matches!(c, '.' | ',' | '\'' | '\u{2019}')) {
        i += 1;
    }
    // 1e9 B, but not 5 EB
    if i > 0 && digit(i - 1) && chars.get(i).is_some_and(|(_, c)| matches!(c, 'e' | 'E')) {
        let start = i + 1 + usize::from(sign(i + 1));
        if digit(start) {
            i = start;
            while digit(i) {
                i += 1;
            }
        }
    }
    let end = chars.get(i).map_or(text.len(), |(at, _)| *at);
    (&text[..end], text[end..].trim_start())
}

/// A number above zero, with a note if its comma or point has two meanings.
pub fn number(text: &str, whole_input: &str) -> Result<(BigRational, Number, Vec<Note>), String> {
    let shown = shorten(whole_input, 40);
    if text.is_empty() {
        return Err(format!("\"{shown}\" does not start with a number."));
    }
    let number = read(text)?;
    let ends_well = text.ends_with(|c: char| c.is_ascii_digit());
    let mut notes = Vec::new();
    if let Some((whole, fraction)) = text.split_once(',').filter(|(w, f)| !format!("{w}{f}").contains([',', '.', '\''])) {
        if number.alternative.is_none() {
            // 2000,000 is not written like that by anyone who means 2000.
            if fraction.len() > 2 && whole.chars().any(|c| ('1'..='9').contains(&c)) {
                return Err(format!("\"{shown}\" has a comma in an unusual place. Write the number without separators, and a point for decimals, such as 1234.5."));
            }
            notes.push(Note::plain(format!("\"{text}\" was read as {}, with the comma as the decimal mark.", number.plain)));
        }
    }
    if !ends_well {
        return Err(format!("\"{shown}\" has a loose mark after the number. Write it like 4.7."));
    }
    notes.extend(number.note.clone().map(Note::plain));
    let (whole, fraction) = number.plain.split_once('.').unwrap_or((&number.plain, ""));
    let digits: BigInt = format!("{whole}{fraction}").parse().map_err(|_| format!("\"{shown}\" could not be read as a number."))?;
    let value = BigRational::new(digits, BigInt::from(10).pow(fraction.len() as u32));
    if value.is_zero() || value.is_negative() {
        return Err(format!("\"{shown}\" must be more than zero."));
    }
    Ok((value, number, notes))
}

/// Trims, and replaces every run of spaces by one space.
pub fn tidy(text: &str) -> Result<String, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("\"{}\" is longer than {MAX_CHARS} characters. Write one value with its unit.", shorten(text, 40)));
    }
    let hidden = |c: char| matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}');
    Ok(text.trim_matches(|c: char| c.is_whitespace() || hidden(c)).split_whitespace().collect::<Vec<_>>().join(" "))
}

fn unit(text: &str) -> Option<Unit> {
    let lower = text.to_ascii_lowercase();
    if let "meg" | "megs" | "gig" | "gigs" = lower.as_str() {
        return Some(Unit { bytes: false, prefix: if lower.starts_with('m') { 2 } else { 3 }, iec: false, style: Style::Slang });
    }
    let find = |p: &str| PREFIXES.iter().position(|x| x.eq_ignore_ascii_case(p));
    if let Some(front) = lower.strip_suffix('b') {
        let (front, iec) = front.strip_suffix('i').map_or((front, false), |f| (f, true));
        let prefix = find(front).filter(|p| !iec || *p > 0)?;
        let capital_prefix = text.starts_with(|c: char| c.is_ascii_uppercase());
        return Some(Unit { bytes: text.ends_with('B'), prefix, iec, style: Style::Letters { capital_prefix } });
    }
    let single = lower.strip_suffix('s').unwrap_or(&lower);
    let (front, bytes) = match single.strip_suffix("byte") {
        Some(front) => (front, true),
        None => (single.strip_suffix("bit")?, false),
    };
    let (prefix, iec) = match front {
        "kilo" => (1, false),
        "mega" => (2, false),
        "giga" => (3, false),
        "tera" => (4, false),
        "peta" => (5, false),
        "exa" => (6, false),
        "kibi" => (1, true),
        "mebi" => (2, true),
        "gibi" => (3, true),
        "tebi" => (4, true),
        "pebi" => (5, true),
        "exbi" => (6, true),
        _ => match front.strip_suffix('i') {
            Some(p) => (find(p).filter(|p| *p > 0)?, true),
            None => (find(front)?, false),
        },
    };
    Some(Unit { bytes, prefix, iec, style: Style::Word })
}

fn starts_with_digit(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_digit())
}

const SIZE_FORMS: &str = "Write one size with its unit, such as \"50 GB\", \"700 MB\" or \"50 GiB\".";
const SPEED_FORMS: &str = "Write one speed with its unit, such as \"100 Mbit/s\" (internet plans) or \"10 MB/s\" (file copies).";

/// The remark for a unit that does not clearly say bits or bytes, with the other reading.
fn factor_8(shown: &str, used: Unit, why: &str, value: &BigRational, per_second: bool) -> Note {
    let other = Unit { bytes: !used.bytes, ..used };
    Note {
        text: format!("\"{shown}\" was read as {}, {why}. 1 byte is 8 bits: for {}", used.name(per_second), other.name(per_second)),
        other: Some(value * other.bits()),
    }
}

pub fn size(text: &str) -> Result<Reading, String> {
    let text = tidy(text)?;
    let shown = shorten(&text, 40);
    let (front, rest) = split_number(&text);
    if front.is_empty() || (starts_with_digit(rest)) {
        return Err(format!("\"{shown}\" is not one size. {SIZE_FORMS}"));
    }
    let (value, _, mut notes) = number(front, &text)?;
    if rest.is_empty() {
        return Err(format!("\"{shown}\" has no unit. Write \"{front} GB\", \"{front} MB\" or \"{front} GiB\"."));
    }
    let Some(mut u) = unit(rest) else {
        if let Ok(Some(_)) = speed_unit(rest) {
            return Err(format!("\"{shown}\" is a speed, not a size. {SIZE_FORMS}"));
        }
        return Err(format!("\"{}\" in \"{shown}\" is not a unit of size that is known here. {SIZE_FORMS} Units are B, kB, MB, GB, TB, PB, EB, KiB, MiB, GiB, TiB, PiB, EiB, and bit, kbit, Mbit, Gbit, Tbit.", shorten(rest, 20)));
    };
    match u.style {
        Style::Slang => {
            u.bytes = true;
            notes.push(factor_8(&shown, u, "as file sizes are given", &value, false));
        }
        Style::Letters { .. } if u.prefix == 0 && !u.bytes => {
            return Err(format!("\"{shown}\" can be bits or bytes. Write \"{front} bytes\" or \"{front} bits\"."));
        }
        Style::Letters { capital_prefix: true } if !u.bytes => notes.push(factor_8(&shown, u, "because of the small b", &value, false)),
        Style::Letters { capital_prefix: false } if !u.bytes => {
            u.bytes = true;
            notes.push(factor_8(&shown, u, "as file sizes are given", &value, false));
        }
        _ => {}
    }
    if u.bytes && !u.iec && u.prefix > 0 {
        let windows = Unit { iec: true, ..u };
        let (si, iec) = (symbol(u.prefix, false), symbol(u.prefix, true));
        let windows_name = if u.prefix == 1 { "K".to_string() } else { si.clone() };
        notes.push(Note {
            text: format!("1 {si}B is 1000{} bytes here. Windows counts in {iec}B (1024{}) but writes {windows_name}B: for a size read in Windows", power(u.prefix), power(u.prefix)),
            other: Some(&value * windows.bits()),
        });
    }
    let value = value * u.bits();
    // 1000 EB
    if value < ratio(1) || value > ratio(8) * BigRational::from_integer(BigInt::from(10).pow(21)) {
        return Err(format!("\"{shown}\" is outside the limits. A size can be from 1 bit to 1000 EB."));
    }
    Ok(Reading { value, iec: u.iec, notes })
}

fn power(prefix: usize) -> &'static str {
    ["", "", "²", "³", "⁴", "⁵", "⁶"][prefix]
}

struct SpeedUnit {
    unit: Unit,
    /// Seconds in `/s`, `/min`, `/h` or `/day`. None if it was left out.
    per: Option<u64>,
    /// The letters say nothing, because they are all capitals: MBPS
    capitals: bool,
}

/// None if this is a size. An error if it is neither.
fn speed_unit(text: &str) -> Result<Option<SpeedUnit>, ()> {
    let lower = text.to_ascii_lowercase();
    let (front, per) = if let Some((front, per)) = text.split_once('/') {
        (front.trim_end(), per.trim_start())
    } else if let Some(at) = lower.find(" per ") {
        // ASCII lower case keeps every byte position.
        (text.get(..at).ok_or(())?, text.get(at + 5..).ok_or(())?)
    } else if lower.ends_with("bps") {
        let at = text.len() - 2;
        (text.get(..at).ok_or(())?, text.get(at..).ok_or(())?)
    } else {
        return unit(text).map(|_| None).ok_or(());
    };
    let seconds = match per.to_ascii_lowercase().as_str() {
        "s" | "sec" | "second" | "ps" => 1,
        "min" | "minute" => 60,
        "h" | "hr" | "hour" => 3600,
        "d" | "day" => 86_400,
        _ => return Err(()),
    };
    let unit = unit(front).ok_or(())?;
    let capitals = matches!(unit.style, Style::Letters { .. }) && !format!("{front}{per}").contains(|c: char| c.is_ascii_lowercase());
    Ok(Some(SpeedUnit { unit, per: Some(seconds), capitals }))
}

pub fn speed(text: &str) -> Result<Reading, String> {
    let text = tidy(text)?;
    let shown = shorten(&text, 40);
    let (front, rest) = split_number(&text);
    let after_slash = rest.strip_prefix(['/', '|', '\\']).map(str::trim_start);
    if after_slash.is_some_and(starts_with_digit) {
        let (second, _) = split_number(after_slash.unwrap_or(""));
        return Err(format!("\"{shown}\" looks like a plan with two speeds: {front} down and {second} up. Enter the one you need: \"{front} Mbit/s\" for a download, \"{second} Mbit/s\" for an upload."));
    }
    if front.is_empty() || starts_with_digit(rest) {
        return Err(format!("\"{shown}\" is not one speed. {SPEED_FORMS}"));
    }
    if rest.contains(|c: char| c.is_ascii_digit()) {
        return Err(format!("\"{shown}\" has more than one number. Enter one speed: for a plan with a download and an upload speed, the one that you need. {SPEED_FORMS}"));
    }
    let (value, _, mut notes) = number(front, &text)?;
    if rest.is_empty() {
        return Err(format!("\"{shown}\" has no unit. Write \"{front} Mbit/s\" (internet plans) or \"{front} MB/s\" (file copies)."));
    }
    let found = match speed_unit(rest) {
        Ok(Some(found)) => found,
        Ok(None) => {
            let unit = unit(rest).ok_or("no unit")?;
            if unit.bytes || matches!(unit.style, Style::Letters { .. }) {
                let symbol = symbol(unit.prefix, unit.iec);
                return Err(format!("\"{shown}\" is an amount, not a speed. Write \"{front} {symbol}bit/s\" for bits (internet plans) or \"{front} {symbol}B/s\" for bytes (file copies)."));
            }
            SpeedUnit { unit, per: None, capitals: false }
        }
        Err(()) => return Err(format!("\"{}\" in \"{shown}\" is not a unit of speed that is known here. {SPEED_FORMS} Also kbit/s, Gbit/s, Tbit/s, kB/s, GB/s, MiB/s, and /min, /h or /day instead of /s.", shorten(rest, 20))),
    };
    let u = found.unit;
    let prefix = symbol(u.prefix, u.iec);
    if found.capitals {
        return Err(format!("\"{shown}\" is all capitals, so it can be bits or bytes, and that is a factor of 8. Write \"{front} {prefix}bit/s\" for bits (internet plans) or \"{front} {prefix}B/s\" for bytes (file copies)."));
    }
    let seconds = found.per.unwrap_or(1);
    let unclear = match u.style {
        Style::Slang => true,
        Style::Letters { capital_prefix } => !u.bytes && !capital_prefix && u.prefix > 0,
        Style::Word => false,
    };
    if unclear {
        if seconds != 1 {
            let per = match seconds { 60 => "min", 3600 => "h", _ => "day" };
            return Err(format!("\"{shown}\" can be bits or bytes, and that is a factor of 8. Write \"{front} {prefix}B/{per}\" for bytes or \"{front} {prefix}bit/{per}\" for bits."));
        }
        notes.push(factor_8(&shown, u, "as internet speeds are sold", &value, true));
    } else if u.bytes && u.prefix > 0 && matches!(u.style, Style::Letters { .. }) && rest.ends_with("Bps") {
        // Written without a slash it is often meant as Mbps.
        notes.push(factor_8(&shown, u, "because of the capital B", &value, true));
    } else if found.per.is_none() {
        notes.push(Note::plain(format!("\"{shown}\" was read as {}.", u.name(true))));
    }
    let value = value * u.bits() / ratio(seconds);
    if value < ratio(1) || value > ratio(1_000_000_000_000_000_000) {
        return Err(format!("\"{shown}\" is outside the limits. A speed can be from 1 bit/s to 1 Ebit/s (1,000,000 Tbit/s)."));
    }
    Ok(Reading { value, iec: u.iec, notes })
}
