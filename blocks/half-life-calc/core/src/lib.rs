//! Exponential decay with a half-life: N = N0 × (1/2)^(t ÷ T), solved for any one value.
//! Everything follows from the number of half-lives, x = t ÷ T = log2(N0 ÷ N).
mod parse;
mod show;
#[cfg(test)]
mod tests;

use parse::{Amount, Elapsed, Reader, Remaining, Time};
pub use parse::{MAX_CHARS, MAX_VALUE, MIN_VALUE};
use show::{number, percent, round};
use std::f64::consts::LN_2;

/// Errors that one more value would solve start with this.
pub const NEED_MORE: &str = "One more value is needed";
/// Smaller results are not printed as a number.
pub const SMALLEST: f64 = 1e-300;
/// Larger start amounts are refused.
pub const LARGEST: f64 = 1e300;
/// 2^79 is 6.04e23, about the number of atoms in a mole.
const HALVINGS_OF_A_MOLE: f64 = 79.0;

/// All fields as text. The one to calculate is blank or "solve".
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub start_amount: &'a str,
    pub remaining_amount: &'a str,
    pub elapsed_time: &'a str,
    pub half_life: &'a str,
}

impl Input<'_> {
    /// How many fields are filled in.
    pub fn filled(&self) -> usize {
        [self.start_amount, self.remaining_amount, self.elapsed_time, self.half_life].iter().filter(|s| !parse::is_unknown(s)).count()
    }
}

/// Texts have a unit if one was entered. Numbers are rounded to 6 significant digits.
#[derive(Debug, Default)]
pub struct Decay {
    /// A field name, "percent_remaining", "number_of_half_lives" or "decay_constant".
    pub solved_for: &'static str,
    pub result: String,
    /// The number and the unit of the result. No number if it is below `SMALLEST`.
    pub value: Option<f64>,
    pub unit: String,
    pub start_amount: Option<String>,
    pub remaining_amount: Option<String>,
    pub decayed_amount: Option<String>,
    pub percent_remaining: Option<String>,
    pub percent_decayed: Option<String>,
    pub fraction_remaining: Option<f64>,
    pub elapsed_time: Option<String>,
    pub elapsed_seconds: Option<f64>,
    pub number_of_half_lives: Option<f64>,
    pub half_life: Option<String>,
    pub half_life_seconds: Option<f64>,
    pub decay_constant: Option<String>,
    pub decay_constant_per_second: Option<f64>,
    pub mean_lifetime: Option<String>,
    pub calculation: String,
    pub notes: Vec<String>,
    report: String,
}

impl Decay {
    /// The result as text for the page.
    pub fn report(&self) -> &str {
        &self.report
    }
}

/// `amount` × 2^-x, in two steps because 2^-x alone can be too small for a float.
fn after(amount: f64, x: f64) -> f64 {
    let half = (-x / 2.0).exp2();
    amount * half * half
}

/// The share that is gone, accurate for small x too.
fn gone(x: f64) -> f64 {
    -(-x * LN_2).exp_m1()
}

/// log2(start ÷ rest), accurate for nearly equal values too.
fn halvings(start: f64, rest: f64) -> f64 {
    let ratio = start / rest;
    if (ratio - 1.0).abs() < 1e-14 {
        0.0
    } else if ratio < 1.5 {
        ((start - rest) / rest).ln_1p() / LN_2
    } else {
        start.log2() - rest.log2()
    }
}

/// The remaining amount in the unit of the start amount.
fn same_unit(start: &Amount, rest: &Amount, notes: &mut Vec<String>) -> Result<f64, String> {
    let (s, r) = (start.text(), rest.text());
    if start.label == rest.label {
        if start.label.is_empty() && start.value != 100.0 {
            notes.push(format!("The amounts have no unit. {r} was read in the same unit as {s}, not as a percentage."));
        } else if start.label == "%" && start.value != 100.0 {
            notes.push(format!("{r} was read on the same scale as the start amount of {s}, not as {r} of it."));
        }
        return Ok(rest.value);
    }
    if rest.label.is_empty() {
        // 0.5 is more likely a half than half a percent.
        let share = if rest.value < 1.0 { percent(rest.value * 100.0) } else { format!("{r}%") };
        return Err(format!("remaining_amount: {r} has no unit, but the start amount has one. Write {} or {share}, whichever you mean.", show::with_unit(rest.value, &start.label)));
    }
    if start.label.is_empty() {
        return Err(format!("start_amount: {s} has no unit, but the remaining amount has one. Write the unit, such as {}.", show::with_unit(start.value, &rest.label)));
    }
    match (start.scale, rest.scale) {
        (Some((a, from)), Some((b, to))) if a == b => {
            let value = rest.value * (to / from);
            notes.push(format!("{r} was converted to {}, the unit of the start amount.", show::with_unit(value, &start.label)));
            Ok(value)
        }
        _ => Err(format!("The start amount ({s}) and the remaining amount ({r}) have different units that cannot be converted. Write both in the same unit, with the same capital letters and without names of substances.")),
    }
}

