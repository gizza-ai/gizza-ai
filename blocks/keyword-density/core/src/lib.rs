//! gizza-ai/keyword-density core: how often words, phrases and target keywords occur in a
//! text or HTML page, and whether a target is below, within or above a density range.
mod html;
mod words;

use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use serde::Serialize;
use unicode_normalization::UnicodeNormalization;
use words::{tokenize, Elision, Gap, Token, Vocabulary};

pub use html::left_out;

pub const MAX_CHARS: usize = 500_000;
pub const MAX_KEYWORD_CHARS: usize = 1000;
pub const MAX_KEYWORDS: usize = 10;
pub const MAX_KEYWORD_WORDS: usize = 10;
pub const MAX_PHRASE: usize = 5;
pub const MAX_MIN_COUNT: usize = 1000;
pub const MAX_TOP: usize = 100;
/// Below this many words a percentage says little.
pub const SHORT_TEXT: usize = 100;
pub const FORMATS: [&str; 3] = ["auto", "text", "html"];
/// Those of stopword-filter.
pub const LANGUAGES: [&str; 9] = ["english", "spanish", "french", "german", "italian", "portuguese", "dutch", "russian", "none"];

/// Words or addresses longer than this are cut in the result.
const MAX_SHOWN: usize = 80;

pub struct Options<'a> {
    pub format: &'a str,
    pub language: &'a str,
    pub min_density: f64,
    pub max_density: f64,
    pub max_phrase: f64,
    pub min_count: f64,
    pub top: f64,
}

impl Default for Options<'_> {
    fn default() -> Self {
        Options { format: "auto", language: "english", min_density: 0.5, max_density: 3.0, max_phrase: 3.0, min_count: 2.0, top: 10.0 }
    }
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    NotFound,
    Under,
    Within,
    Over,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Form {
    pub text: String,
    pub count: usize,
}

#[derive(Serialize, Debug)]
pub struct Target {
    pub keyword: String,
    pub count: usize,
    /// Uses per 100 words.
    pub density_percent: f64,
    /// Words of the text that belong to the keyword, per 100 words.
    pub share_of_words_percent: f64,
    pub status: Status,
    /// Uses that are within the range at this length; null if no whole number is.
    pub uses_in_range: Option<(usize, usize)>,
    pub first_word_position: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_title: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_meta_description: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_h1: Option<bool>,
    /// Plurals and other spellings, not in the count.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub other_forms: Vec<Form>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Term {
    pub term: String,
    pub count: usize,
    pub density_percent: f64,
}

#[derive(Serialize, Debug)]
pub struct Table {
    /// Words per phrase.
    pub words: usize,
    /// Terms that are used often enough, of which `terms` are the first.
    pub found: usize,
    pub terms: Vec<Term>,
}

#[derive(Serialize, Debug)]
pub struct Analysis {
    pub summary: String,
    pub read_as: &'static str,
    pub total_words: usize,
    pub different_words: usize,
    pub min_density_percent: f64,
    pub max_density_percent: f64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<Target>,
    pub tables: Vec<Table>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    #[serde(skip)]
    min_count: usize,
    /// Whether they are left out of the tables.
    #[serde(skip)]
    stop_words: bool,
}

/// A number typed in a form or on the command line; empty is the default. A density can
/// have a percent sign.
pub fn number(name: &str, text: &str, default: f64) -> Result<f64, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(default);
    }
    let density = name.ends_with("_density");
    let plain = text.strip_suffix('%').filter(|_| density).unwrap_or(text).trim_end();
    plain.parse().ok().filter(|v: &f64| v.is_finite()).ok_or_else(|| {
        let shown: String = text.chars().take(40).collect();
        let form = if density { format!("a percentage such as {default} or {default}%, with a dot for decimals") } else { format!("a whole number such as {default}") };
        format!("{name} must be {form}. Got \"{shown}\".")
    })
}

fn whole(name: &str, value: f64, min: usize, max: usize) -> Result<usize, String> {
    if value.fract() != 0.0 || !(min as f64..=max as f64).contains(&value) {
        return Err(format!("{name} must be a whole number from {min} to {max}."));
    }
    Ok(value as usize)
}

