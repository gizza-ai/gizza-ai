//! Version requirements as Cargo reads them: the Rust crate semver 1.0, VersionReq.
use crate::version::{too_large, valid_identifiers, valid_number, Version};
use crate::{cut, Comparator, Dialect, Op};
use std::cmp::Ordering;

pub const MAX_COMPARATORS: usize = 32;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Exact,
    Above,
    AtLeast,
    Below,
    AtMost,
    Tilde,
    Caret,
}

/// One requirement, with the numbers that were given.
#[derive(Clone, Debug)]
pub struct Requirement {
    pub kind: Kind,
    numbers: Vec<u64>,
    pub version: Version,
    bare: bool,
}

/// An empty list matches any version.
pub fn parse(text: &str) -> Result<Vec<Requirement>, String> {
    let text = text.trim();
    if matches!(text, "*" | "x" | "X") {
        return Ok(Vec::new());
    }
    let pieces: Vec<&str> = text.split(',').map(str::trim).collect();
    let mut out = Vec::new();
    for piece in &pieces {
        out.push(requirement(piece).map_err(|problem| explain(text, piece, pieces.len(), problem))?);
    }
    if out.len() > MAX_COMPARATORS {
        return Err(format!("range: {} comparators, but Cargo accepts at most {MAX_COMPARATORS}", out.len()));
    }
    Ok(out)
}

/// The error is a reason, or empty if only the general advice helps.
fn requirement(text: &str) -> Result<Requirement, String> {
    const OPERATORS: [(&str, Kind); 7] = [(">=", Kind::AtLeast), ("<=", Kind::AtMost), (">", Kind::Above), ("<", Kind::Below), ("=", Kind::Exact), ("~", Kind::Tilde), ("^", Kind::Caret)];
    let found = OPERATORS.iter().find_map(|(op, kind)| text.strip_prefix(op).map(|rest| (*kind, rest.trim_start())));
    let (kind, rest) = found.unwrap_or((Kind::Caret, text));
    let no = || String::new();
    let (rest, build) = rest.split_once('+').map_or((rest, None), |(r, b)| (r, Some(b)));
    let (main, pre) = rest.split_once('-').map_or((rest, None), |(m, p)| (m, Some(p)));
    let parts: Vec<&str> = main.split('.').collect();
    let known = parts.iter().take_while(|p| !matches!(**p, "*" | "x" | "X")).count();
    if parts.len() > 3 || known == 0 || parts[known..].iter().any(|p| !matches!(*p, "*" | "x" | "X")) || parts[..known].iter().any(|p| !valid_number(p)) {
        return Err(no());
    }
    let suffix = pre.is_some() || build.is_some();
    if suffix && known < 3 || pre.is_some_and(|p| !valid_identifiers(p, false)) || build.is_some_and(|b| !valid_identifiers(b, true)) {
        return Err(no());
    }
    let mut numbers = Vec::new();
    for part in &parts[..known] {
        // u64::MAX itself is left out, so that the end of every range can be written.
        numbers.push(part.parse().ok().filter(|n| *n <= Dialect::Cargo.max_number()).ok_or_else(|| too_large(Dialect::Cargo))?);
    }
    let get = |i: usize| numbers.get(i).copied().unwrap_or(0);
    let version = Version::with_pre([get(0), get(1), get(2)], pre.unwrap_or(""), Dialect::Cargo);
    let bare = found.is_none();
    // Without an operator, 1.2.* is not ^1.2.
    let kind = if bare && known < parts.len() { Kind::Exact } else { kind };
    Ok(Requirement { kind, numbers, version, bare })
}

impl Requirement {
    /// The same decisions as src/eval.rs of the crate.
    pub fn matches(&self, version: &Version) -> bool {
        match self.kind {
            Kind::Exact => self.same(version),
            Kind::Above => self.order(version) == Ordering::Greater,
            Kind::AtLeast => self.same(version) || self.order(version) == Ordering::Greater,
            Kind::Below => self.order(version) == Ordering::Less,
            Kind::AtMost => self.same(version) || self.order(version) == Ordering::Less,
            Kind::Tilde if self.numbers.len() < 3 => self.same(version),
            Kind::Tilde => version.numbers[..2] == self.numbers[..2] && *version >= self.version,
            Kind::Caret => {
                let keep = self.caret_keep();
                let full = self.numbers.len() == 3;
                version.numbers[..keep] == self.numbers[..keep]
                    && if full { *version >= self.version } else { version.numbers[..self.numbers.len()] >= self.numbers[..] }
            }
        }
    }

    /// Equal in every number that was given. A prerelease only equals itself.
    fn same(&self, version: &Version) -> bool {
        version.numbers[..self.numbers.len()] == self.numbers[..] && version.pre == self.version.pre
    }

    fn order(&self, version: &Version) -> Ordering {
        if self.numbers.len() == 3 {
            version.cmp(&self.version)
        } else {
            version.numbers[..self.numbers.len()].cmp(&self.numbers[..])
        }
    }

