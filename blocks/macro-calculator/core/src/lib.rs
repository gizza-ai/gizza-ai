//! macro-calculator core: calories to grams of carbohydrate, protein and fat, and back.
//!
//! Energy per gram: the general Atwater factors, FAO Food and Nutrition Paper 77 (2003),
//! chapter 3: protein 4, carbohydrate 4, fat 9 and alcohol 7 kcal.
mod read;
mod show;
#[cfg(test)]
mod tests;

pub use read::{MAX_CHARS, MAX_MEALS};
use read::{Mass, KJ_PER_KCAL, PER_KG};
use show::{entered, list, num, round};

pub const MODES: [&str; 3] = ["percentages", "body-weight", "grams"];

/// Name, kcal per gram, and the acceptable distribution range for adults in percent of the
/// energy (Institute of Medicine, Dietary Reference Intakes, 2005).
type Kind = (&'static str, f64, Option<(f64, f64)>);
const CARBS: Kind = ("Carbohydrate", 4.0, Some((45.0, 65.0)));
const PROTEIN: Kind = ("Protein", 4.0, Some((10.0, 35.0)));
const FAT: Kind = ("Fat", 9.0, Some((20.0, 35.0)));
const ALCOHOL: Kind = ("Alcohol", 7.0, None);

/// Every argument as text; an empty one is not given.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input<'a> {
    pub mode: &'a str,
    pub calories: &'a str,
    pub carbs: &'a str,
    pub protein: &'a str,
    pub fat: &'a str,
    pub alcohol: &'a str,
    pub weight: &'a str,
    pub meals: &'a str,
}

/// Amounts are rounded to 2 decimals, the same in the text and in the fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Macro {
    pub name: &'static str,
    pub grams: f64,
    pub kcal: f64,
    /// Of the calorie target, or of the total for grams.
    pub percent: f64,
    pub grams_per_meal: f64,
    /// Lowest and highest percentage for adults, and whether `percent` is between them.
    pub adult_range: Option<(f64, f64)>,
    pub in_adult_range: Option<bool>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    /// The answer in one sentence.
    pub summary: String,
    /// Carbohydrate, protein, fat and, if given, alcohol.
    pub macros: Vec<Macro>,
    pub total_kcal: f64,
    pub total_kj: f64,
    pub meals: u32,
    pub kcal_per_meal: f64,
    pub calculation: Vec<String>,
    pub notes: Vec<String>,
}

pub fn calculate(input: &Input) -> Result<Answer, String> {
    let mode = match input.mode.trim() {
        "" => MODES[0],
        m => *MODES
            .iter()
            .find(|k| **k == m)
            .ok_or_else(|| format!("mode: \"{}\" is not one of {}.", gizza_ai_number_text::shorten(m, 40), MODES.join(", ")))?,
    };
    let meals = read::meals(input.meals)?;
    match mode {
        "grams" => from_grams(input, meals),
        "body-weight" => from_weight(input, meals),
        _ => from_percentages(input, meals),
    }
}

/// An argument that the mode does not use is an error: ignoring it would hide a mistake.
fn unused(mode: &str, fields: &[(&str, &str, &str)]) -> Result<(), String> {
    match fields.iter().find(|(name, value, _)| !(value.trim().is_empty() || *name == "alcohol" && value.trim() == "0")) {
        Some((name, _, why)) => Err(format!("{name}: leave this empty in mode \"{mode}\". {why}")),
        None => Ok(()),
    }
}

fn missing<'a>(fields: &[(&'a str, &str)]) -> Vec<&'a str> {
    fields.iter().filter(|(_, v)| v.trim().is_empty()).map(|(n, _)| *n).collect()
}

const NO_ALCOHOL: &str = "To plan with alcohol, subtract 7 kcal per gram of alcohol from the calories first.";