fn plural(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

fn shorten(text: &str) -> String {
    match text.char_indices().nth(MAX_SHOWN) {
        Some((i, _)) => format!("{}…", text.get(..i).unwrap_or("")),
        None => text.to_string(),
    }
}

/// `count` per 100 words with 2 decimals, or more where 2 would show 0 or hide which side
/// of a limit it is on.
fn percent(count: usize, total: usize, limits: &[f64]) -> String {
    let exact = count as f64 * 100.0 / total as f64;
    let mut shown = String::new();
    for decimals in 2..=8 {
        // In whole numbers, so that 5 of 32 (15.625%) is always rounded up.
        let unit = 10u128.pow(decimals);
        let scaled = (count as u128 * 200 * unit + total as u128) / (2 * total as u128);
        shown = format!("{}.{:0width$}", scaled / unit, scaled % unit, width = decimals as usize);
        let value: f64 = shown.parse().unwrap_or(exact);
        let hidden = |limit: &f64| value == *limit && (exact - limit).abs() > 1e-9;
        if !((value == 0.0 && count > 0) || limits.iter().any(hidden)) {
            break;
        }
    }
    shown
}

fn percent_value(count: usize, total: usize, limits: &[f64]) -> f64 {
    percent(count, total, limits).parse().unwrap_or(0.0)
}

/// How often a phrase can be used in `total` words to be within the range. One use is never
/// too many, because a text cannot have fewer without losing the keyword.
fn uses(total: usize, min: f64, max: f64) -> (usize, usize) {
    let at = |density: f64| density * total as f64 / 100.0;
    // 0.7 × 1000 / 100 is not exactly 7 in floating point.
    let noise = |x: f64| 1e-9 * x.max(1.0);
    let (low, high) = (at(min), at(max));
    (((low - noise(low)).ceil() as usize).max(1), ((high + noise(high)).floor() as usize).max(1))
}

struct Keyword {
    shown: String,
    ids: Vec<u32>,
    /// Whether punctuation is allowed before each word, because the keyword has it there too.
    loose: Vec<bool>,
}

/// Whether the commas and dots in a number are thousands separators, as in 1,500, 1,234.56,
/// 1.234,56 or the Indian 1,00,000, and not between two numbers, as in 2024,2025.
fn grouped(number: &str) -> bool {
    let is = |separator: char, decimal: char| {
        let (whole, fraction) = number.split_once(decimal).unwrap_or((number, ""));
        let groups: Vec<&str> = whole.split(separator).collect();
        let [first, middle @ .., last] = groups.as_slice() else { return false };
        let sizes = |n: usize| (1..=n).contains(&first.len()) && middle.iter().all(|g| g.len() == n);
        whole.chars().chain(fraction.chars()).all(|c| c.is_ascii_digit() || c == separator) && !fraction.contains(separator) && last.len() == 3 && (sizes(3) || sizes(2))
    };
    is(',', '.') || is('.', ',')
}

/// The range of the word with the comma at `i`, as the tokenizer reads it.
fn word_around(text: &str, i: usize) -> (usize, usize) {
    let digit = |at: Option<usize>| at.and_then(|at| text.as_bytes().get(at)).is_some_and(u8::is_ascii_digit);
    let inner = |at: usize, c: char| c.is_alphanumeric() || matches!(c, ',' | '.') && digit(at.checked_sub(1)) && digit(Some(at + 1));
    let before = text.get(..i).unwrap_or("").char_indices().rev().take_while(|(at, c)| inner(*at, *c)).last();
    let after = text.get(i..).unwrap_or("").char_indices().take_while(|(at, c)| inner(i + at, *c)).last();
    (before.map_or(i, |(at, _)| at), after.map_or(i, |(at, c)| i + at + c.len_utf8()))
}

/// Split at commas, semicolons and line breaks, but not in quotes or inside 1,500. `in_text`
/// tells whether the text has a word, because 1,5 can be one number or two.
fn split_keywords(text: &str, in_text: impl Fn(&str) -> bool, notes: &mut Vec<String>) -> Result<Vec<String>, String> {
    let is_quote = |c: char| matches!(c, '"' | '“' | '”' | '„' | '«' | '»');
    let is_separator = |c: char| matches!(c, ',' | ';' | '\n' | '\r' | '，' | '、' | '،');
    let mut parts = vec![String::new()];
    // Separators so far, and how many there were at a quotation mark without a partner.
    let mut separators = 0;
    let mut opened = None;
    let mut stray = false;
    let mut last = ' ';
    // The end of a number that has been checked, and whether it is one.
    let mut number = (0, false);
    for (i, c) in text.char_indices() {
        if is_quote(c) {
            let paired = if opened.is_some() {
                opened = None;
                true
            } else if last.is_whitespace() || is_separator(last) || last == '(' {
                opened = Some(separators);
                true
            } else {
                // After a digit it means inches: 27" monitor.
                stray |= !last.is_ascii_digit();
                false
            };
            last = c;
            if let Some(part) = parts.last_mut().filter(|_| !paired) {
                part.push(c);
            }
            continue;
        }
        let next = text.get(i + c.len_utf8()..).and_then(|r| r.chars().next());
        if c == ',' && last.is_ascii_digit() && next.is_some_and(|n| n.is_ascii_digit()) && i >= number.0 && opened.is_none() {
            let (start, end) = word_around(text, i);
            let word = text.get(start..end).unwrap_or("");
            let digits = word.trim_end_matches(char::is_alphabetic);
            let found = in_text(&word.to_lowercase());
            number = (end, found || grouped(digits));
            if !found {
                let word = shorten(word);
                notes.push(if number.1 {
                    format!("\"{word}\" was read as one number, and the text does not have it. If these are several keywords, separate them with semicolons.")
                } else {
                    format!("\"{word}\" was read as several keywords. If it is one number, write it as it is in the text.")
                });
            }
        }
        last = c;
        let in_number = c == ',' && i < number.0 && number.1;
        if is_separator(c) {
            separators += usize::from(!in_number);
        }
        if opened.is_none() && !in_number && is_separator(c) {
            parts.push(String::new());
        } else if let Some(part) = parts.last_mut() {
            part.push(c);
        }
    }
    if opened.is_some_and(|before| separators > before) || stray && separators > 0 {
        return Err("keyword has a quotation mark without a partner, so it is not clear where a phrase ends. Put quotes around a phrase with a comma, such as \"New York, NY\", or leave them out.".into());
    }
    let parts: Vec<String> = parts.iter().map(|p| p.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|p| !p.is_empty()).collect();
    let single = |c: char| words::is_apostrophe(c) || c == '‘';
    if parts.iter().any(|p| p.starts_with(single) && !p.ends_with(single)) && parts.iter().any(|p| p.ends_with(single) && !p.starts_with(single)) {
        notes.push("Single quotes do not join a phrase with a comma. Put it in double quotes, such as \"New York, NY\".".into());
    }
    Ok(parts)
}

fn read_keywords(text: &str, elision: Elision, vocabulary: &mut Vocabulary, notes: &mut Vec<String>) -> Result<Vec<Keyword>, String> {
    if text.chars().count() > MAX_KEYWORD_CHARS {
        return Err(format!("keyword can have at most {MAX_KEYWORD_CHARS} characters. The page or article goes into text."));
    }
    let text: String = text.nfc().collect();
    let mut keywords: Vec<Keyword> = Vec::new();
    let parts = split_keywords(&text, |word| vocabulary.find(word).is_some(), notes)?;
    for shown in parts {
        let tokens = tokenize(&shown, elision, vocabulary);
        if tokens.list.is_empty() {
            return Err(if tokens.urls > 0 {
                format!("The keyword \"{}\" is a web address. Enter the words to look for.", shorten(&shown))
            } else {
                format!("The keyword \"{}\" has no letters or digits.", shorten(&shown))
            });
        }
        if tokens.list.len() > MAX_KEYWORD_WORDS {
            return Err(format!("The keyword \"{}\" has {} words; at most {MAX_KEYWORD_WORDS} are possible. Separate several keywords with commas.", shorten(&shown), tokens.list.len()));
        }
        let ids: Vec<u32> = tokens.list.iter().map(|t| t.id).collect();
        if keywords.iter().any(|k| k.ids == ids) {
            notes.push(format!("\"{}\" is in the list of keywords twice and is shown once.", shorten(&shown)));
            continue;
        }
        let loose = tokens.list.iter().map(|t| t.gap == Gap::Break).collect();
        keywords.push(Keyword { shown, ids, loose });
    }
    if keywords.len() > MAX_KEYWORDS {
        return Err(format!("Enter at most {MAX_KEYWORDS} keywords; there are {}.", keywords.len()));
    }
    if keywords.is_empty() && !text.trim().is_empty() {
        return Err("keyword has no letters or digits.".into());
    }
    Ok(keywords)
}

/// The keyword's words start at token `i`. Returns whether punctuation separates them.
fn at(tokens: &[Token], i: usize, k: &Keyword, same: impl Fn(usize, u32) -> bool) -> Option<bool> {
    let window = tokens.get(i..i + k.ids.len())?;
    let equal = window.iter().enumerate().all(|(n, t)| same(n, t.id));
    equal.then(|| window.iter().zip(&k.loose).skip(1).any(|(t, loose)| t.gap == Gap::Break && !loose))
}

fn occurs(text: Option<&str>, k: &Keyword, elision: Elision, vocabulary: &mut Vocabulary) -> bool {
    let tokens = tokenize(text.unwrap_or(""), elision, vocabulary).list;
    (0..tokens.len()).any(|i| at(&tokens, i, k, |n, id| id == k.ids[n]) == Some(false))
}

/// Accents, possessive endings and the signs of "c++" removed.
fn fold(word: &str) -> String {
    let plain: String = word.nfd().filter(|c| !('\u{300}'..='\u{36f}').contains(c) && !matches!(c, '+' | '#')).collect();
    let plain = plain.strip_suffix("'s").unwrap_or(&plain).to_string();
    // 1,500 and 1500, but not 1,5 and 15.
    if grouped(&plain) && plain.contains(',') { plain.replace(',', "") } else { plain }
}

/// The same word with another ending or spelling, as far as simple rules can tell.
fn related(a: &str, b: &str) -> bool {
    let plural = |one: &str, many: &str| {
        let Some(stem) = many.strip_suffix('s') else { return false };
        one.len() >= 3 && !one.ends_with('s') && stem == one || one.len() >= 3 && stem.strip_suffix('e') == Some(one) || stem.strip_suffix("ie").is_some_and(|s| one.len() >= 3 && one.strip_suffix('y') == Some(s))
    };
    a == b || plural(a, b) || plural(b, a)
}

struct Text<'a> {
    source: &'a str,
    tokens: &'a [Token],
    folded: &'a [String],
}

