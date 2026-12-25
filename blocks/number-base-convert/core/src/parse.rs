//! Reads the typed number: sign, prefix, separators, point, repeating digits.
use crate::{base_label, MAX_CHARS};

pub struct Parsed {
    pub base: u32,
    pub negative: bool,
    /// Digits in upper case, without separators.
    pub int: String,
    /// Length of the whole part with its leading zeros.
    pub int_len: usize,
    pub frac: String,
    /// The digits in parentheses, which repeat forever.
    pub rep: String,
    pub notes: Vec<String>,
}

impl Parsed {
    /// The number as it was read, such as "-0.1(6)".
    pub fn text(&self) -> String {
        let mut s = String::from(if self.negative { "-" } else { "" });
        s.push_str(&self.int);
        if !self.frac.is_empty() || !self.rep.is_empty() {
            s.push('.');
            s.push_str(&self.frac);
        }
        if !self.rep.is_empty() {
            s.push_str(&format!("({})", self.rep));
        }
        s
    }
}

fn show(c: char) -> String {
    if c.is_ascii_graphic() || c.is_alphanumeric() {
        format!("\"{c}\"")
    } else {
        format!("the character U+{:04X}", c as u32)
    }
}

/// "0-9 and A-F" for base 16.
fn digit_range(base: u32) -> String {
    let last = |n: u32| char::from_digit(n, 36).unwrap_or('?').to_ascii_uppercase();
    match base {
        2 => "0 and 1".into(),
        3..=10 => format!("0-{}", last(base - 1)),
        11 => "0-9 and A".into(),
        _ => format!("0-9 and A-{}", last(base - 1)),
    }
}

fn all_digits(s: &str, base: u32) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_digit(base))
}

/// 1e5, 1.5E-3
fn is_scientific(s: &str) -> bool {
    let Some((mantissa, exponent)) = s.split_once(['e', 'E']) else { return false };
    let exponent = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
    all_digits(&mantissa.replace('.', ""), 10) && all_digits(exponent, 10)
}

/// `from` is None for automatic: the prefix decides, otherwise decimal.
pub fn parse(input: &str, from: Option<u32>) -> Result<Parsed, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("Enter a number, such as 255, 0xFF or -12.75.".into());
    }
    let count = s.chars().count();
    if count > MAX_CHARS {
        return Err(format!("The number has {count} characters; the limit is {MAX_CHARS}."));
    }
    if s.contains(['\n', '\r', '\t', ';']) {
        return Err("Enter one number at a time. If this is one long number, remove the line breaks, tabs and semicolons.".into());
    }
    let mut notes = Vec::new();
    // No-break and thin spaces are used between groups of digits.
    let s: String = s.chars().map(|c| if matches!(c, '\u{a0}' | '\u{202f}' | '\u{2009}') { ' ' } else { c }).collect();
    let (negative, rest) = match s.strip_prefix(['-', '\u{2212}', '\u{2013}']) {
        Some(rest) => (true, rest),
        None => (false, s.strip_prefix('+').unwrap_or(&s)),
    };
    let rest = rest.trim_start();

    let (base, body) = read_prefix(rest, from, &mut notes)?;
    if body.is_empty() {
        return Err("There are no digits after the sign or prefix. Enter a number, such as 255 or 0xFF.".into());
    }
    let sign = if negative { "-" } else { "" };
    if base == 10 && is_scientific(body) {
        let hex = body.chars().all(|c| c.is_ascii_hexdigit());
        return Err(if from.is_none() && hex {
            format!("\"{sign}{body}\" can be scientific notation or a hexadecimal number. Write out all digits for the first, or set the base of the number (from_base) to 16 for the second.")
        } else {
            format!("Scientific notation such as {sign}{body} is not supported. Write out all digits.")
        });
    }
    let body = remove_commas(body, base, &mut notes)?;
    if body.contains("..") || body.contains('…') {
        return Err("Dots at the end do not say which digits repeat. Put the repeating digits in parentheses: 0.(3) is 0.333...".into());
    }
    if body.matches('.').count() > 1 {
        return Err("The number has more than one point. Use one point, before the fraction, and none between thousands: 1234567.5. Enter one number at a time.".into());
    }
    let (int, frac) = body.split_once('.').unwrap_or((&body, ""));
    let (frac, rep) = match frac.split_once('(') {
        None => (frac, ""),
        Some((frac, rep)) => match rep.strip_suffix(')') {
            Some(rep) if !rep.is_empty() && !rep.contains(['(', ')']) => (frac, rep),
            _ => return Err("Parentheses mark the repeating digits at the end, as in 0.1(6) for 0.1666...".into()),
        },
    };
    if int.contains(['(', ')']) {
        return Err("Parentheses are only for repeating digits after the point, as in 0.1(6) for 0.1666...".into());
    }
    let hint = Hint { auto: from.is_none() && base == 10, whole: rest, base };
    let (int_digits, spaced_int) = ungroup(int, base, false, &hint)?;
    let (frac_digits, spaced_frac) = ungroup(frac, base, true, &hint)?;
    let (rep_digits, spaced_rep) = ungroup(rep, base, true, &hint)?;
    if spaced_rep {
        return Err("Remove the spaces between the parentheses.".into());
    }
    if int_digits.is_empty() && frac_digits.is_empty() && rep_digits.is_empty() {
        return Err("There are no digits. Enter a number, such as 255 or 0.5.".into());
    }
    if spaced_int || spaced_frac {
        notes.push("The spaces are read as separators between groups of digits, so this is one number.".into());
    }
    if from.is_none() && base == 10 {
        let digits = [&int_digits[..], &frac_digits, &rep_digits].concat();
        if digits.len() > 1 && digits.chars().all(|c| c < '2') {
            notes.push("Read as a decimal number. If it is binary, set the base of the number (from_base) to 2 or write 0b in front.".into());
        } else if int_digits.len() > 1 && int_digits.starts_with('0') {
            notes.push("Read as a decimal number; the zero in front changes nothing. If it is octal, set the base of the number (from_base) to 8 or write 0o in front.".into());
        }
    }
    // 1.500 is one thousand five hundred in many countries.
    if base == 10 && frac_digits.len() == 3 && rep_digits.is_empty() && int_digits.len() <= 3 && !int_digits.trim_start_matches('0').is_empty() && body.contains('.') {
        let value = format!("{int_digits}.{frac_digits}");
        notes.push(format!("The point is read as a decimal point: {value} is not {int_digits}{frac_digits}."));
    }
    let int = int_digits.trim_start_matches('0');
    Ok(Parsed {
        base,
        negative,
        int_len: int_digits.len(),
        int: if int.is_empty() { "0".into() } else { int.into() },
        frac: frac_digits,
        rep: rep_digits,
        notes,
    })
}

