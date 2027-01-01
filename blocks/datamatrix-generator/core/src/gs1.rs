//! GS1 element strings in bracket notation, such as `(01)09521234543213(10)ABC`.
use crate::ai_table::AIS;

pub(crate) struct Element {
    pub ai: String,
    pub value: String,
    /// Elements without a predefined length need FNC1 before the next element.
    pub predefined: bool,
}

const HOW: &str = "Write GS1 data as (01)09521234543213(17)261231(10)ABC123, and a literal bracket inside a value as \\( or \\)";

fn rule(ai: &str) -> Option<(bool, &'static str)> {
    AIS.iter()
        .find(|(lo, hi, _, _)| ai.len() == lo.len() && *lo <= ai && ai <= *hi)
        .map(|(_, _, predefined, spec)| (*predefined, *spec))
}

/// `(01)rest` → `("01", "rest")`, for two to four digits in brackets.
fn split_ai(s: &str) -> Option<(&str, &str)> {
    let (ai, rest) = s.strip_prefix('(')?.split_once(')')?;
    ((2..=4).contains(&ai.len()) && ai.bytes().all(|b| b.is_ascii_digit())).then_some((ai, rest))
}

/// Does the text start like GS1 bracket notation? `(415) 555-2671` and `(10) items left` do not.
pub(crate) fn looks_like(s: &str) -> bool {
    let Some((ai, rest)) = split_ai(s.trim_start()) else { return false };
    let Some((_, spec)) = rule(ai) else { return false };
    if !rest.starts_with(char::is_whitespace) {
        return true;
    }
    let first = rest.split('(').next().unwrap_or("").trim();
    !first.is_empty() && first.chars().all(|c| allowed(spec.as_bytes()[0], c))
}

/// Text without brackets that starts with (01) and a valid GTIN-14, followed by more.
pub(crate) fn looks_like_plain(s: &str) -> bool {
    s.len() > 16
        && s.get(..16).is_some_and(|h| h.starts_with("01") && h.bytes().all(|b| b.is_ascii_digit()) && check_digit(&h[2..]).is_none())
}

/// Character sets of the GS1 General Specifications: N digits, X set 82, Y set 39, Z base64url.
fn allowed(kind: u8, c: char) -> bool {
    match kind {
        b'N' => c.is_ascii_digit(),
        b'X' => c.is_ascii_alphanumeric() || "!\"%&'()*+,-./:;<=>?_".contains(c),
        b'Y' => c.is_ascii_digit() || c.is_ascii_uppercase() || "#-/".contains(c),
        _ => c.is_ascii_alphanumeric() || "-_=".contains(c),
    }
}

/// GS1 mod-10 check digit: the right digit, if the last one is wrong.
fn check_digit(digits: &str) -> Option<u32> {
    let (body, last) = digits.split_at(digits.len() - 1);
    let sum: u32 = body.bytes().rev().enumerate().map(|(i, b)| u32::from(b - b'0') * if i % 2 == 0 { 3 } else { 1 }).sum();
    let want = (10 - sum % 10) % 10;
    (last != want.to_string()).then_some(want)
}

fn date_error(digits: &str, rule: &str) -> Option<String> {
    let (year, md) = digits.split_at(digits.len() - 4);
    let (y, m, d): (u32, u32, u32) = (year.parse().ok()?, md[..2].parse().ok()?, md[2..].parse().ok()?);
    // A two-digit year stands for 1950 to 2099, where every fourth year is a leap year.
    let leap = if year.len() == 2 { y % 4 == 0 } else { y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) };
    let days = match m {
        2 => 28 + u32::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    let form = if year.len() == 2 { "YYMMDD" } else { "YYYYMMDD" };
    let zero_ok = rule == "yymmd0";
    if days == 0 || d > days || (d == 0 && !zero_ok) {
        let hint = if zero_ok { "; day 00 means the whole month" } else { "" };
        return Some(format!("{digits} is not a date; write {form}{hint}"));
    }
    None
}

