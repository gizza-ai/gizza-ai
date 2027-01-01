//! Raw Punycode (RFC 3492) of one string: no prefix, no labels, no normalisation.
use crate::uni::{nfc, odd, quote, show};
use crate::Direction;
use idna::punycode;
use serde::Serialize;

/// Encoding and decoding take time that grows with the square of the length.
pub const MAX_TEXT: usize = 2_000;
pub const MAX_PUNYCODE: usize = 10_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Raw {
    pub direction: &'static str,
    pub result: String,
    pub unicode: String,
    pub punycode: String,
}

pub fn run(input: &str, direction: Direction, notes: &mut Vec<String>) -> Result<Raw, String> {
    let s = input.trim_matches(['\n', '\r']);
    if s.contains(['\n', '\r']) {
        return Err("Raw mode converts one string, but the input has several lines. Convert the lines one at a time, or use mode idna for a list of domain names.".into());
    }
    if s.starts_with(' ') || s.ends_with(' ') {
        notes.push("The string starts or ends with a space. Raw mode keeps it as part of the string.".into());
    }
    let decode = match direction {
        Direction::ToAscii => false,
        Direction::ToUnicode => true,
        Direction::Auto => s.is_ascii(),
    };
    if !decode {
        return encode(s, notes);
    }
    let auto = direction == Direction::Auto;
    let raw = decode_text(s).map_err(|e| {
        let hint = if auto { " It was read as Punycode because it is all ASCII; to encode it instead, set direction to to_ascii." } else { "" };
        format!("{e}{hint}")
    })?;
    if auto {
        notes.push("The string is all ASCII, so it was read as Punycode and decoded. To encode it instead, set direction to to_ascii.".into());
    }
    if let Some(c) = raw.unicode.chars().find(|&c| !c.is_ascii() && odd(c)) {
        notes.push(format!("The decoded string contains {}, so the input was probably not Punycode.", show(c)));
    }
    if raw.unicode.is_ascii() {
        notes.push("The decoded string is all ASCII. In raw Punycode, such a string is itself followed by a hyphen; in a domain name it would not be encoded at all.".into());
    }
    Ok(raw)
}

fn encode(s: &str, notes: &mut Vec<String>) -> Result<Raw, String> {
    let count = s.chars().count();
    if count > MAX_TEXT {
        return Err(format!("The string has {count} characters; raw mode encodes at most {MAX_TEXT}."));
    }
    let punycode = punycode::encode_str(s).ok_or("The string cannot be encoded: a number in the Punycode algorithm becomes too large.")?;
    if s.is_ascii() {
        notes.push("The string is all ASCII, so its Punycode is the string itself and a hyphen. In a domain name it would not be encoded at all.".into());
    }
    let composed = nfc(s);
    if composed != s {
        let other = punycode::encode_str(&composed).unwrap_or_default();
        notes.push(format!("Raw mode does not normalise. In composed form (NFC), which domain names use, the string would give {}.", quote(&other)));
    }
    if s.chars().any(char::is_uppercase) {
        notes.push("Raw mode keeps capitals. A domain name is made lower case first, which can give another result.".into());
    }
    Ok(Raw { direction: "to_ascii", result: punycode.clone(), unicode: s.into(), punycode })
}

fn decode_text(s: &str) -> Result<Raw, String> {
    let q = quote(s);
    if let Some(c) = s.chars().find(|c| !c.is_ascii()) {
        return Err(format!("{q} is not Punycode: it contains {}, and Punycode is all ASCII. To encode the string, set direction to to_ascii.", show(c)));
    }
    if s.len() > MAX_PUNYCODE {
        return Err(format!("The string has {} characters; raw mode decodes at most {MAX_PUNYCODE}.", s.len()));
    }
    if let Some(rest) = s.get(..4).filter(|p| p.eq_ignore_ascii_case("xn--")).and_then(|_| s.get(4..)) {
        return Err(format!(
            "{q} starts with xn--, the prefix of a domain label, which is not part of raw Punycode. Use mode idna, or remove the prefix: {}.",
            quote(rest)
        ));
    }
    let Some(unicode) = punycode::decode_to_string(s) else {
        let digits = s.rsplit_once('-').map_or(s, |(_, d)| d);
        let why = match digits.chars().find(|c| !c.is_ascii_alphanumeric()) {
            Some(c) => format!("after the last hyphen it may have only letters and digits, but it contains {}", show(c)),
            None => "the letters and digits at its end do not give a whole number of characters in Unicode".into(),
        };
        return Err(format!("{q} is not valid Punycode: {why}."));
    };
    Ok(Raw { direction: "to_unicode", result: unicode.clone(), unicode, punycode: s.into() })
}
