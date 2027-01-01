//! Lorem ipsum: placeholder text by paragraphs, sentences, words or characters.
//! The same request always gives the same text, on every platform: the random numbers are
//! integer-only (SplitMix64) and depend on the seed alone.

mod text;
#[cfg(test)]
mod tests;

use text::{Rng, Sentence, Writer};

pub const UNITS: [&str; 4] = ["paragraphs", "sentences", "words", "characters"];
/// The most of each unit per request, in the order of `UNITS`. All come to about 100 KB or less.
pub const LIMITS: [i64; 4] = [200, 1_000, 10_000, 100_000];
pub const MIN_CHARACTERS: i64 = 2;
pub const STARTS: [&str; 3] = ["passage", "opening", "random"];
pub const FORMATS: [&str; 3] = ["plain", "html", "markdown"];
pub const DEFAULT_SEED: i64 = 1;
pub const MAX_SEED: i64 = 4_294_967_295;

/// The standard passage, word for word as on lipsum.com.
pub const PASSAGE: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.";
pub const OPENING: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit.";

#[derive(Debug, Clone, PartialEq)]
pub struct Generated {
    /// The text in the requested format.
    pub text: String,
    pub counts: Counts,
    /// The length of `text` including its tags, for HTML only.
    pub characters_with_tags: Option<usize>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Counts {
    pub words: usize,
    pub sentences: usize,
    pub paragraphs: usize,
    /// Everything in the plain text, as `wc -m` counts it: letters, punctuation, spaces and
    /// the blank lines between paragraphs.
    pub characters: usize,
    pub characters_without_spaces: usize,
}

/// Counts plain text whose paragraphs are separated by a blank line.
pub fn count(plain: &str) -> Counts {
    Counts {
        words: plain.split_whitespace().count(),
        sentences: plain.split_whitespace().filter(|w| w.ends_with('.')).count(),
        paragraphs: plain.split("\n\n").filter(|p| !p.trim().is_empty()).count(),
        characters: plain.chars().count(),
        characters_without_spaces: plain.chars().filter(|c| !c.is_whitespace()).count(),
    }
}

fn choice(name: &str, value: &str, options: &[&'static str]) -> Result<usize, String> {
    options.iter().position(|o| *o == value).ok_or_else(|| {
        let shown: String = value.chars().take(40).collect();
        format!("{name} is \"{shown}\". Use one of: {}.", options.join(", "))
    })
}

/// Reads a whole number typed on the page. Separators are refused, because "1.500" and "1,500"
/// mean 1500 to some people and 1.5 to others.
pub fn whole_number(name: &str, text: &str) -> Result<i64, String> {
    let t = text.trim();
    if t.is_empty() {
        return Err(format!("Enter a {name}: a whole number in digits only, such as 5 or 1500."));
    }
    let digits = t.strip_prefix('-').unwrap_or(t);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        let shown: String = t.chars().take(40).collect();
        return Err(format!("{name} is \"{shown}\". Use a whole number in digits only, without commas, points or units, such as 5 or 1500."));
    }
    // Too long for i64: far over every limit, and reported as such.
    Ok(t.parse().unwrap_or(if t.starts_with('-') { i64::MIN } else { i64::MAX }))
}

/// `start` and `format` may be empty for their defaults, passage and plain.
pub fn generate(n: i64, unit: &str, start: &str, format: &str, seed: i64) -> Result<Generated, String> {
    if unit.is_empty() {
        return Err(format!("Say what to count: {n} of what? Set unit to paragraphs, sentences, words or characters."));
    }
    let unit = choice("unit", unit, &UNITS)?;
    let start = if start.is_empty() { 0 } else { choice("start", start, &STARTS)? };
    let format = if format.is_empty() { 0 } else { choice("format", format, &FORMATS)? };
    let (name, limit) = (UNITS[unit], LIMITS[unit]);
    if n < 1 {
        return Err(format!("count is {n}. Use a whole number from 1 to {limit} for {name}."));
    }
    if n > limit {
        return Err(format!("count is {n}, and the limit is {limit} {name} per request. For more, make several requests that begin with random text (start: random), each with another seed."));
    }
    if unit == 3 && n < MIN_CHARACTERS {
        return Err(format!("The shortest text is {MIN_CHARACTERS} characters, a one-letter word and a full stop. Use a count of {MIN_CHARACTERS} or more."));
    }
    if !(0..=MAX_SEED).contains(&seed) {
        return Err(format!("seed is {seed}. Use a whole number from 0 to {MAX_SEED}."));
    }

    let n = n as usize;
    let mut writer = Writer::new(Rng::new(seed as u64), [PASSAGE, OPENING, ""][start]);
    let mut notes = Vec::new();
    let paragraphs: Vec<Vec<Sentence>> = match unit {
        0 => (0..n).map(|i| writer.paragraph(i == 0 && start == 0)).collect(),
        1 => vec![(0..n).map(|_| writer.sentence()).collect()],
        2 => {
            let (sentences, cut) = text::exact_words(&mut writer, n);
            if cut {
                notes.push(format!("The last sentence was fitted to give exactly {n} {}.", if n == 1 { "word" } else { "words" }));
            }
            vec![sentences]
        }
        _ => {
            let (sentences, fitted) = text::exact_characters(&mut writer, n);
            if fitted {
                let differs = if start == 0 && n < PASSAGE.len() { " Its last words can differ from the standard passage." } else { "" };
                notes.push(format!("The ending was fitted to give exactly {n} characters with whole words and a full stop.{differs}"));
            }
            vec![sentences]
        }
    };
    let blocks: Vec<String> = paragraphs.iter().map(|p| text::join(p)).collect();
    let plain = blocks.join("\n\n");

    if start < 2 && !plain.starts_with("Lorem") {
        notes.push(format!("{n} characters is too short for a sentence that starts with \"Lorem\", so another word was used."));
    }
    // All of it comes from the fixed start, so another seed would change nothing.
    let rest = [PASSAGE, OPENING, ""][start].strip_prefix(plain.trim_end_matches('.'));
    if rest.is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_alphabetic())) {
        notes.push("This is the fixed classic text, which is the same for every seed. For other text, begin with random text (start: random).".into());
    }
    let counts = count(&plain);
    let html = format == 1;
    let text = if html { blocks.iter().map(|b| format!("<p>{b}</p>")).collect::<Vec<_>>().join("\n") } else { plain };
    if html {
        notes.push("The counts are for the text without the <p> tags.".into());
    }
    let characters_with_tags = html.then(|| text.chars().count());
    Ok(Generated { text, counts, characters_with_tags, notes })
}