fn examine(text: &Text, k: &Keyword, vocabulary: &Vocabulary, limits: (f64, f64)) -> Target {
    let Text { source, tokens, folded } = *text;
    let total = tokens.len();
    let words = k.ids.len();
    let mut notes = Vec::new();
    let (mut count, mut punctuated, mut over_line, mut first) = (0, 0, 0, None);
    let mut lower_case = 0;
    let mut used = vec![false; total];
    let mut i = 0;
    while i < total {
        match at(tokens, i, k, |n, id| id == k.ids[n]) {
            Some(false) => {
                count += 1;
                first = first.or(Some(i + 1));
                over_line += usize::from(tokens[i..i + words].iter().skip(1).any(|t| t.gap == Gap::Line));
                lower_case += usize::from(source.get(tokens[i].start..tokens[i].end).is_some_and(|w| !w.contains(char::is_uppercase)));
                used[i..i + words].fill(true);
                i += words;
            }
            // The next use can start inside this one: "It is a win. Win-win deals".
            Some(true) | None => i += 1,
        }
    }
    let mut i = 0;
    while i < total {
        let free = used.get(i..i + words).is_some_and(|u| !u.contains(&true));
        if free && at(tokens, i, k, |n, id| id == k.ids[n]) == Some(true) {
            punctuated += 1;
            i += words;
        } else {
            i += 1;
        }
    }

    // Other forms: plurals, accents, and "drop shipping" for "dropshipping".
    let own: Vec<String> = k.ids.iter().map(|id| fold(&vocabulary.words[*id as usize])).collect();
    let similar: Vec<HashSet<u32>> = own.iter().map(|w| (0..folded.len() as u32).filter(|id| related(w, &folded[*id as usize])).collect()).collect();
    let joined = own.concat();
    let mut forms: Vec<(Vec<u32>, usize)> = Vec::new();
    let mut i = 0;
    while i < total {
        let free = |n: usize| used.get(i..i + n).is_some_and(|u| !u.contains(&true));
        let word = |n: usize| tokens.get(i + n).map(|t| folded[t.id as usize].as_str());
        let step = if free(words) && at(tokens, i, k, |n, id| similar[n].contains(&id)) == Some(false) {
            words
        } else if words > 1 && joined.len() >= 4 && free(1) && word(0) == Some(&joined) {
            1
        } else if words == 1
            && joined.len() >= 4
            && free(2)
            && tokens[i + 1].gap != Gap::Break
            && word(0).and_then(|w| joined.strip_prefix(w)).is_some_and(|rest| !rest.is_empty() && word(1) == Some(rest))
        {
            2
        } else {
            i += 1;
            continue;
        };
        let ids: Vec<u32> = tokens[i..i + step].iter().map(|t| t.id).collect();
        match forms.iter().position(|(f, _)| *f == ids) {
            Some(n) => forms[n].1 += 1,
            // Forms are few in real text; this only bounds the work.
            None if forms.len() < 50 && ids != k.ids => forms.push((ids, 1)),
            None => {}
        }
        i += step;
    }
    forms.sort_by_key(|f| std::cmp::Reverse(f.1));
    let other_forms: Vec<Form> = forms.into_iter().take(5).map(|(ids, count)| Form { text: shorten(&vocabulary.phrase(&ids)), count }).collect();

    let read = vocabulary.phrase(&k.ids);
    let typed: String = k.shown.to_lowercase().chars().map(|c| if words::is_apostrophe(c) { '\'' } else { c }).collect();
    if typed != read {
        let example = if words > 1 { " Signs between the words can differ or be missing in the text." } else { "" };
        notes.push(format!("Read as {} \"{read}\".{example}", if words > 1 { "the words" } else { "the word" }));
    }
    if punctuated > 0 {
        notes.push(format!("Not counted: {} where punctuation or a new block separates the words. To count a phrase with a comma, type it with the comma in quotes.", plural(punctuated, "place")));
    }
    if over_line > 0 {
        notes.push(format!("{} of the {} {} over a line break, which is read as a space.", over_line, plural(count, "use"), if over_line == 1 { "goes" } else { "go" }));
    }
    let capitals = k.shown.chars().filter(|c| c.is_uppercase()).count();
    if words == 1 && (2..=4).contains(&capitals) && capitals == k.shown.chars().count() && lower_case > 0 {
        notes.push(format!("Capitals are ignored: \"{read}\", without capitals, is {lower_case} of the {}.", plural(count, "use")));
    }
    let range = uses(total, limits.0, limits.1);
    let status = match count {
        0 => Status::NotFound,
        n if n < range.0 => Status::Under,
        n if n > range.1 => Status::Over,
        _ => Status::Within,
    };
    if count == 1 && status == Status::Within && 100.0 / total as f64 > limits.1 * (1.0 + 1e-9) {
        notes.push("Above the range, but a single use is never flagged as too many.".into());
    }
    let limits = [limits.0, limits.1];
    Target {
        keyword: shorten(&k.shown),
        count,
        density_percent: percent_value(count, total, &limits),
        share_of_words_percent: percent_value(count * words, total, &limits),
        status,
        uses_in_range: (range.0 <= range.1).then_some(range),
        first_word_position: first,
        in_title: None,
        in_meta_description: None,
        in_h1: None,
        other_forms,
        notes,
    }
}