fn check_value(ai: &str, value: &str, spec: &str) -> Result<(), String> {
    let fail = |why: String| Err(format!("GS1 ({ai}): {why}."));
    let wants = |s: &str| {
        s.split(' ')
            .map(|c| {
                let core = c.trim_matches(['[', ']']).split(',').next().unwrap_or("");
                let kind = if core.starts_with('N') { "digits" } else { "characters" };
                let n = &core[1..];
                let n = n.strip_prefix("..").map_or(n.to_string(), |m| format!("1 to {m}"));
                if c.starts_with('[') { format!("optionally {n} {kind}") } else { format!("{n} {kind}") }
            })
            .collect::<Vec<_>>()
            .join(", then ")
    };
    let mut rest = value;
    for comp in spec.split(' ') {
        let optional = comp.starts_with('[');
        let mut parts = comp.trim_matches(['[', ']']).split(',');
        let format = parts.next().unwrap_or("");
        if rest.is_empty() && optional {
            break;
        }
        let kind = format.as_bytes()[0];
        let have = rest.chars().count();
        let (min, max) = match format[1..].strip_prefix("..") {
            Some(m) => (1, m.parse().unwrap_or(0)),
            None => (format[1..].parse().unwrap_or(0), format[1..].parse().unwrap_or(0)),
        };
        let take = have.min(max);
        let end = rest.char_indices().nth(take).map_or(rest.len(), |(i, _)| i);
        let (part, tail) = rest.split_at(end);
        if let Some(c) = part.chars().find(|c| !allowed(kind, *c)) {
            let hint = if kind == b'N' { format!("it takes {}", wants(spec)) } else { "GS1 values use letters, digits and a few signs, without spaces or accents".into() };
            return fail(format!("the character {c:?} is not allowed; {hint}"));
        }
        if take < min {
            let total = value.chars().count();
            let gtin = matches!(ai, "01" | "02" | "03") && matches!(total, 8 | 12 | 13);
            let hint = if gtin { format!("; a GTIN-{total} is written with zeros in front: {value:0>14}") } else { String::new() };
            return fail(format!("needs {} but has {total}{hint}", wants(spec)));
        }
        for lint in parts {
            let problem = match lint {
                "csum" => check_digit(part).map(|d| format!("the check digit of {part} should be {d}, not {}", &part[part.len() - 1..])),
                date => date_error(part, date),
            };
            if let Some(p) = problem {
                return fail(p);
            }
        }
        rest = tail;
    }
    if !rest.is_empty() {
        return fail(format!("has {} characters but takes {}", value.chars().count(), wants(spec)));
    }
    Ok(())
}

pub(crate) fn parse(data: &str) -> Result<Vec<Element>, String> {
    let mut rest = data.trim();
    let mut out: Vec<Element> = Vec::new();
    if !rest.starts_with('(') {
        return Err(format!("GS1 data must start with an Application Identifier in brackets. {HOW}."));
    }
    while !rest.is_empty() {
        let Some((ai, tail)) = split_ai(rest) else {
            let shown: String = rest.chars().take(12).collect();
            return Err(format!("{shown:?} does not start with an Application Identifier of 2 to 4 digits in brackets. {HOW}."));
        };
        let Some((predefined, spec)) = rule(ai) else {
            return Err(format!("({ai}) is not a GS1 Application Identifier. {HOW}."));
        };
        let mut value = String::new();
        let mut next = tail.len();
        let mut chars = tail.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            match c {
                '\\' if matches!(chars.peek(), Some((_, '(' | ')'))) => value.extend(chars.next().map(|(_, c)| c)),
                '(' => {
                    next = i;
                    break;
                }
                ')' => return Err(format!("GS1 ({ai}): there is a closing bracket in the value. {HOW}.")),
                _ => value.push(c),
            }
        }
        // Labels are often printed with spaces around the values; GS1 values have none.
        let value = value.trim().to_string();
        if value.is_empty() {
            return Err(format!("GS1 ({ai}) has no value. {HOW}."));
        }
        check_value(ai, &value, spec)?;
        if out.iter().any(|e| e.ai == ai) {
            return Err(format!("GS1 ({ai}) is there twice. One symbol describes one item; remove one, or write a literal bracket as \\( ."));
        }
        out.push(Element { ai: ai.to_string(), value, predefined });
        rest = &tail[next..];
    }
    Ok(out)
}
