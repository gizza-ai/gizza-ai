//! Time value of money: four of N, I/Y, PV, PMT and FV give the fifth.
//!
//! Signs follow the HP-12C and Excel: money that you receive is positive, money that you pay is
//! negative. The named modes set the signs.
mod parse;
mod report;
mod show;
mod solve;

pub use parse::{MAX_AMOUNT, MAX_CHARS, MAX_PERIODS, MAX_RATE};
use parse::{amount, same_currency, tidy, Compounding};
use serde::Serialize;
use show::{money, names, percent, short, times, years};
use solve::{Amounts, Periods};

pub const SOLVE_FOR: [&str; 5] = ["payment", "future_value", "present_value", "rate", "periods"];
pub const MODES: [&str; 4] = ["signed", "loan", "savings", "payout"];
pub const TIMINGS: [&str; 2] = ["end", "begin"];
pub const PAYMENTS: [&str; 9] = ["1", "2", "4", "6", "12", "24", "26", "52", "365"];
pub const COMPOUNDING: [&str; 10] = ["same", "1", "2", "4", "6", "12", "24", "26", "52", "365"];

/// Results above this are refused.
pub const MAX_RESULT: f64 = 1e15;

const NOT_ZERO: &str = "The answer is not exactly 0, but below 10^-9, and is shown as 0.";

const PV: &str = "PV (present_value)";
const PMT: &str = "PMT (payment)";
const FV: &str = "FV (future_value)";
const RATE: &str = "I/Y (rate)";
const N: &str = "N (periods)";

/// Every field as text. Empty is "not given".
#[derive(Clone, Copy, Default)]
pub struct Input<'a> {
    pub solve_for: &'a str,
    pub mode: &'a str,
    pub periods: &'a str,
    pub rate: &'a str,
    pub present_value: &'a str,
    pub payment: &'a str,
    pub future_value: &'a str,
    pub payments_per_year: &'a str,
    pub timing: &'a str,
    pub compounds_per_year: &'a str,
}

