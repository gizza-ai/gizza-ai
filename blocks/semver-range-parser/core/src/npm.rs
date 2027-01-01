//! Ranges as npm's own library reads them: node-semver 7.8, strict mode. The steps and their
//! order follow classes/range.js, because odd input depends on them.
use crate::version::{parse_version, valid_identifiers, valid_number, NPM_MAX_VERSION};
use crate::{cut, Comparator, Dialect, Op};

/// What matches nothing at all.
const NOTHING: &str = "<0.0.0-0";

/// One part between the ||.
pub struct Part {
    pub text: String,
    /// Empty: any version.
    pub comparators: Vec<Comparator>,
    /// The terms as written, with the spaces after operators removed.
    pub terms: Vec<String>,
}

impl Part {
    pub fn is_any(&self) -> bool {
        self.comparators.is_empty()
    }

    fn is_nothing(&self) -> bool {
        self.comparators.first().is_some_and(|c| c.to_string() == NOTHING)
    }
}

pub struct Parsed {
    /// The parts that count, as in the `set` of node-semver.
    pub parts: Vec<Part>,
    /// Parts that can match nothing and were left out.
    pub dropped: Vec<String>,
    /// One part is *, so node-semver forgets all others.
    pub only_any: bool,
}

/// What \s matches in JavaScript.
pub fn is_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

pub fn parse(range: &str, include_prerelease: bool) -> Result<Parsed, String> {
    let raw = range.split(is_space).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
    let mut parts = Vec::new();
    for text in raw.split("||") {
        parts.push(parse_part(text.trim_matches(is_space), include_prerelease).map_err(|term| explain(&raw, &term))?);
    }
    let (mut dropped, mut only_any) = (Vec::new(), false);
    if parts.len() > 1 {
        if parts.iter().all(Part::is_nothing) {
            parts.truncate(1);
        } else {
            dropped = parts.iter().filter(|p| p.is_nothing()).map(|p| p.text.clone()).collect();
            parts.retain(|p| !p.is_nothing());
            if parts.len() > 1 {
                if let Some(i) = parts.iter().position(Part::is_any) {
                    only_any = true;
                    parts = vec![parts.swap_remove(i)];
                }
            }
        }
    }
    Ok(Parsed { parts, dropped, only_any })
}

/// The error is the term that is not valid.
fn parse_part(text: &str, pre: bool) -> Result<Part, String> {
    let stripped = strip_build(text);
    let range = hyphen_range(&stripped, pre).unwrap_or(stripped);
    let range = trim_after_operators(&range);
    let range = trim_after(&range, &["~>", "~"], "~");
    let range = trim_after(&range, &["^"], "^");

    let terms: Vec<String> = range.split(' ').filter(|t| !t.is_empty()).map(str::to_string).collect();
    let mut comparators: Vec<Comparator> = Vec::new();
    let any = if pre { ">=0.0.0-0" } else { ">=0.0.0" };
    for term in &terms {
        let long = term.len() > NPM_MAX_VERSION + 3;
        let expanded = if long { return Err(term.clone()) } else { expand(term, pre) };
        for one in expanded.split(' ').filter(|one| !one.is_empty() && *one != any) {
            let comparator = comparator(one).ok_or_else(|| term.clone())?;
            if comparators.iter().all(|c| c.to_string() != comparator.to_string()) {
                comparators.push(comparator);
            }
        }
    }
    if let Some(i) = comparators.iter().position(|c| c.to_string() == NOTHING) {
        comparators = vec![comparators.swap_remove(i)];
    }
    Ok(Part { text: text.to_string(), comparators, terms })
}

