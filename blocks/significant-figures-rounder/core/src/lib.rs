//! significant-figures-rounder core: rounds the decimal digits as written, never a
//! binary float, so 2.675 is an exact tie and no digits appear out of nowhere.
//! `parse` turns the text into numbers and rejects input that can be read in two ways.
mod parse;
#[cfg(test)]
mod tests;

pub use parse::Comma;
use parse::{Entry, Number};

pub const MAX_CHARS: usize = 100_000;
pub const MAX_VALUES: usize = 2000;
pub const MAX_FIGURES: usize = 100;
/// Numbers must be from 1e-300 up to (not including) 1e301; a short exponent could
/// otherwise ask for an endless row of zeros.
pub const MAX_EXPONENT: i64 = 300;
/// A long list shows this many notes on the page.
const SHOWN_NOTES: usize = 10;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rounding {
    HalfUp,
    HalfEven,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Notation {
    Decimal,
    Scientific,
    E,
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub figures: usize,
    pub rounding: Rounding,
    pub notation: Notation,
    pub comma: Comma,
}

impl Options {
    /// Empty strings mean the default.
    pub fn new(figures: f64, rounding: &str, notation: &str, comma: &str) -> Result<Self, String> {
        if !(figures.fract() == 0.0 && (1.0..=MAX_FIGURES as f64).contains(&figures)) {
            return Err(format!("figures must be a whole number from 1 to {MAX_FIGURES}"));
        }
        let bad = |name: &str, given: &str, allowed: &str| {
            Err(format!("{name} must be one of {allowed}, not \"{}\"", parse::shorten(given)))
        };
        Ok(Options {
            figures: figures as usize,
            rounding: match rounding {
                "" | "half-up" => Rounding::HalfUp,
                "half-even" => Rounding::HalfEven,
                other => return bad("rounding", other, "half-up, half-even"),
            },
            notation: match notation {
                "" | "decimal" => Notation::Decimal,
                "scientific" => Notation::Scientific,
                "e-notation" => Notation::E,
                other => return bad("notation", other, "decimal, scientific, e-notation"),
            },
            comma: match comma {
                "" | "auto" => Comma::Auto,
                "thousands" => Comma::Thousands,
                "decimal" => Comma::Decimal,
                "separator" => Comma::Separator,
                other => return bad("comma", other, "auto, thousands, decimal, separator"),
            },
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rounded {
    /// The number as entered.
    pub input: String,
    /// The result in the chosen notation, with every significant zero.
    pub rounded: String,
    /// The same result as 1.23e4, where every digit is significant.
    pub e_notation: String,
    /// The same result as 1.23 × 10^4.
    pub scientific: String,
    pub decimal: String,
    pub note: Option<String>,
}

/// Exactly `figures` digits; the first one stands for 10^exponent.
struct Digits {
    digits: Vec<u8>,
    exponent: i64,
}

/// `digits` must start with a nonzero digit.
fn round_digits(digits: &[u8], exponent: i64, figures: usize, rounding: Rounding) -> Digits {
    let mut kept: Vec<u8> = digits.iter().copied().take(figures).collect();
    let dropped = digits.get(figures..).unwrap_or(&[]);
    let odd = kept.last().is_some_and(|d| d % 2 == 1);
    let up = match dropped.first() {
        Some(b'5') if is_tie(dropped) => rounding == Rounding::HalfUp || odd,
        Some(d) => *d >= b'5',
        None => false,
    };
    kept.resize(figures, b'0');
    let mut exponent = exponent;
    if up {
        match kept.iter().rposition(|d| *d != b'9') {
            Some(i) => {
                kept[i] += 1;
                kept[i + 1..].fill(b'0');
            }
            // 999 becomes 100 with the first digit one place higher.
            None => {
                kept.fill(b'0');
                kept[0] = b'1';
                exponent += 1;
            }
        }
    }
    Digits { digits: kept, exponent }
}

fn is_tie(dropped: &[u8]) -> bool {
    dropped.first() == Some(&b'5') && dropped[1..].iter().all(|d| *d == b'0')
}

impl Digits {
    fn text(&self) -> String {
        self.digits.iter().map(|d| *d as char).collect()
    }

    /// Exponent of the last significant digit.
    fn last_exponent(&self) -> i64 {
        self.exponent - self.digits.len() as i64 + 1
    }

    fn decimal(&self, sign: &str) -> String {
        let text = self.text();
        let zeros = |n: i64| "0".repeat(n as usize);
        if self.last_exponent() >= 0 {
            format!("{sign}{text}{}", zeros(self.last_exponent()))
        } else if self.exponent < 0 {
            format!("{sign}0.{}{text}", zeros(-self.exponent - 1))
        } else {
            let (whole, fraction) = text.split_at(self.exponent as usize + 1);
            format!("{sign}{whole}.{fraction}")
        }
    }

    fn with_exponent(&self, sign: &str, times: &str) -> String {
        let text = self.text();
        let (first, rest) = text.split_at(1);
        let point = if rest.is_empty() { "" } else { "." };
        format!("{sign}{first}{point}{rest}{times}{}", self.exponent)
    }

    /// 1000 and 1200 to three figures: the usual reading of the zeros is fewer figures.
    fn looks_like(&self) -> usize {
        if self.last_exponent() < 0 {
            return self.digits.len();
        }
        self.digits.iter().rposition(|d| *d != b'0').map_or(1, |i| i + 1)
    }
}

fn plural(n: usize) -> String {
    format!("{n} significant figure{}", if n == 1 { "" } else { "s" })
}

fn round_entry(entry: Entry, o: Options) -> Rounded {
    let Entry { input, number, note } = entry;
    let mut notes: Vec<String> = note.into_iter().collect();
    let Number { negative, digits, exponent, zero } = number;
    if digits.is_empty() {
        notes.push("Zero has no significant figures, so it is left as it is.".into());
        return Rounded {
            input,
            rounded: zero.clone(),
            e_notation: "0".into(),
            scientific: "0".into(),
            decimal: zero,
            note: Some(notes.join(" ")),
        };
    }
    let sign = if negative { "-" } else { "" };
    let result = round_digits(&digits, exponent, o.figures, o.rounding);
    let decimal = result.decimal(sign);
    let scientific = result.with_exponent(sign, " × 10^");
    let e_notation = result.with_exponent(sign, "e");
    let show = |d: &Digits| match o.notation {
        Notation::Decimal => d.decimal(sign),
        Notation::Scientific => d.with_exponent(sign, " × 10^"),
        Notation::E => d.with_exponent(sign, "e"),
    };

    if digits.len() < o.figures {
        notes.push(format!(
            "The number was entered with only {}. Unless it is exact, the added zeros claim more precision than it has.",
            plural(digits.len())
        ));
    }
    if is_tie(digits.get(o.figures..).unwrap_or(&[])) {
        let (other, name) = match o.rounding {
            Rounding::HalfUp => (Rounding::HalfEven, "half-even"),
            Rounding::HalfEven => (Rounding::HalfUp, "half-up"),
        };
        let other = show(&round_digits(&digits, exponent, o.figures, other));
        if other != show(&result) {
            notes.push(format!("The dropped part is exactly half, so {name} rounding gives {other} instead."));
        }
    }
    if o.notation == Notation::Decimal && result.looks_like() < o.figures {
        let point = if result.last_exponent() == 0 { format!(" or {decimal}. with a decimal point") } else { String::new() };
        notes.push(format!(
            "Written as {decimal}, this looks like {}. Write {scientific}{point} to show {}.",
            plural(result.looks_like()),
            o.figures
        ));
    }
    Rounded {
        input,
        rounded: show(&result),
        e_notation,
        scientific,
        decimal,
        note: (!notes.is_empty()).then(|| notes.join(" ")),
    }
}

/// One result per number, in the order entered. One wrong value fails the whole call.
pub fn round_all(input: &str, o: Options) -> Result<Vec<Rounded>, String> {
    Ok(parse::parse(input, o.comma)?.into_iter().map(|e| round_entry(e, o)).collect())
}

/// Page text. A list is two tab-separated columns, so it pastes into a spreadsheet.
pub fn report(results: &[Rounded], o: Options) -> String {
    if let [one] = results {
        let mut out = format!("{}\n\n", one.rounded);
        out += &match o.notation {
            Notation::Scientific => format!("Decimal: {}", one.decimal),
            _ => format!("Scientific: {}", one.scientific),
        };
        if let Some(note) = &one.note {
            out += &format!("\nNote: {note}");
        }
        return out;
    }
    let mut out: Vec<String> = results.iter().map(|r| format!("{}\t{}", r.input, r.rounded)).collect();
    let notes: Vec<String> = results
        .iter()
        .filter_map(|r| r.note.as_ref().map(|n| format!("Note for {}: {n}", parse::shorten(&r.input))))
        .collect();
    if !notes.is_empty() {
        out.push(String::new());
        out.extend(notes.iter().take(SHOWN_NOTES).cloned());
        if notes.len() > SHOWN_NOTES {
            out.push(format!("{} more values have notes. Enter them separately to see them.", notes.len() - SHOWN_NOTES));
        }
    }
    out.join("\n")
}
