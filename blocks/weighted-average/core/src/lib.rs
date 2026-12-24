//! Weighted average of value and weight pairs, in exact decimal arithmetic.
mod number;
mod parse;
#[cfg(test)]
mod tests;

use num_bigint::{BigInt, Sign};
use number::{divide, place_point, pow10, trim_zeros, Decimal, Unit};
pub use parse::HINT;

pub const MAX_CHARS: usize = 500_000;
pub const MAX_ITEMS: usize = 10_000;
/// Items listed in the result.
pub const MAX_LISTED: usize = 100;
/// Items written out in the calculation line.
const MAX_WRITTEN: usize = 8;
pub const MAX_DECIMALS: u32 = 15;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Order {
    Auto,
    ValueFirst,
    WeightFirst,
}

/// What a comma directly between two digits means.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Comma {
    Auto,
    Separator,
    Thousands,
    Decimal,
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub order: Order,
    pub comma: Comma,
    /// None: as many as needed, see `automatic`.
    pub decimals: Option<u32>,
}

impl Options {
    pub fn new(order: &str, comma: &str, decimals: Option<f64>) -> Result<Self, String> {
        Ok(Options {
            order: match order.trim() {
                "" | "auto" => Order::Auto,
                "value-first" => Order::ValueFirst,
                "weight-first" => Order::WeightFirst,
                _ => return Err("order must be auto, value-first or weight-first.".into()),
            },
            comma: match comma.trim() {
                "" | "auto" => Comma::Auto,
                "separator" => Comma::Separator,
                "thousands" => Comma::Thousands,
                "decimal" => Comma::Decimal,
                _ => return Err("comma must be auto, separator, thousands or decimal.".into()),
            },
            decimals: match decimals {
                None => None,
                Some(d) if d.fract() == 0.0 && (0.0..=MAX_DECIMALS as f64).contains(&d) => Some(d as u32),
                Some(_) => {
                    return Err(format!("decimals must be a whole number from 0 to {MAX_DECIMALS}, or empty for automatic."))
                }
            },
        })
    }
}

#[derive(Debug)]
pub struct Item {
    pub label: String,
    /// As text with the unit.
    pub value: String,
    pub weight: String,
    /// Percent of the total weight, rounded to 2 decimals, without the % sign.
    pub share: String,
    /// Value × share: what the item adds to the average.
    pub contribution: String,
}

#[derive(Debug)]
pub struct Average {
    /// Without its unit.
    pub average: String,
    /// With its unit.
    pub text: String,
    pub rounded: bool,
    pub total_weight: String,
    pub calculation: String,
    /// Plain average with equal weights, with its unit.
    pub simple_average: String,
    pub count: usize,
    /// At most MAX_LISTED.
    pub items: Vec<Item>,
    pub notes: Vec<String>,
}

/// For labels and messages: at most 60 characters.
pub(crate) fn shorten(s: &str) -> String {
    match s.char_indices().nth(60) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// num / den for display. Automatic: 4 decimals, more for a small number until it has
/// 4 significant digits, without trailing zeros.
fn show(num: &BigInt, den: &BigInt, decimals: Option<u32>) -> (String, bool) {
    if let Some(d) = decimals {
        return divide(num, den, d);
    }
    let mut d = 4;
    // 10^d × |num| ÷ den has 4 digits before the point once d is large enough.
    while num.sign() != Sign::NoSign && d < 80 && BigInt::from(num.magnitude().clone()) * pow10(d) < den * 1000 {
        d += 1;
    }
    let (text, exact) = divide(num, den, d);
    (trim_zeros(text), exact)
}

/// Sum of a column as units and scale.
fn sum<'a>(numbers: impl Iterator<Item = &'a Decimal> + Clone) -> Decimal {
    let scale = numbers.clone().map(|n| n.scale).max().unwrap_or(0);
    Decimal { units: numbers.map(|n| n.at_scale(scale)).sum(), scale }
}