struct TableOptions {
    min_count: usize,
    top: usize,
    /// The density range, so that a term has the same figure here as when it is the keyword.
    limits: [f64; 2],
}

fn table(tokens: &[Token], n: usize, vocabulary: &Vocabulary, stop: &HashSet<u32>, o: &TableOptions) -> Table {
    // Count, position after the last use, first use.
    let mut found: HashMap<[u32; MAX_PHRASE], (usize, usize, usize)> = HashMap::new();
    let mut run = 0;
    for (i, token) in tokens.iter().enumerate() {
        run = if token.gap == Gap::Break { 1 } else { run + 1 };
        if run < n {
            continue;
        }
        let start = i + 1 - n;
        if stop.contains(&token.id) || stop.contains(&tokens[start].id) {
            continue;
        }
        let mut key = [u32::MAX; MAX_PHRASE];
        for (slot, t) in key.iter_mut().zip(&tokens[start..=i]) {
            *slot = t.id;
        }
        let entry = found.entry(key).or_insert((0, 0, start));
        // "ha ha ha" has "ha ha" once.
        if entry.0 == 0 || start >= entry.1 {
            entry.0 += 1;
            entry.1 = i + 1;
        }
    }
    let mut rows: Vec<_> = found.into_iter().filter(|(_, (count, ..))| *count >= o.min_count).collect();
    rows.sort_unstable_by_key(|(_, (count, _, first))| (std::cmp::Reverse(*count), *first));
    let terms = rows
        .iter()
        .take(o.top)
        .map(|(key, (count, ..))| Term { term: shorten(&vocabulary.phrase(&key[..n])), count: *count, density_percent: percent_value(*count, tokens.len(), &o.limits) })
        .collect();
    Table { words: n, found: rows.len(), terms }
}

