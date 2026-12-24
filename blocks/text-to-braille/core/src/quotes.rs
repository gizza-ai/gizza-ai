//! Which braille quotation mark or apostrophe each print mark is (7.6).
use crate::read::Atom;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nesting {
    None,
    Open,
    Close,
}

/// Cells and nesting for one mark.
pub type Role = (&'static str, Nesting);

const APOSTROPHE: Role = ("⠄", Nesting::None);
const PLAIN_DOUBLE: Role = ("⠠⠶", Nesting::None);

/// Quotation marks that are open. They can run over several lines, up to a blank line.
#[derive(Default)]
pub struct Quotes {
    /// Cells of the closing double mark.
    double: Option<&'static str>,
    /// The open double mark was „, so the next “ closes it.
    low: bool,
    single: bool,
    /// A mark that can also be read in another way.
    pub unclear: bool,
    pub inches: bool,
}

pub fn is_quote(c: char) -> bool {
    matches!(c, '"' | '“' | '”' | '„' | '\'' | '‘' | '’' | '‚')
}

pub fn is_opening_bracket(c: char) -> bool {
    matches!(c, '(' | '[' | '{' | '«' | '¿' | '¡')
}

pub fn is_dash(c: char) -> bool {
    matches!(c, '-' | '–' | '—' | '―' | '\u{2010}' | '\u{2011}' | '\u{2012}')
}

fn is_closing(c: char) -> bool {
    matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | '…' | ')' | ']' | '}' | '»')
}

/// Words that begin with an apostrophe (7.6.14).
const ELISIONS: [&str; 14] = ["tis", "twas", "twere", "twill", "twould", "em", "n", "til", "cause", "bout", "round", "cept", "im", "neath"];

impl Quotes {
    pub fn line(&mut self, atoms: &[Atom]) -> Vec<Option<Role>> {
        if atoms.is_empty() {
            self.double = None;
            self.low = false;
            self.single = false;
        }
        let mut roles: Vec<Option<Role>> = vec![None; atoms.len()];
        let closers = later_closers(atoms, &['\'', '‘', '’']);
        let double_closers = later_closers(atoms, &['"']);
        for i in 0..atoms.len() {
            let c = atoms[i].c;
            if !is_quote(c) {
                continue;
            }
            let place = Place::new(atoms, &roles, i);
            roles[i] = Some(match c {
                '\'' | '‘' | '’' | '‚' => self.single_mark(c, atoms, i, &place, &closers),
                _ => self.double_mark(c, atoms, i, &place, double_closers[i]),
            });
        }
        roles
    }

    fn open_double(&mut self, two_cells: bool) -> Role {
        self.double = Some(if two_cells { "⠘⠴" } else { "⠴" });
        (if two_cells { "⠘⠦" } else { "⠦" }, Nesting::Open)
    }

    fn close_double(&mut self) -> Role {
        self.low = false;
        (self.double.take().unwrap_or("⠴"), Nesting::Close)
    }

    fn double_mark(&mut self, c: char, atoms: &[Atom], i: usize, place: &Place, closer: Closer) -> Role {
        // An opening mark that is not at the start of a word would be read as a question mark.
        let two_cells = !place.starts || place.alone();
        match c {
            '„' => {
                self.low = true;
                self.open_double(two_cells)
            }
            '“' if !self.low => self.open_double(two_cells),
            // Swedish and Finnish texts open with ” too.
            '”' if place.starts && !place.ends && self.double.is_none() => self.open_double(false),
            '“' | '”' => {
                if self.double.is_none() && place.alone() {
                    ("⠘⠴", Nesting::Close)
                } else {
                    self.close_double()
                }
            }
            _ => {
                let is_open = self.double.is_some();
                if place.after_digit && !is_open {
                    return PLAIN_DOUBLE; // Inches or seconds (3.11, 3.15)
                }
                if place.after_digit && closer == Closer::Next {
                    self.inches = true; // "a 6" pipe": the quotation ends later.
                    return PLAIN_DOUBLE;
                }
                if place.starts && !place.ends && !(is_open && place.after_dash && place.before_closing) {
                    return self.open_double(false);
                }
                if !is_open && i > 0 && atoms[i - 1].c == '"' {
                    return PLAIN_DOUBLE;
                }
                if is_open || (!place.starts && (place.ends || place.before_closing)) {
                    return self.close_double();
                }
                let rest = atoms[i + 1..].iter().take_while(|a| !a.is_space());
                if !place.starts && rest.into_iter().any(|a| a.c == '"') {
                    if atoms[i - 1].is_letter() {
                        return self.open_double(true);
                    }
                    // class="big": a programming language (7.6.5)
                    self.double = Some(PLAIN_DOUBLE.0);
                    return (PLAIN_DOUBLE.0, Nesting::Open);
                }
                PLAIN_DOUBLE
            }
        }
    }

