//! Text to words, and what separates them.
use std::collections::HashMap;
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use crate::html::BLOCK;

/// What is between a word and the word before it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gap {
    /// Spaces, hyphens or other signs that a phrase can contain.
    Joined,
    /// The same with one line break.
    Line,
    /// Punctuation, an empty line, a list item or a new block: no phrase crosses it.
    Break,
}

pub struct Token {
    pub id: u32,
    pub gap: Gap,
    /// Byte range in the text.
    pub start: usize,
    pub end: usize,
}

#[derive(Default)]
pub struct Vocabulary {
    ids: HashMap<String, u32>,
    pub words: Vec<String>,
}

impl Vocabulary {
    fn id(&mut self, word: String) -> u32 {
        if let Some(id) = self.ids.get(&word) {
            return *id;
        }
        let id = self.words.len() as u32;
        self.words.push(word.clone());
        self.ids.insert(word, id);
        id
    }

    pub fn find(&self, word: &str) -> Option<u32> {
        self.ids.get(word).copied()
    }

    pub fn phrase(&self, ids: &[u32]) -> String {
        ids.iter().filter_map(|id| self.words.get(*id as usize)).map(String::as_str).collect::<Vec<_>>().join(" ")
    }
}

pub struct Tokens {
    pub list: Vec<Token>,
    /// Web addresses left out.
    pub urls: usize,
}

/// A dot after these does not end a sentence. Single letters are treated the same.
const ABBREVIATIONS: &[&str] = &["mr", "mrs", "ms", "dr", "st", "ft", "mt", "prof", "jr", "sr", "vs", "inc", "ltd", "corp", "approx"];

pub fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '\u{2019}' | '\u{02bc}' | '\u{ff07}')
}

/// Invisible characters: soft hyphen, word joiners and marks for the writing direction.
fn is_ignored(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{feff}' | '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{2069}')
}

/// Whether an apostrophe can separate two words, as in l'eau.
#[derive(Clone, Copy, PartialEq)]
pub enum Elision {
    Never,
    French,
    Italian,
}

impl Elision {
    pub fn of(language: &str) -> Elision {
        match language {
            "french" => Elision::French,
            "italian" => Elision::Italian,
            _ => Elision::Never,
        }
    }

    /// Words that lose their last vowel: the lists of the French and the Italian analyzer
    /// of Apache Lucene.
    pub fn articles(self) -> &'static [&'static str] {
        match self {
            Elision::Never => &[],
            Elision::French => &["l", "m", "t", "qu", "n", "s", "j", "d", "c", "jusqu", "quoiqu", "lorsqu", "puisqu"],
            Elision::Italian => &["c", "l", "all", "dall", "dell", "nell", "sull", "coll", "pell", "gl", "agl", "dagl", "degl", "negl", "sugl", "un", "m", "t", "s", "v", "d"],
        }
    }

    /// French has words with an apostrophe of their own, such as aujourd'hui. In Italian other
    /// words are shortened too (quest'anno), but only before a vowel or h, unlike "don't".
    fn splits(self, before: &str, next: char) -> bool {
        self.articles().iter().any(|a| a.eq_ignore_ascii_case(before)) || self == Elision::Italian && next.nfd().next().is_some_and(|c| "aeiouhAEIOUH".contains(c))
    }
}

fn gap(between: &str, previous: &str) -> Gap {
    let mut space = false;
    let mut lines = 0;
    let mut bullet = false;
    let mut tight = false;
    let mut dot_only = true;
    for c in between.chars() {
        match c {
            BLOCK | '\u{c}' | '\u{b}' => return Gap::Break,
            '\n' | '\u{2028}' | '\u{85}' => {
                space = true;
                lines += 1;
                if lines > 1 {
                    return Gap::Break;
                }
            }
            c if c.is_whitespace() || c == '\u{200b}' => {
                if bullet {
                    return Gap::Break;
                }
                space = true;
            }
            '-' | '\u{2010}' | '\u{2011}' | '–' | '/' | '\\' | ':' | '=' => {
                bullet |= lines > 0;
                tight = true;
                dot_only = false;
            }
            '.' => tight = true,
            '*' | '#' | '+' => {
                bullet |= lines > 0;
                dot_only = false;
            }
            '&' | '"' | '“' | '”' | '„' | '«' | '»' | '‹' | '›' | '‘' | '‚' | '\'' | '\u{2019}' | '`' | '_' | '™' | '®' | '©' | '%' | '$' | '€' | '£' | '@' | '~' | '^' | '°' => dot_only = false,
            c if is_ignored(c) => {}
            _ => return Gap::Break,
        }
    }
    if tight && space {
        let abbreviation = (previous.chars().count() == 1 && previous != "i" && previous.chars().all(|c| c.is_alphabetic() && !is_unspaced(c))) || ABBREVIATIONS.contains(&previous);
        if !(dot_only && lines == 0 && abbreviation) {
            return Gap::Break;
        }
    }
    if lines > 0 { Gap::Line } else { Gap::Joined }
}

