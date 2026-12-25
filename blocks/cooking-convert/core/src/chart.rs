//! The ingredient chart and how names are looked up in it.
use std::collections::HashMap;
use std::sync::LazyLock;

use crate::parse::quote;
use crate::units::{Size, System, Unit};

const TEXT: &str = include_str!("chart.txt");

/// Read once.
pub static CHART: LazyLock<Chart> = LazyLock::new(Chart::load);

pub struct Ingredient {
    pub name: &'static str,
    pub fdc_id: &'static str,
    pub description: &'static str,
    amount: &'static str,
    measure: &'static str,
    grams: &'static str,
    /// Often measured by the fluid ounce, so "8 oz" needs a word.
    pub liquid: bool,
    /// Sold in US sticks.
    pub sticks: bool,
    pub grams_per_ml: f64,
}

impl Ingredient {
    /// `1 cup packed = 220 g`
    pub fn weight(&self) -> String {
        format!("{} {} = {} g", self.amount, self.measure, self.grams)
    }
}

pub struct Chart {
    pub ingredients: Vec<Ingredient>,
    /// Name in lookup form -> index, and whether the result says how it was read.
    names: HashMap<String, (usize, bool)>,
    /// Words of every name, its ingredient, and 2 for the name shown or 1 for another one.
    words: Vec<(Vec<String>, usize, u8)>,
}

/// Words that do not change the weight as far as the chart knows. They are dropped with a note.
const NO_EFFECT: [&str; 19] = [
    "organic", "unsalted", "salted", "softened", "melted", "cold", "warm", "divided", "at", "room", "temperature",
    "finely", "coarsely", "roughly", "freshly", "ripe", "pure", "optional", "level",
];
/// Parts after a comma that say what the ingredient is for or what is done with it later, by their first word.
const ASIDES: [&str; 9] = ["cut", "plus", "or", "for", "to", "as", "if", "optional", "divided"];
/// After a comma these can mean: measure first, then do this.
const PREPARED: [&str; 17] = [
    "chopped", "sliced", "diced", "grated", "shredded", "sifted", "mashed", "ground", "cubed", "halved", "slivered",
    "crumbled", "crushed", "cooked", "whipped", "pureed", "minced",
];
/// Too common to suggest an ingredient by.
const COMMON: [&str; 27] = [
    "raw", "dry", "dried", "fresh", "cooked", "whole", "chopped", "sliced", "ground", "white", "powder", "powdered",
    "unsweetened", "sweetened", "light", "dark", "of", "and", "with", "frozen", "grated", "shredded", "extract",
    "seed", "brown", "red", "yellow",
];

/// Lookup form: small letters, no accents or punctuation, singular words.
fn key(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            'é' | 'è' | 'ê' | 'ë' => plain.push('e'),
            'à' | 'â' | 'ä' => plain.push('a'),
            'ç' => plain.push('c'),
            'ñ' => plain.push('n'),
            '\'' | '’' | '\u{301}' => {}
            '&' => plain.push_str(" and "),
            c if c.is_alphanumeric() || c == '%' => plain.push(c),
            _ => plain.push(' '),
        }
    }
    plain.split_whitespace().map(singular).collect::<Vec<_>>().join(" ")
}

fn singular(word: &str) -> String {
    if let Some(stem) = word.strip_suffix("oes") {
        return format!("{stem}o");
    }
    if word.len() > 4 {
        if let Some(stem) = word.strip_suffix("ies") {
            return format!("{stem}y");
        }
    }
    match word.strip_suffix('s') {
        Some(stem) if word.len() > 3 && !stem.ends_with('s') => stem.into(),
        _ => word.into(),
    }
}

/// Every order of up to four parts, the given one first and the reverse one second.
fn orders(parts: &[&str]) -> Vec<Vec<usize>> {
    let n = parts.len();
    let mut all = vec![(0..n).collect::<Vec<_>>(), (0..n).rev().collect()];
    if (3..=4).contains(&n) {
        let mut open = vec![Vec::new()];
        while let Some(order) = open.pop() {
            if order.len() == n {
                all.push(order);
                continue;
            }
            open.extend((0..n).filter(|i| !order.contains(i)).map(|i| [order.as_slice(), &[i]].concat()));
        }
    }
    all
}

