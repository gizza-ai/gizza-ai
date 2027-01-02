//! The result as text, with the rounding for the kitchen.
use crate::lex::Unit;
use crate::make::Size;
use crate::recipe::{Item, Kind, Recipe};
use crate::role::Role;
use crate::{split, Method, Solved};
use gizza_ai_number_text::{fixed, plain};

pub struct Report<'a> {
    pub recipe: &'a Recipe,
    pub solved: &'a Solved,
    pub other: Option<&'a Solved>,
    pub method: Method,
    pub size: Option<Size>,
    /// Oz or Lb for an extra column.
    pub imperial: Option<Unit>,
    pub notes: &'a [String],
}

/// 1 g, 0.1 g under 10 g, 0.01 g under 1 g.
pub fn grams(value: f64) -> String {
    let text = if value < 0.0995 {
        plain(value, 2)
    } else {
        let text = fixed(value, if value >= 9.95 { 0 } else if value >= 0.995 { 1 } else { 2 });
        if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text }
    };
    format!("{text} g")
}

/// Ounces to 0.1 and pounds to 0.01, with one decimal more under 1 oz. Under 1 lb always ounces.
fn imperial(value: f64, unit: Unit) -> String {
    let unit = if value < 0.995 * Unit::Lb.grams() { Unit::Oz } else { unit };
    let (amount, decimals, name) = if unit == Unit::Lb { (value / unit.grams(), 2, "lb") } else { (value / Unit::Oz.grams(), 1, "oz") };
    let text = if amount < 0.0995 { plain(amount, 2) } else { fixed(amount, if amount < 0.995 { decimals + 1 } else { decimals }) };
    format!("{text} {name}")
}

/// One decimal, or two if that is exact or the value is under 10.
pub fn percent(value: f64) -> String {
    if value > 0.0 && value < 0.0995 {
        return format!("{}%", plain(value, 2));
    }
    let hundredths = value * 100.0;
    let exact = (hundredths - hundredths.round()).abs() < 1e-6;
    let text = fixed(value, if exact || value < 10.0 { 2 } else { 1 });
    format!("{}%", text.trim_end_matches('0').trim_end_matches('.'))
}

/// Outside this the amounts or the names may be wrong, so the result says what was counted.
const USUAL_HYDRATION: std::ops::RangeInclusive<f64> = 30.0..=150.0;

/// Four digits, and never less than two decimals: 0.7813 and 588235.29.
fn factor(scale: f64) -> String {
    if scale < 10.0 { plain(scale, 4) } else { fixed(scale, 2).trim_end_matches('0').trim_end_matches('.').to_string() }
}

