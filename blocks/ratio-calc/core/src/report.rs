//! The result as text for the page.
use crate::{Number, Solution};

fn shown(n: &Number, unit: &str) -> String {
    if n.rounded {
        format!("{}{unit} ≈ {}{unit}", n.exact, n.decimal)
    } else {
        format!("{}{unit}", n.decimal)
    }
}

pub fn report(s: &Solution) -> String {
    let mut out: Vec<String> = Vec::new();
    match (&s.solved, s.equal) {
        (Some(solved), _) => {
            for u in &s.unknowns {
                let place = if u.name == "?" && s.unknowns.len() > 1 { format!(" (term {}, {})", u.term, u.side) } else { String::new() };
                out.push(format!("{}{place} = {}", u.name, shown(&u.value, "")));
            }
            out.push(String::new());
            out.push(format!("Read as: {}", s.read_as));
            out.push(format!("Solved: {solved}"));
            out.push(format!("Both ratios in lowest terms: {}", s.simplified));
        }
        (None, Some(equal)) => {
            out.push(if equal { "The ratios are equal".into() } else { "The ratios are not equal".into() });
            out.push(String::new());
            out.push(format!("Read as: {}", s.read_as));
            out.push(format!("Left in lowest terms: {}", s.simplified));
            out.push(format!("Right in lowest terms: {}", s.right_simplified.as_deref().unwrap_or_default()));
        }
        (None, None) => {
            // The most specific question comes first.
            if let Some(split) = &s.split {
                out.push(format!("Split of {}", split.amount));
                for (t, share) in s.terms.iter().zip(&split.shares) {
                    let exact = if split.decimals.is_some() && share.rounded { format!(" (exact: {})", share.exact) } else { String::new() };
                    let value = if split.decimals.is_some() { format!("{}{exact}", share.decimal) } else { shown(share, "") };
                    out.push(format!("  {}: {value}", t.entered));
                }
                out.push(String::new());
            }
            if let Some(scaled) = &s.scaled {
                out.push(format!("Scaled ratio: {}", scaled.ratio));
                if scaled.terms.iter().any(|t| t.rounded) {
                    let terms: Vec<&str> = scaled.terms.iter().map(|t| t.decimal.as_str()).collect();
                    out.push(format!("  ≈ {}", terms.join(":")));
                }
                out.push(format!("  Total: {}", shown(&scaled.total, "")));
                out.push(String::new());
            }
            out.push(format!("Lowest terms: {}", s.simplified));
            for (label, form) in [("1:n", &s.one_to_n), ("n:1", &s.n_to_one)] {
                if let Some(n) = form {
                    out.push(format!("As {label}: {}", shown(n, "")));
                }
            }
            out.push(format!("Read as: {}", s.read_as));
            if s.terms.iter().any(|t| t.percent.is_some()) {
                out.push("\nPart of the total".into());
                for t in &s.terms {
                    if let Some(p) = &t.percent {
                        let about = if p.rounded { "≈ " } else { "" };
                        out.push(format!("  {}: {about}{}%", t.entered, p.decimal));
                    }
                }
            }
        }
    }
    if !s.steps.is_empty() {
        out.push("\nSteps".into());
        out.extend(s.steps.iter().enumerate().map(|(i, step)| format!("  {}. {step}", i + 1)));
    }
    if !s.notes.is_empty() {
        out.push("\nNotes".into());
        out.extend(s.notes.iter().map(|n| format!("  {n}")));
    }
    out.join("\n")
}