/// The base, and the digits without the prefix.
fn read_prefix<'a>(s: &'a str, from: Option<u32>, notes: &mut Vec<String>) -> Result<(u32, &'a str), String> {
    const PREFIXES: [(&str, u32); 6] = [("0x", 16), ("0X", 16), ("0b", 2), ("0B", 2), ("0o", 8), ("0O", 8)];
    let found = PREFIXES.iter().find_map(|(p, base)| s.strip_prefix(p).map(|rest| (*p, *base, rest)));
    let Some((prefix, base, rest)) = found else { return Ok((from.unwrap_or(10), s)) };
    let digits = rest.strip_prefix('_').unwrap_or(rest);
    match from {
        None => Ok((base, digits)),
        Some(b) if b == base => Ok((base, digits)),
        // B, O and X are digits themselves in larger bases.
        Some(b) if prefix.chars().all(|c| c.is_digit(b)) => {
            if all_digits(digits, base) {
                notes.push(format!(
                    "The {prefix} in front is read as two digits of base {b}, not as a sign for {}. If you mean that, set the base of the number (from_base) to {base}.",
                    base_label(base)
                ));
            }
            Ok((b, s))
        }
        Some(b) => Err(format!(
            "The number starts with {prefix}, which means {}, but the base of the number (from_base) is {b}. Remove the prefix or set the base to {base}.",
            base_label(base)
        )),
    }
}

