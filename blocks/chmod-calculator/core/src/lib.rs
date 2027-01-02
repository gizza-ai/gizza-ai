//! Unix file permissions: octal (754) and letters (rwxr-xr--) both ways, what each bit does,
//! and what a change such as `u+x,go-w` makes of a mode. Follows POSIX chmod and GNU coreutils.
mod change;
mod parse;
#[cfg(test)]
mod tests;

use change::{apply_all, parse_change, pitfalls, Action};
pub use parse::with_bits;
use parse::{check_text, octal, parse_mode};
use serde::Serialize;

const SETUID: u32 = 0o4000;
const SETGID: u32 = 0o2000;
const STICKY: u32 = 0o1000;
const RWX: u32 = 0o777;
const ALL: u32 = 0o7777;

/// Longest mode: room for a line of ls -l with a long name.
pub const MAX_MODE_CHARS: usize = 1000;
/// Longest change, and longest mode in the form u=rwx,g=rx,o=r.
pub const MAX_CHANGE_CHARS: usize = 200;
/// The umask that is assumed if none is given.
pub const DEFAULT_UMASK: u32 = 0o022;
pub const FILE_TYPES: [&str; 3] = ["auto", "file", "directory"];

#[derive(Default)]
pub struct Input<'a> {
    pub mode: &'a str,
    pub change: &'a str,
    pub file_type: &'a str,
    pub umask: &'a str,
}

/// The file type, which decides about X and about setuid and setgid on a directory.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Unknown,
    File,
    Directory,
    Link,
    Character,
    Block,
    Pipe,
    Socket,
}

impl Kind {
    fn from_letter(letter: char) -> Option<Kind> {
        Some(match letter {
            '-' => Kind::File,
            'd' => Kind::Directory,
            'l' => Kind::Link,
            'c' => Kind::Character,
            'b' => Kind::Block,
            'p' => Kind::Pipe,
            's' => Kind::Socket,
            _ => return None,
        })
    }

    fn letter(self) -> char {
        match self {
            Kind::Unknown | Kind::File => '-',
            Kind::Directory => 'd',
            Kind::Link => 'l',
            Kind::Character => 'c',
            Kind::Block => 'b',
            Kind::Pipe => 'p',
            Kind::Socket => 's',
        }
    }

    fn name(self) -> &'static str {
        match self {
            Kind::Unknown => "not given",
            Kind::File => "file",
            Kind::Directory => "directory",
            Kind::Link => "symbolic link",
            Kind::Character => "character device",
            Kind::Block => "block device",
            Kind::Pipe => "named pipe",
            Kind::Socket => "socket",
        }
    }
}

