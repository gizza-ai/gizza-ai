//! cooking-convert core: recipe measures from volume to weight and back, by ingredient.
//!
//! Weights come from one source, USDA SR Legacy (April 2018, public domain); see chart.txt. USDA
//! measures in US cups, so the chart is read as grams per ml and works for every cup size.
use serde::Serialize;

mod chart;
mod parse;
#[cfg(test)]
mod tests;
mod units;

use chart::{Chart, CHART};
pub use units::{System, Unit};
use units::{Size, US_CUP_ML};

pub const MAX_CHARS: usize = 10_000;
pub const MAX_LINES: usize = 200;
/// Largest amount of one unit.
pub const MAX_AMOUNT: f64 = 1_000_000.0;
pub const MIN_CUP_GRAMS: f64 = 1.0;
pub const MAX_CUP_GRAMS: f64 = 1000.0;

#[derive(Clone, Copy, Default)]
pub struct Options {
    /// None: grams for a volume; cups, tablespoons or teaspoons for a weight.
    pub to: Option<Unit>,
    pub system: System,
    /// Weight of one cup of `system`, used instead of the chart.
    pub grams_per_cup: Option<f64>,
}

/// Values of the parameters `to` and `measures`; the first one is the default.
pub const TARGETS: [&str; 11] = ["auto", "g", "kg", "oz", "lb", "ml", "l", "cup", "tbsp", "tsp", "fl-oz"];
pub const SYSTEMS: [&str; 4] = ["us", "metric", "australia", "uk"];

impl Options {
    /// From the parameter values; an empty text is the default.
    pub fn from_text(to: &str, measures: &str, grams_per_cup: Option<f64>) -> Result<Options, String> {
        let to = match to {
            "" | "auto" => None,
            to if TARGETS.contains(&to) => Unit::from_word(&to.replace('-', "")),
            _ => return Err(format!("to must be one of: {}.", TARGETS.join(", "))),
        };
        let system = match measures {
            "" | "us" => System::Us,
            "metric" => System::Metric,
            "australia" => System::Australia,
            "uk" => System::Uk,
            _ => return Err(format!("measures must be one of: {}.", SYSTEMS.join(", "))),
        };
        Ok(Options { to, system, grams_per_cup })
    }
}

