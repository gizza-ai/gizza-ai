//! The text: one sentence for agents, the full report for the page.

use crate::{plural, AddressResult, NetworkRef, Outcome};

fn named(n: &NetworkRef) -> String {
    label(&n.network, n.label.as_deref())
}

fn label(network: &str, label: Option<&str>) -> String {
    match label {
        Some(l) => format!("{network} ({l})"),
        None => network.to_string(),
    }
}

pub fn summary(o: &Outcome) -> String {
    let readable = o.networks.len() - o.invalid_network_count;
    let mut s = match &o.addresses[..] {
        [a] => one(a, o, readable),
        list => {
            let read = list.len() - o.invalid_address_count;
            let of = plural(read, "address is", "addresses are");
            let mut s = match (o.inside_count, o.outside_count) {
                (2, 0) => "Both addresses are inside a listed network.".into(),
                (0, 2) => "Neither of the 2 addresses is inside a listed network.".into(),
                (_, 0) if read > 1 => format!("All {of} inside a listed network."),
                (0, _) if read > 1 => format!("None of the {read} addresses is inside a listed network."),
                (1, 0) => "The one readable address is inside a listed network.".into(),
                (0, 1) => "The one readable address is in no listed network.".into(),
                (i, n) => format!("{i} of {read} addresses {} inside a listed network, {n} {} in none.", is(i), is(n)),
            };
            if o.invalid_address_count > 0 {
                s.push_str(&format!(" {} could not be read.", plural(o.invalid_address_count, "address", "addresses")));
            }
            s
        }
    };
    if o.invalid_network_count > 0 {
        s.push_str(&format!(" {} could not be read and {} not tested.", plural(o.invalid_network_count, "network", "networks"), if o.invalid_network_count == 1 { "was" } else { "were" }));
    }
    s
}

fn is(n: usize) -> &'static str {
    if n == 1 {
        "is"
    } else {
        "are"
    }
}

fn one(a: &AddressResult, o: &Outcome, readable: usize) -> String {
    let address = a.address.as_deref().unwrap_or(&a.input);
    match (&a.most_specific, readable) {
        (Some(m), _) if a.match_count == 1 => format!("{address} is inside {}.", named(m)),
        (Some(m), _) => format!("{address} is inside {}. That is the most specific of {} matching networks.", named(m), a.match_count),
        (None, 1) => {
            let n = o.networks.iter().find(|n| n.error.is_none());
            format!("{address} is not inside {}.", n.map_or(String::new(), |n| label(n.network.as_deref().unwrap_or(""), n.label.as_deref())))
        }
        (None, k) => format!("{address} is in none of the {k} networks."),
    }
}

impl Outcome {
    /// Everything as plain text.
    pub fn report(&self) -> String {
        let mut out = format!("{}\n\nAddresses\n", self.text);
        for a in &self.addresses {
            address(a, &mut out);
        }
        if self.addresses.len() > 1 && !self.unmatched.is_empty() {
            out.push_str(&format!("\nIn no listed network ({})\n{}\n", self.unmatched.len(), self.unmatched.join("\n")));
        }
        out.push_str("\nNetworks\n");
        for n in &self.networks {
            match (&n.network, n.matched_addresses, &n.error) {
                (Some(net), Some(k), _) => out.push_str(&format!("{}: {}\n", label(net, n.label.as_deref()), if k == 0 { "no addresses".into() } else { plural(k, "address", "addresses") })),
                (_, _, e) => out.push_str(&format!("Line {}, \"{}\": not read, {}\n", n.line, n.input, e.as_deref().unwrap_or(""))),
            }
            extra(&n.notes, &mut out);
        }
        if !self.overlaps.is_empty() {
            out.push_str(&format!("\nNetworks that overlap ({})\n", self.overlap_count));
            for o in &self.overlaps {
                let (a, b) = (named(&o.network), named(&o.other));
                out.push_str(&match o.relation {
                    "same" => format!("{a} on line {} covers the same addresses as {b} on line {}\n", o.network.line, o.other.line),
                    "inside" => format!("{a} is inside {b}\n"),
                    _ => format!("{a} partly overlaps {b}\n"),
                });
            }
        }
        if !self.notes.is_empty() {
            out.push_str("\nNotes\n");
            for n in &self.notes {
                out.push_str(&format!("{n}\n"));
            }
        }
        out.trim_end().to_string()
    }
}

fn address(a: &AddressResult, out: &mut String) {
    let Some(text) = &a.address else {
        out.push_str(&format!("Line {}, \"{}\": not read, {}\n", a.line, a.input, a.error.as_deref().unwrap_or("")));
        return;
    };
    match &a.most_specific {
        Some(m) => out.push_str(&format!("{text}: inside {}\n", named(m))),
        None => out.push_str(&format!("{text}: in no listed network\n")),
    }
    if a.matches.len() > 1 {
        let more = a.match_count - a.matches.len();
        let list: Vec<String> = a.matches[1..].iter().map(|m| named(m)).collect();
        out.push_str(&format!("   also inside {}{}\n", list.join(", "), if more > 0 { format!(" and {more} more") } else { String::new() }));
    }
    extra(&a.notes, out);
}

fn extra(notes: &[String], out: &mut String) {
    for n in notes {
        out.push_str(&format!("   {n}\n"));
    }
}
