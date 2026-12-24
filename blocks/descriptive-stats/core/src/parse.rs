//! Reading the pasted list of numbers.

const HINT: &str = "Use plain numbers like 5, -3.2 or 1234.5: remove currency symbols, units, % signs, brackets and thousands separators, and type a minus sign as a hyphen.";

/// Spaces that number formatting puts inside a number (no-break and thin).
fn is_grouping_space(c: char) -> bool {
    matches!(c, '\u{a0}' | '\u{202f}' | '\u{2009}')
}

fn is_separator(c: char) -> bool {
    c.is_whitespace() || c == ',' || c == ';'
}

/// Text for an error message, shortened if it is long.
fn quote(text: &str) -> String {
    let mut s: String = text.chars().take(30).collect();
    if s.len() < text.len() {
        s.push('…');
    }
    format!("'{s}'")
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn unsigned(s: &str) -> &str {
    s.strip_prefix(['-', '+']).unwrap_or(s)
}

/// The part of a token before its decimal point or exponent.
fn whole_part(token: &str) -> &str {
    &token[..token.find(['.', 'e', 'E']).unwrap_or(token.len())]
}

/// "1,234", "1,234,567.8" or "1,00,000": could be one number with thousands
/// (or lakh) separators.
fn looks_grouped(chunk: &str) -> bool {
    let (whole, rest) = chunk.split_at(whole_part(chunk).len());
    let groups: Vec<&str> = unsigned(whole).split(',').collect();
    let [first, middle @ .., last] = &groups[..] else {
        return false;
    };
    !rest.contains(',')
        && groups.iter().all(|g| all_digits(g))
        && first.len() <= 3
        && !first.starts_with('0')
        && last.len() == 3
        && (middle.iter().all(|g| g.len() == 3)
            || (first.len() <= 2 && middle.iter().all(|g| g.len() == 2)))
}

/// "3,5", "3,5e2" or "1.234,5": could be one number with a decimal comma.
fn looks_decimal_comma(chunk: &str) -> bool {
    let Some((whole, fraction)) = chunk.split_once(',') else {
        return false;
    };
    let (digits, exponent) = fraction.split_at(whole_part(fraction).len());
    let mut groups = unsigned(whole).split('.');
    all_digits(digits)
        && (exponent.is_empty() || format!("1{exponent}").parse::<f64>().is_ok())
        && groups.next().is_some_and(all_digits)
        && groups.all(|g| all_digits(g) && g.len() == 3)
}

fn unclear(text: &str) -> String {
    format!(
        "{} could be one number or several. Write numbers without thousands separators and with a decimal point, like 1234.5, and put a space between separate values.",
        quote(text)
    )
}

/// Reject commas (and formatting spaces) that may be part of a number, instead
/// of guessing. One unbroken run such as `120,135,128` is a list; when another
/// separator is present too, commas are accepted only if some run of them
/// cannot be a single number (`1,2,3` on each line).
fn check_commas(text: &str) -> Result<(), String> {
    let (mut chunks, mut suspect, mut is_list) = (0, None, false);
    for chunk in text.split(|c: char| c == ';' || (c.is_whitespace() && !is_grouping_space(c))) {
        let spaced = chunk.trim_matches(is_separator);
        if spaced.contains(is_grouping_space) {
            for part in spaced.split(',') {
                let part = part.trim();
                if looks_grouped(&part.replace(is_grouping_space, ",")) {
                    return Err(unclear(part));
                }
            }
        }
        for run in spaced.split(is_grouping_space) {
            let run = run.trim_matches(',');
            if run.is_empty() {
                continue;
            }
            chunks += 1;
            if run.contains(',') {
                if looks_grouped(run) || looks_decimal_comma(run) {
                    suspect.get_or_insert(run);
                } else {
                    is_list = true;
                }
            }
        }
    }
    match suspect {
        Some(run) if chunks > 1 && !is_list => Err(unclear(run)),
        _ => Ok(()),
    }
}

/// Reject `45,000` and `45 000` wherever they appear: `000` or `050` straight
/// after a short whole number is the rest of that number. Zero-padded lists
/// (`001 002 010`, `120 095 110`) are left alone.
fn check_zero_groups(text: &str, tokens: &[(usize, &str)]) -> Result<(), String> {
    let first = unsigned(tokens[0].1);
    let padded = (first.len() > 1 && first.starts_with('0') && all_digits(first))
        || tokens.iter().all(|(_, t)| {
            let whole = unsigned(whole_part(t));
            whole.len() == 3 && whole != "000"
        });
    if padded {
        return Ok(());
    }
    for pair in tokens.windows(2) {
        let ((start, head), (next, tail)) = (pair[0], pair[1]);
        let group = whole_part(tail);
        if all_digits(unsigned(head))
            && unsigned(head).len() <= 3
            && all_digits(group)
            && group.len() == 3
            && group.starts_with('0')
            && matches!(&text[start + head.len()..next], "," | " ")
        {
            return Err(unclear(&text[start..next + tail.len()]));
        }
    }
    Ok(())
}

/// Parse numbers separated by whitespace, commas or semicolons.
pub fn parse_numbers(text: &str) -> Result<Vec<f64>, String> {
    let mut tokens: Vec<(usize, &str)> = Vec::new();
    let mut start = 0;
    for piece in text.split_inclusive(is_separator) {
        let token = piece.trim_end_matches(is_separator);
        if !token.is_empty() {
            tokens.push((start, token));
        }
        start += piece.len();
    }
    if tokens.is_empty() {
        return Err("no numbers found — provide a list separated by spaces, commas, semicolons, or newlines".into());
    }

    let mut nums = Vec::with_capacity(tokens.len());
    for (_, t) in &tokens {
        let n: f64 = t
            .parse()
            .map_err(|_| format!("{} is not a number. {HINT}", quote(t)))?;
        if !n.is_finite() {
            return Err(format!(
                "{} is not a finite number. Remove it, or use a value below about 1.8e308.",
                quote(t)
            ));
        }
        let digits = &t[..t.find(['e', 'E']).unwrap_or(t.len())];
        if n == 0.0 && digits.contains(|c: char| matches!(c, '1'..='9')) {
            return Err(format!("{} is too close to zero to represent.", quote(t)));
        }
        nums.push(n);
    }
    check_commas(text)?;
    check_zero_groups(text, &tokens)?;
    Ok(nums)
}
