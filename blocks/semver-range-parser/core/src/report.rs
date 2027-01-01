//! The result in words.
use crate::version::Version;
use crate::{cut, Analysis, Op, Set};

pub fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
}

pub fn join(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., _] if first.len() > 3 => format!("{} and {} others", items[..3].join(", "), items.len() - 3),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

pub fn in_words(set: &Set, can_match: bool, prereleases: &[[u64; 3]]) -> String {
    if !can_match {
        return "nothing: no version can pass all of these comparators".to_string();
    }
    let mut words = Vec::new();
    if let Some(exact) = set.comparators.iter().find(|c| c.op == Op::Exactly) {
        return format!("exactly {}", exact.version);
    }
    if let Some(c) = set.strictest_lower() {
        words.push(format!("{} {}", if c.op == Op::Above { "higher than" } else { "at least" }, c.version));
    }
    if let Some(c) = set.strictest_upper() {
        // 2.0.0-0 is the first prerelease of 2.0.0, so below it there is nothing of 2.0.0.
        let start = Version::first_prerelease(c.version.numbers) == c.version;
        words.push(match c.op {
            Op::AtMost => format!("at most {}", c.version),
            _ if start && set.include_prerelease => format!("below {} (and below its prereleases)", Version::release(c.version.numbers)),
            _ if start => format!("below {}", Version::release(c.version.numbers)),
            _ => format!("below {}", c.version),
        });
    }
    let base = if words.is_empty() { "any version".to_string() } else { words.join(" and ") };
    if set.include_prerelease {
        return format!("{base}, including prereleases");
    }
    if prereleases.is_empty() {
        return format!("{base}, without prereleases");
    }
    let names: Vec<String> = prereleases.iter().map(|[a, b, c]| format!("{a}.{b}.{c}")).collect();
    format!("{base}; of the prereleases, only those of {}", join(&names))
}

/// Cargo's own name for it, or npm's.
fn dialect(a: &Analysis) -> &'static str {
    if a.dialect == "npm" {
        "npm"
    } else {
        "Cargo"
    }
}

pub fn summary(a: &Analysis) -> String {
    let range = if a.range.is_empty() { "The empty range".to_string() } else { cut(&a.range) };
    let mut text = match &a.sets[..] {
        _ if !a.can_match => format!("{range} in {} can match no version at all.", dialect(a)),
        [set] => format!("{range} in {} means {}: {}.", dialect(a), cut(&set.comparators), set.in_words),
        sets => format!("{range} in {} means any one of {} sets of comparators.", dialect(a), sets.len()),
    };
    let count = a.versions.len();
    if count > 0 {
        text += &match (&a.highest_satisfying, a.satisfying_count) {
            (Some(high), n) => format!(" {n} of {count} version{} match{}; the highest is {}.", if count == 1 { "" } else { "s" }, if n == 1 { "es" } else { "" }, cut(high)),
            _ if count == 1 => format!(" {} does not match.", cut(&a.versions[0].version)),
            _ => format!(" None of the {count} versions match."),
        };
    }
    match a.invalid_versions.len() {
        0 => {}
        1 => text += &format!(" {} was skipped, because it is not a valid version.", a.invalid_versions[0].version),
        n => text += &format!(" {n} entries were skipped, because they are not valid versions."),
    }
    text
}

pub fn full(a: &Analysis) -> String {
    let mut out = a.summary.clone();
    let mut line = |text: String| {
        out.push('\n');
        out.push_str(&text);
    };
    line(String::new());
    if let [set] = &a.sets[..] {
        line(format!("Comparators: {}", set.comparators));
    } else {
        line("Sets (a version must match one of them):".to_string());
        for (i, set) in a.sets.iter().enumerate() {
            line(format!("{}. {}: {}", i + 1, set.comparators, set.in_words));
        }
    }
    if a.can_match {
        line(format!("Lowest possible version: {}", a.lowest_possible.as_deref().unwrap_or("none")));
        line(format!("Upper limit: {}", a.upper_limit.as_deref().unwrap_or("none")));
    }
    if a.satisfying_count > 0 {
        line(format!("Highest match in your list: {}", a.highest_satisfying.as_deref().unwrap_or("none")));
        line(format!("Lowest match in your list: {}", a.lowest_satisfying.as_deref().unwrap_or("none")));
    }
    if !a.versions.is_empty() {
        line("\nYour versions, lowest first:".to_string());
        for v in &a.versions {
            line(match (&v.reason, v.set) {
                (Some(reason), _) => format!("✗ {} does not match: {reason}", v.version),
                (None, Some(set)) if a.sets.len() > 1 => format!("✓ {} matches set {set}", v.version),
                _ => format!("✓ {} matches", v.version),
            });
        }
    }
    if !a.invalid_versions.is_empty() {
        line("\nNot valid versions, skipped:".to_string());
        for v in &a.invalid_versions {
            line(format!("- {}: {}", v.version, v.reason));
        }
    }
    if !a.notes.is_empty() {
        line("\nNotes:".to_string());
        for note in &a.notes {
            line(format!("- {note}"));
        }
    }
    out
}
