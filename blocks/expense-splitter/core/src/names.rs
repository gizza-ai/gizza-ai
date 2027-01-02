//! Names of people: what can be one, and when two of them are the same.

use crate::amount::amount;
use crate::MAX_NAME;
use gizza_ai_number_text::shorten;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// Words that stand for a person who should be named.
const PRONOUNS: &[&str] = &["i", "me", "my", "myself", "mine", "we", "us", "our", "ourselves", "you", "your", "he", "him", "she", "they", "them", "themselves", "himself", "herself"];
/// Words that say who shares or how much, which only the accepted forms can say.
const MEANING: &[&str] = &[
    "all", "already", "also", "another", "back", "between", "both", "but", "did", "didn't", "each", "equally", "everybody", "everyone", "except", "excluding", "gave", "had", "half", "has", "have", "including", "just", "minus", "never", "nobody",
    "not", "nothing", "only", "others", "owe", "owed", "owes", "paid", "pays", "people", "per", "plus", "rest", "spent", "split", "subtotal", "sum", "too", "total", "without",
];
/// More words that are not in a name. In a remark they are harmless.
const OTHER: &[&str] = &["for", "from", "on", "the", "then", "to", "today", "with", "yesterday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
/// Small words inside a name that is written with capitals.
const PARTICLES: &[&str] = &["af", "al", "av", "bin", "bint", "da", "das", "de", "del", "della", "den", "der", "di", "do", "dos", "du", "e", "el", "ibn", "la", "le", "ter", "ten", "van", "von", "y", "zu"];

/// Words that mean all people in the text.
pub fn is_everyone(text: &str) -> bool {
    ["everyone", "everybody", "all"].iter().any(|w| text.trim().eq_ignore_ascii_case(w))
}

/// The name with single spaces.
pub fn name(text: &str) -> Result<String, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let name: String = words.join(" ").nfc().collect();
    let shown = shorten(&name, MAX_NAME);
    if name.is_empty() {
        return Err("a name is missing. Write for example \"Ann paid 90 for Ann, Bob, Cy\".".into());
    }
    if name.chars().count() > MAX_NAME {
        return Err(format!("\"{shown}\" is too long for a name. A name has at most {MAX_NAME} characters."));
    }
    let plain = name.to_lowercase().replace('’', "'");
    for word in plain.split(' ') {
        if PRONOUNS.contains(&word) {
            return Err(format!("\"{shown}\" does not say who it is. Write the name of the person, the same in every line."));
        }
        if MEANING.contains(&word) || OTHER.contains(&word) {
            return Err(format!("\"{shown}\" is not a name, because of the word \"{word}\". {}", crate::read::FORMS));
        }
        if word.starts_with(|c: char| c.is_numeric()) {
            return Err(format!("\"{shown}\" is not a name: \"{}\" is a number. Write Person1 without a space, not Person 1. Unequal shares cannot be entered.", shorten(word, 20)));
        }
    }
    if let Some(c) = name.chars().find(|c| !in_name(*c)) {
        return Err(format!("\"{shown}\" is not a name, because of the character {c:?}. A name has letters, digits, spaces, hyphens, apostrophes and points. Put commas between names."));
    }
    if !plain.split(' ').all(|w| w.trim_start_matches(['\'', '-', '.']).starts_with(char::is_alphabetic)) || name.starts_with(['-', '.']) {
        return Err(format!("\"{shown}\" is not a name. Each part of a name starts with a letter."));
    }
    // "Ann finally paid 90" is not about a person called Ann finally.
    if name.starts_with(char::is_uppercase) {
        if let Some(word) = name.split(' ').find(|w| w.starts_with(char::is_lowercase) && !PARTICLES.contains(w)) {
            return Err(format!("\"{shown}\" is unclear: is \"{word}\" part of the name? Then write it with a capital letter. If not, leave it out."));
        }
    }
    Ok(name)
}

fn in_name(c: char) -> bool {
    c.is_alphanumeric() || is_combining_mark(c) || "'’-. \u{200c}\u{200d}".contains(c)
}

/// The words in lower case, without punctuation: `bob` and `s` in `Bob's`.
pub fn words(text: &str) -> Vec<String> {
    let text: String = text.to_lowercase().nfc().collect();
    text.split(|c: char| !c.is_alphanumeric() && !is_combining_mark(c)).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// What was bought. It is shown and not used, so it may not say who shares or how much.
pub fn remark(text: &str) -> Result<String, String> {
    let words = words(text);
    let has = |list: &[&str]| words.iter().any(|w| list.contains(&w.as_str()));
    if words.is_empty() || has(PRONOUNS) || has(MEANING) || text.chars().any(|c| c.is_numeric() || !(in_name(c) || ",&/".contains(c))) || amount(&format!("1 {text}")).is_ok() {
        return Err(bad_remark(text));
    }
    Ok(text.split_whitespace().collect::<Vec<_>>().join(" "))
}

pub fn bad_remark(text: &str) -> String {
    format!("the remark \"{}\" can only say what was bought, such as \"Ann paid 90 (dinner)\". It is not used for the split, so it cannot have people, numbers, currencies or words such as each, only or without. Who shares comes after \"for\": \"Ann paid 90 for Ann, Bob, Cy\".", shorten(text, 40))
}

/// Equal for spellings of one person: capitals, points and the kind of apostrophe do not count.
pub fn key(name: &str) -> String {
    name.to_lowercase().replace('’', "'").replace('.', " ").split_whitespace().collect::<Vec<_>>().join(" ").nfc().collect()
}

/// Two names that can be one person with a typing error, or with and without the surname. `Tim` and
/// `Tom` are only close if one of them is rare: in one line, while the other is in several.
pub fn are_close(a: &str, b: &str, one_is_rare: bool) -> bool {
    let (a, b) = (key(a), key(b));
    let bare = |s: &str| s.nfd().filter(|c| !is_combining_mark(*c)).collect::<Vec<char>>();
    let (short, long) = if a.chars().count() <= b.chars().count() { (bare(&a), bare(&b)) } else { (bare(&b), bare(&a)) };
    if short == long || (long.starts_with(&short) && long.get(short.len()) == Some(&' ')) {
        return true;
    }
    // Person1 and Person2 differ on purpose.
    let digits = |s: &[char]| s.iter().filter(|c| c.is_numeric()).collect::<String>();
    if short.len() < 3 || digits(&short) != digits(&long) {
        return false;
    }
    let same = short.iter().zip(&long).take_while(|(x, y)| x == y).count();
    if short.len() + 1 == long.len() {
        return short[same..] == long[same + 1..];
    }
    if short.len() != long.len() {
        return false;
    }
    let swapped = same + 1 < long.len() && short[same] == long[same + 1] && short[same + 1] == long[same] && short[same + 2..] == long[same + 2..];
    swapped || ((one_is_rare || long.len() >= 5) && short[same + 1..] == long[same + 1..])
}
