//! Splits a line into words and numbers with their units, and reads one number.
use gizza_ai_number_text::{read, shorten};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    G,
    Kg,
    Oz,
    Lb,
    Ml,
    L,
    Percent,
}

impl Unit {
    pub fn read(word: &str) -> Option<Unit> {
        let word = word.to_lowercase();
        Some(match word.strip_suffix('.').unwrap_or(&word) {
            "g" | "gr" | "gm" | "gms" | "gram" | "grams" | "gramme" | "grammes" => Unit::G,
            "kg" | "kgs" | "kilo" | "kilos" | "kilogram" | "kilograms" => Unit::Kg,
            "oz" | "ounce" | "ounces" => Unit::Oz,
            "lb" | "lbs" | "pound" | "pounds" => Unit::Lb,
            "ml" | "milliliter" | "milliliters" | "millilitre" | "millilitres" => Unit::Ml,
            "l" | "liter" | "liters" | "litre" | "litres" => Unit::L,
            "%" | "percent" | "pct" => Unit::Percent,
            _ => return None,
        })
    }

    /// The most, in grams, that a weight in this unit may be off by rounding: 1 kg is not "500 to 1500 g".
    pub fn rounding(self) -> f64 {
        match self {
            Unit::Oz => 0.05 * self.grams(),
            Unit::Lb => 0.005 * self.grams(),
            _ => 0.5,
        }
    }

    /// 1 lb = 453.59237 g exactly. Millilitres are for water only: 1 g each.
    pub fn grams(self) -> f64 {
        match self {
            Unit::G | Unit::Ml => 1.0,
            Unit::Kg | Unit::L => 1000.0,
            Unit::Oz => 28.349523125,
            Unit::Lb => 453.59237,
            Unit::Percent => 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Word(String),
    Number { value: f64, unit: Option<Unit>, raw: String },
}

/// Half of the last digit that was written: 0.5 for "67", 0.05 for "66.7".
pub fn half_step(raw: &str, value: f64) -> f64 {
    let digits = raw.split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '\''))).next().unwrap_or("").trim_end_matches(['.', ',', '\'']);
    let decimals = match digits.rfind(['.', ',']) {
        // 1,500 is a whole number
        Some(i) if digits[i..].starts_with('.') || value.fract() != 0.0 => digits.len() - i - 1,
        _ => 0,
    };
    0.5 * 0.1f64.powi(decimals as i32)
}

const MEASURES: [&str; 41] = [
    "cup", "cups", "tbsp", "tbsps", "tbs", "tablespoon", "tablespoons", "tsp", "tsps", "teaspoon", "teaspoons", "fl", "fluid", "pint", "pints",
    "quart", "quarts", "gallon", "gallons", "stick", "sticks", "pinch", "pinches", "dash", "handful", "handfuls", "packet", "packets", "sachet",
    "sachets", "pkg", "package", "packages", "cube", "cubes", "scoop", "scoops", "spoon", "spoons", "dl", "cl",
];

pub const USE_WEIGHTS: &str = "Write a weight in g, kg, oz or lb. The tool cooking-convert turns cups and spoons into grams.";

/// Spaces, dashes and marks that come along with copied text.
pub fn clean(text: &str) -> String {
    let hidden = |c: char| matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    text.chars()
        .filter(|c| !hidden(*c))
        .map(|c| match c {
            '\u{a0}' | '\u{202f}' | '\u{2009}' | '\u{2007}' | '\t' => ' ',
            '\u{2212}' | '\u{2013}' | '\u{2014}' | '\u{2010}' | '\u{2011}' => '-',
            '’' | '‘' => '\'',
            '％' => '%',
            c => c,
        })
        .collect()
}

