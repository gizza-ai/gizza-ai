//! The Kelly criterion: the part of a bankroll to put on a bet or into a position.
//! Kelly, "A New Interpretation of Information Rate", 1956; the form with a partial
//! loss is f = p/l - q/g.
mod parse;
#[cfg(test)]
mod tests;

use parse::Bankroll;
pub use parse::{MAX_BANKROLL, MAX_CHARS, MAX_DECIMAL_ODDS, MAX_GAIN_PERCENT, MAX_PROBABILITY, MIN_BANKROLL, MIN_DECIMAL_ODDS, MIN_KELLY_FRACTION, MIN_MOVE_PERCENT, MIN_PROBABILITY};
use serde::Serialize;

/// All fields as text; an empty one is not filled in.
#[derive(Default)]
pub struct Input<'a> {
    pub win_probability: &'a str,
    pub odds: &'a str,
    /// auto (default), decimal, american, fractional, price or gain_loss.
    pub odds_format: &'a str,
    pub bankroll: &'a str,
    pub kelly_fraction: &'a str,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Kelly {
    pub summary: String,
    /// What to put in, as a percentage of the bankroll. 0 without an edge.
    pub stake_percent: f64,
    /// None without a bankroll.
    pub stake_amount: Option<f64>,
    /// Before kelly_fraction. Negative if the bet loses money on average.
    pub full_kelly_percent: f64,
    pub kelly_fraction: f64,
    pub win_probability_percent: f64,
    pub break_even_probability_percent: f64,
    /// Average profit per bet, as a percentage of the stake.
    pub expected_profit_percent: f64,
    /// Compounded, as a percentage of the bankroll, with stake_percent.
    pub growth_per_bet_percent: f64,
    /// What a loss costs, as a percentage of the bankroll.
    pub risk_percent: f64,
    /// None for a trade.
    pub decimal_odds: Option<f64>,
    pub american_odds: Option<f64>,
    /// On a win and on a loss, as a percentage of the stake.
    pub gain_percent: f64,
    pub loss_percent: f64,
    pub bankroll: Option<f64>,
    /// As written.
    pub currency: Option<String>,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Kelly {
    pub fn report(&self) -> &str {
        &self.report
    }
}

/// To 12 significant digits, to drop floating-point noise.
fn twelve(v: f64) -> f64 {
    format!("{v:.11e}").parse().unwrap_or(v)
}

/// 2, or more to show two digits of a small value.
fn decimals(size: f64) -> usize {
    if size > 0.0 && size < 0.1 { ((-size.log10()).ceil() as usize + 1).min(12) } else { 2 }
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

/// Rounded half up; the lift is for values that floating point stores just below a half.
fn round(size: f64, places: usize) -> f64 {
    let step = 10_f64.powi(places as i32);
    let steps = size * step;
    (steps + (steps * 1e-13).min(1e-3)).round() / step
}

fn sized(v: f64, places: usize) -> String {
    let digits = commas(&format!("{:.places$}", round(v.abs(), places)));
    format!("{}{digits}", if v < 0.0 { "-" } else { "" })
}

/// 10.00
fn two(v: f64) -> String {
    sized(v, decimals(v.abs()))
}

/// Up to `places` decimals, without zeros at the end.
fn plain(v: f64, places: usize) -> String {
    let text = sized(v, places.max(decimals(v.abs())));
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text }
}

/// A probability in percent. Close to 100 it gets more decimals, so that it never shows as 100.
fn chances(p: f64) -> String {
    plain(p * 100.0, decimals((1.0 - p) * 100.0))
}

impl Bankroll {
    /// Cents, or more digits for an amount far below 1.
    fn round(&self, amount: f64) -> f64 {
        round(amount, decimals(amount))
    }

    fn show(&self, amount: f64) -> String {
        let digits = if amount >= 1.0 && round(amount, 2).fract() == 0.0 { sized(amount, 0) } else { two(amount) };
        match &self.unit {
            None => digits,
            // $5 and €5, but USD 5 and 5 EUR
            Some(u) => match (self.before, u.is_ascii() && !u.ends_with('$')) {
                (true, false) => format!("{u}{digits}"),
                (true, true) => format!("{u} {digits}"),
                (false, _) => format!("{digits} {u}"),
            },
        }
    }
}

