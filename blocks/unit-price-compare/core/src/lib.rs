//! Compares the unit prices of 2 to 20 offers. Exact fractions decide the order; only what is
//! shown is rounded. Weight, volume and counted things are never converted into each other.
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};
use serde::Serialize;

mod number;
mod parse;
mod report;
mod units;

use units::{Currency, Kind, System, Unit};

pub const MIN_OFFERS: usize = 2;
pub const MAX_OFFERS: usize = 20;
/// Characters in one offer, and in all of them.
pub const MAX_LINE: usize = 200;
pub const MAX_CHARS: usize = 5000;

pub const WEIGHT_PER: [&str; 5] = ["auto", "100g", "kg", "oz", "lb"];
pub const VOLUME_PER: [&str; 4] = ["auto", "100ml", "litre", "us_fl_oz"];

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub text: String,
    /// The currency sign or code, if there is one.
    pub currency: Option<&'static str>,
    pub groups: Vec<Group>,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Group {
    /// `weight`, `volume` or the counted thing in the plural: `pieces`, `rolls`.
    pub kind: &'static str,
    /// `100 g`, `litre`, `piece`
    pub per: String,
    /// Numbers of the cheapest offers. More than one is a tie.
    pub best: Vec<usize>,
    /// Cheapest first.
    pub offers: Vec<Ranked>,
}

#[derive(Debug, Serialize)]
pub struct Ranked {
    pub rank: usize,
    /// Position in the input, from 1.
    pub offer: usize,
    pub name: Option<String>,
    /// How the offer was read.
    pub read_as: String,
    pub price: f64,
    /// In g, ml or pieces.
    pub total_amount: f64,
    pub total_unit: &'static str,
    pub unit_price: f64,
    /// How much lower the best unit price is than this one.
    pub best_is_cheaper_by_percent: f64,
    #[serde(skip)]
    shown_unit_price: String,
    #[serde(skip)]
    shown_percent: String,
}

struct Basis {
    label: String,
    /// In g, ml or pieces.
    size: BigRational,
}

/// The lines of the list, without the numbering and bullets that come along when it is pasted.
fn split(offers: &str) -> Vec<&str> {
    let hidden = |c: char| c.is_whitespace() || matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}');
    let lines: Vec<&str> = offers
        .split(['\n', '\r', ';'])
        .map(|l| l.trim_matches(hidden))
        .map(|l| l.strip_prefix(['•', '*', '-', '–']).filter(|r| r.starts_with(char::is_whitespace)).unwrap_or(l))
        .map(|l| l.strip_prefix(['"', '“']).and_then(|r| r.strip_suffix(['"', '”'])).filter(|r| !r.contains('"')).unwrap_or(l))
        .map(|l| l.trim().trim_end_matches(['.', ',', '?', '!']).trim_matches(hidden))
        .filter(|l| !l.is_empty())
        .collect();
    let numbered = |(i, l): (usize, &&'_ str)| -> Option<usize> {
        let number = (i + 1).to_string();
        let rest = l.strip_prefix(&number)?.strip_prefix(['.', ')', ':'])?;
        rest.starts_with(char::is_whitespace).then(|| l.len() - rest.len())
    };
    let prefixes: Option<Vec<usize>> = lines.iter().enumerate().map(numbered).collect();
    match prefixes {
        Some(p) if p.len() > 1 => lines.iter().zip(p).map(|(l, n)| l.get(n..).unwrap_or(l).trim()).collect(),
        _ => lines,
    }
}

