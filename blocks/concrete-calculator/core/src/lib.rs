//! Concrete volume and bag count for slabs, footings and columns.
mod parse;
#[cfg(test)]
mod tests;

use parse::CUBIC_FOOT;
pub use parse::{MAX_CHARS, MAX_LENGTH, MIN_LENGTH};
use serde::Serialize;

pub const SHAPES: [&str; 5] = ["slab", "footing", "column", "round_column", "round_slab"];
pub const BAG_SIZES: [&str; 10] = ["auto", "80lb", "60lb", "50lb", "40lb", "90lb", "20kg", "25kg", "30kg", "40kg"];
pub const MAX_QUANTITY: f64 = 10_000.0;
pub const MAX_WASTE: f64 = 50.0;
pub const DEFAULT_WASTE: f64 = 10.0;
/// Cubic metres, for all pieces together with the waste.
pub const MAX_VOLUME: f64 = 1e7;
const CUBIC_YARD: f64 = 27.0 * CUBIC_FOOT;
const POUND: f64 = 0.45359237;
/// Kilograms per cubic metre: the usual 150 lb per cubic foot.
const DENSITY: f64 = 150.0 * POUND / CUBIC_FOOT;

/// Weight in pounds and yield in cubic feet: Quikrete, data sheet for concrete mix no. 1101.
const POUND_BAGS: [(&str, f64, f64); 5] = [("80lb", 80.0, 0.6), ("60lb", 60.0, 0.45), ("50lb", 50.0, 0.375), ("40lb", 40.0, 0.3), ("90lb", 90.0, 0.675)];
/// Weight in kilograms. Makers state 9 to 10 L for 20 kg; this is 9 L.
const KILO_BAGS: [(&str, f64); 4] = [("20kg", 20.0), ("25kg", 25.0), ("30kg", 30.0), ("40kg", 40.0)];
const LITRES_PER_KILO: f64 = 0.45;

#[derive(Default)]
pub struct Input<'a> {
    pub shape: &'a str,
    pub size: &'a str,
    /// Not a number (NaN) stands for text that is none.
    pub quantity: Option<f64>,
    pub waste_percent: Option<f64>,
    pub bag_size: &'a str,
    pub bag_yield: &'a str,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct BagCount {
    pub bag_size: String,
    pub count: u64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Concrete {
    pub summary: String,
    pub shape: String,
    /// How the size was read.
    pub size_read_as: String,
    pub quantity: u64,
    pub waste_percent: f64,
    /// For all pieces, with the waste.
    pub cubic_yards: f64,
    pub cubic_feet: f64,
    pub cubic_meters: f64,
    /// For all pieces, without the waste.
    pub net_cubic_yards: f64,
    pub net_cubic_feet: f64,
    pub net_cubic_meters: f64,
    /// Rounded up to a quarter.
    pub ready_mix_order: f64,
    pub ready_mix_unit: &'static str,
    pub bag_count: u64,
    /// None if only the yield is known.
    pub bag_size: Option<String>,
    pub bag_yield_cubic_feet: f64,
    pub bag_yield_liters: f64,
    pub other_bag_sizes: Vec<BagCount>,
    /// Of the finished concrete, without the waste.
    pub concrete_weight_lb: f64,
    pub concrete_weight_kg: f64,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Concrete {
    pub fn report(&self) -> &str {
        &self.report
    }
}

/// To 12 significant digits, to drop floating-point noise.
fn twelve(v: f64) -> f64 {
    format!("{v:.11e}").parse().unwrap_or(v)
}

/// Rounds up, but not because of noise: 288 / 0.6 is 480 bags, not 481.
fn up(v: f64) -> f64 {
    (v * (1.0 - 1e-12)).ceil()
}

fn commas(digits: &str) -> String {
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let mut text = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(c);
    }
    if fraction.is_empty() { text } else { format!("{text}.{fraction}") }
}

/// Two decimals, or three digits of a value below 1.
fn volume(v: f64) -> String {
    // A cubic yard can come out as 0.9999999999999998.
    let v = twelve(v);
    let places = if v < 1.0 && v > 0.0 { (-v.log10()).ceil().max(1.0) as usize + 2 } else { 2 };
    let step = 10_f64.powi(places as i32);
    // The factor lifts values that floating point stores just below a half.
    commas(&format!("{:.places$}", (v * step * (1.0 + 2e-15)).round() / step))
}

