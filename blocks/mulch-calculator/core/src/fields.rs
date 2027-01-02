//! Reads the depth, the bag size, the price and the density.
use crate::beds::{take_side, Side};
use crate::text::{clean, is_zero, q, short, tokens, unwrap, Range, Reader, Q};
use crate::units::{cubic_foot, length, take_volume, take_weight, Unit};
use crate::{fail, too_long, MAX_CHARS};
use num_traits::Zero;

fn prepared(field: &str, text: &str) -> Result<String, String> {
    too_long(field, text, MAX_CHARS)?;
    Ok(clean(text))
}

const DEPTH: &str = "one depth with its unit, such as 3 in, 7.5 cm or 0.25 ft";

pub fn depth(text: &str, notes: &mut Vec<String>) -> Result<Side, String> {
    let text = prepared("depth", text)?;
    let inner = unwrap(&text, &["depth"], notes);
    if inner.is_empty() {
        return Err(format!("depth is missing. Enter {DEPTH}."));
    }
    depth_side(inner, notes).map_err(|m| fail("depth", &text, &m, DEPTH))
}

fn depth_side(text: &str, notes: &mut Vec<String>) -> Result<Side, String> {
    if text.contains([';', '+']) {
        return Err("is more than one depth. Calculate beds with another depth on their own".into());
    }
    let range = Range { min: q(1, 1000), max: q(2, 1), text: "the depth must be from 1 mm to 2 m (6.56 ft)" };
    let tokens = tokens(text)?;
    let mut r = Reader::new(&tokens);
    let number = r.expect_number()?;
    if is_zero(number) {
        return Err("is zero".into());
    }
    if r.is_done() {
        return Err("has no unit. It could be inches or centimeters, so add in or cm".into());
    }
    let Some((mark, unit)) = r.word().and_then(|w| length(w).map(|u| (w, u))) else {
        r.leftover()?;
        return Err("has no unit".into());
    };
    r.skip(1);
    let side = take_side(number, unit, mark, &mut r, &range, notes)?;
    r.take_word(&["deep", "thick", "depth"]);
    r.leftover()?;
    range.check(&side.value)?;
    if mark == "'" {
        notes.push(format!("The depth was read as {}: the mark ' means feet. For inches write in or \".", side.shown));
    } else if side.value >= crate::units::foot() * q(2, 1) {
        notes.push(format!("A depth of {} is a lot for a bed. Check the unit.", side.shown));
    }
    Ok(side)
}

pub struct Bag {
    /// Cubic metres.
    pub volume: Q,
    pub shown: String,
    pub unit: Unit,
}

const BAG: &str = "the volume of one bag from its label, such as 2 cu ft, 1.5 cu ft or 50 L";

pub fn bag(text: &str, notes: &mut Vec<String>) -> Result<Option<Bag>, String> {
    let text = prepared("bag_size", text)?;
    let inner = unwrap(&text, &["bag", "bags", "bag size", "bag_size"], notes);
    if inner.is_empty() {
        return Ok(None);
    }
    bag_volume(inner, notes).map(Some).map_err(|m| fail("bag_size", &text, &m, BAG))
}

fn bag_volume(text: &str, notes: &mut Vec<String>) -> Result<Bag, String> {
    let range = Range { min: q(1, 1000), max: q(3, 1), text: "a bag must hold from 1 L to 3 m³ (0.04 to 105 cu ft)" };
    let tokens = tokens(text)?;
    let mut r = Reader::new(&tokens);
    let number = r.expect_number()?;
    if is_zero(number) {
        return Err("is zero".into());
    }
    if r.is_done() {
        return Err("has no unit. It could be cubic feet or liters, so add cu ft or L".into());
    }
    let Some(unit) = take_volume(&mut r, notes) else {
        return Err(match r.word() {
            Some("qt" | "qts" | "quart" | "quarts" | "gal" | "gallon" | "gallons") => "is in quarts or gallons, and those have several sizes. Look for cubic feet or liters on the bag".into(),
            _ if take_weight(&mut r).is_some() => "is a weight, and the same weight is another volume for each material. Look for the volume on the bag".into(),
            _ => r.leftover().err().unwrap_or_else(|| "has no unit".into()),
        });
    };
    let v = number.resolve(&unit.factor, unit.is_us, &range, notes)?;
    let _ = r.take_word(&["per"]) || r.take_sign(&['/']);
    r.take_word(&["bag", "bags"]);
    r.leftover()?;
    let volume = &v * &unit.factor;
    range.check(&volume)?;
    Ok(Bag { volume, shown: format!("{} {}", short(&v), unit.name), unit })
}

pub enum Per {
    Bag,
    Volume(Unit),
}

pub struct Price {
    pub value: Q,
    /// "$", "EUR " or empty, to put in front of the amount.
    pub currency: String,
    pub per: Per,
}

const PRICE: &str = "a price and what it is for, such as $4.50 per bag, 35 per cu yd or 60 per m3";

