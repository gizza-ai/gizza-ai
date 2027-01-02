//! Reads the wanted size: a dough weight, pieces of a weight, or a flour weight.
use crate::lex::{clean, lex, Token, Unit};
use crate::{MAX_GRAMS, MAX_PIECES};
use gizza_ai_number_text::{plain, shorten};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Size {
    Dough(f64),
    Pieces { count: u32, each: f64 },
    Flour(f64),
}

pub const FORMS: &str = "Write a dough weight (1800 g), pieces (6 x 250 g, or 6 balls of 250 g) or a flour weight (500 g flour)";

const PIECES: [&str; 24] = [
    "ball", "balls", "piece", "pieces", "loaf", "loaves", "pizza", "pizzas", "roll", "rolls", "bun", "buns", "baguette", "baguettes", "bagel", "bagels", "bread", "breads", "portion", "portions", "boule", "boules",
    "doughball", "doughballs",
];

/// Takes off what is harmless: quotes, the field's own name with a colon, one mark at the end, "about".
pub fn tidy(text: &str, names: &[&str], notes: &mut Vec<String>) -> String {
    let text = clean(text);
    let mut rest = unquote(text.trim());
    if let Some((name, after)) = rest.split_once(':') {
        if names.iter().any(|n| n.eq_ignore_ascii_case(name.trim())) {
            rest = unquote(after.trim());
        }
    }
    for word in ["about ", "around ", "approximately ", "approx. ", "approx ", "ca. ", "~"] {
        if rest.get(..word.len()).is_some_and(|start| start.eq_ignore_ascii_case(word)) {
            rest = rest[word.len()..].trim_start();
            notes.push(format!("\"{}\" was left out: the calculation is for exactly {}.", word.trim(), shorten(rest, 40)));
            break;
        }
    }
    rest.strip_suffix(['.', ',', '?']).unwrap_or(rest).trim_end().to_string()
}

fn unquote(text: &str) -> &str {
    [('"', '"'), ('\'', '\''), ('“', '”'), ('`', '`')]
        .iter()
        .find_map(|(open, close)| text.strip_prefix(*open)?.strip_suffix(*close))
        .map_or(text, str::trim)
}

