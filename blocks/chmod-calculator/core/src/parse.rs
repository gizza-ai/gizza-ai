//! Reads a mode: octal digits, the letters of ls, a pasted ls -l line, or u=rwx,g=rx,o=r.
use crate::change::{apply_all, parse_change};
use crate::{clip, letters, octal_text, quoted, Kind, Umask, ALL, DEFAULT_UMASK, MAX_MODE_CHARS, RWX, SETGID, SETUID, STICKY};

/// How the mode was written, so that a changed mode can be written the same way.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    Octal,
    Letters,
}

#[derive(Debug)]
pub struct Mode {
    pub bits: u32,
    pub kind: Kind,
    pub form: Form,
    /// True for text such as `=rw`, where the umask decided.
    pub umask_used: bool,
    pub notes: Vec<String>,
}

pub struct Number {
    pub value: u32,
    /// How many digits were typed, with leading zeros.
    pub digits: usize,
    pub notes: Vec<String>,
}

/// Refuses text no field can take: too long, or with dashes a word processor has changed.
pub fn check_text(text: &str, what: &str, max: usize) -> Result<(), String> {
    let length = text.chars().count();
    if length > max {
        return Err(format!("{what} has {length} characters; the limit is {max}."));
    }
    if text.contains(['\u{2010}', '\u{2011}', '\u{2012}', '\u{2013}', '\u{2014}', '\u{2015}', '\u{2212}']) {
        return Err(format!("{what} has a long dash. Some programs turn one or two hyphens into it, so the original cannot be told. Type each hyphen again as -."));
    }
    Ok(())
}

/// What a decimal number means as a mode, if it is one a program could have printed.
fn decimal_reading(digits: &str) -> Option<String> {
    let value: u32 = digits.parse().ok()?;
    match value >> 12 {
        0 => Some(octal_text(value)),
        0o4 | 0o10 => Some(format!("{value:06o}")),
        _ => None,
    }
}

/// Modes common enough that a decimal number equal to one is probably no accident.
const COMMON: [u32; 17] =
    [0o400, 0o440, 0o444, 0o500, 0o550, 0o555, 0o600, 0o640, 0o644, 0o660, 0o664, 0o666, 0o700, 0o750, 0o755, 0o775, 0o777];

