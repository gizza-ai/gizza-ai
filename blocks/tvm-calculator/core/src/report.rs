//! The result as text.
use crate::show::{many, money, percent, plain, short, times, years};
use crate::solve::Amounts;
use crate::{directions, each, every, Solution};

pub const EQUATION: &str = "PV × (1 + i)^N + PMT × (1 + i × b) × ((1 + i)^N - 1) / i + FV = 0";
pub const WITHOUT_INTEREST: &str = "PV + PMT × N + FV = 0";

pub fn with_numbers(a: Amounts, i: f64, n: f64, begin: bool) -> String {
    let number = |v: f64| if v < 0.0 { format!("({})", plain(v)) } else { plain(v) };
    let (pv, pmt, fv, n) = (number(a.pv), number(a.pmt), number(a.fv), plain(n));
    if i == 0.0 {
        return format!("{pv} + {pmt} × {n} + {fv} = 0");
    }
    let (growth, i) = (format!("(1 + {})^{n}", number(i)), number(i));
    format!("{pv} × {growth} + {pmt} × (1 + {i} × {}) × ({growth} - 1) / {i} + {fv} = 0", u8::from(begin))
}

fn when(s: &Solution) -> String {
    format!("{} of the period", if s.timing == "begin" { "at the beginning" } else { "at the end" })
}

fn count(n: f64) -> String {
    many(n, "payment")
}

pub fn summary(s: &Solution) -> String {
    let size = |v: f64| money(v.abs());
    let time = years(s.periods, f64::from(s.payments_per_year));
    match s.solved_for {
        "payment" if s.payment == 0.0 => "PMT is 0.00.".into(),
        "payment" => format!("PMT is {}: {} {} {}, {}, for {time}.", money(s.payment), directions(s.payment), size(s.payment), every(s.payments_per_year), when(s)),
        "future_value" => {
            let text = match (s.mode, s.future_value) {
                (_, 0.0) => "no money is left".to_string(),
                ("loan", v) if v < 0.0 => format!("you still owe {}", size(v)),
                (_, v) => format!("{} {}", directions(v), size(v)),
            };
            format!("FV is {}: {text} after {time}.", money(s.future_value))
        }
        "present_value" if s.present_value == 0.0 => "PV is 0.00.".into(),
        "present_value" => format!("PV is {}: {} {} at the start.", money(s.present_value), directions(s.present_value), size(s.present_value)),
        "rate" => format!("I/Y is {} a year ({} {}).", percent(s.rate_percent_per_year), percent(s.rate_percent_per_period), each(s.payments_per_year)),
        _ => {
            let mut text = format!("N is {} ({time})", short(s.periods, 4));
            if let Some(w) = &s.whole_payments {
                match w.last_payment {
                    Some(last) if w.full_payments == 0.0 => text += &format!(": one payment of {} is enough", size(last)),
                    Some(last) => text += &format!(": {} of {} and a last one of {}", if w.full_payments == 1.0 { "1 full payment".into() } else { format!("{} full payments", plain(w.full_payments)) }, size(s.payment), size(last)),
                    None if s.payment != 0.0 => text += &format!(": {}, and interest does the rest", count(w.full_payments)),
                    None => {}
                }
            }
            text + "."
        }
    }
}

pub fn text(s: &Solution) -> String {
    let mut out = format!("{}\n\n", s.summary);
    let p = f64::from(s.payments_per_year);
    let side = |v: f64, rest: String| if v == 0.0 { String::new() } else { format!("{} {rest}", directions(v)) };
    let rows = [
        ("periods", "N    payments", short(s.periods, 4), years(s.periods, p)),
        ("rate", "I/Y  rate per year", percent(s.rate_percent_per_year), format!("{} {}", percent(s.rate_percent_per_period), each(s.payments_per_year))),
        ("present_value", "PV   present value", money(s.present_value), side(s.present_value, "at the start".into())),
        ("payment", "PMT  payment", money(s.payment), side(s.payment, every(s.payments_per_year).into())),
        ("future_value", "FV   future value", money(s.future_value), side(s.future_value, "at the end".into())),
    ];
    let width = rows.iter().map(|r| r.2.len()).max().unwrap_or(0).min(80);
    for (key, name, value, remark) in &rows {
        let mark = if *key == s.solved_for { ">" } else { " " };
        out += format!("{mark} {name:<18}  {value:>width$}  {remark}").trim_end();
        out.push('\n');
    }

    out.push('\n');
    let mut lines = Vec::new();
    if s.payment != 0.0 {
        let how = match &s.whole_payments {
            Some(w) => match w.last_payment {
                Some(last) => format!("{} × {} + {}", plain(w.full_payments), money(s.payment.abs()), money(last.abs())),
                None => format!("{} × {}", plain(w.full_payments), money(s.payment.abs())),
            },
            None => format!("{} × {}", short(s.periods, 4), plain(s.payment.abs())),
        };
        lines.push(("Payments are made", if s.timing == "begin" { "at the beginning of each period" } else { "at the end of each period" }.into()));
        lines.push(("Total of payments", format!("{} ({how})", money(s.total_of_payments.abs()))));
    }
    lines.push(("Total you pay", money(s.total_you_pay)));
    lines.push(("Total you receive", money(s.total_you_receive)));
    lines.push(match s.interest {
        v if v < 0.0 => ("Interest you pay", money(-v)),
        v if v > 0.0 => ("Interest you earn", money(v)),
        _ => ("Interest", "0.00".into()),
    });
    if let Some(e) = s.effective_annual_rate_percent {
        lines.push(("Effective rate", format!("{} a year", percent(e))));
    }
    if s.compounds_per_year != s.payments_per_year {
        lines.push(("Compounded", times(f64::from(s.compounds_per_year))));
    }
    for (name, value) in lines {
        out += &format!("{name:<18}  {value}\n");
    }

    if let Some(w) = &s.whole_payments {
        out += "\nN is not a whole number\n";
        let state = |v: f64| match (s.mode, v) {
            ("loan", v) if v < 0.0 => format!("{} (you still owe this)", money(v)),
            _ => money(v),
        };
        out += &format!("FV after {}: {}\n", count(w.full_payments), state(w.future_value_after_full_payments));
        out += &format!("FV after {}: {}\n", count(w.full_payments + 1.0), state(w.future_value_with_one_more_full_payment));
        if let Some(last) = w.last_payment {
            out += &format!("To end exactly at {}, make the last payment {}, one period after the full payments.\n", money(s.future_value), money(last.abs()));
        }
    }
    if !s.notes.is_empty() {
        out += "\nNotes\n";
        s.notes.iter().for_each(|n| out += &format!("- {n}\n"));
    }
    out += &format!("\nEquation\n{}\n{}\n", s.equation, s.equation_with_numbers);
    out += "i is the rate per period, as a fraction. ";
    if s.rate_percent_per_period != 0.0 {
        out += "b is 1 for payments at the beginning of a period, and 0 at the end. ";
    }
    out += "Minus is money that you pay. Totals use the amounts before rounding.";
    out
}
