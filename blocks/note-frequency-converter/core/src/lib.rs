//! note-frequency-converter core: note names, MIDI numbers and frequencies in twelve-tone equal
//! temperament.
//!
//! f = a4 * 2^((n - 69) / 12), where n is the MIDI number (440 Hz: ISO 16). Octave numbers follow
//! scientific pitch notation: they change between B and C, so Cb4 is B3 and B#3 is C4.
use serde::{Serialize, Serializer};

mod parse;
#[cfg(test)]
mod tests;

pub const MAX_CHARS: usize = 10_000;
pub const MAX_ENTRIES: usize = 500;
pub const A4_MIN: f64 = 300.0;
pub const A4_MAX: f64 = 600.0;
pub const HZ_MIN: f64 = 1.0;
pub const HZ_MAX: f64 = 100_000.0;
pub const MAX_CENTS: f64 = 1200.0;

const SHARPS: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
const FLATS: [&str; 12] = ["C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B"];

#[derive(Clone, Copy)]
pub struct Options {
    /// Frequency of MIDI note 69, the A above middle C.
    pub a4: f64,
    /// Octave number of middle C (MIDI 60): 4 in scientific pitch notation, 3 or 5 by some makers.
    pub middle_c: i32,
    /// Name black keys with flats where the input does not name the note itself.
    pub flats: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { a4: 440.0, middle_c: 4, flats: false }
    }
}

impl Options {
    fn hz(&self, midi: f64) -> f64 {
        self.a4 * ((midi - 69.0) / 12.0).exp2()
    }

    fn midi(&self, hz: f64) -> f64 {
        69.0 + 12.0 * (hz / self.a4).log2()
    }

    fn name(&self, midi: i32, flats: bool) -> String {
        let names = if flats { FLATS } else { SHARPS };
        let octave = midi.div_euclid(12) - 5 + self.middle_c;
        format!("{}{octave}", names[midi.rem_euclid(12) as usize])
    }
}

/// How one entry was written.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Note,
    Midi,
    Hz,
}

/// One entry as read, before the conversion.
struct Entry {
    text: String,
    kind: Kind,
    /// Note number, or Hz for `Kind::Hz`.
    value: f64,
    /// Name as written, in plain characters, for `Kind::Note`.
    name: String,
    cents: f64,
}

#[derive(Debug, Serialize)]
pub struct Row {
    /// The entry as it was read.
    pub input: String,
    #[serde(serialize_with = "six_decimals")]
    pub frequency_hz: f64,
    /// Nearest note.
    pub note: String,
    /// Another name of the same key, if it has a usual one.
    pub same_as: Option<String>,
    /// None outside 0 to 127.
    pub midi: Option<i32>,
    /// From the nearest note to the frequency: positive is sharp, negative is flat.
    pub cents: f64,
    /// The frequency of the nearest note itself.
    #[serde(serialize_with = "six_decimals")]
    pub note_frequency_hz: f64,
}

#[derive(Debug, Serialize)]
pub struct Output {
    pub summary: String,
    pub a4_hz: f64,
    /// Name of MIDI note 60 in this result.
    pub middle_c: String,
    pub results: Vec<Row>,
    pub notes: Vec<String>,
}

fn round(value: f64, decimals: i32) -> f64 {
    let scale = 10f64.powi(decimals);
    // + 0.0 turns -0.0 into 0.0.
    (value * scale).round() / scale + 0.0
}

/// Only on output: rounding twice could change the last digit shown.
fn six_decimals<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_f64(round(*value, 6))
}

/// At most 4 decimals, without trailing zeros.
fn hz_text(hz: f64) -> String {
    format!("{} Hz", round(hz, 4))
}

fn cents_text(cents: f64) -> String {
    match cents {
        c if c > 0.0 => format!("{c:.2} cents sharp"),
        c if c < 0.0 => format!("{:.2} cents flat", -c),
        _ => "in tune".into(),
    }
}

/// `C#4 / Db4`
fn both_names(row: &Row) -> String {
    match &row.same_as {
        Some(other) => format!("{} / {other}", row.note),
        None => row.note.clone(),
    }
}

pub fn convert(input: &str, options: &Options) -> Result<Output, String> {
    if !(A4_MIN..=A4_MAX).contains(&options.a4) {
        return Err(format!(
            "a4 must be from {A4_MIN} to {A4_MAX} Hz, such as 440, 442, 432 or 415. It is the frequency of the A above middle C."
        ));
    }
    let (entries, mut notes) = parse::parse(input, options)?;
    let mut results = Vec::with_capacity(entries.len());
    let mut halfway = Vec::new();
    for entry in &entries {
        let row = convert_one(entry, options)?;
        if row.cents.abs() == 50.0 {
            halfway.push(row.input.clone());
        }
        results.push(row);
    }
    if !halfway.is_empty() {
        notes.push(format!(
            "{} {} halfway between two notes; either name is equally near.",
            parse::list(&halfway),
            if halfway.len() == 1 { "lies" } else { "lie" }
        ));
    }
    let a4_hz = round(options.a4, 6);
    let summary = match results.as_slice() {
        [row] => one_line(row, entries[0].kind),
        rows => format!("{} entries converted with {}.", rows.len(), tuning(options)),
    };
    Ok(Output { summary, a4_hz, middle_c: format!("C{}", options.middle_c), results, notes })
}