fn currency(reader: &mut Reader, found: &mut String) -> Result<(), String> {
    let sign = ['$', '€', '£', '¥', '₹'].into_iter().find(|c| reader.take_sign(&[*c]));
    let code = ["usd", "eur", "gbp", "cad", "aud", "nzd", "chf", "inr"].into_iter().find(|c| reader.take_word(&[c]));
    let text = sign.map(String::from).or(code.map(|c| format!("{} ", c.to_uppercase())));
    if let Some(text) = text {
        if !found.is_empty() {
            return Err("has two currencies".into());
        }
        *found = text;
    }
    Ok(())
}

pub fn price(text: &str, notes: &mut Vec<String>) -> Result<Option<Price>, String> {
    let text = prepared("price", text)?;
    let inner = unwrap(&text, &["price", "cost"], notes);
    if inner.is_empty() {
        return Ok(None);
    }
    price_per(inner, notes).map(Some).map_err(|m| fail("price", &text, &m, PRICE))
}

fn price_per(text: &str, notes: &mut Vec<String>) -> Result<Price, String> {
    // Reading 1,500 as 1.5 or the other way round would be a wrong cost, so the range allows both.
    let range = Range { min: q(1, 1000), max: q(100_000, 1), text: "a price must be from 0.001 to 100,000" };
    let tokens = tokens(text)?;
    let mut r = Reader::new(&tokens);
    let mut sign = String::new();
    currency(&mut r, &mut sign)?;
    let number = r.expect_number()?;
    currency(&mut r, &mut sign)?;
    let value = number.resolve(&q(1, 1), false, &range, notes)?;
    range.check(&value).map_err(|m| m.replace(". Check the unit", ""))?;
    if r.is_done() {
        return Err("does not say what it is for. Add per bag, per cu yd or per m3".into());
    }
    if !(r.take_word(&["per"]) || r.take_sign(&['/'])) {
        r.leftover()?;
    }
    let per = if r.take_word(&["bag"]) {
        Per::Bag
    } else if let Some(unit) = take_volume(&mut r, notes) {
        Per::Volume(unit)
    } else if take_weight(&mut r).is_some() {
        return Err("is a price by weight, which is not possible here. Enter the density, and multiply the weight in the result by this price".into());
    } else {
        r.leftover()?;
        return Err("does not say what it is for".into());
    };
    r.leftover()?;
    Ok(Price { value, currency: sign, per })
}

const DENSITY: &str = "the weight of one volume, such as 50 lb/cu ft, 1600 kg/m3, 1.4 tons per cu yd or 40 lb per bag";

/// In kilograms per cubic metre. The bag is for `40 lb per bag`.
pub fn density(text: &str, bag: &Bag, notes: &mut Vec<String>) -> Result<Option<(Q, String)>, String> {
    let text = prepared("density", text)?;
    let inner = unwrap(&text, &["density", "weight"], notes);
    if inner.is_empty() {
        return Ok(None);
    }
    weight_per(inner, bag, notes).map(Some).map_err(|m| fail("density", &text, &m, DENSITY))
}

fn weight_per(text: &str, bag: &Bag, notes: &mut Vec<String>) -> Result<(Q, String), String> {
    let range = Range { min: q(10, 1), max: q(5000, 1), text: "a density must be from 10 to 5,000 kg/m³ (0.62 to 312 lb/cu ft)" };
    let tokens = tokens(text)?;
    let mut r = Reader::new(&tokens);
    let number = r.expect_number()?;
    if r.is_done() {
        return Err("has no unit. It could be lb/cu ft or kg/m3".into());
    }
    let Some(mut weight) = take_weight(&mut r) else {
        r.leftover()?;
        return Err("has no unit of weight".into());
    };
    if !(r.take_word(&["per"]) || r.take_sign(&['/'])) {
        r.leftover()?;
        return Err("does not say for which volume this weight is".into());
    }
    let (volume, name) = if r.take_word(&["bag"]) {
        (bag.volume.clone(), format!("bag of {}", bag.shown))
    } else if r.take_word(&["cc", "ml"]) {
        (q(1, 1_000_000), "cm³".to_string())
    } else if let Some(unit) = take_volume(&mut r, notes) {
        if weight.name == "ton" && !unit.is_us {
            return Err("has a ton with a metric volume. Write t for 1000 kg, or US tons for 2,000 lb".into());
        }
        if weight.name == "t" && unit.is_us {
            notes.push("t was read as the metric tonne of 1000 kg (2,204.6 lb). For the US ton of 2,000 lb write US tons.".into());
        }
        (unit.factor, unit.name.to_string())
    } else {
        r.leftover()?;
        return Err("does not say for which volume this weight is".into());
    };
    r.leftover()?;
    if weight.name == "ton" {
        if name.starts_with("bag") {
            return Err("has a ton per bag. Write the weight of a bag in lb or kg".into());
        }
        notes.push("A ton was read as the US ton of 2,000 lb. For 1000 kg write t.".into());
        weight.name = "US tons";
    }
    let factor = &weight.factor / &volume;
    let v = number.resolve(&factor, weight.is_us, &range, notes)?;
    let density = &v * &factor;
    range.check(&density)?;
    debug_assert!(!density.is_zero());
    Ok((density, format!("{} {} per {name}", short(&v), weight.name)))
}

pub fn default_bag() -> Bag {
    let unit = Unit { name: "cu ft", factor: cubic_foot(), is_us: true };
    Bag { volume: cubic_foot() * q(2, 1), shown: crate::DEFAULT_BAG.into(), unit }
}
