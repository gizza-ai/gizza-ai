//! The result as text for the page.
use crate::Solution;

/// " + 23k", " - 120k", " + k", or nothing for 0.
fn multiple(step: &str) -> String {
    let (sign, size) = step.strip_prefix('-').map_or(("+", step), |size| ("-", size));
    match size {
        "0" => String::new(),
        "1" => format!(" {sign} k"),
        _ => format!(" {sign} {size}k"),
    }
}

pub fn report(s: &Solution) -> String {
    let mut out: Vec<String> = Vec::new();
    match (&s.result, &s.x, &s.y) {
        (Some(Some(result)), ..) => {
            out.push(format!("Result: {result}"));
            if let Some(q) = &s.quotient {
                out.push(format!("Quotient: {q}"));
            }
        }
        (Some(None), ..) => out.push(format!("No result: {}", s.answer)),
        (None, Some(x), Some(y)) => {
            out.push(format!("GCD: {}", s.gcd.as_deref().unwrap_or_default()));
            out.push(format!("x = {x}"));
            out.push(format!("y = {y}"));
        }
        _ => {
            out.push(format!("GCD: {}", s.gcd.as_deref().unwrap_or_default()));
            out.push(format!("LCM: {}", s.lcm.as_deref().unwrap_or_default()));
        }
    }
    out.push(String::new());
    out.push(format!("Read as: {}", s.read_as));
    if let Some(check) = &s.check {
        out.push(format!("Check: {check}"));
    }
    if let (Some(x), Some(y), Some(dx), Some(dy)) = (&s.x, &s.y, &s.x_step, &s.y_step) {
        out.push(format!("All pairs: x = {x}{}, y = {y}{}, for every whole number k", multiple(dx), multiple(dy)));
    }
    if !s.notes.is_empty() {
        out.push("\nNotes".into());
        out.extend(s.notes.iter().map(|n| format!("  {n}")));
    }
    if !s.steps.is_empty() {
        out.push("\nSteps".into());
        out.extend(s.steps.iter().enumerate().map(|(i, step)| format!("  {}. {step}", i + 1)));
    }
    out.join("\n")
}
