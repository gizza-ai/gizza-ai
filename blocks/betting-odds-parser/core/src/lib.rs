//! Reads betting odds in any common form and gives all the others, with exact fractions inside.
//! d is the decimal price and b = d - 1 the profit per 1 staked; every form is defined by b.
mod label;
mod num;
mod parse;
mod report;
mod stake;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_names;

use num::{frac, int, json, text, R};
use num_traits::{One, Signed, Zero};
pub use parse::{FORMS, MAX_CHARS, MAX_NAME, MAX_PROFIT, MAX_STAKE, MAX_STAKE_CHARS, MAX_VALUES, MIN_PROFIT};
use serde::Serialize;

pub const MODES: [&str; 3] = ["convert", "market", "parlay"];
/// Outcomes of one market, and legs of one parlay.
pub const MAX_OUTCOMES: usize = 50;
/// Combined decimal odds of a parlay, and the largest total return.
pub const MAX_COMBINED: i64 = 1_000_000_000_000;
/// Longer fractions of a market or a parlay say nothing to a reader.
pub const MAX_FRACTION_DIGITS: usize = 15;
pub const METHOD: &str = "proportional scaling (also called multiplicative): each implied probability divided by their sum";

#[derive(Default)]
pub struct Input<'a> {
    pub odds: &'a str,
    /// One of FORMS; empty is auto.
    pub odds_format: &'a str,
    /// One of MODES; empty is convert.
    pub mode: &'a str,
    pub stake: &'a str,
}

/// One price in every form.
#[derive(Serialize, Clone)]
pub struct Forms {
    #[serde(skip)]
    b: R,
    pub decimal: f64,
    /// Exact, in lowest terms. None if it is too long to be of use (only market and parlay).
    pub fractional: Option<String>,
    /// The nearest fraction that British bookmakers print.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customary_fraction: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customary_is_exact: Option<bool>,
    /// The decimal odds of customary_fraction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customary_decimal: Option<f64>,
    /// With a sign, not rounded to a whole number.
    pub american: String,
    /// Only if `american` is not a whole number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub american_rounded: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub american_rounded_probability_percent: Option<f64>,
    pub hong_kong: f64,
    pub indonesian: f64,
    pub malay: f64,
    pub implied_probability_percent: f64,
}

#[derive(Serialize, Clone)]
pub struct Payout {
    pub profit: f64,
    pub total_return: f64,
    #[serde(skip)]
    texts: (String, String),
}

#[derive(Serialize)]
pub struct Fair {
    #[serde(skip)]
    b: R,
    pub probability_percent: f64,
    pub decimal: f64,
    pub fractional: Option<String>,
    pub american: String,
}

#[derive(Serialize)]
pub struct Row {
    pub input: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub read_as: &'static str,
    #[serde(flatten)]
    pub forms: Forms,
    #[serde(flatten)]
    pub payout: Option<Payout>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fair: Option<Fair>,
}

#[derive(Serialize)]
pub struct Market {
    #[serde(skip)]
    sum: R,
    pub outcomes: usize,
    pub total_implied_probability_percent: f64,
    pub overround_percent: f64,
    /// The bookmaker's share of all stakes if they are balanced: 1 - 1 / total.
    pub hold_percent: f64,
    pub method: &'static str,
}

#[derive(Serialize)]
pub struct Parlay {
    pub legs: usize,
    #[serde(flatten)]
    pub forms: Forms,
    #[serde(flatten)]
    pub payout: Option<Payout>,
}

#[derive(Serialize)]
pub struct Odds {
    pub summary: String,
    pub mode: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stake: Option<f64>,
    pub values: Vec<Row>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<Market>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parlay: Option<Parlay>,
    pub notes: Vec<String>,
    /// The stake with its currency.
    #[serde(skip)]
    stake_text: Option<String>,
}

impl Odds {
    /// As text for the page.
    pub fn report(&self) -> String {
        report::report(self)
    }
}

