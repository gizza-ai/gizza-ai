//! Changes as chmod takes them: `u+x,go-w`, `a=rX`, `g=u`, `+w`, or a plain octal mode.
//! The rules are those of POSIX chmod, and GNU coreutils where POSIX leaves a choice.
use crate::{parse, quoted, ALL, MAX_CHANGE_CHARS, SETGID, SETUID, STICKY};

/// What one action sets, adds or removes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Perm {
    /// Letters r, w, x, s, t for every class, and whether X is among them.
    Letters { bits: u32, x_if_any: bool },
    /// The permissions of another class: how far its bits are shifted to the left.
    Copy(u32),
    /// An octal number. `clears` are the setuid and setgid bits it may clear on a directory.
    Octal { bits: u32, clears: u32 },
}

/// One action: the classes before the sign, the sign, and the permissions after it.
#[derive(Clone, PartialEq, Debug)]
pub struct Action {
    /// The bits of the classes named with u, g, o and a. Zero if none is named.
    pub who: u32,
    pub op: char,
    pub perm: Perm,
    /// The action as text, with its classes: `u+x`.
    pub text: String,
}

impl Action {
    /// True if the umask decides about this action: no class is named.
    pub fn uses_umask(&self) -> bool {
        self.who == 0
    }

    /// The permission bits asked for, before classes and umask.
    fn asked(&self, mode: u32, directory: bool, x_source: u32) -> u32 {
        match self.perm {
            Perm::Letters { bits, x_if_any } => bits | if x_if_any && (directory || x_source & 0o111 != 0) { 0o111 } else { 0 },
            Perm::Copy(shift) => ((mode >> shift) & 7) * 0o111,
            Perm::Octal { bits, .. } => bits,
        }
    }

    /// The bits the umask holds back.
    pub fn held_back(&self, mode: u32, directory: bool, umask: u32) -> u32 {
        if self.uses_umask() { self.asked(mode, directory, mode) & umask } else { 0 }
    }

    /// The mode after this action. `x_source` is the mode in which X looks for execute bits.
    pub fn apply(&self, mode: u32, directory: bool, umask: u32, x_source: u32) -> u32 {
        let classes = if self.uses_umask() { ALL } else { self.who };
        let value = self.asked(mode, directory, x_source) & classes & if self.uses_umask() { !umask } else { ALL };
        match self.op {
            '+' => mode | value,
            '-' => mode & !value,
            _ => {
                // On a directory GNU chmod only clears setuid and setgid if the change names them.
                let named = match self.perm {
                    Perm::Letters { bits, .. } => bits & classes,
                    Perm::Copy(_) => 0,
                    Perm::Octal { clears, .. } => clears,
                };
                let kept = if directory { (SETUID | SETGID) & !named } else { 0 };
                mode & !(classes & !kept) | value
            }
        }
    }
}

/// The mode after all actions. With `posix_x`, X looks at the mode before the whole change.
pub fn apply_all(actions: &[Action], start: u32, directory: bool, umask: u32, posix_x: bool) -> u32 {
    actions.iter().fold(start, |mode, a| a.apply(mode, directory, umask, if posix_x { start } else { mode }))
}

fn letter_bits(letter: char) -> Option<u32> {
    Some(match letter {
        'r' => 0o444,
        'w' => 0o222,
        'x' => 0o111,
        's' => SETUID | SETGID,
        't' => STICKY,
        _ => return None,
    })
}

const EXAMPLES: &str = "Write a change such as u+x,go-w: classes u, g, o or a, then +, - or =, then permissions r, w, x, X, s or t";

/// Reads the text of a change. `what` names the text in messages.
pub fn parse_change(text: &str, what: &str, notes: &mut Vec<String>) -> Result<Vec<Action>, String> {
    let text = text.trim();
    parse::check_text(text, what, MAX_CHANGE_CHARS)?;
    if text.starts_with(|c: char| c.is_ascii_digit()) {
        let number = parse::octal(text, "the change")?;
        if number.value > ALL {
            return Err(format!("{} is too large for a mode in the change. The highest is 7777.", quoted(text)));
        }
        notes.extend(number.notes);
        // Five or more digits clear setuid and setgid on a directory, up to four only set them.
        let clears = if number.digits > 4 { SETUID | SETGID } else { number.value & (SETUID | SETGID) };
        return Ok(vec![Action { who: ALL, op: '=', perm: Perm::Octal { bits: number.value, clears }, text: text.to_string() }]);
    }
    if parse::looks_like_permissions(text) {
        return Err(format!("The change {} is a complete list of permissions, not a change. Put it in mode, or write the change as u=rwx,g=rx,o=rx.", quoted(text)));
    }
    let mut actions = Vec::new();
    for clause in text.split(',').map(str::trim) {
        if clause.is_empty() {
            return Err(format!("{what} {} has a comma without a clause next to it. Write clauses like u+x,go-w.", quoted(text)));
        }
        if clause.chars().any(char::is_whitespace) {
            return Err(format!("There is a space inside {}. Separate the clauses of a change with commas, such as u+x,go-w, and leave out file names.", quoted(clause)));
        }
        parse_clause(clause, &mut actions)?;
    }
    Ok(actions)
}

