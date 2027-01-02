//! Reads the number at the start of a field. Text with two plausible readings is an error, or is
//! read the usual way with a note.

/// Per field.
pub const MAX_CHARS: usize = 100;
/// Of the power of ten.
pub const MAX_EXPONENT: i32 = 99;

/// For messages: at most 40 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", s.get(..end).unwrap_or_default()),
        None => s.to_string(),
    }
}

/// One spelling for every minus, space, micro sign and Å; raised digits become ^ and digits.
pub fn clean(field: &str, text: &str) -> Result<String, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible."));
    }
    let mut out = String::new();
    let mut raised = false;
    for c in text.trim().chars() {
        let small = match c {
            '⁰' => Some('0'),
            '¹' => Some('1'),
            '²' => Some('2'),
            '³' => Some('3'),
            '⁴'..='⁹' => char::from_u32(c as u32 - '⁴' as u32 + '4' as u32),
            '⁻' => Some('-'),
            '⁺' => Some('+'),
            _ => None,
        };
        if small.is_some() && !raised && !out.ends_with('^') {
            out.push('^');
        }
        raised = small.is_some();
        match small.unwrap_or(c) {
            '\u{2010}'..='\u{2015}' | '\u{2212}' => out.push('-'),
            '\u{3bc}' => out.push('µ'),
            '\u{212b}' => out.push('Å'),
            // A followed by a combining ring.
            '\u{30a}' if out.ends_with('A') => {
                out.pop();
                out.push('Å');
            }
            c if c.is_whitespace() => out.push(' '),
            c => out.push(c),
        }
    }
    Ok(out)
}

/// 1,234,567 or, as in India, 12,34,567.
fn grouped(parts: &[&str]) -> bool {
    let Some((last, before)) = parts.split_last() else { return false };
    let Some((first, middle)) = before.split_first() else { return false };
    let size = if middle.iter().all(|p| p.len() == 3) { 3 } else { 2 };
    last.len() == 3 && (1..=size).contains(&first.len()) && *first != "0" && middle.iter().all(|p| p.len() == size)
}

/// The length of the digits at the start.
fn digits(s: &str) -> usize {
    s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len())
}

/// Takes the digits, points, commas, and groups of three after a space.
fn mantissa(text: &str) -> (&str, &str) {
    let mark = |s: &str| s.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(s.len());
    let mut end = mark(text);
    if (1..=3).contains(&end) && digits(text) == end && !text.starts_with('0') {
        while let Some(rest) = text.get(end..).and_then(|r| r.strip_prefix(' ')) {
            if digits(rest) != 3 {
                break;
            }
            end += 1 + mark(rest);
            if mark(rest) > 3 {
                break;
            }
        }
    }
    text.split_at(end)
}

/// The digits of an exponent, with a sign and in brackets if you like.
fn exponent(s: &str) -> Option<(i32, &str)> {
    let (s, bracket) = match s.strip_prefix('(') {
        Some(s) => (s, true),
        None => (s, false),
    };
    let (sign, s) = match s.strip_prefix('-') {
        Some(s) => (-1, s),
        None => (1, s.strip_prefix('+').unwrap_or(s)),
    };
    let (number, rest) = s.split_at(digits(s));
    if number.is_empty() {
        return None;
    }
    let rest = if bracket { rest.strip_prefix(')')? } else { rest };
    // Too many digits for an i32: over the limit in any case.
    Some((sign * number.parse::<i32>().unwrap_or(i32::MAX), rest))
}

