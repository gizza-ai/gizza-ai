//! Reads the entries. What could mean two things is refused, or read one way with a note.
use crate::{hz_text, Entry, Kind, Options, HZ_MAX, HZ_MIN, MAX_CENTS, MAX_CHARS, MAX_ENTRIES};

const EXAMPLES: &str = "Write a note with its octave (A4, F#3, Bb2), a frequency (440 Hz) or a MIDI number (MIDI 69).";
const TUNING_ELSEWHERE: &str = "put the frequency of A in the A4 tuning (a4)";
/// Longest number that is read; more digits are a mistake.
const MAX_NUMBER: usize = 20;

/// Characters that could reorder or hide the text of a message.
fn is_invisible(c: char) -> bool {
    matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}')
}

/// For messages: at most 40 characters of what was written.
fn quote(text: &str) -> String {
    let shown: String = text.chars().filter(|c| !c.is_control() && !is_invisible(*c)).take(40).collect();
    let more = if text.chars().count() > 40 { "..." } else { "" };
    format!("\"{shown}{more}\"")
}

/// `a, b and c`, at most 5 of them.
pub fn list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] if items.len() <= 5 => format!("{} and {last}", first.join(", ")),
        _ => format!("{} and {} more", items[..4].join(", "), items.len() - 4),
    }
}

/// Unicode signs to their plain forms. ♭ stays apart from the letter b until the note is read.
fn normalize(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '♯' | '＃' => out.push('#'),
            '𝄪' => out.push_str("##"),
            '𝄫' => out.push_str("♭♭"),
            '♮' | '\u{feff}' => {}
            '−' | '–' | '—' | '‐' | '‑' => out.push('-'),
            '’' | '′' => out.push('\''),
            '\r' => out.push('\n'),
            '\n' | '\t' => out.push(c),
            c if c.is_whitespace() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// `1,500` and `442,5`: a separator, a decimal comma or two entries.
fn check_commas(text: &str) -> Result<(), String> {
    for word in text.split_whitespace() {
        for part in word.split(';') {
            let mut pieces = part.split(',').peekable();
            while let Some(piece) = pieces.next() {
                let plain = |s: &str| s.starts_with(|c: char| c.is_ascii_digit()) && s.chars().all(|c| c.is_ascii_digit() || c == '.');
                let Some(next) = pieces.peek() else { break };
                if plain(piece) && next.starts_with(|c: char| c.is_ascii_digit()) {
                    return Err(format!(
                        "{} can be read in more than one way. Use a point for decimals (442.5), no separator for thousands (1500), and a space after the comma between two entries (440, 880).",
                        quote(part)
                    ));
                }
            }
        }
    }
    Ok(())
}

fn is_digits(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| c.is_ascii_digit())
}

/// `1 500`: one number with a space for thousands, or two entries.
fn check_spaced_thousands(words: &[&str]) -> Result<(), String> {
    let first = words[0];
    if !is_digits(first) || first.len() > 3 || first.starts_with('0') {
        return Ok(());
    }
    let mut joined = first.to_string();
    let mut count = 1;
    for word in &words[1..] {
        let digits = word.chars().take_while(char::is_ascii_digit).count();
        if digits != 3 {
            break;
        }
        joined += &word[..digits]; // ASCII digits, so a character boundary
        count += 1;
        if word.len() > digits || joined.len() > 12 {
            break;
        }
    }
    let whole = joined.parse::<f64>().unwrap_or(f64::INFINITY);
    if count > 1 && whole <= HZ_MAX {
        return Err(format!(
            "{} could be {whole} or {count} entries. Write {whole} without the space, or put commas between the entries: {}.",
            quote(&words[..count].join(" ")),
            words[..count].join(", ")
        ));
    }
    Ok(())
}

/// Splits `440hz` into 440 and `hz`.
fn split_number(word: &str) -> (&str, &str) {
    let end = word.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(word.len());
    word.split_at(end)
}

fn number(text: &str, shown: &str) -> Result<f64, String> {
    if text.len() > MAX_NUMBER {
        return Err(format!("The number in {} is too long: at most {MAX_NUMBER} digits.", quote(shown)));
    }
    if text.matches('.').count() > 1 {
        return Err(format!("{} has more than one decimal point. Write 1046.5 for a number with decimals.", quote(shown)));
    }
    text.parse().map_err(|_| unreadable(shown))
}

