//! Standard binary to reflected binary Gray code and back, and the full Gray sequence.
mod parse;
#[cfg(test)]
mod tests;

use serde::Serialize;

pub const MAX_BITS: u32 = 64;
pub const MAX_SEQUENCE_BITS: u32 = 12;
pub const MAX_VALUES: usize = 500;
pub const MAX_CHARS: usize = 50_000;
pub const MODES: [&str; 3] = ["binary_to_gray", "gray_to_binary", "sequence"];
pub const BASES: [&str; 4] = ["auto", "binary", "decimal", "hex"];
/// Conversions written out in `text`; the rest is only in `results`.
const MAX_IN_TEXT: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Base {
    Auto,
    Binary,
    Decimal,
    Hex,
}

impl Base {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Base::Auto => "auto",
            Base::Binary => "binary",
            Base::Decimal => "decimal",
            Base::Hex => "hex",
        }
    }
}

pub struct Input<'a> {
    pub values: &'a str,
    pub mode: &'a str,
    pub base: &'a str,
    pub bits: Option<f64>,
}

/// A number with its Gray code. The fields are the same in both directions.
#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Row {
    pub input: String,
    pub bits: u32,
    pub binary: String,
    /// Text, because JSON readers round numbers over 2^53.
    pub decimal: String,
    pub hex: String,
    pub gray: String,
    /// The Gray bits read as if they were an ordinary binary number.
    pub gray_decimal: String,
    pub gray_hex: String,
}

#[derive(Serialize, Debug)]
pub struct Outcome {
    pub text: String,
    pub mode: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reading: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<Vec<Row>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bits: Option<u32>,
    /// The Gray codes of 0, 1, 2 and so on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence: Option<Vec<String>>,
    pub notes: Vec<String>,
    #[serde(skip)]
    working: Option<String>,
}

pub fn to_gray(n: u64) -> u64 {
    n ^ (n >> 1)
}

/// Each bit of the result is the XOR of the Gray bits from the left up to that bit.
pub fn from_gray(gray: u64) -> u64 {
    [1, 2, 4, 8, 16, 32].iter().fold(gray, |n, shift| n ^ (n >> shift))
}

fn binary(n: u64, bits: u32) -> String {
    format!("{n:0w$b}", w = bits.min(MAX_BITS) as usize)
}

fn hex(n: u64, bits: u32) -> String {
    format!("0x{n:0w$X}", w = bits.min(MAX_BITS).div_ceil(4) as usize)
}

fn row(input: String, n: u64, bits: u32) -> Row {
    let gray = to_gray(n);
    Row {
        input,
        bits,
        binary: binary(n, bits),
        decimal: n.to_string(),
        hex: hex(n, bits),
        gray: binary(gray, bits),
        gray_decimal: gray.to_string(),
        gray_hex: hex(gray, bits),
    }
}

fn choice<T: Copy>(name: &str, value: &str, names: &[&str], items: &[T]) -> Result<T, String> {
    let i = names.iter().position(|n| *n == value.trim());
    i.and_then(|i| items.get(i).copied()).ok_or_else(|| {
        format!("{name} cannot be \"{}\". Use one of {}.", parse::clip(value), names.join(", "))
    })
}

fn whole_bits(bits: Option<f64>) -> Result<Option<u32>, String> {
    match bits {
        None => Ok(None),
        Some(b) if b.fract() == 0.0 && (1.0..=f64::from(MAX_BITS)).contains(&b) => Ok(Some(b as u32)),
        Some(_) => Err(format!("bits must be a whole number from 1 to {MAX_BITS}.")),
    }
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    // Empty means the default.
    let or = |value, default| if str::trim(value).is_empty() { default } else { value };
    let mode = choice("mode", or(input.mode, "binary_to_gray"), &MODES, &MODES)?;
    let base = or(input.base, "auto");
    let base = choice("base", base, &BASES, &[Base::Auto, Base::Binary, Base::Decimal, Base::Hex])?;
    let bits = whole_bits(input.bits)?;
    if mode == "sequence" {
        return sequence(bits, !input.values.trim().is_empty());
    }
    let from = mode == "gray_to_binary";
    let parsed = parse::parse(input.values, base, bits)?;
    let count = parsed.items.len();
    let mut sentences = Vec::new();
    let mut rows = Vec::with_capacity(count);
    for item in parsed.items {
        let r = row(item.input, if from { from_gray(item.value) } else { item.value }, item.bits);
        if sentences.len() < MAX_IN_TEXT {
            sentences.push(sentence(&r, from, item.base));
        }
        rows.push(r);
    }
    if count > sentences.len() {
        sentences.push(format!("{} more values are in the results.", count - sentences.len()));
    }
    let reading = if from {
        format!("Input read as Gray code, {}. For ordinary numbers, choose binary to Gray.", parsed.reading)
    } else {
        format!("Input read as ordinary numbers, {}. If it is already Gray code, choose Gray to binary.", parsed.reading)
    };
    let working = match rows.as_slice() {
        [r] => working(r, from),
        _ => None,
    };
    Ok(Outcome { text: sentences.join("\n"), mode, reading: Some(reading), results: Some(rows), bits: None, sequence: None, notes: parsed.notes, working })
}

