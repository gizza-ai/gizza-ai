//! The name in front of a drink. A name may hold a number (Heineken 0.0), but not one that looks
//! like a count, a size or a strength: that would be lost.
use gizza_ai_number_text::shorten;

use crate::list::COLUMNS;
use crate::number::MAX_COUNT;
use crate::sizes::metric;
use crate::words::{beverage, container, is_about, is_amount_word, is_number_word, is_size_name, is_strength_word, tokens, Token};

pub const MAX_NAME: usize = 40;
/// Without a colon.
const MAX_WORDS: usize = 5;

/// `Name: ...`, without the colon in `ABV: 5%`.
pub fn split(line: &str) -> Result<(Option<String>, &str), String> {
    let Some((name, rest)) = line.split_once(':') else { return Ok((None, line)) };
    let words: Vec<String> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    if words.last().is_some_and(|w| is_strength_word(w)) {
        return Ok((None, line));
    }
    // The name of the field itself.
    if matches!(words.as_slice(), [w] if matches!(w.as_str(), "drink" | "drinks" | "volume" | "size")) {
        return Ok((None, rest));
    }
    let name = name.trim();
    if words.is_empty() {
        return Err("There is no name in front of the colon. Leave the colon out.".into());
    }
    if hides_an_amount(name) {
        return Err(format!("The name in front of the colon, \"{}\", has a number in it that looks like a count, size or strength, which would not be counted. Write these after the colon: \"Lager: 2 x 330 ml at 5%\". Two drinks go on two lines, or need a semicolon between them.", shorten(name, 40)));
    }
    if name.chars().count() > MAX_NAME {
        return Err(format!("The name in front of the colon is longer than {MAX_NAME} characters."));
    }
    Ok((Some(name.split_whitespace().collect::<Vec<_>>().join(" ")), rest))
}

fn is_unit(word: &str) -> bool {
    metric(word).is_some() || matches!(word, "oz" | "ounce" | "ounces" | "fl" | "fluid" | "floz")
}

/// `2 pints`, `Lager x3`, `Beer 5%`, `Two large beers`; not `Heineken 0.0`, `1664`, `Four Roses`, `No. 7`.
fn hides_an_amount(name: &str) -> bool {
    if name.chars().any(|c| matches!(c, '%' | '°' | 'º') || c.is_numeric() && !c.is_ascii_digit()) {
        return true;
    }
    let tokens = tokens(name);
    let word = |i: usize| match tokens.get(i).map(|t| &t.token) {
        Some(Token::Word(w, _)) => w.as_str(),
        _ => "",
    };
    let is_sign = |i: usize, signs: &str| matches!(tokens.get(i).map(|t| &t.token), Some(Token::Sign(c)) if signs.contains(*c));
    let all = 0..tokens.len();
    if all.clone().any(|i| is_amount_word(word(i))) {
        return true;
    }
    let first = all.clone().find(|&i| !matches!(tokens[i].token, Token::Sign(_)));
    let mut numbers = Vec::new();
    for i in all.clone() {
        match &tokens[i].token {
            // 2 Heineken could be a count; 1664 is too much for one.
            Token::Number(n) if first == Some(i) && n.replace(',', ".").parse::<f64>().map_or(true, |n| n <= f64::from(MAX_COUNT)) => return true,
            Token::Number(_) => {
                let before = if i > 0 && is_sign(i - 1, ".") { i.checked_sub(2) } else { i.checked_sub(1) };
                if !before.is_some_and(|b| matches!(word(b), "no" | "nr" | "number")) {
                    numbers.push(i);
                }
            }
            Token::Word(w, _) if is_number_word(w) => numbers.push(i),
            _ => {}
        }
    }
    let Some(&start) = numbers.first() else { return false };
    let is_plural = |w: &str| container(w).or(beverage(w)) == Some(true);
    all.clone().any(|i| is_sign(i, ",@×*✕✖()[]") || matches!(word(i), "x" | "pack" | "packs" | "crate" | "case" | "percent" | "pct" | "abv" | "alc" | "vol" | "proof"))
        || (start..tokens.len()).any(|i| is_plural(word(i)) || matches!(word(i), "pint" | "pints"))
        || numbers.iter().any(|&i| {
            let next = word(if is_sign(i + 1, "-") { i + 2 } else { i + 1 });
            is_unit(next) || is_size_name(next) || container(next).or(beverage(next)).is_some()
        })
}

/// What to say about a name that could be taken for more than a name.
pub fn note(name: &str) -> Option<String> {
    let words: Vec<String> = name.split(|c: char| !c.is_alphanumeric()).map(str::to_lowercase).collect();
    if name.contains(|c: char| c.is_ascii_digit()) || words.iter().any(|w| is_number_word(w)) {
        return Some(format!("The number in the name \"{name}\" is only shown. The result is for the count, size and strength after the colon."));
    }
    let is_size = words.iter().any(|w| matches!(w.as_str(), "double" | "triple" | "pint" | "pints"));
    is_size.then(|| format!("The name \"{name}\" is only shown. The result is for the count and size after the colon."))
}

/// Words that say something about the drink, or that are a part of a sentence: never in a name without a colon.
fn is_not_for_a_name(word: &str) -> bool {
    COLUMNS.contains(&word)
        || is_number_word(word)
        || is_size_name(word)
        || is_about(word)
        || is_unit(word)
        || container(word).is_some()
        || beverage(word) == Some(true)
        || matches!(
            word,
            "x" | "one" | "pint" | "pints" | "pack" | "packs" | "crate" | "case" | "schooner" | "schooners" | "pot" | "middy" | "nip" | "magnum" | "magnums" | "triple" | "us" | "usa" | "american" | "uk" | "british" | "imperial" | "percent" | "pct"
        )
        || matches!(
            word,
            "a" | "an" | "the" | "and" | "plus" | "or" | "at" | "with" | "without" | "in" | "for" | "from" | "to" | "up" | "mini" | "big" | "quarter" | "third" | "per" | "by" | "each" | "every" | "under" | "over" | "less" | "more" | "than" | "min" | "max" | "minus" | "between" | "not" | "no" | "nr" | "only" | "some" | "i" | "we" | "my" | "had" | "have" | "drank" | "total"
        )
}

/// `Guinness 568 ml at 4.2%`: the words in front of the first number, if none of them is known here
/// as a size or count, and what is behind them.
pub fn without_colon(line: &str) -> Option<(String, &str)> {
    let (front, rest) = line.split_at(line.find(|c: char| c.is_ascii_digit())?);
    // I25 ml is a typing error, not a name.
    if !front.ends_with(|c: char| c.is_whitespace() || c == ',') {
        return None;
    }
    let front = front.trim();
    let front = front.strip_suffix([',', '-', '–', '—', '@']).unwrap_or(front).trim();
    let parts: Vec<&str> = front.split_whitespace().collect();
    let name = parts.join(" ");
    let fits = |p: &&str| p.starts_with(char::is_alphabetic) && p.chars().all(|c| c.is_alphabetic() || matches!(c, '\'' | '’' | '.' | '-'));
    if parts.is_empty() || parts.len() > MAX_WORDS || name.chars().count() > MAX_NAME || name.chars().filter(|c| c.is_alphabetic()).count() < 2 || !parts.iter().all(|p| fits(p)) {
        return None;
    }
    let words: Vec<String> = name.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    let is_name = !words.iter().any(|w| is_not_for_a_name(w)) && words.iter().any(|w| beverage(w).is_none());
    is_name.then_some((name, rest))
}