/// Length of the web address at the start of `rest`.
fn url_len(rest: &str) -> Option<usize> {
    let has = |p: &str| rest.get(..p.len()).is_some_and(|s| s.eq_ignore_ascii_case(p)) && rest.get(p.len()..).is_some_and(|r| r.starts_with(char::is_alphanumeric));
    (has("http://") || has("https://") || has("www."))
        .then(|| rest.find(|c: char| c.is_whitespace() || matches!(c, ')' | ']' | '>' | '<' | '"' | '”' | ',' | BLOCK)).unwrap_or(rest.len()))
}

/// Words in lower case.
pub fn tokenize(text: &str, elision: Elision, vocabulary: &mut Vocabulary) -> Tokens {
    let mut list: Vec<Token> = Vec::new();
    let mut urls = 0;
    let mut after_url = false;
    let mut gap_start = 0;
    let mut previous = String::new();
    let mut chars = text.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        if !c.is_alphanumeric() {
            continue;
        }
        if matches!(c, 'h' | 'H' | 'w' | 'W') {
            if let Some(len) = text.get(start..).and_then(url_len) {
                urls += 1;
                after_url = true;
                while chars.next_if(|(i, _)| *i < start + len).is_some() {}
                gap_start = start + len;
                continue;
            }
        }
        let mut word = String::new();
        let mut end = start + c.len_utf8();
        word.push(c);
        let mut last = c;
        while let Some(&(i, c)) = chars.peek() {
            let next = text.get(i + c.len_utf8()..).and_then(|r| r.chars().next());
            let next_is_word = next.is_some_and(char::is_alphanumeric);
            // U+02BC counts as a letter, so apostrophes come first.
            if is_apostrophe(c) {
                if !next_is_word || next.is_some_and(|n| elision.splits(&word, n)) {
                    break;
                }
                word.push('\'');
            } else if c.is_alphanumeric() || is_combining_mark(c) {
                word.push(c);
            } else if is_ignored(c) {
                // A soft hyphen at the end of a word is no part of it.
                if !next_is_word {
                    break;
                }
            } else if matches!(c, '\u{200c}' | '\u{200d}') && next_is_word || matches!(c, '.' | ',') && last.is_ascii_digit() && next.is_some_and(|n| n.is_ascii_digit()) {
                word.push(c);
            } else if matches!(c, '+' | '#') && last.is_ascii_alphabetic() {
                // C#, A+, C++ and Notepad++, but not a+b, and nothing else: Disney+ is Disney.
                let rest = text.get(i..).unwrap_or("");
                let signs = rest.chars().take(3).take_while(|x| *x == c).count();
                let single = word.chars().nth(1).is_none();
                if !(signs == 1 && single || signs == 2 && c == '+') || rest.chars().nth(signs).is_some_and(char::is_alphanumeric) {
                    break;
                }
                word.extend(std::iter::repeat_n(c, signs));
                end = i + signs;
                chars.nth(signs - 1);
                break;
            } else {
                break;
            }
            last = c;
            end = i + c.len_utf8();
            chars.next();
        }
        let gap = if after_url || list.is_empty() { Gap::Break } else { gap(text.get(gap_start..start).unwrap_or(""), &previous) };
        after_url = false;
        gap_start = end;
        // The whole word at once, for the Greek sigma at the end of a word.
        let word = word.to_lowercase();
        previous.clone_from(&word);
        list.push(Token { id: vocabulary.id(word), gap, start, end });
    }
    Tokens { list, urls }
}

/// Chinese, Japanese, Thai, Lao, Khmer and Burmese are written without spaces between words.
pub fn is_unspaced(c: char) -> bool {
    matches!(c as u32, 0x0e00..=0x0eff | 0x1000..=0x109f | 0x1780..=0x17ff | 0x3040..=0x30ff | 0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x323af)
}