pub fn weighted_average(data: &str, options: Options) -> Result<Average, String> {
    let parse::Table { rows, mut notes } = parse::parse(data, options.order, options.comma)?;
    let decimals = options.decimals;
    let (value_unit, weight_unit) = (rows[0].value.unit, rows[0].weight.unit);

    let total = sum(rows.iter().map(|r| &r.weight.value));
    let total_text = weight_unit.on(&trim_zeros(total.plain()));
    let negative = rows.iter().filter(|r| r.weight.value.is_negative()).count();
    if total.is_zero() || total.is_negative() {
        return Err(if negative == 0 {
            "All weights are 0. At least one item needs a weight above 0.".into()
        } else {
            format!("The weights add up to {total_text}, but the total must be above 0. Check the negative weights.")
        });
    }
    let values = sum(rows.iter().map(|r| &r.value.value));
    // Everything below is an exact fraction: products / total, with
    // products = sum of value units × weight units.
    let products: BigInt =
        rows.iter().map(|r| r.value.value.at_scale(values.scale) * r.weight.value.at_scale(total.scale)).sum();
    let average_den = &total.units * pow10(values.scale);
    let (average, exact) = show(&products, &average_den, decimals);
    let text = value_unit.on(&average);

    let count = rows.len();
    let (simple, _) = show(&values.units, &(BigInt::from(count) * pow10(values.scale)), decimals);

    // A percent sign on one side divides the product by 100; on both, the product is
    // a percentage itself: 8% × 60% = 4.8%.
    let percent = [value_unit, weight_unit].contains(&Unit::Percent);
    let product_scale = values.scale + total.scale + if percent { 2 } else { 0 };
    let product_unit = match (value_unit, weight_unit) {
        (Unit::Percent, w) => w,
        (v, Unit::Percent | Unit::None) => v,
        (Unit::None, w) => w,
        _ => Unit::None,
    };
    let product_text = product_unit.on(&trim_zeros(place_point(&products, product_scale)));
    let terms = if count <= MAX_WRITTEN {
        let of = |r: &parse::Row| {
            let wrap = |s: String| if s.starts_with('-') { format!("({s})") } else { s };
            format!("{} × {}", wrap(value_unit.on(&r.value.value.plain())), wrap(weight_unit.on(&r.weight.value.plain())))
        };
        format!("({}) ÷ {total_text} = ", rows.iter().map(of).collect::<Vec<_>>().join(" + "))
    } else {
        "sum of value × weight ÷ total weight = ".into()
    };
    let calculation = format!("{terms}{product_text} ÷ {total_text} {} {text}", if exact { "=" } else { "≈" });

    let items = rows
        .iter()
        .take(MAX_LISTED)
        .map(|r| {
            let weight = r.weight.value.at_scale(total.scale);
            let product = r.value.value.at_scale(values.scale) * &weight;
            Item {
                label: shorten(&r.label),
                value: value_unit.on(&r.value.value.plain()),
                weight: weight_unit.on(&r.weight.value.plain()),
                share: trim_zeros(divide(&(weight * 100), &total.units, 2).0),
                contribution: value_unit.on(&show(&product, &average_den, decimals).0),
            }
        })
        .collect();

    let zero = rows.iter().filter(|r| r.weight.value.is_zero()).count();
    let items_have = |n: usize| if n == 1 { "1 item has".to_string() } else { format!("{n} items have") };
    if negative > 0 {
        notes.push(format!("{} a negative weight, as for a short position. The average can then lie outside the range of the values.", items_have(negative)));
    }
    if zero > 0 {
        notes.push(format!("{} a weight of 0 and no effect on the weighted average.", items_have(zero)));
    }
    if let Some(full) = near_full(&total, weight_unit) {
        notes.push(format!(
            "The weights add up to {total_text}, not {full}. The average is over the weights entered: the sum was divided by {total_text}."
        ));
    }
    if count == 1 {
        notes.push("There is only one item, so the average is its value.".into());
    }
    if count > MAX_LISTED {
        notes.push(format!("Only the first {MAX_LISTED} of {count} items are listed. The average uses all of them."));
    }
    Ok(Average {
        average,
        text,
        rounded: !exact,
        total_weight: total_text,
        calculation,
        simple_average: value_unit.on(&simple),
        count,
        items,
        notes,
    })
}

/// The total the weights probably should have, if they miss it: 100% for percentages,
/// and 100 or 1 for plain numbers that come within 5% of it.
fn near_full(total: &Decimal, unit: Unit) -> Option<&'static str> {
    let one = pow10(total.scale);
    let differs = |full: u32| total.units != &one * full;
    let near = |full: u32| {
        let off = &total.units - &one * full;
        BigInt::from(off.magnitude().clone()) * 20 <= &one * full
    };
    match unit {
        Unit::Percent if differs(100) => Some("100%"),
        Unit::None if differs(100) && near(100) => Some("100"),
        Unit::None if differs(1) && near(1) => Some("1"),
        _ => None,
    }
}

/// The result as text for the page.
pub fn report(a: &Average) -> String {
    let mut out = format!("Weighted average: {}{}\n", a.text, if a.rounded { " (rounded)" } else { "" });
    out += &format!("Total weight: {}\nSimple average, all weights equal: {}\n", a.total_weight, a.simple_average);
    out += &format!("\nCalculation: {}\n\nItems:", a.calculation);
    for (i, item) in a.items.iter().enumerate() {
        let name = if item.label.is_empty() { format!("{}", i + 1) } else { item.label.clone() };
        out += &format!(
            "\n{name}: value {}, weight {} ({}% of the total), adds {}",
            item.value, item.weight, item.share, item.contribution
        );
    }
    if !a.notes.is_empty() {
        out += "\n\nNotes:";
        for note in &a.notes {
            out += &format!("\n- {note}");
        }
    }
    out
}