fn parse_clause(clause: &str, actions: &mut Vec<Action>) -> Result<(), String> {
    let wrong = |c: char| {
        let hint = match c {
            'U' | 'G' | 'O' | 'A' | 'R' | 'W' | 'S' | 'T' => " Use small letters; only X may be a capital.",
            '0'..='9' => " A number may only follow a sign without letters before it, such as +111, or stand alone, such as 755.",
            'u' | 'g' | 'o' => " A class to copy from stands alone after the sign, such as g=u.",
            _ => "",
        };
        format!("The clause {} is not valid at {}.{hint} {EXAMPLES}.", quoted(clause), quoted(&c.to_string()))
    };
    let mut chars = clause.chars().peekable();
    let (mut who, mut names) = (0, String::new());
    while let Some(&c) = chars.peek() {
        who |= match c {
            'u' => SETUID | 0o700,
            'g' => SETGID | 0o070,
            'o' => STICKY | 0o007,
            'a' => ALL,
            '+' | '-' | '=' => break,
            _ => return Err(wrong(c)),
        };
        names.push(c);
        chars.next();
    }
    if chars.peek().is_none() {
        return Err(format!("The clause {} has no +, - or =. {EXAMPLES}.", quoted(clause)));
    }
    while let Some(op) = chars.next() {
        if !matches!(op, '+' | '-' | '=') {
            return Err(wrong(op));
        }
        let mut text = format!("{names}{op}");
        let mut next = || chars.next_if(|c| !matches!(c, '+' | '-' | '='));
        let perm = match next() {
            None => Perm::Letters { bits: 0, x_if_any: false },
            Some(c @ ('u' | 'g' | 'o')) => {
                text.push(c);
                Perm::Copy(match c {
                    'u' => 6,
                    'g' => 3,
                    _ => 0,
                })
            }
            Some(c) if c.is_ascii_digit() => {
                let mut digits = String::from(c);
                while let Some(c) = next() {
                    digits.push(c);
                }
                if who != 0 || chars.peek().is_some() {
                    return Err(wrong(c));
                }
                let number = parse::octal(&digits, "the change")?;
                if number.value > ALL {
                    return Err(format!("{} is too large for a mode. The highest is 7777.", quoted(&digits)));
                }
                text.push_str(&digits);
                who = ALL;
                Perm::Octal { bits: number.value, clears: SETUID | SETGID }
            }
            Some(first) => {
                let (mut bits, mut x_if_any, mut letter) = (0, false, Some(first));
                while let Some(c) = letter {
                    match (c, letter_bits(c)) {
                        ('X', _) => x_if_any = true,
                        (_, Some(b)) => bits |= b,
                        _ => return Err(wrong(c)),
                    }
                    text.push(c);
                    letter = next();
                }
                Perm::Letters { bits, x_if_any }
            }
        };
        actions.push(Action { who, op, perm, text });
    }
    Ok(())
}

/// Notes on actions that are allowed but often mean something else to the person who typed them.
pub fn pitfalls(actions: &[Action], change: &str) -> Vec<String> {
    let mut notes = Vec::new();
    for clause in change.split(',').map(str::trim) {
        // g=r-x: people mean "read and execute", chmod reads "set r, then remove x".
        let Some((names, rights)) = clause.split_once('=') else { continue };
        let removes = rights.trim_end_matches('-').contains('-');
        if removes && matches!(rights.len(), 3 | 9) && rights.chars().zip("rwx".chars().cycle()).all(|(c, place)| c == '-' || c == place) {
            let letters = |part: &str| part.replace('-', "");
            let meant = match (rights.get(0..3), rights.get(3..6), rights.get(6..9)) {
                (Some(u), Some(g), Some(o)) => format!("u={},g={},o={}", letters(u), letters(g), letters(o)),
                _ => format!("{names}={}", letters(rights)),
            };
            notes.push(format!("In {} the - is not a gap as in ls: it starts a new action that removes what follows. If you meant the permissions as ls shows them, write {meant}.", quoted(clause)));
        }
    }
    for a in actions {
        if let Perm::Letters { bits, .. } = a.perm {
            if a.who != 0 && bits & (SETUID | SETGID) != 0 && a.who & (SETUID | SETGID) == 0 {
                notes.push(format!("In {} the s has no effect: it belongs to u (setuid) or g (setgid).", a.text));
            }
            if a.who != 0 && bits & STICKY != 0 && a.who & STICKY == 0 {
                notes.push(format!("In {} the t has no effect in GNU chmod: the sticky bit goes with o, a or no class, such as +t.", a.text));
            }
        }
    }
    notes
}
