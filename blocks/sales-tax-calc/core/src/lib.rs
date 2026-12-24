//! Sales tax and VAT: net, tax and gross from one amount and a rate, in exact
//! decimal arithmetic.
mod parse;
#[cfg(test)]
mod tests;

pub use parse::{MAX_CHARS, MAX_INT_DIGITS, MAX_PARTS, MAX_RATE};
use parse::{Amount, Rate};

/// Decimals of the amount, the rate and the result.
pub const MAX_DECIMALS: u32 = 6;
/// 100% in the unit of a rate, a millionth of a percent.
const HUNDRED: i128 = 100_000_000;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Add,
    Remove,
    FromTax,
}

/// How the tax is rounded. Works on magnitudes, so a refund mirrors its sale.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Rounding {
    Nearest,
    Down,
    Up,
}

/// All fields as text, blank for the default.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub amount: &'a str,
    /// The amount was a number and not text, so 1.459 cannot be 1459 with a thousands
    /// point. Digits, a point and a minus sign only.
    pub amount_is_number: bool,
    pub rate: &'a str,
    pub mode: &'a str,
    pub rounding: &'a str,
    pub decimals: &'a str,
}

#[derive(Debug)]
pub struct Part {
    pub rate: String,
    pub tax: String,
}

/// Amounts are decimal text without the currency, such as "-1234.50".
#[derive(Debug)]
pub struct Tax {
    /// One line with the answer and how the input was read.
    pub summary: String,
    pub net: String,
    pub tax: String,
    pub gross: String,
    /// In percent, without the sign.
    pub rate: String,
    pub calculation: String,
    /// The tax of each rate, if several were added up.
    pub parts: Vec<Part>,
    pub notes: Vec<String>,
    report: String,
}

impl Tax {
    /// The result as text for the page.
    pub fn report(&self) -> &str {
        &self.report
    }
}

fn pow10(n: u32) -> i128 {
    10_i128.pow(n)
}

/// num / den for magnitudes.
fn divide(num: i128, den: i128, rounding: Rounding) -> i128 {
    let (q, r) = (num / den, num % den);
    let up = match rounding {
        Rounding::Nearest => 2 * r >= den,
        Rounding::Down => false,
        Rounding::Up => r > 0,
    };
    q + i128::from(up)
}

fn decimals_text(n: u32) -> String {
    format!("{n} decimal{}", if n == 1 { "" } else { "s" })
}

/// `units` × 10^-decimals as text.
fn plain(units: i128, decimals: u32) -> String {
    let one = pow10(decimals);
    match decimals {
        0 => units.to_string(),
        _ => format!("{}.{:0w$}", units / one, units % one, w = decimals as usize),
    }
}