impl Chart {
    fn load() -> Chart {
        let mut chart = Chart { ingredients: Vec::new(), names: HashMap::new(), words: Vec::new() };
        for line in TEXT.lines().filter(|l| !l.starts_with('#')) {
            let fields: Vec<&'static str> = line.split('|').collect();
            let [name, fdc_id, description, amount, measure, grams, flags, others, noted] = fields[..] else {
                continue;
            };
            let word = measure.split([' ', ',']).next().unwrap_or_default();
            let unit = if word == "fl" { Unit::FluidOunce } else { Unit::from_word(word).unwrap_or(Unit::Cup) };
            // A test checks that every row has numbers and a volume here.
            let number = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
            let Ok(Size::Milliliters(ml)) = unit.size(System::Us) else { continue };
            let index = chart.ingredients.len();
            let names = std::iter::once((name, false))
                .chain(others.split(',').map(|n| (n, false)))
                .chain(noted.split(',').map(|n| (n, true)));
            for (n, with_note) in names.filter(|(n, _)| !n.is_empty()) {
                let key = key(n);
                let words = key.split(' ').map(String::from).collect();
                chart.words.push((words, index, if n == name { 2 } else { 1 }));
                chart.names.entry(key).or_insert((index, with_note));
            }
            chart.ingredients.push(Ingredient {
                name,
                fdc_id,
                description,
                amount,
                measure,
                grams,
                liquid: flags.contains('L'),
                sticks: flags.contains('S'),
                grams_per_ml: number(grams) / (number(amount) * ml),
            });
        }
        chart
    }

    /// Finds the ingredient; `parts` is the text between commas. `by_volume` is for the note about
    /// "walnuts, chopped". Returns the notes with it.
    pub fn find(&self, parts: &[String], by_volume: bool) -> Result<(&Ingredient, Vec<String>), String> {
        let text = parts.join(", ");
        let mut notes: Vec<String> = Vec::new();
        let mut kept: Vec<&str> = Vec::new();
        for (i, part) in parts.iter().enumerate() {
            let first = part.split_whitespace().next().unwrap_or_default().to_lowercase();
            if i > 0 && ASIDES.contains(&first.as_str()) {
                notes.push(format!("{} was ignored.", quote(part)));
            } else {
                kept.push(part);
            }
        }
        let found = self.lookup(&kept).or_else(|| {
            let mut dropped = Vec::new();
            let plain: Vec<String> = kept
                .iter()
                .map(|part| {
                    let part = key(part);
                    let (drop, keep): (Vec<&str>, Vec<&str>) =
                        part.split(' ').partition(|word| NO_EFFECT.contains(word));
                    dropped.extend(drop.iter().map(|w| w.to_string()));
                    keep.join(" ")
                })
                .filter(|part| !part.is_empty())
                .collect();
            let found = self.lookup(&plain.iter().map(String::as_str).collect::<Vec<_>>())?;
            notes.push(format!("Ignored, because the chart has no separate weight for it: {}.", quote(&dropped.join(" "))));
            Some(found)
        });
        let Some((index, with_note)) = found else { return Err(self.unknown(&text)) };
        let ingredient = &self.ingredients[index];
        if with_note {
            notes.insert(0, format!("{} was read as {}.", quote(&text), ingredient.name));
        }
        if by_volume && ingredient.name.starts_with("sifted ") && kept.iter().skip(1).any(|p| key(p) == "sifted") {
            return Err(format!(
                "{} can be measured before or after sifting. Enter \"powdered sugar\" (120 g per US cup) if it is measured first, or \"sifted powdered sugar\" (100 g).",
                quote(&text)
            ));
        }
        // Cream doubles in volume when it is whipped, so a note is not enough.
        if by_volume && ingredient.name.starts_with("whipped ") && kept.iter().skip(1).any(|p| key(p).contains("whipped")) {
            return Err(format!(
                "{} can be measured before or after whipping. Enter \"heavy cream\" (238 g per US cup) if it is measured first, or \"whipped heavy cream\" (120 g).",
                quote(&text)
            ));
        }
        let prepared = kept.iter().skip(1).any(|p| key(p).split(' ').any(|w| PREPARED.contains(&w)));
        if prepared && by_volume {
            notes.push(format!(
                "{} was read as {}, measured in that state. Many recipes mean the opposite by the comma: measure first, then prepare. In that case enter the ingredient as it is when measured.",
                quote(&text),
                ingredient.name
            ));
        }
        Ok((ingredient, notes))
    }