/// Fractions as British bookmakers print them; not always in lowest terms.
pub const CUSTOMARY: &[(i64, i64, &str)] = &[
    (1, 100, "1/100"), (1, 50, "1/50"), (1, 33, "1/33"), (1, 25, "1/25"), (1, 20, "1/20"), (1, 16, "1/16"), (1, 14, "1/14"),
    (1, 12, "1/12"), (1, 11, "1/11"), (1, 10, "1/10"), (1, 9, "1/9"), (1, 8, "1/8"), (1, 7, "1/7"), (2, 13, "2/13"),
    (1, 6, "1/6"), (2, 11, "2/11"), (1, 5, "1/5"), (2, 9, "2/9"), (1, 4, "1/4"), (2, 7, "2/7"), (3, 10, "3/10"),
    (1, 3, "1/3"), (4, 11, "4/11"), (2, 5, "2/5"), (4, 9, "4/9"), (1, 2, "1/2"), (8, 15, "8/15"), (4, 7, "4/7"),
    (8, 13, "8/13"), (4, 6, "4/6"), (8, 11, "8/11"), (4, 5, "4/5"), (5, 6, "5/6"), (10, 11, "10/11"), (1, 1, "1/1"),
    (11, 10, "11/10"), (6, 5, "6/5"), (5, 4, "5/4"), (11, 8, "11/8"), (7, 5, "7/5"), (6, 4, "6/4"), (8, 5, "8/5"),
    (13, 8, "13/8"), (7, 4, "7/4"), (9, 5, "9/5"), (15, 8, "15/8"), (2, 1, "2/1"), (9, 4, "9/4"), (12, 5, "12/5"), (5, 2, "5/2"), (13, 5, "13/5"),
    (11, 4, "11/4"), (14, 5, "14/5"), (3, 1, "3/1"), (16, 5, "16/5"), (100, 30, "100/30"), (7, 2, "7/2"), (4, 1, "4/1"), (9, 2, "9/2"), (5, 1, "5/1"),
    (11, 2, "11/2"), (6, 1, "6/1"), (13, 2, "13/2"), (7, 1, "7/1"), (15, 2, "15/2"), (8, 1, "8/1"), (17, 2, "17/2"),
    (9, 1, "9/1"), (10, 1, "10/1"), (11, 1, "11/1"), (12, 1, "12/1"), (14, 1, "14/1"), (16, 1, "16/1"), (18, 1, "18/1"), (20, 1, "20/1"),
    (22, 1, "22/1"), (25, 1, "25/1"), (28, 1, "28/1"),
    (33, 1, "33/1"), (40, 1, "40/1"), (50, 1, "50/1"), (66, 1, "66/1"), (80, 1, "80/1"), (100, 1, "100/1"), (125, 1, "125/1"), (150, 1, "150/1"), (200, 1, "200/1"), (250, 1, "250/1"), (500, 1, "500/1"), (1000, 1, "1000/1"),
];

fn probability(b: &R) -> R {
    R::one() / (b + R::one())
}

/// The nearest by implied probability. None outside the list.
fn customary(b: &R) -> Option<(R, &'static str)> {
    if *b < frac(1, 100) || *b > int(1000) {
        return None;
    }
    // The list is sorted, so the nearest is one of the two neighbours.
    let above = CUSTOMARY.partition_point(|(n, d, _)| b.denom() * *n < b.numer() * *d);
    let p = probability(b);
    CUSTOMARY[above.saturating_sub(1)..CUSTOMARY.len().min(above + 1)].iter().map(|(n, d, name)| (frac(*n, *d), *name)).min_by_key(|(c, _)| (probability(c) - &p).abs())
}

fn american(b: &R) -> R {
    if *b >= R::one() { b * int(100) } else { -int(100) / b }
}

fn signed(r: &R, max: usize) -> String {
    format!("{}{}", if r.is_negative() { "" } else { "+" }, text(r, 0, max))
}