fn plain(v: f64) -> String {
    let text = commas(&format!("{v:.3}"));
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text }
}

fn weight(v: f64) -> String {
    if v >= 10.0 { commas(&format!("{:.0}", v.round())) } else { plain((v * 100.0).round() / 100.0) }
}

/// "80lb" as "80 lb".
fn spaced(bag: &str) -> String {
    let end = bag.find(|c: char| !c.is_ascii_digit()).unwrap_or(bag.len());
    let (n, unit) = bag.split_at(end);
    format!("{n} {unit}")
}

fn plural(n: u64, one: &str) -> String {
    if n == 1 { one.to_string() } else { format!("{one}s") }
}

/// Weight in kilograms and yield in cubic metres of a known bag.
fn bag(size: &str) -> Option<(f64, f64)> {
    POUND_BAGS.iter().find(|b| b.0 == size).map(|b| (b.1 * POUND, b.2 * CUBIC_FOOT))
        .or_else(|| KILO_BAGS.iter().find(|b| b.0 == size).map(|b| (b.1, b.1 * LITRES_PER_KILO / 1000.0)))
}

pub fn calculate(input: &Input) -> Result<Concrete, String> {
    let mut notes = Vec::new();
    let key = |s: &str| s.trim().chars().take(30).collect::<String>().to_lowercase();
    let shape = key(input.shape).replace([' ', '-'], "_");
    let (name, order, example, labels): (_, _, _, &[&str]) = match shape.as_str() {
        "slab" => ("slab", "length x width x thickness", "10 ft x 12 ft x 4 in", &[" long", " wide", " thick"]),
        "footing" => ("footing", "length x width x depth", "40 ft x 16 in x 8 in", &[" long", " wide", " deep"]),
        "column" => ("column", "side x side x height", "12 in x 12 in x 8 ft", &["", "", " high"]),
        "round_column" => ("round column", "diameter x height", "12 in x 4 ft", &[" in diameter", " high"]),
        "round_slab" => ("round slab", "diameter x thickness", "10 ft x 4 in", &[" in diameter", " thick"]),
        "" => return Err(format!("shape is missing. Use one of: {}.", SHAPES.join(", "))),
        _ => return Err(format!("shape: \"{shape}\" is not possible. Use one of: {}. A wall can be entered as a footing: length x thickness x height.", SHAPES.join(", "))),
    };
    let is_round = labels.len() == 2;

    let parts = parse::size(input.size, order, example, &mut notes)?;
    let by_area = shape == "slab" && parts.len() == 2 && parts[0].is_area && !parts[1].is_area;
    if !by_area {
        if parts.iter().any(|p| p.is_area) {
            return Err(format!("size: an area is only possible for a slab, as area x thickness, such as 200 sq ft x 4 in. For a {name}, enter {order}, such as {example}."));
        }
        if parts.len() != labels.len() {
            let read = parts.iter().map(|p| p.shown.as_str()).collect::<Vec<_>>().join(" x ");
            let hint = match (is_round, parts.len()) {
                (true, 3) => " For a rectangular one, change shape to slab, footing or column.",
                (false, 2) => " For a round one, change shape to round_column or round_slab.",
                _ => "",
            };
            return Err(format!("size: a {name} needs {} measurements: {order}, such as {example}. This has {}: {read}.{hint}", labels.len(), parts.len()));
        }
    }
    let quantity = input.quantity.unwrap_or(1.0);
    if !(1.0..=MAX_QUANTITY).contains(&quantity) || quantity.fract() != 0.0 {
        return Err("quantity must be a whole number from 1 to 10000, written without separators: how many pieces of this size.".into());
    }
    let waste = input.waste_percent.unwrap_or(DEFAULT_WASTE);
    if !(0.0..=MAX_WASTE).contains(&waste) {
        return Err("waste_percent must be a number from 0 to 50, such as 10 for 10% extra.".into());
    }
    if waste > 0.0 && waste < 1.0 {
        return Err(format!("waste_percent: {waste} could be {waste}% or {}%. Write the percentage as a whole number, such as 10 for 10%.", plain(waste * 100.0)));
    }
    if waste > 1.0 && waste < 2.0 {
        return Err(format!("waste_percent: {waste} could be {waste}% or a factor of {waste}, which is {}% extra. Write the percentage as a whole number, such as 10 for 10%.", plain((waste - 1.0) * 100.0)));
    }

    let sizes: Vec<f64> = parts.iter().map(|p| p.value).collect();
    let pieces_count = quantity as u64;
    let one = if is_round { std::f64::consts::PI / 4.0 * sizes[0] * sizes[0] * sizes[1] } else { sizes.iter().product() };
    let net = one * quantity;
    let total = net * (1.0 + waste / 100.0);
    if total > MAX_VOLUME {
        return Err("size: that is more than 10,000,000 cubic meters of concrete in total, which is the limit. Check the units.".into());
    }

    let last = &parts[parts.len() - 1];
    let read = &last.shown;
    match shape.as_str() {
        "slab" | "round_slab" => {
            let smallest = if by_area { f64::INFINITY } else { sizes[..sizes.len() - 1].iter().copied().fold(f64::INFINITY, f64::min) };
            if last.value > 0.6 || last.value > smallest {
                notes.push(format!("The last measurement is the thickness, so this slab is {read} thick. Check the order and the unit (' is feet, \" is inches)."));
            } else if last.value < 0.05 {
                notes.push(format!("{read} is thin for a slab. Ordinary concrete mix is for 2 in (50 mm) or more."));
            }
        }
        "round_column" if sizes[0] > sizes[1] => notes.push(format!("The diameter comes first, so this column is {} across and {read} high.", parts[0].shown)),
        _ => {}
    }

    let is_metric = parts.iter().all(|p| p.is_metric);
    let choice = key(input.bag_size).replace(' ', "");
    if !choice.is_empty() && !BAG_SIZES.contains(&choice.as_str()) {
        return Err(format!("bag_size: \"{choice}\" is not possible. Use one of: {}. For another bag, use auto and set bag_yield.", BAG_SIZES.join(", ")));
    }
    let chosen = Some(choice.as_str()).filter(|c| !matches!(*c, "" | "auto"));
    let own_yield = parse::bag_yield(input.bag_yield, &mut notes)?;
    let bag_name = match (chosen, &own_yield) {
        (Some(c), _) => Some(c),
        (None, Some(_)) => None,
        (None, None) => Some(if is_metric { "20kg" } else { "80lb" }),
    };
    let known = bag_name.and_then(bag);
    let per_bag = own_yield.as_ref().map(|y| y.0).or(known.map(|k| k.1)).unwrap_or(0.6 * CUBIC_FOOT);
    if let (Some(size), Some((kilos, usual)), Some((_, shown))) = (bag_name, known, &own_yield) {
        if !(1000.0..=3000.0).contains(&(kilos / per_bag)) {
            let usual = if size.ends_with("kg") { format!("{} L", plain(usual * 1000.0)) } else { format!("{} cu ft", plain(usual / CUBIC_FOOT)) };
            return Err(format!("bag_yield: {shown} is not possible for a bag of {}, which usually makes about {usual}. Check the bag size, the number and the unit.", spaced(size)));
        }
    }
    let count = up(total / per_bag) as u64;
    let others: Vec<BagCount> = match (bag_name, &own_yield) {
        (Some(name), None) => {
            let same: Vec<&str> = if name.ends_with("kg") { KILO_BAGS.iter().map(|b| b.0).collect() } else { POUND_BAGS.iter().map(|b| b.0).collect() };
            same.into_iter().filter(|b| *b != name).filter_map(|b| bag(b).map(|(_, y)| BagCount { bag_size: b.to_string(), count: up(total / y) as u64 })).collect()
        }
        _ => Vec::new(),
    };
    let (order_unit, order_size, order_shown) = if is_metric { ("cubic meters", 1.0, "m³") } else { ("cubic yards", CUBIC_YARD, "cu yd") };
    let ready_mix = up(total / order_size * 4.0) / 4.0;
    if total > CUBIC_YARD * (1.0 + 1e-9) {
        notes.push("For more than about 1 cubic yard (0.76 m³), delivered ready-mix is usually less work than bags.".into());
    }

    let both = |v: f64| {
        let (yards, metres) = (format!("{} cu yd", volume(v / CUBIC_YARD)), format!("{} m³", volume(v)));
        if is_metric { (metres, yards) } else { (yards, metres) }
    };
    let (need, converted) = both(total);
    let extra = if waste > 0.0 { format!(", with {}% extra for waste", plain(waste)) } else { ", with nothing extra for waste".into() };
    let bags = match (bag_name, &own_yield) {
        (Some(size), _) => format!("{} {} of {}", commas(&count.to_string()), plural(count, "bag"), spaced(size)),
        (None, _) => format!("{} {}", commas(&count.to_string()), plural(count, "bag")),
    };
    let yielding = match &own_yield {
        Some((_, shown)) => format!("{shown} per bag, as you entered"),
        None if bag_name.is_some_and(|b| b.ends_with("kg")) => format!("about {} L per bag", plain(per_bag * 1000.0)),
        None => format!("about {} cu ft per bag", plain(per_bag / CUBIC_FOOT)),
    };
    let size_read = if by_area {
        format!("{} × {read} thick", parts[0].shown)
    } else {
        parts.iter().zip(labels).map(|(p, l)| format!("{}{l}", p.shown)).collect::<Vec<_>>().join(" × ")
    };
    let pieces = if quantity == 1.0 { String::new() } else { format!("{} {}, each ", commas(&quantity.to_string()), plural(pieces_count, name)) };
    let summary = format!("You need {need} ({converted}) of concrete{extra}: {bags}, at {yielding}. Size read as: {pieces}{size_read}.");

    let mut report = format!("Concrete: {need} ({converted}){extra}\nBags: {bags}, at {yielding}\n");
    let mut capital = name.to_string();
    if let Some(first) = capital.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    report += &format!("\n- {capital}: {pieces}{size_read}");
    let (net_first, net_second) = both(net);
    report += &format!("\n- Without extra: {net_first} = {} cu ft = {net_second}", volume(net / CUBIC_FOOT));
    if quantity > 1.0 {
        report += &format!("\n- Each: {}", both(one).0);
    }
    report += &format!("\n- Ready-mix order: {} {order_shown}, rounded up to a quarter", plain(ready_mix));
    if !others.is_empty() {
        let list: Vec<String> = others.iter().map(|b| format!("{} × {}", commas(&b.count.to_string()), spaced(&b.bag_size))).collect();
        report += &format!("\n- Or in other bags: {}", list.join(", "));
    }
    let (pounds, kilos) = (net * DENSITY / POUND, net * DENSITY);
    report += &if is_metric { format!("\n- Weight of the concrete: about {} kg", weight(kilos)) } else { format!("\n- Weight of the concrete: about {} lb", weight(pounds)) };
    if !notes.is_empty() {
        report += "\n\nNotes";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }

    Ok(Concrete {
        summary,
        shape: shape.clone(),
        size_read_as: size_read,
        quantity: pieces_count,
        waste_percent: waste,
        cubic_yards: twelve(total / CUBIC_YARD),
        cubic_feet: twelve(total / CUBIC_FOOT),
        cubic_meters: twelve(total),
        net_cubic_yards: twelve(net / CUBIC_YARD),
        net_cubic_feet: twelve(net / CUBIC_FOOT),
        net_cubic_meters: twelve(net),
        ready_mix_order: ready_mix,
        ready_mix_unit: order_unit,
        bag_count: count,
        bag_size: bag_name.map(str::to_string),
        bag_yield_cubic_feet: twelve(per_bag / CUBIC_FOOT),
        bag_yield_liters: twelve(per_bag * 1000.0),
        other_bag_sizes: others,
        concrete_weight_lb: twelve(pounds),
        concrete_weight_kg: twelve(kilos),
        notes,
        report,
    })
}

/// A plain number from text, with or without a percent sign: None if empty, NaN if it is none.
pub fn number(text: &str) -> Option<f64> {
    let text = text.trim();
    let text = text.strip_suffix('%').map_or(text, str::trim_end);
    let is_plain = text.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-'));
    (!text.is_empty()).then(|| text.parse().ok().filter(|_| is_plain).unwrap_or(f64::NAN))
}