pub fn calculate(input: &Input) -> Result<Kelly, String> {
    let mut notes = Vec::new();
    let (p, typed) = parse::probability(input.win_probability)?;
    let q = 1.0 - p;
    let odds = parse::odds(input.odds, input.odds_format)?;
    let is_bet = !odds.is_trade;
    // Profit on a win and cost of a loss, for a stake of 1.
    let (g, l) = (odds.gain, odds.loss);
    let part = parse::kelly_fraction(input.kelly_fraction)?;
    let bankroll = parse::bankroll(input.bankroll, &mut notes)?;

    let mut edge = p * g - q * l;
    if edge.abs() <= 1e-12 * (p * g + q * l) {
        edge = 0.0;
    }
    let full = edge / (g * l);
    let stake = (full * part).max(0.0);
    let growth = (p * (stake * g).ln_1p() + q * (-stake * l).ln_1p()).exp_m1();
    let even = l / (g + l);

    if let Some(text) = odds.guessed.as_ref().filter(|t| edge <= 0.0 || !t.contains(['.', ','])) {
        notes.push(format!("{text} was read as decimal odds: a winning bet of 1 returns {text} in total, a profit of {}. If you win {text} for every 1 risked, write {text}/1.", plain(g, 4)));
    }
    if odds.bare_ratio {
        notes.push("The stake is the amount you lose if you are wrong. If a losing position keeps part of its value, for example with a stop-loss, enter the gain and loss instead, such as 20%/10%, to get the position size.".into());
    }
    if stake > 1.0 + 1e-12 {
        notes.push("The position is larger than your bankroll, so it needs borrowed money. One loss larger than expected could cost more than you have.".into());
    }

    let what = if is_bet { "bet" } else { "position" };
    let of = if is_bet { "bankroll" } else { "capital" };
    let part_name = |v: f64| match v {
        1.0 => "full Kelly".to_string(),
        0.5 => "half Kelly".to_string(),
        0.25 => "quarter Kelly".to_string(),
        _ => format!("{}% of full Kelly", plain(v * 100.0, 2)),
    };
    let amount = |f: f64| bankroll.as_ref().map(|b| b.show(b.amount * f));
    let need = chances(even);
    let chance = chances(p);
    let average = match edge {
        0.0 => "breaks even on average".to_string(),
        e if e > 0.0 => format!("earns {}% of the {what} on average", two(e * 100.0)),
        e => format!("loses {}% of the {what} on average", two(-e * 100.0)),
    };
    let (summary, mut report);
    if stake > 0.0 {
        let money = amount(stake).map_or(String::new(), |a| format!(", which is {a}"));
        summary = format!("Put {}% of your {of} into this {what}{money} ({}). With a {chance}% chance of winning, it {average}.", two(stake * 100.0), part_name(part));
        report = format!("{}: {}% of your {of}", if is_bet { "Bet" } else { "Position size" }, two(stake * 100.0));
        if let (Some(a), Some(b)) = (amount(stake), &bankroll) {
            report += &format!("\nAmount: {a} of {}", b.show(b.amount));
        }
        report.push('\n');
        for (name, size) in [("Full", 1.0), ("Half", 0.5), ("Quarter", 0.25)] {
            let money = amount(full * size).map_or(String::new(), |a| format!(" ({a})"));
            let used = if size == part { ", used here" } else { "" };
            report += &format!("\n- {name} Kelly: {}%{money}{used}", two(full * size * 100.0));
        }
        if ![1.0, 0.5, 0.25].contains(&part) {
            report += &format!("\n- Used here: {}", part_name(part));
        }
    } else {
        let reason = if edge == 0.0 { "it only breaks even".to_string() } else { format!("it {average}") };
        summary = format!("No {what}: with a {chance}% chance of winning, {reason}. The chance must be above {need}%.");
        report = format!("No {what}: 0% of your {of}\n\n- Full Kelly: {}%", two(full * 100.0));
    }
    let from = if typed.trim_end_matches('%').trim_end() == chance { String::new() } else { format!(" (you entered {typed})") };
    report += &format!("\n- Chance of winning: {chance}%{from}\n- Needed to break even: {need}%");
    let decimal = 1.0 + g;
    let american = if g >= 1.0 { g * 100.0 } else { -100.0 / g };
    if is_bet {
        let sign = if american > 0.0 { "+" } else { "" };
        report += &format!("\n- Odds: {} decimal, {sign}{} American, {} to 1", plain_two(decimal), plain(american, 2), plain(g, 4));
    } else {
        report += &format!("\n- Result: +{}% if it wins, -{}% if it loses", plain(g * 100.0, 2), plain(l * 100.0, 2));
        if stake > 0.0 {
            let money = amount(stake * l).map_or(String::new(), |a| format!(" ({a})"));
            report += &format!("\n- At risk: {}% of your capital{money}", two(stake * l * 100.0));
        }
    }
    report += &format!("\n- Expected result: {average}");
    if stake > 0.0 {
        report += &format!("\n- Expected growth: {}% of your {of} per {what}, compounded", two(growth * 100.0));
    }
    if !notes.is_empty() {
        report += "\n\nNotes";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }
    Ok(Kelly {
        summary,
        stake_percent: twelve(stake * 100.0),
        stake_amount: bankroll.as_ref().map(|b| b.round(b.amount * stake)),
        full_kelly_percent: twelve(full * 100.0),
        kelly_fraction: twelve(part),
        win_probability_percent: twelve(p * 100.0),
        break_even_probability_percent: twelve(even * 100.0),
        expected_profit_percent: twelve(edge * 100.0),
        growth_per_bet_percent: twelve(growth * 100.0),
        risk_percent: twelve(stake * l * 100.0),
        decimal_odds: is_bet.then(|| twelve(decimal)),
        american_odds: is_bet.then(|| twelve(american)),
        gain_percent: twelve(g * 100.0),
        loss_percent: twelve(l * 100.0),
        bankroll: bankroll.as_ref().map(|b| b.amount),
        currency: bankroll.and_then(|b| b.unit),
        notes,
        report,
    })
}

/// Decimal odds: 2.00, 1.9091
fn plain_two(v: f64) -> String {
    let text = plain(v, 4);
    match text.split_once('.') {
        None => format!("{text}.00"),
        Some((_, f)) if f.len() < 2 => format!("{text}0"),
        _ => text,
    }
}