fn join(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// What was counted and what was not.
pub fn role_notes(recipe: &Recipe, hydration: f64, method: Method, notes: &mut Vec<String>) {
    let names = |f: &dyn Fn(&Item) -> bool| {
        let mut list: Vec<&str> = Vec::new();
        for item in recipe.items.iter().filter(|i| f(i)) {
            if !list.contains(&item.name.as_str()) {
                list.push(&item.name);
            }
        }
        list
    };
    let flours = names(&|i| i.role == Role::Flour);
    let wet = names(&|i| i.role.is_wet());
    let starter = recipe.items.iter().any(|i| i.role == Role::Starter);
    // As shown, with one decimal.
    let unusual = !USUAL_HYDRATION.contains(&((hydration * 10.0).round() / 10.0));
    if unusual {
        let (low, high) = (USUAL_HYDRATION.start(), USUAL_HYDRATION.end());
        let inside = if starter { " The flour and water in the starter are counted too." } else { "" };
        let wet = if wet.is_empty() { "no line".into() } else { join(&wet) };
        notes.push(format!("A hydration of {} is unusual for a dough ({low}% to {high}%), so check the amounts. Counted as flour: {}. Counted as water: {wet}.{inside} To change this, write (flour) or (water) behind a name.", percent(hydration), join(&flours)));
    } else {
        if flours.len() > 1 {
            notes.push(format!("Counted as flour (100% together): {}.", join(&flours)));
        }
        if wet.is_empty() {
            notes.push("No line was counted as water, only the water in the starter. If there is more, write (water) behind the name.".into());
        } else if wet.len() > 1 || recipe.items.iter().any(|i| i.role == Role::Liquid) {
            notes.push(format!("Counted as water, with the full weight: {}.", join(&wet)));
        }
    }
    let moist = names(&|i| i.moist);
    if !moist.is_empty() {
        notes.push(format!("Not counted in the hydration: {}. To count the full weight as water, write (water) behind the name.", join(&moist)));
    }
    if starter && method == Method::Included && flours.len() > 1 {
        notes.push("The flour in the starter was taken off all flours in proportion. If your starter has only one of them, move the difference to the others.".into());
    }
}

fn pad(text: &str, width: usize, right: bool) -> String {
    let fill = " ".repeat(width.saturating_sub(text.chars().count()));
    if right { format!("{fill}{text}") } else { format!("{text}{fill}") }
}

fn table(r: &Report) -> Vec<String> {
    let mut rows = vec![vec!["Ingredient".to_string(), "Baker's %".to_string()]];
    for (item, p) in r.recipe.items.iter().zip(&r.solved.percent) {
        rows.push(vec![item.name.clone(), percent(*p)]);
    }
    rows.push(vec!["Dough".into(), percent(r.solved.dough_percent)]);
    if let Some(weights) = &r.solved.grams {
        let all: Vec<f64> = weights.iter().copied().chain([weights.iter().sum()]).collect();
        rows[0].push("Weight".into());
        for (row, g) in rows[1..].iter_mut().zip(&all) {
            row.push(grams(*g));
        }
        if let Some(unit) = r.imperial {
            rows[0].push(String::new());
            for (row, g) in rows[1..].iter_mut().zip(&all) {
                row.push(imperial(*g, unit));
            }
        }
    }
    let widths: Vec<usize> = (0..rows[0].len()).map(|c| rows.iter().map(|r| r[c].chars().count()).max().unwrap_or(0).min(80)).collect();
    rows.iter().map(|row| row.iter().enumerate().map(|(c, cell)| pad(cell, widths[c], c > 0)).collect::<Vec<_>>().join("  ").trim_end().to_string()).collect()
}

fn title(r: &Report) -> Option<String> {
    let show = |g: f64| r.imperial.map_or(grams(g), |u| format!("{} ({})", grams(g), imperial(g, u)));
    let starter = r.recipe.items.iter().any(|i| i.role == Role::Starter);
    let size = match r.size {
        None => return None,
        Some(Size::Dough(g)) => format!("For {} of dough", show(g)),
        Some(Size::Pieces { count, each }) => format!("For {count} {} of {}", if count == 1 { "piece" } else { "pieces" }, show(each)),
        Some(Size::Flour(g)) => {
            let which = match (starter, r.method) {
                (false, _) => "",
                (true, Method::OnTop) => ", without the flour in the starter",
                (true, Method::Included) => ", with the flour in the starter",
            };
            format!("For {} of flour{which}", show(g))
        }
    };
    let factor = if r.recipe.kind == Kind::Weights { format!(" (recipe × {})", factor(r.solved.scale)) } else { String::new() };
    Some(format!("{size}{factor}"))
}

fn explain(method: Method) -> &'static str {
    match method {
        Method::OnTop => "on top of the flour (100% is the flour you add)",
        Method::Included => "inside the totals (100% is all flour, and the water % is all water, both with the starter)",
    }
}

pub fn text(r: &Report) -> String {
    let s = r.solved;
    let mut out: Vec<String> = Vec::new();
    if let Some(title) = title(r) {
        out.extend([title, String::new()]);
    }
    out.extend(table(r));
    out.push(String::new());
    let starters: Vec<_> = r.recipe.items.iter().enumerate().filter(|(_, i)| i.role == Role::Starter).collect();
    if starters.is_empty() {
        out.push(format!("Hydration: {}", percent(s.hydration)));
    } else {
        let sum = if s.grams.is_some() { format!(" ({} water ÷ {} flour)", grams(s.water), grams(s.flour)) } else { String::new() };
        out.push(format!("True hydration, with the starter: {}{sum}", percent(s.hydration)));
        out.push(format!("Added water ÷ added flour: {}", percent(s.without_starter)));
        for (i, item) in starters {
            let inside = s.grams.as_ref().map_or(String::new(), |g| {
                let (flour, water) = split(g[i], item.hydration);
                format!(": {} flour + {} water", grams(flour), grams(water))
            });
            out.push(format!("In the {} ({} hydration){inside}", item.name, percent(item.hydration)));
        }
        out.push(String::new());
        out.push(format!("The starter is counted {}.", explain(r.method)));
        let other = if r.method == Method::OnTop { Method::Included } else { Method::OnTop };
        if let Some(o) = r.other {
            let same = r.recipe.kind == Kind::Weights && !matches!(r.size, Some(Size::Flour(_)));
            let list: Vec<String> = r
                .recipe
                .items
                .iter()
                .enumerate()
                .map(|(i, item)| match &o.grams {
                    Some(g) if !same => format!("{} {}", item.name, grams(g[i])),
                    _ => format!("{} {}", item.name, percent(o.percent[i])),
                })
                .collect();
            out.push(format!("Counted {}: {}; true hydration {}.", explain(other), list.join(", "), percent(o.hydration)));
        }
    }
    if !r.notes.is_empty() {
        out.push(String::new());
        out.extend(r.notes.iter().map(|n| format!("Note: {n}")));
    }
    out.join("\n")
}