/// The number at the start of `text` (from `clean`) and what follows it. `shown` is for messages.
/// `one_comma`: a comma can only be a decimal comma here.
pub fn read<'a>(field: &str, shown: &str, text: &'a str, one_comma: bool, notes: &mut Vec<String>) -> Result<(f64, &'a str), String> {
    let (negative, text) = match text.strip_prefix('-') {
        Some(t) => (true, t.trim_start()),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let (raw, after) = mantissa(text);
    if !raw.bytes().any(|b| b.is_ascii_digit()) {
        return Err(format!("{field}: \"{shown}\" does not start with a number."));
    }
    let unclear = || Err(format!("{field}: \"{shown}\" is not clear. Write the number without a thousands separator and with a decimal point, such as 1234.5."));
    if after.starts_with(['\'', '\u{2019}']) {
        return unclear();
    }

    let spaced = raw.contains(' ');
    let number = raw.replace(' ', "");
    let (commas, points) = (number.matches(',').count(), number.matches('.').count());
    let parts: Vec<&str> = number.split([',', '.']).collect();
    let (whole, fraction) = (parts[0], parts.last().copied().unwrap_or_default());
    let mut plain = match (commas, points) {
        (0, 0 | 1) => number.clone(),
        (1, 0) if !one_comma && grouped(&parts) && !spaced => {
            notes.push(format!("{field}: {number} was read as {}, with a thousands comma. If you meant {}, write it with a point.", number.replace(',', ""), number.replace(',', ".")));
            number.replace(',', "")
        }
        (1, 0) => {
            let read = number.replace(',', ".");
            notes.push(format!("{field}: {number} was read as {read}, with a decimal comma."));
            read
        }
        (_, 0) | (0, _) if grouped(&parts) && !spaced => {
            let read = parts.concat();
            notes.push(format!("{field}: {number} was read as {read}."));
            read
        }
        (1, _) | (_, 1) if !spaced => {
            let decimal_comma = number.rfind(',') > number.rfind('.');
            let whole = parts.split_last().map(|(_, w)| w).unwrap_or_default();
            if (if decimal_comma { commas } else { points }) != 1 || !grouped(whole) {
                return unclear();
            }
            let read = format!("{}.{fraction}", whole.concat());
            notes.push(format!("{field}: {number} was read as {read}."));
            read
        }
        _ => return unclear(),
    };
    if spaced {
        notes.push(format!("{field}: {raw} was read as one number, {plain}."));
    }

    let bad_power = || format!("{field}: the power of ten in \"{shown}\" is not clear. Write it as 5e14 or 5 x 10^14.");
    let (mut power, mut rest) = (None, after);
    let times = after.trim_start();
    if let Some((e, r)) = after.strip_prefix(['e', 'E']).and_then(exponent) {
        (power, rest) = (Some(e), r);
    } else if let Some(r) = after.strip_prefix('^') {
        if number != "10" {
            return Err(bad_power());
        }
        let (e, r) = exponent(r).ok_or_else(bad_power)?;
        plain = "1".into();
        (power, rest) = (Some(e), r);
    } else if let Some(r) = times.strip_prefix(['×', 'x', 'X', '*', '·', '⋅', '✕']) {
        let r = r.trim_start().strip_prefix("10").ok_or_else(bad_power)?;
        let raised = r.strip_prefix('^').or_else(|| r.strip_prefix("**"));
        // Without ^ only a sign shows where the exponent starts: 5x10-7, but 5x1014 is not clear.
        if raised.is_none() && !r.starts_with(['-', '+']) {
            return Err(bad_power());
        }
        let (e, r) = exponent(raised.unwrap_or(r)).ok_or_else(bad_power)?;
        if raised.is_none() {
            notes.push(format!("{field}: the power of ten was read as 10^{e}."));
        }
        (power, rest) = (Some(e), r);
    }

    // 1.550 would be 1550 where the point separates thousands. Longer whole parts are too common
    // in spectral lines, such as 589.592 nm, and the result shows how the number was read.
    if power.is_none() && commas == 0 && points == 1 && !one_comma && fraction.len() == 3 && (1..=2).contains(&whole.len()) && whole.bytes().any(|b| b != b'0') {
        notes.push(format!("{field}: {number} was read with a decimal point, not as {}.", parts.concat()));
    }
    let power = power.unwrap_or(0);
    if power.abs() > MAX_EXPONENT {
        return Err(format!("{field}: the power of ten in \"{shown}\" must be from -{MAX_EXPONENT} to {MAX_EXPONENT}."));
    }
    let value: f64 = format!("{plain}e{power}").parse().map_err(|_| format!("{field}: \"{shown}\" could not be read as a number."))?;
    Ok((if negative && value > 0.0 { -value } else { value }, rest))
}