/// Removes every +build.
fn strip_build(text: &str) -> String {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '-';
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('+') {
        out.push_str(before);
        let mut tail = after.trim_start_matches(word);
        if tail.len() == after.len() {
            out.push('+');
        } else {
            while let Some(next) = tail.strip_prefix('.').filter(|n| n.starts_with(word)) {
                tail = next.trim_start_matches(word);
            }
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}

/// A version in which numbers can be missing or an x: XRANGEPLAIN.
pub struct Partial<'a> {
    ids: [&'a str; 3],
    pub pre: &'a str,
}

fn is_x(id: &str) -> bool {
    matches!(id, "" | "x" | "X" | "*")
}

impl<'a> Partial<'a> {
    pub fn parse(text: &'a str) -> Option<Partial<'a>> {
        let text = text.trim_start_matches(|c| c == 'v' || c == '=' || is_space(c));
        let (main, pre) = text.split_once('-').map_or((text, None), |(m, p)| (m, Some(p)));
        let mut ids = [""; 3];
        for (i, id) in main.split('.').enumerate() {
            if id.is_empty() || !(valid_number(id) || is_x(id)) {
                return None;
            }
            *ids.get_mut(i)? = id;
        }
        if pre.is_some_and(|p| ids[2].is_empty() || !valid_identifiers(p, false)) {
            return None;
        }
        Some(Partial { ids, pre: pre.unwrap_or("") })
    }

    /// How many numbers come before the first x or the end.
    pub fn known(&self) -> usize {
        self.ids.iter().take_while(|id| !is_x(id)).count()
    }

    /// What is written after an x and has no effect.
    pub fn ignored(&self) -> bool {
        let known = self.known();
        known < 3 && (self.ids[known..].iter().any(|id| !is_x(id)) || !self.pre.is_empty())
    }

    pub fn has_x(&self) -> bool {
        self.ids.iter().any(|id| !id.is_empty() && is_x(id))
    }

    /// The known numbers followed by zeros.
    fn floor(&self) -> String {
        let known = self.known();
        (0..3).map(|i| if i < known { self.ids[i] } else { "0" }).collect::<Vec<_>>().join(".")
    }

    /// The first version after all that share the first `keep` numbers.
    fn after(&self, keep: usize) -> String {
        let number = |i: usize| match i + 1 {
            n if n < keep => self.ids[i].to_string(),
            n if n == keep => self.ids[i].parse::<u64>().unwrap_or(u64::MAX).saturating_add(1).to_string(),
            _ => "0".to_string(),
        };
        (0..3).map(number).collect::<Vec<_>>().join(".")
    }
}

/// `1.2.3 - 2.3` is >=1.2.3 <2.4.0-0.
fn hyphen_range(text: &str, pre: bool) -> Option<String> {
    let (from_text, to_text) = text.split_once(" - ")?;
    let (from, to) = (Partial::parse(from_text)?, Partial::parse(to_text)?);
    let z = if pre { "-0" } else { "" };
    let low = match from.known() {
        0 => String::new(),
        3 if !from.pre.is_empty() => format!(">={from_text}"),
        3 => format!(">={from_text}{z}"),
        _ => format!(">={}{z}", from.floor()),
    };
    let high = match to.known() {
        0 => String::new(),
        3 if !to.pre.is_empty() => format!("<={}-{}", to.floor(), to.pre),
        3 if pre => format!("<{}-0", to.after(3)),
        3 => format!("<={to_text}"),
        known => format!("<{}-0", to.after(known)),
    };
    Some(format!("{low} {high}").trim().to_string())
}

/// `> 1.2.3` is >1.2.3: internal/trim-comparator-whitespace.js.
fn trim_after_operators(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    let prefix = |ch: char| ch == 'v' || ch == '=' || is_space(ch);
    let start = |ch: char| ch.is_ascii_digit() || matches!(ch, 'x' | 'X' | '*');
    let mut remove = vec![false; c.len()];
    let mut i = 0;
    while i < c.len() {
        let from = i;
        if matches!(c[i], '<' | '>') {
            i += 1;
        } else if !prefix(c[i]) && !start(c[i]) {
            i += 1;
            continue;
        }
        while prefix(at(i)) {
            i += 1;
        }
        if !start(at(i)) {
            continue;
        }
        let mut space = from + usize::from(is_space(c[from]));
        space += usize::from(matches!(at(space), '<' | '>'));
        space += usize::from(at(space) == '=');
        if is_space(at(space)) {
            remove[space] = true;
        }
        // The rest of a version has no spaces and nothing that could start an operator.
        while i < c.len() && (c[i].is_ascii_alphanumeric() || matches!(c[i], '.' | '-' | '+' | '*')) {
            i += 1;
        }
    }
    c.iter().zip(&remove).filter(|(_, r)| !**r).map(|(ch, _)| ch).collect()
}

/// `~ 1.2` is ~1.2, and `^ 1.2` is ^1.2.
fn trim_after(text: &str, operators: &[&str], replacement: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    'text: while let Some(c) = rest.chars().next() {
        for operator in operators {
            if let Some(after) = rest.strip_prefix(operator).filter(|a| a.starts_with(is_space)) {
                out.push_str(replacement);
                rest = after.trim_start_matches(is_space);
                continue 'text;
            }
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// One term as comparators: ^1.2.3 is ">=1.2.3 <2.0.0-0". Terms that are not valid come back
/// in a form that is not a comparator.
fn expand(term: &str, pre: bool) -> String {
    let z = if pre { "-0" } else { "" };
    if let Some(p) = term.strip_prefix('^').and_then(Partial::parse) {
        let known = p.known();
        let zeros = p.ids.iter().take_while(|id| **id == "0").count();
        return match known {
            0 => String::new(),
            _ => span(&p, (zeros + 1).min(known), z),
        };
    }
    if let Some(p) = term.strip_prefix("~>").or_else(|| term.strip_prefix('~')).and_then(Partial::parse) {
        return match p.known() {
            0 => String::new(),
            known => span(&p, known.min(2), z),
        };
    }
    let (operator, rest) = split_operator(term);
    let partial = Partial::parse(rest).filter(|p| {
        let skips = |a: &str, b: &str| is_x(a) && !is_x(b);
        !skips(p.ids[0], p.ids[1]) && !skips(p.ids[1], p.ids[2])
    });
    if let Some(p) = partial {
        let known = p.known();
        match (known, operator) {
            (3, _) => {}
            (0, "<" | ">") => return NOTHING.to_string(),
            (0, _) => return String::new(),
            (_, "" | "=") => return span(&p, known, z),
            (_, ">") => return format!(">={}{z}", p.after(known)),
            (_, ">=") => return format!(">={}{z}", p.floor()),
            (_, "<") => return format!("<{}-0", p.floor()),
            _ => return format!("<{}-0", p.after(known)),
        }
    }
    drop_star(term)
}

/// From this version up to the next one that differs in the first `keep` numbers.
fn span(p: &Partial, keep: usize, z: &str) -> String {
    let low = match p.known() {
        3 if !p.pre.is_empty() => format!("{}-{}", p.floor(), p.pre),
        3 => p.floor(),
        _ => format!("{}{z}", p.floor()),
    };
    format!(">={low} <{}-0", p.after(keep))
}

fn split_operator(term: &str) -> (&str, &str) {
    let operator = [">=", "<=", ">", "<", "="].into_iter().find(|op| term.starts_with(op)).unwrap_or("");
    (operator, &term[operator.len()..])
}

/// node-semver removes the first * of a term that it could not read: 1.2.3* is 1.2.3.
fn drop_star(term: &str) -> String {
    let Some((before, after)) = term.split_once('*') else { return term.to_string() };
    let before = before.strip_suffix('=').unwrap_or(before);
    let before = before.strip_suffix(['<', '>']).unwrap_or(before);
    format!("{before}{after}")
}

fn comparator(text: &str) -> Option<Comparator> {
    let (operator, rest) = split_operator(text);
    let op = match operator {
        ">=" => Op::AtLeast,
        "<=" => Op::AtMost,
        ">" => Op::Above,
        "<" => Op::Below,
        _ => Op::Exactly,
    };
    Some(Comparator { op, version: parse_version(rest, Dialect::Npm).ok()? })
}

/// Was this term accepted only because its * was removed?
pub fn has_stray_star(term: &str) -> bool {
    let body = term.trim_start_matches(['^', '~', '<', '>']);
    term.contains('*') && Partial::parse(body).is_none()
}

/// Notes on terms that are easy to read wrongly.
pub fn term_notes(term: &str, notes: &mut Vec<String>) {
    let mut add = |note: String| {
        if !notes.contains(&note) {
            notes.push(note);
        }
    };
    if has_stray_star(term) {
        let read = expand(term, false);
        add(format!("npm drops the * in {} and reads {}. Was that meant?", cut(term), cut(&read)));
        return;
    }
    let (operator, body) = match term.strip_prefix(['^', '~']) {
        Some(body) => ("^", body),
        None => split_operator(term),
    };
    let body = body.strip_prefix('>').unwrap_or(body);
    let Some(p) = Partial::parse(body) else { return };
    let known = p.known();
    if p.ignored() {
        add(format!("In {}, npm ignores what follows the x.", cut(term)));
    }
    let short = cut(&p.ids[..known].join("."));
    match (operator, known) {
        ("", 3) if !body.starts_with('=') => {
            let version = cut(body);
            add(format!("{version} without an operator means exactly that version in npm. In Cargo it means ^{}.", version.trim_start_matches('v')));
            let numbers: Vec<&str> = p.pre.split('.').collect();
            if (2..=3).contains(&numbers.len()) && numbers.iter().all(|n| valid_number(n)) {
                add(format!("{version} is one version with the prerelease {}. For a range, put spaces around the hyphen: {} - {}.", cut(p.pre), cut(&p.floor()), cut(p.pre)));
            }
        }
        ("", 1 | 2) if !p.has_x() => add(format!("{short} without an operator means {short}.x in npm. In Cargo it means ^{short}.")),
        (">", 1 | 2) => add(format!(">{short} starts at {}, because {short} stands for every {short}.x.", cut(&p.after(known)))),
        ("<=", 1 | 2) => add(format!("<={short} includes every {short}.x.")),
        _ => {}
    }
}

/// Why a range is not valid, and what to write instead.
fn explain(raw: &str, term: &str) -> String {
    let shown = cut(term);
    let lower = raw.to_lowercase();
    let has_word = |word: &str| lower.split(' ').any(|w| w == word);
    let body = term.trim_start_matches(['^', '~', '<', '>', '=', 'v']);
    let (main, pre) = body.split_once('-').map_or((body, ""), |(m, p)| (m, p));
    let parts: Vec<&str> = main.split('.').collect();
    let all_ids = parts.iter().all(|p| is_x(p) && !p.is_empty() || !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    let advice = if ["workspace:", "npm:", "file:", "link:", "git", "http", "github:", "catalog:", "jsr:"].iter().any(|p| lower.starts_with(p)) || raw.contains('/') {
        "this is a package source, not only a range; enter the range itself, such as ^1.2.3".to_string()
    } else if raw.contains(['"', ':']) || raw.contains('@') {
        "enter only the range, such as ^1.2.3, without a package name, quotes or an @".to_string()
    } else if raw.contains(['[', ']', '(', ')']) {
        "brackets are interval notation from Maven or NuGet, and those ranges are not available here; write >=1.0.0 <2.0.0 instead of [1.0.0,2.0.0)".to_string()
    } else if raw.contains('!') {
        "npm has no != operator; to leave out one version write <1.2.3 || >1.2.3".to_string()
    } else if raw.contains(',') {
        "npm ranges have no commas; write a space for AND (>=1.2.0 <2.0.0) or || for OR (1.x || 2.x), or choose the cargo dialect, where a comma means AND".to_string()
    } else if raw.contains('|') || raw.contains('&') || has_word("and") || has_word("or") {
        "write || for OR (1.x || 2.x) and a space for AND (>=1.2.0 <2.0.0)".to_string()
    } else if raw.contains(['≥', '≤', '–', '—', '−']) {
        "use plain characters: >= for ≥, <= for ≤ and - for a dash".to_string()
    } else if term.contains("==") {
        "npm has no == operator; write =1.2.3 or only 1.2.3".to_string()
    } else if term == "-" {
        "a hyphen range has one plain version on each side, such as 1.2.3 - 2.3.4, and nothing else in the same part".to_string()
    } else if body.is_empty() {
        "an operator needs a version after it, such as >=1.2.3".to_string()
    } else if all_ids && parts.len() > 3 {
        format!("a version has three numbers, not {}", parts.len())
    } else if all_ids && parts.iter().any(|p| !is_x(p) && !valid_number(p)) {
        "numbers cannot have leading zeros".to_string()
    } else if all_ids && parts.iter().any(|p| p.parse::<u64>().map_or(!is_x(p), |n| n >= crate::version::NPM_MAX_NUMBER)) {
        crate::version::too_large(Dialect::Npm)
    } else if all_ids && parts.len() < 3 && Partial::parse(pre).is_some() && pre.contains('.') {
        format!("put spaces around the hyphen of a range: {} - {}", cut(main), cut(pre))
    } else if all_ids && parts.len() < 3 && !pre.is_empty() {
        format!("a prerelease needs all three numbers: {}{}-{}", cut(main), ".0".repeat(3 - parts.len()), cut(pre))
    } else if all_ids && parts.iter().position(|p| is_x(p)).is_some_and(|i| parts[i..].iter().any(|p| !is_x(p))) {
        "no number can follow an x; write 1.x instead of 1.x.3".to_string()
    } else if all_ids && term.len() > NPM_MAX_VERSION {
        format!("npm does not accept versions longer than {NPM_MAX_VERSION} characters")
    } else if all_ids && !pre.is_empty() && !valid_identifiers(pre, false) {
        "the prerelease after - can have only letters, digits and hyphens, separated by dots, and its numbers cannot have leading zeros".to_string()
    } else if !term.is_empty() && term.chars().all(|c| c.is_ascii_alphabetic() || c == '-') {
        "a word such as latest is a tag of a package, not a range; enter a range, such as ^1.2.3 or *".to_string()
    } else {
        "expected versions such as 1.2.3 or 1.2.x, with ^, ~, <, <=, >, >= or = in front, or 1.2.3 - 2.3.4".to_string()
    };
    format!("range: \"{shown}\" is not valid in an npm range: {advice}")
}