/// Money with a minus sign is money that you pay.
#[derive(Serialize, Debug)]
pub struct Solution {
    pub summary: String,
    pub solved_for: &'static str,
    pub answer: f64,
    pub answer_unit: &'static str,
    pub periods: f64,
    pub years: f64,
    pub rate_percent_per_year: f64,
    pub rate_percent_per_period: f64,
    /// None if it is above 10^9 %.
    pub effective_annual_rate_percent: Option<f64>,
    pub present_value: f64,
    pub payment: f64,
    pub future_value: f64,
    pub mode: &'static str,
    pub payments_per_year: u32,
    pub compounds_per_year: u32,
    pub timing: &'static str,
    /// PMT times N, with its sign; with the smaller last payment if there is one.
    pub total_of_payments: f64,
    pub total_you_pay: f64,
    pub total_you_receive: f64,
    /// What you receive minus what you pay.
    pub interest: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whole_payments: Option<WholePayments>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_rate_percent_per_year: Option<f64>,
    pub equation: &'static str,
    pub equation_with_numbers: String,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

/// For an N that is not a whole number.
#[derive(Serialize, Debug, Clone)]
pub struct WholePayments {
    pub full_payments: f64,
    pub future_value_after_full_payments: f64,
    pub future_value_with_one_more_full_payment: f64,
    /// One period after the full payments. None if interest alone is enough, or without payments.
    pub last_payment: Option<f64>,
}

impl Solution {
    pub fn report(&self) -> &str {
        &self.report
    }
}

fn choice(name: &str, text: &str, all: &[&'static str], default: &str) -> Result<&'static str, String> {
    let wanted = text.trim().to_lowercase();
    let wanted = if wanted.is_empty() { default } else { &wanted };
    all.iter().copied().find(|a| *a == wanted).ok_or_else(|| {
        let found = if wanted.is_empty() { "this is missing".into() } else { format!("\"{}\" is not possible", gizza_ai_number_text::shorten(text, 40)) };
        format!("{name}: {found}. Use one of: {}.", all.join(", "))
    })
}

/// The signs of PV, PMT and FV in a named mode.
fn signs(mode: &str) -> Option<[f64; 3]> {
    match mode {
        "loan" => Some([1.0, -1.0, -1.0]),
        "savings" => Some([-1.0, -1.0, 1.0]),
        "payout" => Some([-1.0, 1.0, 1.0]),
        _ => None,
    }
}

pub fn calculate(input: &Input) -> Result<Solution, String> {
    let mut notes = Vec::new();
    let solved_for = choice("solve_for", input.solve_for, &SOLVE_FOR, "")?;
    let mode = choice("mode", input.mode, &MODES, "signed")?;
    let timing = choice("timing", input.timing, &TIMINGS, "end")?;
    let begin = timing == "begin";
    let p: f64 = choice("payments_per_year", input.payments_per_year, &PAYMENTS, "12")?.parse().unwrap_or(12.0);
    let chosen = choice("compounds_per_year", input.compounds_per_year, &COMPOUNDING, "same")?;
    let compounding = Compounding { times: chosen.parse().unwrap_or(p), chosen: chosen != "same" };
    let c = compounding.times;

    let fields = [
        ("present_value", PV, tidy(PV, input.present_value)?),
        ("payment", PMT, tidy(PMT, input.payment)?),
        ("future_value", FV, tidy(FV, input.future_value)?),
        ("rate", RATE, tidy(RATE, input.rate)?),
        ("periods", N, tidy(N, input.periods)?),
    ];
    if let Some((_, name, text)) = fields.iter().find(|(key, _, text)| *key == solved_for && !text.is_empty()) {
        notes.push(format!("{name}: the value \"{}\" was not used, because this is what is calculated.", gizza_ai_number_text::shorten(text, 40)));
    }
    let n = match fields[4].2 {
        _ if solved_for == "periods" => 1.0,
        "" => return Err(format!("{N}: this is missing. Write the number of payments, such as 360, or a time such as \"30 years\".")),
        text => parse::periods(N, text, p, &mut notes)?,
    };
    let yearly = match fields[3].2 {
        _ if solved_for == "rate" => 0.0,
        "" => return Err(format!("{RATE}: this is missing. Write the rate per year in percent, such as 6%. Write 0 if there is no interest.")),
        text => parse::rate(RATE, text, p, compounding, &mut notes)?,
    };

    let mut values = [0.0; 3];
    let mut empty = Vec::new();
    let mut code: Option<(&str, &str)> = None;
    for (at, (key, name, text)) in fields.iter().take(3).enumerate() {
        if *key == solved_for {
            continue;
        }
        if text.is_empty() {
            empty.push(*name);
            continue;
        }
        let found = amount(name, text, (at == 1).then_some(p), &mut notes)?;
        if let Some(c) = found.currency {
            match code {
                Some((first, known)) if !same_currency(known, c) => {
                    return Err(format!("{first} is in {known} and {name} is in {c}. Use one currency: nothing is converted."));
                }
                _ => code = Some((name, c)),
            }
        }
        if found.signed && found.value != 0.0 && signs(mode).is_some_and(|s| s[at] < 0.0) {
            notes.push(format!("{name}: the sign of \"{text}\" was not used, because mode {mode} sets it: this is money that you pay."));
        }
        values[at] = match signs(mode) {
            None => found.value,
            Some(s) if found.value < 0.0 && s[at] > 0.0 => {
                return Err(format!("{name}: in mode {mode} this is money that you receive, so write it without a minus sign, or choose mode signed to use your own signs."));
            }
            Some(s) => found.value.abs() * s[at],
        };
    }
    for v in &mut values {
        *v += 0.0; // no -0
    }
    if !empty.is_empty() {
        notes.push(format!("{} {} left empty and {} as 0.", empty.join(" and "), if empty.len() == 1 { "was" } else { "were" }, if empty.len() == 1 { "counts" } else { "count" }));
    }
    let mut a = Amounts { pv: values[0], pmt: values[1], fv: values[2] };
    let given = || [("PV", "present_value", a.pv), ("PMT", "payment", a.pmt), ("FV", "future_value", a.fv)].into_iter().filter(|(_, key, _)| *key != solved_for);
    let used: Vec<(&str, f64)> = given().filter(|(_, _, v)| *v != 0.0).map(|(name, _, v)| (name, v)).collect();
    if used.is_empty() {
        let names: Vec<&str> = given().map(|(name, _, _)| name).collect();
        return Err(format!("There is no amount of money. Enter at least one of {} that is not 0.", names.join(" and ")));
    }
    if matches!(solved_for, "rate" | "periods") {
        both_signs(&used, mode, solved_for)?;
    }
    if mode == "signed" && matches!(solved_for, "payment" | "future_value") && used.len() == 2 && used.iter().all(|(_, v)| *v > 0.0) {
        let other = if solved_for == "payment" { "PMT" } else { "FV" };
        notes.push(format!("{} and {} are both positive, so they were read as money that you receive, and {other} is what you pay. For savings that you pay in choose mode savings, and for a loan that you pay off mode loan.", used[0].0, used[1].0));
    }

    let mut i = if c == p { yearly / 100.0 / p } else { (c / p * (yearly / 100.0 / c).ln_1p()).exp_m1() };
    let mut n = n;
    let mut yearly = yearly;
    let mut whole = None;
    let mut other_rate = None;
    match solved_for {
        "payment" => a.pmt = result(solve::payment(a, i, n, begin), &mut notes)?,
        "future_value" => a.fv = result(solve::future_value(a, i, n, begin), &mut notes)?,
        "present_value" => a.pv = result(solve::present_value(a, i, n, begin), &mut notes)?,
        "rate" => {
            if solve::every_rate(a, n, begin) {
                return Err(format!("Every rate fits: the only payment is made on the same day as {} and is just as large, so no money is ever lent. Change PMT, N or the timing.", if begin { "PV" } else { "FV" }));
            }
            let found = solve::rates(a, n, begin);
            let nominal = |i: f64| 100.0 * if c == p { i * p } else { c * (p / c * i.ln_1p()).exp_m1() };
            i = *found.first().ok_or_else(|| no_rate(a, n, begin, p))?;
            let found: Vec<f64> = found.into_iter().filter(|i| nominal(*i) <= 1e9).collect();
            if found.first() != Some(&i) {
                return Err(format!("The rate is {} {}, which is more than 10^9 % a year. Check the amounts, their signs and N.", percent(i * 100.0), names(p).1));
            }
            yearly = nominal(i);
            if let Some(second) = found.get(1).copied() {
                other_rate = Some(show::tidy(nominal(second)));
                notes.push(format!("Two rates fit, because the money changes direction twice: {} and {} a year. The answer is the one nearest to 0. Both are right for the equation, so decide with the net present value at a rate you can really get.", percent(yearly), percent(nominal(second))));
            }
            // With PV and FV on the same side this does not follow.
            if i < 0.0 && a.pv * a.fv <= 0.0 {
                notes.push("The rate is negative: less money comes back than was paid or lent. Check the amounts and N if you did not expect that.".into());
            }
        }
        _ => {
            n = find_periods(a, i, begin, p)?;
            if (n - n.round()).abs() <= 1e-9 * n.max(1.0) {
                n = n.round();
            } else {
                whole = Some(whole_payments(a, i, n, begin));
            }
        }
    }
    if !(i > -1.0) {
        return Err(format!("{RATE}: this rate loses everything in one period. Use a rate nearer to 0."));
    }

    if used.len() == 1 && [a.pv, a.pmt, a.fv].iter().filter(|v| **v != 0.0).count() == 1 && !notes.iter().any(|n| n == NOT_ZERO) {
        notes.push(NOT_ZERO.into());
    }
    if let Some(note) = surprise(a, mode, solved_for) {
        notes.push(note.into());
    }
    if solved_for != "periods" && n.fract() != 0.0 {
        notes.push("N is not a whole number. The equation is used with it as it is, as in Excel. An HP-12C counts the fraction as an odd first period, which gives another result if there are payments.".into());
    }
    if a.pmt == 0.0 && solved_for != "payment" && i != 0.0 && !compounding.chosen {
        notes.push(format!("There are no payments, so payments_per_year only sets how long a period is and how often interest is added: {}.", times(p)));
    }
    let total = match &whole {
        Some(w) => a.pmt * w.full_payments + w.last_payment.unwrap_or(0.0),
        None => a.pmt * n,
    };
    let parts = [a.pv, total, a.fv];
    let pay: f64 = -parts.iter().filter(|x| **x < 0.0).sum::<f64>() + 0.0;
    let receive: f64 = parts.iter().filter(|x| **x > 0.0).sum();
    if !(pay.max(receive) <= MAX_RESULT) {
        return Err(too_large());
    }
    if pay.max(receive) >= 1e11 {
        notes.push("Amounts this large are right to about 12 digits, so the cents can be off.".into());
    }
    let interest = receive - pay;
    let interest = if interest.abs() <= 1e-12 * receive.max(pay) { 0.0 } else { interest };
    let effective = 100.0 * (p * i.ln_1p()).exp_m1();

    let (answer, answer_unit) = match solved_for {
        "payment" => (a.pmt, "money per payment; negative is money you pay"),
        "future_value" => (a.fv, "money; negative is money you pay"),
        "present_value" => (a.pv, "money; negative is money you pay"),
        "rate" => (yearly, "percent per year, nominal"),
        _ => (n, "payments"),
    };
    let mut solution = Solution {
        summary: String::new(),
        solved_for,
        answer: show::tidy(answer),
        answer_unit,
        periods: show::tidy(n),
        years: show::tidy(n / p),
        rate_percent_per_year: show::tidy(yearly),
        rate_percent_per_period: show::tidy(i * 100.0),
        effective_annual_rate_percent: Some(show::tidy(effective)).filter(|e| *e <= 1e9),
        present_value: show::tidy(a.pv),
        payment: show::tidy(a.pmt),
        future_value: show::tidy(a.fv),
        mode,
        payments_per_year: p as u32,
        compounds_per_year: c as u32,
        timing,
        total_of_payments: show::tidy(total),
        total_you_pay: show::tidy(pay),
        total_you_receive: show::tidy(receive),
        interest: show::tidy(interest),
        whole_payments: whole.map(|w| WholePayments {
            full_payments: w.full_payments,
            future_value_after_full_payments: show::tidy(w.future_value_after_full_payments),
            future_value_with_one_more_full_payment: show::tidy(w.future_value_with_one_more_full_payment),
            last_payment: w.last_payment.map(show::tidy),
        }),
        other_rate_percent_per_year: other_rate,
        equation: if i == 0.0 { report::WITHOUT_INTEREST } else { report::EQUATION },
        equation_with_numbers: report::with_numbers(a, i, n, begin),
        notes,
        report: String::new(),
    };
    solution.summary = report::summary(&solution);
    solution.report = report::text(&solution);
    Ok(solution)
}

fn too_large() -> String {
    "The result is above 10^15, too large to be useful. Check the rate and the number of periods: the rate is per year, in percent.".into()
}

fn result(v: f64, notes: &mut Vec<String>) -> Result<f64, String> {
    if !(v.abs() <= MAX_RESULT) {
        return Err(too_large());
    }
    if v != 0.0 && v.abs() < 1e-9 {
        notes.push(NOT_ZERO.into());
        return Ok(0.0);
    }
    Ok(v + 0.0)
}

fn both_signs(used: &[(&str, f64)], mode: &str, solved_for: &str) -> Result<(), String> {
    let what = if solved_for == "rate" { "rate" } else { "number of periods" };
    if used.len() == 1 {
        return Err(format!("Only {} is not 0, so no {what} can be found. Enter at least two of PV, PMT and FV.", used[0].0));
    }
    if used.iter().any(|(_, v)| *v > 0.0) && used.iter().any(|(_, v)| *v < 0.0) {
        return Ok(());
    }
    let names: Vec<&str> = used.iter().map(|(name, _)| *name).collect();
    let names = names.join(" and ");
    Err(match mode {
        "loan" => format!("Mode loan needs a PV above 0, the money that you borrow. With only {names}, which you pay, no {what} fits."),
        "savings" => format!("Mode savings needs an FV above 0, the money that you get at the end. With only {names}, which you pay, no {what} fits."),
        "payout" => format!("Mode payout needs a PV above 0, the money that you pay in at the start. With only {names}, which you receive, no {what} fits."),
        _ => format!(
            "No {what} fits, because {names} have the same sign: you would only {} money. Money that you receive is positive and money that you pay is negative. Put a minus sign before what you pay, or choose mode loan, savings or payout, which set the signs.",
            if used[0].1 > 0.0 { "receive" } else { "pay" }
        ),
    })
}

fn no_rate(a: Amounts, n: f64, begin: bool, p: f64) -> String {
    let per = names(p).1;
    let (below, above) = (format!("below -99.99% {per}"), format!("above 1,000,000% {per}"));
    let outside = match solve::outside(a, n, begin) {
        (true, true) => Some(format!("{below} or {above}")),
        (true, false) => Some(below),
        (false, true) => Some(above),
        _ => None,
    };
    if let Some(outside) = outside {
        return format!("The rate would be {outside}, and is not calculated. Check the amounts, their signs and N.");
    }
    let mut text = "No rate fits: at every rate from -99.99% to 1,000,000% per period one side is worth more than the other.".to_string();
    if begin && a.pv * a.pmt < 0.0 && a.pmt.abs() >= a.pv.abs() && a.fv * a.pmt >= 0.0 {
        text += &format!(" The first payment is made at the start and is not smaller than PV ({}), so nothing is left on which interest could be paid.", money(a.pv.abs()));
    } else if a.pv * a.fv > 0.0 {
        text += &format!(" PV and FV have the same sign and PMT the other one. Without interest, the payments add up to {} and PV and FV to {}.", money((a.pmt * n).abs()), money((a.pv + a.fv).abs()));
    }
    text + " Check the amounts, their signs and N."
}

fn find_periods(a: Amounts, i: f64, begin: bool, p: f64) -> Result<f64, String> {
    let n = match solve::periods(a, i, begin) {
        Periods::Found(n) => n,
        Periods::AtStart => return Err("N would be 0: FV is already there at the start, because PV and FV are equal with opposite signs. Change FV.".into()),
        Periods::Any => return Err("Every number of periods fits: the payments are exactly the interest, so the balance never changes. Change PMT or FV.".into()),
        why => {
            // Interest on PV alone; with payments at the start, the first one is taken off before it.
            let interest = (a.pv * i / if begin { 1.0 + i } else { 1.0 }).abs();
            let mut text = "No number of periods fits: ".to_string();
            if a.pmt == 0.0 {
                text += if i == 0.0 { "without interest and payments, nothing changes." } else if i > 0.0 { "without payments, the amount only grows, and FV is smaller than PV." } else { "without payments and with a negative rate, the amount only shrinks, and FV is larger than PV." };
            } else if i > 0.0 && a.pv * a.pmt < 0.0 && a.pmt.abs() <= interest * (1.0 + 1e-12) {
                text += &if a.pv < 0.0 { format!("the money never runs out. The interest of one period is {0}, and a payment of {1} is not more than that. To use it up, PMT must be above {0}.", money(interest), money(a.pmt.abs())) } else { format!("the interest of one period is {0}, so a payment of {1} never brings the balance down. PMT must be above {0}, or the rate lower.", money(interest), money(a.pmt.abs())) };
            } else if why == Periods::Backwards {
                text += "with these amounts the balance moves away from FV, not towards it. Check the amounts and their signs.";
            } else {
                text += "the balance never reaches FV. Check the amounts and their signs.";
            }
            return Err(text);
        }
    };
    if n > MAX_PERIODS {
        return Err(format!("It would take {} payments ({}), above the limit of 100,000. Check PMT and the rate.", short(n, 0), years(n, p)));
    }
    Ok(n)
}

fn whole_payments(a: Amounts, i: f64, n: f64, begin: bool) -> WholePayments {
    let full = n.floor();
    // Back from FV over the part of a period, and then one period on. Starting at PV, the
    // interest of a thousand periods would take the cents away.
    let balance = if full == 0.0 { a.pv } else { solve::present_value(a, i, n - full, begin) };
    let after = -balance;
    let more = solve::future_value(Amounts { pv: balance, ..a }, i, 1.0, begin);
    // The last payment makes up the difference, one period later.
    let last = a.pmt + (more - a.fv) / if begin { 1.0 + i } else { 1.0 };
    let needed = a.pmt != 0.0 && last * a.pmt > 0.0 && last.abs() >= 1e-9;
    WholePayments {
        full_payments: full,
        future_value_after_full_payments: after + 0.0,
        future_value_with_one_more_full_payment: more + 0.0,
        last_payment: needed.then_some(last),
    }
}

/// In a named mode, an answer with the other sign than the mode expects.
fn surprise(a: Amounts, mode: &str, solved_for: &str) -> Option<&'static str> {
    Some(match (mode, solved_for) {
        ("loan", "payment") if a.pmt > 0.0 => "PMT came out as money that you receive: the balance you want to owe at the end (FV) is more than the loan grows to without payments.",
        ("loan", "future_value") if a.fv > 0.0 => "You pay more than the loan needs. FV is what you would get back. Solve for periods to see when the loan is paid off.",
        ("savings", "payment") if a.pmt > 0.0 => "PMT came out as money that you receive: what you start with (PV) already grows to more than FV, so you need not pay in.",
        ("savings", "present_value") if a.pv > 0.0 => "PV came out as money that you receive: the payments alone already grow to more than FV, so you need no money at the start.",
        ("payout", "payment") if a.pmt < 0.0 => "PMT came out as money that you pay: PV does not grow to FV by itself.",
        ("payout", "future_value") if a.fv < 0.0 => "The money does not last: FV is what would be missing at the end. Solve for periods to see how long it lasts.",
        _ => return None,
    })
}

/// For the page: what is still missing, before there is anything to calculate.
pub fn missing(input: &Input) -> Option<String> {
    let empty = |key: &str, text: &str| input.solve_for != key && text.trim().is_empty();
    let money = [("present_value", input.present_value), ("payment", input.payment), ("future_value", input.future_value)];
    let no_money = money.iter().all(|(key, text)| *key == input.solve_for || text.trim().is_empty());
    let mut parts = Vec::new();
    if empty("periods", input.periods) {
        parts.push("N");
    }
    if empty("rate", input.rate) {
        parts.push("I/Y");
    }
    if no_money {
        parts.push("an amount of money");
    }
    (!parts.is_empty()).then(|| if parts.len() == 3 { String::new() } else { format!("Still to enter: {}.", parts.join(" and ")) })
}

fn directions(v: f64) -> &'static str {
    if v < 0.0 { "you pay" } else if v > 0.0 { "you receive" } else { "" }
}

fn every(p: u32) -> &'static str {
    names(f64::from(p)).0
}

fn each(p: u32) -> &'static str {
    names(f64::from(p)).1
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_input;
