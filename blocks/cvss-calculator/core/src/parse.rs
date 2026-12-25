//! Reads a vector string. Whatever could mean something else is an error or gets a note.
use crate::metrics::{BASE, ENVIRONMENTAL, METRICS};

/// A vector with all 22 metrics written out has about 130 characters.
pub const MAX_CHARS: usize = 300;

const EXAMPLE: &str = "CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H";

pub struct Vector {
    pub version: &'static str,
    /// Per metric of METRICS: the letter, if the vector has it (X included).
    pub letters: [Option<&'static str>; 22],
    pub notes: Vec<String>,
}

/// Input repeated in a message: short, and with invisible characters made visible.
fn quote(text: &str) -> String {
    let shown: String = text.chars().take(24).flat_map(|c| if c.is_control() || !c.is_ascii() && !c.is_alphanumeric() { c.escape_default().collect::<Vec<_>>() } else { vec![c] }).collect();
    let more = if text.chars().nth(24).is_some() { "..." } else { "" };
    format!("\"{shown}{more}\"")
}

/// "N (Network), A (Adjacent), L (Local) or P (Physical)"
fn allowed(at: usize) -> String {
    let all: Vec<String> = METRICS[at].values.iter().map(|(letter, name, _)| format!("{letter} ({name})")).collect();
    let (last, rest) = all.split_last().expect("every metric has values");
    format!("{} or {last}", rest.join(", "))
}

/// Quotes or brackets around the whole vector mean nothing.
fn unwrap(text: &str) -> &str {
    for (open, close) in [('(', ')'), ('[', ']'), ('"', '"'), ('\'', '\''), ('`', '`')] {
        if let Some(inner) = text.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
            return inner.trim();
        }
    }
    text
}

/// Metrics or values that only v2 or v4.0 has, so that the message names the real problem.
fn other_version(segments: &[&str]) -> Option<String> {
    let pairs = || segments.iter().filter_map(|s| s.split_once(':'));
    if let Some((key, _)) = pairs().find(|(k, _)| ["AT", "VC", "VI", "VA", "SC", "SI", "SA"].contains(k)) {
        return Some(format!("{key} is a CVSS v4.0 metric. This tool calculates v3.1 only, and v4.0 scores cannot be derived from it: use a v4.0 calculator, or the v3.1 vector of the same vulnerability."));
    }
    let old = |(k, v): &(&str, &str)| match *k {
        "AU" | "CDP" | "TD" => true,
        "C" | "I" | "A" => matches!(*v, "P" | "C"),
        "AC" => *v == "M",
        _ => false,
    };
    pairs().find(old).map(|(key, value)| {
        let shown = if key == "AU" { "Au" } else { key };
        format!("{} is from CVSS v2. This tool calculates v3.1 only, and v2 vectors cannot be converted: use the v3.1 vector of the same vulnerability, or choose the v3.1 metrics again.", quote(&format!("{shown}:{value}")))
    })
}

