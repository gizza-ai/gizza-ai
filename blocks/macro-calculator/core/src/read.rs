//! Reads one value with its unit per field. Every other form is refused with an example.
use crate::show::num;
use gizza_ai_number_text::{read as number, shorten, Number};

/// Longest value of a field, in characters.
pub const MAX_CHARS: usize = 60;
pub const MAX_DECIMALS: usize = 4;
pub const KCAL: (f64, f64) = (100.0, 20_000.0);
pub const WEIGHT_KG: (f64, f64) = (25.0, 400.0);
pub const PER_KG: (f64, f64) = (0.1, 10.0);
pub const MAX_GRAMS: f64 = 3000.0;
pub const MAX_MEALS: u32 = 12;
pub const KJ_PER_KCAL: f64 = 4.184;
pub const KG_PER_LB: f64 = 0.453_592_37;

/// Spaces, percent signs, minus signs and apostrophes from copied text.
fn tidy(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .map(|c| match c {
            '\u{ff05}' => '%',
            '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' => '-',
            '\u{2019}' => '\'',
            c if c.is_whitespace() => ' ',
            c => c,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

struct Raw {
    number: Number,
    /// The digits as written.
    digits: String,
    /// Lower case, without spaces and without "per day".
    unit: String,
    /// The whole input, for messages.
    shown: String,
}

fn raw(field: &str, text: &str, example: &str) -> Result<Raw, String> {
    let text = tidy(text);
    let shown = shorten(&text, 40);
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{field}: \"{shown}\" is longer than {MAX_CHARS} characters. Write one value, such as {example}."));
    }
    let sign = text.len() - text.trim_start_matches(['-', '+']).len();
    let end = text.char_indices().find(|(i, c)| *i >= sign && !matches!(c, '0'..='9' | '.' | ',' | '\'')).map_or(text.len(), |(i, _)| i);
    let (digits, rest) = text.split_at(end);
    let rest = rest.trim();
    if !digits.contains(|c: char| c.is_ascii_digit()) {
        return Err(format!("{field}: \"{shown}\" does not start with a number. Write only the value, such as {example}."));
    }
    let several = || {
        if matches!(field, "carbs" | "protein" | "fat") {
            format!("{field}: \"{shown}\" has more than one number. The order of a ratio such as 40/30/30 is not fixed, so give each part its own field: carbs, protein and fat. Write one value here, such as {example}.")
        } else {
            format!("{field}: \"{shown}\" has more than one number. Write one value without spaces between the digits, such as {example}.")
        }
    };
    if rest.contains(|c: char| c.is_ascii_digit()) {
        return Err(several());
    }
    if digits.starts_with('-') {
        return Err(format!("{field}: \"{shown}\" is negative. Write a value such as {example}."));
    }
    let number = number(digits).map_err(|_| several())?;
    // `2000,000` is 2000 for the shared reader, and could be two million.
    if let (Some((whole, decimals)), false) = (digits.split_once(','), digits.contains('.')) {
        if decimals.len() > 2 && number.alternative.is_none() && number.plain.contains('.') && whole.trim_start_matches('0') != "" {
            return Err(format!("{field}: the comma in \"{shown}\" is in an unusual place. Write the number without separators, such as {example}."));
        }
    }
    let mut unit: String = rest.chars().filter(|c| *c != ' ').collect::<String>().to_lowercase();
    if field != "weight" {
        for day in ["/day", "perday", "aday", "/d"] {
            if let Some(u) = unit.strip_suffix(day).filter(|u| !u.is_empty()) {
                unit = u.to_string();
                break;
            }
        }
    }
    Ok(Raw { number, digits: digits.to_string(), unit, shown })
}

/// The reading of the number that fits the limits. A note tells about the other reading.
fn pick(field: &str, raw: &Raw, fits: impl Fn(f64) -> bool, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let n = &raw.number;
    let value = |plain: &str| plain.parse::<f64>().unwrap_or(f64::NAN);
    let other = n.alternative.as_deref().filter(|a| fits(value(a)));
    let chosen = match (fits(value(&n.plain)), other) {
        (true, other) => {
            if let (Some(_), Some(note)) = (other, &n.note) {
                notes.push(format!("{field}: {note}"));
            } else if raw.digits.contains(',') && !raw.digits.contains('.') && n.plain.split_once('.').is_some_and(|(_, d)| d.len() > 1) {
                notes.push(format!("{field}: \"{}\" was read as {}, with the comma as the decimal mark.", raw.digits, num(value(&n.plain))));
            }
            n.plain.as_str()
        }
        (false, Some(other)) => {
            notes.push(format!("{field}: \"{}\" was read as {other}, because {} is outside the limits.", raw.digits, num(value(&n.plain))));
            other
        }
        (false, None) => return Ok(None),
    };
    if chosen.split_once('.').is_some_and(|(_, d)| d.trim_end_matches('0').len() > MAX_DECIMALS) {
        return Err(format!("{field}: \"{}\" has more than {MAX_DECIMALS} decimals. Round it, for example to {}.", raw.shown, num(value(chosen))));
    }
    Ok(Some(value(chosen)))
}

