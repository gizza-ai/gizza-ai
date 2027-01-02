//! The result as text.
use crate::amount::grouped;
use crate::{Length, Outcome};

fn length(l: &Length, lines: &mut Vec<String>) {
    if let Some(clock) = &l.clock {
        lines.push(format!("Total seconds: {}", grouped(l.span.seconds)));
        lines.push(format!("d:hh:mm:ss: {clock}"));
    } else if let Some(range) = l.span.range_text() {
        lines.push(format!("Length: {range}"));
        lines.push("No total in seconds: years and months have no fixed length.".into());
    } else {
        lines.push("Length: not fixed. A fraction of a month has no agreed number of days.".into());
    }
}

pub fn text(o: &Outcome) -> String {
    let many = o.results.len() > 1;
    let mut blocks = Vec::new();
    for item in &o.results {
        let mut lines = vec![if many { format!("Line {}: {}", item.line, item.input) } else { item.input.clone() }];
        if let Some(error) = &item.error {
            lines.push(format!("Error: {error}"));
        }
        if let Some(r) = &item.result {
            lines.push(format!("{}: {}", if r.from_iso { "Normalised" } else { "ISO 8601" }, r.length.iso));
            let carried = r.length.carried.words();
            lines.push(if carried == r.words { format!("In words: {carried}") } else { format!("In words: {} = {carried}", r.words) });
            length(&r.length, &mut lines);
        }
        lines.extend(item.notes.iter().map(|n| format!("Note: {n}")));
        blocks.push(lines.join("\n"));
    }
    if let Some(sum) = &o.sum {
        let mut lines = vec![format!("Sum of {} durations: {}", o.results.len(), sum.iso), format!("In words: {}", sum.carried.words())];
        length(sum, &mut lines);
        blocks.push(lines.join("\n"));
    }
    if !o.notes.is_empty() {
        blocks.push(o.notes.iter().map(|n| format!("Note: {n}")).collect::<Vec<_>>().join("\n"));
    }
    blocks.join("\n\n")
}
