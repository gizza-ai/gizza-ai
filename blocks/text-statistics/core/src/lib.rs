//! gizza-ai/text-statistics core — count words, characters, sentences,
//! paragraphs and lines in text, plus reading/speaking time and averages.
//! Pure-Rust, dependency-free (besides serde for the output struct).

use serde::Serialize;

/// Words read per minute (average silent reading).
const READING_WPM: f64 = 200.0;
/// Words spoken per minute (average speaking pace).
const SPEAKING_WPM: f64 = 130.0;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Stats {
    pub characters: usize,
    pub characters_no_spaces: usize,
    pub words: usize,
    pub sentences: usize,
    pub paragraphs: usize,
    pub lines: usize,
    /// Estimated silent reading time in minutes (at 200 wpm), 1 decimal.
    pub reading_time_min: f64,
    /// Estimated speaking time in minutes (at 130 wpm), 1 decimal.
    pub speaking_time_min: f64,
    /// Average word length in characters, 1 decimal.
    pub avg_word_length: f64,
    /// Average words per sentence, 1 decimal.
    pub avg_words_per_sentence: f64,
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// Chinese characters and Japanese kana, which are written without spaces.
fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x3FFFF)
}

/// Words in one whitespace-separated token: each CJK character counts as a word
/// (the word-processor convention), and so does each other run between them.
fn words_in_token(token: &str) -> usize {
    if !token.chars().any(is_cjk) {
        return 1;
    }
    let mut n = 0;
    let mut in_run = false;
    for c in token.chars() {
        if is_cjk(c) {
            n += 1;
            in_run = false;
        } else if c.is_alphanumeric() && !in_run {
            n += 1;
            in_run = true;
        }
    }
    n
}

/// Titles and links that always lead into the next word.
const TITLES: &[&str] = &["mr", "mrs", "ms", "dr", "prof", "st", "vs"];

/// Abbreviations that end a sentence only when a capitalised word follows.
const ABBREVIATIONS: &[&str] = &[
    "sr", "jr", "etc", "fig", "approx", "dept", "inc", "ltd", "co", "jan", "feb", "mar", "apr", "jun", "jul", "aug", "sep", "sept", "oct",
    "nov", "dec",
];

/// Words that open a sentence and are not surnames, so `plan B. It` ends one
/// while `J. Smith` does not.
const OPENERS: &[&str] = &[
    "a", "an", "and", "are", "as", "at", "but", "did", "do", "does", "for", "he", "her", "his",
    "how", "however", "i", "if", "in", "is", "it", "its", "my", "no", "now", "on", "or", "our",
    "she", "so", "some", "that", "the", "their", "then", "there", "these", "they", "this", "those",
    "to", "was", "we", "what", "when", "where", "which", "who", "why", "yes", "you", "your",
];

/// `city.[1][2]` without its citation marks.
fn strip_citations(mut token: &str) -> &str {
    while let Some((head, mark)) = token.strip_suffix(']').and_then(|t| t.rsplit_once('[')) {
        if head.is_empty() || mark.is_empty() || !mark.chars().all(|c| c.is_ascii_digit()) {
            break;
        }
        token = head;
    }
    token
}

/// Count sentences: runs of `.`, `!`, `?` (or `。！？`) that end a word. A period
/// inside a token (`3.50`, `e.g`) or after an abbreviation or initial (`Jan.`,
/// `p.m.`) only counts when nothing but a capitalised word follows it, and never
/// for titles like `Dr.` or a name's initial (`J. Smith`). Trailing text without a terminator still counts.
fn count_sentences(text: &str) -> usize {
    let full_stop = |c: char| matches!(c, '。' | '！' | '？');
    let mut count = 0;
    let mut open = false; // text seen since the last sentence end
    let tokens: Vec<&str> = text.split_whitespace().collect();
    for (i, token) in tokens.iter().enumerate() {
        let mut prev_stop = false;
        for c in token.chars() {
            if full_stop(c) {
                if open && !prev_stop {
                    count += 1;
                }
                open = false;
                prev_stop = true;
            } else {
                open |= c.is_alphanumeric();
                prev_stop = false;
            }
        }
        let body = strip_citations(token).trim_end_matches(['"', '\'', ')', ']', '”', '’', '»']);
        let word = body.trim_end_matches(['.', '!', '?']);
        let end = &body[word.len()..];
        if end.is_empty() || !open {
            continue;
        }
        if end == "." {
            let w = word.trim_start_matches(|c: char| !c.is_alphanumeric());
            let lower = w.to_lowercase();
            if let Some(next) = tokens.get(i + 1) {
                let next = next.trim_matches(|c: char| !c.is_alphanumeric());
                let first = next.chars().next();
                let next_upper = first.is_none_or(char::is_uppercase);
                let initials = w.split('.').all(|p| p.chars().count() == 1 && p.chars().all(char::is_alphabetic));
                // `So am I.` ends a sentence; `I. Newton` does not.
                let pronoun = w == "I" && i > 0 && tokens[i - 1].ends_with(char::is_lowercase);
                let name = initials
                    && !w.contains('.')
                    && !pronoun
                    && !OPENERS.contains(&next.to_lowercase().as_str());
                if TITLES.contains(&lower.as_str())
                    || (lower == "no" && first.is_some_and(|c| c.is_ascii_digit()))
                    || (!next_upper && (initials || ABBREVIATIONS.contains(&lower.as_str())))
                    || name
                {
                    continue;
                }
            }
        }
        count += 1;
        open = false;
    }
    count + usize::from(open)
}