    /// How many numbers a caret keeps: up to the first that is not 0.
    fn caret_keep(&self) -> usize {
        let zeros = self.numbers.iter().take_while(|n| **n == 0).count();
        (zeros + 1).min(self.numbers.len())
    }

    /// The same requirement as plain comparators.
    pub fn comparators(&self) -> Vec<Comparator> {
        let known = self.numbers.len();
        let full = known == 3;
        let after = |keep: usize| {
            let mut numbers = [0; 3];
            numbers[..keep].copy_from_slice(&self.numbers[..keep]);
            numbers[keep - 1] += 1;
            numbers
        };
        let from = Comparator { op: Op::AtLeast, version: self.version.clone() };
        let below = |numbers| Comparator { op: Op::Below, version: Version::first_prerelease(numbers) };
        let as_written = |op| vec![Comparator { op, version: self.version.clone() }];
        match self.kind {
            Kind::Exact if full => as_written(Op::Exactly),
            Kind::Above if full => as_written(Op::Above),
            Kind::Below if full => as_written(Op::Below),
            Kind::AtMost if full => as_written(Op::AtMost),
            Kind::AtLeast => vec![from],
            Kind::Above => vec![Comparator { op: Op::AtLeast, version: Version::release(after(known)) }],
            Kind::Below => vec![below(self.version.numbers)],
            Kind::AtMost => vec![below(after(known))],
            Kind::Exact => vec![from, below(after(known))],
            Kind::Tilde => vec![from, below(after(known.min(2)))],
            Kind::Caret => vec![from, below(after(self.caret_keep()))],
        }
    }

    pub fn note(&self, text: &str) -> Option<String> {
        let short = self.numbers.iter().map(u64::to_string).collect::<Vec<_>>().join(".");
        match self.kind {
            Kind::Caret if self.bare => Some(format!("{} without an operator means ^{} in Cargo. In npm it means {}.", cut(text), cut(text), if self.numbers.len() == 3 { "exactly that version".to_string() } else { format!("{short}.x") })),
            Kind::Above if self.numbers.len() < 3 => Some(format!(">{short} starts at {}, because {short} stands for every {short}.x.", self.comparators()[0].version)),
            Kind::AtMost if self.numbers.len() < 3 => Some(format!("<={short} includes every {short}.x.")),
            _ => None,
        }
    }
}

fn explain(raw: &str, piece: &str, pieces: usize, problem: String) -> String {
    let body = piece.trim_start_matches(['^', '~', '<', '>', '=', 'v', 'V', ' ']);
    let main = body.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<&str> = main.split('.').collect();
    let digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    let advice = if !problem.is_empty() {
        problem
    } else if raw.contains("||") {
        "Cargo has no || (OR); a requirement is one list joined by commas (AND). Check each alternative separately, or choose the npm dialect".to_string()
    } else if raw.contains(" - ") {
        "Cargo has no hyphen ranges; write >=1.2.3, <=2.3.4 or choose the npm dialect".to_string()
    } else if raw.is_empty() {
        "the requirement is empty; write * for any version".to_string()
    } else if piece.is_empty() {
        "there is a comma without a comparator next to it".to_string()
    } else if raw.contains('"') || raw.contains('{') || raw.contains('@') || raw.contains('/') || raw.contains(':') {
        "enter only the requirement, such as 1.2.3, without a package name or quotes".to_string()
    } else if matches!(piece, "*" | "x" | "X") && pieces > 1 {
        "* must be the only comparator in Cargo".to_string()
    } else if piece.starts_with("==") || piece.starts_with("~>") || piece.starts_with("~=") || piece.contains('!') {
        "Cargo has only the operators ^, ~, =, <, <=, > and >=".to_string()
    } else if body.split_whitespace().count() > 1 || body.contains(['<', '>', '=', '^', '~', '&', '|']) {
        "put a comma between comparators, such as >=1.2.0, <2.0.0".to_string()
    } else if piece.trim_start_matches(['^', '~', '<', '>', '=', ' ']).starts_with(['v', 'V']) {
        format!("Cargo does not accept a v in front of a version; write {}", cut(body))
    } else if body.is_empty() {
        "an operator needs a version after it, such as >=1.2.3".to_string()
    } else if parts.len() > 3 && parts.iter().all(|p| digits(p)) {
        format!("a version has three numbers, not {}", parts.len())
    } else if parts.iter().any(|p| digits(p) && !valid_number(p)) {
        "numbers cannot have leading zeros".to_string()
    } else if parts.len() < 3 && parts.iter().all(|p| digits(p)) && body.len() > main.len() {
        format!("a prerelease or build needs all three numbers, such as {}{}", cut(main), ".0".repeat(3 - parts.len()))
    } else if parts.iter().any(|p| matches!(*p, "*" | "x" | "X")) {
        "a wildcard must come last, as in 1.* or 1.2.*".to_string()
    } else {
        "expected requirements such as 1.2.3, ^1.2, ~1.2.3, 1.2.* or >=1.2.0, <2.0.0".to_string()
    };
    format!("range: \"{}\" is not valid in a Cargo version requirement: {advice}", cut(piece))
}
