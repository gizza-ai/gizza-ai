//! Text to atoms: one print character with its accents, ready to be translated.
use crate::table;
use unicode_normalization::char::{decompose_canonical, decompose_compatible, is_combining_mark};
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Level {
    Base,
    Super,
    Sub,
}

#[derive(Clone, Debug)]
pub struct Atom {
    /// The character; a letter in lowercase and without accents.
    pub c: char,
    pub upper: bool,
    /// Second letter of a ligature: e for æ and œ.
    pub ligature: Option<char>,
    /// Cells of the accents, in the order in which they are written.
    pub marks: String,
    pub level: Level,
    /// A digit that starts a new number although a digit is right before it: 1½.
    pub new_number: bool,
    /// Cells of a transcriber-defined symbol.
    pub own: Option<&'static str>,
}

impl Atom {
    fn new(c: char) -> Self {
        Atom { c, upper: false, ligature: None, marks: String::new(), level: Level::Base, new_number: false, own: None }
    }

    pub fn is_letter(&self) -> bool {
        table::letter(self.c).is_some()
    }

    pub fn is_digit(&self) -> bool {
        self.c.is_ascii_digit()
    }

    pub fn is_space(&self) -> bool {
        self.c == ' '
    }
}

/// A space inside a number (6.6).
pub const NUMERIC_SPACE: char = '\u{a0}';

#[derive(Default)]
pub struct Reader {
    /// Symbols and accents that UEB has no sign for, in order of appearance.
    symbols: Vec<String>,
    accents: Vec<char>,
    /// Characters replaced by plain ones.
    replaced: Vec<(char, String)>,
    stacked: Option<String>,
    /// Characters that cannot be translated, with their line.
    refused: Vec<(char, usize)>,
}

fn invisible(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{2069}' | '\u{feff}' | '\u{fe00}'..='\u{fe0f}')
}

fn number_space(c: char) -> bool {
    matches!(c, '\u{a0}' | '\u{2007}' | '\u{2009}' | '\u{202f}')
}

fn known(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, ' ' | '"' | '\'' | '“' | '”' | '„' | '‘' | '’' | '‚') || table::letter(c).is_some() || table::symbol(c).is_some() || table::shape(c).is_some()
}

/// The sign without the stroke: = for ≠.
fn crossed_out(c: char) -> Option<char> {
    let mut parts = Vec::new();
    decompose_canonical(c, |part| parts.push(part));
    match parts[..] {
        [sign, '\u{338}'] if table::symbol(sign).is_some() => Some(sign),
        _ => None,
    }
}

/// A letter as lowercase base letter, accents and ligature.
fn split_letter(c: char) -> Option<(Atom, Vec<char>)> {
    let mut parts = Vec::new();
    decompose_canonical(c, |part| parts.push(part));
    // The micro sign is a Greek mu.
    let first = if c == 'µ' { 'μ' } else { *parts.first()? };
    let mut lower = first.to_lowercase();
    let mut base = lower.next()?;
    let mut marks: Vec<char> = parts[1..].to_vec();
    let mut atom = Atom::new(base);
    match base {
        'æ' | 'œ' => {
            atom.ligature = Some('e');
            base = if base == 'æ' { 'a' } else { 'o' };
        }
        _ => {
            if let Some((plain, overlay)) = table::overlaid(base) {
                base = plain;
                marks.insert(0, overlay);
            }
        }
    }
    table::letter(base)?;
    atom.c = base;
    atom.upper = first.is_uppercase();
    Some((atom, marks))
}

