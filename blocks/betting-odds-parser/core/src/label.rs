//! Names before a colon or an equals sign. Names may be numbers or end in one (1, X, 2, Team 1),
//! and 5:2 is also a fraction, so the spaces and the form of the odds decide what a colon means.
use crate::parse::{digits_only, ends_in_digit, is_odds, shorten, starts_like_number, tokens};

pub struct Label<'a> {
    pub name: &'a str,
    pub odds: &'a str,
    /// The colon was between two digits, as in "Team 1:2.10".
    pub between_digits: bool,
}

pub const BETWEEN_DIGITS_NOTE: &str = "the number before the colon was read as a name or the end of a name, not as part of the odds. Write a fraction with whole numbers, such as 5/2.";

/// "Malay: -0.5" gives the form of one value.
pub fn form_name(label: &str) -> Option<&'static str> {
    let low = label.trim().to_lowercase();
    let low = low.strip_suffix(" odds").unwrap_or(&low);
    Some(match low {
        "decimal" => "decimal",
        "fractional" | "fraction" => "fractional",
        "american" | "moneyline" => "american",
        "hong kong" | "hong_kong" | "hongkong" | "hk" => "hong_kong",
        "indonesian" | "indo" => "indonesian",
        "malay" | "malaysian" => "malay",
        "probability" | "implied probability" => "probability",
        _ => return None,
    })
}

/// "1-0" and "2:1".
fn is_score(s: &str) -> bool {
    s.split_once(['-', ':']).is_some_and(|(a, b)| [a, b].iter().all(|n| digits_only(n) && n.len() < 3))
}

/// 5:2, 5 : 2 and 5 :2, but not "1: 2.5".
fn is_between_digits(left: &str, right: &str) -> bool {
    let name_like = right.starts_with(' ') && !left.ends_with(' ');
    ends_in_digit(left.trim_end()) && right.trim_start().starts_with(|c: char| c.is_ascii_digit()) && !name_like
}

/// Two whole numbers with a colon and nothing that tells a name from a fraction.
pub fn name_or_fraction(name: &str, odds: &str) -> String {
    let (name, odds) = (shorten(name), shorten(odds));
    format!("could be the name {name} with odds {odds}, or the fraction {name}/{odds}. Write \"{name}: {odds}.00\" or {name}/{odds}.")
}

/// None if the item has no name before a colon. The error completes `"item" ...`.
pub fn split_label(item: &str) -> Result<Option<Label<'_>>, String> {
    let mut between = None;
    for (i, c) in item.char_indices().filter(|(_, c)| matches!(c, ':' | '=')) {
        let (left, right) = (&item[..i], &item[i + 1..]);
        if c == ':' && is_between_digits(left, right) {
            between = between.or(Some((left.trim(), right.trim())));
        } else if c == '=' || !left.trim().is_empty() {
            let label = Label { name: left.trim(), odds: right.trim(), between_digits: false };
            if c == ':' {
                check_name(&label)?;
            }
            return Ok(Some(label));
        }
    }
    between.map_or(Ok(None), |(left, right)| between_digits(item, left, right))
}

/// The part before a colon that is clearly not inside a fraction.
fn check_name(label: &Label) -> Result<(), String> {
    let (name, odds) = (label.name, label.odds);
    // "1:2.10 X: 3.40"
    let holds_odds = name.split(':').skip(1).any(|p| p.split_whitespace().next().is_some_and(|w| is_odds(w) && !digits_only(w)));
    if holds_odds {
        return Err("has more than one value. Put each name with its odds on its own line.".into());
    }
    if name.chars().any(char::is_alphabetic) || !starts_like_number(name) || is_score(name) {
        return Ok(());
    }
    if !digits_only(name) {
        return Err(format!("has \"{}\" before the colon, which could be a line or odds. Write a name with a letter, such as \"Home: 2.50\" or \"Over 2.5: 1.90\".", shorten(name)));
    }
    if digits_only(odds) {
        return Err(name_or_fraction(name, odds));
    }
    Ok(())
}

/// The colon of "5:2", "1:2.10", "Team 1:2.10" and "Team 1:2".
fn between_digits<'a>(item: &'a str, left: &'a str, right: &'a str) -> Result<Option<Label<'a>>, String> {
    let all = tokens(&item.replace("-to-", "/"));
    let odds = tokens(&right.replace("-to-", "/"));
    // "evens 5:2" and "5:2 3:1" are lists.
    if all.len() > 1 && all.iter().all(|t| is_odds(t)) || odds.len() != 1 || !is_odds(&odds[0]) {
        return Ok(None);
    }
    if right.contains(':') {
        return Err("has more than one colon. Write a fraction with a slash and a space after the name, such as \"Home: 5/2\".".into());
    }
    let (before, last) = left.rsplit_once(' ').map_or(("", left), |(b, l)| (b.trim(), l));
    let label = |between_digits| Ok(Some(Label { name: left, odds: right, between_digits }));
    // "Home 2.10 Away 1:1.80" has two values; "fractional 5:2" has a form and no name.
    if before.split_whitespace().any(|w| starts_like_number(w) && !digits_only(w)) || form_name(before).is_some() {
        return Ok(None);
    }
    if !starts_like_number(last) {
        return label(false);
    }
    if !digits_only(last) {
        // "Over 2.5:1.90", but not "2.5:1.90"
        return if before.is_empty() { Ok(None) } else { label(true) };
    }
    let (whole, on) = odds[0].strip_suffix("on").map_or((odds[0].as_str(), false), |w| (w, true));
    if !digits_only(whole) {
        return label(true);
    }
    if before.is_empty() || on {
        return Ok(None);
    }
    let (left, before, last, right) = (shorten(left), shorten(before), shorten(last), shorten(right));
    Err(format!("could be the name \"{left}\" with odds {right}, or \"{before}\" with odds {last}/{right}. Write \"{left}: {right}.00\" or \"{before}: {last}/{right}\"."))
}