/// Millionths as text without zeros at the end.
fn trimmed(millionths: i128) -> String {
    plain(millionths, MAX_DECIMALS).trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn calculate(input: &Input) -> Result<Tax, String> {
    let mode = match input.mode.trim() {
        "" | "add" => Mode::Add,
        "remove" => Mode::Remove,
        "from-tax" => Mode::FromTax,
        _ => return Err("mode must be add (the amount is without tax), remove (the amount includes tax) or from-tax (the amount is the tax).".into()),
    };
    let rounding = match input.rounding.trim() {
        "" | "nearest" => Rounding::Nearest,
        "down" => Rounding::Down,
        "up" => Rounding::Up,
        _ => return Err("rounding must be nearest, down or up.".into()),
    };
    let wanted = match input.decimals.trim() {
        "" => None,
        s => match s.parse::<u32>() {
            Ok(d) if d <= MAX_DECIMALS => Some(d),
            _ => return Err(format!("decimals must be a whole number from 0 to {MAX_DECIMALS}, or empty for automatic.")),
        },
    };
    let mut notes = Vec::new();
    let amount = parse::amount(input.amount, input.amount_is_number, &mut notes)?;
    let rate = parse::rate(input.rate, &mut notes)?;
    let decimals = match wanted {
        Some(d) if d < amount.decimals => {
            return Err(format!(
                "The amount has {}, so decimals must be at least {}. Or round the amount first.",
                decimals_text(amount.decimals),
                amount.decimals
            ))
        }
        Some(d) => d,
        None => {
            if amount.decimals > amount.currency_decimals {
                notes.push(format!("Rounded to {}, because the amount has that many. Set decimals to change this.", decimals_text(amount.decimals)));
            }
            amount.decimals.max(amount.currency_decimals)
        }
    };
    work_out(&amount, &rate, mode, rounding, decimals, notes)
}

fn work_out(amount: &Amount, rate: &Rate, mode: Mode, rounding: Rounding, decimals: u32, mut notes: Vec<String>) -> Result<Tax, String> {
    // Values in millionths are divided by this to get units of the last decimal.
    let step = pow10(MAX_DECIMALS - decimals);
    let given = amount.millionths / step;
    let r = rate.total;
    // The calculated number is num / den in millionths.
    let (num, den) = match mode {
        Mode::Add => (amount.millionths * r, HUNDRED),
        Mode::Remove => (amount.millionths * r, HUNDRED + r),
        Mode::FromTax if r == 0 => return Err("With a rate of 0% there is no tax to calculate from. Enter a rate above 0.".into()),
        Mode::FromTax => (amount.millionths * HUNDRED, r),
    };
    let rounded = divide(num, den * step, if mode == Mode::FromTax { Rounding::Nearest } else { rounding });
    let (net, tax) = match mode {
        Mode::Add => (given, rounded),
        Mode::Remove => (given - rounded, rounded),
        Mode::FromTax => (rounded, given),
    };
    let gross = net + tax;

    let sign = |units: i128| if amount.negative && units != 0 { "-" } else { "" };
    let bare = |units: i128| format!("{}{}", sign(units), plain(units, decimals));
    let money = |units: i128| format!("{}{}{}{}", sign(units), amount.prefix, plain(units, decimals), amount.suffix);
    let percent = format!("{}%", trimmed(r));

    let calculation = {
        let a = format!("{}{}", sign(given), trimmed(amount.millionths));
        let p = trimmed(r);
        let formula = match mode {
            Mode::Add => format!("tax = {a} × {p} ÷ 100"),
            Mode::Remove => format!("tax = {a} × {p} ÷ (100 + {p})"),
            Mode::FromTax => format!("net = {a} × 100 ÷ {p}"),
        };
        let exact = num % den == 0;
        let shown = divide(num, den, Rounding::Nearest);
        let value = format!("{}{}", sign(shown), trimmed(shown));
        let mut text = format!("{formula} {} {value}", if exact { "=" } else { "≈" });
        if num % (den * step) != 0 {
            let how = match (mode, rounding) {
                (Mode::FromTax, _) | (_, Rounding::Nearest) => "",
                (_, Rounding::Down) => " down",
                (_, Rounding::Up) => " up",
            };
            text += &format!(", rounded{how} to {}", bare(rounded));
        }
        text
    };

    let mut parts = Vec::new();
    if rate.parts.len() > 1 && mode != Mode::FromTax {
        let taxes: Vec<i128> = rate.parts.iter().map(|p| divide(amount.millionths * p, den * step, rounding)).collect();
        let sum: i128 = taxes.iter().sum();
        if sum != tax {
            notes.push(format!(
                "Each tax rounded on its own adds up to {}, not {}. The result rounds once, on the combined rate. Receipts that list each tax can show the other total.",
                money(sum),
                money(tax)
            ));
        }
        parts = rate.parts.iter().zip(taxes).map(|(p, t)| Part { rate: trimmed(*p), tax: bare(t) }).collect();
    }
    if mode == Mode::Remove {
        let again = net + divide(net * r, HUNDRED, rounding);
        if again != gross {
            notes.push(format!(
                "Adding {percent} to {} gives {} after rounding, not {}. This is only a rounding effect: the tax above is the tax contained in {}.",
                money(net),
                money(again),
                money(gross),
                money(gross)
            ));
        }
    }
    if mode == Mode::FromTax {
        if given != 0 {
            // Half a unit of the tax, seen in the net.
            let off = divide(HUNDRED, 2 * r, Rounding::Up);
            notes.push(format!("If the tax was itself a rounded amount, the net can be off by up to {}.", plain(off, decimals)));
        }
        if rounding != Rounding::Nearest {
            notes.push("The rounding setting applies to a calculated tax. Here the net was calculated, and rounded to the nearest unit.".into());
        }
    }
    if amount.negative && given != 0 {
        notes.push("The amount is negative, as for a refund or credit note, so net, tax and gross are negative too.".into());
    }

    let summary = match mode {
        Mode::Add => format!("{} without tax, plus {percent} tax, is {}", money(net), money(gross)),
        Mode::Remove => format!("{} including {percent} tax is {} without tax", money(gross), money(net)),
        Mode::FromTax => format!("{} is the {percent} tax on {}", money(tax), money(net)),
    };
    let mut report = format!("{summary}\n\nNet (without tax): {}\nTax ({percent}): {}\n", money(net), money(tax));
    for (p, part) in rate.parts.iter().zip(&parts) {
        report += &format!("  of which {}%: {}{}{}{}\n", trimmed(*p), if part.tax.starts_with('-') { "-" } else { "" }, amount.prefix, part.tax.trim_start_matches('-'), amount.suffix);
    }
    report += &format!("Gross (with tax): {}\n\nCalculation: {calculation}", money(gross));
    if !notes.is_empty() {
        report += "\n\nNotes:";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }
    Ok(Tax { summary, net: bare(net), tax: bare(tax), gross: bare(gross), rate: trimmed(r), calculation, parts, notes, report })
}