/// Octal digits, with or without 0o or leading zeros.
pub fn octal(text: &str, what: &str) -> Result<Number, String> {
    let low = text.to_ascii_lowercase();
    if let Some(hex) = low.strip_prefix("0x") {
        let hint = u32::from_str_radix(hex, 16).ok().filter(|v| *v <= ALL).map(|v| format!(" In octal it is {}.", octal_text(v)));
        return Err(format!("{} is hexadecimal. Write {what} in octal, such as 755.{}", quoted(text), hint.unwrap_or_default()));
    }
    if low.starts_with("0b") {
        return Err(format!("{} is binary. Write {what} in octal, such as 755: one digit for every three bits.", quoted(text)));
    }
    let example = if what == "the umask" { "022" } else { "755" };
    let digits = low.strip_prefix("0o").unwrap_or(&low);
    if digits.is_empty() {
        return Err(format!("There are no digits after 0o. Write {what} such as 0o755."));
    }
    if let Some(bad) = digits.chars().find(|c| !c.is_ascii_digit()) {
        return Err(match bad {
            ',' | '.' | '\'' | '_' => format!("{} has a separator in it. Write {what} as plain octal digits, such as 1755 or 755.", quoted(text)),
            c if c.is_whitespace() => format!("{} has a space in it. Enter only one mode, such as 755, without a file name. A change such as u+x goes in change.", quoted(text)),
            c => format!("{} in {} is not an octal digit. Write {what} with the digits 0 to 7, such as {example}.", quoted(&c.to_string()), quoted(text)),
        });
    }
    let plain = digits.len() == low.len() && !digits.starts_with('0');
    let decimal = decimal_reading(digits).filter(|_| plain && digits.len() > 1);
    let decimal_hint = decimal.as_ref().map(|d| format!(" If {} is a decimal number from a program, the mode is {d} in octal.", clip(digits))).unwrap_or_default();
    if let Some(bad) = digits.chars().find(|c| matches!(c, '8' | '9')) {
        return Err(format!("{bad} in {} is not an octal digit. Octal digits go from 0 to 7.{decimal_hint}", quoted(text)));
    }
    let significant = digits.trim_start_matches('0');
    if matches!(digits.len(), 9 | 12) && significant.chars().all(|c| c == '0' || c == '1') && !significant.is_empty() {
        let value = u32::from_str_radix(digits, 2).unwrap_or(0);
        return Err(format!("{} looks like binary. Write {what} in octal: {}.", quoted(text), octal_text(value)));
    }
    let value = match significant.len() {
        0 => 0,
        1..=6 => u32::from_str_radix(significant, 8).unwrap_or(u32::MAX),
        _ => return Err(format!("{} is too large for a mode. Write three or four octal digits, such as 755 or 4755.", quoted(text))),
    };
    if value > ALL && !(known_type(value >> 12).is_some() && (digits.len() >= 6 || value >> 12 == 4)) {
        return Err(format!("{} is too large for a mode. The highest is 7777.{decimal_hint}", quoted(text)));
    }
    let mut notes = Vec::new();
    if digits.len() < 3 && value > 0 {
        let filled: String = format!("{digits:0<3}");
        notes.push(format!("{} has fewer than three digits. Like chmod, this fills zeros in front: {value:03o}, not {filled}.", clip(text)));
    } else if plain && digits.len() == 3 {
        if let Some(d) = decimal.filter(|_| digits.parse().is_ok_and(|v| COMMON.contains(&v))) {
            notes.push(format!("Read {digits} as octal. If it is a decimal number, as in Kubernetes JSON or from Python, the mode is {d}."));
        }
    }
    Ok(Number { value, digits: digits.len(), notes })
}

/// The file type in the high digits of st_mode, as in 100644 or 40755.
fn known_type(high: u32) -> Option<char> {
    Some(match high {
        0o01 => 'p',
        0o02 => 'c',
        0o04 => 'd',
        0o06 => 'b',
        0o10 => '-',
        0o12 => 'l',
        0o14 => 's',
        _ => return None,
    })
}

/// True for text made only of the letters and hyphens of a full ls listing, such as rwxr-xr-x.
pub fn looks_like_permissions(text: &str) -> bool {
    let c: Vec<char> = text.chars().collect();
    matches!(c.len(), 9 | 10) && nine(&c[c.len() - 9..]).is_ok() && c.iter().any(|c| *c != '-')
}

/// The nine letters rwxr-xr-x as bits, or the place (from 0) that is wrong.
fn nine(c: &[char]) -> Result<u32, usize> {
    let mut bits = 0;
    for (i, &letter) in c.iter().enumerate() {
        let class = i / 3; // 0 owner, 1 group, 2 others
        let place = 0o400 >> i;
        let special = [SETUID, SETGID, STICKY][class.min(2)];
        bits |= match (i % 3, letter) {
            (_, '-') => 0,
            (0, 'r') | (1, 'w') | (2, 'x') => place,
            (2, 's') if class < 2 => place | special,
            (2, 'S') if class < 2 => special,
            (2, 't') if class == 2 => place | special,
            (2, 'T') if class == 2 => special,
            _ => return Err(i),
        };
    }
    Ok(bits)
}

