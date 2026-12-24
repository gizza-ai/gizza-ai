//! Capital indicators (8): one letter, a word, or a passage of three or more words.
use crate::quotes::{is_opening_bracket, is_quote, Nesting, Role};
use crate::read::Atom;

pub const LETTER: &str = "⠠";
pub const WORD: &str = "⠠⠠";
pub const PASSAGE: &str = "⠠⠠⠠";
pub const END: &str = "⠠⠄";

#[derive(Clone, Copy, Default)]
pub struct Caps {
    pub before: &'static str,
    /// The second letter of a ligature needs its own sign: Ætna.
    pub ligature: bool,
    pub end: bool,
}

/// A stretch without spaces.
struct Sequence {
    start: usize,
    end: usize,
    letters: bool,
    lower: bool,
    /// Two capitals in a row. "J. R. R. Tolkien" is not a passage.
    word: bool,
    sentence_end: bool,
}

fn sequences(atoms: &[Atom]) -> Vec<Sequence> {
    let mut found = Vec::new();
    let mut start = 0;
    for part in atoms.split(Atom::is_space) {
        let end = start + part.len();
        if !part.is_empty() {
            let last = part.iter().rev().find(|a| !is_quote(a.c) && !matches!(a.c, ')' | ']' | '}' | '»'));
            found.push(Sequence {
                start,
                end,
                letters: part.iter().any(Atom::is_letter),
                lower: part.iter().any(|a| a.is_letter() && !a.upper),
                word: part.windows(2).any(|w| w.iter().all(|a| a.upper)),
                sentence_end: last.is_some_and(|a| matches!(a.c, '.' | '!' | '?')),
            });
        }
        start = end + 1;
    }
    found
}

pub fn mark(atoms: &[Atom], roles: &[Option<Role>]) -> Vec<Caps> {
    let mut caps = vec![Caps::default(); atoms.len()];
    let all = sequences(atoms);
    let mut done = 0;
    let mut i = 0;
    while i < all.len() {
        if all[i].lower {
            i += 1;
            continue;
        }
        let end = i + all[i..].iter().take_while(|s| !s.lower).count();
        if let Some((first, last)) = passage(&all, i, end) {
            let start = all[first].start;
            words(atoms, done, start, &mut caps);
            done = mark_passage(atoms, roles, start, all[last].end, &mut caps);
        }
        i = end;
    }
    words(atoms, done, atoms.len(), &mut caps);
    caps
}

/// First and last sequence of the passage in `all[start..end]`, which has no small letters.
fn passage(all: &[Sequence], start: usize, end: usize) -> Option<(usize, usize)> {
    let lettered = |from: usize, to: usize| all[from..to].iter().filter(|s| s.letters).count();
    let (mut from, mut to) = (start, end);
    // "for the ABC. A BBC journalist": leftovers of the sentences around it do not belong to it (8.5.4).
    if start > 0 && !all[start - 1].sentence_end {
        if let Some(stop) = (from..to).find(|i| all[*i].sentence_end) {
            if lettered(from, stop + 1) < 3 {
                from = stop + 1;
            }
        }
    }
    if end < all.len() && from < to && !all[end - 1].sentence_end {
        if let Some(stop) = (from..to).rev().find(|i| all[*i].sentence_end) {
            if lettered(stop + 1, to) < 3 {
                to = stop + 1;
            }
        }
    }
    let first = (from..to).find(|i| all[*i].letters)?;
    let last = (from..to).rev().find(|i| all[*i].letters)?;
    (lettered(first, last + 1) >= 3 && all[first..=last].iter().any(|s| s.word)).then_some((first, last))
}

/// Returns where the passage ends. Marks that opened before it stay outside (8.6.2).
fn mark_passage(atoms: &[Atom], roles: &[Option<Role>], start: usize, end: usize, caps: &mut [Caps]) -> usize {
    let first = (start..end).find(|i| atoms[*i].upper).unwrap_or(start);
    let last_letter = (start..end).rev().find(|i| atoms[*i].upper).unwrap_or(first);
    caps[first].before = PASSAGE;
    let mut depth = 0;
    let mut last = last_letter;
    for i in first..end {
        let nesting = match roles[i] {
            Some((_, nesting)) => nesting,
            None if is_opening_bracket(atoms[i].c) && !matches!(atoms[i].c, '¿' | '¡') => Nesting::Open,
            None if matches!(atoms[i].c, ')' | ']' | '}' | '»') => Nesting::Close,
            None => Nesting::None,
        };
        match nesting {
            Nesting::Open => depth += 1,
            Nesting::Close if depth > 0 => depth -= 1,
            Nesting::Close if i > last_letter => break,
            _ => {}
        }
        last = last.max(i);
    }
    caps[last].end = true;
    last + 1
}

/// Endings of words such as CDs, OKd and WALKing: the capitals before them belong together.
const ENDINGS: [&str; 18] = ["s", "d", "es", "ed", "er", "ers", "ing", "ish", "st", "nd", "rd", "th", "ent", "form", "ical", "able", "ness", "ment"];

/// Capitals in `atoms[start..end]` that are not in a passage.
fn words(atoms: &[Atom], start: usize, end: usize, caps: &mut [Caps]) {
    let mut i = start;
    while i < end {
        if !atoms[i].upper {
            i += 1;
            continue;
        }
        let same = |a: &&Atom| a.is_letter() && a.level == atoms[i].level;
        let count = atoms[i..end].iter().take_while(same).take_while(|a| a.upper).count();
        let after = i + count;
        let small = atoms[after..end].iter().take_while(same).take_while(|a| !a.upper);
        // Longer than every ending is enough.
        let tail: String = small.take(6).map(|a| a.c).collect();
        let drawn_out = !tail.is_empty() && tail.chars().all(|c| atoms[after - 1].c.to_lowercase().eq([c])); // WoooOOOooo
        // In TVOntario and KBr the last capital starts a new part (8.8.2).
        let belongs = tail.is_empty() || drawn_out || (count > 2 && tail.len() == 1) || ENDINGS.contains(&tail.as_str());
        let together = if count == 1 || belongs { count } else { count - 1 };
        if together > 1 {
            caps[i].before = WORD;
            caps[i + together - 1].end = !tail.is_empty() && belongs;
        } else {
            single(&mut caps[i]);
        }
        if together < count {
            single(&mut caps[after - 1]);
        }
        i = after;
    }
}

fn single(caps: &mut Caps) {
    caps.before = LETTER;
    caps.ligature = true;
}