fn from_percentages(i: &Input, meals: u32) -> Result<Answer, String> {
    unused(MODES[0], &[
        ("weight", i.weight, "For protein per body weight, use mode \"body-weight\"."),
        ("alcohol", i.alcohol, NO_ALCOHOL),
    ])?;
    let mut notes = Vec::new();
    let fields = [("carbs", i.carbs), ("protein", i.protein), ("fat", i.fat)];
    let mut shares = Vec::new();
    for (name, text) in fields {
        if !text.trim().is_empty() {
            shares.push(read::percent(name, text, &mut notes)?);
        }
    }
    // 33.3 three times is 99.9, without the noise of the addition
    let exact = entered(shares.iter().sum());
    let sum: f64 = exact.parse().unwrap_or(f64::NAN);
    let gone = missing(&fields);
    if !gone.is_empty() {
        let hint = match gone[..] {
            [one] if sum <= 100.0 => format!(" The other two leave {}% for {one}.", entered(100.0 - sum)),
            _ => String::new(),
        };
        return Err(format!("{}: missing. Write carbs, protein and fat as percentages of the calories, such as 40%, 30% and 30%.{hint}", gone.join(", ")));
    }
    if !(99.0..=101.0).contains(&sum) {
        return Err(format!("The percentages add up to {exact}%, not 100%. Change carbs, protein or fat so that the sum is 100%."));
    }
    if i.calories.trim().is_empty() {
        return Err("calories: missing. Write the calories for a day, such as 2000 kcal or 8400 kJ.".into());
    }
    let kcal = read::calories(i.calories, &mut notes)?;
    if sum != 100.0 {
        notes.push(format!(
            "The percentages add up to {exact}%, not 100%. They were used as written, so the grams give {} kcal and not {} kcal.",
            num(kcal * sum / 100.0),
            num(kcal)
        ));
    }
    let rows: Vec<(Kind, f64, f64)> = [CARBS, PROTEIN, FAT].into_iter().zip(shares).map(|(k, p)| (k, kcal * p / 100.0 / k.1, p)).collect();
    let calculation = rows.iter().map(|(k, g, p)| format!("{}: {} kcal × {}% ÷ {} kcal/g = {} g", k.0, num(kcal), entered(*p), k.1, num(*g))).collect();
    Ok(finish(split_summary(kcal, &rows), &rows, meals, calculation, notes))
}

fn from_weight(i: &Input, meals: u32) -> Result<Answer, String> {
    unused(MODES[1], &[
        ("carbs", i.carbs, "Carbohydrate is calculated here: it gets the calories that protein and fat leave."),
        ("alcohol", i.alcohol, NO_ALCOHOL),
    ])?;
    let gone = missing(&[("calories", i.calories), ("weight", i.weight), ("protein", i.protein), ("fat", i.fat)]);
    if !gone.is_empty() {
        return Err(format!(
            "{}: missing. Write the calories (2500 kcal), the weight (80 kg), protein per body weight (2 g/kg) and fat as a percentage of the calories (25%).",
            gone.join(", ")
        ));
    }
    let mut notes = Vec::new();
    let kcal = read::calories(i.calories, &mut notes)?;
    let (weight, weight_unit) = read::weight(i.weight, &mut notes)?;
    let (dose, dose_unit) = read::per_weight(i.protein, &mut notes)?;
    let fat = read::percent("fat", i.fat, &mut notes)?;
    let base = if weight_unit == dose_unit { weight } else { weight * weight_unit.in_kg() / dose_unit.in_kg() };
    let protein = base * dose;
    let (protein_kcal, fat_kcal) = (protein * PROTEIN.1, kcal * fat / 100.0);
    let rest = kcal - protein_kcal - fat_kcal;
    if rest < -1e-9 * kcal {
        return Err(too_much(kcal, base, dose, dose_unit, fat));
    }
    let rest = rest.max(0.0);
    let rows = [
        (CARBS, rest / CARBS.1, rest / kcal * 100.0),
        (PROTEIN, protein, protein_kcal / kcal * 100.0),
        (FAT, fat_kcal / FAT.1, fat),
    ];
    let converted = if weight_unit == dose_unit { String::new() } else { format!(" (= {} {})", num(base), dose_unit.name()) };
    let calculation = vec![
        format!("Protein: {} {}{converted} × {} g/{} = {} g", entered(weight), weight_unit.name(), entered(dose), dose_unit.name(), num(protein)),
        format!("Fat: {} kcal × {}% ÷ 9 kcal/g = {} g", num(kcal), entered(fat), num(rows[2].1)),
        format!("Carbohydrate: ({} − {} − {}) kcal ÷ 4 kcal/g = {} g", num(kcal), num(protein_kcal), num(fat_kcal), num(rows[0].1)),
    ];
    Ok(finish(split_summary(kcal, &rows), &rows, meals, calculation, notes))
}

/// Protein and fat need more than the target. The advice is rounded so that it works.
fn too_much(kcal: f64, base: f64, dose: f64, unit: Mass, fat: f64) -> String {
    let protein_kcal = base * dose * PROTEIN.1;
    let left = 1.0 - fat / 100.0;
    let mut advice = Vec::new();
    if left > 0.0 {
        let needed = (protein_kcal / left + 1e-6).ceil();
        if needed <= read::KCAL.1 {
            advice.push(format!("raise the calories to at least {} kcal", num(needed)));
        }
        let most = ((kcal * left / PROTEIN.1 / base - 1e-9) * 100.0).floor() / 100.0;
        if most / unit.in_kg() >= PER_KG.0 {
            advice.push(format!("lower protein to at most {} g/{}", num(most), unit.name()));
        }
    }
    let most = ((1.0 - protein_kcal / kcal - 1e-9) * 100.0).floor();
    if most >= 0.0 {
        advice.push(format!("lower fat to at most {}%", num(most)));
    }
    let advice = if advice.is_empty() { "raise the calories and lower protein or fat".into() } else { advice.join(", or ") };
    format!(
        "Protein needs {} kcal ({} g) and fat {} kcal ({}%): together more than the {} kcal of the target, so nothing is left for carbohydrate. To fix it, {advice}.",
        num(protein_kcal),
        num(base * dose),
        num(kcal * fat / 100.0),
        entered(fat),
        num(kcal)
    )
}

