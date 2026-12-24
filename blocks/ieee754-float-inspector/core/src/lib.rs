//! ieee754-float-inspector core: the sign, exponent and mantissa bits of a float32 or
//! float64, with its exact value. Shared by the chat skill block, the CLI and the web page.
//! Everything works on the bits, because moving a NaN through a float can change it.
mod decimal;
mod parse;
#[cfg(test)]
mod tests;

use decimal::Decimal;
use parse::{HexFloat, Reading};
pub use parse::MAX_CHARS;

pub const FORMATS: [&str; 3] = ["auto", "float32", "float64"];
pub const BYTE_ORDERS: [&str; 2] = ["big", "little"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    pub name: &'static str,
    exp_bits: u32,
    man_bits: u32,
}

pub const FLOAT32: Kind = Kind { name: "float32", exp_bits: 8, man_bits: 23 };
pub const FLOAT64: Kind = Kind { name: "float64", exp_bits: 11, man_bits: 52 };

impl Kind {
    pub fn width(self) -> u32 {
        1 + self.exp_bits + self.man_bits
    }
    fn bias(self) -> i64 {
        (1 << (self.exp_bits - 1)) - 1
    }
    fn infinity(self) -> u64 {
        ((1 << self.exp_bits) - 1) << self.man_bits
    }
    fn sign_bit(self) -> u64 {
        1 << (self.width() - 1)
    }
    fn hex(self, bits: u64) -> String {
        format!("0x{bits:0w$X}", w = self.width() as usize / 4)
    }
    /// The nearest float, ties to even. Rust parses decimals correctly rounded, straight to
    /// the format: going through float64 would round a float32 twice.
    fn nearest(self, text: &str) -> Result<u64, String> {
        let failed = |_| format!("\"{}\" is not a number.", parse::shorten(text));
        if self == FLOAT32 {
            text.parse::<f32>().map(|x| u64::from(x.to_bits())).map_err(failed)
        } else {
            text.parse::<f64>().map(f64::to_bits).map_err(failed)
        }
    }
    /// The nearest float to a hex float, ties to even, and whether it is exact.
    fn nearest_to_hex(self, h: &HexFloat) -> (u64, bool) {
        let sign = if h.negative { self.sign_bit() } else { 0 };
        if h.mantissa == 0 {
            return (sign, true);
        }
        let lowest = 1 - self.bias() - i64::from(self.man_bits);
        let top = i64::from(127 - h.mantissa.leading_zeros()) + h.exp;
        if top > self.bias() {
            return (sign | self.infinity(), false);
        }
        // The power of two of the last mantissa bit.
        let last = (top - i64::from(self.man_bits)).max(lowest);
        let shift = last - h.exp;
        let (kept, exact) = if shift <= 0 {
            (h.mantissa << -shift, !h.more)
        } else if shift > 127 {
            (0, false)
        } else {
            let (kept, half) = (h.mantissa >> shift, 1u128 << (shift - 1));
            let rest = h.mantissa & ((1 << shift) - 1);
            let up = rest > half || rest == half && (h.more || kept & 1 == 1);
            (kept + u128::from(up), rest == 0 && !h.more)
        };
        // The hidden 1 and a carry from rounding both add 1 to the exponent field.
        (sign | ((((last - lowest) as u64) << self.man_bits) + kept as u64), exact)
    }
    fn decimal(self, bits: u64) -> Decimal {
        // 1074 decimals are enough for every float64, and Rust prints them exactly.
        Decimal::parse(&format!("{:.1074}", self.as_f64(bits)))
    }
    /// Not for NaN.
    fn as_f64(self, bits: u64) -> f64 {
        if self == FLOAT32 { f64::from(f32::from_bits(bits as u32)) } else { f64::from_bits(bits) }
    }
    /// The fewest digits that give the same bits.
    fn shortest(self, bits: u64) -> String {
        let magnitude = bits & !self.sign_bit();
        let sign = if bits == magnitude { "" } else { "-" };
        if magnitude > self.infinity() {
            return "NaN".into();
        }
        if magnitude == self.infinity() {
            return format!("{sign}Infinity");
        }
        let text = if self == FLOAT32 { format!("{:e}", f32::from_bits(bits as u32)) } else { format!("{:e}", f64::from_bits(bits)) };
        // When two of these are equally near, Rust takes the upper one, but Python and
        // JavaScript take the even one, as does rounding to that number of digits.
        let digits = text.split('e').next().unwrap_or("").bytes().filter(u8::is_ascii_digit).count();
        let even = format!("{:.*e}", digits.saturating_sub(1), self.as_f64(bits));
        let text = if self.nearest(&even) == Ok(bits) { even } else { text };
        Decimal::parse(&text).short()
    }
    /// The next float above or below a finite one.
    fn neighbour(self, bits: u64, up: bool) -> u64 {
        let magnitude = bits & !self.sign_bit();
        if magnitude == 0 {
            return if up { 1 } else { self.sign_bit() | 1 };
        }
        if up == (bits == magnitude) { bits + 1 } else { bits - 1 }
    }
}