fn unreadable(word: &str) -> String {
    format!("Could not read {}. {EXAMPLES}", quote(word))
}

fn is_cents(unit: &str) -> bool {
    matches!(unit.to_lowercase().as_str(), "cents" | "cent" | "ct" | "c" | "¢")
}

/// Factor to Hz.
fn unit_factor(unit: &str) -> Result<Option<f64>, String> {
    Ok(match unit.to_lowercase().as_str() {
        "hz" | "hertz" => Some(1.0),
        "khz" | "k" => Some(1000.0),
        "mhz" => return Err(format!("{} could mean megahertz or millihertz. Use Hz or kHz.", quote(unit))),
        _ => None,
    })
}

struct Words<'a> {
    words: Vec<&'a str>,
    at: usize,
}

impl<'a> Words<'a> {
    fn peek(&self) -> Option<&'a str> {
        self.words.get(self.at).copied()
    }
    fn next(&mut self) -> Option<&'a str> {
        let word = self.peek();
        self.at += word.is_some() as usize;
        word
    }
}

pub fn parse(input: &str, options: &Options) -> Result<(Vec<Entry>, Vec<String>), String> {
    if input.chars().count() > MAX_CHARS {
        return Err(format!("The input is too long: at most {MAX_CHARS} characters."));
    }
    // "C#4 / Db4" is one entry.
    let text = normalize(input).split('/').map(|part| part.trim_matches(' ')).collect::<Vec<_>>().join("/");
    check_commas(&text)?;

    let mut reader = Reader { options, entries: Vec::new(), notes: Vec::new(), bare: Vec::new() };
    for segment in text.split([',', ';', '\n', '\t']) {
        let mut words = Words { words: segment.split_whitespace().collect(), at: 0 };
        while words.peek().is_some() {
            reader.entry(&mut words)?;
            if reader.entries.len() > MAX_ENTRIES {
                return Err(format!("Too many entries: at most {MAX_ENTRIES} at a time."));
            }
        }
    }
    if reader.entries.is_empty() {
        return Err(format!("The input is empty. {EXAMPLES}"));
    }
    reader.finish()
}

struct Reader<'a> {
    options: &'a Options,
    entries: Vec<Entry>,
    notes: Vec<String>,
    /// Numbers without a unit that could be MIDI numbers.
    bare: Vec<String>,
}

