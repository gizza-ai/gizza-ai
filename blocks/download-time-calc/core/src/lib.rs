//! Transfer time, speed or size from the other two: size = speed × time.
//! Exact fractions of bits and seconds; only the shown values are rounded.
mod amount;
mod show;
mod time;

use amount::{Note, Reading};
use num_rational::BigRational;
use num_traits::ToPrimitive;
use show::{chain, duration, full, number, ratio, scaled, symbol, Shown};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Solved {
    Time,
    Speed,
    Size,
}

impl Solved {
    pub fn name(self) -> &'static str {
        match self {
            Solved::Time => "time",
            Solved::Speed => "speed",
            Solved::Size => "size",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub solved_for: Solved,
    /// `1 h 6 min 40 s`, `about 6.66667 Mbit/s (0.833333 MB/s)`
    pub answer: String,
    pub time: String,
    pub size: String,
    pub speed: String,
    pub calculation: String,
    pub seconds: f64,
    pub size_bytes: f64,
    pub size_bits: f64,
    pub bits_per_second: f64,
    pub bytes_per_second: f64,
    /// Only if size, speed and time are all given: does it fit in that time?
    pub fits: Option<bool>,
    pub check: Option<String>,
    pub notes: Vec<String>,
}

/// Only the size is given: the time at the speeds that lines are sold with.
#[derive(Clone, Debug)]
pub struct Table {
    pub size: String,
    pub size_bytes: f64,
    /// Speed, time, seconds
    pub rows: Vec<(String, String, f64)>,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug)]
pub enum Answer {
    One(Outcome),
    Table(Table),
}

const SLOWER: &str = "Real transfers usually take longer: this is the time at full speed, without protocol overhead, slow disks or other traffic.";

fn about(shown: Shown) -> String {
    if shown.exact { shown.text } else { format!("about {}", shown.text) }
}

fn answer(solved: Solved, value: &BigRational) -> String {
    let bytes = value / ratio(8);
    match solved {
        Solved::Time => about(duration(value)),
        Solved::Speed => format!("{} ({})", about(scaled(value, false, "bit/s").0), scaled(&bytes, false, "B/s").0.text),
        Solved::Size => format!("{} ({})", about(scaled(&bytes, false, "B").0), scaled(&bytes, true, "B").0.text),
    }
}

fn time_line(seconds: &BigRational) -> String {
    let mut plain = number(seconds, 6);
    plain.text.push_str(" s");
    let parts = duration(seconds);
    if parts.text == plain.text { about(plain) } else { chain(&[plain, parts]) }
}

/// The unit family of the input comes first, so that 50 GiB is shown as typed.
fn amount_line(bits: &BigRational, iec: bool, per: &str) -> String {
    let bytes = bits / ratio(8);
    let unit = format!("B{per}");
    let si = scaled(&bytes, false, &unit).0;
    let binary = scaled(&bytes, true, &unit);
    let bit = scaled(bits, false, &format!("bit{per}")).0;
    let small = binary.1 == 0;
    let values = match (per.is_empty(), iec) {
        _ if small => vec![si, bit],
        (true, true) => vec![binary.0, si, bit],
        (true, false) => vec![si, binary.0, bit],
        (false, true) => vec![binary.0, si, bit],
        (false, false) => vec![bit, si, binary.0],
    };
    chain(&values)
}

/// Any two or all three values, or only the size.
pub fn answer_for(size: &str, speed: &str, time: &str) -> Result<Answer, String> {
    if speed.trim().is_empty() && time.trim().is_empty() && !size.trim().is_empty() {
        return table(size).map(Answer::Table);
    }
    calculate(size, speed, time).map(Answer::One)
}

