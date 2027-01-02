//! Finds the hydration of a starter in its line.
use crate::lex::{Token, Unit};
use crate::role;

pub fn is_word(token: Option<&Token>, list: &[&str]) -> bool {
    matches!(token, Some(Token::Word(w)) if list.contains(&w.to_lowercase().as_str()))
}

pub fn percent_of(token: Option<&Token>) -> Option<f64> {
    match token {
        Some(Token::Number { value, unit: Some(Unit::Percent), .. }) => Some(*value),
        _ => None,
    }
}

pub const HYDRATION: [&str; 2] = ["hydration", "hydrated"];

/// Takes the hydration of a starter out of a line that also has an amount: "at 100%", "100% hydration" and
/// "hydration 100%". A percentage on both sides of the word, or right behind "at 100%", can be either of
/// the two, so that is refused unless only one reading is possible.
pub fn take_hydration(tokens: &mut Vec<Token>, shown: &str) -> Result<Option<f64>, String> {
    let is_number = |t: &Token| matches!(t, Token::Number { .. });
    if tokens.iter().filter(|t| is_number(t)).count() < 2 {
        return Ok(None);
    }
    let either = || format!("\"{shown}\": either percentage can be the hydration. {}", role::STARTER_FORM);
    let found: Vec<usize> = (0..tokens.len()).filter(|i| is_word(tokens.get(*i), &HYDRATION)).collect();
    let (mut from, to, value);
    match found[..] {
        [] => {
            let Some(at) = (0..tokens.len()).find(|i| is_word(tokens.get(*i), &["at", "@", "with"]) && percent_of(tokens.get(i + 1)).is_some()) else { return Ok(None) };
            if percent_of(tokens.get(at + 2)).is_some() && !tokens[..at].iter().any(is_number) {
                return Err(either());
            }
            (from, to, value) = (at, at + 2, percent_of(tokens.get(at + 1)));
        }
        [word] => {
            let behind = word + 1 + usize::from(is_word(tokens.get(word + 1), &["of", "at"]));
            let before = word.checked_sub(1).and_then(|i| percent_of(tokens.get(i)));
            match (before, percent_of(tokens.get(behind))) {
                (Some(amount), Some(h)) => {
                    // 20% cannot be a hydration, so in "20% hydration 100%" it is the amount.
                    if crate::check_hydration(amount).is_ok() || crate::check_hydration(h).is_err() {
                        return Err(either());
                    }
                    (from, to, value) = (word, behind + 1, Some(h));
                }
                (None, Some(h)) => (from, to, value) = (word, behind + 1, Some(h)),
                (Some(h), None) => (from, to, value) = (word - 1, word + 1, Some(h)),
                (None, None) => return Ok(None),
            }
        }
        _ => return Err(format!("\"{shown}\" has two hydrations. Keep one.")),
    }
    while from > 0 && is_word(tokens.get(from - 1), &["at", "@", "with", "a"]) {
        from -= 1;
    }
    // "hydration 70% 700 g" has no other name
    if !tokens[..from].iter().chain(&tokens[to..]).any(|t| matches!(t, Token::Word(_))) {
        return Ok(None);
    }
    tokens.drain(from..to);
    Ok(value)
}