impl Reader<'_> {
    fn entry(&mut self, words: &mut Words) -> Result<(), String> {
        check_spaced_thousands(&words.words[words.at..])?;
        let Some(word) = words.next() else { return Ok(()) };
        if word.contains('=') || words.peek().is_some_and(|w| w.starts_with('=')) {
            return Err(format!(
                "{} looks like a tuning. For that, {TUNING_ELSEWHERE} and write only the notes or frequencies here.",
                quote(word)
            ));
        }
        let lower = word.to_ascii_lowercase();
        let (mut entry, rest) = if let Some(after) = lower.strip_prefix("midi") {
            (self.midi(after, word, words)?, "")
        } else if word.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
            (self.frequency(word, words)?, "")
        } else if word.starts_with(['+', '-']) {
            return Err(format!(
                "{} has a sign but no note before it. A frequency must be positive, and cents follow their note: A4 +20 cents.",
                quote(word)
            ));
        } else {
            self.note(word, words)?
        };
        self.cents(&mut entry, rest, words)?;
        self.entries.push(entry);
        Ok(())
    }

    /// `after` is what follows "midi" in the same word.
    fn midi(&self, after: &str, word: &str, words: &mut Words) -> Result<Entry, String> {
        let mut digits = after.trim_start_matches([':', '#']).to_string();
        while digits.is_empty() {
            match words.next() {
                Some(w) if ["note", "number", "#"].contains(&w.to_ascii_lowercase().as_str()) => {}
                Some(w) => digits = w.trim_start_matches('#').to_string(),
                None => return Err(format!("{} needs a number from 0 to 127 after it: MIDI 69.", quote(word))),
            }
        }
        let shown = format!("MIDI {digits}");
        if !digits.chars().all(|c| c.is_ascii_digit() || c == '.') {
            return Err(format!("{} needs a number from 0 to 127 after \"MIDI\": MIDI 69.", quote(&shown)));
        }
        let value = number(&digits, &shown)?;
        if value > 127.0 {
            return Err(format!("{} is out of range: MIDI note numbers go from 0 to 127. For a frequency write {value} Hz.", quote(&shown)));
        }
        Ok(Entry { text: format!("MIDI {value}"), kind: Kind::Midi, value, name: String::new(), cents: 0.0 })
    }

    fn frequency(&mut self, word: &str, words: &mut Words) -> Result<Entry, String> {
        let (digits, mut unit) = split_number(word);
        // "440+20cents": the sign starts the cents, but the plain form is clearer.
        if unit.starts_with(['+', '-']) {
            return Err(format!("Could not read {}. Write 440 Hz +20 cents, or separate the entries with commas.", quote(word)));
        }
        let value = number(digits, word)?;
        if unit.is_empty() {
            if let Some(next) = words.peek() {
                if unit_factor(next)?.is_some() || is_cents(next) && !next.eq_ignore_ascii_case("c") {
                    unit = next;
                    words.at += 1;
                }
            }
        }
        if !unit.is_empty() && is_cents(unit) {
            return Err(format!("{digits} cents needs a note and a sign: A4 +{digits} cents or A4 -{digits} cents."));
        }
        let factor = match unit {
            "" => 1.0,
            _ => unit_factor(unit)?.ok_or_else(|| unreadable(word))?,
        };
        let hz = value * factor;
        if unit.is_empty() && is_digits(digits) && value <= 127.0 {
            if self.entries.last().is_some_and(|e| e.kind == Kind::Midi) {
                return Err(format!(
                    "After a MIDI number, {digits} could be MIDI {digits} or {digits} Hz. Write \"MIDI {digits}\" or \"{digits} Hz\"."
                ));
            }
            if value == 0.0 {
                return Err("0 is not a frequency. For MIDI note number 0 write \"MIDI 0\".".into());
            }
            self.bare.push(digits.to_string());
        }
        if !(HZ_MIN..=HZ_MAX).contains(&hz) {
            return Err(format!("{} is outside the range of {HZ_MIN} to {HZ_MAX} Hz.", quote(word)));
        }
        // "1.500" may be meant as 1500, "261.626" is an ordinary table value.
        if factor == 1.0 && value < 20.0 && digits.split('.').nth(1).is_some_and(|d| d.len() == 3) {
            let whole = digits.replace('.', "");
            self.notes.push(format!("{digits} was read as {}, with a decimal point. For {whole} Hz write {whole}.", hz_text(hz)));
        }
        Ok(Entry { text: hz_input(hz), kind: Kind::Hz, value: hz, name: String::new(), cents: 0.0 })
    }

    /// A note, and what follows it in the same word (cents).
    fn note<'w>(&mut self, word: &'w str, words: &mut Words) -> Result<(Entry, &'w str), String> {
        let (note, rest) = match word.split_once('/') {
            None => read_note(word, words.peek(), self.options)?,
            // C#4/Db4, or C#/Db4 as in most tables.
            Some((first, second)) => {
                let (second, rest) = read_note(second, words.peek(), self.options)?;
                let first = match first.ends_with(|c: char| c.is_ascii_digit()) {
                    true => first.to_string(),
                    false => format!("{first}{}", second.octave),
                };
                let (first, leftover) = read_note(&first, None, self.options)?;
                if first.midi != second.midi || !leftover.is_empty() {
                    return Err(format!("{} joins two different notes. Separate them with a comma.", quote(word)));
                }
                (first, rest)
            }
        };
        if note.octave < 0 {
            let up = note.name.replace('-', "");
            self.notes.push(format!("{0} was read as octave {1}. If the dash only separates, write {up}.", note.name, note.octave));
        }
        // "A4 432" is probably a tuning.
        if note.midi == 69 && rest.is_empty() {
            if let Some(next) = words.peek() {
                let (digits, unit) = split_number(next);
                let hz: f64 = digits.parse().unwrap_or(0.0);
                if (crate::A4_MIN..=crate::A4_MAX).contains(&hz) && (unit.is_empty() || unit.eq_ignore_ascii_case("hz")) {
                    self.notes.push(format!("\"{0} {digits}\" was read as two entries, the note {0} and {digits} Hz. To tune {0} to {digits} Hz, {TUNING_ELSEWHERE}.", note.name));
                }
            }
        }
        let entry = Entry { text: note.name.clone(), kind: Kind::Note, value: f64::from(note.midi), name: note.name, cents: 0.0 };
        Ok((entry, rest))
    }

    /// An optional `+20 cents` after the entry; `rest` is the part glued to a note.
    fn cents(&self, entry: &mut Entry, rest: &str, words: &mut Words) -> Result<(), String> {
        let mut signed = rest.to_string();
        if signed.is_empty() {
            match words.peek() {
                Some(w) if w.starts_with(['+', '-']) => signed = w.to_string(),
                _ => return Ok(()),
            }
            words.at += 1;
        }
        let shown = format!("{} {signed}", entry.text);
        if signed == "+" || signed == "-" {
            match words.next() {
                Some(w) if w.starts_with(|c: char| c.is_ascii_digit() || c == '.') => signed += w,
                _ => return Err(range_or_cents(&shown)),
            }
        }
        let (digits, mut unit) = split_number(&signed[1..]); // after an ASCII sign
        if digits.is_empty() {
            return Err(range_or_cents(&shown));
        }
        if unit.is_empty() {
            // A lone "c" could be the note C without its octave.
            match words.peek() {
                Some(w) if is_cents(w) && !w.eq_ignore_ascii_case("c") => {
                    unit = w;
                    words.at += 1;
                }
                _ => {
                    return Err(format!(
                        "{} has a number without a unit. Write {} {signed} cents for a small change in pitch, or separate the entries with commas. Semitones are not read.",
                        quote(&format!("{} {signed}", entry.text)),
                        entry.text
                    ))
                }
            }
        }
        if !is_cents(unit) {
            return Err(format!("Could not read {}. Only cents can follow a note: A4 +20 cents.", quote(&format!("{} {signed}", entry.text))));
        }
        let size = number(digits, &signed)?;
        if size > MAX_CENTS {
            return Err(format!("{signed} is too much: at most {MAX_CENTS} cents, one octave, up or down."));
        }
        let sign = if signed.starts_with('-') { '-' } else { '+' };
        entry.cents = if sign == '-' { -size } else { size };
        entry.text = format!("{} {sign}{size} cents", entry.text);
        Ok(())
    }

    fn finish(mut self) -> Result<(Vec<Entry>, Vec<String>), String> {
        if let Some(first) = self.bare.first() {
            let midi: f64 = first.parse().unwrap_or(0.0);
            let meaning = format!("{}, {}", self.options.name(midi as i32, self.options.flats), hz_text(self.options.hz(midi)));
            let numbers = if self.bare.len() == 1 { "the MIDI note number" } else { "MIDI note numbers" };
            let was = if self.bare.len() == 1 { "was" } else { "were" };
            self.notes.push(format!("{} {was} read as Hz. For {numbers}, write \"MIDI {first}\" ({meaning}).", list(&self.bare)));
        }
        self.notes.dedup();
        if self.notes.len() > 10 {
            let more = self.notes.len() - 10;
            self.notes.truncate(10);
            self.notes.push(format!("{more} more entries were read in the same ways."));
        }
        Ok((self.entries, self.notes))
    }
}

