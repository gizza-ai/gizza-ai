//! Baker's percentages: weights to percentages, and percentages or a recipe to weights for a wanted size.
//!
//! Every recipe becomes parts per 100 of flour, a wanted size scales them, and the percentages are
//! taken from the scaled parts. With [`Method::OnTop`] the base is the flour that is added; with
//! [`Method::Included`] it is all flour, with the flour in the starter.
use gizza_ai_number_text::plain;
use serde::Serialize;

mod hydration;
mod lex;
mod make;
mod recipe;
mod report;
mod role;

use lex::Unit;
use make::Size;
use recipe::{Item, Kind, Recipe};
pub use role::Role;

pub const MAX_RECIPE: usize = 5000;
pub const MAX_ITEMS: usize = 50;
pub const MAX_NAME: usize = 60;
pub const MAX_FIELD: usize = 60;
pub const MAX_PIECES: u32 = 1000;
pub const MAX_GRAMS: f64 = 1_000_000.0;
pub const MAX_PERCENT: f64 = 1000.0;
pub const MIN_HYDRATION: f64 = 30.0;
pub const MAX_HYDRATION: f64 = 300.0;
pub const METHODS: [&str; 2] = ["on-top", "included"];

#[derive(Default)]
pub struct Input<'a> {
    pub recipe: &'a str,
    pub make: &'a str,
    pub starter_hydration: &'a str,
    pub starter_method: &'a str,
}