fn convert_one(entry: &Entry, options: &Options) -> Result<Row, String> {
    let hz = match entry.kind {
        Kind::Hz => entry.value * (entry.cents / 1200.0).exp2(),
        _ => options.hz(entry.value + entry.cents / 100.0),
    };
    // Rounding noise must not refuse a value that is exactly on the limit.
    if !(HZ_MIN - 1e-9..=HZ_MAX + 1e-6).contains(&hz) {
        return Err(format!(
            "\"{}\" is {}, outside the range of {HZ_MIN} to {HZ_MAX} Hz.",
            entry.text,
            hz_text(hz)
        ));
    }
    // Notes and MIDI numbers do not go through the logarithm, so their cents are exact.
    let exact = match entry.kind {
        Kind::Hz => options.midi(hz),
        _ => entry.value + entry.cents / 100.0,
    };
    // Far below the 0.01 cent shown; keeps "halfway" on the upper note in spite of noise.
    let nearest = (exact + 0.5 + 1e-9).floor();
    let midi = nearest as i32;
    let own_name = entry.kind == Kind::Note && nearest == entry.value;
    let note = if own_name { entry.name.clone() } else { options.name(midi, options.flats) };
    let same_as = [options.name(midi, options.flats), options.name(midi, !options.flats)]
        .into_iter()
        .find(|name| *name != note);
    Ok(Row {
        input: entry.text.clone(),
        frequency_hz: hz,
        note,
        same_as,
        midi: (0..=127).contains(&midi).then_some(midi),
        cents: round((exact - nearest) * 100.0, 2),
        note_frequency_hz: options.hz(nearest),
    })
}

fn one_line(row: &Row, kind: Kind) -> String {
    let hz = hz_text(row.frequency_hz);
    let names = both_names(row);
    match (kind, row.cents == 0.0) {
        (Kind::Hz, true) => format!("{hz} is {names}, in tune"),
        (Kind::Hz, false) => format!("{hz} is nearest to {names}, {}", cents_text(row.cents)),
        (_, true) => format!("{names} is {hz}"),
        (_, false) => format!("{} is {hz}, nearest to {names}, {}", row.input, cents_text(row.cents)),
    }
}

fn tuning(options: &Options) -> String {
    let a = options.name(69, false);
    let middle = options.middle_c;
    format!("{a} = {} and middle C = C{middle}", hz_text(options.a4))
}

impl Output {
    /// Plain text for the page.
    pub fn report(&self, options: &Options) -> String {
        let mut out = format!("{}\n", self.summary);
        if let [row] = self.results.as_slice() {
            out.push('\n');
            if row.cents != 0.0 {
                out += &format!("{} itself: {}\n", row.note, hz_text(row.note_frequency_hz));
            }
            match row.midi {
                Some(midi) => out += &format!("MIDI note number: {midi}\n"),
                None => out += "MIDI note number: none (0 to 127 only)\n",
            }
            out += &format!("Tuning: {}\n", tuning(options));
        } else {
            out.push('\n');
            out += &self.table();
        }
        if !self.notes.is_empty() {
            out.push('\n');
            for note in &self.notes {
                out += &format!("Note: {note}\n");
            }
        }
        out.trim_end().to_string()
    }

    fn table(&self) -> String {
        let mut rows = vec![["Input", "Hz", "Note", "Cents", "MIDI"].map(String::from)];
        for r in &self.results {
            rows.push([
                r.input.clone(),
                format!("{:.4}", r.frequency_hz),
                both_names(r),
                if r.cents == 0.0 { "0".into() } else { format!("{:+.2}", r.cents) },
                r.midi.map_or("-".into(), |m| m.to_string()),
            ]);
        }
        let width = |i: usize| rows.iter().map(|r| r[i].chars().count()).max().unwrap_or(0).min(80);
        let w: [usize; 5] = std::array::from_fn(width);
        let mut out = String::new();
        for [input, hz, note, cents, midi] in &rows {
            let line = format!(
                "{input:<a$}  {hz:>b$}  {note:<c$}  {cents:>d$}  {midi:>e$}",
                a = w[0], b = w[1], c = w[2], d = w[3], e = w[4]
            );
            out += line.trim_end();
            out.push('\n');
        }
        out
    }
}
