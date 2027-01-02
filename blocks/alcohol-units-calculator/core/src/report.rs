//! The result as text: the answer, a table for a list, notes, and what is not worked out.
use crate::{Amounts, Outcome, Reading, Row};

const COLUMNS: [&str; 6] = ["Alcohol ml", "Grams", "UK units", "US drinks", "AU drinks", "kcal"];

fn title(row: &Row) -> String {
    match &row.name {
        Some(name) => format!("{name}: {}", row.read_as),
        None => row.read_as.clone(),
    }
}

fn answer(reading: &Reading) -> String {
    let [ml, g, uk, us, au, kcal] = &reading.total.shown;
    let what = match &reading.drinks[..] {
        [one] => title(one),
        many => {
            let drinks: u32 = many.iter().map(|d| d.count).sum();
            let pints = reading.pints_read_as.map_or(String::new(), |p| format!(", with {p} pints"));
            format!("Total of {drinks} drinks{pints}")
        }
    };
    format!("{what}\n{uk} UK units, {us} US standard drinks, {au} Australian standard drinks\n{ml} ml = {g} g of pure alcohol, {kcal} kcal from the alcohol")
}

fn table(reading: &Reading) -> Option<String> {
    let drinks = &reading.drinks;
    if drinks.len() == 1 && drinks[0].count == 1 {
        return None;
    }
    let row = |first: String, a: &Amounts| (first, a.shown.clone());
    let mut rows = vec![("Drink".to_string(), COLUMNS.map(String::from))];
    for d in drinks {
        rows.push(row(title(d), &d.all));
        if d.count > 1 {
            rows.push(row("  each".into(), &d.each));
        }
    }
    if drinks.len() > 1 {
        rows.push(row("Total".into(), &reading.total));
    }
    let first = rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(0).min(150);
    let widths: Vec<usize> = (0..COLUMNS.len()).map(|c| rows.iter().map(|r| r.1[c].len()).max().unwrap_or(0).min(40)).collect();
    let lines = rows.iter().map(|(name, cells)| {
        let cells: String = cells.iter().zip(&widths).map(|(c, w)| format!("  {c:>w$}")).collect();
        format!("{name:<first$}{cells}")
    });
    Some(lines.collect::<Vec<_>>().join("\n"))
}

pub fn text(outcome: &Outcome) -> String {
    let mut blocks = Vec::new();
    if outcome.results.len() > 1 {
        blocks.push("There are two results, because a pint is 568 ml in the UK and 473 ml in the US. Write \"UK pint\" or \"US pint\", or choose the country, to get one.".to_string());
    }
    blocks.extend(outcome.results.iter().map(answer));
    blocks.extend(outcome.results.iter().filter_map(table));
    if !outcome.notes.is_empty() {
        blocks.push(format!("Notes\n{}", outcome.notes.iter().map(|n| format!("- {n}")).collect::<Vec<_>>().join("\n")));
    }
    blocks.push(outcome.not_covered.to_string());
    blocks.join("\n\n")
}