fn choice(value: &str, allowed: &[&'static str], field: &str) -> Result<&'static str, String> {
    let value = value.trim().to_lowercase();
    if value.is_empty() {
        return Ok("auto");
    }
    allowed.iter().find(|a| **a == value).copied().ok_or_else(|| format!("{field} must be one of: {}.", allowed.join(", ")))
}

fn basis(kind: Kind, offers: &[&(usize, parse::Offer)], weight_per: &str, volume_per: &str) -> Basis {
    let all = |systems: &[System]| offers.iter().all(|(_, o)| systems.contains(&o.system));
    let of = |label: &str, unit: Unit, times: u32| Basis { label: label.into(), size: unit.factor() * BigRational::from_integer(times.into()) };
    match (kind, weight_per, volume_per) {
        (Kind::Count(i), ..) => of(units::COUNTED[i].0, units::count_unit(i), 1),
        (Kind::Weight, "kg", _) => of("kg", units::KG, 1),
        (Kind::Weight, "lb", _) => of("lb", units::LB, 1),
        (Kind::Weight, "oz", _) => of("oz", units::OZ, 1),
        (Kind::Weight, "auto", _) if all(&[System::Us]) => of("oz", units::OZ, 1),
        (Kind::Weight, ..) => of("100 g", units::G, 100),
        (Kind::Volume, _, "100ml") => of("100 ml", units::ML, 100),
        (Kind::Volume, _, "us_fl_oz") => of("US fl oz", units::US_FL_OZ, 1),
        (Kind::Volume, _, "auto") if all(&[System::Us, System::AssumedUs]) => of("US fl oz", units::US_FL_OZ, 1),
        (Kind::Volume, ..) => of("litre", units::L, 1),
    }
}

/// The one currency of all offers.
fn currency(offers: &[(usize, parse::Offer)], notes: &mut Vec<String>) -> Result<Option<Currency>, String> {
    let mut found: Option<Currency> = None;
    // $ fits CAD and USD, but those two do not fit each other: the order does not matter.
    for next in offers.iter().filter_map(|(_, o)| o.currency) {
        found = Some(match found {
            None => next,
            Some(c) => c.merge(next).ok_or_else(|| {
                format!("The prices are in different currencies ({} and {}). Convert them to one currency first; this tool has no exchange rates.", c.shown, next.shown)
            })?,
        });
    }
    if let Some(c) = found {
        if !c.cents && offers.iter().any(|(_, o)| o.cent) {
            return Err(format!("A price in cents (¢) does not fit prices in {}. Write all prices in one currency{}.", c.shown, if c.shown == "£" { ", with p for pence" } else { "" }));
        }
        if offers.iter().any(|(_, o)| o.currency.is_none() && !o.cent) {
            notes.push(format!("Prices without a currency sign were taken as {} too.", c.shown));
        }
        if c.shown == "£" {
            if let Some((n, unit)) = offers.iter().find_map(|(n, o)| o.large_assumed_us.as_ref().map(|u| (n, u))) {
                return Err(format!("Offer {n}: the prices are in £, so it is not clear if \"{unit}\" is the UK or the US measure, which differ by 20%. Write \"UK {unit}\" or \"US {unit}\"."));
            }
        }
    }
    Ok(found)
}

fn float(text: &str) -> f64 {
    text.parse().unwrap_or(0.0)
}

/// Unit prices: 4 decimals, or 4 digits for very small ones; more if two different ones would
/// look the same. Never more digits than a JSON number holds.
fn show_unit_prices(values: &[BigRational], min: usize) -> Vec<String> {
    let tenth = BigRational::new(1.into(), 10.into());
    let decimals = |v: &BigRational, extra: usize| {
        let (mut d, mut v) = (4 + extra, v.clone());
        while v < tenth && d < 24 {
            v *= BigRational::from_integer(10.into());
            d += 1;
        }
        let whole = v.to_integer().to_string().len();
        d.min(if d > 15 { d } else { 15usize.saturating_sub(whole) })
    };
    let mut shown = Vec::new();
    for extra in 0..=8 {
        shown = values.iter().map(|v| number::trimmed(&number::fixed(v, decimals(v, extra)), min)).collect();
        let clear = values.windows(2).zip(shown.windows(2)).all(|(v, s): (_, &[String])| v[0] == v[1] || s[0] != s[1]);
        if clear {
            break;
        }
    }
    shown
}

/// One decimal, and more where that would show 0 or 100 for something that is not.
fn show_percent(value: &BigRational) -> String {
    if value.is_zero() {
        return "0".into();
    }
    (1..=40)
        .map(|d| number::fixed(value, d))
        .take_while(|s| s.len() < 16 || s.starts_with('0'))
        .find(|s| s.bytes().any(|b| (b'1'..=b'9').contains(&b)) && !s.starts_with("100"))
        // So close to 100 that a JSON number would round it up.
        .map_or_else(|| "99.999999999999".into(), |s| number::trimmed(&s, 0))
}

pub fn calculate(offers: &str, weight_per: &str, volume_per: &str) -> Result<Outcome, String> {
    let weight_per = choice(weight_per, &WEIGHT_PER, "weight_per")?;
    let volume_per = choice(volume_per, &VOLUME_PER, "volume_per")?;
    if offers.chars().count() > MAX_CHARS {
        return Err(format!("The list is longer than {MAX_CHARS} characters. Compare at most {MAX_OFFERS} offers at a time."));
    }
    let mut lines = split(offers);
    let mut notes = Vec::new();
    if lines.len() > 1 && parse::is_heading(lines[0]) {
        notes.push(format!("The first line, \"{}\", was taken as a heading.", lines.remove(0).replace('\t', " ")));
    }
    if lines.is_empty() {
        return Err(format!("Enter at least {MIN_OFFERS} offers, one per line. {}", parse::EXAMPLE));
    }
    if lines.len() > MAX_OFFERS {
        return Err(format!("There are {} offers. Compare at most {MAX_OFFERS} at a time.", lines.len()));
    }
    let decimal_comma = lines.iter().any(|l| parse::uses_decimal_comma(l));
    let mut read = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let quoted = gizza_ai_number_text::shorten(&line.replace('\t', " "), 60);
        let found = if line.chars().count() > MAX_LINE {
            Err(format!("It is longer than {MAX_LINE} characters."))
        } else {
            parse::line(line, decimal_comma)
        };
        read.push((i + 1, found.map_err(|e| format!("Offer {} (\"{quoted}\"): {e}", i + 1))?));
    }
    if read.len() < MIN_OFFERS {
        return Err(format!("There is only one offer. Enter at least {MIN_OFFERS}, each on its own line or with a semicolon between them."));
    }
    let currency = currency(&read, &mut notes)?;

    let mut kinds: Vec<Kind> = read.iter().map(|(_, o)| o.kind).collect();
    kinds.sort();
    kinds.dedup();
    let groups: Vec<Group> = kinds
        .iter()
        .map(|&kind| {
            let members: Vec<&(usize, parse::Offer)> = read.iter().filter(|(_, o)| o.kind == kind).collect();
            group(kind, &members, basis(kind, &members, weight_per, volume_per), currency)
        })
        .collect();
    if groups.len() > 1 {
        let names: Vec<&str> = groups.iter().map(|g| g.kind).collect();
        notes.insert(0, format!("Different kinds ({}) are ranked separately: they cannot be converted into each other.", names.join(", ")));
    }
    for note in read.iter_mut().flat_map(|(_, o)| std::mem::take(&mut o.notes)) {
        if !notes.contains(&note) {
            notes.push(note);
        }
    }
    let mut outcome = Outcome { text: String::new(), currency: currency.map(|c| c.shown), groups, notes };
    outcome.text = report::text(&outcome, currency);
    Ok(outcome)
}

fn group(kind: Kind, members: &[&(usize, parse::Offer)], basis: Basis, currency: Option<Currency>) -> Group {
    let mut priced: Vec<(BigRational, &(usize, parse::Offer))> = members.iter().map(|m| (&m.1.price / &m.1.total * &basis.size, *m)).collect();
    // Stable: equal prices stay in the order of the input.
    priced.sort_by(|a, b| a.0.cmp(&b.0));
    let min = currency.map_or(2, |c| c.decimals);
    let values: Vec<BigRational> = priced.iter().map(|p| p.0.clone()).collect();
    let shown = show_unit_prices(&values, min);
    let hundred = BigRational::from_integer(100.into());
    let offers: Vec<Ranked> = priced
        .iter()
        .zip(shown)
        .map(|((value, (number, offer)), shown)| {
            let price = number::all_decimals(&offer.price, min);
            let percent = show_percent(&((value - &values[0]) / value * &hundred));
            Ranked {
                rank: 1 + values.iter().filter(|v| *v < value).count(),
                offer: *number,
                name: offer.name.clone(),
                read_as: format!("{} for {}", offer.amount, report::money(&price, currency)),
                price: float(&price),
                total_amount: offer.total.to_f64().map_or(0.0, |v| float(&gizza_ai_number_text::plain(v, 12))),
                total_unit: match kind {
                    Kind::Weight => "g",
                    Kind::Volume => "ml",
                    Kind::Count(i) => units::COUNTED[i].1,
                },
                unit_price: float(&shown),
                best_is_cheaper_by_percent: float(&percent),
                shown_unit_price: shown,
                shown_percent: percent,
            }
        })
        .collect();
    Group {
        kind: match kind {
            Kind::Weight => "weight",
            Kind::Volume => "volume",
            Kind::Count(i) => units::COUNTED[i].1,
        },
        per: basis.label,
        best: offers.iter().filter(|o| o.rank == 1).map(|o| o.offer).collect(),
        offers,
    }
}

#[cfg(test)]
mod tests;