/// The size, and the unit if it is oz or lb.
pub fn read(text: &str, imperial_recipe: bool, notes: &mut Vec<String>) -> Result<Option<(Size, Option<Unit>)>, String> {
    let text = tidy(text, &["make", "size", "dough", "dough weight", "amount", "yield"], notes);
    if text.is_empty() {
        return Ok(None);
    }
    let shown = shorten(&text, 40);
    let wrong = || format!("make: \"{shown}\" is not understood. {FORMS}.");
    if text.chars().count() > crate::MAX_FIELD {
        return Err(format!("make: the text is longer than {} characters. {FORMS}.", crate::MAX_FIELD));
    }
    let tokens = lex(&spread_x(&text), notes).map_err(|e| format!("make: {e}"))?;
    let mut numbers: Vec<(f64, Option<Unit>)> = Vec::new();
    // The words before, between and behind the numbers
    let mut words: Vec<Vec<String>> = vec![Vec::new()];
    for token in &tokens {
        match token {
            Token::Word(w) => words.last_mut().expect("never empty").push(w.to_lowercase()),
            Token::Number { value, unit, .. } => {
                if let (Some(Unit::Percent | Unit::Ml | Unit::L), _) = (unit, value) {
                    return Err(wrong());
                }
                // 2 lb 4 oz
                if let (Some((pounds, Some(Unit::Lb))), Some(Unit::Oz), true) = (numbers.last().copied(), unit, words.last().is_some_and(Vec::is_empty)) {
                    if *value < 16.0 {
                        numbers.pop();
                        words.pop();
                        numbers.push((pounds * 16.0 + value, Some(Unit::Oz)));
                        words.push(Vec::new());
                        continue;
                    }
                }
                numbers.push((*value, *unit));
                words.push(Vec::new());
            }
        }
    }
    let phrase = |i: usize, list: &[&str]| list.contains(&words[i].join(" ").as_str());
    let is_piece = |w: &String| PIECES.contains(&w.as_str());
    let imperial = |unit: Option<Unit>| unit.filter(|u| matches!(u, Unit::Oz | Unit::Lb));
    let pieces = |count: f64, each: f64, unit: Unit| -> Result<Option<(Size, Option<Unit>)>, String> {
        if count.fract() != 0.0 || count < 1.0 || count > f64::from(MAX_PIECES) {
            return Err(format!("make: the number of pieces is {}. It must be a whole number from 1 to {MAX_PIECES}.", plain(count, 6)));
        }
        let each = each * unit.grams();
        limit(each * count)?;
        Ok(Some((Size::Pieces { count: count as u32, each }, imperial(Some(unit)))))
    };
    match numbers[..] {
        [(value, unit)] => {
            let flour = (phrase(0, &["flour", "total flour"]) && words[1].is_empty()) || (words[0].is_empty() && phrase(1, &["flour", "of flour", "total flour", "flour total", "of total flour", "flour in total"]));
            let dough = (phrase(0, &["", "dough", "total", "total dough"]) && words[1].is_empty()) || (words[0].is_empty() && phrase(1, &["dough", "of dough", "total", "total dough", "dough total", "in total", "dough in total", "of dough in total"]));
            if unit.is_none() && words[0].is_empty() && !words[1].is_empty() && words[1].iter().all(|w| is_piece(w) || w == "dough") {
                return Err(format!("make: \"{shown}\" needs the weight of one piece, such as {} x 250 g.", plain(value, 6)));
            }
            if !flour && !dough {
                return Err(wrong());
            }
            let grams = match unit {
                Some(u) => value * u.grams(),
                None if imperial_recipe || value < 50.0 => return Err(format!("make: \"{shown}\" has no unit. {FORMS}.")),
                None => {
                    notes.push(format!("make has no unit, so {} was read as grams.", plain(value, 12)));
                    value
                }
            };
            limit(grams)?;
            Ok(Some((if flour { Size::Flour(grams) } else { Size::Dough(grams) }, imperial(unit))))
        }
        // 6 x 250 g, 6 dough balls of 250 g each, 6 250 g balls
        [(count, None), (each, Some(unit))] if words[0].is_empty() => {
            let linked = !words[1].is_empty() && words[1].iter().all(|w| is_piece(w) || matches!(w.as_str(), "x" | "of" | "at" | "@" | "dough"));
            let behind = words[2].iter().all(|w| is_piece(w) || matches!(w.as_str(), "each" | "apiece" | "a" | "per" | "dough"));
            let named = words[2].iter().any(is_piece);
            if behind && (linked || (words[1].is_empty() && named)) { pieces(count, each, unit) } else { Err(wrong()) }
        }
        // 250 g x 6
        [(each, Some(unit)), (count, None)] if words[0].is_empty() && phrase(1, &["x"]) && words[2].iter().all(|w| is_piece(w) || w == "dough") => pieces(count, each, unit),
        _ => Err(wrong()),
    }
}

fn limit(grams: f64) -> Result<(), String> {
    if grams < 1.0 {
        return Err(format!("make: the weight must be at least 1 g. {FORMS}."));
    }
    if grams > MAX_GRAMS {
        return Err(format!("make: this is more than the limit of 1000 kg. {FORMS}."));
    }
    Ok(())
}

/// "6x250 g" and "6×250 g" to "6 x 250 g".
fn spread_x(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        let before = chars[..i].iter().rev().find(|c| **c != ' ');
        let after = chars[i + 1..].iter().find(|c| **c != ' ');
        // Also behind a unit: 250g x 6 and 250gx6
        let sign = matches!(c, '×' | '*') || (matches!(c, 'x' | 'X') && before.is_some_and(|b| b.is_alphanumeric()) && after.is_some_and(char::is_ascii_digit));
        if sign { out.push_str(" x ") } else { out.push(c) }
    }
    out
}