/// Commas are only accepted as thousands separators that cannot be anything else.
fn remove_commas(s: &str, base: u32, notes: &mut Vec<String>) -> Result<String, String> {
    let commas = s.matches(',').count();
    if commas == 0 {
        return Ok(s.into());
    }
    if base != 10 {
        return Err(format!("Remove the comma. In base {base}, use a point before the fraction and spaces or _ between groups of digits, and enter one number at a time."));
    }
    let (int, frac) = s.split_once('.').map_or((s, None), |(i, f)| (i, Some(f)));
    if frac.is_some_and(|f| f.contains(',')) {
        return Err("The number has a comma after a point. Use a point before the fraction and no thousands separators: 1234.5.".into());
    }
    let mut groups = int.split(',');
    let first = groups.next().unwrap_or("");
    let thousands = all_digits(first, 10) && first.len() <= 3 && !first.starts_with('0') && groups.all(|g| g.len() == 3 && all_digits(g, 10));
    let joined = int.replace(',', "");
    if thousands && (commas > 1 || frac.is_some()) {
        notes.push(format!("The commas are read as thousands separators: {joined}{}.", frac.map(|f| format!(".{f}")).unwrap_or_default()));
        return Ok(match frac {
            Some(f) => format!("{joined}.{f}"),
            None => joined,
        });
    }
    if thousands {
        return Err(format!("\"{s}\" can be read in two ways. Write {joined} if the comma separates thousands, or {} if it is a decimal comma.", int.replace(',', ".")));
    }
    if commas == 1 && frac.is_none() && int.split(',').all(|part| all_digits(part, 10)) {
        return Err(format!("Use a point before the fraction, not a comma: {}. Enter one number at a time.", int.replace(',', ".")));
    }
    Err("The commas are not in the places of thousands separators. Remove them, and enter one number at a time.".into())
}

struct Hint<'a> {
    auto: bool,
    whole: &'a str,
    base: u32,
}

/// Removes _ and spaces between digits, checks every digit, and says whether there were spaces.
fn ungroup(part: &str, base: u32, after_point: bool, hint: &Hint) -> Result<(String, bool), String> {
    if part.is_empty() {
        return Ok((String::new(), false));
    }
    if let Some(bad) = part.chars().find(|c| !c.is_digit(base) && !matches!(c, ' ' | '_')) {
        return Err(wrong_digit(bad, hint));
    }
    if part.split([' ', '_']).any(str::is_empty) {
        return Err("Put a single space or _ only between digits, not next to the point, the parentheses or another separator.".into());
    }
    let sizes: Vec<usize> = part.split(' ').map(|g| g.chars().filter(|c| *c != '_').count()).collect();
    if sizes.len() > 1 {
        // The group that may be shorter is the one farthest from the point.
        let (short, full) = if after_point { (sizes[sizes.len() - 1], &sizes[..sizes.len() - 1]) } else { (sizes[0], &sizes[1..]) };
        let size = full[0];
        let regular = short <= size && full.iter().all(|n| *n == size) && (base != 10 || size == 3 || (after_point && size == 5));
        if !regular {
            return Err(if base == 10 {
                "The spaces do not separate groups of three digits, so this looks like several numbers. Enter one number at a time, or remove the spaces.".into()
            } else {
                "The groups between the spaces differ in length, so this looks like several numbers. Enter one number at a time, or remove the spaces.".into()
            });
        }
    }
    let digits = part.chars().filter(|c| c.is_digit(base)).map(|c| c.to_ascii_uppercase()).collect();
    Ok((digits, sizes.len() > 1))
}

fn wrong_digit(bad: char, hint: &Hint) -> String {
    let (base, s) = (hint.base, hint.whole);
    let bare: String = s.chars().filter(|c| !matches!(c, ' ' | '_' | '.')).collect();
    let help = if ["#", "$", "&H", "&h", "\\x", "U+", "u+"].iter().any(|p| s.starts_with(p)) {
        "For a hexadecimal number, write 0x in front of the digits instead."
    } else if bad == '/' {
        "Write a fraction with a point; repeating digits go in parentheses: 1/3 is 0.(3)."
    } else if matches!(bad, '-' | '\u{2212}' | '\u{2013}' | '+' | '*') {
        "Enter one number, not a calculation or a range. A sign goes in front of everything, as in -0xFF."
    } else if bare.strip_suffix(['h', 'H']).is_some_and(|digits| all_digits(digits, 16)) {
        "For a hexadecimal number, remove the h and write 0x in front."
    } else if bad == 'O' || bad == 'o' {
        "This is the letter O, not a zero."
    } else if matches!(bad, 'l' | 'I') {
        "This is a letter, not the digit 1."
    } else if hint.auto && all_digits(&bare, 16) {
        "If the number is hexadecimal, set the base of the number (from_base) to 16 or write 0x in front."
    } else if hint.auto && all_digits(&bare, 36) {
        "Set the base of the number (from_base) to the base it is written in, up to 36."
    } else if bad.is_numeric() && !bad.is_ascii() {
        "Use the digits 0 to 9 and the letters A to Z."
    } else {
        "Check the number, or choose another base for it (from_base)."
    };
    format!("{} is not a digit in {}, which uses {}. {help}", capital(&show(bad)), base_label(base), digit_range(base))
}

fn capital(s: &str) -> String {
    s.strip_prefix("the ").map_or_else(|| s.to_string(), |rest| format!("The {rest}"))
}
