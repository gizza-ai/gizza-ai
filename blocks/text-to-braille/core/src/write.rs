//! Atoms to cells: number signs, letter signs, raised and lowered text.
use crate::caps::{self, Caps};
use crate::quotes::{is_dash, is_opening_bracket, Nesting, Role};
use crate::read::{Atom, Level, NUMERIC_SPACE};
use crate::table;

const NUMBER: &str = "⠼";
const GRADE_1: &str = "⠰";

/// Pieces that may not be divided at the end of a line, one or more cells each.
pub type Word = Vec<String>;

/// Signs in the order in which they are explained.
const SIGNS: [(&str, &str); 9] = [
    (caps::LETTER, "the next letter is a capital"),
    (caps::WORD, "the rest of the word is in capitals"),
    (caps::PASSAGE, "all words up to ⠠⠄ are in capitals"),
    (caps::END, "end of the capitals"),
    (NUMBER, "number: the letters a to j are the digits 1 to 9 and 0"),
    (GRADE_1, "the next sign is a letter and not a digit, or a question mark and not a quotation mark"),
    ("⠔", "the next number or letter is raised"),
    ("⠢", "the next number or letter is lowered"),
    ("⠐", "at the end of a line: the word continues on the next line"),
];

#[derive(Default)]
pub struct Writer {
    used: [bool; SIGNS.len()],
    grouped: Option<String>,
    minus: bool,
    times: bool,
    blank: bool,
}