fn fraction(b: &R, limited: bool) -> Option<String> {
    let (n, d) = (b.numer().to_string(), b.denom().to_string());
    (!limited || n.len().max(d.len()) <= MAX_FRACTION_DIGITS).then(|| format!("{n}/{d}"))
}

impl Forms {
    /// The decimal odds of the customary fraction.
    fn customary_value(&self) -> R {
        customary(&self.b).map_or(R::one(), |c| c.0 + R::one())
    }

    fn new(b: &R, limited: bool) -> Self {
        let one = R::one();
        let exact = american(b);
        let rounded = (!exact.is_integer()).then(|| {
            // From decimal odds just below 2, -100.4 becomes -100, which is +100.
            let whole = exact.round();
            let profit = if whole.is_negative() { -int(100) / &whole } else { &whole / int(100) };
            (signed(&if whole == -int(100) { int(100) } else { whole }, 0), json(&(probability(&profit) * int(100))))
        });
        let usual = customary(b);
        Forms {
            b: b.clone(),
            decimal: json(&(b + &one)),
            fractional: fraction(b, limited),
            customary_fraction: usual.as_ref().map(|u| u.1),
            customary_is_exact: usual.as_ref().map(|u| u.0 == *b),
            customary_decimal: usual.as_ref().map(|u| json(&(&u.0 + &one))),
            american: signed(&exact, 4),
            american_rounded: rounded.as_ref().map(|r| r.0.clone()),
            american_rounded_probability_percent: rounded.map(|r| r.1),
            hong_kong: json(b),
            indonesian: json(&indonesian(b)),
            malay: json(&malay(b)),
            implied_probability_percent: json(&(probability(b) * int(100))),
        }
    }
}

fn indonesian(b: &R) -> R {
    if *b >= R::one() { b.clone() } else { -R::one() / b }
}

fn malay(b: &R) -> R {
    if *b <= R::one() { b.clone() } else { -R::one() / b }
}

fn payout(b: &R, stake: &Option<(R, String)>) -> Result<Option<Payout>, String> {
    let Some((amount, unit)) = stake else { return Ok(None) };
    let (profit, total) = (amount * b, amount * (b + R::one()));
    if total > int(MAX_COMBINED) {
        return Err(format!("stake: the total return is above {MAX_COMBINED}. Enter a smaller stake."));
    }
    // The total is the stake plus the rounded profit, so that the two always agree.
    let cents = (profit * int(100)).round() / int(100);
    let total = amount + &cents;
    Ok(Some(Payout { profit: json(&cents), total_return: json(&total), texts: (format!("{unit}{}", num::fixed(&cents, 2)), format!("{unit}{}", num::fixed(&total, 2))) }))
}

fn choice(field: &str, text: &str, list: &'static [&'static str]) -> Result<&'static str, String> {
    let low = text.trim().to_lowercase().replace([' ', '-'], "_");
    if low.is_empty() {
        return Ok(list[0]);
    }
    list.iter().find(|v| **v == low).copied().ok_or_else(|| format!("{field}: \"{}\" is not possible. Use one of: {}.", parse::shorten(text.trim()), list.join(", ")))
}

pub fn percent(r: &R) -> String {
    format!("{}%", text(&(r * int(100)), 2, 2))
}