fn quotient(elapsed: &Time, half_life: &Time) -> Result<f64, String> {
    match (elapsed.unit, half_life.unit) {
        (Some(a), Some(b)) => Ok(elapsed.value / half_life.value * (a.seconds / b.seconds)),
        (None, None) => Ok(elapsed.value / half_life.value),
        (None, Some(u)) => Err(format!("elapsed_time: {} has no unit, but the half-life has one. Write the unit, such as {}.", elapsed.text, show::time(elapsed.value, Some(u)))),
        (Some(u), None) => Err(format!("half_life: {} has no unit, but the elapsed time has one. Write the unit, such as {}.", half_life.text, show::time(half_life.value, Some(u)))),
    }
}

fn below(value: f64, label: &str) -> String {
    if value < SMALLEST {
        show::with_unit(SMALLEST, label).replacen("1e", "less than 1e", 1)
    } else {
        show::with_unit(round(value), label)
    }
}

/// "just under 80 mg" if a part of 80 mg only rounds to it.
fn part_of(value: f64, whole: f64, exact: bool, label: &str) -> String {
    if !exact && round(value) == round(whole) {
        format!("just under {}", show::with_unit(whole, label))
    } else {
        below(value, label)
    }
}

pub fn calculate(input: &Input) -> Result<Decay, String> {
    let mut reader = Reader::default();
    let start = reader.start_amount(input.start_amount)?;
    let mut rest = reader.remaining_amount(input.remaining_amount)?;
    let elapsed = reader.elapsed_time(input.elapsed_time)?;
    let half_life = reader.half_life(input.half_life)?;
    let mut notes = reader.finish()?;

    let times_known = matches!(elapsed, Some(Elapsed::Count(_))) || (elapsed.is_some() && half_life.is_some());
    // Without a start amount, 0.25 can only be a share.
    if let (None, Some(Remaining::Amount(a)), false) = (&start, &rest, times_known) {
        if a.label.is_empty() {
            if a.value >= 1.0 {
                let share = if a.value <= 100.0 { format!(" If you mean {0}% of it, write {0}%.", number(a.value)) } else { String::new() };
                return Err(format!("{NEED_MORE}: the start amount, to compare the remaining amount of {} with.{share}", a.text()));
            }
            notes.push(format!("{} was read as a fraction of the start amount, so {} remains.", a.text(), percent(a.value * 100.0)));
            rest = Some(Remaining::Share { left: a.value, gone: 1.0 - a.value, percent: None });
        }
    }

    if let Some(Remaining::Share { percent: Some(p), gone, .. }) = &rest {
        if start.as_ref().is_some_and(|s| s.label == "%" && s.value != 100.0) {
            rest = Some(Remaining::Amount(Amount { value: *p, label: "%".into(), scale: None }));
        } else if *p != 100.0 {
            let p = show::with_unit(*p, "%");
            notes.push(format!("{p} was read as the share that remains, so {} has decayed. If it is the decayed share, write {p} decayed.", show::near_whole(gone * 100.0, false)));
        }
    }

    // Number of half-lives from the amounts, and the remaining amount in the unit of the start.
    let (x_amounts, rest_value) = match (&start, &rest) {
        (_, Some(Remaining::Share { left, gone, .. })) => (Some(if *gone < 0.3 { -(-gone).ln_1p() / LN_2 } else { -left.log2() }), start.as_ref().map(|s| s.value * left)),
        (Some(s), Some(Remaining::Amount(r))) => {
            let value = same_unit(s, r, &mut notes)?;
            let x = halvings(s.value, value);
            if x < 0.0 {
                return Err(format!("The remaining amount ({}) is larger than the start amount ({}). In a decay the amount only gets smaller: check that the two are not swapped. This tool does not calculate growth or doubling times.", r.text(), s.text()));
            }
            (Some(x), Some(value))
        }
        _ => (None, None),
    };
    let x_times = match (&elapsed, &half_life) {
        (Some(Elapsed::Count(n)), _) => Some(*n),
        (Some(Elapsed::Time(t)), Some(h)) => Some(quotient(t, h)?),
        _ => None,
    };

    // The time that was entered next to the one that is calculated.
    let entered = match &elapsed {
        Some(Elapsed::Time(t)) => Some(t),
        _ => None,
    };
    let unit = half_life.as_ref().or(entered).and_then(|t| t.unit);
    let mut t_value = entered.filter(|_| half_life.is_none()).map(|t| t.value);
    let mut h_value = half_life.as_ref().map(|h| h.value);

    let (solved_for, x) = match (x_amounts, x_times) {
        (Some(a), Some(t)) => {
            let fit = if (a - t).abs() <= 1e-3 * t.max(a) { "They fit together" } else { "They do not fit together" };
            let more = if start.is_none() { " To calculate the start amount, enter the remaining amount with a unit, such as 20 mg, instead of a share." } else { "" };
            return Err(format!(
                "There is nothing to calculate, because the amounts and the times are both given. {fit}: by the times {} remains, by the amounts {}. Empty the field you want to calculate, or write solve in it.{more}",
                show::share(t), show::share(a)
            ));
        }
        (Some(x), None) => match (h_value, t_value) {
            (Some(h), _) => {
                t_value = Some(h * x);
                ("elapsed_time", Some(x))
            }
            (None, Some(t)) => {
                if x == 0.0 {
                    return Err("The remaining amount is the same as the start amount, so nothing has decayed and the half-life cannot be calculated. Enter a remaining amount that is smaller.".into());
                }
                if t == 0.0 {
                    return Err("elapsed_time is 0, so the half-life cannot be calculated. Enter the time between the two amounts.".into());
                }
                h_value = Some(t / x);
                ("half_life", Some(x))
            }
            (None, None) => ("number_of_half_lives", Some(x)),
        },
        (None, Some(x)) => {
            // In the unit of the half-life.
            t_value = h_value.map(|h| h * x);
            (if start.is_some() { "remaining_amount" } else if rest.is_some() { "start_amount" } else { "percent_remaining" }, Some(x))
        }
        (None, None) => {
            let amount = start.is_some() || rest.is_some();
            let other = if start.is_some() { "the remaining amount" } else { "the start amount" };
            match (amount, &elapsed, &half_life) {
                (false, None, Some(_)) => ("decay_constant", None),
                (true, None, Some(_)) => return Err(format!("{NEED_MORE}: the elapsed time or {other}.")),
                (true, Some(_), None) => return Err(format!("{NEED_MORE}: the half-life or {other}.")),
                (false, Some(_), None) => return Err(format!("{NEED_MORE}: the half-life. Or, to calculate the half-life, the start amount and the remaining amount.")),
                (true, None, None) => return Err(format!("{NEED_MORE}: {other}, or the elapsed time and the half-life.")),
                _ => return Err("Not enough values. Enter three of start amount, remaining amount, elapsed time and half-life, and write solve in the fourth. The elapsed time and the half-life alone give the percentage that remains.".into()),
            }
        }
    };

    let mut d = Decay { solved_for, ..Decay::default() };

    // Amounts.
    let label = match (&start, &rest) {
        (Some(s), _) => s.label.clone(),
        (_, Some(Remaining::Amount(r))) => r.label.clone(),
        _ => String::new(),
    };
    if let Some(x) = x {
        let all = x == 0.0;
        let fraction = after(1.0, x);
        d.percent_remaining = Some(show::share(x));
        d.percent_decayed = Some(show::near_whole(gone(x) * 100.0, false));
        d.fraction_remaining = (fraction >= SMALLEST).then(|| round(fraction));
        d.number_of_half_lives = Some(round(x));
        let start_value = match (&start, &rest) {
            (Some(s), _) => Some(s.value),
            (None, Some(Remaining::Amount(r))) => {
                // 2^x overflows from x = 1024.
                let value = r.value * (x / 2.0).exp2() * (x / 2.0).exp2();
                if value.is_nan() || value > LARGEST {
                    return Err(format!("The start amount would be larger than {LARGEST:e}, because the elapsed time is {} half-lives. Check the units of the elapsed time and the half-life.", number(x)));
                }
                Some(value)
            }
            _ => None,
        };
        if let Some(s) = start_value {
            let left = match (&rest, rest_value) {
                (_, Some(v)) => v,
                (Some(Remaining::Amount(r)), None) => r.value,
                _ => after(s, x),
            };
            d.start_amount = Some(start.as_ref().map_or_else(|| show::with_unit(round(s), &label), Amount::text));
            d.remaining_amount = Some(match &rest {
                Some(Remaining::Amount(r)) => r.text(),
                _ => part_of(left, s, all, &label),
            });
            d.decayed_amount = Some(if all { show::with_unit(0.0, &label) } else { part_of(s * gone(x), s, false, &label) });
            match solved_for {
                "start_amount" => d.value = Some(round(s)),
                "remaining_amount" => d.value = (left >= SMALLEST).then(|| round(left)),
                _ => {}
            }
        }
        if x >= HALVINGS_OF_A_MOLE {
            notes.push(format!("After {HALVINGS_OF_A_MOLE} half-lives even a whole mole of atoms or molecules (6.02e23) is down to about one, so such a small remainder is only a calculated average: in practice nothing is left."));
        }
        if x > 0.0 && gone(x) < 1e-9 && matches!(rest, Some(Remaining::Amount(_))) && start.is_some() {
            notes.push("Almost nothing has decayed, so the last digits of the result are not reliable.".into());
        }
    }

    // Times.
    let seconds = |v: f64| unit.map(|u| round(v * u.seconds));
    if let Some(t) = t_value {
        let shown = show::time(t, unit);
        d.elapsed_time = Some(match entered {
            Some(e) if half_life.is_some() && e.unit.map(|u| u.plural) != unit.map(|u| u.plural) => format!("{} ({shown})", e.text),
            Some(e) => e.text.clone(),
            None if solved_for == "elapsed_time" => show::time_with_usual(t, unit),
            None => shown,
        });
        d.elapsed_seconds = seconds(t);
    }
    if let Some(h) = h_value {
        d.half_life = Some(match &half_life {
            Some(h) => h.text.clone(),
            None => show::time_with_usual(h, unit),
        });
        d.half_life_seconds = seconds(h);
        let rate = LN_2 / h;
        d.decay_constant = Some(match unit {
            Some(u) if u.seconds != 1.0 => format!("{} per {} ({} per second)", number(rate), u.long(), number(rate / u.seconds)),
            Some(u) => format!("{} per {}", number(rate), u.long()),
            None => format!("{} per time unit", number(rate)),
        });
        d.decay_constant_per_second = unit.map(|u| round(rate / u.seconds));
        d.mean_lifetime = Some(show::time(h / LN_2, unit));
    }
    if unit.is_none() && (h_value.is_some() || t_value.is_some()) {
        notes.push("The times have no unit. All of them are in the same unit as the one that was entered.".into());
    }

    // The calculation in words and numbers.
    let halves = x.map(number).unwrap_or_default();
    let text = |o: &Option<String>| o.clone().unwrap_or_default();
    let power = match (entered, &half_life) {
        (Some(t), Some(h)) => format!("({} ÷ {})", t.text, h.text),
        _ => halves.clone(),
    };
    let middle = |front: &str, sign: &str| if power == halves { String::new() } else { format!(" = {front} {sign} {}^{halves}", if sign == "×" && solved_for == "start_amount" { "2" } else { "(1/2)" }) };
    let ratio = match (&start, &rest) {
        (Some(s), Some(Remaining::Amount(r))) => format!("{} ÷ {}", s.text(), r.text()),
        (_, Some(Remaining::Share { left, .. })) if round(*left) == 1.0 => format!("100% ÷ {}", show::with_unit(left * 100.0, "%")),
        _ => format!("100% ÷ {}", text(&d.percent_remaining)),
    };
    let (result, value, unit_text, calculation) = match solved_for {
        "remaining_amount" => {
            let (s, r) = (text(&d.start_amount), text(&d.remaining_amount));
            let c = format!("remaining amount = start amount × (1/2)^(elapsed time ÷ half-life) = {s} × (1/2)^{power}{} = {r}", middle(&s, "×"));
            (r, d.value, label, c)
        }
        "start_amount" => {
            let (s, r) = (text(&d.start_amount), text(&d.remaining_amount));
            let c = format!("start amount = remaining amount × 2^(elapsed time ÷ half-life) = {r} × 2^{power}{} = {s}", middle(&r, "×"));
            (s, d.value, label, c)
        }
        "percent_remaining" => {
            let p = text(&d.percent_remaining);
            let c = format!("percent remaining = 100% × (1/2)^(elapsed time ÷ half-life) = 100% × (1/2)^{power}{} = {p}", middle("100%", "×"));
            let v = x.map(|x| after(100.0, x)).filter(|v| *v >= SMALLEST).map(round);
            (p, v, "%".into(), c)
        }
        "elapsed_time" => {
            let (t, h) = (text(&d.elapsed_time), text(&d.half_life));
            let c = format!("elapsed time = half-life × log2(start amount ÷ remaining amount) = {h} × log2({ratio}) = {h} × {halves} = {t}");
            (t, t_value.map(round), unit.map_or("", |u| u.plural).into(), c)
        }
        "half_life" => {
            let (t, h) = (text(&d.elapsed_time), text(&d.half_life));
            let c = format!("half-life = elapsed time ÷ log2(start amount ÷ remaining amount) = {t} ÷ log2({ratio}) = {t} ÷ {halves} = {h}");
            (h, h_value.map(round), unit.map_or("", |u| u.plural).into(), c)
        }
        "number_of_half_lives" => (halves.clone(), x.map(round), "half-lives".into(), format!("number of half-lives = log2(start amount ÷ remaining amount) = log2({ratio}) = {halves}")),
        _ => {
            let c = text(&d.decay_constant);
            let v = h_value.map(|h| round(LN_2 / h));
            let u = unit.map_or("per time unit".to_string(), |u| format!("per {}", u.long()));
            (c.clone(), v, u, format!("decay constant = ln 2 ÷ half-life = 0.693147 ÷ {} = {c}", text(&d.half_life)))
        }
    };
    (d.result, d.value, d.unit, d.calculation) = (result, value, unit_text, calculation);

    let rows = [
        ("start_amount", "Start amount", d.start_amount.clone()),
        ("remaining_amount", "Remaining amount", d.remaining_amount.clone()),
        ("decayed_amount", "Decayed amount", d.decayed_amount.clone()),
        ("percent_remaining", "Remaining", d.percent_remaining.clone()),
        ("percent_decayed", "Decayed", d.percent_decayed.clone()),
        ("elapsed_time", "Elapsed time", d.elapsed_time.clone()),
        ("half_life", "Half-life", d.half_life.clone()),
        ("number_of_half_lives", "Number of half-lives", d.number_of_half_lives.map(number)),
        ("decay_constant", "Decay constant (ln 2 ÷ half-life)", d.decay_constant.clone()),
        ("mean_lifetime", "Mean lifetime (half-life ÷ ln 2)", d.mean_lifetime.clone()),
    ];
    let mut report = String::new();
    for (_, name, value) in rows.iter().filter(|r| r.0 == solved_for) {
        report += &format!("{name}: {}\n", value.as_deref().unwrap_or(""));
    }
    for (_, name, value) in rows.iter().filter(|r| r.0 != solved_for) {
        if let Some(value) = value {
            report += &format!("\n{name}: {value}");
        }
    }
    let times: String = [&d.elapsed_time, &d.half_life].into_iter().flatten().map(String::as_str).collect::<Vec<_>>().join(" ");
    if times.contains("month") {
        notes.push("A month was counted as 30.4375 days, a twelfth of a year of 365.25 days.".into());
    } else if ["year", "decade", "centur"].iter().any(|w| times.contains(w)) {
        notes.push("A year was counted as 365.25 days.".into());
    }
    report += &format!("\n\nCalculation: {}", d.calculation);
    if !notes.is_empty() {
        report += "\n\nNotes:";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }
    (d.notes, d.report) = (notes, report);
    Ok(d)
}