/// How a starter is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Method {
    /// The flour that is added is 100%, and the starter comes on top of it.
    OnTop,
    /// All flour is 100%, with that in the starter, and the water percentage is all water.
    Included,
}

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub text: String,
    pub ingredients: Vec<Ingredient>,
    /// Null if only percentages were given.
    pub dough_grams: Option<f64>,
    pub dough_percent: f64,
    pub pieces: Option<Pieces>,
    /// The new size divided by the recipe. Null if the recipe is in percentages or keeps its size.
    pub scale_factor: Option<f64>,
    /// All water divided by all flour, with what is in the starter.
    pub true_hydration_percent: f64,
    pub hydration_without_starter_percent: f64,
    /// With the flour in the starter.
    pub total_flour_grams: Option<f64>,
    pub total_water_grams: Option<f64>,
    /// Null without a starter.
    pub starter_method: Option<Method>,
    /// The same input with the other way to count the starter. Null without a starter.
    pub other_method: Option<Other>,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Ingredient {
    pub name: String,
    pub counted_as: Role,
    pub percent: f64,
    pub grams: Option<f64>,
    /// Rounded for the scale, such as "209 g".
    pub weight: Option<String>,
    /// Only for a starter.
    pub starter_hydration_percent: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct Pieces {
    pub count: u32,
    pub grams_each: f64,
}

#[derive(Debug, Serialize)]
pub struct Other {
    pub starter_method: Method,
    pub true_hydration_percent: f64,
    pub ingredients: Vec<Ingredient>,
}

/// One way to count, calculated without rounding.
pub(crate) struct Solved {
    pub percent: Vec<f64>,
    pub grams: Option<Vec<f64>>,
    pub dough_percent: f64,
    pub scale: f64,
    pub hydration: f64,
    pub without_starter: f64,
    /// In grams if there are grams, otherwise in parts.
    pub flour: f64,
    pub water: f64,
}

pub(crate) fn check_hydration(value: f64) -> Result<f64, String> {
    if (MIN_HYDRATION..=MAX_HYDRATION).contains(&value) {
        return Ok(value);
    }
    let fraction = if value > 0.0 && value <= 3.0 { format!(" If you mean {}%, write it like that.", plain(value * 100.0, 6)) } else { String::new() };
    Err(format!("A starter hydration of {}% is outside {MIN_HYDRATION} to {MAX_HYDRATION}. It is the water as a percentage of the flour: equal weights are 100, and 50 g water to 100 g flour is 50.{fraction}", plain(value, 6)))
}

fn field_hydration(text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let text = make::tidy(text, &["starter hydration", "starter_hydration", "hydration"], notes);
    if text.is_empty() {
        return Ok(None);
    }
    let wrong = || format!("starter_hydration: \"{}\" is not understood. Write one percentage, such as 100 for a starter with equal weights of flour and water, or 50 for a stiff one.", gizza_ai_number_text::shorten(&text, 40));
    if text.chars().count() > MAX_FIELD {
        return Err(wrong());
    }
    match &lex::lex(&text, notes).map_err(|_| wrong())?[..] {
        [lex::Token::Number { value, unit: None | Some(Unit::Percent), .. }] => check_hydration(*value).map(Some),
        _ => Err(wrong()),
    }
}

/// Flour and water in a starter.
pub(crate) fn split(amount: f64, hydration: f64) -> (f64, f64) {
    let flour = amount / (1.0 + hydration / 100.0);
    (flour, amount - flour)
}

fn solve(recipe: &Recipe, method: Method, size: Option<Size>) -> Result<Solved, String> {
    let items = &recipe.items;
    let sum = |f: &dyn Fn(&Item) -> bool, v: &[f64]| -> f64 { items.iter().zip(v).filter(|(i, _)| f(i)).map(|(_, v)| v).sum() };
    let amounts: Vec<f64> = items.iter().map(|i| i.amount).collect();
    let in_starter = |v: &[f64]| items.iter().zip(v).filter(|(i, _)| i.role == Role::Starter).map(|(i, v)| split(*v, i.hydration)).fold((0.0, 0.0), |a, s| (a.0 + s.0, a.1 + s.1));
    // The starter's water belongs to the water, or else to what was marked as liquid.
    let wet = if items.iter().any(|i| i.role == Role::Water) { Role::Water } else { Role::Liquid };
    let has_starter = items.iter().any(|i| i.role == Role::Starter);
    let inside = method == Method::Included && has_starter;
    // Weights stay as they are, so only percentages need a line to take the starter's water from.
    if inside && recipe.kind != Kind::Weights && !items.iter().any(|i| i.role == wet) {
        return Err("With starter_method included, the percentage of the water holds the water in the starter, so the recipe needs a line for water. Add it, or use on-top.".into());
    }

    let mut parts = amounts.clone();
    if inside && recipe.kind != Kind::Weights {
        let (flour, water) = in_starter(&amounts);
        let all_water = sum(&|i| i.role == wet, &amounts);
        if flour >= 100.0 {
            return Err(format!("The starter holds {}% flour, so nothing is left to add. Use less starter, or starter_method on-top.", plain(flour, 4)));
        }
        if water > all_water + 1e-9 {
            return Err(format!("The starter already holds {}% water, more than the {}% in the recipe. Use less starter, more water, or starter_method on-top.", plain(water, 4), plain(all_water, 4)));
        }
        for (part, item) in parts.iter_mut().zip(items) {
            if item.role == Role::Flour {
                *part *= (100.0 - flour) / 100.0;
            } else if item.role == wet {
                *part *= (all_water - water).max(0.0) / all_water;
            }
        }
    }

    let size = match (recipe.kind, size) {
        (Kind::FlourWeight(grams), None) => Some(Size::Flour(grams)),
        (_, size) => size,
    };
    let added = sum(&|i| i.role == Role::Flour, &parts);
    let base = if inside { added + in_starter(&parts).0 } else { added };
    let total: f64 = parts.iter().sum();
    let scale = match size {
        None => 1.0,
        Some(Size::Flour(grams)) => grams / base,
        Some(Size::Dough(grams)) => grams / total,
        Some(Size::Pieces { count, each }) => each * f64::from(count) / total,
    };
    for part in &mut parts {
        *part *= scale;
    }
    let (base, total, added) = (base * scale, total * scale, added * scale);
    let has_grams = size.is_some() || recipe.kind == Kind::Weights;
    // The sum of scaled parts is not exactly the wanted 1000 kg.
    if has_grams && total > MAX_GRAMS * (1.0 + 1e-9) {
        return Err(format!("The dough is {} kg, more than the limit of 1000 kg. Check the amounts and units.", plain(total / 1000.0, 6)));
    }

    let starter = in_starter(&parts);
    let own_water = sum(&|i| i.role.is_wet(), &parts);
    let pool = sum(&|i| i.role == wet, &parts);
    let percent: Vec<f64> = items
        .iter()
        .zip(&parts)
        .map(|(item, part)| match item.role {
            Role::Flour => part / added * 100.0,
            // If the starter brings all the water, the lines keep their shares.
            role if inside && role == wet && pool <= 0.0 => item.amount,
            role if inside && role == wet => part * (pool + starter.1) / pool / base * 100.0,
            _ => part / base * 100.0,
        })
        .collect();
    if let Some((item, p)) = items.iter().zip(&percent).find(|(_, p)| **p > MAX_PERCENT * (1.0 + 1e-9)) {
        return Err(format!("{}: {} of the flour is more than the limit of {MAX_PERCENT}% per ingredient. Check the amounts and the units, such as 10 g of flour where 1 kg is meant.", item.name, report::percent(*p)));
    }
    Ok(Solved {
        percent,
        dough_percent: total / base * 100.0,
        scale,
        hydration: (own_water + starter.1) / (added + starter.0) * 100.0,
        without_starter: own_water / added * 100.0,
        flour: added + starter.0,
        water: own_water + starter.1,
        grams: has_grams.then_some(parts),
    })
}

/// A percentage next to a weight must be the one that the weights give, apart from the rounding of the
/// last digits that were written.
fn compare(recipe: &Recipe, solved: &Solved, method: Method, notes: &mut Vec<String>) -> Result<(), String> {
    let mut any = false;
    let mut rounded = Vec::new();
    let inside = method == Method::Included;
    let of = |role: Role| recipe.items.iter().filter(move |i| i.role == role);
    let flour = match recipe.kind {
        Kind::FlourWeight(grams) => grams,
        _ => of(Role::Flour).map(|i| i.amount).sum::<f64>() + if inside { of(Role::Starter).map(|i| split(i.amount, i.hydration).0).sum() } else { 0.0 },
    };
    let in_starter: f64 = if inside { of(Role::Starter).map(|i| i.rounding).sum() } else { 0.0 };
    let in_flour = of(Role::Flour).map(|i| i.rounding).sum::<f64>() + in_starter;
    for (item, percent) in recipe.items.iter().zip(&solved.percent) {
        let Some((stated, half)) = item.stated else { continue };
        let own = item.rounding + if item.role.is_wet() { in_starter } else { 0.0 };
        let by_weights = (own + percent / 100.0 * in_flour) / flour * 100.0;
        if (stated - percent).abs() > half + by_weights + 1e-9 {
            let starter = if item.role == Role::Starter { " For the hydration of a starter, write at 100%. The percentage also depends on starter_method." } else { "" };
            return Err(format!("{}: the recipe says {}%, but by weight it is {} of the flour. Correct one of them, or keep only the weights.{starter}", item.name, plain(stated, 6), report::percent(*percent)));
        }
        any = true;
        let (written, found) = (report::percent(stated), report::percent(*percent));
        if written != found {
            rounded.push(format!("{} is {found} (written: {written})", item.name));
        }
    }
    if any && rounded.is_empty() {
        notes.push("The recipe has weights and percentages. The weights were used, and the percentages agree with them.".into());
    } else if any {
        notes.push(format!("The recipe has weights and percentages. The weights were used, and the percentages agree apart from rounding: {}.", rounded.join(", ")));
    }
    Ok(())
}

/// For the JSON: two decimals, or three digits for very small amounts.
fn round(value: f64) -> f64 {
    let text = if value.abs() < 1.0 { plain(value, 3) } else { gizza_ai_number_text::fixed(value, 2) };
    text.parse().unwrap_or(value)
}

fn ingredients(recipe: &Recipe, solved: &Solved) -> Vec<Ingredient> {
    recipe
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let grams = solved.grams.as_ref().map(|g| g[i]);
            Ingredient {
                name: item.name.clone(),
                counted_as: item.role,
                percent: round(solved.percent[i]),
                grams: grams.map(round),
                weight: grams.map(report::grams),
                starter_hydration_percent: (item.role == Role::Starter).then(|| round(item.hydration)),
            }
        })
        .collect()
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    let mut notes = Vec::new();
    let method = match input.starter_method.trim().to_lowercase().as_str() {
        "" | "on-top" => Method::OnTop,
        "included" => Method::Included,
        _ => return Err("starter_method must be on-top or included.".into()),
    };
    let hydration = field_hydration(input.starter_hydration, &mut notes)?;
    let recipe = recipe::read(input.recipe, hydration, &mut notes)?;
    let size = make::read(input.make, recipe.imperial.is_some(), &mut notes)?;
    let imperial = size.and_then(|s| s.1).or(recipe.imperial);
    let size = size.map(|s| s.0);
    let has_starter = recipe.items.iter().any(|i| i.role == Role::Starter);
    if recipe.says_hydration && has_starter && method == Method::OnTop {
        return Err("With a starter, hydration can be with or without the water and flour in the starter. Write water 70% if it is only the water that you add, or choose starter_method included if 70% is the hydration of the whole dough. The hydration of the starter goes in its own line: starter 20% at 100%.".into());
    }
    let solved = solve(&recipe, method, size)?;
    compare(&recipe, &solved, method, &mut notes)?;
    let mut shown_size = size;
    if let (Kind::FlourWeight(all), None, true, Method::Included) = (recipe.kind, size, has_starter, method) {
        let added: f64 = recipe.items.iter().zip(solved.grams.iter().flatten()).filter(|(i, _)| i.role == Role::Flour).map(|(_, g)| g).sum();
        notes.push(format!("The {} of flour in the recipe was taken as all flour, with the {} in the starter, so {} is left to add. If you add {} next to the starter, choose starter_method on-top.", report::grams(all), report::grams(all - added), report::grams(added), report::grams(all)));
        shown_size = Some(Size::Flour(all));
    }
    let other = match method {
        Method::OnTop => Method::Included,
        Method::Included => Method::OnTop,
    };
    let second = if has_starter { solve(&recipe, other, size).ok() } else { None };
    report::role_notes(&recipe, solved.hydration, method, &mut notes);
    let mut seen = Vec::new();
    notes.retain(|n| !seen.contains(n) && { seen.push(n.clone()); true });

    let pieces = match size {
        Some(Size::Pieces { count, each }) => Some(Pieces { count, grams_each: round(each) }),
        _ => None,
    };
    let text = report::text(&report::Report { recipe: &recipe, solved: &solved, other: second.as_ref(), method, size: shown_size, imperial, notes: &notes });
    Ok(Outcome {
        text,
        ingredients: ingredients(&recipe, &solved),
        dough_grams: solved.grams.as_ref().map(|g| round(g.iter().sum())),
        dough_percent: round(solved.dough_percent),
        pieces,
        scale_factor: (recipe.kind == Kind::Weights && size.is_some()).then(|| plain(solved.scale, 12).parse().unwrap_or(solved.scale)),
        true_hydration_percent: round(solved.hydration),
        hydration_without_starter_percent: round(solved.without_starter),
        total_flour_grams: solved.grams.as_ref().map(|_| round(solved.flour)),
        total_water_grams: solved.grams.as_ref().map(|_| round(solved.water)),
        starter_method: has_starter.then_some(method),
        other_method: second.as_ref().map(|s| Other { starter_method: other, true_hydration_percent: round(s.hydration), ingredients: ingredients(&recipe, s) }),
        notes,
    })
}

#[cfg(test)]
mod tests;
