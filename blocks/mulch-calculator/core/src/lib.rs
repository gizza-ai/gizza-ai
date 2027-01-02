//! How much mulch, soil, compost or gravel a bed needs, from its area and depth.
//!
//! Everything is calculated with exact fractions. Only the number of bags is rounded up.
mod beds;
mod fields;
mod report;
mod text;
#[cfg(test)]
mod tests;
mod units;

use fields::{Per, Price};
use gizza_ai_number_text::{plain, shorten};
use num_traits::{ToPrimitive, Zero};
use serde::Serialize;
use text::{float, q, Q};
use units::{cubic_foot, foot, pound, square_foot};

/// For bed, which is a list.
pub const MAX_BED_CHARS: usize = 2000;
/// For every other field.
pub const MAX_CHARS: usize = 100;
pub const MAX_BEDS: usize = 100;
/// Square metres, for all beds together.
pub const MAX_AREA: i64 = 100_000;
pub const DEFAULT_BAG: &str = "2 cu ft";
const MAX_NOTES: usize = 12;

/// Every field as it was typed. Empty means not given.
#[derive(Default, Clone, Copy)]
pub struct Input<'a> {
    pub bed: &'a str,
    pub depth: &'a str,
    pub bag_size: &'a str,
    pub price: &'a str,
    pub density: &'a str,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Amount {
    pub summary: String,
    pub beds_read_as: Vec<String>,
    pub depth_read_as: String,
    pub area_sq_ft: f64,
    pub area_sq_m: f64,
    pub cubic_yards: f64,
    pub cubic_feet: f64,
    pub cubic_meters: f64,
    pub liters: f64,
    /// Rounded up.
    pub bags: u64,
    pub bag_size: String,
    pub one_cubic_yard_covers_sq_ft: f64,
    pub one_cubic_meter_covers_sq_m: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    /// As in price: "$", "USD" or empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_is_for: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight_lb: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight_kg: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub density_read_as: Option<String>,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Amount {
    pub fn report(&self) -> &str {
        &self.report
    }
}

fn fail(field: &str, text: &str, message: &str, write: &str) -> String {
    format!("{field}: \"{}\" {}. Enter {write}.", shorten(text.trim(), 40), message.trim_end_matches('.'))
}

fn too_long(field: &str, text: &str, max: usize) -> Result<(), String> {
    match text.chars().nth(max) {
        Some(_) => Err(format!("{field} is too long. At most {max} characters are possible.")),
        None => Ok(()),
    }
}

/// Without noise: 12 significant digits.
fn tidy(v: &Q) -> f64 {
    plain(float(v), 12).parse().unwrap_or(f64::NAN)
}

fn cost(price: &Price, volume: &Q, bags: u64) -> (Q, String) {
    match &price.per {
        Per::Bag => (&price.value * Q::from_integer(bags.into()), report::bags(bags)),
        Per::Volume(unit) => {
            let amount = volume / &unit.factor;
            let text = format!("{} {}, not rounded up", report::number(&amount), unit.name);
            (amount * &price.value, text)
        }
    }
}

/// Every note once, and not more than a person reads.
fn limit(notes: &mut Vec<String>) {
    let mut seen: Vec<String> = Vec::new();
    notes.retain(|n| !seen.contains(n) && { seen.push(n.clone()); true });
    if notes.len() > MAX_NOTES {
        let more = notes.len() - (MAX_NOTES - 1);
        notes.truncate(MAX_NOTES - 1);
        notes.push(format!("And {more} more notes like these."));
    }
}

pub fn calculate(input: &Input) -> Result<Amount, String> {
    let mut notes = Vec::new();
    let mut read = Vec::new();
    let beds = beds::read(input.bed, &mut read)?;
    let depth = fields::depth(input.depth, &mut notes)?;
    let given_bag = fields::bag(input.bag_size, &mut notes)?;
    let is_default_bag = given_bag.is_none();
    let bag = given_bag.unwrap_or_else(fields::default_bag);
    let price = fields::price(input.price, &mut notes)?;
    let density = fields::density(input.density, &bag, &mut notes)?;

    let is_us = beds.iter().any(|b| b.is_us);
    let area = beds.iter().fold(Q::zero(), |sum, b| sum + &b.area);
    if area > q(MAX_AREA, 1) {
        return Err("bed: the beds are more than 100,000 m² (1,076,391 sq ft) together, which is the limit. Check the units.".into());
    }
    if area < q(1, 20) {
        notes.push(format!("The area is only {}. Check the units of the bed.", report::area(&area, is_us)));
    }
    let deepest_mulch = foot() / q(3, 1);
    notes.push(if depth.value > deepest_mulch {
        "For mulch this is deep: extension services name 2 to 4 inches (5 to 10 cm), and a thicker layer can keep air and water from the roots. Soil, compost and gravel have other depths.".into()
    } else {
        "The depth is your choice. For mulch, extension services name 2 to 4 inches (5 to 10 cm).".to_string()
    });
    // Notes about beds can be many, so they come last.
    notes.append(&mut read);
    limit(&mut notes);

    let volume = &area * &depth.value;
    let bags = (&volume / &bag.volume).ceil().to_integer().to_u64().unwrap_or(u64::MAX);
    let paid = price.as_ref().map(|p| (p, cost(p, &volume, bags)));
    let weight = density.as_ref().map(|(d, _)| d * &volume);
    let beds_read_as: Vec<String> = beds.iter().map(beds::Bed::text).collect();
    let numbers = report::Numbers {
        beds: &beds, area: &area, depth: &depth, volume: &volume, bag: &bag, is_default_bag, bags,
        cost: paid.as_ref().map(|(p, (value, what))| (report::money(value, &p.currency), what.as_str())),
        weight: weight.as_ref().zip(density.as_ref().map(|d| d.1.as_str())), notes: &notes, is_us,
    };
    let (summary, report) = (numbers.summary(), numbers.report());
    Ok(Amount {
        summary,
        report,
        beds_read_as,
        depth_read_as: depth.shown,
        area_sq_ft: tidy(&(&area / square_foot())),
        area_sq_m: tidy(&area),
        cubic_yards: tidy(&(&volume / cubic_foot() / q(27, 1))),
        cubic_feet: tidy(&(&volume / cubic_foot())),
        cubic_meters: tidy(&volume),
        liters: tidy(&(&volume * q(1000, 1))),
        bags,
        bag_size: bag.shown,
        one_cubic_yard_covers_sq_ft: tidy(&(foot() * q(27, 1) / &depth.value)),
        one_cubic_meter_covers_sq_m: tidy(&depth.value.recip()),
        cost: paid.as_ref().map(|(_, (value, _))| report::cents(value)),
        currency: paid.as_ref().map(|(p, _)| p.currency.trim().to_string()),
        cost_is_for: paid.map(|(_, (_, what))| what),
        weight_lb: weight.as_ref().map(|w| tidy(&(w / pound()))),
        weight_kg: weight.as_ref().map(tidy),
        density_read_as: density.map(|d| d.1),
        notes,
    })
}