impl Reader {
    pub fn line(&mut self, line: &str, number: usize) -> Vec<Atom> {
        let chars: Vec<char> = line.nfc().filter(|c| !invisible(*c) || *c == '\u{200d}').collect();
        let mut atoms: Vec<Atom> = Vec::with_capacity(chars.len());
        // Accents of the last letter, nearest to the letter first.
        let mut marks: Vec<char> = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            i += 1;
            if c == '\u{200d}' {
                continue;
            }
            if is_combining_mark(c) {
                if atoms.last().is_some_and(Atom::is_letter) {
                    marks.push(c);
                } else {
                    self.refuse(c, number);
                }
                continue;
            }
            self.close_letter(&mut atoms, &mut marks);
            if number_space(c) {
                let inside = atoms.last().is_some_and(Atom::is_digit) && chars.get(i).is_some_and(char::is_ascii_digit);
                atoms.push(Atom::new(if inside { NUMERIC_SPACE } else { ' ' }));
            } else if c.is_whitespace() {
                atoms.push(Atom::new(' '));
            } else if c == '\u{2044}' {
                fraction_slash(&mut atoms);
            } else if let Some(plain) = table::superscript(c) {
                atoms.push(Atom { level: Level::Super, ..Atom::new(plain) });
            } else if let Some(plain) = table::subscript(c) {
                atoms.push(Atom { level: Level::Sub, ..Atom::new(plain) });
                numerator_done(&mut atoms);
            } else if let Some((atom, found)) = split_letter(c) {
                atoms.push(atom);
                marks = found;
            } else if known(c) {
                atoms.push(Atom::new(c));
            } else if let Some(crossed) = crossed_out(c) {
                atoms.push(Atom::new(crossed));
                atoms.push(Atom { own: Some(table::NOT), ..Atom::new('\u{338}') });
            } else if !self.compatible(c, &mut atoms) {
                if c.is_alphanumeric() || c.is_control() || c == '\u{fffd}' || ('\u{2800}'..='\u{28ff}').contains(&c) {
                    self.refuse(c, number);
                } else {
                    let start = i - 1;
                    i = sequence_end(&chars, start);
                    self.own_symbol(chars[start..i].iter().collect(), &mut atoms);
                }
            }
        }
        self.close_letter(&mut atoms, &mut marks);
        atoms
    }

    /// Cells for the accents of the letter that was just read.
    fn close_letter(&mut self, atoms: &mut [Atom], marks: &mut Vec<char>) {
        let Some(atom) = atoms.last_mut().filter(|_| !marks.is_empty()) else { return };
        if marks.len() > 1 && self.stacked.is_none() {
            let letter = if atom.upper { atom.c.to_ascii_uppercase() } else { atom.c };
            self.stacked = Some(std::iter::once(letter).chain(marks.iter().take(4).copied()).nfc().collect());
        }
        for mark in marks.drain(..).rev() {
            atom.marks.push_str(table::modifier(mark).unwrap_or_else(|| {
                let index = self.accents.iter().position(|m| *m == mark).unwrap_or_else(|| {
                    self.accents.push(mark);
                    self.accents.len() - 1
                });
                table::OWN_MODIFIERS.get(index).unwrap_or(&"")
            }));
        }
    }

    /// Characters that only look different: ﬁ, №, full-width letters, ½.
    fn compatible(&mut self, c: char, atoms: &mut Vec<Atom>) -> bool {
        let mut plain = String::new();
        decompose_compatible(c, |part| plain.push(part));
        let fraction = plain.contains('\u{2044}');
        let mut found: Vec<Atom> = Vec::new();
        for part in plain.chars() {
            if is_combining_mark(part) {
                let Some((atom, cells)) = found.last_mut().filter(|a| a.is_letter()).zip(table::modifier(part)) else { return false };
                atom.marks.insert_str(0, cells);
            } else if let Some((atom, _)) = split_letter(part) {
                found.push(atom);
            } else if known(part) && part != ' ' {
                found.push(Atom::new(part));
            } else {
                return false;
            }
        }
        if plain.chars().eq([c]) || found.is_empty() {
            return false;
        }
        if ('㎟'..='㎦').contains(&c) {
            // Square and cubic units: ㎡ is m².
            if let Some(power) = found.last_mut() {
                power.level = Level::Super;
            }
            plain = plain.replace('2', "²").replace('3', "³");
        }
        if fraction {
            found[0].new_number = true;
        } else if self.replaced.len() < 5 && !self.replaced.iter().any(|(from, _)| *from == c) {
            self.replaced.push((c, plain));
        }
        atoms.append(&mut found);
        true
    }

    fn own_symbol(&mut self, symbol: String, atoms: &mut Vec<Atom>) {
        let index = self.symbols.iter().position(|s| *s == symbol).unwrap_or_else(|| {
            // One more than there are signs is enough to know that there are too many.
            if self.symbols.len() <= table::OWN_SYMBOLS.len() {
                self.symbols.push(symbol);
            }
            self.symbols.len() - 1
        });
        atoms.push(Atom { own: Some(table::OWN_SYMBOLS.get(index).unwrap_or(&"")), ..Atom::new('\u{fffc}') });
    }

    fn refuse(&mut self, c: char, line: usize) {
        if self.refused.len() < 5 && !self.refused.iter().any(|(r, _)| *r == c) {
            self.refused.push((c, line));
        }
    }

    pub fn check(&self) -> Result<(), String> {
        if let Some((first, line)) = self.refused.first() {
            let list: Vec<String> = self.refused.iter().map(|(c, _)| name(*c)).collect();
            let list = list.join(", ");
            return Err(if ('\u{2800}'..='\u{28ff}').contains(first) {
                format!("Line {line} already has braille in it ({list}). This tool translates print to braille, not back. Remove the braille cells.")
            } else if is_combining_mark(*first) {
                format!("Line {line} has an accent or mark that is not on a Latin or Greek letter: {list}. Remove it, or type it after its letter.")
            } else if first.is_alphanumeric() {
                format!("No braille sign for {list}, first on line {line}. Unified English Braille covers A to Z with accents, Greek letters and the digits 0 to 9. Other scripts have their own braille codes. Write these characters in plain letters or remove them.")
            } else {
                format!("Line {line} has characters that cannot be read: {list}. Remove them, or paste the text again.")
            });
        }
        if self.symbols.len() > table::OWN_SYMBOLS.len() {
            return Err(format!("The text has more than 7 different symbols that this tool has no braille sign for ({}, ...). Replace some of them with words.", self.symbols[..7].join(" ")));
        }
        if self.accents.len() > table::OWN_MODIFIERS.len() {
            let list: Vec<String> = self.accents.iter().take(6).map(|c| name(*c)).collect();
            return Err(format!("The text has more than 3 different accents that have no sign in Unified English Braille: {}. A text with many of these letters needs the braille code of its own language.", list.join(", ")));
        }
        Ok(())
    }

    pub fn notes(&self) -> Vec<String> {
        let mut notes = Vec::new();
        for (symbol, cells) in self.symbols.iter().zip(table::OWN_SYMBOLS) {
            notes.push(format!("This tool has no braille sign for {symbol} and wrote {cells} (a transcriber-defined symbol). Explain it to the reader, or use a word instead."));
        }
        for (mark, cells) in self.accents.iter().zip(table::OWN_MODIFIERS) {
            notes.push(format!("Unified English Braille has no sign for the accent {}. {cells} before the letter stands for it here (a transcriber-defined modifier). Explain it to the reader.", name(*mark)));
        }
        if let Some(letter) = &self.stacked {
            notes.push(format!("{letter} has more than one accent. The accent nearest to the letter is written last; the rules do not give an order."));
        }
        if !self.replaced.is_empty() {
            let list: Vec<String> = self.replaced.iter().map(|(from, to)| format!("{from} as {to}")).collect();
            notes.push(format!("Special characters were read as plain ones: {}.", list.join(", ")));
        }
        notes
    }
}

