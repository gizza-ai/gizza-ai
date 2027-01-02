//! Pure alcohol, UK units, US and Australian standard drinks and kcal for a list of drinks.
use gizza_ai_number_text::{fixed, plain, shorten};
use serde::Serialize;

mod list;
mod names;
mod number;
mod parse;
mod report;
mod sizes;
mod words;

use sizes::{Country, System};

pub const MAX_DRINKS: usize = 30;
/// Characters in one line, and in all of them.
pub const MAX_LINE: usize = 200;
pub const MAX_CHARS: usize = 5000;
pub const COUNTRIES: [&str; 4] = ["not_given", "uk", "us", "australia"];

/// g per ml at 20 °C, as in the formula for Australian labels.
const DENSITY: f64 = 0.789;
const ML_PER_UK_UNIT: f64 = 10.0;
/// NIAAA: 0.6 US fluid ounces.
const ML_PER_US_DRINK: f64 = 0.6 * sizes::US_FL_OZ;
const G_PER_AUSTRALIAN_DRINK: f64 = 10.0;
const KCAL_PER_G: f64 = 7.0;

pub const NOT_COVERED: &str = "Not worked out here: blood alcohol, whether someone is fit to drive, and what amount is safe.";

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub text: String,
    /// One result, or two if it is not known whether a pint is a UK or a US pint.
    pub results: Vec<Reading>,
    pub notes: Vec<String>,
    pub not_covered: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Reading {
    /// `UK` or `US` if there are two results, otherwise null.
    pub pints_read_as: Option<&'static str>,
    pub drinks: Vec<Row>,
    pub total: Amounts,
}

#[derive(Debug, Serialize)]
pub struct Row {
    /// Position in the input, from 1.
    pub drink: usize,
    pub name: Option<String>,
    /// How the line was read, without the name.
    pub read_as: String,
    pub count: u32,
    /// Of one.
    pub volume_ml: f64,
    pub abv_percent: f64,
    pub each: Amounts,
    /// All of this line: each × count.
    pub all: Amounts,
}

/// Rounded as in the text.
#[derive(Debug, Serialize)]
pub struct Amounts {
    pub alcohol_ml: f64,
    pub alcohol_g: f64,
    pub uk_units: f64,
    pub us_standard_drinks: f64,
    pub australian_standard_drinks: f64,
    pub kcal: f64,
    #[serde(skip)]
    shown: [String; 6],
}

/// This many decimals, but two digits for very small values, so that they do not become zero.
fn show(value: f64, decimals: usize) -> String {
    // 12 digits first: without the noise of the calculation a half is a half.
    let value: f64 = plain(value, 12).parse().unwrap_or(value);
    let small = if decimals == 0 { 9.5 } else { 0.095 };
    if value > 0.0 && value < small { plain(value, 2) } else { fixed(value, decimals) }
}

fn float(text: &str) -> f64 {
    text.parse().unwrap_or(0.0)
}

fn amounts(alcohol_ml: f64) -> Amounts {
    let grams = alcohol_ml * DENSITY;
    let shown = [
        show(alcohol_ml, 2),
        show(grams, 2),
        show(alcohol_ml / ML_PER_UK_UNIT, 2),
        show(alcohol_ml / ML_PER_US_DRINK, 2),
        show(grams / G_PER_AUSTRALIAN_DRINK, 2),
        show(grams * KCAL_PER_G, 0),
    ];
    Amounts {
        alcohol_ml: float(&shown[0]),
        alcohol_g: float(&shown[1]),
        uk_units: float(&shown[2]),
        us_standard_drinks: float(&shown[3]),
        australian_standard_drinks: float(&shown[4]),
        kcal: float(&shown[5]),
        shown,
    }
}

pub fn calculate(drinks: &str, country: &str) -> Result<Outcome, String> {
    let country = match country.trim().to_lowercase().as_str() {
        "" | "not_given" => Country::NotGiven,
        "uk" => Country::Uk,
        "us" => Country::Us,
        "australia" => Country::Australia,
        _ => return Err(format!("country must be one of: {}.", COUNTRIES.join(", "))),
    };
    if drinks.chars().count() > MAX_CHARS {
        return Err(format!("The list is longer than {MAX_CHARS} characters. Enter at most {MAX_DRINKS} lines at a time."));
    }
    let (lines, headings) = list::split(drinks);
    let mut notes: Vec<String> = headings.iter().map(|h| format!("The line \"{}\" was taken as a heading.", shorten(&h.replace('\t', " "), 60))).collect();
    if lines.is_empty() {
        return Err(format!("Enter at least one drink. {}", parse::EXAMPLE));
    }
    if lines.len() > MAX_DRINKS {
        return Err(format!("There are {} lines. Enter at most {MAX_DRINKS} at a time, and write equal drinks as one line, such as 3 x 330 ml at 4.5%.", lines.len()));
    }
    let mut read = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let found = if line.chars().count() > MAX_LINE {
            Err(format!("It is longer than {MAX_LINE} characters."))
        } else {
            parse::line(&list::cells(line), country)
        };
        let mut drink = found.map_err(|e| format!("Drink {} (\"{}\"): {e}", i + 1, shorten(&line.replace('\t', " "), 60)))?;
        for note in drink.notes.drain(..) {
            if !notes.contains(&note) {
                notes.push(note);
            }
        }
        read.push(drink);
    }

    let results = if read.iter().any(|d| d.size.is_open()) {
        vec![reading(&read, Some(System::Uk)), reading(&read, Some(System::Us))]
    } else {
        vec![reading(&read, None)]
    };
    let mut outcome = Outcome { text: String::new(), results, notes, not_covered: NOT_COVERED };
    outcome.text = report::text(&outcome);
    Ok(outcome)
}

fn reading(read: &[parse::Drink], pints: Option<System>) -> Reading {
    let mut total = 0.0;
    let drinks = read
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let (ml, size) = d.size.resolve(pints);
            let alcohol = ml * d.abv / 100.0;
            let all = alcohol * f64::from(d.count);
            total += all;
            let count = if d.count == 1 { String::new() } else { format!("{} × ", d.count) };
            let words: String = d.words.iter().map(|w| format!(" {w}")).collect();
            Row {
                drink: i + 1,
                name: d.name.clone(),
                read_as: format!("{count}{size}{words} at {}", d.strength),
                count: d.count,
                volume_ml: float(&plain(ml, 7)),
                abv_percent: float(&plain(d.abv, 7)),
                each: amounts(alcohol),
                all: amounts(all),
            }
        })
        .collect();
    Reading { pints_read_as: pints.map(System::name), drinks, total: amounts(total) }
}

#[cfg(test)]
mod tests;