    fn lookup(&self, parts: &[&str]) -> Option<(usize, bool)> {
        orders(parts).iter().find_map(|order| {
            let text = order.iter().map(|&i| parts[i]).collect::<Vec<_>>().join(" ");
            self.names.get(&key(&text)).copied()
        })
    }

    fn unknown(&self, text: &str) -> String {
        let words = key(text);
        let words: Vec<&str> = words.split(' ').collect();
        let has = |w: &str| words.contains(&w);
        let own = "or set grams_per_cup to the weight of one cup from the package or the recipe";
        if words == ["cornflour"] || words == ["corn", "flour"] {
            return format!(
                "{} is cornstarch in the UK and ground corn in the US. Enter \"cornstarch\", \"masa harina\" or \"whole-grain corn flour\".",
                quote(text)
            );
        }
        if has("salt") && ["kosher", "sea", "flaky", "flake", "coarse", "rock"].iter().any(|w| has(w)) {
            return format!(
                "{} is not in the ingredient chart: a cup of coarse salt can weigh half as much as table salt, depending on the brand. Enter \"table salt\", {own}.",
                quote(text)
            );
        }
        if has("sifted") {
            return format!(
                "{} is not in the ingredient chart, which only has \"sifted powdered sugar\". \"1 cup flour, sifted\" usually means that it is measured first and then sifted: enter it without \"sifted\". For flour sifted before measuring, {}.",
                quote(text),
                own.trim_start_matches("or ")
            );
        }
        // How well each ingredient fits, by its best name: all words of the input, or some.
        let mut score = vec![(0usize, 0u8); self.ingredients.len()];
        for (name, index, weight) in &self.words {
            let shared = |w: &&str| name.iter().any(|n| n == w);
            let all = if words.iter().all(shared) { *weight } else { 0 };
            let some = words.iter().filter(|w| !COMMON.contains(w) && !NO_EFFECT.contains(w) && shared(w)).count();
            let best = &mut score[*index];
            *best = (best.0.max(some), best.1.max(all));
        }
        let best = score.iter().map(|s| s.1).max().unwrap_or(0);
        let mut names: Vec<usize> = (0..score.len()).filter(|&i| best > 0 && score[i].1 == best).collect();
        let several = !names.is_empty();
        if !several {
            names = (0..score.len()).filter(|&i| score[i].0 > 0).collect();
            names.sort_by_key(|&i| std::cmp::Reverse(score[i].0));
        }
        let shown: Vec<String> = names.iter().take(8).map(|&i| self.ingredients[i].name.to_string()).collect();
        let more = if names.len() > 8 { format!(" and {} more", names.len() - 8) } else { String::new() };
        if several && names.len() == 1 {
            format!("{} is not exact enough. Enter \"{}\" if you mean that, {own}.", quote(text), shown[0])
        } else if several {
            format!("{} is not exact enough. Enter one of: {}{more}.", quote(text), shown.join(", "))
        } else if shown.is_empty() {
            format!("{} is not in the ingredient chart. Check the spelling, {own}.", quote(text))
        } else {
            format!(
                "{} is not in the ingredient chart. Similar: {}{more}. Enter one of these if it is the same, {own}.",
                quote(text),
                shown.join(", ")
            )
        }
    }
}