impl Writer {
    fn sign(&mut self, sign: &'static str) -> &'static str {
        if let Some(index) = SIGNS.iter().position(|(s, _)| *s == sign) {
            self.used[index] = true;
        }
        sign
    }

    pub fn signs(&self, split: bool) -> Vec<String> {
        let used = |i: usize| self.used[i] || (split && i == SIGNS.len() - 1);
        SIGNS.iter().enumerate().filter(|(i, _)| used(*i)).map(|(_, (sign, meaning))| format!("{sign} {meaning}")).collect()
    }

    pub fn notes(&self) -> Vec<String> {
        let mut notes = Vec::new();
        if let Some(number) = &self.grouped {
            notes.push(format!("{number} was read as separate numbers. If it is one number, write it with commas or without spaces."));
        }
        if self.minus {
            notes.push("A - between numbers was written as a hyphen (⠤), as printed. For a minus sign (⠐⠤) type −.".into());
        }
        if self.times {
            notes.push("An x between numbers was written as the letter x (⠭), as printed. For a multiplication sign (⠐⠦) type ×.".into());
        }
        if self.blank {
            notes.push("A row of three or more underscores was read as one blank to fill in and written once (⠨⠤).".into());
        }
        notes
    }

    pub fn line(&mut self, atoms: &[Atom], roles: &[Option<Role>], caps: &[Caps]) -> Vec<Word> {
        self.look_for_ambiguity(atoms);
        let mut words = vec![Word::new()];
        // In numeric mode: a digit needs no number sign, and a to j need a letter sign.
        let mut number = false;
        let mut i = 0;
        while i < atoms.len() {
            let atom = &atoms[i];
            let before = i.checked_sub(1).map(|p| &atoms[p]);
            let next = atoms.get(i + 1);
            if atom.is_space() {
                number = false;
                if words.last().is_some_and(|w| !w.is_empty()) {
                    words.push(Word::new());
                }
                i += 1;
                continue;
            }
            let mut cells = String::new();
            let level_starts = before.is_none_or(|b| b.level != atom.level || b.is_space());
            let mut group_ends = false;
            if atom.level != Level::Base {
                let run = &atoms[i..];
                if level_starts {
                    cells.push_str(self.sign(if atom.level == Level::Super { "⠔" } else { "⠢" }));
                    if !one_item(run) {
                        cells.push('⠣');
                    }
                }
                group_ends = next.is_none_or(|n| n.level != atom.level) && !one_item_ending(atoms, i);
            }
            if level_starts && atom.is_digit() {
                number = false;
            }
            let mut used = 1;
            if let Some((mark, _)) = roles[i] {
                cells.push_str(mark);
                number = false;
            } else if let Some(own) = atom.own {
                cells.push_str(own);
                number = false;
            } else if let Some(digit) = table::digit(atom.c) {
                if !number || atom.new_number {
                    cells.push_str(self.sign(NUMBER));
                }
                cells.push_str(digit);
                number = true;
                // Keep a numeric space with the digits around it.
                if next.is_some_and(|n| n.c == NUMERIC_SPACE) {
                    if let Some(digit) = atoms.get(i + 2).and_then(|a| table::digit(a.c)) {
                        cells.push('⠐');
                        cells.push_str(digit);
                        used = 3;
                    }
                }
            } else if let Some(letter) = table::letter(atom.c) {
                if number && caps[i].before.is_empty() && atom.marks.is_empty() && ('a'..='j').contains(&atom.c) {
                    cells.push_str(self.sign(GRADE_1));
                }
                number = false;
                cells.push_str(self.sign(caps[i].before));
                cells.push_str(&atom.marks);
                cells.push_str(letter);
                if let Some(second) = atom.ligature.and_then(table::letter) {
                    if caps[i].ligature {
                        cells.push_str(caps::LETTER);
                    }
                    cells.push_str("⠘⠖");
                    cells.push_str(second);
                }
            } else {
                let digit_next = next.is_some_and(|n| n.is_digit() && n.level == atom.level);
                match atom.c {
                    '.' | ',' if number => {}
                    '.' | ',' if digit_next && decimal_can_start(before, i.checked_sub(1).and_then(|p| roles[p])) => {
                        cells.push_str(self.sign(NUMBER));
                        number = true;
                    }
                    '\u{2044}' if number && digit_next => {}
                    _ => number = false,
                }
                if atom.c == '?' && looks_like_a_quote(atoms, roles, i) {
                    cells.push_str(self.sign(GRADE_1));
                }
                if atom.c == '_' {
                    let row = atoms[i..].iter().take_while(|a| a.c == '_').count();
                    if row > 2 {
                        used = row;
                        self.blank = true;
                    }
                }
                if let Some(shape) = table::shape(atom.c) {
                    cells.push_str(shape);
                    if next.is_some_and(|n| !n.is_space()) {
                        cells.push('⠱');
                    }
                } else {
                    cells.push_str(if atom.c == '\u{2044}' && number { "⠌" } else { table::symbol(atom.c).unwrap_or("") });
                }
            }
            if group_ends {
                cells.push('⠜');
                number = false;
            }
            if caps[i + used - 1].end {
                cells.push_str(self.sign(caps::END));
            }
            if let Some(word) = words.last_mut() {
                word.push(cells);
            }
            i += used;
        }
        words.retain(|w| !w.is_empty());
        words
    }

    /// Print that can mean two things. The text is translated as printed; a note says so.
    fn look_for_ambiguity(&mut self, atoms: &[Atom]) {
        if self.grouped.is_none() {
            self.grouped = grouped_number(atoms);
        }
        if !atoms.iter().any(|a| a.c == '=') {
            return;
        }
        for (i, atom) in atoms.iter().enumerate() {
            if !matches!(atom.c, '-' | 'x') {
                continue;
            }
            let digit = |p: Option<usize>| p.and_then(|p| atoms.get(p)).is_some_and(Atom::is_digit);
            let space = |p: Option<usize>| p.and_then(|p| atoms.get(p)).is_some_and(Atom::is_space);
            // 7-5 or 7 - 5
            let (left, right) = (i.checked_sub(1), Some(i + 1));
            let spaced = space(left) && space(right) && digit(i.checked_sub(2)) && digit(Some(i + 2));
            if spaced || (digit(left) && digit(right)) {
                self.minus |= atom.c == '-';
                self.times |= atom.c == 'x';
            }
        }
    }
}

/// "4 500 000" with normal spaces: one number or three?
fn grouped_number(atoms: &[Atom]) -> Option<String> {
    let mut start = 0;
    let parts: Vec<(usize, usize)> = atoms
        .split(Atom::is_space)
        .map(|part| {
            let from = start;
            start += part.len() + 1;
            (from, from + part.len())
        })
        .collect();
    let digits = |(from, to): (usize, usize)| if from < to && atoms[from..to].iter().all(Atom::is_digit) { to - from } else { 0 };
    let first = parts.windows(2).position(|w| (1..=3).contains(&digits(w[0])) && digits(w[1]) == 3)?;
    let more = parts[first + 1..].iter().take(4).take_while(|p| digits(**p) == 3).count();
    Some(atoms[parts[first].0..parts[first + more].1].iter().map(|a| a.c).collect())
}

/// ".5" starts with a decimal point, but the full stop in "No.5" is a full stop (6.4).
fn decimal_can_start(before: Option<&Atom>, role: Option<Role>) -> bool {
    if let Some((_, nesting)) = role {
        return nesting == Nesting::Open;
    }
    before.is_none_or(|b| b.own.is_none() && !b.is_letter() && !b.is_digit() && !matches!(b.c, '.' | ',' | ';' | ':' | '!' | '?' | '…' | ')' | ']' | '}' | '»' | '%' | '°' | '′' | '″'))
}

/// A question mark at the start of a word would be read as an opening quotation mark (7.5).
fn looks_like_a_quote(atoms: &[Atom], roles: &[Option<Role>], i: usize) -> bool {
    let opening = |p: &usize| is_opening_bracket(atoms[*p].c) || roles[*p].is_some_and(|(_, nesting)| nesting != Nesting::Close);
    match (0..i).rev().find(|p| !opening(p)) {
        None => true,
        Some(p) => atoms[p].is_space() || is_dash(atoms[p].c),
    }
}

/// A raised number or a single raised sign needs no grouping signs (11.4.1).
fn one_item(run: &[Atom]) -> bool {
    let level = run[0].level;
    let length = run.iter().take_while(|a| a.level == level).count();
    length == 1 || run[..length].iter().all(Atom::is_digit)
}

/// The same for the run that ends at `last`.
fn one_item_ending(atoms: &[Atom], last: usize) -> bool {
    let level = atoms[last].level;
    let length = atoms[..=last].iter().rev().take_while(|a| a.level == level).count();
    one_item(&atoms[last + 1 - length..])
}
