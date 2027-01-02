//! Text to whole numbers. Writing with two readings is an error that names them, or
//! carries a note that says which reading was used.
use crate::{short, MAX_CHARS, MAX_DIGITS, MAX_NUMBERS, MAX_TOTAL_DIGITS};
use num_bigint::{BigInt, BigUint};
use num_traits::Zero;

/// Spaces that only occur inside a number, to group its digits.
fn is_group_space(c: char) -> bool {
    matches!(c, '\u{a0}' | '\u{2007}' | '\u{2009}' | '\u{202f}')
}

fn is_blank(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Input repeated in a message, cut to a readable length.
fn quote(s: &str) -> String {
    let mut out: String = s.chars().take(40).collect();
    if s.chars().nth(40).is_some() {
        out.push('…');
    }
    format!("“{out}”")
}

fn split_sign(s: &str) -> (bool, &str) {
    match s.strip_prefix(['-', '−', '–']) {
        Some(rest) => (true, rest),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    }
}

/// 1 to 3 digits without a leading 0, then groups of exactly 3.
fn fits_thousands(groups: &[&str]) -> bool {
    let Some((first, rest)) = groups.split_first() else { return false };
    let first = split_sign(first).1;
    is_digits(first)
        && first.len() <= 3
        && !first.starts_with('0')
        && !rest.is_empty()
        && rest.iter().all(|g| g.len() == 3 && is_digits(g))
}

fn too_long(name: &str) -> String {
    format!("{name}: a number has more than {MAX_DIGITS} digits, which is the limit.")
}

fn digits(s: &str, name: &str) -> Result<BigUint, String> {
    if s.len() > MAX_DIGITS {
        return Err(too_long(name));
    }
    BigUint::parse_bytes(s.as_bytes(), 10).ok_or_else(|| format!("{name}: {} is not a whole number.", quote(s)))
}

/// A^B, A**B or AeB, with an optional +C or -C after it. None if it is not written that way.
fn power_form(s: &str, name: &str) -> Result<Option<BigInt>, String> {
    let (base, rest, scientific) = if let Some((a, b)) = s.split_once("**").or_else(|| s.split_once('^')) {
        (a, b, false)
    } else if let Some((a, b)) = s.split_once(['e', 'E']) {
        (a, b.strip_prefix('+').unwrap_or(b), true)
    } else {
        return Ok(None);
    };
    let (exponent, tail) = match rest.find(['+', '-', '−']) {
        Some(i) => (&rest[..i], Some(split_sign(&rest[i..]))),
        None => (rest, None),
    };
    if !is_digits(base) || !is_digits(exponent) || tail.is_some_and(|(_, c)| !is_digits(c)) {
        return Ok(None);
    }
    let too_large = || {
        format!(
            "{name}: {} has more than {MAX_DIGITS} digits, which is the limit. For a power modulo m, use \
             operation power with the base in numbers and the exponent in exponent.",
            quote(s)
        )
    };
    let base = digits(base, name)?;
    let trivial = base <= BigUint::from(1u8);
    let power: u32 = match exponent.parse() {
        Ok(n) => n,
        Err(_) if trivial => 1,
        Err(_) => return Err(too_large()),
    };
    let value = if scientific {
        if power as usize >= MAX_DIGITS {
            return Err(too_large());
        }
        base * BigUint::from(10u8).pow(power)
    } else {
        // The number has more than (bits - 1) * power bits, and a digit has at most 3.33.
        if !trivial && (base.bits() - 1) * u64::from(power) > MAX_DIGITS as u64 * 10 / 3 {
            return Err(too_large());
        }
        base.pow(power)
    };
    let mut value = BigInt::from(value);
    if let Some((minus, c)) = tail {
        let c = BigInt::from(digits(c, name)?);
        value = if minus { value - c } else { value + c };
    }
    if value.magnitude().to_string().len() > MAX_DIGITS {
        return Err(too_large());
    }
    Ok(Some(value))
}

/// One number. `alone` is true for a field that holds only one: there a comma or a space
/// can only group digits.
fn number(raw: &str, name: &str, alone: bool, notes: &mut Vec<String>) -> Result<BigInt, String> {
    let text = raw.trim_matches(is_blank);
    let (negative, body) = split_sign(text);
    let body = if alone { body.trim_start() } else { body };
    let signed = |n: BigUint| if negative { -BigInt::from(n) } else { BigInt::from(n) };
    if is_digits(body) {
        let n = digits(body, name)?;
        if body.len() > 1 && body.starts_with('0') && !n.is_zero() {
            notes.push(format!("{} was read as the decimal number {}, not as octal.", quote(text), short(&signed(n.clone()))));
        }
        return Ok(signed(n));
    }
    if let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        // to_string is slow for a very long number, so length is checked first.
        if hex.len() > MAX_DIGITS {
            return Err(too_long(name));
        }
        if !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            let n = BigUint::parse_bytes(hex.as_bytes(), 16).unwrap_or_default();
            if n.to_string().len() > MAX_DIGITS {
                return Err(too_long(name));
            }
            return Ok(signed(n));
        }
    }
    // A decimal part of only zeros. Three zeros could also be a thousands group.
    if let Some((whole, zeros)) = body.split_once('.') {
        if is_digits(whole) && !zeros.is_empty() && zeros.bytes().all(|b| b == b'0') && zeros.len() != 3 {
            let n = signed(digits(whole, name)?);
            notes.push(format!("{} was read as the whole number {}.", quote(text), short(&n)));
            return Ok(n);
        }
    }
    if let Some(separator) = body.chars().find(|c| !c.is_ascii_digit()) {
        let groups_digits = matches!(separator, '_' | '\'' | '’') || is_group_space(separator) || alone && matches!(separator, ',' | ' ');
        let groups: Vec<&str> = body.split(separator).collect();
        if groups_digits && fits_thousands(&groups) {
            let n = signed(digits(&groups.concat(), name)?);
            notes.push(format!("{} was read as the single number {}.", quote(text), short(&n)));
            return Ok(n);
        }
    }
    let compact = if alone { without_spaces_at_signs(body) } else { body.to_string() };
    if let Some(value) = power_form(&compact, name)? {
        let is_power = compact.contains(['^', '*']);
        if negative && (is_power || compact.contains(['+', '-', '−'])) {
            return Err(format!(
                "{name}: {} can be read in two ways, because of the minus sign at the start. Work out the value and enter that.",
                quote(text)
            ));
        }
        let value = if negative { -value } else { value };
        notes.push(format!("{} was read as {}.", quote(text), short(&value)));
        return Ok(value);
    }
    Err(format!("{name}: {} {}", quote(text), explain(body, alone)))
}