/// Echo of a frequency: every digit that was given, without float noise.
fn hz_input(hz: f64) -> String {
    format!("{} Hz", crate::round(hz, 9))
}

fn range_or_cents(shown: &str) -> String {
    format!("Could not read {}. Ranges are not supported: list the notes, separated by commas. For cents write A4 +20 cents.", quote(shown))
}

#[derive(Debug)]
struct Note {
    name: String,
    octave: i32,
    midi: i32,
}

/// Reads a note at the start of the word; also returns what is left of the word.
fn read_note<'w>(word: &'w str, next: Option<&str>, options: &Options) -> Result<(Note, &'w str), String> {
    if let Some(error) = other_systems(word, options) {
        return Err(error);
    }
    let mut chars = word.char_indices().peekable();
    let letter = chars.next().map_or(' ', |(_, c)| c.to_ascii_uppercase());
    let step = match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return Err(unreadable(word)),
    };
    let (mut sharps, mut flats) = (0, 0);
    let mut name = letter.to_string();
    while let Some(&(_, c)) = chars.peek() {
        match c {
            '#' => sharps += 1,
            'x' => sharps += 2,
            'b' | '♭' => flats += 1,
            'B' => {
                return Err(format!("{} is unclear: a flat is a small b (Ab3), and two notes need a comma between them (A3, B3).", quote(word)))
            }
            _ => break,
        }
        name += match c {
            '#' => "#",
            'x' => "##",
            _ => "b",
        };
        chars.next();
    }
    if sharps + flats > 2 || sharps > 0 && flats > 0 {
        return Err(format!("{} has accidentals that do not go together: use #, ##, b or bb.", quote(word)));
    }
    let rest = &word[chars.peek().map_or(word.len(), |&(i, _)| i)..];
    let unsigned = rest.strip_prefix('-').unwrap_or(rest);
    let count = unsigned.chars().take_while(char::is_ascii_digit).count();
    if count == 0 {
        if !rest.is_empty() && !rest.starts_with(['+', '-']) {
            return Err(unreadable(word));
        }
        let hint = match next {
            Some(n) if is_digits(n) && n.len() <= 2 => format!("write {name}{n} without a space"),
            _ => format!("write {name}{}, for example", options.middle_c),
        };
        return Err(format!("{} has no octave, so its frequency is unknown: {hint}.", quote(word)));
    }
    let (digits, after) = unsigned.split_at(count);
    let negative = unsigned.len() < rest.len();
    // The lowest octave of MIDI: -1 if middle C is C4.
    let lowest = options.middle_c - 5;
        if count > 2 {
        return Err(format!(
            "{} is not a note: {digits} is no octave. Write {name}{} for a note or {digits} Hz for a frequency. For a tuning, {TUNING_ELSEWHERE}.",
            quote(word),
            options.middle_c
        ));
    }
    let size = digits.parse::<i32>().unwrap_or(0); // one or two digits
    let octave = if negative { -size } else { size };
    if octave < lowest {
        return Err(format!(
            "{} is unclear: {name}{} if the dash only separates, but octave {octave} is below MIDI note 0. The lowest octave is {lowest}.",
            quote(word),
            -octave
        ));
    }
    name += &octave.to_string();
    if after.starts_with(['#', 'b', '♭', 'x']) {
        return Err(format!("{}: write the sharp or flat before the octave, as in A#4 or Ab4.", quote(word)));
    }
    if !after.is_empty() && !after.starts_with(['+', '-']) {
        return Err(format!("Could not read {}. Put a comma or a space between entries. {EXAMPLES}", quote(word)));
    }
    let midi = 12 * (octave - options.middle_c + 5) + step + sharps - flats;
    Ok((Note { name, octave, midi }, after))
}