pub struct Float {
    pub format: &'static str,
    pub hex: String,
    pub sign_bit: u8,
    pub exponent_bits: String,
    pub exponent_field: u64,
    /// The power of two in the formula. `None` for infinity and NaN.
    pub exponent: Option<i64>,
    pub mantissa_bits: String,
    pub mantissa_hex: String,
    pub class: &'static str,
    pub formula: String,
    pub exact_value: String,
    pub shortest: String,
    pub hex_float: String,
    pub bytes_little_endian: String,
    /// Below and above. `None` for infinity and NaN.
    pub neighbours: Option<(String, String)>,
    /// How the stored value differs from the number that was entered. `None` for bits.
    pub rounding: Option<String>,
}

pub struct Inspection {
    pub read_as: String,
    pub floats: Vec<Float>,
    pub notes: Vec<String>,
}

fn dissect(kind: Kind, bits: u64, rounding: Option<String>) -> Float {
    let (man_width, exp_width) = (kind.man_bits as usize, kind.exp_bits as usize);
    let man_mask = (1u64 << kind.man_bits) - 1;
    let sign_bit = u8::from(bits & kind.sign_bit() != 0);
    let (field, mantissa) = ((bits & kind.infinity()) >> kind.man_bits, bits & man_mask);
    let special = field == kind.infinity() >> kind.man_bits;
    let class = match (field, mantissa) {
        (0, 0) => "zero",
        (0, _) => "subnormal",
        (_, 0) if special => "infinity",
        (_, m) if special && m >> (kind.man_bits - 1) == 1 => "quiet NaN",
        _ if special => "signaling NaN",
        _ => "normal",
    };
    let hidden = u8::from(field != 0);
    let exponent = (!special).then(|| field.max(1) as i64 - kind.bias());
    let minus = if sign_bit == 1 { "-" } else { "" };
    let hex_width = man_width.div_ceil(4);
    let (formula, exact_value, hex_float) = match exponent {
        Some(e) => {
            // The mantissa as a fraction is exact in a float64.
            let fraction = Decimal::parse(&format!("{:.52}", f64::from(hidden) + mantissa as f64 / (1u64 << kind.man_bits) as f64)).plain();
            let power = if hidden == 1 { format!("({field} - {})", kind.bias()) } else { e.to_string() };
            // 23 bits are 6 hex digits after a shift by one.
            let digits = format!("{:0hex_width$x}", mantissa << (hex_width * 4 - man_width));
            let digits = digits.trim_end_matches('0');
            let dot = if digits.is_empty() { "" } else { "." };
            let hex_float = if class == "zero" { format!("{minus}0x0p+0") } else { format!("{minus}0x{hidden}{dot}{digits}p{e:+}") };
            (format!("(-1)^{sign_bit} × 2^{power} × {fraction}"), kind.decimal(bits).full(), hex_float)
        }
        None => {
            let why = if mantissa == 0 { "all exponent bits are 1 and the mantissa is 0" } else { "all exponent bits are 1 and the mantissa is not 0" };
            let value = kind.shortest(bits);
            (why.to_string(), value.clone(), value)
        }
    };
    let bytes: Vec<String> = bits.to_le_bytes()[..kind.width() as usize / 8].iter().map(|b| format!("{b:02X}")).collect();
    Float {
        format: kind.name,
        hex: kind.hex(bits),
        sign_bit,
        exponent_bits: format!("{field:0exp_width$b}"),
        exponent_field: field,
        exponent,
        mantissa_bits: format!("{mantissa:0man_width$b}"),
        mantissa_hex: format!("0x{mantissa:0hex_width$X}"),
        class,
        formula,
        exact_value,
        shortest: kind.shortest(bits),
        hex_float,
        bytes_little_endian: bytes.join(" "),
        neighbours: exponent.map(|_| (kind.shortest(kind.neighbour(bits, false)), kind.shortest(kind.neighbour(bits, true)))),
        rounding,
    }
}