#[derive(Clone, Copy)]
struct Umask {
    value: u32,
    assumed: bool,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Class {
    pub class: &'static str,
    pub digit: u32,
    /// The digit as a sum: `4 + 1`.
    pub sum: String,
    pub letters: String,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Bit {
    pub octal: String,
    pub name: &'static str,
    pub set: bool,
    pub meaning: String,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Step {
    pub action: String,
    pub octal: String,
    pub symbolic: String,
    pub effect: String,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Changed {
    pub from_octal: String,
    pub from_symbolic: String,
    pub steps: Vec<Step>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Permissions {
    /// Three digits, or four if setuid, setgid or sticky is set.
    pub octal: String,
    pub octal_four_digits: String,
    pub symbolic: String,
    /// Ten characters as ls -l shows them.
    pub ls: String,
    pub assignment: String,
    pub command: String,
    pub file_type: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<Changed>,
    pub classes: Vec<Class>,
    pub bits: Vec<Bit>,
    pub notes: Vec<String>,
}

/// Every bit with its name, from the left of the octal number.
const BITS: [(u32, &str); 12] = [
    (SETUID, "setuid"),
    (SETGID, "setgid"),
    (STICKY, "sticky"),
    (0o400, "owner read"),
    (0o200, "owner write"),
    (0o100, "owner execute"),
    (0o040, "group read"),
    (0o020, "group write"),
    (0o010, "group execute"),
    (0o004, "others read"),
    (0o002, "others write"),
    (0o001, "others execute"),
];

/// At most 40 characters of the input, on one line, for messages.
fn clip(text: &str) -> String {
    let mut short: String = text.chars().take(40).map(|c| if c.is_control() { ' ' } else { c }).collect();
    if text.chars().nth(40).is_some() {
        short.push_str("...");
    }
    short
}

fn quoted(text: &str) -> String {
    format!("\"{}\"", clip(text))
}

fn octal_text(mode: u32) -> String {
    format!("{mode:03o}")
}

/// The nine letters of ls: rwsr-x--T.
fn letters(mode: u32) -> String {
    (0..9)
        .map(|i| {
            let on = mode & (0o400 >> i) != 0;
            let special = i % 3 == 2 && mode & [SETUID, SETGID, STICKY][i / 3] != 0;
            match (special, on) {
                (true, true) => if i == 8 { 't' } else { 's' },
                (true, false) => if i == 8 { 'T' } else { 'S' },
                (false, true) => ['r', 'w', 'x'][i % 3],
                (false, false) => '-',
            }
        })
        .collect()
}

fn names(bits: u32) -> String {
    BITS.iter().filter(|(b, _)| bits & b != 0).map(|(_, n)| *n).collect::<Vec<_>>().join(", ")
}

/// The mode as a complete symbolic operand: u=rwxs,g=rx,o=r,a+t.
fn assignment(mode: u32) -> String {
    let part = |class: usize| -> String {
        let digit = mode >> (6 - 3 * class) & 7;
        let mut s: String = [(4, 'r'), (2, 'w'), (1, 'x')].iter().filter(|(v, _)| digit & v != 0).map(|(_, l)| *l).collect();
        if class < 2 && mode & [SETUID, SETGID][class] != 0 {
            s.push('s');
        }
        s
    };
    format!("u={},g={},o={}{}", part(0), part(1), part(2), if mode & STICKY != 0 { ",a+t" } else { "" })
}

fn classes(mode: u32) -> Vec<Class> {
    ["owner", "group", "others"]
        .iter()
        .enumerate()
        .map(|(i, class)| {
            let digit = mode >> (6 - 3 * i) & 7;
            let sum: Vec<String> = [4, 2, 1].iter().filter(|v| digit & *v != 0).map(u32::to_string).collect();
            Class {
                class,
                digit,
                sum: if sum.is_empty() { "0".into() } else { sum.join(" + ") },
                letters: letters(mode).chars().skip(3 * i).take(3).collect(),
            }
        })
        .collect()
}

fn meaning(bit: u32, kind: Kind) -> String {
    let (file, directory) = match bit {
        SETUID => ("a program, but not a script, runs with the rights of the file's owner", "no effect on Linux"),
        SETGID => ("a program, but not a script, runs with the rights of the file's group", "new files inside get the group of the directory"),
        STICKY => ("no effect on Linux", "only the owner of a file, the owner of the directory or root can delete or rename a file inside"),
        _ => match bit {
            0o400 | 0o040 | 0o004 => ("read the contents", "list the names inside"),
            0o200 | 0o020 | 0o002 => ("change the contents", "create, rename and delete files inside, if execute is set too"),
            _ => ("run it as a program", "enter it and reach the files inside"),
        },
    };
    match kind {
        Kind::Directory => directory.to_string(),
        Kind::Unknown => format!("{file} (directory: {directory})"),
        _ => file.to_string(),
    }
}

/// A note if the umask had a say: some action names no class.
fn umask_note(actions: &[Action], start: u32, directory: bool, umask: Umask) -> Option<String> {
    let first = actions.iter().find(|a| a.uses_umask())?;
    let (mut mode, mut held) = (start, 0);
    for a in actions {
        held |= a.held_back(mode, directory, umask.value);
        mode = a.apply(mode, directory, umask.value, mode);
    }
    let effect = if held == 0 { "which holds nothing back here".to_string() } else { format!("which holds back {}", names(held)) };
    let advice = if umask.assumed { "The umask 022 is an assumption: set umask to yours, or name the class." } else { "To leave out the umask, name the class." };
    Some(format!("{} names no class (u, g, o or a), so chmod applies the umask, here {:03o}, {effect}. {advice} For everyone it is a{}.", first.text, umask.value, first.text))
}

fn parse_umask(text: &str) -> Result<Umask, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(Umask { value: DEFAULT_UMASK, assumed: true });
    }
    check_text(text, "The umask", MAX_CHANGE_CHARS)?;
    let value = octal(text, "the umask")?.value;
    if value > RWX {
        return Err(format!("The umask {} is too large. Write three octal digits from 000 to 777, such as 022.", quoted(text)));
    }
    Ok(Umask { value, assumed: false })
}

/// Things about the result that people often miss.
fn remarks(mode: u32, kind: Kind) -> Vec<String> {
    let mut notes = Vec::new();
    let (u, g, o) = (mode >> 6 & 7, mode >> 3 & 7, mode & 7);
    if (g | o) & !u != 0 {
        notes.push("The owner lacks a permission that the group or others have. Only the owner digit counts for the owner, so what the group or others may do does not help.".into());
    } else if o & !g != 0 {
        notes.push("The group lacks a permission that others have. Only the group digit counts for members of the group, so what others may do does not help.".into());
    }
    if mode & SETUID != 0 && u & 1 == 0 {
        notes.push("Capital S in the owner part: setuid is set, but the owner has no execute permission. This is often a mistake.".into());
    }
    if mode & SETGID != 0 && g & 1 == 0 {
        notes.push(match kind {
            Kind::Directory => "Capital S in the group part: setgid is set, but the group has no execute permission. New files still get the group of the directory.",
            Kind::Unknown => "Capital S in the group part: setgid is set, but the group has no execute permission. On a file setgid then has no effect on Linux.",
            _ => "Capital S in the group part: setgid is set, but the group has no execute permission. It then has no effect on Linux.",
        }.into());
    }
    if mode & STICKY != 0 && o & 1 == 0 {
        notes.push("Capital T: the sticky bit is set, and others have no execute permission.".into());
    }
    if kind == Kind::Directory && [u, g, o].iter().any(|d| d & 1 == 0 && *d != 0) {
        notes.push("On a directory, read or write without execute is of little use: names can be listed, but files inside cannot be opened, created or deleted.".into());
    }
    if o & 2 != 0 && kind != Kind::Link {
        notes.push(match (kind, mode & STICKY != 0) {
            (Kind::Directory, true) => return notes,
            (Kind::Directory, false) if o & 1 == 0 => return notes,
            (Kind::Directory, false) => "Every user of the system can create and delete files in this directory. The sticky bit (1777) would keep them from deleting each other's files.",
            _ => "Others have write permission: every user of the system can change this.",
        }.into());
    }
    notes
}

/// Converts a mode, after an optional change.
pub fn convert(input: &Input) -> Result<Permissions, String> {
    let umask = parse_umask(input.umask)?;
    let parsed = parse_mode(input.mode, umask)?;
    let mut notes = parsed.notes;
    let kind = match (input.file_type.trim().to_ascii_lowercase().as_str(), parsed.kind) {
        ("" | "auto", kind) => kind,
        ("file", Kind::Unknown) => Kind::File,
        ("directory", Kind::Unknown | Kind::Directory) => Kind::Directory,
        ("file", Kind::Directory) | ("directory", _) => {
            return Err(format!("The mode says that this is a {}, but file_type is {}. Set file_type to auto, or change one of them.", parsed.kind.name(), clip(input.file_type.trim())))
        }
        ("file", kind) => kind,
        (other, _) => return Err(format!("file_type is {}. Use auto, file or directory.", quoted(other))),
    };
    let directory = kind == Kind::Directory;
    let start = parsed.bits;
    let mut mode = start;
    let mut change = None;
    let mut umask_used = parsed.umask_used;
    let text = input.change.trim();
    if !text.is_empty() {
        if kind == Kind::Link {
            return Err("chmod follows a symbolic link and changes the file it points to. Enter the mode of that file.".into());
        }
        let actions = parse_change(text, "The change", &mut notes)?;
        let mut steps = Vec::new();
        for a in &actions {
            let next = a.apply(mode, directory, umask.value, mode);
            let effect = match (next & !mode, mode & !next) {
                (0, 0) => "no change".to_string(),
                (added, 0) => format!("adds {}", names(added)),
                (0, removed) => format!("removes {}", names(removed)),
                (added, removed) => format!("adds {}; removes {}", names(added), names(removed)),
            };
            steps.push(Step { action: a.text.clone(), octal: octal_text(next), symbolic: letters(next), effect });
            mode = next;
        }
        notes.extend(pitfalls(&actions, text));
        if let Some(note) = umask_note(&actions, start, directory, umask) {
            umask_used = true;
            notes.push(note);
        }
        let with = |directory, posix_x| apply_all(&actions, start, directory, umask.value, posix_x);
        if kind == Kind::Unknown && with(true, false) != mode {
            notes.push(format!("Calculated for a file. For a directory the result is {} ({}); set file_type to directory.", octal_text(with(true, false)), letters(with(true, false))));
        }
        let kept = mode & !with(false, false) & (SETUID | SETGID);
        if directory && kept != 0 {
            notes.push(format!("GNU chmod keeps {} on a directory unless the change names it. To clear it, use ug-s, or five digits such as {:05o}. Other systems may differ.", names(kept), with(false, false)));
        }
        if with(directory, true) != mode {
            notes.push(format!("X looks for execute bits at its turn in the list, as in GNU chmod. POSIX says that it looks at the starting mode, which would give {}.", octal_text(with(directory, true))));
        }
        change = Some(Changed { from_octal: octal_text(start), from_symbolic: letters(start), steps });
    } else if directory && mode & (SETUID | SETGID) == 0 {
        notes.push(format!("If the directory has setuid or setgid now, GNU chmod {mode:03o} leaves it on. chmod {mode:05o} clears it."));
    }
    if !umask.assumed && !umask_used {
        notes.push("The umask was not used: it only matters for a change without u, g, o or a, such as +w.".into());
    }
    if kind == Kind::Link {
        notes.push("The permissions of a symbolic link itself are not used on Linux. Those of the file it points to count.".into());
    }
    notes.extend(remarks(mode, kind));
    let mut seen = std::collections::HashSet::new();
    notes.retain(|n| seen.insert(n.clone()));
    let octal = octal_text(mode);
    Ok(Permissions {
        octal_four_digits: format!("{mode:04o}"),
        symbolic: letters(mode),
        ls: format!("{}{}", kind.letter(), letters(mode)),
        assignment: assignment(mode),
        command: format!("chmod {octal} {}", if directory { "DIRECTORY" } else { "FILE" }),
        octal,
        file_type: kind.name(),
        change,
        classes: classes(mode),
        bits: BITS.iter().map(|&(bit, name)| Bit { octal: format!("{bit:04o}"), name, set: mode & bit != 0, meaning: meaning(bit, kind) }).collect(),
        notes,
    })
}

/// The bits of a mode as a number, for the tick boxes on the page. None if it cannot be read.
pub fn mode_bits(mode: &str, umask: &str) -> Option<u32> {
    parse_mode(mode, parse_umask(umask).ok()?).ok().map(|m| m.bits)
}

impl Permissions {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let mut out = Vec::new();
        out.push(format!("Octal: {}\nLetters: {}\nIn ls -l: {}", self.octal, self.symbolic, self.ls));
        if self.octal.len() == 3 {
            out[0] = out[0].replacen(&self.octal, &format!("{} (or {})", self.octal, self.octal_four_digits), 1);
        }
        out.push(format!("Command: {}\nSame with letters: chmod {} {}", self.command, self.assignment, self.command.rsplit(' ').next().unwrap_or_default()));
        if let Some(c) = &self.change {
            let steps = c.steps.iter().map(|s| format!("{} gives {} ({}): {}", s.action, s.octal, s.symbolic, s.effect));
            out.push(std::iter::once(format!("Change from {} ({})", c.from_octal, c.from_symbolic)).chain(steps).collect::<Vec<_>>().join("\n"));
        }
        let titles = ["Owner (u)", "Group (g)", "Others (o)"];
        out.push(self.classes.iter().zip(titles).map(|(c, title)| {
            let sum = if c.sum.contains('+') { format!("{} = {}", c.digit, c.sum) } else { c.digit.to_string() };
            format!("{title}: {}, {sum}", c.letters)
        }).collect::<Vec<_>>().join("\n"));
        let set: Vec<String> = self.bits.iter().filter(|b| b.set).map(|b| format!("{} {}: {}", b.octal, b.name, b.meaning)).collect();
        out.push(if set.is_empty() { "No bit is set. Only root can use it.".into() } else { format!("Bits that are set\n{}", set.join("\n")) });
        let unset: Vec<&str> = self.bits.iter().filter(|b| !b.set).map(|b| b.name).collect();
        if !unset.is_empty() && !set.is_empty() {
            out.push(format!("Not set: {}", unset.join(", ")));
        }
        if !self.notes.is_empty() {
            out.push(format!("Notes\n{}", self.notes.iter().map(|n| format!("- {n}")).collect::<Vec<_>>().join("\n")));
        }
        out.join("\n\n")
    }
}