/// Note names of other systems, which must not be taken for scientific pitch notation.
fn other_systems(word: &str, options: &Options) -> Option<String> {
    let letters: String = word.chars().take_while(|c| c.is_ascii_alphabetic()).collect::<String>().to_ascii_lowercase();
    let solfege = [("do", "C"), ("ut", "C"), ("re", "D"), ("mi", "E"), ("fa", "F"), ("sol", "G"), ("so", "G"), ("la", "A"), ("si", "B"), ("ti", "B")];
    if let Some((_, letter)) = solfege.iter().find(|(name, _)| *name == letters) {
        return Some(format!(
            "{} is a solfege name: write {letter} and the octave, such as {letter}{}. French octave numbers are one lower: la3 is A4.",
            quote(word),
            options.middle_c
        ));
    }
    let mut chars = word.chars();
    if matches!(chars.next(), Some('H' | 'h')) && chars.next().is_none_or(|c| c.is_ascii_digit() || "#b♭-".contains(c)) {
        return Some(format!("{} is a German note name: write B for H, and Bb for the German B.", quote(word)));
    }
    if word.starts_with(|c: char| c.is_ascii_alphabetic()) && word.ends_with('\'') {
        return Some(format!("{} looks like Helmholtz notation, which is not read. Middle C, c', is C{} here.", quote(word), options.middle_c));
    }
    None
}