/// Analyze `text` and return its statistics.
pub fn analyze(text: &str) -> Stats {
    let characters = text.chars().count();
    let characters_no_spaces = text.chars().filter(|c| !c.is_whitespace()).count();

    let words_vec: Vec<&str> = text.split_whitespace().collect();
    let words: usize = words_vec.iter().map(|w| words_in_token(w)).sum();
    let sentences = count_sentences(text);

    // Paragraphs: blocks separated by one or more blank lines.
    let paragraphs = text
        .split("\n\n")
        .map(|p| p.replace(['\r', '\n', ' ', '\t'], ""))
        .filter(|p| !p.is_empty())
        .count();

    // Lines: number of newline-separated lines that contain content, but at
    // least 1 if there is any text.
    let lines = if text.is_empty() {
        0
    } else {
        text.lines().count().max(1)
    };

    // Average word length counts letters/digits only (ignores attached
    // punctuation like a trailing period), so it reflects actual word size.
    let total_word_chars: usize = words_vec
        .iter()
        .map(|w| w.chars().filter(|c| c.is_alphanumeric()).count())
        .sum();
    let avg_word_length = if words > 0 {
        round1(total_word_chars as f64 / words as f64)
    } else {
        0.0
    };
    let avg_words_per_sentence = if sentences > 0 {
        round1(words as f64 / sentences as f64)
    } else {
        0.0
    };

    Stats {
        characters,
        characters_no_spaces,
        words,
        sentences,
        paragraphs,
        lines,
        reading_time_min: round1(words as f64 / READING_WPM),
        speaking_time_min: round1(words as f64 / SPEAKING_WPM),
        avg_word_length,
        avg_words_per_sentence,
    }
}

/// A compact human-readable summary (used by the page).
pub fn summary(text: &str) -> String {
    let s = analyze(text);
    format!(
        "Words: {}\nCharacters: {} ({} without spaces)\nSentences: {}\nParagraphs: {}\nLines: {}\nReading time: {} min\nSpeaking time: {} min\nAvg word length: {} chars\nAvg words/sentence: {}",
        s.words,
        s.characters,
        s.characters_no_spaces,
        s.sentences,
        s.paragraphs,
        s.lines,
        s.reading_time_min,
        s.speaking_time_min,
        s.avg_word_length,
        s.avg_words_per_sentence,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_counts() {
        let s = analyze("Hello world. How are you?");
        assert_eq!(s.words, 5);
        assert_eq!(s.sentences, 2);
        assert_eq!(s.characters, 25);
        assert_eq!(s.characters_no_spaces, 21);
    }

    #[test]
    fn paragraphs_and_lines() {
        let text = "First para line one.\nFirst para line two.\n\nSecond para.";
        let s = analyze(text);
        assert_eq!(s.paragraphs, 2);
        assert_eq!(s.lines, 4); // 4 lines incl. the blank separator line
        assert_eq!(s.sentences, 3);
    }

    #[test]
    fn collapses_repeated_terminators() {
        let s = analyze("Really?! Yes... ok");
        // "Really" (?!), "Yes" (...), "ok" (no terminator) = 3 sentences
        assert_eq!(s.sentences, 3);
        assert_eq!(s.words, 3); // "Really?!" "Yes..." "ok"
    }

    #[test]
    fn reading_time() {
        // 400 words -> 2.0 min reading at 200 wpm.
        let text = "word ".repeat(400);
        let s = analyze(&text);
        assert_eq!(s.words, 400);
        assert_eq!(s.reading_time_min, 2.0);
    }

    #[test]
    fn averages() {
        let s = analyze("aa bbbb. cc");
        // words: aa(2) bbbb(4) cc(2) = 8 chars / 3 words = 2.7
        assert_eq!(s.words, 3);
        assert_eq!(s.avg_word_length, 2.7);
        // 2 sentences ("aa bbbb." and "cc") -> 3 words / 2 = 1.5
        assert_eq!(s.sentences, 2);
        assert_eq!(s.avg_words_per_sentence, 1.5);
    }

    #[test]
    fn empty() {
        let s = analyze("");
        assert_eq!(s.words, 0);
        assert_eq!(s.sentences, 0);
        assert_eq!(s.paragraphs, 0);
        assert_eq!(s.lines, 0);
        assert_eq!(s.reading_time_min, 0.0);
    }

    #[test]
    fn summary_has_fields() {
        let out = summary("Hello world.");
        assert!(out.contains("Words: 2"));
        assert!(out.contains("Reading time:"));
    }

    #[test]
    fn decimals_and_abbreviations_do_not_end_sentences() {
        let n = |t: &str| analyze(t).sentences;
        assert_eq!(n("I paid $3.50 at 5 p.m. on Jan. 3rd. Really?! Yes... OK."), 4);
        assert_eq!(n("Dr. Smith met J. Doe. They left at 5 p.m. Nobody saw."), 3);
        assert_eq!(n("He said \"stop.\" Then left!"), 2);
        assert_eq!(n("你好。今天天气很好！是吗？"), 3);
        assert_eq!(n("See no. 5 and fig. 3, etc. for more."), 1);
        assert_eq!(n("George W. Bush met J. Smith in St. Louis."), 1);
    }

    #[test]
    fn sentences_end_at_ordinary_words_initials_and_citations() {
        for t in [
            "He said no. She left.",
            "So am I. Then we left.",
            "Bring pens, paper, etc. They will help.",
            "We chose plan B. It worked.",
            "It is a city.[1] It is big.",
            "It is a city.[1][23] It is big.",
            "She works at Acme Inc. He does not.",
        ] {
            assert_eq!(analyze(t).sentences, 2, "{t}");
        }
    }

    #[test]
    fn cjk_characters_count_as_words() {
        assert_eq!(analyze("你好世界").words, 4);
        assert_eq!(analyze("使用Rust编程").words, 5);
        assert_eq!(analyze("don't stop-gap it").words, 3);
    }
}
