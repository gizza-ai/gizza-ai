//! Numbers and text for people.
use crate::{Answer, PercentYield, Quantity, Row};
use gizza_ai_number_text as text;

/// 6 significant digits, or more if there are more before the decimal point.
/// The JSON fields have the same rounding as the text.
pub fn round(v: f64) -> f64 {
    digits(v).parse().unwrap_or(v)
}

fn digits(v: f64) -> String {
    let before = if v == 0.0 { 0 } else { v.abs().log10().floor() as i32 + 1 };
    text::plain(v, before.clamp(6, 15) as usize)
}

/// As [`round`], with an exponent for very small and very large numbers.
pub fn number(v: f64) -> String {
    let v = round(v);
    if v != 0.0 && !(1e-4..1e10).contains(&v.abs()) {
        format!("{v:e}")
    } else {
        text::plain(v, 15)
    }
}

/// An entered number with all its digits.
pub fn entered(v: f64) -> String {
    if v != 0.0 && !(1e-6..1e15).contains(&v) { format!("{v:e}") } else { text::plain(v, 17) }
}

/// Two decimals; three significant digits below 1.
pub fn round_percent(v: f64) -> f64 {
    let text = if v < 1.0 { text::plain(v, 3) } else { text::fixed(v, 2) };
    text.parse().unwrap_or(v)
}

fn quantity(q: &Quantity) -> String {
    let mut parts = Vec::new();
    if let Some(g) = q.grams {
        parts.push(format!("{} g", number(g)));
    }
    parts.push(format!("{} mol", number(q.mol)));
    if let Some(l) = q.liters {
        parts.push(format!("{} L of gas", number(l)));
    }
    parts.join(" = ")
}

/// Plain-text result for the page.
pub fn report(a: &Answer) -> String {
    let mut out = format!("Balanced equation: {}\n", a.pretty);
    let said = a.notes.iter().any(|n| n.starts_with("The coefficients you entered"));
    if !a.entered_balanced && !said {
        out += "(It was not balanced as entered. The balanced form is used.)\n";
    }
    let limiting: Vec<&Row> = a.reactants.iter().filter(|r| r.limiting).collect();
    match limiting.as_slice() {
        [] => {}
        [one] => out += &format!("\nLimiting reagent: {}\n", one.pretty),
        many => {
            let names: Vec<&str> = many.iter().map(|r| r.pretty.as_str()).collect();
            out += &format!("\nLimiting reagent: {} run out together\n", names.join(" and "));
        }
    }
    if let Some(PercentYield { pretty, actual, theoretical, percent, .. }) = &a.percent_yield {
        out += &format!("\nPercent yield of {pretty}: {} %\n  Actual: {}\n  Theoretical: {}\n", text::plain(*percent, 15), quantity(actual), quantity(theoretical));
    }
    out += "\nReactants\n";
    for r in &a.reactants {
        out += &format!("  {}\n", r.pretty);
        match (&r.start, &r.left) {
            (Some(start), Some(left)) => {
                // 0.5 L × 2 M
                let solution = r.given.as_ref().filter(|g| g.contains('×')).map_or(String::new(), |g| format!("{g} = "));
                out += &format!("    Start: {solution}{}\n", quantity(start));
                if r.limiting {
                    out += "    Used: all of it\n";
                } else {
                    out += &format!("    Used: {}\n    Left: {}\n", quantity(&r.change), quantity(left));
                }
            }
            _ => {
                let excess = if r.given.is_some() { " (in excess)" } else { "" };
                out += &format!("    Needed: {}{excess}\n", quantity(&r.change));
            }
        }
    }
    out += if a.target.is_some() { "\nProducts\n" } else { "\nProducts (theoretical yield)\n" };
    for r in &a.products {
        out += &format!("  {}\n    Formed: {}\n", r.pretty, quantity(&r.change));
    }
    let compared: Vec<&Row> = a.reactants.iter().filter(|r| r.per_coefficient.is_some()).collect();
    if compared.len() > 1 {
        out += "\nMoles ÷ coefficient (the smallest limits)\n";
        for r in compared {
            let (Some(s), Some(x)) = (&r.start, r.per_coefficient) else { continue };
            out += &format!("  {}: {} ÷ {} = {}\n", r.pretty, number(s.mol), r.coefficient, number(x));
        }
    }
    let masses: Vec<String> = a.reactants.iter().chain(&a.products).filter_map(|r| Some(format!("  {}: {} g/mol\n", r.pretty, number(r.molar_mass?)))).collect();
    if !masses.is_empty() {
        out += &format!("\nMolar masses\n{}", masses.concat());
    }
    if let Some(g) = &a.gas {
        out += &format!("\nGas volumes: at {}, where an ideal gas has {} L/mol\n", g.text, number(g.liters_per_mol));
    }
    for n in &a.notes {
        out += &format!("\n{n}\n");
    }
    out.trim_end().into()
}
