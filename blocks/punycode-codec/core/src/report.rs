//! The summary sentence and the full text report.
use crate::uni::quote;
use crate::{Name, Outcome, Raw};

pub fn raw_summary(r: &Raw) -> String {
    if r.direction == "to_ascii" {
        format!("{} in raw Punycode is {}.", quote(&r.unicode), quote(&r.punycode))
    } else {
        format!("The raw Punycode {} stands for {}.", quote(&r.punycode), quote(&r.unicode))
    }
}

pub fn names_summary(names: &[Name], valid: usize) -> String {
    let [n] = names else {
        let bad = names.len() - valid;
        let plain = names.iter().filter(|n| n.valid && n.direction == "none").count();
        let mut s = format!("{} names: {} converted", names.len(), valid - plain);
        if plain > 0 {
            s.push_str(&format!(", {plain} already plain ASCII"));
        }
        s.push_str(&format!(", {bad} not valid."));
        return s;
    };
    match (&n.result, &n.error) {
        (Some(r), _) => match n.direction {
            "to_ascii" => format!("{} in ASCII form is {}.", quote(&n.host), quote(r)),
            "to_unicode" => format!("{} in Unicode form is {}.", quote(&n.host), quote(r)),
            _ => format!("{} has only ASCII characters and no xn-- label, so both forms are the same.", quote(r)),
        },
        (None, Some(e)) => format!("Not converted: {}.", e.message),
        (None, None) => String::new(),
    }
}

impl Outcome {
    /// The whole result as text, for the page.
    pub fn report(&self) -> String {
        let mut out = String::new();
        if let Some(r) = &self.raw {
            out.push_str(&format!("{}\n\nUnicode: {}\nPunycode: {}\n", r.result, r.unicode, r.punycode));
        }
        match self.names.as_deref() {
            Some([n]) => {
                out.push_str(&match (&n.result, &n.full) {
                    (Some(r), Some(full)) => format!("{r}\n\nWith the rest: {full}\n"),
                    (Some(r), None) => format!("{r}\n\n"),
                    (None, _) => "Not converted\n\n".into(),
                });
                out.push_str(&details(n).join("\n"));
                out.push('\n');
            }
            Some(names) => {
                out.push_str(&self.text);
                out.push_str("\n\n");
                for n in names {
                    match n.result.as_deref() {
                        Some(r) => out.push_str(n.full.as_deref().unwrap_or(r)),
                        None => out.push_str(&format!("(not converted) {}", n.input)),
                    }
                    out.push('\n');
                }
                out.push_str("\nDetails\n");
                for (i, n) in names.iter().enumerate() {
                    out.push_str(&format!("\n{}. {}\n", i + 1, n.input));
                    for line in details(n) {
                        out.push_str(&format!("   {line}\n"));
                    }
                }
            }
            None => {}
        }
        if !self.notes.is_empty() {
            out.push_str(&format!("\nNotes\n{}\n", self.notes.join("\n")));
        }
        out.trim_end().into()
    }
}

fn details(n: &Name) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(e) = &n.error {
        out.push(format!("Reason: {}.", e.message));
    }
    if let (Some(u), Some(a)) = (&n.unicode, &n.ascii) {
        out.push(format!("Unicode: {u}"));
        out.push(format!("ASCII: {a}"));
        out.push("UTS 46 (browsers): valid".into());
        out.push(match &n.idna2008_reason {
            None => "Strict IDNA 2008: valid".into(),
            Some(r) => format!("Strict IDNA 2008: refused, {r}"),
        });
    }
    for l in &n.labels {
        let scripts = l.scripts.join(", ");
        out.push(match (&l.unicode, &l.ascii) {
            (Some(u), Some(a)) if u != a => format!("Label {u} = {a} ({scripts})"),
            (Some(u), _) => format!("Label {u} ({scripts})"),
            _ => format!("Label {}: refused", quote(&l.input)),
        });
    }
    out.extend(n.notes.iter().map(|s| format!("Note: {s}")));
    out
}