pub fn parse(input: &str) -> Result<Vector, String> {
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("vector is longer than {MAX_CHARS} characters. Enter one CVSS v3.1 vector without other text, such as {EXAMPLE}"));
    }
    let typed = unwrap(input.trim_matches(|c: char| c.is_whitespace() || matches!(c, '\u{feff}' | '\u{200b}')));
    if typed.is_empty() {
        return Err(format!("vector is missing. Enter a CVSS v3.1 vector, such as {EXAMPLE}"));
    }
    let upper = typed.to_ascii_uppercase();
    let mut notes = Vec::new();

    if upper.matches("CVSS:").count() > 1 {
        return Err("there is more than one vector here. Enter one vector at a time.".into());
    }
    if typed.chars().any(char::is_whitespace) {
        return Err(format!("there is a space or line break in the vector. If the vector was broken over two lines, join it. Remove a score, a severity or other text, so that only the vector is left, such as {EXAMPLE}"));
    }

    let (version, body) = match upper.strip_prefix("CVSS:") {
        Some(rest) => {
            let (version, body) = rest.split_once('/').unwrap_or((rest, ""));
            match version {
                "3.1" => ("3.1", body),
                "3.0" => ("3.0", body),
                "4.0" | "4" => return Err("this is a CVSS v4.0 vector. This tool calculates v3.1 only, and v4.0 scores cannot be derived from it: use a v4.0 calculator, or the v3.1 vector of the same vulnerability.".into()),
                "2.0" | "2" => return Err("this is a CVSS v2 vector. This tool calculates v3.1 only, and v2 vectors cannot be converted: use the v3.1 vector of the same vulnerability.".into()),
                "3" => return Err("CVSS:3 could be v3.0 or v3.1. Write CVSS:3.1/ or CVSS:3.0/ at the start.".into()),
                _ => return Err(format!("{} is not a version that this tool knows. Start the vector with CVSS:3.1/, such as {EXAMPLE}", quote(&format!("CVSS:{version}")))),
            }
        }
        None if upper.contains("CVSS:") => {
            return Err(format!("there is text before the vector. Remove it (a score such as 9.8/ as well), so that the vector starts with CVSS:3.1/, such as {EXAMPLE}"));
        }
        None if upper.starts_with("CVSS") => {
            return Err(format!("the label at the start must be exactly CVSS:3.1/, such as {EXAMPLE}"));
        }
        None => ("3.1", upper.as_str()),
    };
    let labelled = upper.starts_with("CVSS:");
    if body.is_empty() {
        return Err(format!("there are no metrics after CVSS:{version}. A full vector looks like {EXAMPLE}"));
    }

    let segments: Vec<&str> = body.split('/').collect();
    if let Some(message) = other_version(&segments) {
        return Err(message);
    }
    let mut letters = [None; 22];
    for segment in &segments {
        if segment.is_empty() {
            return Err("there is an empty place in the vector: two slashes in a row, or a slash at the start or end. Remove the extra slash, or add the metric that is missing there.".into());
        }
        let Some((key, value)) = segment.split_once(':') else {
            if segment.to_ascii_uppercase().starts_with("CVE-") {
                return Err(format!("{} is the number of a vulnerability, and those are not looked up here. Paste its CVSS v3.1 vector from the advisory, such as {EXAMPLE}", quote(segment)));
            }
            return Err(format!("{} is not a metric. Write each one as name:value, such as AV:N, with a slash between them.", quote(segment)));
        };
        let Some(at) = METRICS.iter().position(|m| m.key == key) else {
            let known: Vec<&str> = METRICS.iter().map(|m| m.key).collect();
            return Err(format!("{} is not a CVSS v3.1 metric. The metrics are {}.", quote(key), known.join(", ")));
        };
        let metric = &METRICS[at];
        let Some((letter, ..)) = metric.values.iter().find(|v| v.0 == value) else {
            let not_defined = if value == "X" { " Base metrics cannot be Not Defined." } else { "" };
            return Err(format!("{} is not valid: {} ({key}) must be {}.{not_defined}", quote(segment), metric.name, allowed(at)));
        };
        if let Some(before) = letters[at] {
            let which = if before == *letter { format!("twice ({key}:{letter})") } else { format!("twice, as {key}:{before} and {key}:{letter}") };
            return Err(format!("{} ({key}) is given {which}. A vector may have each metric only once: remove one of them.", metric.name));
        }
        letters[at] = Some(*letter);
    }

    let missing: Vec<String> = BASE.filter(|&i| letters[i].is_none()).map(|i| format!("{} ({})", METRICS[i].key, METRICS[i].name)).collect();
    if !missing.is_empty() {
        return Err(format!("missing: {}. A vector needs all 8 base metrics: AV, AC, PR, UI, S, C, I and A.", missing.join(", ")));
    }

    let environmental = ENVIRONMENTAL.into_iter().any(|i| defined(letters[i]));
    if version == "3.0" {
        if environmental {
            return Err("this is a v3.0 vector with environmental metrics, and v3.0 calculates the environmental score with another formula. Change the label to CVSS:3.1/ for the v3.1 scores, or remove the environmental metrics (CR, IR, AR and those starting with M).".into());
        }
        notes.push("This is a v3.0 vector. The base and temporal scores are the same in v3.0 and v3.1, but some v3.0 calculators show a temporal score 0.1 higher, because of how they round.".into());
    } else if !labelled {
        notes.push(format!(
            "The label CVSS:3.1/ was missing, so the vector was read as v3.1.{}",
            if environmental { " If it is a v3.0 vector, its environmental score can be different." } else { " The base and temporal scores would be the same in v3.0." }
        ));
    }
    if typed != upper {
        notes.push("Small letters were read as capitals. A valid vector has capitals only: use the one shown here.".into());
    }
    Ok(Vector { version, letters, notes })
}

/// Given, and not as Not Defined (X).
pub fn defined(letter: Option<&str>) -> bool {
    letter.is_some_and(|l| l != "X")
}