/// "ż" for a visible character, "◌̇ (U+0307)" for a mark.
fn name(c: char) -> String {
    let code = format!("U+{:04X}", c as u32);
    if c.is_control() {
        code
    } else if is_combining_mark(c) {
        format!("◌{c} ({code})")
    } else {
        format!("{c} ({code})")
    }
}

/// Emoji can be several characters: skin tones, joined people, flags.
fn sequence_end(chars: &[char], start: usize) -> usize {
    let flag = |c: &char| ('\u{1f1e6}'..='\u{1f1ff}').contains(c);
    let mut end = start + 1;
    if flag(&chars[start]) && chars.get(end).is_some_and(flag) {
        return end + 1;
    }
    while let Some(c) = chars.get(end) {
        match c {
            '\u{1f3fb}'..='\u{1f3ff}' | '\u{e0020}'..='\u{e007f}' => end += 1,
            '\u{200d}' if chars.get(end + 1).is_some_and(|next| !next.is_alphanumeric() && !next.is_whitespace()) => end += 2,
            _ => break,
        }
    }
    end
}

/// "⁄" between digits makes a numeric fraction; ³⁄₄ is the same as ¾.
fn fraction_slash(atoms: &mut Vec<Atom>) {
    let digits = atoms.iter().rev().take_while(|a| a.is_digit() && a.level == Level::Super).count();
    let start = atoms.len() - digits;
    for atom in &mut atoms[start..] {
        atom.level = Level::Base;
    }
    if digits > 0 {
        atoms[start].new_number = true;
    }
    atoms.push(Atom::new('\u{2044}'));
}

/// A lowered digit after "⁄", or after another digit of the denominator, is a normal digit.
fn numerator_done(atoms: &mut [Atom]) {
    let last = atoms.len() - 1;
    let mut i = last;
    if !atoms[last].is_digit() || last == 0 {
        return;
    }
    // Digits before this one were already changed, so one step back is enough, or the slash.
    i -= 1;
    let after_slash = atoms[i].c == '\u{2044}' || (atoms[i].is_digit() && atoms[i].level == Level::Base && in_denominator(atoms, i));
    if after_slash {
        atoms[last].level = Level::Base;
    }
}

fn in_denominator(atoms: &[Atom], from: usize) -> bool {
    atoms[..=from].iter().rev().find(|a| !a.is_digit()).is_some_and(|a| a.c == '\u{2044}')
}