/// A clear message for the letter at place `i` (from 0) that cannot stand there.
fn wrong_letter(shown: &str, c: &[char], i: usize) -> String {
    let class = ["owner", "group", "others"][(i / 3).min(2)];
    let allowed = match i % 3 {
        0 => "r or -",
        1 => "w or -",
        _ if i == 8 => "x, t, T or -",
        _ => "x, s, S or -",
    };
    let bad = c[i];
    let hint = match bad {
        'R' | 'W' | 'X' => " Use small letters; only S and T can be capitals.",
        's' | 'S' if i == 8 => " The s of setuid and setgid is in the owner or group part; the sticky bit is t.",
        't' | 'T' if i % 3 == 2 => " The sticky bit t is in the part for others; setuid and setgid are s.",
        _ => "",
    };
    format!("{} does not fit in {}: place {} of the nine letters ({class}) can be {allowed}.{hint}", quoted(&bad.to_string()), quoted(shown), i + 1)
}

fn type_note(kind: Kind, what: &str) -> String {
    format!("{what} is the file type ({}), not a permission.", kind.name())
}

/// Reads a mode. `umask` only matters for text such as `=rw`.
pub fn parse_mode(text: &str, umask: Umask) -> Result<Mode, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("Enter a mode, such as 755, rwxr-xr-x or a line of ls -l.".into());
    }
    check_text(text, "The mode", MAX_MODE_CHARS)?;
    if text.starts_with(|c: char| c.is_ascii_digit()) {
        let n = octal(text, "the mode")?;
        let mut notes = n.notes;
        let kind = if n.value > ALL {
            let kind = Kind::from_letter(known_type(n.value >> 12).unwrap_or('-')).unwrap_or(Kind::Unknown);
            notes.push(type_note(kind, &format!("The start of {} ({:o})", clip(text), n.value >> 12)));
            kind
        } else {
            Kind::Unknown
        };
        return Ok(Mode { bits: n.value & ALL, kind, form: Form::Octal, umask_used: false, notes });
    }
    if text.lines().filter(|l| !l.trim().is_empty()).count() > 1 {
        return Err("Enter one mode at a time. There is more than one line.".into());
    }
    let mut words = text.split_whitespace();
    let first = words.next().unwrap_or_default();
    let more = words.next().is_some();

    // rwx r-x r--: the three classes with spaces between them.
    let parts: Vec<&str> = text.split_whitespace().collect();
    if parts.len() == 3 && parts.iter().all(|p| p.chars().count() == 3 && p.chars().all(|c| "rwxsStT-".contains(c))) {
        let c: Vec<char> = parts.concat().chars().collect();
        let bits = nine(&c).map_err(|i| wrong_letter(text, &c, i))?;
        return Ok(Mode { bits, kind: Kind::Unknown, form: Form::Letters, umask_used: false, notes: Vec::new() });
    }

    let c: Vec<char> = first.chars().collect();
    let is_listing = c.iter().all(|c| c.is_ascii_alphabetic() || matches!(c, '-' | '+' | '.' | '@' | '?')) && matches!(c.len(), 9..=11);
    if is_listing {
        // The mark after the letters: + for an ACL, . for SELinux, @ for macOS attributes.
        let (body, mark) = match c.split_last() {
            Some((m @ ('+' | '.' | '@'), rest)) if rest.len() >= 9 => (rest, Some(*m)),
            _ => (&c[..], None),
        };
        if body.len() == 9 || body.len() == 10 {
            let (kind, nine_letters) = match body.split_first() {
                Some((letter, rest)) if body.len() == 10 => match Kind::from_letter(*letter) {
                    Some(kind) => (kind, rest),
                    None => return Err(format!("{} in front of {} is not a file type. In ls it is - for a file, d for a directory, or l, c, b, p or s. Without a type, write nine letters, such as rwxr-xr--.", quoted(&letter.to_string()), quoted(first))),
                },
                _ => (Kind::Unknown, body),
            };
            let looks_short = body.len() == 9 && nine(body).is_err() && nine(&body[1..]).is_ok() && Kind::from_letter(body[0]).is_some();
            if looks_short {
                return Err(format!("{} has 9 characters, and the first one looks like the file type of ls, so one permission letter is missing. Write rwxr-xr-x (9) or -rwxr-xr-x (10).", quoted(first)));
            }
            let bits = nine(nine_letters).map_err(|i| wrong_letter(first, nine_letters, i))?;
            if more && kind == Kind::Unknown {
                return Err(format!("There is more after {}. Enter only one mode, without a file name. A change such as u+x goes in change.", quoted(first)));
            }
            let mut notes = Vec::new();
            if more {
                notes.push(format!("Read only {first}; the rest of the line has no permissions."));
            }
            if mark == Some('+') {
                notes.push("The + means that the file has an ACL. Then the middle three letters are the ACL mask, not always what the group may do. Check with getfacl.".into());
            }
            return Ok(Mode { bits, kind, form: Form::Letters, umask_used: false, notes });
        }
    }
    not_a_listing(text, umask)
}

