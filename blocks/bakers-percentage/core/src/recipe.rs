//! Reads the list of ingredients.
use crate::hydration::{is_word, percent_of, take_hydration, HYDRATION};
use crate::lex::{clean, half_step, lex, Token, Unit, USE_WEIGHTS};
use crate::role::{self, Role};
use crate::{MAX_ITEMS, MAX_NAME, MAX_RECIPE};
use gizza_ai_number_text::{plain, shorten};

#[derive(Clone, Debug)]
pub struct Item {
    /// With its remarks, such as "water (warm)".
    pub name: String,
    pub role: Role,
    pub moist: bool,
    /// Grams or percent, see [`Recipe::kind`].
    pub amount: f64,
    /// How far a weight can be off by rounding, in grams.
    pub rounding: f64,
    /// A percentage written next to a weight, and how far it can be off by rounding.
    pub stated: Option<(f64, f64)>,
    /// Water per 100 of flour, for a starter.
    pub hydration: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Weights,
    Percentages,
    /// The flour in grams (the value) and the rest in percent. The flour is then in percent too.
    FlourWeight(f64),
}

pub struct Recipe {
    pub items: Vec<Item>,
    pub kind: Kind,
    /// "hydration 70%" instead of "water 70%"
    pub says_hydration: bool,
    /// Oz or Lb if the recipe is written in one of them.
    pub imperial: Option<Unit>,
}

struct Line {
    shown: String,
    /// The name as it was written, and with its remarks.
    bare_name: String,
    name: String,
    role: Role,
    weight: Option<(f64, Unit)>,
    percent: Option<f64>,
    /// How far the weight (in grams) and the percentage can be off by rounding.
    rounding: (f64, f64),
    bare: Option<f64>,
    hydration: Option<f64>,
}

const EXAMPLE: &str = "Write one ingredient per line with its amount, such as flour 500 g or water 70%";

const REMARKS: [&str; 31] = [
    "warm", "lukewarm", "cold", "cool", "hot", "ice cold", "ice-cold", "room temperature", "at room temperature", "sifted", "melted", "softened", "soft", "fine", "instant", "dry", "active dry", "fresh",
    "ripe", "active", "bubbly", "mature", "fed", "beaten", "chopped", "toasted", "unsalted", "salted", "organic", "strong", "liquid at room temperature",
];

const HEADINGS: [&str; 29] = [
    "ingredient", "ingredients", "item", "name", "recipe", "formula", "dough", "bread", "pizza", "weight", "weights", "amount", "amounts", "quantity", "qty", "percent", "percentage", "percentages", "bakers",
    "baker", "s", "g", "gram", "grams", "in", "metric", "the", "for", "my",
];
const HEADING_UNITS: [&str; 9] = ["kg", "oz", "lb", "lbs", "ounces", "pounds", "kilograms", "ml", "l"];

