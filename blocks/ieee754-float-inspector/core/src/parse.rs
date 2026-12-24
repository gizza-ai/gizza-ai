//! Reads the value: a decimal number, a hex float, inf or nan, or the bits as hex or binary.
//! Text with two plausible readings is an error that names both, or is read the usual way
//! with a note.
use crate::{Kind, FLOAT32, FLOAT64};

/// Enough for the exact value of every float64 (at most 1,077 characters).
pub const MAX_CHARS: usize = 1200;

#[derive(Debug, PartialEq)]
pub enum Reading {
    /// A decimal number that Rust can parse. `single` is the suffix f, as in 0.1f.
    Number { text: String, single: bool },
    HexFloat(HexFloat),
    Infinity { negative: bool },
    Nan { negative: bool },
    /// `in_bytes` if they were written byte by byte, such as "DB 0F 49 40".
    Bits { bits: u64, kind: Kind, in_bytes: bool },
}

/// ± mantissa × 2^exp. `more` if digits that are not 0 did not fit in the mantissa.
#[derive(Debug, PartialEq)]
pub struct HexFloat {
    pub negative: bool,
    pub mantissa: u128,
    pub exp: i64,
    pub more: bool,
}

/// For messages: at most 40 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

pub fn read(value: &str, wide_is_one: bool, notes: &mut Vec<String>) -> Result<Reading, String> {
    let typed = value.trim();
    if typed.is_empty() {
        return Err("value is empty. Enter a number such as 0.1, or the bits as hex such as 0x3DCCCCCD.".into());
    }
    if typed.chars().count() > MAX_CHARS {
        return Err(format!("value is too long: at most {MAX_CHARS} characters. Enter one number or one bit pattern."));
    }
    let text = typed.replace(['\u{2212}', '\u{2013}'], "-").replace('∞', "inf").to_ascii_lowercase();
    let (negative, unsigned) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(&text)),
    };
    let signed = unsigned.len() < text.len();
    match unsigned {
        "inf" | "infinity" => return Ok(Reading::Infinity { negative }),
        "nan" => {
            notes.push("Many bit patterns are NaN. This is the usual quiet NaN; enter the bits as hex to inspect another one.".into());
            return Ok(Reading::Nan { negative });
        }
        _ => {}
    }
    if let Some(hex) = unsigned.strip_prefix("0x") {
        if hex.contains(['p', '.']) {
            return hex_float(negative, hex)
                .map(Reading::HexFloat)
                .ok_or_else(|| format!("\"{}\" is not a complete hex float. Write it with a power of two after p, such as 0x1.8p+1 for 3.", shorten(typed)));
        }
    }
    if signed && (unsigned.starts_with("0x") || unsigned.starts_with("0b")) {
        return Err(format!("\"{}\" has a sign in front of a bit pattern. The first bit is the sign: leave the sign out and set that bit, as in 0xC0000000 for -2.", shorten(typed)));
    }
    if !signed {
        if let Some(found) = bits(typed, &text, wide_is_one, notes) {
            return found;
        }
    }
    number(typed, &text, notes)
}

fn is_binary(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| matches!(b, b'0' | b'1'))
}