    fn single_mark(&mut self, c: char, atoms: &[Atom], i: usize, place: &Place, closers: &[Closer]) -> Role {
        if place.inside_word && c != '‘' {
            return APOSTROPHE;
        }
        let closer = closers[i];
        if place.starts && !place.ends && !(self.single && place.after_dash && place.before_closing) {
            let elision = c != '‚' && starts_elision(&atoms[i + 1..]);
            let opens = match c {
                '‚' => true,
                '‘' => !elision || closer != Closer::None,
                '\'' => !elision && closer != Closer::None,
                _ => false,
            };
            if opens {
                self.single = true;
                return ("⠠⠦", Nesting::Open);
            }
            return APOSTROPHE;
        }
        if c == '‘' && !self.single {
            self.single = true;
            return ("⠠⠦", Nesting::Open);
        }
        if self.single {
            // the boys' dogs': the first one could also be an apostrophe.
            let after_s = i > 0 && atoms[i - 1].c == 's';
            self.unclear |= after_s && closer == Closer::Next && atoms.get(i + 1).is_some_and(Atom::is_space);
            self.single = false;
            return ("⠠⠴", Nesting::Close);
        }
        APOSTROPHE
    }
}

struct Place {
    /// Nothing but a space, opening mark or dash before it.
    starts: bool,
    /// Nothing but other quotation marks between it and the next space.
    ends: bool,
    before_closing: bool,
    after_dash: bool,
    after_digit: bool,
    inside_word: bool,
}

impl Place {
    fn new(atoms: &[Atom], roles: &[Option<Role>], i: usize) -> Self {
        let before = i.checked_sub(1).map(|p| &atoms[p]);
        let opened = i > 0 && matches!(roles[i - 1], Some((_, Nesting::Open)));
        // At most a few marks follow each other; a long row is not a quotation anyway.
        let after = atoms[i + 1..].iter().take(4).find(|a| !is_quote(a.c));
        let next = atoms.get(i + 1);
        let word = |a: &Atom| a.is_letter() || a.is_digit();
        Place {
            starts: opened || before.is_none_or(|a| a.is_space() || is_opening_bracket(a.c) || is_dash(a.c)),
            ends: after.is_none_or(|a| a.is_space() || matches!(a.c, ')' | ']' | '}')),
            before_closing: after.is_some_and(|a| is_closing(a.c) || is_dash(a.c)),
            after_dash: before.is_some_and(|a| is_dash(a.c)),
            after_digit: before.is_some_and(Atom::is_digit),
            inside_word: before.is_some_and(word) && next.is_some_and(word),
        }
    }

    fn alone(&self) -> bool {
        self.starts && self.ends
    }
}

/// What comes after a position on the same line.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Closer {
    None,
    /// A mark that can close comes next.
    Next,
    /// It comes after another mark that opens.
    Later,
}

fn later_closers(atoms: &[Atom], marks: &[char]) -> Vec<Closer> {
    let mut result = vec![Closer::None; atoms.len()];
    let mut state = Closer::None;
    let edge = |a: Option<&Atom>| a.is_none_or(|a| !a.is_letter() && !a.is_digit());
    for i in (0..atoms.len()).rev() {
        result[i] = state;
        if marks.contains(&atoms[i].c) {
            let before = i.checked_sub(1).map(|p| &atoms[p]);
            let after_text = before.is_some_and(|a| !a.is_space() && !is_opening_bracket(a.c));
            if after_text && atoms[i].c != '‘' && edge(atoms.get(i + 1)) {
                state = Closer::Next;
            } else if edge(before) && state == Closer::Next {
                state = Closer::Later;
            }
        }
    }
    result
}

/// 'tis, 'em, '90s
fn starts_elision(rest: &[Atom]) -> bool {
    if rest.first().is_some_and(Atom::is_digit) {
        let digits = rest.iter().take(5).take_while(|a| a.is_digit()).count();
        return digits == 2 && rest.get(2).is_none_or(|a| !a.is_letter() || a.c == 's');
    }
    let word: String = rest.iter().take(8).take_while(|a| a.is_letter()).map(|a| a.c).collect();
    ELISIONS.contains(&word.as_str())
}
