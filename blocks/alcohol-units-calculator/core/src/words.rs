//! Splits a line into numbers, words and signs, and holds the lists of known words.
#[derive(Clone, Debug)]
pub enum Token {
    Number(String),
    /// In lower case, and as it was written.
    Word(String, String),
    Sign(char),
}

pub struct Spaced {
    pub token: Token,
    pub space_before: bool,
}

pub fn tokens(line: &str) -> Vec<Spaced> {
    let chars: Vec<char> = line.chars().collect();
    let digit = |k: usize| chars.get(k).is_some_and(char::is_ascii_digit);
    let (mut out, mut i, mut space_before) = (Vec::new(), 0, false);
    while i < chars.len() {
        let (c, start) = (chars[i], i);
        i += 1;
        let token = if c.is_whitespace() {
            space_before = true;
            continue;
        } else if c.is_ascii_digit() || (matches!(c, '.' | ',') && digit(i) && !(start > 0 && c == ',')) {
            while digit(i) || (matches!(chars.get(i), Some('.' | ',')) && digit(i + 1)) {
                i += 1;
            }
            Token::Number(chars[start..i].iter().collect())
        } else if c.is_alphabetic() {
            while chars.get(i).is_some_and(|c| c.is_alphabetic()) {
                i += 1;
            }
            let raw: String = chars[start..i].iter().collect();
            let word = raw.to_lowercase();
            // The point of an abbreviation: fl. oz., alc. 5% vol.
            if chars.get(i) == Some(&'.') && !digit(i + 1) && matches!(word.as_str(), "fl" | "oz" | "alc" | "vol" | "approx" | "ca") {
                i += 1;
            }
            Token::Word(word, raw)
        } else {
            Token::Sign(c)
        };
        out.push(Spaced { token, space_before });
        space_before = false;
    }
    out
}

/// A container, and if it is a plural.
pub fn container(word: &str) -> Option<bool> {
    match word {
        "can" | "tin" | "bottle" | "glass" | "measure" | "drink" | "shot" => Some(false),
        "cans" | "tins" | "bottles" | "glasses" | "measures" | "drinks" | "shots" => Some(true),
        _ => None,
    }
}

const BEVERAGES: [&str; 25] = [
    "beer", "lager", "ale", "cider", "stout", "wine", "prosecco", "champagne", "cava", "port", "sherry", "vodka", "gin", "rum", "whisky", "whiskey", "tequila", "brandy", "cognac",
    "liqueur", "spirit", "sake", "mead", "seltzer", "alcopop",
];

pub fn beverage(word: &str) -> Option<bool> {
    if BEVERAGES.contains(&word) || matches!(word, "red" | "white" | "rosé" | "rose" | "sparkling" | "spirits") {
        return Some(false);
    }
    word.strip_suffix('s').is_some_and(|w| BEVERAGES.contains(&w)).then_some(true)
}

pub fn is_strength_word(word: &str) -> bool {
    matches!(word, "abv" | "alc" | "alcohol" | "strength")
}

pub fn is_number_word(word: &str) -> bool {
    matches!(
        word,
        "two" | "three" | "four" | "five" | "six" | "seven" | "eight" | "nine" | "ten" | "eleven" | "twelve" | "twenty" | "hundred" | "half"
    ) || is_amount_word(word)
}

/// Number words that are hardly ever a part of a brand.
pub fn is_amount_word(word: &str) -> bool {
    matches!(word, "dozen" | "twice" | "pair" | "couple" | "few" | "several")
}

pub fn is_about(word: &str) -> bool {
    matches!(word, "about" | "approx" | "approximately" | "around" | "ca" | "circa" | "roughly")
}

/// single, large: the name of a size, without the containers.
pub fn is_size_name(word: &str) -> bool {
    matches!(word, "single" | "singles" | "double" | "doubles" | "small" | "medium" | "standard" | "large")
}
