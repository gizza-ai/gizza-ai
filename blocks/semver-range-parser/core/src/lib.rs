//! Reads a semantic version range of npm or Cargo, shows the comparators it stands for, and
//! tests versions against it.
mod cargo;
mod npm;
mod report;
mod version;

#[cfg(test)]
mod tests;

use serde::Serialize;
use version::{parse_version, Ident, Version};

/// Characters in a range.
pub const MAX_RANGE: usize = 2000;
pub const MAX_VERSIONS: usize = 2000;
/// Characters in the list of versions.
pub const MAX_LIST: usize = 200_000;
pub const DIALECTS: [&str; 2] = ["npm", "cargo"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dialect {
    Npm,
    Cargo,
}

impl Dialect {
    pub fn name(self) -> &'static str {
        match self {
            Dialect::Npm => "npm",
            Dialect::Cargo => "Cargo",
        }
    }

    pub fn max_number(self) -> u64 {
        match self {
            Dialect::Npm => version::NPM_MAX_NUMBER,
            Dialect::Cargo => u64::MAX - 1,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Op {
    Exactly,
    Above,
    AtLeast,
    Below,
    AtMost,
}

#[derive(Clone, Debug)]
pub(crate) struct Comparator {
    op: Op,
    version: Version,
}

impl Comparator {
    fn matches(&self, version: &Version) -> bool {
        match self.op {
            Op::Exactly => *version == self.version,
            Op::Above => *version > self.version,
            Op::AtLeast => *version >= self.version,
            Op::Below => *version < self.version,
            Op::AtMost => *version <= self.version,
        }
    }

    fn is_lower(&self) -> bool {
        matches!(self.op, Op::Exactly | Op::Above | Op::AtLeast)
    }

    fn is_upper(&self) -> bool {
        matches!(self.op, Op::Exactly | Op::Below | Op::AtMost)
    }
}

impl std::fmt::Display for Comparator {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let op = match self.op {
            Op::Exactly => "",
            Op::Above => ">",
            Op::AtLeast => ">=",
            Op::Below => "<",
            Op::AtMost => "<=",
        };
        write!(f, "{op}{}", self.version)
    }
}

/// Comparators that must all match (AND).
struct Set {
    text: String,
    comparators: Vec<Comparator>,
    /// Cargo only: decides instead of the comparators, which differ for some prereleases.
    requirements: Vec<cargo::Requirement>,
    dialect: Dialect,
    include_prerelease: bool,
}

impl Set {
    fn bounds_match(&self, version: &Version) -> bool {
        match self.dialect {
            Dialect::Npm => self.comparators.iter().all(|c| c.matches(version)),
            Dialect::Cargo => self.requirements.iter().all(|r| r.matches(version)),
        }
    }

    /// Does a comparator name a prerelease of the same three numbers?
    fn allows_prerelease(&self, version: &Version) -> bool {
        self.include_prerelease || self.named().any(|v| v.numbers == version.numbers)
    }

    /// The versions in the set that have a prerelease.
    fn named(&self) -> impl Iterator<Item = &Version> {
        let npm = self.comparators.iter().map(|c| &c.version).filter(|_| self.dialect == Dialect::Npm);
        npm.chain(self.requirements.iter().map(|r| &r.version)).filter(|v| v.is_prerelease())
    }

    fn matches(&self, version: &Version) -> bool {
        (!version.is_prerelease() || self.allows_prerelease(version)) && self.bounds_match(version)
    }

    /// Every version that could be the lowest match: the ends of the comparators, and what
    /// comes directly after them.
    fn lowest(&self) -> (Option<Version>, Vec<[u64; 3]>) {
        let mut all = vec![Version::release([0; 3])];
        if self.include_prerelease {
            all.push(Version::first_prerelease([0; 3]));
        }
        for c in &self.comparators {
            let numbers = c.version.numbers;
            all.extend([c.version.clone(), Version::release(numbers), c.version.next_prerelease()]);
            if let Some(next) = c.version.next_numbers(self.dialect) {
                all.push(Version::release(next));
                if self.include_prerelease {
                    all.push(Version::first_prerelease(next));
                }
            }
        }
        all.extend(self.named().map(|v| Version::first_prerelease(v.numbers)));
        all.retain(|v| self.matches(v));
        let mut prereleases: Vec<[u64; 3]> = all.iter().filter(|v| v.is_prerelease()).map(|v| v.numbers).collect();
        prereleases.sort_unstable();
        prereleases.dedup();
        (all.into_iter().min(), prereleases)
    }

    fn strictest_lower(&self) -> Option<&Comparator> {
        let strict = |c: &&Comparator| (c.version.clone(), c.op == Op::Above);
        self.comparators.iter().filter(|c| c.is_lower()).max_by_key(strict)
    }

    fn strictest_upper(&self) -> Option<&Comparator> {
        let loose = |c: &&Comparator| (c.version.clone(), c.op != Op::Below);
        self.comparators.iter().filter(|c| c.is_upper()).min_by_key(loose)
    }

    fn normalized(&self) -> String {
        if self.comparators.is_empty() {
            return "*".to_string();
        }
        let one = |c: &Comparator| match self.dialect {
            // Without an operator it would mean ^ in Cargo.
            Dialect::Cargo if c.op == Op::Exactly => format!("={c}"),
            _ => c.to_string(),
        };
        let separator = if self.dialect == Dialect::Cargo { ", " } else { " " };
        self.comparators.iter().map(one).collect::<Vec<_>>().join(separator)
    }
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct SetInfo {
    /// The part of the range as written.
    pub text: String,
    pub comparators: String,
    pub in_words: String,
    pub can_match: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Tested {
    pub version: String,
    pub satisfies: bool,
    /// The first set that matches, counted from 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Invalid {
    pub version: String,
    pub reason: String,
}

#[derive(Serialize, Debug, Clone)]
pub struct Analysis {
    pub summary: String,
    pub dialect: &'static str,
    pub range: String,
    pub normalized: String,
    pub include_prerelease: bool,
    pub sets: Vec<SetInfo>,
    pub can_match: bool,
    pub lowest_possible: Option<String>,
    pub upper_limit: Option<String>,
    pub satisfying_count: usize,
    pub highest_satisfying: Option<String>,
    pub lowest_satisfying: Option<String>,
    /// Lowest first.
    pub versions: Vec<Tested>,
    pub invalid_versions: Vec<Invalid>,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Analysis {
    pub fn report(&self) -> &str {
        &self.report
    }
}

pub struct Input<'a> {
    pub range: &'a str,
    pub versions: &'a str,
    pub dialect: &'a str,
    pub include_prerelease: bool,
}

/// At most 60 characters, for messages.
pub(crate) fn cut(text: &str) -> String {
    match text.char_indices().nth(60) {
        Some((end, _)) => format!("{}...", &text[..end]),
        None => text.to_string(),
    }
}

fn dialect(text: &str) -> Result<Dialect, String> {
    match text.trim().to_lowercase().as_str() {
        "" | "npm" => Ok(Dialect::Npm),
        "cargo" => Ok(Dialect::Cargo),
        _ => Err(format!(
            "dialect: \"{}\" is not available. Use one of: {}. Python (PEP 440), Composer, Ruby and Maven ranges follow other rules, and no tool here reads them",
            cut(text.trim()),
            DIALECTS.join(", ")
        )),
    }
}

/// Removes the quotes around a range that was copied from package.json or Cargo.toml.
fn unquote(text: &str) -> &str {
    let text = text.trim_matches(npm::is_space);
    let inner = text.strip_suffix(',').unwrap_or(text);
    ['"', '\'', '`'].iter().find_map(|q| inner.strip_prefix(*q)?.strip_suffix(*q)).map_or(text, |t| t.trim_matches(npm::is_space))
}

fn sets(text: &str, dialect: Dialect, pre: bool, notes: &mut Vec<String>) -> Result<Vec<Set>, String> {
    let set = |text: String, comparators, requirements| Set { text, comparators, requirements, dialect, include_prerelease: pre };
    if dialect == Dialect::Cargo {
        let requirements = cargo::parse(text)?;
        for (requirement, piece) in requirements.iter().zip(text.split(',')) {
            if let Some(note) = requirement.note(piece.trim()).filter(|n| !notes.contains(n)) {
                notes.push(note);
            }
        }
        let mut comparators: Vec<Comparator> = Vec::new();
        for c in requirements.iter().flat_map(cargo::Requirement::comparators) {
            if comparators.iter().all(|other| other.op != c.op || other.version != c.version) {
                comparators.push(c);
            }
        }
        // Like npm, leave out what every version fulfils.
        let all = |c: &Comparator| c.op == Op::AtLeast && !c.version.is_prerelease() && c.version.numbers == [0; 3];
        if comparators.len() > 1 {
            comparators.retain(|c| !all(c));
        }
        if text.contains('+') {
            notes.push("Build metadata (after +) is ignored in a requirement: Cargo compares only what comes before it.".to_string());
        }
        return Ok(vec![set(text.to_string(), comparators, requirements)]);
    }
    let parsed = npm::parse(text, pre)?;
    if text.is_empty() {
        notes.push("An empty range means any version in npm, the same as *.".to_string());
    } else if text.split("||").any(|p| p.trim_matches(npm::is_space).is_empty()) {
        notes.push("There is nothing on one side of a ||. npm reads the empty part as *, so the range matches any version. Remove the extra || if that was not meant.".to_string());
    } else if parsed.only_any {
        notes.push("One part of the range is *, so npm reduces the whole range to * and ignores the other parts.".to_string());
    }
    if text.contains("~>") {
        notes.push("npm reads ~> as ~. Ruby differs for two numbers: there ~> 1.2 means >=1.2 and <2.0.".to_string());
    }
    if text.contains("~=") {
        notes.push("npm reads ~= as ~. Python differs for two numbers: there ~=1.4 means >=1.4 and <2.".to_string());
    }
    if text.contains('+') {
        notes.push("Build metadata (after +) is ignored in a range: npm compares only what comes before it.".to_string());
    }
    for term in parsed.parts.iter().flat_map(|p| &p.terms) {
        npm::term_notes(term, notes);
    }
    for part in parsed.dropped.iter().take(3) {
        notes.push(format!("The part {} can match nothing, so npm leaves it out.", cut(part)));
    }
    Ok(parsed.parts.into_iter().map(|p| set(p.text, p.comparators, Vec::new())).collect())
}

struct Listed {
    text: String,
    version: Version,
}

fn read_list(text: &str, dialect: Dialect) -> Result<(Vec<Listed>, Vec<Invalid>), String> {
    if text.chars().count() > MAX_LIST {
        return Err(format!("versions: the list is longer than {MAX_LIST} characters. Test it in parts"));
    }
    let quotes = |c: char| matches!(c, '"' | '\'' | '`' | '[' | ']');
    let words = text.split(|c: char| npm::is_space(c) || matches!(c, ',' | ';')).map(|w| w.trim_matches(quotes)).filter(|w| !w.is_empty());
    let words: Vec<&str> = words.take(MAX_VERSIONS + 1).collect();
    if words.len() > MAX_VERSIONS {
        return Err(format!("versions: there are more than {MAX_VERSIONS} versions. Test them in parts"));
    }
    let (mut listed, mut invalid) = (Vec::new(), Vec::new());
    for word in words {
        match parse_version(word, dialect) {
            Ok(version) => listed.push(Listed { text: word.to_string(), version }),
            Err(reason) => invalid.push(Invalid { version: cut(word), reason }),
        }
    }
    // Equal versions keep the order in which they were given.
    listed.sort_by(|a, b| a.version.cmp(&b.version));
    Ok((listed, invalid))
}

/// Why no set matches. `live` are the sets that can match something.
fn why_not(version: &Version, live: &[(usize, &Set)], many: bool) -> (String, bool) {
    let name = |i: usize| if many { format!(" (set {})", i + 1) } else { String::new() };
    let pre = version.is_prerelease();
    if live.is_empty() {
        return ("this range can match nothing".to_string(), false);
    }
    if pre && live.iter().any(|(_, s)| s.bounds_match(version) && !s.allows_prerelease(version)) {
        let [a, b, c] = version.numbers;
        return (format!("a prerelease, and no comparator names a prerelease of {a}.{b}.{c}"), true);
    }
    let fails = |s: &Set| s.comparators.iter().any(|c| !c.matches(version));
    let low = live.iter().filter_map(|(i, s)| Some((*i, s.strictest_lower().filter(|c| !c.matches(version) && *version <= c.version)?)));
    let high = live.iter().filter_map(|(i, s)| Some((*i, s.strictest_upper().filter(|c| !c.matches(version) && *version >= c.version)?)));
    let too_low = low.min_by(|a, b| a.1.version.cmp(&b.1.version)).map(|(i, c)| format!("too low for {c}{}", name(i)));
    let too_high = high.max_by(|a, b| a.1.version.cmp(&b.1.version)).map(|(i, c)| format!("too high for {c}{}", name(i)));
    if live.iter().all(|(_, s)| fails(s)) || !pre {
        let both: Vec<String> = [too_high, too_low].into_iter().flatten().collect();
        return (both.join(" and "), false);
    }
    ("a prerelease, and a comparator without all three numbers, such as 1.2.* or ~1.2, never matches one in Cargo".to_string(), false)
}

/// Keeps the first note of each kind: a long range could repeat one hundreds of times.
fn first_of_each_kind(notes: &mut Vec<String>) {
    const KINDS: [&str; 6] = [" without an operator means ", " starts at ", " includes every ", "npm drops the * in ", "npm ignores what follows the x", " is one version with the prerelease "];
    let mut seen = [false; KINDS.len()];
    notes.retain(|note| match KINDS.iter().position(|kind| note.contains(kind)) {
        Some(i) => !std::mem::replace(&mut seen[i], true),
        None => true,
    });
}

pub fn analyze(input: &Input) -> Result<Analysis, String> {
    let dialect = dialect(input.dialect)?;
    let pre = input.include_prerelease;
    if pre && dialect == Dialect::Cargo {
        return Err("include_prerelease: only npm has this option. Turn it off for cargo; to allow prereleases there, name one in the requirement, such as >=1.2.3-0".to_string());
    }
    if input.range.chars().count() > MAX_RANGE {
        return Err(format!("range: longer than {MAX_RANGE} characters. Test its parts separately"));
    }
    let range = unquote(input.range);
    let mut notes = Vec::new();
    let sets = sets(range, dialect, pre, &mut notes)?;
    first_of_each_kind(&mut notes);
    let (listed, invalid_versions) = read_list(input.versions, dialect)?;

    let mut info = Vec::new();
    let mut live = Vec::new();
    let mut lowest: Option<Version> = None;
    for (i, set) in sets.iter().enumerate() {
        let (low, prereleases) = set.lowest();
        info.push(SetInfo {
            text: if set.text.is_empty() { "(empty)".to_string() } else { set.text.clone() },
            comparators: set.normalized(),
            in_words: report::in_words(set, low.is_some(), &prereleases),
            can_match: low.is_some(),
        });
        if let Some(low) = low {
            live.push((i, set));
            lowest = Some(lowest.map_or(low.clone(), |l| l.min(low)));
        }
    }
    let uppers: Option<Vec<&Comparator>> = live.iter().map(|(_, s)| s.strictest_upper()).collect();
    let highest = uppers.and_then(|all| all.into_iter().max_by_key(|c| (c.version.clone(), c.op != Op::Below)));
    let upper_limit = highest.map(|c| match c.op {
        Op::Exactly => format!("<={c}"),
        _ => c.to_string(),
    });
    if live.len() < sets.len() {
        let dead = info.iter().find(|i| !i.can_match).map(|i| cut(&i.text)).unwrap_or_default();
        let and = if dialect == Dialect::Npm { "a space" } else { "a comma" };
        let or = if dialect == Dialect::Npm { " Write || if you meant OR." } else { "" };
        notes.push(if dead.contains([' ', ',']) {
            format!("No version can match {dead}. {} means AND: one version must pass every comparator.{or}", report::capital(and))
        } else {
            format!("No version can match {dead}.")
        });
    }

    let many = sets.len() > 1;
    let mut explained = false;
    let mut tested = Vec::new();
    for item in &listed {
        let set = live.iter().find(|(_, s)| s.matches(&item.version)).map(|(i, _)| i + 1);
        let reason = set.is_none().then(|| {
            let (reason, prerelease) = why_not(&item.version, &live, many);
            explained |= prerelease;
            reason
        });
        tested.push(Tested { version: item.text.clone(), satisfies: set.is_some(), set, reason });
    }
    if explained {
        notes.push(match dialect {
            Dialect::Npm => "npm accepts a prerelease only if a comparator in the same set has the same three numbers and a prerelease: >1.2.3-alpha.3 accepts 1.2.3-alpha.7, but not 3.4.5-alpha.9. Turn on include_prerelease to compare prereleases like other versions.",
            Dialect::Cargo => "Cargo accepts a prerelease only if a comparator has the same three numbers and a prerelease: >=1.2.3-alpha.3 accepts 1.2.3-alpha.7, but not 3.4.5-alpha.9.",
        }.to_string());
    }
    let named = sets.iter().flat_map(|s| s.comparators.iter().map(|c| &c.version));
    if named.chain(listed.iter().map(|l| &l.version)).any(|v| v.pre.iter().any(Ident::is_rounded)) {
        notes.push("npm compares prerelease numbers above 9007199254740991 as rounded numbers, so some that differ count as equal.".to_string());
    }
    let matching: Vec<usize> = (0..listed.len()).filter(|i| tested[*i].satisfies).collect();
    // Like npm's maxSatisfying: of equal versions, the first that was given.
    let highest = matching.last().map(|last| matching.iter().copied().find(|i| listed[*i].version == listed[*last].version).unwrap_or(*last));
    if let Some(i) = highest {
        let same: Vec<String> = matching.iter().filter(|j| listed[**j].version == listed[i].version).map(|j| cut(&listed[*j].text)).collect();
        if same.iter().any(|s| *s != same[0]) {
            notes.push(format!("{} have the same precedence, because build metadata (after +) and a v in front do not count. The first one given is shown as the highest.", report::join(&same)));
        }
    }
    let mut analysis = Analysis {
        summary: String::new(),
        dialect: DIALECTS[usize::from(dialect == Dialect::Cargo)],
        range: range.to_string(),
        normalized: sets.iter().map(Set::normalized).collect::<Vec<_>>().join("||"),
        include_prerelease: pre,
        sets: info,
        can_match: !live.is_empty(),
        lowest_possible: lowest.map(|v| v.to_string()),
        upper_limit,
        satisfying_count: matching.len(),
        highest_satisfying: highest.map(|i| listed[i].text.clone()),
        lowest_satisfying: matching.first().map(|i| listed[*i].text.clone()),
        versions: tested,
        invalid_versions,
        notes,
        report: String::new(),
    };
    analysis.summary = report::summary(&analysis);
    analysis.report = report::full(&analysis);
    Ok(analysis)
}
