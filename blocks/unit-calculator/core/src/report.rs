//! The result as text for the page.
use crate::Solution;

pub fn report(s: &Solution) -> String {
    let mut out = vec![format!("{} {}", if s.exact { "=" } else { "≈" }, s.result), String::new()];
    out.push(format!("Read as: {}", s.read_as));
    if let Some(si) = &s.si {
        out.push(format!("In SI units: {si}"));
    }
    out.push(format!("Quantity: {}", s.quantity));
    if !s.units.is_empty() {
        out.push("\nUnits".into());
        for unit in &s.units {
            let name = if unit.name.is_empty() { String::new() } else { format!(" ({})", unit.name) };
            let equals = match unit.equals.as_str() {
                "base unit" => ": base unit".into(),
                text if text.starts_with('≈') => format!(" {text}"),
                text if text.starts_with("K =") => format!(": {text}"),
                text => format!(" = {text}"),
            };
            out.push(format!("  1 {}{name}{equals}", unit.symbol).replace("  1 °C", "  °C").replace("  1 °F", "  °F"));
        }
    }
    if !s.notes.is_empty() {
        out.push("\nNotes".into());
        out.extend(s.notes.iter().map(|n| format!("  {n}")));
    }
    out.join("\n")
}