fn sentence(r: &Row, from: bool, base: Base) -> String {
    let (bits, decimal, hex) = if from { (&r.gray, &r.gray_decimal, &r.gray_hex) } else { (&r.binary, &r.decimal, &r.hex) };
    let written = match base {
        Base::Decimal => Some(format!("decimal {decimal}")),
        Base::Hex => Some(format!("hex {hex}")),
        _ => None,
    };
    match (from, written) {
        (true, None) => format!("Gray {bits} is binary {} (decimal {}).", r.binary, r.decimal),
        (true, Some(w)) => format!("Gray {bits} (written as {w}) is binary {} (decimal {}).", r.binary, r.decimal),
        (false, Some(w)) if base == Base::Hex => format!("Binary {bits} ({w}, decimal {decimal}) is Gray {}.", r.gray),
        (false, _) => format!("Binary {bits} (decimal {decimal}) is Gray {}.", r.gray),
    }
}

/// The calculation written out, as long as it fits on a line.
fn working(r: &Row, from: bool) -> Option<String> {
    let (bits, result) = if from { (&r.gray, &r.binary) } else { (&r.binary, &r.gray) };
    let n = u64::from_str_radix(bits, 2).ok()?;
    let terms: Vec<String> = (0..if from { parse::needed(n) } else { 2 }).map(|shift| binary(n >> shift, r.bits)).collect();
    let line = format!("{} = {result}", terms.join(" XOR "));
    (r.bits > 1 && terms.len() > 1 && line.len() <= 70).then_some(line)
}

fn sequence(bits: Option<u32>, ignored: bool) -> Result<Outcome, String> {
    let bits = bits
        .filter(|b| *b <= MAX_SEQUENCE_BITS)
        .ok_or_else(|| format!("For a sequence, set bits to a whole number from 1 to {MAX_SEQUENCE_BITS} ({MAX_SEQUENCE_BITS} bits give 4096 codes)."))?;
    let codes: Vec<String> = (0..1u64 << bits).map(|n| binary(to_gray(n), bits)).collect();
    let plural = if bits == 1 { "" } else { "s" };
    let text = format!(
        "The Gray code sequence for {bits} bit{plural} has {} codes, for the numbers 0 to {}. Each code differs from the next in one bit, and so does the last from the first.",
        codes.len(),
        codes.len() - 1
    );
    let notes = if ignored { vec!["The values were not used, because sequence lists all codes of the bit width.".into()] } else { vec![] };
    Ok(Outcome { text, mode: "sequence", reading: None, results: None, bits: Some(bits), sequence: Some(codes), notes, working: None })
}

/// Columns aligned with spaces. All cells are ASCII.
fn table(header: &[&str], rows: &[Vec<&str>]) -> String {
    let widths: Vec<usize> = header
        .iter()
        .enumerate()
        .map(|(i, h)| rows.iter().filter_map(|r| r.get(i)).map(|c| c.len()).chain([h.len()]).max().unwrap_or(0).min(80))
        .collect();
    let line = |cells: &[&str]| {
        let padded: Vec<String> = cells.iter().zip(&widths).map(|(c, w)| format!("{c:<w$}")).collect();
        padded.join("  ").trim_end().to_string()
    };
    std::iter::once(line(header)).chain(rows.iter().map(|r| line(r))).collect::<Vec<_>>().join("\n")
}

/// Breaks sentences into lines, so that only tables need sideways scrolling.
fn wrap(text: &str) -> String {
    let mut out = String::new();
    let mut length = 0;
    for word in text.split(' ') {
        let chars = word.chars().count();
        if length > 0 && length + 1 + chars > 72 {
            out.push('\n');
            length = 0;
        } else if length > 0 {
            out.push(' ');
            length += 1;
        }
        out.push_str(word);
        length += chars;
    }
    out
}

impl Outcome {
    /// The text on the page.
    pub fn report(&self) -> String {
        let mut parts = Vec::new();
        match self.results.as_deref() {
            Some([r]) => {
                parts.push(wrap(&self.text));
                parts.push(table(
                    &["", "Bits", "Decimal", "Hex"],
                    &[vec!["Number", &r.binary, &r.decimal, &r.hex], vec!["Gray code", &r.gray, &r.gray_decimal, &r.gray_hex]],
                ));
            }
            Some(rows) => {
                let direction = if self.mode == "gray_to_binary" { "Gray code to binary" } else { "binary to Gray code" };
                parts.push(format!("{} values converted from {direction}.", rows.len()));
                let cells: Vec<Vec<&str>> = rows.iter().map(|r| vec![r.decimal.as_str(), &r.hex, &r.binary, &r.gray, &r.gray_hex, &r.gray_decimal]).collect();
                parts.push(table(&["Decimal", "Hex", "Binary", "Gray code", "Gray as hex", "Gray as decimal"], &cells));
            }
            None => parts.push(wrap(&self.text)),
        }
        if let (Some(codes), Some(bits)) = (&self.sequence, self.bits) {
            let rows: Vec<Row> = (0..codes.len() as u64).map(|n| row(String::new(), n, bits)).collect();
            let cells: Vec<Vec<&str>> = rows.iter().map(|r| vec![r.decimal.as_str(), &r.binary, &r.gray, &r.gray_hex, &r.gray_decimal]).collect();
            parts.push(table(&["Decimal", "Binary", "Gray code", "Gray as hex", "Gray as decimal"], &cells));
        }
        if let Some(working) = &self.working {
            parts.push(format!("Calculation\n{working}"));
        }
        if let Some(reading) = &self.reading {
            parts.push(format!("How it was read\n{}", wrap(reading)));
        }
        if !self.notes.is_empty() {
            let notes: Vec<String> = self.notes.iter().map(|n| wrap(n)).collect();
            parts.push(format!("Notes\n{}", notes.join("\n")));
        }
        parts.join("\n\n")
    }
}