fn table(size: &str) -> Result<Table, String> {
    let size = amount::size(size).map_err(|e| format!("size: {e}"))?;
    let at = |bits: &BigRational, mbit: u64| bits / ratio(mbit * 1_000_000);
    let rows = [10, 25, 50, 100, 250, 500, 1000, 2500, 10_000]
        .map(|mbit| {
            let seconds = at(&size.value, mbit);
            (scaled(&ratio(mbit * 1_000_000), false, "bit/s").0.text, about(duration(&seconds)), seconds.to_f64().unwrap_or(f64::NAN))
        })
        .to_vec();
    let mut notes: Vec<String> = size
        .notes
        .iter()
        .map(|n| match &n.other {
            Some(other) => format!("{} the time at 100 Mbit/s is {}.", n.text, about(duration(&at(other, 100)))),
            None => n.text.clone(),
        })
        .collect();
    notes.push("No speed or time was given, so this is a list for common line speeds. Add a speed to get one time, or a time to get the speed needed.".into());
    notes.push(SLOWER.into());
    Ok(Table { size: amount_line(&size.value, size.iec, ""), size_bytes: (size.value / ratio(8)).to_f64().unwrap_or(f64::NAN), rows, notes })
}

/// The empty one of the three is calculated from the other two. With all three, the time is
/// calculated and compared with the time given.
pub fn calculate(size: &str, speed: &str, time: &str) -> Result<Outcome, String> {
    let fields = [("size", size), ("speed", speed), ("time", time)];
    let empty: Vec<&str> = fields.iter().filter(|(_, text)| text.trim().is_empty()).map(|(name, _)| *name).collect();
    let solved = match empty[..] {
        ["time"] | [] => Solved::Time,
        ["speed"] => Solved::Speed,
        ["size"] => Solved::Size,
        _ => return Err("Fill in two of size, speed and time, such as size \"50 GB\" and speed \"100 Mbit/s\". The third is calculated.".into()),
    };
    let named = |name: &'static str| move |e: String| format!("{name}: {e}");
    let read = |skip: Solved, text: &str, reader: fn(&str) -> Result<Reading, String>| {
        if solved == skip { Ok(None) } else { reader(text).map(Some).map_err(named(skip.name())) }
    };
    let size = read(Solved::Size, size, amount::size)?;
    let speed = read(Solved::Speed, speed, amount::speed)?;
    let allowed = if empty.is_empty() { Some(time::time(time).map_err(named("time"))?) } else { None };
    let time = read(Solved::Time, time, time::time)?;
    // The first and second known value, in the order size, speed, time
    let (a, b) = match (size, speed, time) {
        (Some(a), Some(b), None) | (Some(a), None, Some(b)) | (None, Some(a), Some(b)) => (a, b),
        _ => return Err("Fill in two of size, speed and time.".into()),
    };
    let solve = |a: &BigRational, b: &BigRational| if solved == Solved::Size { a * b } else { a / b };
    let result = solve(&a.value, &b.value);
    let (bits, rate, seconds) = match solved {
        Solved::Time => (&a.value, &b.value, &result),
        Solved::Speed => (&a.value, &result, &b.value),
        Solved::Size => (&result, &a.value, &b.value),
    };

    let is = match solved {
        Solved::Time => "the time is",
        Solved::Speed => "the speed needed is",
        Solved::Size => "the amount is",
    };
    let finish = |note: &Note, other: Option<BigRational>| match other {
        Some(value) => format!("{} {is} {}.", note.text, answer(solved, &value)),
        None => note.text.clone(),
    };
    let mut notes: Vec<String> = a.notes.iter().map(|n| finish(n, n.other.as_ref().map(|o| solve(o, &b.value)))).collect();
    notes.extend(b.notes.iter().map(|n| finish(n, n.other.as_ref().map(|o| solve(&a.value, o)))));
    let fits = |limit: &BigRational| {
        if &result > limit {
            return (false, format!("does not fit in {}: that needs {}", about(duration(limit)), answer(Solved::Speed, &(bits / limit))));
        }
        let spare = limit - &result;
        let spare = if spare == ratio(0) { "with no time to spare".into() } else { format!("with {} to spare", about(duration(&spare))) };
        (true, format!("fits in {}, {spare}", about(duration(limit))))
    };
    let check = allowed.as_ref().map(|t| fits(&t.value));
    for note in allowed.iter().flat_map(|t| &t.notes) {
        notes.push(match &note.other {
            Some(other) => format!("{} it {}.", note.text, fits(other).1),
            None => note.text.clone(),
        });
    }
    if solved == Solved::Size {
        let bytes = &result / ratio(8);
        let (_, prefix) = scaled(&bytes, true, "B");
        if prefix > 0 {
            let value = number(&(bytes / ratio(1024u64.pow(prefix as u32))), 3).text;
            let letter = symbol(prefix, true);
            let letter = letter.trim_end_matches('i');
            notes.push(format!("Windows counts in {letter}iB but writes {letter}B, so it shows this as about {value} {letter}B."));
        }
    }
    notes.push(
        match solved {
            Solved::Time => SLOWER,
            Solved::Speed => "Plan for a higher speed: this leaves nothing for protocol overhead, slow disks or other traffic.",
            Solved::Size => "Real transfers usually move less: this is the amount at full speed, without protocol overhead, slow disks or other traffic.",
        }
        .into(),
    );

    let (left, sign, right, unit) = match solved {
        Solved::Time => (format!("{} bits", full(bits).text), "÷", format!("{} bit/s", full(rate).text), "s"),
        Solved::Speed => (format!("{} bits", full(bits).text), "÷", format!("{} s", full(seconds).text), "bit/s"),
        Solved::Size => (format!("{} bit/s", full(rate).text), "×", format!("{} s", full(seconds).text), "bits"),
    };
    let shown = number(&result, 6);
    let equals = if shown.exact && full(&a.value).exact && full(&b.value).exact { "=" } else { "≈" };
    let calculation = format!("{left} {sign} {right} {equals} {} {unit}", shown.text);
    let float = |v: &BigRational| v.to_f64().unwrap_or(f64::NAN);
    Ok(Outcome {
        solved_for: solved,
        answer: answer(solved, &result),
        time: time_line(seconds),
        size: amount_line(bits, solved != Solved::Size && a.iec, ""),
        speed: amount_line(rate, match solved { Solved::Time => b.iec, Solved::Speed => false, Solved::Size => a.iec }, "/s"),
        calculation,
        seconds: float(seconds),
        size_bytes: float(&(bits / ratio(8))),
        size_bits: float(bits),
        bits_per_second: float(rate),
        bytes_per_second: float(&(rate / ratio(8))),
        fits: check.as_ref().map(|c| c.0),
        check: check.map(|c| format!("It {}.", c.1)),
        notes,
    })
}

fn list(out: &mut String, notes: &[String]) {
    out.push_str("\n\nNotes");
    for note in notes {
        out.push_str("\n- ");
        out.push_str(note);
    }
}

impl Answer {
    pub fn report(&self) -> String {
        match self {
            Answer::One(o) => o.report(),
            Answer::Table(t) => {
                let mut out = format!("Time at common speeds\n\nSize: {}\n", t.size);
                for (speed, time, _) in &t.rows {
                    out.push_str(&format!("\n{speed}: {time}"));
                }
                list(&mut out, &t.notes);
                out
            }
        }
    }
}

impl Outcome {
    /// The result for the page.
    pub fn report(&self) -> String {
        let label = match self.solved_for {
            Solved::Time => "Transfer time",
            Solved::Speed => "Speed needed",
            Solved::Size => "Amount moved",
        };
        let mut out = format!("{label}: {}\n", self.answer);
        if let Some(check) = &self.check {
            out.push_str(&format!("{check}\n"));
        }
        out.push_str(&format!("\nSize: {}\nSpeed: {}\nTime: {}\nCalculation: {}", self.size, self.speed, self.time, self.calculation));
        list(&mut out, &self.notes);
        out
    }
}

#[cfg(test)]
mod tests;