#[derive(Debug, Default, Serialize)]
pub struct Row {
    pub input: String,
    /// Name in the chart, or as entered with grams_per_cup. None if the conversion needs none.
    pub ingredient: Option<String>,
    /// None if the line was not converted; see `error`.
    pub value: Option<f64>,
    pub unit: Option<&'static str>,
    /// Rounded for the kitchen, with the unit.
    pub text: Option<String>,
    /// The same in cup and spoon sizes, if the result is in cups or spoons.
    pub spoons: Option<String>,
    pub grams: Option<f64>,
    pub milliliters: Option<f64>,
    pub grams_per_us_cup: Option<f64>,
    pub grams_per_ml: Option<f64>,
    pub source: Option<String>,
    /// Why this line was not converted.
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Output {
    pub summary: String,
    /// Sizes used for cups and spoons without a country.
    pub measures: &'static str,
    pub results: Vec<Row>,
    pub notes: Vec<String>,
    #[serde(skip)]
    system: System,
}

fn round(value: f64, decimals: i32) -> f64 {
    let scale = 10f64.powi(decimals);
    (value * scale).round() / scale
}

/// At least `decimals`, and enough for `digits` significant digits below 1.
fn round_small(value: f64, decimals: i32, digits: i32) -> f64 {
    let first = if value > 0.0 && value < 1.0 { value.log10().floor() as i32 } else { return round(value, decimals) };
    round(value, (digits - 1 - first).min(15))
}

/// The chart has about three digits, so a weight from it is not shown with more decimals than that.
fn text(value: f64, unit: Unit, through_chart: bool) -> String {
    let fine = matches!(unit, Unit::Gram | Unit::Milliliter);
    let decimals = match value {
        _ if !through_chart => 3,
        v if fine && v >= 99.95 => 0,
        v if fine && v >= 9.995 => 1,
        _ if matches!(unit, Unit::Kilogram | Unit::Liter) => 3,
        _ => 2,
    };
    let shown = round_small(value, decimals, if through_chart { 3 } else { 4 });
    format!("{shown} {}", unit.name(shown > 1.0))
}

fn plural_amount(whole: f64, fraction: &str) -> String {
    match (whole > 0.0, fraction.is_empty()) {
        (true, false) => format!("{whole} {fraction}"),
        (true, true) => whole.to_string(),
        _ => fraction.into(),
    }
}

/// `about 1 1/2 cups + 1 tbsp`, to the nearest quarter teaspoon. None if that is nothing or very much.
fn spoons(ml: f64, system: System) -> Option<String> {
    const CUPS: [(f64, &str); 6] =
        [(0.0, ""), (0.25, "1/4"), (1.0 / 3.0, "1/3"), (0.5, "1/2"), (2.0 / 3.0, "2/3"), (0.75, "3/4")];
    let (cup, tbsp, quarter) = (system.cup_ml(), system.tablespoon_ml(), system.teaspoon_ml() / 4.0);
    if ml < quarter / 2.0 || ml > 100.0 * cup {
        return None;
    }
    let cups_text = |whole: f64, fraction: &str| {
        let plural = whole > 1.0 || (whole == 1.0 && !fraction.is_empty());
        format!("{} cup{}", plural_amount(whole, fraction), if plural { "s" } else { "" })
    };
    let near = |text: String, size: f64| {
        let exact = (ml - size).abs() <= size * 0.001;
        if exact { text } else { format!("about {text}") }
    };
    // One cup measure alone, if it is as good as the spoons.
    for whole in [(ml / cup).floor(), (ml / cup).round()] {
        for (part, name) in CUPS {
            let size = (whole + part) * cup;
            if size > 0.0 && (ml - size).abs() <= (quarter / 2.0).max(size * 0.005) {
                return Some(near(cups_text(whole, name), size));
            }
        }
    }
    // The UK cup is not a whole number of teaspoons, so only what is left after the cups is rounded.
    let mut parts = Vec::new();
    let mut quarters = ((ml + 1e-6) / (cup / 4.0)).floor();
    let mut left = ((ml - quarters * cup / 4.0) / quarter).round().max(0.0) * quarter + 1e-6;
    if left >= cup / 4.0 {
        quarters += 1.0;
        left = 1e-6;
    }
    let rounded = quarters * cup / 4.0 + left - 1e-6;
    if quarters > 0.0 {
        parts.push(cups_text((quarters / 4.0).floor(), ["", "1/4", "1/2", "3/4"][(quarters % 4.0) as usize]));
    }
    let mut tablespoons = (left / tbsp).floor();
    let mut quarters = ((left - tablespoons * tbsp) / quarter).round();
    if quarters * quarter >= tbsp - 1e-6 {
        tablespoons += 1.0;
        quarters = 0.0;
    }
    if tablespoons > 0.0 {
        parts.push(format!("{tablespoons} tbsp"));
    }
    if quarters > 0.0 {
        let part = ["", "1/4", "1/2", "3/4"][(quarters % 4.0) as usize];
        parts.push(format!("{} tsp", plural_amount((quarters / 4.0).floor(), part)));
    }
    Some(near(parts.join(" + "), rounded))
}

pub fn convert(input: &str, options: &Options) -> Result<Output, String> {
    if let Some(g) = options.grams_per_cup {
        if !(MIN_CUP_GRAMS..=MAX_CUP_GRAMS).contains(&g) {
            return Err(format!(
                "grams_per_cup must be from {MIN_CUP_GRAMS} to {MAX_CUP_GRAMS}: the weight in grams of one level cup of the ingredient."
            ));
        }
    }
    let entries = parse::entries(input, options.system)?;
    if options.grams_per_cup.is_some() {
        let mut names = entries.iter().flatten().map(|e| e.ingredient.join(", ").to_lowercase()).filter(|n| !n.is_empty());
        if let Some(first) = names.next() {
            if let Some(other) = names.find(|n| *n != first) {
                return Err(format!(
                    "grams_per_cup is for one ingredient, but there are {} and {}. Convert them separately.",
                    parse::quote(&first),
                    parse::quote(&other)
                ));
            }
        }
    }
    let mut notes = Vec::new();
    let mut results = Vec::with_capacity(entries.len());
    for entry in entries {
        let (text, result) = match entry {
            Ok(entry) => (entry.text.clone(), convert_one(entry, options, &CHART, &mut notes)),
            Err(failure) => (failure.text, Err(failure.message)),
        };
        results.push(result.unwrap_or_else(|error| Row { input: short(&text), error: Some(error), ..Row::default() }));
    }
    let failed = results.iter().filter(|r| r.error.is_some()).count();
    if failed == results.len() {
        // Nothing to show: the message says what to do. With several lines the first one is as good as any.
        return Err(results.remove(0).error.unwrap_or_default());
    }
    let mut seen = std::collections::HashSet::new();
    notes.retain(|n: &String| seen.insert(n.clone()));
    let summary = match results.as_slice() {
        [row] => format!("{} = {}", row.input, with_spoons(row)),
        rows if failed > 0 => format!("{} of {} amounts converted; {failed} not converted.", rows.len() - failed, rows.len()),
        rows => format!("{} amounts converted.", rows.len()),
    };
    Ok(Output { summary, measures: options.system.describe(), results, notes, system: options.system })
}

fn with_spoons(row: &Row) -> String {
    let text = row.text.as_deref().unwrap_or("not converted");
    match &row.spoons {
        Some(spoons) if spoons != text => format!("{text} ({spoons})"),
        _ => text.into(),
    }
}

/// Long input is not repeated in full.
fn short(text: &str) -> String {
    text.chars().take(100).collect()
}

fn convert_one(
    entry: parse::Entry,
    options: &Options,
    chart: &Chart,
    notes: &mut Vec<String>,
) -> Result<Row, String> {
    let by_volume = matches!(entry.size, Size::Milliliters(_));
    let system = entry.target.and_then(|t| t.system).unwrap_or(options.system);
    let target = entry.target.map(|t| t.unit).or(options.to);
    let to_volume = match target {
        Some(unit) => matches!(unit.size(system)?, Size::Milliliters(_)),
        None => !by_volume,
    };
    notes.extend(entry.notes);

    let name = entry.ingredient.join(", ");
    let found = if name.is_empty() || options.grams_per_cup.is_some() {
        None
    } else {
        Some(chart.find(&entry.ingredient, by_volume))
    };
    let mut row = Row { input: short(&entry.text), ..Row::default() };
    let mut density = None;
    match (options.grams_per_cup, found) {
        (Some(g), _) => {
            density = Some(g / options.system.cup_ml());
            row.ingredient = (!name.is_empty()).then(|| short(&name));
            row.source = Some(format!("your value: 1 {} = {g} g", options.system.cup_name()));
        }
        (None, Some(Ok((ingredient, more)))) => {
            if entry.unit == Unit::Stick && !ingredient.sticks {
                return Err(format!(
                    "{}: a stick is only known for butter and margarine (1/2 US cup). Enter cups or a weight.",
                    parse::quote(&row.input)
                ));
            }
            density = Some(ingredient.grams_per_ml);
            row.ingredient = Some(ingredient.name.into());
            row.source = Some(format!(
                "USDA SR Legacy, food {}: {}, {}",
                ingredient.fdc_id,
                ingredient.description,
                ingredient.weight()
            ));
            notes.extend(more);
            if ingredient.liquid && entry.unit == Unit::Ounce {
                notes.push(format!(
                    "{}: oz was read as weight. For a volume write \"fl oz\".",
                    parse::quote(&row.input)
                ));
            }
        }
        // Not needed from cups to ml or from oz to g.
        (None, Some(Err(_))) if by_volume == to_volume => {}
        (None, Some(Err(message))) => return Err(message),
        (None, None) if by_volume == to_volume => {}
        (None, None) => {
            return Err(format!(
                "{} needs an ingredient: a cup of flour weighs less than a cup of sugar. Write \"{} all-purpose flour\".",
                parse::quote(&row.input),
                row.input.chars().take(40).collect::<String>()
            ))
        }
    }
    if target == Some(Unit::Stick) && !row.ingredient.as_deref().is_some_and(|n| n == "butter" || n == "margarine") {
        return Err("Sticks are only for butter and margarine (1/2 US cup). Choose another unit.".into());
    }
    let (grams, ml) = match entry.size {
        Size::Grams(g) => (Some(g), density.map(|d| g / d)),
        Size::Milliliters(ml) => (density.map(|d| ml * d), Some(ml)),
    };
    let unit = target.unwrap_or(match ml {
        _ if !to_volume => Unit::Gram,
        Some(ml) if ml >= system.cup_ml() / 4.0 => Unit::Cup,
        Some(ml) if ml >= system.tablespoon_ml() => Unit::Tablespoon,
        _ => Unit::Teaspoon,
    });
    let value = match unit.size(system)? {
        Size::Grams(one) => grams.unwrap_or(f64::NAN) / one,
        Size::Milliliters(one) => ml.unwrap_or(f64::NAN) / one,
    };
    row.value = Some(round_small(value, 4, 6));
    row.unit = Some(unit.symbol());
    let mut shown = text(value, unit, by_volume != to_volume);
    // "to metric cups": say which cup, as the measures line names another one.
    if let Some(own) = entry.target.and_then(|t| t.system).filter(|_| to_volume && !unit.is_metric()) {
        shown = shown.replacen(' ', &format!(" {} ", own.adjective()), 1);
    }
    row.text = Some(shown);
    if matches!(unit, Unit::Cup | Unit::Tablespoon | Unit::Teaspoon) {
        row.spoons = ml.and_then(|ml| spoons(ml, system));
    }
    row.grams = grams.map(|g| round_small(g, 4, 6));
    row.milliliters = ml.map(|ml| round_small(ml, 4, 6));
    row.grams_per_us_cup = density.map(|d| round(d * US_CUP_ML, 2));
    row.grams_per_ml = density.map(|d| round(d, 4));
    Ok(row)
}

impl Output {
    /// Plain text for the page.
    pub fn report(&self) -> String {
        let mut out = format!("{}\n\n", self.summary);
        if let [row] = self.results.as_slice() {
            if let (Some(cup), Some(ml)) = (row.grams_per_us_cup, row.grams_per_ml) {
                out += &format!("Weight used: {cup} g per US cup{} ({} g per ml)\n", self.own_cup(ml), round(ml, 3));
            }
            if let Some(source) = &row.source {
                out += &format!("Source: {source}\n");
            }
        } else {
            out += &self.table();
            out.push('\n');
            let source = self.results.iter().find_map(|r| r.source.as_ref());
            match source {
                Some(s) if s.starts_with("your") => out += &format!("Weight used: {s}\n"),
                Some(_) => out += "Weights: USDA SR Legacy (April 2018)\n",
                None => {}
            }
        }
        out += &format!("Measures: {}\n", self.measures);
        let failed: Vec<&String> = self.results.iter().filter_map(|r| r.error.as_ref()).collect();
        if !failed.is_empty() {
            out += "\nNot converted:\n";
            for message in failed {
                out += &format!("- {message}\n");
            }
        }
        if !self.notes.is_empty() {
            out.push('\n');
            for note in &self.notes {
                out += &format!("Note: {note}\n");
            }
        }
        out.trim_end().to_string()
    }

    /// The same weight for the cup that was chosen, if that is another one.
    fn own_cup(&self, grams_per_ml: f64) -> String {
        match self.system {
            System::Us => String::new(),
            other => format!(", {} g per {}", round(grams_per_ml * other.cup_ml(), 1), other.cup_name()),
        }
    }

    fn table(&self) -> String {
        let mut rows = vec![["Input", "Result", "g per US cup"].map(String::from)];
        for r in &self.results {
            let density = r.grams_per_us_cup.map_or("-".into(), |g| g.to_string());
            rows.push([r.input.clone(), with_spoons(r), density]);
        }
        let width = |i: usize| rows.iter().map(|r| r[i].chars().count()).max().unwrap_or(0).min(80);
        let (a, b, c) = (width(0), width(1), width(2));
        let mut out = String::new();
        for [input, result, density] in &rows {
            out += format!("{input:<a$}  {result:<b$}  {density:>c$}").trim_end();
            out.push('\n');
        }
        out
    }
}
