//! Calculates with durations and clock times, in exact fractions of a second.
mod calc;
mod lex;
mod rows;
mod show;
mod value;
#[cfg(test)]
mod tests;

pub use calc::{calculate, Answer, Item, Outcome};
pub use show::{clock, clock_12, day, day_words, decimal, hms, short, words};

/// Seconds, as an exact fraction
pub type Q = num_rational::BigRational;

pub const MAX_CHARS: usize = 20_000;
pub const MAX_VALUES: usize = 1000;
pub const MAX_FACTORS: usize = 50;

pub(crate) fn int(n: i64) -> Q {
    Q::from_integer(n.into())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Auto,
    Durations,
    Between,
    Clock,
}

impl Mode {
    pub const KEYS: [&'static str; 4] = ["auto", "durations", "between", "clock"];

    pub fn read(text: &str) -> Result<Mode, String> {
        Ok(match text.trim().to_lowercase().as_str() {
            "" | "auto" => Mode::Auto,
            "durations" => Mode::Durations,
            "between" => Mode::Between,
            "clock" => Mode::Clock,
            _ => return Err(format!("mode: \"{}\" is not known. Use auto, durations, between or clock.", gizza_ai_number_text::shorten(text, 30))),
        })
    }
}

/// What 1:30 means as a duration
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    HoursMinutes,
    MinutesSeconds,
}

impl Format {
    pub const KEYS: [&'static str; 2] = ["h:mm", "mm:ss"];

    pub fn read(text: &str) -> Result<Format, String> {
        Ok(match text.trim().to_lowercase().as_str() {
            "" | "h:mm" | "hh:mm" => Format::HoursMinutes,
            "mm:ss" | "m:ss" => Format::MinutesSeconds,
            _ => return Err(format!("colon_format: \"{}\" is not known. Use h:mm or mm:ss.", gizza_ai_number_text::shorten(text, 30))),
        })
    }
}

/// Notes of one kind are shown once, with the number of other places.
#[derive(Debug, Default)]
pub(crate) struct Notes(Vec<(&'static str, String, usize)>);

impl Notes {
    fn add(&mut self, kind: &'static str, text: String) {
        match self.0.iter_mut().find(|n| n.0 == kind) {
            Some(n) if n.1 == text => {}
            Some(n) => n.2 += 1,
            None => self.0.push((kind, text, 0)),
        }
    }

    fn has(&self, kind: &str) -> bool {
        self.0.iter().any(|n| n.0 == kind)
    }

    fn list(self) -> Vec<String> {
        self.0.into_iter().map(|(_, text, more)| match more {
            0 => text,
            1 => format!("{text} The same goes for 1 more place."),
            n => format!("{text} The same goes for {n} more places."),
        }).collect()
    }
}