/// "10^9 + 7" to "10^9+7". Spaces between digits stay, so that they are still an error.
fn without_spaces_at_signs(s: &str) -> String {
    let parts: Vec<&str> = s.split(is_blank).filter(|p| !p.is_empty()).collect();
    let mut out = String::new();
    for part in parts {
        let joins = |c: Option<char>| c.is_some_and(|c| matches!(c, '^' | '*' | '+' | '-' | '−'));
        if !out.is_empty() && !joins(out.chars().last()) && !joins(part.chars().next()) {
            out.push(' ');
        }
        out.push_str(part);
    }
    out
}

/// Why this is not a whole number, and what to enter instead.
fn explain(body: &str, alone: bool) -> String {
    let lower = body.to_lowercase();
    if body.is_empty() || matches!(body, "-" | "+" | "−" | "–") {
        return "is a sign without a number. Write a negative number without a space, such as -7.".into();
    }
    if ["mod", "%", "gcd", "gcf", "hcf", "lcm", "="].iter().any(|w| lower.contains(w)) {
        return "is a calculation. Enter only numbers here: choose the operation, and put the exponent and the modulus in \
                their own fields."
            .into();
    }
    if let Some((whole, fraction)) = body.split_once('.') {
        if is_digits(whole) && fraction.len() == 3 && is_digits(fraction) {
            return format!("could be {whole}{fraction} or the decimal number {whole}.{fraction}. Write whole numbers without a point.");
        }
        if body.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
            return "is not a whole number. Only whole numbers work here, written without a point.".into();
        }
    }
    if alone && body.chars().all(|c| c.is_ascii_digit() || matches!(c, ',' | ';' | '-' | '−') || is_blank(c)) && body.contains(|c| matches!(c, ',' | ';') || is_blank(c)) {
        return "is not one number. This place takes one whole number; write it without commas or spaces.".into();
    }
    if body.contains(['+', '-', '−', '–', '*', '×', '/', '÷', '^', '!', '(', ')']) {
        return "is a calculation or a range. Enter whole numbers, such as 48 or -7. The only calculations accepted are forms such as \
                2^64, 2^255-19 and 1e9+7."
            .into();
    }
    if !body.is_empty() && body.bytes().all(|b| b.is_ascii_hexdigit()) {
        return "is not a decimal number. If it is hexadecimal, write 0x before it.".into();
    }
    "is not a whole number. Enter digits 0 to 9 with an optional minus sign, such as 48 or -7.".into()
}

fn checked_length<'a>(text: &'a str, name: &str) -> Result<&'a str, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{name}: the text is longer than {MAX_CHARS} characters, which is the limit."));
    }
    Ok(text.trim_matches(is_blank))
}

/// The one number of a field, or None if it is blank.
pub fn single(text: &str, name: &str, notes: &mut Vec<String>) -> Result<Option<BigInt>, String> {
    let text = checked_length(text, name)?;
    if text.is_empty() {
        return Ok(None);
    }
    number(text, name, true, notes).map(Some)
}

#[derive(Clone, Copy, PartialEq)]
enum Gap {
    /// A comma with nothing around it, which could also group digits.
    Comma,
    CommaSpace,
    Semicolon,
    Line,
    Space,
    And,
}