fn is_hex(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn kind_of(bits: usize) -> Option<Kind> {
    [FLOAT32, FLOAT64].into_iter().find(|k| k.width() == bits as u32)
}

/// Bits as binary or hex digits. `None` if the text is not a bit pattern.
fn bits(typed: &str, text: &str, wide_is_one: bool, notes: &mut Vec<String>) -> Option<Result<Reading, String>> {
    let shown = shorten(typed);
    let text = text.replace("\\x", " 0x").replace('_', "");
    let from = |digits: &str, radix, kind, in_bytes| Some(Ok(Reading::Bits { bits: u64::from_str_radix(digits, radix).ok()?, kind, in_bytes }));

    // Groups such as "0 10000010 01100000000000000000000" or "0|10000010|011…".
    let groups: Vec<&str> = text.split([' ', '\t', '\r', '\n', '|', ':']).filter(|g| !g.is_empty()).collect();
    let joined = groups.concat();
    let bytes = |groups: &[&str]| groups.iter().all(|g| g.len() == 2) && matches!(groups.len(), 4 | 8);
    let marked = groups.first().is_some_and(|g| g.len() > 2) && joined.strip_prefix("0b").is_some_and(is_binary);
    let binary = if marked { &joined[2..] } else { &joined[..] };
    if is_binary(binary) {
        if let Some(kind) = kind_of(binary.len()) {
            if !marked && groups.len() == 1 {
                notes.push(format!("{0} digits that are all 0 or 1 were read as bits. For the decimal number, add .0 at the end.", binary.len()));
            }
            return from(binary, 2, kind, false);
        }
        if marked || (groups.len() > 1 && !bytes(&groups)) || text.contains('|') {
            let hex = match kind_of(joined.len() * 4) {
                Some(_) if marked => format!(" For the hex digits, write 0x{}.", joined.to_ascii_uppercase()),
                Some(_) => format!(" If these are hex digits, write 0x{joined}."),
                None => String::new(),
            };
            return Some(Err(format!("\"{shown}\" has {} binary digits. Enter all 32 bits of a float32 or all 64 of a float64, with leading zeros.{hex}", binary.len())));
        }
    }

    // Hex in one piece or in equal groups. A comma can be a decimal mark, so only between bytes.
    let commas = text.contains(',');
    let mut groups: Vec<&str> = text.split([' ', '\t', '\r', '\n', ':', ',']).filter(|g| !g.is_empty()).collect();
    let prefixed = groups.iter().filter(|g| g.starts_with("0x")).count();
    if prefixed == groups.len() || (prefixed == 1 && groups[0].starts_with("0x")) {
        for g in &mut groups {
            *g = g.strip_prefix("0x").unwrap_or(g);
        }
    }
    let joined = groups.concat();
    if !is_hex(&joined) || (commas && !bytes(&groups)) {
        return None;
    }
    let equal = groups.iter().all(|g| g.len() == groups[0].len()) && (groups.len() == 1 || matches!(groups[0].len(), 2 | 4 | 8));
    let Some(kind) = kind_of(joined.len() * 4).filter(|_| equal) else {
        let is_number = prefixed == 0 && (groups.len() > 1 && joined.bytes().all(|b| b.is_ascii_digit()) || plain_number(&joined).is_some());
        let digits = joined.strip_suffix('f').unwrap_or("");
        let other = if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && prefixed == 0 {
            format!(" For the float32 number, write {digits}.0f.")
        } else if joined.len() == 4 {
            " 16-bit floats are not supported.".into()
        } else {
            String::new()
        };
        return (!is_number).then(|| {
            Err(format!(
                "\"{shown}\" has {} hex digits{}. A float32 has 8 and a float64 has 16: write them all, with leading zeros, such as 0x00000001.{other}",
                joined.len(),
                if equal { "" } else { " in unequal groups" }
            ))
        });
    };
    if prefixed == 0 && groups.len() == 1 && plain_number(&joined).is_some() {
        let as_number = if joined.contains('e') { joined.replacen('e', ".0e", 1) } else { format!("{joined}.0") };
        return Some(Err(format!("\"{shown}\" could be a number or {} hex digits. Write {as_number} for the number, or 0x{} for the bits.", joined.len(), joined.to_ascii_uppercase())));
    }
    if groups.len() == 2 && groups[0].len() == 8 && !wide_is_one {
        return Some(Err(format!("\"{shown}\" could be one float64 or two float32 values. For the float64, write 0x{} or set format to float64. Otherwise enter one value at a time.", joined.to_ascii_uppercase())));
    }
    from(&joined, 16, kind, groups.len() > 1 && groups[0].len() == 2)
}

/// "12", "1.5e-3", "2.f": digits, at most one dot, an exponent, and the suffix f after a dot
/// or an exponent ("10f" could be hex). Returns the number without the suffix.
fn plain_number(s: &str) -> Option<(&str, bool)> {
    let (body, single) = match s.strip_suffix('f') {
        Some(body) if body.contains(['.', 'e']) => (body, true),
        _ => (s, false),
    };
    let (mantissa, exp) = match body.split_once('e') {
        Some((m, e)) => (m, Some(e.strip_prefix(['-', '+']).unwrap_or(e))),
        None => (body, None),
    };
    let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let good = digits(whole) && digits(fraction) && whole.len() + fraction.len() > 0 && exp.is_none_or(|e| !e.is_empty() && digits(e));
    good.then_some((body, single))
}

fn number(typed: &str, text: &str, notes: &mut Vec<String>) -> Result<Reading, String> {
    let shown = shorten(typed);
    let bad = || {
        let hint = if text.contains(['/', '^', '*', '×']) || text.contains(" x ") {
            "Calculations are not supported: enter one decimal number, with a power of ten as 1e-3."
        } else if text.contains(char::is_whitespace) && text.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '+' | '.')) {
            "Enter one number without spaces, or all the bits."
        } else {
            "Enter a number such as 0.1, the bits as hex such as 0x3DCCCCCD or as 32 or 64 binary digits, inf or nan."
        };
        format!("\"{shown}\" is not a number or a bit pattern. {hint}")
    };
    let mut clean = text.to_string();
    if text.contains('_') {
        // As in source code: only between digits.
        let parts: Vec<&str> = text.split('_').collect();
        let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
        if !parts.windows(2).all(|p| digit(p[0].chars().next_back()) && digit(p[1].chars().next())) {
            return Err(bad());
        }
        clean = parts.concat();
    }
    if clean.contains(',') {
        clean = without_commas(&clean, &shown, notes).ok_or_else(bad)??;
    }
    let (sign, unsigned) = match clean.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", clean.strip_prefix('+').unwrap_or(&clean)),
    };
    let (body, single) = plain_number(unsigned).ok_or_else(bad)?;
    Ok(Reading::Number { text: format!("{sign}{body}"), single })
}