/// Commas and bars between two ingredients or cells, not the comma in 1,000.
fn split_commas(line: &str) -> Vec<&str> {
    let bytes = line.as_bytes();
    let digit = |i: Option<&u8>| i.is_some_and(u8::is_ascii_digit);
    let mut parts = Vec::new();
    let (mut start, mut depth) = (0, 0i32);
    for (i, b) in bytes.iter().enumerate() {
        match b {
            b'(' => depth += 1,
            b')' => depth -= 1,
            b',' | b'|' if depth <= 0 && (*b == b'|' || !(i > 0 && digit(bytes.get(i - 1)) && digit(bytes.get(i + 1)))) => {
                parts.push(&line[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&line[start..]);
    parts.into_iter().map(str::trim).filter(|p| !p.is_empty()).collect()
}

/// If the text holds a number, and if it holds a word.
fn contents(text: &str) -> (bool, bool) {
    let Ok(tokens) = lex(text, &mut Vec::new()) else { return (true, false) };
    let words = tokens.iter().filter(|t| matches!(t, Token::Word(_))).count();
    (words < tokens.len(), words > 0)
}

/// "flour 1.5 kg water 1 kg" and "500 g flour 350 g water": names that are all known, each with one amount
/// on the same side. Any other line stays whole. Only for a recipe that is one line: under other lines,
/// "starter 200 g flour 100 g water 100 g" says what is in the starter.
fn take_apart(text: &str) -> Vec<String> {
    let whole = || vec![text.to_string()];
    let Ok(tokens) = lex(text, &mut Vec::new()) else { return whole() };
    let mut runs: Vec<(bool, String)> = Vec::new();
    for token in tokens {
        match (token, runs.last_mut()) {
            (Token::Word(w), Some((false, name))) => *name = format!("{name} {w}"),
            (Token::Word(w), _) => runs.push((false, w)),
            (Token::Number { unit: Some(_), raw, .. }, None | Some((false, _))) => runs.push((true, raw)),
            _ => return whole(),
        }
    }
    let known = |name: &str| role::by_name(name).is_some() && !HYDRATION.contains(&name.to_lowercase().as_str());
    if runs.len() < 4 || runs.len() % 2 == 1 || !runs.iter().all(|(amount, text)| *amount || known(text)) {
        return whole();
    }
    runs.chunks(2).map(|pair| format!("{} {}", pair[0].1, pair[1].1)).collect()
}

/// The text outside and inside brackets, in order. True for inside.
fn brackets(text: &str) -> Result<Vec<(bool, String)>, String> {
    let (mut pieces, mut rest, mut inside) = (Vec::new(), String::new(), None::<String>);
    let wrong = || format!("\"{}\": the brackets do not match. {EXAMPLE}.", shorten(text, 40));
    for c in text.chars() {
        match (c, &mut inside) {
            ('(', None) => {
                pieces.push((false, std::mem::take(&mut rest)));
                inside = Some(String::new());
            }
            (')', Some(group)) => {
                pieces.push((true, group.trim().to_string()));
                inside = None;
            }
            ('(' | ')', _) => return Err(wrong()),
            (c, Some(group)) => group.push(c),
            (c, None) => rest.push(c),
        }
    }
    pieces.push((false, rest));
    if inside.is_some() { Err(wrong()) } else { Ok(pieces) }
}

fn line(text: &str, notes: &mut Vec<String>) -> Result<Line, String> {
    let shown = shorten(text, 40);
    let mut mark = None;
    let mut says_liquid = false;
    let mut hydration = None;
    let mut rest = String::new();
    let mut remarks = Vec::new();
    for (inside, group) in brackets(text)? {
        rest.push(' ');
        if !inside {
            rest.push_str(&group);
            continue;
        }
        let lower = group.to_lowercase();
        says_liquid |= lower == "liquid";
        if let Some(role) = Role::from_mark(&lower) {
            if mark.replace(role).is_some_and(|old| old != role) {
                return Err(format!("\"{shown}\" has two marks. Keep one of {}.", role::MARKS));
            }
            continue;
        }
        if REMARKS.contains(&lower.as_str()) {
            remarks.push(group);
            continue;
        }
        let found = lex(&group, notes)?;
        let value = match &found[..] {
            [a, h] if is_word(Some(h), &["hydration", "hydrated"]) => percent_of(Some(a)),
            [h, a] if is_word(Some(h), &["hydration", "at"]) => percent_of(Some(a)),
            [at, a, h] if is_word(Some(at), &["at"]) && is_word(Some(h), &["hydration"]) => percent_of(Some(a)),
            // An amount, which keeps its place in the line
            [Token::Number { .. }] => {
                rest.push_str(&group);
                continue;
            }
            _ => None,
        };
        let Some(value) = value else {
            return Err(format!("\"({})\" is not understood. In brackets you can write {}, or the hydration of a starter: (100% hydration).", shorten(&group, 30), role::MARKS));
        };
        if hydration.replace(value).is_some() {
            return Err(format!("\"{shown}\" has two hydrations. Keep one."));
        }
    }
    let mut tokens = lex(&rest, notes)?;
    if let Some(value) = take_hydration(&mut tokens, &shown)? {
        if hydration.replace(value).is_some() {
            return Err(format!("\"{shown}\" has two hydrations. Keep one."));
        }
    }
    let about_hydration = if tokens.iter().any(|t| is_word(Some(t), &HYDRATION)) { format!(" {}", role::STARTER_FORM) } else { String::new() };
    let two = || format!("\"{shown}\" has more than one amount. Write one ingredient per line with one weight or one percentage, and without spaces inside a number.{about_hydration}");
    let (mut weight, mut percent, mut bare) = (None::<(f64, Unit)>, None, None);
    let mut name: Vec<String> = Vec::new();
    let mut pounds_at = None;
    let mut rounding = (0.0, 0.0);
    for (i, token) in tokens.into_iter().enumerate() {
        match token {
            Token::Word(w) => {
                if Unit::read(&w).is_some() {
                    return Err(format!("\"{shown}\": \"{w}\" stands without a number in front of it. {EXAMPLE}."));
                }
                name.push(w);
            }
            Token::Number { value, unit: None, .. } => {
                if bare.replace(value).is_some() {
                    return Err(two());
                }
            }
            Token::Number { value, unit: Some(Unit::Percent), raw } => {
                rounding.1 = half_step(&raw, value);
                if percent.replace(value).is_some() {
                    return Err(two());
                }
            }
            Token::Number { value, unit: Some(unit), raw } => match weight {
                None => {
                    rounding.0 = (half_step(&raw, value) * unit.grams()).min(unit.rounding());
                    weight = Some((value * unit.grams(), unit));
                    pounds_at = (unit == Unit::Lb).then_some(i);
                }
                // 1 lb 4 oz
                Some((pounds, _)) if unit == Unit::Oz && value < 16.0 && pounds_at.is_some_and(|at| at + 1 == i) => {
                    rounding.0 = (half_step(&raw, value) * unit.grams()).min(unit.rounding());
                    weight = Some((pounds + value * unit.grams(), Unit::Oz));
                    pounds_at = None;
                }
                Some(_) => return Err(two()),
            },
        }
    }
    if name.first().is_some_and(|w| w.eq_ignore_ascii_case("of")) {
        name.remove(0);
    }
    if name.last().is_some_and(|w| matches!(w.to_lowercase().as_str(), "at" | "@")) {
        name.pop();
        if hydration.is_none() && role::by_name(&name.join(" ")) == Some(Role::Starter) {
            return Err(format!("\"{shown}\": is this the amount or the hydration of the starter? {}", role::STARTER_FORM));
        }
    }
    if weight.is_none() && percent.is_none() && bare.is_none() {
        return Err(format!("\"{shown}\" has no amount. {EXAMPLE}. Leave out titles and sentences."));
    }
    if bare.is_some() && (weight.is_some() || percent.is_some()) {
        return Err(two());
    }
    let bare_name = name.join(" ");
    if bare_name.is_empty() {
        return Err(format!("\"{shown}\" has no ingredient name. {EXAMPLE}."));
    }
    let listed = role::by_name(&bare_name);
    // A liquid starter is a starter, and not water.
    if listed == Some(Role::Starter) && says_liquid {
        mark = None;
        notes.push(format!("\"{bare_name} (liquid)\" was counted as a liquid starter, with flour and water, and not as water."));
        remarks.push("liquid".into());
    }
    let name = remarks.iter().fold(bare_name.clone(), |name, remark| format!("{name} ({remark})"));
    if name.chars().count() > MAX_NAME {
        return Err(format!("The name \"{}\" is longer than {MAX_NAME} characters. {EXAMPLE}.", shorten(&name, 30)));
    }
    let role = mark.or(listed).ok_or_else(|| role::unknown(&shown, &bare_name) + &about_hydration)?;
    Ok(Line { shown, bare_name, name, role, weight, percent, rounding, bare, hydration })
}

/// The lines, with several ingredients on one line taken apart.
fn lines(text: &str, notes: &mut Vec<String>) -> Result<(Vec<Line>, bool), String> {
    let mut found = Vec::new();
    let mut unit_in_heading = false;
    let one_line = text.split(['\n', '\r', ';']).filter(|l| !l.trim().is_empty()).count() == 1;
    for raw in text.split(['\n', '\r', ';']) {
        let mut raw = raw.trim();
        for bullet in ["- ", "* ", "• ", "•", "· ", "□ ", "☐ "] {
            raw = raw.strip_prefix(bullet).unwrap_or(raw).trim_start();
        }
        raw = raw.trim_matches(['"', '`', '|', ',']).trim();
        raw = raw.strip_suffix('.').unwrap_or(raw);
        // The line under the heading of a table: |---|---|
        if raw.chars().all(|c| matches!(c, '-' | '|' | ' ' | ':' | '=' | '_')) {
            continue;
        }
        if let Some((first, after)) = raw.split_once(':') {
            if matches!(first.trim().to_lowercase().as_str(), "recipe" | "ingredients" | "dough" | "formula") && !after.trim().is_empty() {
                raw = after.trim();
            } else if role::by_name(first).is_none() && !contents(first).0 && contents(after) == (true, true) {
                return Err(format!("\"{}:\" looks like a title. Leave titles out and write only ingredients, such as flour 500 g, water 350 g.", shorten(first, 40)));
            }
        }
        if !raw.contains(|c: char| c.is_ascii_digit()) {
            let words = role::words(raw);
            if words.iter().all(|w| HEADINGS.contains(&w.as_str()) || HEADING_UNITS.contains(&w.as_str())) {
                unit_in_heading |= words.iter().any(|w| HEADING_UNITS.contains(&w.as_str()));
                notes.push(format!("\"{}\" was taken as a heading.", shorten(raw, 40)));
                continue;
            }
        }
        let parts = split_commas(raw);
        let parts: Vec<String> = if parts.len() > 1 && parts.iter().filter(|p| contents(p) == (true, true)).count() <= 1 {
            // "flour, 500 g, 100%" and "700 g water, lukewarm": at most one part is the name.
            let is_remark = |p: &str| REMARKS.contains(&p.to_lowercase().as_str());
            let amount_has_name = parts.iter().any(|p| contents(p) == (true, true));
            if let Some(unknown) = parts.iter().filter(|p| !contents(p).0 && !is_remark(p)).nth(usize::from(!amount_has_name)) {
                return Err(format!("\"{}\" in \"{}\" has no amount of its own. {EXAMPLE}, and leave out remarks.", shorten(unknown, 30), shorten(raw, 40)));
            }
            vec![parts.iter().map(|p| if is_remark(p) { format!("({p})") } else { p.to_string() }).collect::<Vec<_>>().join(" ")]
        } else if one_line && parts.len() == 1 {
            take_apart(parts[0])
        } else {
            parts.into_iter().map(str::to_string).collect()
        };
        for part in parts {
            if found.len() == MAX_ITEMS {
                return Err(format!("There are more than {MAX_ITEMS} ingredients. Leave out some lines."));
            }
            found.push(line(&part, notes)?);
        }
    }
    Ok((found, unit_in_heading))
}

pub fn read(text: &str, field_hydration: Option<f64>, notes: &mut Vec<String>) -> Result<Recipe, String> {
    if text.chars().count() > MAX_RECIPE {
        return Err(format!("The recipe is longer than {MAX_RECIPE} characters. {EXAMPLE}."));
    }
    let (mut lines, unit_in_heading) = lines(&clean(text), notes)?;
    if lines.is_empty() {
        return Err(format!("There is no recipe yet. {EXAMPLE}."));
    }
    let bare = lines.iter().filter(|l| l.bare.is_some()).count();
    if bare > 0 {
        units_for_bare(&mut lines, bare, unit_in_heading, notes)?;
    }
    if !lines.iter().any(|l| l.role == Role::Flour) {
        return Err("There is no flour in the recipe, and baker's percentages are percentages of the flour. Add it, such as flour 500 g or flour 100%. If an ingredient is a flour but is not counted as one, write (flour) behind it: Caputo Blue (flour) 500 g.".into());
    }

    own_line_hydration(&lines)?;
    let (mut items, mut imperial, mut says_hydration, mut water_ml, mut used_field) = (Vec::new(), None, false, false, false);
    for l in &lines {
        let (shown, role) = (&l.shown, l.role);
        if let Some((_, unit)) = l.weight {
            if matches!(unit, Unit::Ml | Unit::L) {
                if role != Role::Water {
                    return Err(format!("\"{shown}\" is a volume, and only a line with the name water can be in ml or l, at 1 g per ml. {USE_WEIGHTS}"));
                }
                water_ml = true;
            }
            if matches!(unit, Unit::Oz | Unit::Lb) && imperial != Some(Unit::Oz) {
                imperial = Some(unit);
            }
        }
        if let (Some(_), true) = (l.hydration, role != Role::Starter) {
            return Err(format!("\"{shown}\": only a starter has a hydration of its own. If this is a starter, write (starter) behind it. For the dough, give the water as an ingredient: water 70%."));
        }
        let hydration = match (l.hydration, field_hydration) {
            _ if role != Role::Starter => 0.0,
            (Some(h), _) => crate::check_hydration(h)?,
            (None, Some(h)) => {
                used_field = true;
                h
            }
            (None, None) if role::needs_hydration(&l.bare_name) => {
                return Err(format!("The hydration of \"{}\" is needed, because it is often not 100%. Write its water as a percentage of its flour in starter_hydration, such as 50 for a stiff one, or in the line: {} 200 g at 50%.", l.name, l.name));
            }
            (None, None) => 100.0,
        };
        let mut name = l.name.clone();
        if role == Role::Water && role::words(&name).iter().any(|w| w == "hydration") {
            if l.weight.is_some() {
                return Err(format!("\"{shown}\": hydration is a percentage. Write water with a weight, or hydration 70%."));
            }
            says_hydration = true;
            name = "water".into();
        }
        let amount = l.weight.map(|w| w.0).or(l.percent).unwrap_or(0.0);
        if amount <= 0.0 {
            return Err(format!("\"{shown}\" has an amount of 0. Leave this line out, or write an amount above 0."));
        }
        if l.percent.is_some_and(|p| p > crate::MAX_PERCENT) {
            return Err(format!("\"{shown}\" is more than {} percent of the flour, which is the limit. Check the amount.", crate::MAX_PERCENT));
        }
        items.push(Item { name, role, moist: role == Role::Other && role::is_moist(&l.bare_name), amount, rounding: l.rounding.0, stated: l.weight.and(l.percent).map(|p| (p, l.rounding.1)), hydration });
    }
    if field_hydration.is_some() && !used_field {
        notes.push(if lines.iter().any(|l| l.role == Role::Starter) { "starter_hydration was not used, because every starter has its own hydration in the recipe." } else { "starter_hydration was not used, because there is no starter in the recipe." }.into());
    }
    if water_ml {
        notes.push("Water in ml or l was counted as 1 g per ml.".into());
    }

    let flour = |l: &&Line| l.role == Role::Flour;
    let kind = if lines.iter().all(|l| l.weight.is_some()) {
        Kind::Weights
    } else if lines.iter().all(|l| l.weight.is_none()) {
        Kind::Percentages
    } else if lines.iter().all(|l| flour(&l) == l.weight.is_some()) {
        Kind::FlourWeight(items.iter().filter(|i| i.role == Role::Flour).map(|i| i.amount).sum())
    } else {
        let odd = lines.iter().find(|l| !flour(l) && l.weight.is_some()).or_else(|| lines.iter().find(|l| flour(l) && l.weight.is_none())).map_or("", |l| &l.shown);
        return Err(format!("The recipe mixes weights and percentages, at \"{odd}\". Write all amounts as weights or all as percentages. The flour alone can be a weight with percentages for the rest: flour 500 g, water 70%, salt 2%."));
    };
    if kind != Kind::Weights {
        percentages(&mut items, kind, notes)?;
    }
    Ok(Recipe { items, kind, says_hydration, imperial })
}

/// "hydration 70%" on a line of its own is the water of the dough. Next to a line for water it is that water
/// again or the hydration of the starter, and it must not be added to it.
fn own_line_hydration(lines: &[Line]) -> Result<(), String> {
    let says = |l: &&Line| l.role == Role::Water && role::words(&l.name).iter().any(|w| w == "hydration");
    let Some(line) = lines.iter().find(says) else { return Ok(()) };
    let wet = lines.iter().find(|l| l.role.is_wet() && !std::ptr::eq(*l, line));
    let shown = &line.shown;
    let starters = || lines.iter().filter(|l| l.role == Role::Starter);
    if starters().any(|l| l.hydration.is_none()) && (wet.is_some() || starters().any(|l| l.weight.is_some())) {
        return Err(format!("\"{shown}\" stands on its own. If it is the hydration of the starter, write it in the line of the starter or in starter_hydration. {} If it is the hydration of the dough, leave out the other water and write the starter in percent too.", role::STARTER_FORM));
    }
    match wet {
        Some(wet) => Err(format!("The recipe has \"{}\" and \"{shown}\". Hydration is the water as a percentage of the flour, so this counts water twice. Keep one of them.", wet.shown)),
        None => Ok(()),
    }
}

/// The flours to exactly 100, and a check for 0.7 instead of 70.
fn percentages(items: &mut [Item], kind: Kind, notes: &mut Vec<String>) -> Result<(), String> {
    let sum: f64 = items.iter().filter(|i| i.role == Role::Flour).map(|i| i.amount).sum();
    if kind == Kind::Percentages && (sum - 100.0).abs() > 0.5 {
        let names: Vec<&str> = items.iter().filter(|i| i.role == Role::Flour).map(|i| i.name.as_str()).collect();
        return Err(format!("The flour is {}% ({}), and all flours together must be 100%. Change the percentages, or write (flour) behind a flour that was not counted.", plain(sum, 6), names.join(", ")));
    }
    if kind == Kind::Percentages && (sum - 100.0).abs() > 1e-6 {
        notes.push(format!("The flours add up to {}% and were scaled to 100%.", plain(sum, 6)));
    }
    for item in items.iter_mut().filter(|i| i.role == Role::Flour) {
        item.amount *= 100.0 / sum;
    }
    let wet: f64 = items.iter().filter(|i| i.role == Role::Water).map(|i| i.amount).sum();
    if wet > 0.0 && wet < 3.0 {
        return Err(format!("The water is {}% of the flour, which is almost nothing. Write percentages as 70%, not as 0.7. Without water, leave the line out.", plain(wet, 4)));
    }
    for item in items.iter().filter(|i| i.amount < 0.1 && role::words(&i.name).iter().any(|w| w == "salt")) {
        let p = plain(item.amount, 4);
        notes.push(format!("{p}% salt is {} g per kg of flour. If you mean {}%, write it like that.", plain(item.amount * 10.0, 4), plain(item.amount * 100.0, 4)));
    }
    Ok(())
}

/// Numbers without any unit: flour 100 is percent, flour 1 is a fraction, and the rest is grams.
fn units_for_bare(lines: &mut [Line], bare: usize, unit_in_heading: bool, notes: &mut Vec<String>) -> Result<(), String> {
    let first = lines.iter().find(|l| l.bare.is_some()).map_or(String::new(), |l| l.shown.clone());
    if let Some(l) = lines.iter().find(|l| l.bare.is_some() && role::words(&l.name).iter().any(|w| matches!(w.as_str(), "egg" | "eggs" | "yolk" | "yolks"))) {
        return Err(format!("\"{}\" can be a number of eggs or a weight. Write the weight of the eggs without the shell, such as 50 g.", l.shown));
    }
    if bare < lines.len() || unit_in_heading {
        return Err(format!("\"{first}\" has no unit. Write g, kg, oz, lb or % behind every number."));
    }
    let flour: f64 = lines.iter().filter(|l| l.role == Role::Flour).filter_map(|l| l.bare).sum();
    let factor = if (flour - 100.0).abs() < 1e-9 {
        notes.push("There are no units, and the flour is 100, so the amounts were read as percentages. For weights, write g behind them.".into());
        Some(1.0)
    } else if (flour - 1.0).abs() < 1e-9 {
        notes.push("There are no units, and the flour is 1, so the amounts were read as parts of the flour: 0.7 is 70%. For weights, write the unit behind them.".into());
        Some(100.0)
    } else {
        notes.push("There are no units, so the amounts were read as grams. The percentages are the same for any unit.".into());
        None
    };
    for l in lines {
        let value = l.bare.take().unwrap_or(0.0);
        match factor {
            Some(f) => l.percent = Some(value * f),
            None => l.weight = Some((value, Unit::G)),
        }
    }
    Ok(())
}
