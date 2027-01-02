//! sleep-cycle-calc core: bedtimes or wake-up times around whole sleep cycles.
//! Clock arithmetic in minutes. There is no date and no clock here: the caller gives the time.
mod duration;
mod time;
#[cfg(test)]
mod tests;

pub use time::{clock_12, clock_24};

/// Longest value that is read, in characters, without the spaces around it.
pub const MAX_CHARS: usize = 40;
pub const DEFAULT_CYCLE: i32 = 90;
pub const DEFAULT_FALL_ASLEEP: i32 = 15;
const DAY: i32 = 24 * 60;
/// CDC, "About Sleep": adults of 18 to 60 years need 7 or more hours.
const ENOUGH: i32 = 7 * 60;
/// Sleep Foundation, "Stages of Sleep" (cycles of 70 to 120 minutes, about 90 on average, four to
/// six a night) and "Sleep Latency" (10 to 20 minutes); Cleveland Clinic, "Sleep" (7 to 9 hours).
pub const ABOUT: &str = "These times come from averages, not from facts about you: a sleep cycle takes about 90 minutes but varies from 70 to 120, most people have four to six a night, falling asleep usually takes 10 to 20 minutes, and most adults need 7 to 9 hours of sleep.";

/// Every value as text. Empty means not given.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input<'a> {
    pub wake_time: &'a str,
    pub bedtime: &'a str,
    pub cycle_length: &'a str,
    pub fall_asleep: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Wake,
    Bed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub cycles: i32,
    /// Minutes after midnight.
    pub time: i32,
    /// Days from the day of the time that was given: -1, 0 or 1.
    pub day_shift: i32,
    pub day: &'static str,
    pub minutes_asleep: i32,
    pub enough: bool,
}

#[derive(Clone, Debug)]
pub struct Answer {
    /// What was given. The choices are the other kind.
    pub given: Kind,
    pub time: i32,
    pub cycle: i32,
    pub fall_asleep: i32,
    /// The earliest time first.
    pub choices: Vec<Choice>,
    pub summary: String,
    pub notes: Vec<String>,
}

/// Spaces and invisible marks come along when text is copied.
fn trim(text: &str) -> &str {
    let hidden = |c: char| matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    text.trim_matches(|c: char| c.is_whitespace() || hidden(c))
}

fn value<'a>(name: &str, text: &'a str) -> Result<&'a str, String> {
    let text = trim(text);
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{name}: this is longer than {MAX_CHARS} characters. Write one value, such as {}.", if name.ends_with("time") { "6:30 AM" } else { "90 min" }));
    }
    Ok(text)
}

pub fn calculate(input: &Input) -> Result<Answer, String> {
    let wake = value("wake_time", input.wake_time)?;
    let bed = value("bedtime", input.bedtime)?;
    let cycle = value("cycle_length", input.cycle_length)?;
    let fall_asleep = value("fall_asleep", input.fall_asleep)?;
    let mut notes = Vec::new();
    let (given, time) = match (wake.is_empty(), bed.is_empty()) {
        (false, true) => (Kind::Wake, time::read(Kind::Wake, wake, &mut notes)?),
        (true, false) => (Kind::Bed, time::read(Kind::Bed, bed, &mut notes)?),
        (true, true) => return Err("Give the time to wake up (wake_time, such as 6:30 AM) or the time you go to bed (bedtime, such as 23:00).".into()),
        (false, false) => return Err("Both wake_time and bedtime are filled in. Give one of them and leave the other empty: it is what this tool calculates.".into()),
    };
    let cycle = if cycle.is_empty() { DEFAULT_CYCLE } else { duration::cycle(cycle, &mut notes)? };
    let fall_asleep = if fall_asleep.is_empty() { DEFAULT_FALL_ASLEEP } else { duration::fall_asleep(fall_asleep, &mut notes)? };

    let mut choices: Vec<Choice> = (3..=6).map(|cycles| choice(given, time, cycles, cycle, fall_asleep)).collect();
    if given == Kind::Wake {
        choices.reverse();
    }
    let enough: Vec<String> = choices.iter().filter(|c| c.enough).map(|c| both(c.time)).collect();
    let enough = match enough.as_slice() {
        [first @ .., last] if !first.is_empty() => format!("{} or {last}", first.join(", ")),
        one => one.concat(),
    };
    let summary = match given {
        Kind::Wake => format!("To wake up at {}, be in bed by {enough} for 7 hours of sleep or more.", both(time)),
        Kind::Bed => format!("If you go to bed at {}, wake up at {enough} for 7 hours of sleep or more.", both(time)),
    };
    Ok(Answer { given, time, cycle, fall_asleep, choices, summary, notes })
}

fn choice(given: Kind, time: i32, cycles: i32, cycle: i32, fall_asleep: i32) -> Choice {
    let minutes_asleep = cycles * cycle;
    let moved = match given {
        Kind::Wake => time - minutes_asleep - fall_asleep,
        Kind::Bed => time + minutes_asleep + fall_asleep,
    };
    let (time, day_shift) = (moved.rem_euclid(DAY), moved.div_euclid(DAY));
    let day = match day_shift {
        0 if given == Kind::Wake && time == 0 => "midnight, as that day starts",
        0 if given == Kind::Wake && time < 5 * 60 => "the same day, after midnight",
        0 => "the same day",
        1 => "the next day",
        _ if time >= 18 * 60 => "the evening before",
        _ => "the day before",
    };
    Choice { cycles, time, day_shift, day, minutes_asleep, enough: minutes_asleep >= ENOUGH }
}

/// `21:15 (9:15 PM)`
pub fn both(time: i32) -> String {
    format!("{} ({})", clock_24(time), clock_12(time))
}

/// `7 h 30 min`
pub fn hours(minutes: i32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

impl Answer {
    /// The result as text, for the page.
    pub fn report(&self) -> String {
        let mut out = format!("{}\n\n{}\n", self.summary, if self.given == Kind::Wake { "Be in bed by:" } else { "Wake up at:" });
        for c in &self.choices {
            out += &format!("{}, {}: {} cycles, {} asleep{}\n", both(c.time), c.day, c.cycles, hours(c.minutes_asleep), if c.enough { " ✓" } else { "" });
        }
        out += &format!("✓ = 7 hours or more\n\nCounted with {} min per cycle and {} min to fall asleep.", self.cycle, self.fall_asleep);
        if !self.notes.is_empty() {
            out += "\n\nNotes:";
            for n in &self.notes {
                out += &format!("\n- {n}");
            }
        }
        out + "\n\n" + ABOUT
    }
}