/// "1,234.5" and "0,1" with a dot as decimal mark. `None` if it is no number.
fn without_commas(text: &str, shown: &str, notes: &mut Vec<String>) -> Option<Result<String, String>> {
    let start = text.len() - text.trim_start_matches(['-', '+']).len();
    let (sign, rest) = text.split_at(start);
    let end = rest.find(|c: char| !c.is_ascii_digit() && c != ',' && c != '.').unwrap_or(rest.len());
    let (mantissa, tail) = rest.split_at(end);
    let grouped = |s: &str| {
        let mut parts = s.split(',');
        let first = parts.next().unwrap_or("");
        (1..=3).contains(&first.len()) && !first.starts_with('0') && parts.all(|p| p.len() == 3)
    };
    if let Some((whole, fraction)) = mantissa.split_once('.') {
        return (grouped(whole) && !fraction.contains([',', '.'])).then(|| Ok(format!("{sign}{}.{fraction}{tail}", whole.replace(',', ""))));
    }
    if mantissa.matches(',').count() > 1 {
        return grouped(mantissa).then(|| Ok(format!("{sign}{}{tail}", mantissa.replace(',', ""))));
    }
    let (whole, fraction) = mantissa.split_once(',')?;
    if whole.is_empty() || fraction.is_empty() {
        return None;
    }
    let (thousands, decimal) = (format!("{sign}{whole}{fraction}{tail}"), format!("{sign}{whole}.{fraction}{tail}"));
    if grouped(mantissa) {
        return Some(Err(format!("\"{shown}\" could be {thousands} or {decimal}. Write it without a comma.")));
    }
    notes.push(format!("{shown} was read as {}: the comma is a decimal mark.", shorten(&decimal)));
    Some(Ok(decimal))
}

/// "1.8p+1" after 0x.
fn hex_float(negative: bool, text: &str) -> Option<HexFloat> {
    let (digits, power) = text.split_once('p')?;
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let unsigned = power.strip_prefix(['-', '+']).unwrap_or(power);
    if !is_hex(&format!("{whole}{fraction}")) || unsigned.is_empty() || !unsigned.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let far = if power.starts_with('-') { -1_000_000_000 } else { 1_000_000_000 };
    let mut exp = power.parse::<i64>().unwrap_or(far).clamp(-1_000_000_000, 1_000_000_000) - 4 * fraction.len() as i64;
    let (mut mantissa, mut more) = (0u128, false);
    for d in whole.chars().chain(fraction.chars()).filter_map(|c| c.to_digit(16)) {
        if mantissa >> 116 == 0 {
            mantissa = mantissa << 4 | u128::from(d);
        } else {
            exp += 4;
            more |= d != 0;
        }
    }
    Some(HexFloat { negative, mantissa, exp, more })
}