/// The calorie target in kcal.
pub fn calories(text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let raw = raw("calories", text, "2000 kcal or 8400 kJ")?;
    let kj = match raw.unit.as_str() {
        "" | "kcal" | "kcals" | "cal" | "cals" | "calorie" | "calories" | "kilocalorie" | "kilocalories" => false,
        "kj" | "kilojoule" | "kilojoules" => true,
        _ => return Err(format!("calories: \"{}\" is not a number of kcal or kJ per day. Write for example 2000 kcal or 8400 kJ.", raw.shown)),
    };
    let factor = if kj { KJ_PER_KCAL } else { 1.0 };
    let fits = |v: f64| (KCAL.0..=KCAL.1).contains(&(v / factor));
    let Some(value) = pick("calories", &raw, fits, notes)? else {
        return Err(format!(
            "calories: \"{}\" is outside the limits. Write the calories for a day, from 100 to 20000 kcal (418.4 to 83680 kJ), such as 2000 kcal or 8400 kJ.",
            raw.shown
        ));
    };
    if kj {
        notes.push(format!("{} kJ is {} kcal (1 kcal = 4.184 kJ).", num(value), num(value / KJ_PER_KCAL)));
    } else if matches!(raw.unit.as_str(), "cal" | "cals") {
        notes.push(format!("\"{}\" was read as kilocalories (kcal), the calories on food labels.", raw.shown));
    } else if raw.unit.is_empty() && value > 6000.0 {
        notes.push(format!("\"{}\" was read as kcal. If it is in kilojoules, write {} kJ.", raw.shown, num(value).replace(',', "")));
    }
    Ok(value / factor)
}

/// A share of the calories, in percent.
pub fn percent(field: &str, text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let raw = raw(field, text, "30%")?;
    let signed = match raw.unit.as_str() {
        "" => false,
        "%" | "percent" | "pct" => true,
        "g" | "gram" | "grams" | "gr" => {
            return Err(format!("{field}: \"{}\" is in grams, and here {field} is a percentage of the calories, such as 30%. For grams of each, use mode \"grams\".", raw.shown));
        }
        u if field == "protein" && per_mass(u).is_some() => {
            return Err(format!("protein: \"{}\" is an amount per body weight. Use mode \"body-weight\" for that, or write a percentage of the calories, such as 30%.", raw.shown));
        }
        _ => return Err(format!("{field}: \"{}\" is not a percentage of the calories. Write for example 30%.", raw.shown)),
    };
    let Some(value) = pick(field, &raw, |v| (0.0..=100.0).contains(&v), notes)? else {
        return Err(format!("{field}: \"{}\" is above 100%. Write the share of the calories, such as 30%.", raw.shown));
    };
    if value > 0.0 && value <= 1.0 && !signed {
        let v = num(value);
        return Err(format!("{field}: \"{}\" can mean {v}% or {}%. Write it with the percent sign.", raw.shown, num(value * 100.0)));
    }
    if value > 0.0 && value < 1.0 {
        notes.push(format!("{field}: \"{}\" is less than one percent. For a share of {}, write {}%.", raw.shown, raw.digits, num(value * 100.0)));
    }
    Ok(value)
}