/// The numbers of a list.
pub fn list(text: &str, notes: &mut Vec<String>) -> Result<Vec<BigInt>, String> {
    let name = "numbers";
    let mut text = checked_length(text, name)?;
    for (open, close) in [('[', ']'), ('{', '}'), ('(', ')')] {
        if let Some(inner) = text.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
            text = inner.trim_matches(is_blank);
            break;
        }
    }
    let (tokens, gaps) = tokens(text)?;
    if tokens.len() > MAX_NUMBERS {
        return Err(format!("numbers: there are {} numbers, and the limit is {MAX_NUMBERS}.", tokens.len()));
    }
    two_readings(&tokens, &gaps, notes)?;
    let mut out = Vec::new();
    let mut total = 0;
    for (i, token) in tokens.iter().enumerate() {
        let n = number(token, name, false, notes)?;
        if i > 0 && gaps[i - 1] == Gap::Space && token.starts_with(['-', '−', '–']) {
            notes.push(format!("{} was read as a negative number in the list, not as a subtraction.", quote(token)));
        }
        total += n.magnitude().to_string().len();
        if total > MAX_TOTAL_DIGITS {
            return Err(format!("numbers: together the numbers have more than {MAX_TOTAL_DIGITS} digits, which is the limit."));
        }
        out.push(n);
    }
    Ok(out)
}

/// The items of the list, and what is between each two of them.
fn tokens(text: &str) -> Result<(Vec<&str>, Vec<Gap>), String> {
    let separates = |c: char| matches!(c, ',' | ';') || is_blank(c) && !is_group_space(c);
    let (mut tokens, mut gaps): (Vec<&str>, Vec<Gap>) = (Vec::new(), Vec::new());
    let mut and = false;
    let mut rest = text;
    while !rest.is_empty() {
        let end = rest.find(separates).unwrap_or(rest.len());
        let token = rest[..end].trim_matches(is_blank);
        rest = &rest[end..];
        let end = rest.find(|c| !separates(c)).unwrap_or(rest.len());
        let gap = &rest[..end];
        rest = &rest[end..];
        let marks = gap.matches([',', ';']).count();
        if marks > 1 || token.is_empty() && marks > 0 {
            return Err("numbers: there is an empty place between two separators. Remove the extra separator or add the number.".into());
        }
        if token == "&" || token.eq_ignore_ascii_case("and") {
            match gaps.last_mut() {
                Some(g) if !and && !rest.is_empty() && marks == 0 => *g = Gap::And,
                _ => return Err(format!("numbers: {} must be between two numbers.", quote(token))),
            }
            and = true;
            continue;
        }
        and = false;
        if !token.is_empty() {
            tokens.push(token);
            gaps.push(match gap {
                "," => Gap::Comma,
                g if g.contains(',') => Gap::CommaSpace,
                g if g.contains(';') => Gap::Semicolon,
                g if g.contains(['\n', '\r']) => Gap::Line,
                _ => Gap::Space,
            });
        }
    }
    Ok((tokens, gaps))
}

/// "1,500" can be 1500 or 1 and 500. In a list the comma and the space separate numbers.
/// This says so in a note, and refuses text where the other reading is as likely.
fn two_readings(tokens: &[&str], gaps: &[Gap], notes: &mut Vec<String>) -> Result<(), String> {
    // The gap after the last number is not between numbers.
    let between = gaps.get(..tokens.len().saturating_sub(1)).unwrap_or_default();
    for (kind, sign, sign_name, plural) in [(Gap::Comma, ",", "comma", "Commas"), (Gap::Space, " ", "space", "Spaces")] {
        if !between.contains(&kind) {
            continue;
        }
        let mut clusters: Vec<Vec<&str>> = vec![Vec::new()];
        for (i, token) in tokens.iter().enumerate() {
            if i > 0 && between[i - 1] != kind {
                clusters.push(Vec::new());
            }
            if let Some(c) = clusters.last_mut() {
                c.push(token);
            }
        }
        clusters.retain(|c| c.len() > 1);
        let all_fit = clusters.iter().all(|c| fits_thousands(c));
        let mixed = between.iter().any(|g| *g != kind);
        let hard_mix = kind == Gap::Comma && between.iter().any(|g| matches!(g, Gap::Semicolon | Gap::Line | Gap::Space));
        // "2,000" has a last group that nobody writes as a number of its own.
        let group = tokens
            .windows(2)
            .zip(between)
            .find(|(t, g)| **g == kind && t[1].len() == 3 && t[1].starts_with('0') && fits_thousands(t));
        let example = if let Some((t, _)) = group {
            t.join(sign)
        } else if mixed && (all_fit || hard_mix) {
            clusters[0].iter().take(4).copied().collect::<Vec<_>>().join(sign)
        } else {
            if all_fit {
                let parts: Vec<&str> = tokens.iter().take(3).copied().collect();
                let more = if tokens.len() > 3 { " …" } else { "" };
                notes.push(format!(
                    "{plural} separate numbers here, so {} was read as {}{more}. For one large number, leave out the {sign_name}.",
                    quote(&tokens.join(sign)),
                    parts.join(" and ")
                ));
            }
            continue;
        };
        return Err(format!(
            "numbers: in {} the {sign_name} could separate two numbers or be part of one. Write each number without separators inside, \
             and put a comma and a space between numbers, such as 1500, 2000.",
            quote(&example)
        ));
    }
    Ok(())
}