fn from_grams(i: &Input, meals: u32) -> Result<Answer, String> {
    unused(MODES[2], &[
        ("calories", i.calories, "The calories are the result here. To split calories, use mode \"percentages\"."),
        ("weight", i.weight, "For protein per body weight, use mode \"body-weight\"."),
    ])?;
    let gone = missing(&[("carbs", i.carbs), ("protein", i.protein), ("fat", i.fat)]);
    if !gone.is_empty() {
        return Err(format!("{}: missing. Write the grams of carbs, protein and fat, such as 200 g, 150 g and 70 g, or 0 if there is none.", gone.join(", ")));
    }
    let mut notes = Vec::new();
    let mut amounts = vec![
        (CARBS, read::grams("carbs", i.carbs, &mut notes)?),
        (PROTEIN, read::grams("protein", i.protein, &mut notes)?),
        (FAT, read::grams("fat", i.fat, &mut notes)?),
    ];
    if !i.alcohol.trim().is_empty() {
        let alcohol = read::grams("alcohol", i.alcohol, &mut notes)?;
        if alcohol > 0.0 {
            amounts.push((ALCOHOL, alcohol));
            notes.push("The percentages are of the total with alcohol.".into());
        }
    }
    let total: f64 = amounts.iter().map(|(k, g)| k.1 * g).sum();
    if total <= 0.0 {
        return Err("All amounts are 0, so there are no calories to divide. Write at least one amount, such as 150 g of protein.".into());
    }
    let rows: Vec<(Kind, f64, f64)> = amounts.into_iter().map(|(k, g)| (k, g, k.1 * g / total * 100.0)).collect();
    let parts: Vec<String> = rows.iter().map(|(k, g, _)| format!("{} g {}", entered(*g), k.0.to_lowercase())).collect();
    let shares: Vec<String> = rows.iter().map(|(k, _, p)| format!("{}% {}", num(*p), k.0.to_lowercase())).collect();
    let summary = format!("{} give {} kcal: {}", list(&parts), num(total), list(&shares));
    let sum: Vec<String> = rows.iter().map(|(k, g, _)| format!("{} g × {}", entered(*g), k.1)).collect();
    let calculation = vec![format!("{} = {} kcal", sum.join(" + "), num(total))];
    Ok(finish(summary, &rows, meals, calculation, notes))
}

fn split_summary(kcal: f64, rows: &[(Kind, f64, f64)]) -> String {
    let parts: Vec<String> = rows.iter().map(|(k, g, _)| format!("{} g {}", num(*g), k.0.to_lowercase())).collect();
    format!("{} kcal a day: {}", num(kcal), list(&parts))
}

/// Rows are the kind, the grams and the percentage.
fn finish(summary: String, rows: &[(Kind, f64, f64)], meals: u32, calculation: Vec<String>, mut notes: Vec<String>) -> Answer {
    let each = f64::from(meals);
    let mut outside = false;
    let mut macros = Vec::new();
    for ((name, factor, range), grams, percent) in rows {
        // As shown: 35.001% is shown as 35% and is not above 35%.
        let percent = round(*percent);
        let inside = range.map(|(low, high)| (low..=high).contains(&percent));
        if let (Some((low, high)), Some(false)) = (range, inside) {
            outside = true;
            let side = if percent < *low { "below" } else { "above" };
            notes.push(format!("{name} is {}% of the calories, {side} the range for adults of {low} to {high}%.", num(percent)));
        }
        macros.push(Macro {
            name,
            grams: round(*grams),
            kcal: round(grams * factor),
            percent,
            grams_per_meal: round(grams / each),
            adult_range: *range,
            in_adult_range: inside,
        });
    }
    if outside {
        notes.push("The ranges for adults are the Acceptable Macronutrient Distribution Ranges (Institute of Medicine, 2005). They are for healthy adults in general, not personal advice.".into());
    }
    let total: f64 = rows.iter().map(|(k, g, _)| k.1 * g).sum();
    Answer {
        summary,
        macros,
        total_kcal: round(total),
        total_kj: round(total * KJ_PER_KCAL),
        meals,
        kcal_per_meal: round(total / each),
        calculation,
        notes,
    }
}