/// Text that is neither a number nor a listing: a full `u=rwx,g=rx,o=r`, a change, or a mistake.
fn not_a_listing(text: &str, umask: Umask) -> Result<Mode, String> {
    let first = text.split_whitespace().next().unwrap_or_default();
    if first.eq_ignore_ascii_case("chmod") {
        return Err("Enter only the mode, without the word chmod and the file name: 755 in mode, or a change such as u+x in change.".into());
    }
    let count = text.chars().count();
    if text.chars().all(|c| "rwxsStT-".contains(c)) && !matches!(text, "-r" | "-w" | "-x" | "-s" | "-t") {
        if count == 3 {
            if let Some(digit) = text.chars().zip([4, 2, 1]).zip("rwx".chars()).try_fold(0, |sum, ((c, v), l)| if c == l { Some(sum + v) } else if c == '-' { Some(sum) } else { None }) {
                return Err(format!("{} is only one class (octal digit {digit}). Write owner, group and others, such as {text}r-xr-x, or set one class with a change such as u={}.", quoted(text), text.replace('-', "")));
            }
        }
        let change = if text.starts_with('-') && count < 9 { format!(" To remove permissions, put {} in change and the starting mode here.", quoted(text)) } else { String::new() };
        return Err(format!("{} has {count} characters. Write nine, such as rwxr-xr--, or ten with the file type of ls in front, such as -rwxr-xr--.{change}", quoted(text)));
    }
    let actions = match parse_change(text, "The symbolic mode", &mut Vec::new()) {
        Ok(actions) => actions,
        Err(e) if text.contains(['=', '+']) && !text.contains(char::is_whitespace) => return Err(e),
        Err(_) => return Err(format!("{} is not a mode. Write octal digits (755), nine letters (rwxr-xr-x), a line of ls -l, or u=rwx,g=rx,o=rx.", quoted(text))),
    };
    // A mode if it sets everything, whatever was there before.
    let (from_none, from_all) = (apply_all(&actions, 0, false, umask.value, false), apply_all(&actions, RWX, false, umask.value, false));
    if from_none != from_all || !text.contains('=') {
        return Err(format!("{} changes an existing mode, so the result depends on it. Put it in change, and the starting mode, such as 644, in mode.", quoted(text)));
    }
    let mut notes = crate::change::pitfalls(&actions, text);
    notes.extend(crate::umask_note(&actions, 0, false, umask));
    Ok(Mode { bits: from_none, kind: Kind::Unknown, form: Form::Letters, umask_used: actions.iter().any(|a| a.uses_umask()), notes })
}

/// `text` with other permission bits, written the same way. For the tick boxes on the page.
pub fn with_bits(text: &str, bits: u32) -> String {
    let bits = bits & ALL;
    match parse_mode(text, Umask { value: DEFAULT_UMASK, assumed: true }) {
        Ok(Mode { kind, .. }) if kind != Kind::Unknown => format!("{}{}", kind.letter(), letters(bits)),
        Ok(Mode { form: Form::Letters, .. }) => letters(bits),
        _ => octal_text(bits),
    }
}