pub fn analyze(text: &str, keyword: &str, o: &Options) -> Result<Analysis, String> {
    let max_phrase = whole("max_phrase", o.max_phrase, 1, MAX_PHRASE)?;
    let min_count = whole("min_count", o.min_count, 1, MAX_MIN_COUNT)?;
    let top = whole("top", o.top, 1, MAX_TOP)?;
    let (min, max) = (o.min_density, o.max_density);
    if !(0.0..=100.0).contains(&min) {
        return Err("min_density must be a percentage from 0 to 100, such as 0.5.".into());
    }
    if !(0.01..=100.0).contains(&max) {
        return Err("max_density must be a percentage from 0.01 to 100, such as 3.".into());
    }
    if min > max {
        return Err(format!("min_density ({min}%) is larger than max_density ({max}%)."));
    }
    let format = match o.format.trim() {
        "" => "auto",
        f => FORMATS.into_iter().find(|x| *x == f).ok_or_else(|| format!("format must be one of {}.", FORMATS.join(", ")))?,
    };
    let language = match o.language.trim() {
        "" => "english",
        l => LANGUAGES.into_iter().find(|x| *x == l).ok_or_else(|| format!("language must be one of {}.", LANGUAGES.join(", ")))?,
    };
    if text.trim().is_empty() {
        return Err("text is empty. Paste the text or the HTML of a page.".into());
    }
    let length = text.chars().count();
    if length > MAX_CHARS {
        return Err(format!("text has {length} characters; the limit is {MAX_CHARS}. Analyze it in parts, or leave out scripts and styles."));
    }

    let mut notes = Vec::new();
    let source: String = text.nfc().collect();
    let kind = html::detect(&source);
    let is_html = format == "html" || (format == "auto" && matches!(kind, html::Kind::Html | html::Kind::StartsWith(_)));
    let page = if is_html { html::extract(&source) } else { html::Page { text: source, ..Default::default() } };
    if format == "auto" {
        match &kind {
            html::Kind::StartsWith(tag) => notes.push(format!("Read as HTML because it starts with <{tag}>, although no tag is closed. Set format to text if it is a text about tags.")),
            html::Kind::TextWithTags => notes.push("Read as plain text, although it has tags in angle brackets. Set format to html if it is the source of a page.".into()),
            html::Kind::Html | html::Kind::Text => {}
        }
        if let Some(reference) = html::first_reference(&page.text).filter(|_| !is_html) {
            notes.push(format!("Read as plain text, so the letters of HTML codes such as {reference} count as words. Set format to html if it is the source of a page."));
        }
    }
    if let Some(tag) = &page.unclosed {
        notes.push(format!("The text after <{tag}> does not count, because </{tag}> is missing. A browser does not show it either."));
    }

    // l'eau, dell'arte: the article is a word of its own.
    let elision = Elision::of(language);
    let mut vocabulary = Vocabulary::default();
    let tokens = tokenize(&page.text, elision, &mut vocabulary);
    let (urls, tokens) = (tokens.urls, tokens.list);
    let total = tokens.len();
    if total == 0 {
        return Err(if urls > 0 {
            "text is only a web address, and pages are not fetched here. Paste the text or the HTML of the page.".into()
        } else if is_html {
            let unclosed = page.unclosed.map(|tag| format!(" </{tag}> is missing, so nothing after <{tag}> is shown.")).unwrap_or_default();
            format!("The HTML has no visible words.{unclosed} If the page is built by JavaScript, copy the text from the browser instead.")
        } else {
            "text has no words.".into()
        });
    }
    let (mut letters, mut unspaced, mut unspaced_words) = (0, 0, 0);
    for t in &tokens {
        let word = &vocabulary.words[t.id as usize];
        let n = word.chars().filter(|c| words::is_unspaced(*c)).count();
        letters += word.chars().count();
        unspaced += n;
        unspaced_words += usize::from(n > 0);
    }
    if unspaced > 4 * unspaced_words {
        let text = "Chinese, Japanese, Thai, Lao, Khmer and Burmese are written without spaces between words, so words cannot be counted";
        if unspaced * 2 > letters {
            return Err(format!("{text}. Put spaces between the words first."));
        }
        notes.push(format!("{text}: each such run of characters is one word here."));
    }
    let different_words = vocabulary.words.len();

    let keywords = read_keywords(keyword, elision, &mut vocabulary, &mut notes)?;
    let folded: Vec<String> = vocabulary.words.iter().map(|w| fold(w)).collect();
    let mut targets: Vec<Target> = Vec::new();
    for k in &keywords {
        let text = Text { source: &page.text, tokens: &tokens, folded: &folded };
        let mut target = examine(&text, k, &vocabulary, (min, max));
        if is_html {
            // Null in the page means there is no such element, which is also "not in it".
            target.in_title = Some(occurs(page.title.as_deref(), k, elision, &mut vocabulary));
            target.in_meta_description = Some(occurs(page.description.as_deref(), k, elision, &mut vocabulary));
            target.in_h1 = Some(occurs(page.h1.as_deref(), k, elision, &mut vocabulary));
        }
        targets.push(target);
    }
    // "New York, NY" gives two keywords; say so if the text has them next to each other.
    for pair in keywords.windows(2) {
        let ids: Vec<u32> = pair.iter().flat_map(|k| k.ids.clone()).collect();
        if tokens.windows(ids.len()).any(|w| w.iter().map(|t| t.id).eq(ids.iter().copied())) {
            let (a, b) = (shorten(&pair[0].shown), shorten(&pair[1].shown));
            notes.push(format!("\"{a}\" and \"{b}\" were read as two keywords, and the text also has them next to each other. For one phrase, put it in quotes: \"{a}, {b}\"."));
        }
    }

    let mut stop: HashSet<u32> = HashSet::new();
    for word in gizza_ai_stopword_filter_core::stop_list(language)? {
        stop.extend(word.split(' ').filter_map(|w| vocabulary.find(w)));
    }
    stop.extend(elision.articles().iter().filter_map(|w| vocabulary.find(w)));
    let table_options = TableOptions { min_count, top, limits: [min, max] };
    let tables = (1..=max_phrase).map(|n| table(&tokens, n, &vocabulary, &stop, &table_options)).collect();

    if total < SHORT_TEXT {
        notes.push(format!("The text has only {}. Below {SHORT_TEXT} words a single use changes the density a lot, so the percentages say little.", plural(total, "word")));
    }
    if max <= 0.1 {
        notes.push(format!("max_density is in percent: {max} means {max}%, not {}%.", (max * 1e6).round() / 1e4));
    }
    if urls > 0 {
        notes.push(format!("{} left out.", if urls == 1 { "1 web address was".into() } else { format!("{urls} web addresses were") }));
    }
    let mut ranges = page.side.iter().peekable();
    let mut side_end = 0;
    let side = tokens
        .iter()
        .filter(|t| {
            while let Some((_, end)) = ranges.next_if(|(start, _)| *start <= t.start) {
                side_end = side_end.max(*end);
            }
            t.start < side_end
        })
        .count();
    if side > 0 {
        notes.push(format!("{side} of the {} in nav, footer or aside elements. Paste only the article to leave them out.", if total == 1 { "1 word is".into() } else { format!("{total} words are") }));
    }

    let mut a = Analysis {
        summary: String::new(),
        read_as: if is_html { "html" } else { "text" },
        total_words: total,
        different_words,
        min_density_percent: min,
        max_density_percent: max,
        keywords: targets,
        tables,
        notes,
        min_count,
        stop_words: language != "none",
    };
    a.summary = a.summarize();
    Ok(a)
}