pub fn lex(text: &str, notes: &mut Vec<String>) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = text.chars().collect();
    let digit = |i: Option<usize>| i.and_then(|i| chars.get(i)).is_some_and(char::is_ascii_digit);
    // "flour:500 g", but not "1:1"
    let spaced: String = chars
        .iter()
        .enumerate()
        .map(|(i, c)| match c {
            '=' => ' ',
            ':' if !(digit(i.checked_sub(1)) && digit(Some(i + 1))) => ' ',
            c => *c,
        })
        .collect();
    let parts: Vec<&str> = spaced.split_whitespace().map(|p| p.trim_matches([',', ';'])).filter(|p| !p.is_empty() && *p != "-").collect();
    let mut tokens: Vec<Token> = Vec::new();
    let mut i = 0;
    while i < parts.len() {
        let part = parts[i];
        i += 1;
        let shown = shorten(part, 30);
        if part.contains(['¼', '½', '¾', '⅓', '⅔', '⅛', '⅜', '⅝', '⅞']) {
            return Err(format!("\"{shown}\" is a fraction. Write it with a decimal point, such as 1.5 lb for one and a half."));
        }
        let number_start = |s: &str| s.starts_with(|c: char| c.is_ascii_digit()) || s.strip_prefix('.').is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()));
        if part.strip_prefix('-').is_some_and(number_start) {
            return Err(format!("\"{shown}\" is a negative number. Write amounts above 0, and put a space on both sides of a dash: flour - 500 g."));
        }
        if !number_start(part) {
            tokens.push(Token::Word(part.to_string()));
            continue;
        }
        let end = part.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '\''))).unwrap_or(part.len());
        let (run, suffix) = part.split_at(end);
        let run = run.trim_end_matches(['.', ',', '\'']);
        let next = parts.get(i).copied().unwrap_or("");
        let after_type = matches!(tokens.last(), Some(Token::Word(w)) if matches!(w.to_lowercase().as_str(), "type" | "typ" | "tipo" | "no" | "no."));
        // Flour types: 00 flour, type 550
        let spaced_number = matches!(tokens.last(), Some(Token::Number { unit: None, .. })) && run.len() == 3;
        if spaced_number && run.starts_with('0') {
            return Err(format!("\"{}\" has a space inside the number. Write it without, such as 1000 g.", shorten(&spaced, 30)));
        }
        if suffix.is_empty() && ((run.len() > 1 && run.bytes().all(|b| b == b'0') && Unit::read(next).is_none()) || (after_type && Unit::read(next).is_none())) {
            tokens.push(Token::Word(part.to_string()));
            continue;
        }
        // 7-grain flour
        if suffix.strip_prefix('-').is_some_and(|r| r.starts_with(char::is_alphabetic)) {
            tokens.push(Token::Word(part.to_string()));
            continue;
        }
        if suffix.starts_with('/') {
            return Err(format!("\"{shown}\" is a fraction. Write it with a decimal point, such as 1.5 lb for one and a half."));
        }
        if suffix.starts_with('-') || (suffix.is_empty() || Unit::read(suffix).is_some()) && matches!(next, "to" | "or") && parts.get(i + 1).copied().is_some_and(number_start) {
            return Err(format!("\"{shown}\" looks like a range. Write one amount, such as 500 g."));
        }
        let (unit, measure) = if suffix.is_empty() { (Unit::read(next), next) } else { (Unit::read(suffix), suffix) };
        let degrees = measure.to_lowercase();
        if unit.is_none() && (degrees.starts_with(['°', 'º', '℃', '℉']) || matches!(degrees.as_str(), "c" | "f" | "degree" | "degrees" | "deg" | "celsius" | "fahrenheit")) {
            let cups = if degrees == "c" { format!(" If it is a number of cups: {USE_WEIGHTS}") } else { String::new() };
            return Err(format!("\"{}\" looks like a temperature. Leave temperatures out, such as water 350 g.{cups}", shorten(&format!("{run} {measure}"), 30)));
        }
        if unit.is_none() && MEASURES.contains(&measure.to_lowercase().trim_end_matches('.')) {
            return Err(format!("\"{} {}\" is not a weight. {USE_WEIGHTS}", shorten(run, 20), shorten(measure, 20)));
        }
        if unit.is_none() && !suffix.is_empty() {
            return Err(format!("\"{shown}\" cannot be read. Write a number, its unit and the name with spaces, such as 500 g flour."));
        }
        if unit.is_some() && suffix.is_empty() {
            i += 1;
        }
        let value = number(run, unit, notes)?;
        let raw = match unit {
            Some(_) if suffix.is_empty() => format!("{run} {next}"),
            _ => part.to_string(),
        };
        tokens.push(Token::Number { value, unit, raw });
    }
    Ok(tokens)
}

/// One number. Where a comma or point can be for thousands or decimals, the unit decides or it is refused.
fn number(raw: &str, unit: Option<Unit>, notes: &mut Vec<String>) -> Result<f64, String> {
    let shown = shorten(raw, 20);
    let cannot = || format!("\"{shown}\" cannot be read as one number. Write it without separators for thousands and with a decimal point, such as 1250.5.");
    if raw.len() > 15 {
        return Err(format!("The number \"{shown}\" is too long. Write for example 1250.5."));
    }
    if raw.starts_with('0') && raw.as_bytes().get(1).is_some_and(u8::is_ascii_digit) {
        return Err(format!("\"{shown}\" begins with a zero, so a decimal point may be missing. Write for example 5 or 0.5."));
    }
    let found = read(raw).map_err(|_| cannot())?;
    let value = found.to_f64()?;
    if let Some(other) = &found.alternative {
        let comma = raw.contains(',');
        match unit {
            Some(Unit::G | Unit::Ml) if comma => notes.push(format!("\"{raw}\" was read as {}, with the comma for thousands.", found.plain)),
            Some(Unit::Kg | Unit::L | Unit::Oz | Unit::Lb | Unit::Percent) if !comma => {}
            _ => return Err(format!("\"{raw}\" can mean {value} or {other}. Write it without a separator for thousands and without zeros at the end.")),
        }
    } else if let Some((whole, decimals)) = raw.split_once(',').filter(|(w, d)| !w.contains('.') && !d.contains([',', '.'])) {
        if decimals.is_empty() || decimals.len() > if whole == "0" { 3 } else { 2 } {
            return Err(cannot());
        }
        notes.push(format!("\"{raw}\" was read as {value}, with a decimal comma."));
    }
    Ok(value)
}