const EXACT: &str = "none, the number is stored exactly";

/// Compares the stored bits with the number that was entered.
fn rounding(kind: Kind, bits: u64, entered: &Decimal) -> String {
    let magnitude = bits & !kind.sign_bit();
    if magnitude == kind.infinity() {
        let largest = kind.shortest(kind.infinity() - 1);
        return format!("too large for {}, so it becomes infinity (the largest finite value is about {largest})", kind.name);
    }
    if entered.is_zero() {
        return EXACT.into();
    }
    if magnitude == 0 {
        return format!("too small for {}, so it becomes 0 (the smallest value above 0 is about {})", kind.name, kind.shortest(1));
    }
    let mut difference = kind.decimal(bits).minus_magnitude(entered);
    if difference.is_zero() {
        return EXACT.into();
    }
    difference.negative ^= entered.negative;
    let side = if difference.negative { "below" } else { "above" };
    difference.negative = false;
    format!("the stored value is {} {side} the number entered", difference.rounded(4).short())
}

/// `format` is one of FORMATS and `byte_order` one of BYTE_ORDERS; empty means the first.
pub fn inspect(value: &str, format: &str, byte_order: &str) -> Result<Inspection, String> {
    let choose = |name: &str, typed: &str, all: &[&'static str]| {
        let typed = typed.trim();
        if typed.is_empty() {
            return Ok(all[0]);
        }
        all.iter().copied().find(|a| *a == typed).ok_or_else(|| format!("{name} must be one of {}, not \"{}\".", all.join(", "), parse::shorten(typed)))
    };
    let format = choose("format", format, &FORMATS)?;
    let little = choose("byte_order", byte_order, &BYTE_ORDERS)? == "little";
    let mut notes = Vec::new();
    let reading = parse::read(value, format == "float64", &mut notes)?;
    if little && !matches!(reading, Reading::Bits { .. }) {
        return Err("byte_order little is only for bits, such as DB 0F 49 40. For a number, set it to big.".into());
    }
    let kinds: Vec<Kind> = [FLOAT32, FLOAT64].into_iter().filter(|k| format == "auto" || format == k.name).collect();
    let all = |f: &dyn Fn(Kind) -> Float| kinds.iter().map(|k| f(*k)).collect::<Vec<_>>();

    let (read_as, floats) = match reading {
        Reading::Bits { bits, kind, in_bytes } => {
            if !kinds.contains(&kind) {
                return Err(format!("The value has {} bits, which is a {}, but format is {format}. Set format to {} or auto.", kind.width(), kind.name, kind.name));
            }
            let swapped = bits.swap_bytes() >> (64 - kind.width());
            let bits = if little { swapped } else { bits };
            if in_bytes && !little && swapped != bits {
                notes.push(format!("The first byte was read as the one with the sign (big-endian). If the bytes come from memory or a file on a PC, set byte_order to little: that gives {}.", kind.shortest(swapped)));
            }
            let order = if little { "little-endian bytes, reversed to" } else { "bits," };
            (format!("{order} {}", kind.hex(bits)), vec![dissect(kind, bits, None)])
        }
        Reading::Infinity { negative } => (if negative { "-infinity" } else { "infinity" }.into(), all(&|k| dissect(k, k.infinity() | if negative { k.sign_bit() } else { 0 }, None))),
        Reading::Nan { negative } => (if negative { "NaN with the sign bit set" } else { "NaN" }.into(), all(&|k| dissect(k, k.infinity() | 1 << (k.man_bits - 1) | if negative { k.sign_bit() } else { 0 }, None))),
        Reading::HexFloat(h) => {
            let floats = all(&|k| {
                let (bits, exact) = k.nearest_to_hex(&h);
                let text = if exact {
                    EXACT.to_string()
                } else if bits & !k.sign_bit() == k.infinity() || bits & !k.sign_bit() == 0 {
                    // Only the magnitude matters for these messages.
                    rounding(k, bits, &Decimal::parse("1"))
                } else {
                    format!("the hex float has more bits than a {}, so it was rounded to the nearest one", k.name)
                };
                dissect(k, bits, Some(text))
            });
            (format!("the hex float {}", parse::shorten(value.trim())), floats)
        }
        Reading::Number { text, single } => {
            if single && format == "float64" {
                return Err(format!("\"{}\" ends with f, which means float32, but format is float64. Remove the f, or set format to float32.", parse::shorten(value.trim())));
            }
            let entered = Decimal::parse(&text);
            let mut floats = Vec::new();
            for k in kinds.into_iter().filter(|k| !single || *k == FLOAT32) {
                let bits = k.nearest(&text)?;
                floats.push(dissect(k, bits, Some(rounding(k, bits, &entered))));
            }
            let suffix = if single { ", as float32 because of the f" } else { "" };
            (format!("the number {}{suffix}", parse::shorten(&text)), floats)
        }
    };
    Ok(Inspection { read_as, floats, notes })
}