/// Grams of one macronutrient.
pub fn grams(field: &str, text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let raw = raw(field, text, if field == "alcohol" { "14 g" } else { "150 g" })?;
    match raw.unit.as_str() {
        "" | "g" | "gram" | "grams" | "gr" => {}
        "%" | "percent" | "pct" => {
            return Err(format!("{field}: \"{}\" is a percentage, and here {field} is in grams, such as 150 g. To split calories by percentages, use mode \"percentages\".", raw.shown));
        }
        u if field == "protein" && per_mass(u).is_some() => {
            return Err(format!("protein: \"{}\" is an amount per body weight, and here it is in grams, such as 150 g. To split calories by body weight, use mode \"body-weight\".", raw.shown));
        }
        "drink" | "drinks" => return Err(format!("{field}: \"{}\" is not in grams. Write the grams of pure alcohol, such as 14 g.", raw.shown)),
        _ => return Err(format!("{field}: \"{}\" is not a number of grams. Write for example 150 g.", raw.shown)),
    }
    pick(field, &raw, |v| (0.0..=MAX_GRAMS).contains(&v), notes)?
        .ok_or_else(|| format!("{field}: \"{}\" is above the limit of 3000 g. Write the grams for a day, such as 150 g.", raw.shown))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mass {
    Kg,
    Lb,
}

impl Mass {
    pub fn name(self) -> &'static str {
        if self == Mass::Kg { "kg" } else { "lb" }
    }
    pub fn in_kg(self) -> f64 {
        if self == Mass::Kg { 1.0 } else { KG_PER_LB }
    }
}

fn mass(unit: &str) -> Option<Mass> {
    match unit {
        "kg" | "kgs" | "kilo" | "kilos" | "kilogram" | "kilograms" => Some(Mass::Kg),
        "lb" | "lbs" | "pound" | "pounds" => Some(Mass::Lb),
        _ => None,
    }
}

/// `g/kg`, `grams per pound`, `g/kg body weight`
fn per_mass(unit: &str) -> Option<Mass> {
    let unit = ["ofbodyweight", "bodyweight", "bw"].iter().find_map(|b| unit.strip_suffix(b)).unwrap_or(unit);
    let rest = ["grams", "gram", "g"].iter().find_map(|g| unit.strip_prefix(g))?;
    rest.strip_prefix('/').or_else(|| rest.strip_prefix("per")).and_then(mass)
}

/// Body weight as written, with its unit.
pub fn weight(text: &str, notes: &mut Vec<String>) -> Result<(f64, Mass), String> {
    let raw = raw("weight", text, "80 kg or 176 lb")?;
    if raw.unit.is_empty() {
        return Err(format!("weight: \"{}\" has no unit. Write kg or lb after it, such as 80 kg or 176 lb.", raw.shown));
    }
    let Some(unit) = mass(&raw.unit) else {
        return Err(format!("weight: \"{}\" is not a weight in kg or lb. Write for example 80 kg or 176 lb (1 stone is 14 lb).", raw.shown));
    };
    let fits = |v: f64| (WEIGHT_KG.0..=WEIGHT_KG.1).contains(&(v * unit.in_kg()));
    match pick("weight", &raw, fits, notes)? {
        Some(v) => Ok((v, unit)),
        None => Err(format!("weight: \"{}\" is outside the limits of 25 to 400 kg (56 to 881 lb). Write for example 80 kg or 176 lb.", raw.shown)),
    }
}

/// Protein per kg or lb of body weight, as written.
pub fn per_weight(text: &str, notes: &mut Vec<String>) -> Result<(f64, Mass), String> {
    let raw = raw("protein", text, "2 g/kg or 0.9 g/lb")?;
    if raw.unit.is_empty() {
        return Err(format!("protein: \"{}\" has no unit. Write g/kg or g/lb after it, such as 2 g/kg or 0.9 g/lb of body weight.", raw.shown));
    }
    let Some(unit) = per_mass(&raw.unit) else {
        let other = match raw.unit.as_str() {
            "g" | "gram" | "grams" | "gr" => " For grams of each, use mode \"grams\".",
            "%" | "percent" | "pct" => " For percentages, use mode \"percentages\".",
            _ => "",
        };
        return Err(format!("protein: \"{}\" is not an amount per body weight. Write for example 2 g/kg or 0.9 g/lb.{other}", raw.shown));
    };
    let fits = |v: f64| (PER_KG.0..=PER_KG.1).contains(&(v / unit.in_kg()));
    match pick("protein", &raw, fits, notes)? {
        Some(v) => Ok((v, unit)),
        None => Err(format!(
            "protein: \"{}\" is outside the limits of 0.1 to 10 g/kg (0.05 to 4.5 g/lb). It is the protein for each kg or lb of body weight, not for the day. Write for example 2 g/kg or 0.9 g/lb.",
            raw.shown
        )),
    }
}

pub fn meals(text: &str) -> Result<u32, String> {
    let t = tidy(text);
    if t.is_empty() {
        return Ok(3);
    }
    t.parse::<u32>()
        .ok()
        .filter(|n| (1..=MAX_MEALS).contains(n) && !t.starts_with('+'))
        .ok_or_else(|| format!("meals: \"{}\" is not a whole number from 1 to {MAX_MEALS}. Write for example 3.", shorten(&t, 40)))
}