pub fn calculate(input: &Input) -> Result<Odds, String> {
    let form = choice("odds_format", input.odds_format, &FORMS)?;
    let mode = choice("mode", input.mode, &MODES)?;
    let mut notes = parse::Notes::default();
    let values = parse::values(input.odds, form, &mut notes)?;
    let stake = stake::stake(input.stake, &mut notes)?;
    let n = values.len();
    if mode != "convert" {
        let (one, many) = if mode == "market" { ("a market", "outcomes") } else { ("a parlay", "legs") };
        if n < 2 {
            return Err(format!("odds: {one} needs at least 2 {many}, but there is only one value. Add the others, or set mode to convert."));
        }
        if n > MAX_OUTCOMES {
            return Err(format!("odds: {one} can have at most {MAX_OUTCOMES} {many}, but there are {n} values."));
        }
    }

    let sum = values.iter().fold(R::zero(), |s, v| s + probability(&v.profit));
    let product = || values.iter().fold(R::one(), |p, v| p * (&v.profit + R::one()));
    let (mut market, mut parlay) = (None, None);
    let mut summary = match &values[..] {
        [v] => v.input.clone(),
        _ => format!("{n} odds converted."),
    };
    let mut long_fraction = false;
    if mode == "market" {
        let over = &sum - R::one();
        summary = format!("Market with {n} outcomes: the implied probabilities add up to {}, an overround of {}. The fair odds are calculated by proportional scaling.", percent(&sum), percent(&over));
        notes.general("The margin was removed by proportional scaling: every implied probability is divided by their sum. Other methods (additive, power, Shin) give other fair odds, mostly for outsiders.".into());
        if over.is_negative() {
            notes.general("The implied probabilities add up to less than 100%. Usually an outcome is missing, or the odds come from different bookmakers.".into());
        } else if sum > frac(3, 2) {
            notes.general("The implied probabilities add up to more than 150%. Check that the values are all the outcomes of one market, of which exactly one wins.".into());
        }
        market = Some(Market {
            outcomes: n,
            total_implied_probability_percent: json(&(&sum * int(100))),
            overround_percent: json(&(&over * int(100))),
            hold_percent: json(&((R::one() - R::one() / &sum) * int(100))),
            method: METHOD,
            sum: sum.clone(),
        });
    } else if mode == "parlay" {
        let d = product();
        if d > int(MAX_COMBINED) {
            return Err(format!("odds: the combined decimal odds are above {MAX_COMBINED}. Use fewer legs."));
        }
        let forms = Forms::new(&(d - R::one()), true);
        long_fraction = forms.fractional.is_none();
        let paid = payout(&forms.b, &stake)?;
        summary = format!("Parlay of {n} legs: {} decimal, {} American, {} implied probability.", report::decimal(&forms.b), forms.american, percent(&probability(&forms.b)));
        notes.general("The decimal odds of the legs were multiplied. This is right for independent legs; for legs of the same match bookmakers use other prices.".into());
        parlay = Some(Parlay { legs: n, forms, payout: paid });
    } else if n == 1 {
        let b = &values[0].profit;
        summary = format!("{summary} ({}) = {} decimal = {} fractional = {} American = {} implied probability.", parse::reading(values[0].form), report::decimal(b), fraction(b, false).unwrap_or_default(), signed(&american(b), 4), percent(&probability(b)));
    }

    let mut rows = Vec::with_capacity(n);
    for v in values {
        let fair = market.is_some().then(|| {
            let p = probability(&v.profit) / &sum;
            let b = R::one() / &p - R::one();
            Fair { probability_percent: json(&(&p * int(100))), decimal: json(&(&b + R::one())), fractional: fraction(&b, true), american: signed(&american(&b), 4), b }
        });
        long_fraction |= fair.as_ref().is_some_and(|f| f.fractional.is_none());
        rows.push(Row {
            payout: if parlay.is_some() { None } else { payout(&v.profit, &stake)? },
            forms: Forms::new(&v.profit, false),
            input: parse::shorten(&v.input),
            name: v.name,
            read_as: v.form,
            fair,
        });
    }
    if long_fraction {
        notes.general(format!("An exact fraction with more than {MAX_FRACTION_DIGITS} digits above or below the line is left out."));
    }
    if stake.is_some() && n > 1 && parlay.is_none() {
        notes.general("The stake is for each bet, not for all of them together.".into());
    }
    Ok(Odds {
        summary,
        mode,
        stake: stake.as_ref().map(|s| json(&s.0)),
        stake_text: stake.as_ref().map(|(v, unit)| format!("{unit}{}", num::fixed(v, 2))),
        values: rows,
        market,
        parlay,
        notes: notes.list(),
    })
}