impl Float {
    fn lines(&self) -> Vec<String> {
        let (total, bias) = if self.format == FLOAT32.name { (32, FLOAT32.bias()) } else { (64, FLOAT64.bias()) };
        let exponent = match (self.exponent, self.exponent_field) {
            (None, _) => "all 1, reserved for infinity and NaN".to_string(),
            (Some(e), 0) => format!("all 0, so the power is {e} without a hidden 1"),
            (Some(e), _) => format!("minus the bias {bias} = {e}"),
        };
        let mut lines = vec![
            format!("{} ({total} bits)", self.format),
            format!("Hex: {}", self.hex),
            format!("Bits: {} {} {}", self.sign_bit, self.exponent_bits, self.mantissa_bits),
            format!("Sign: {} ({})", self.sign_bit, if self.sign_bit == 1 { "negative" } else { "positive" }),
            format!("Exponent: {} = {}, {exponent}", self.exponent_bits, self.exponent_field),
            format!("Mantissa: {} = {}", self.mantissa_bits, self.mantissa_hex),
            format!("Type: {}", self.class),
            format!("Formula: {}", self.formula),
            format!("Exact value: {}", self.exact_value),
            format!("Shortest decimal: {}", self.shortest),
        ];
        if let Some(r) = &self.rounding {
            lines.push(format!("Rounding: {r}"));
        }
        if let Some((below, above)) = &self.neighbours {
            lines.push(format!("Hex float: {}", self.hex_float));
            lines.push(format!("Next below and above: {below} and {above}"));
        }
        lines.push(format!("Bytes, little-endian: {}", self.bytes_little_endian));
        lines
    }
}

impl Inspection {
    /// For the page.
    pub fn report(&self) -> String {
        let mut parts = vec![format!("Read as: {}", self.read_as)];
        if !self.notes.is_empty() {
            parts.push(self.notes.iter().map(|n| format!("Note: {n}")).collect::<Vec<_>>().join("\n"));
        }
        parts.extend(self.floats.iter().map(|f| f.lines().join("\n")));
        parts.join("\n\n")
    }

    /// One line for each format.
    pub fn summary(&self) -> String {
        let line = |f: &Float| format!("{} {} = {} {} {}, exact value {}", f.format, f.hex, f.sign_bit, f.exponent_bits, f.mantissa_bits, f.exact_value);
        self.floats.iter().map(line).collect::<Vec<_>>().join("\n")
    }
}