impl Analysis {
    fn verdict(&self, t: &Target) -> String {
        let (min, max) = (self.min_density_percent, self.max_density_percent);
        match t.status {
            Status::NotFound => "not found".into(),
            Status::Under => format!("under-optimized, below {min}%"),
            Status::Over => format!("over-optimized, above {max}%"),
            Status::Within if t.density_percent > max => "fine, used once".into(),
            Status::Within => format!("within {min}% to {max}%"),
        }
    }

    fn summarize(&self) -> String {
        let words = plural(self.total_words, "word");
        let mut parts: Vec<String> = self.keywords.iter().map(|t| format!("\"{}\": {}% ({} in {words}), {}", t.keyword, t.density_percent, plural(t.count, "use"), self.verdict(t))).collect();
        if parts.is_empty() {
            parts.push(match self.tables.first().and_then(|t| t.terms.first()) {
                Some(t) => format!("{words}. Most used: \"{}\", {}% ({})", t.term, t.density_percent, plural(t.count, "use")),
                None => format!("{words}. No words used {} or more{}", times(self.min_count), if self.stop_words { ", apart from stop words" } else { "" }),
            });
        }
        parts.join("; ")
    }

    pub fn report(&self) -> String {
        let mut out = String::new();
        for t in &self.keywords {
            let _ = writeln!(out, "Keyword: {}\nVerdict: {}\nDensity: {}% ({} in {})", t.keyword, self.verdict(t), t.density_percent, plural(t.count, "use"), plural(self.total_words, "word"));
            if t.share_of_words_percent != t.density_percent {
                let _ = writeln!(out, "Share of all words: {}%", t.share_of_words_percent);
            }
            let _ = match t.uses_in_range {
                Some((a, b)) if a == b => writeln!(out, "In range at this length: {}", plural(a, "use")),
                Some((a, b)) => writeln!(out, "In range at this length: {a} to {b} uses"),
                None => writeln!(out, "In range at this length: no whole number of uses"),
            };
            if let Some(n) = t.first_word_position {
                let _ = writeln!(out, "First use: word {n}");
            }
            if let (Some(title), Some(description), Some(h1)) = (t.in_title, t.in_meta_description, t.in_h1) {
                let yes = |b| if b { "yes" } else { "no" };
                let _ = writeln!(out, "In title: {}, meta description: {}, H1: {}", yes(title), yes(description), yes(h1));
            }
            if !t.other_forms.is_empty() {
                let forms: Vec<String> = t.other_forms.iter().map(|f| format!("{} ({})", f.text, f.count)).collect();
                let _ = writeln!(out, "Other forms, not counted: {}", forms.join(", "));
            }
            for n in &t.notes {
                let _ = writeln!(out, "Note: {n}");
            }
            out.push('\n');
        }
        let _ = writeln!(out, "Words: {} ({} different), read as {}", self.total_words, self.different_words, if self.read_as == "html" { "HTML" } else { "plain text" });
        for n in &self.notes {
            let _ = writeln!(out, "Note: {n}");
        }
        for t in &self.tables {
            let name = if t.words == 1 { "Words".into() } else { format!("{}-word phrases", t.words) };
            if t.terms.is_empty() {
                let except = if self.stop_words && t.words == 1 { ", apart from stop words" } else { "" };
                let _ = write!(out, "\n{name}: none used {} or more{except}\n", times(self.min_count));
                continue;
            }
            let more = if t.found > t.terms.len() { format!(" (top {} of {})", t.terms.len(), t.found) } else { String::new() };
            let _ = write!(out, "\n{name}{more}\n");
            for r in &t.terms {
                let density = percent(r.count, self.total_words, &[self.min_density_percent, self.max_density_percent]);
                let _ = writeln!(out, "{:>5}  {:>6}%  {}", r.count, density, r.term);
            }
        }
        out.trim_end().to_string()
    }
}

fn times(n: usize) -> String {
    if n == 1 { "once".into() } else { format!("{n} times") }
}

#[cfg(test)]
mod tests;
