//! Dilution of a stock solution: C1 × V1 = C2 × V2, solved for any one value.
//! Everything follows from the dilution factor C1 ÷ C2 = V2 ÷ V1.
mod parse;
mod show;
#[cfg(test)]
mod tests;

pub use parse::{MAX_CHARS, MAX_VALUE, MIN_VALUE};
use parse::{Concentration, Kind, Quantity, Target};
use show::{number, round};

/// More mol/L than pure water has (55.5) with some margin.
const DOUBTFUL_MOLARITY: f64 = 60.0;
/// In g/L. The densest solutions, of thallium salts, are near 4250 g/L.
const DOUBTFUL_CONCENTRATION: f64 = 5000.0;
/// In mol/L. Commercial strong acids and alkalis have 10 or more.
const CONCENTRATED: f64 = 10.0;
/// Percent, from which mixing changes the volume noticeably.
const STRONG_PERCENT: f64 = 20.0;
/// In L. Pipettes are not accurate below about 1 µL.
const SMALL_VOLUME: f64 = 1e-6;
/// Errors that one more value would solve start with this.
pub const NEED_MORE: &str = "One more value is needed";

/// All fields as text. The one to calculate is blank or "solve".
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub stock_concentration: &'a str,
    pub stock_volume: &'a str,
    pub final_concentration: &'a str,
    pub final_volume: &'a str,
}

impl Input<'_> {
    /// How many fields are filled in.
    pub fn filled(&self) -> usize {
        [self.stock_concentration, self.stock_volume, self.final_concentration, self.final_volume].iter().filter(|s| !parse::is_unknown(s)).count()
    }
}

/// Texts have a unit if one was entered. Numbers are rounded to 6 significant digits.
#[derive(Debug)]
pub struct Dilution {
    /// "stock_concentration", "stock_volume", "final_concentration", "final_volume"
    /// or "dilution_factor".
    pub solved_for: &'static str,
    pub result: String,
    pub stock_concentration: Option<String>,
    pub final_concentration: Option<String>,
    pub stock_volume: Option<String>,
    pub solvent_to_add: Option<String>,
    pub final_volume: Option<String>,
    /// Stock, solvent and total in L, if the volume has a unit.
    pub liters: Option<[f64; 3]>,
    pub dilution_factor: f64,
    /// "1 part of stock + 9 parts of solvent"
    pub parts: String,
    pub calculation: String,
    pub preparation: Option<String>,
    pub notes: Vec<String>,
    report: String,
}

impl Dilution {
    /// The result as text for the page.
    pub fn report(&self) -> &str {
        &self.report
    }
}

/// Stock and total volume in the same unit, L if there is one.
struct Volumes {
    stock: f64,
    total: f64,
    has_unit: bool,
}

impl Volumes {
    fn text(&self, value: f64) -> String {
        if self.has_unit && value == 0.0 {
            "0 mL".into()
        } else if self.has_unit {
            show::volume(value)
        } else {
            number(value)
        }
    }
}

/// The factor, 1 if only rounding makes it differ, or None if it is below 1.
fn at_least_one(factor: f64) -> Option<f64> {
    if (factor - 1.0).abs() < 1e-9 {
        Some(1.0)
    } else {
        (factor > 1.0).then_some(factor)
    }
}

fn factor_of_volumes(stock: &Quantity, total: &Quantity, notes: &mut Vec<String>) -> Result<f64, String> {
    let (s, t) = (stock.text(), total.text());
    if stock.label.is_empty() != total.label.is_empty() {
        let (name, other, sample) = if stock.label.is_empty() { ("stock_volume", "final volume", format!("{s} {}", total.label)) } else { ("final_volume", "stock volume", format!("{t} {}", stock.label)) };
        return Err(format!("{name} has no unit, but the {other} has one. Write the unit, such as {sample}."));
    }
    if stock.label.is_empty() {
        notes.push("The volumes have no unit. They were read as numbers in the same unit.".into());
    }
    at_least_one(total.base() / stock.base())
        .ok_or_else(|| format!("The final volume ({t}) is smaller than the stock volume ({s}). The final volume is the total after dilution, stock plus solvent. If {t} is the solvent that is added, add {s} to it."))
}

pub fn calculate(input: &Input) -> Result<Dilution, String> {
    let mut notes = Vec::new();
    let c1 = parse::stock_concentration(input.stock_concentration, &mut notes)?;
    let v1 = parse::volume(input.stock_volume, &parse::STOCK_VOLUME, &mut notes)?;
    let target = parse::target(input.final_concentration, &mut notes)?;
    let v2 = parse::volume(input.final_volume, &parse::FINAL_VOLUME, &mut notes)?;
    let has_ratio = matches!(target, Some(Target::Factor(_)));

    // From the concentrations or the ratio, with the text of the division.
    let known = match (&c1, &target) {
        (_, Some(Target::Factor(f))) => Some(at_least_one(*f).ok_or("final_concentration: a dilution cannot be stronger than the stock.")?),
        (Some(stock), Some(Target::Concentration(t))) => {
            let (a, b) = parse::comparable(stock, t, &mut notes)?;
            Some(at_least_one(a / b).ok_or_else(|| {
                format!("The final concentration ({}) is higher than the stock concentration ({}). Adding solvent only lowers a concentration: use a stronger stock or a lower final concentration, and check that the two are not swapped.", t.q.text(), stock.q.text())
            })?)
        }
        _ => None,
    };
    let c2 = match &target {
        Some(Target::Concentration(c)) => Some(c),
        _ => None,
    };

    let c1_text = c1.as_ref().map(|c| c.q.text());
    let c2_text = c2.map(|c| c.q.text());
    let (solved_for, factor, volumes, calculation) = match (known, &v1, &v2) {
        (Some(_), Some(_), Some(_)) if has_ratio => return Err("The dilution and both volumes are given, so there is nothing to calculate. Empty one of these fields, or write solve in it.".into()),
        (Some(f), Some(_), Some(_)) => {
            // Four values that do not belong together are worth a word. Volumes with and without a unit cannot be compared.
            let fit = match (v1, v2) {
                (Some(stock), Some(total)) if stock.label.is_empty() == total.label.is_empty() && (total.base() / stock.base() / f - 1.0).abs() > 1e-3 => " They do not fit together: the concentrations differ by another factor than the volumes.",
                _ => "",
            };
            return Err(format!("All values are filled in, so there is nothing to calculate.{fit} Empty the field you want to calculate, or write solve in it."));
        }
        (Some(f), None, Some(total)) => {
            let v = Volumes { stock: total.base() / f, total: total.base(), has_unit: !total.label.is_empty() };
            let (t, answer) = (total.text(), v.text(v.stock));
            let text = match (&c1_text, &c2_text) {
                (Some(a), Some(b)) => format!("stock volume = final volume × final concentration ÷ stock concentration = {t} × {b} ÷ {a} = {answer}"),
                _ => format!("stock volume = final volume ÷ dilution factor = {t} ÷ {} = {answer}", number(f)),
            };
            ("stock_volume", f, Some(v), text)
        }
        (Some(f), Some(stock), None) => {
            let v = Volumes { stock: stock.base(), total: stock.base() * f, has_unit: !stock.label.is_empty() };
            let (s, answer) = (stock.text(), v.text(v.total));
            let text = match (&c1_text, &c2_text) {
                (Some(a), Some(b)) => format!("final volume = stock volume × stock concentration ÷ final concentration = {s} × {a} ÷ {b} = {answer}"),
                _ => format!("final volume = stock volume × dilution factor = {s} × {} = {answer}", number(f)),
            };
            ("final_volume", f, Some(v), text)
        }
        (Some(f), None, None) => match (&c1, &c1_text, &c2_text) {
            (Some(_), Some(a), Some(b)) => ("dilution_factor", f, None, format!("dilution factor = stock concentration ÷ final concentration = {a} ÷ {b} = {}", number(f))),
            (Some(c), Some(a), None) => ("final_concentration", f, None, format!("final concentration = stock concentration ÷ dilution factor = {a} ÷ {} = {}", number(f), show::concentration(c, 1.0 / f))),
            _ => return Err(format!("{NEED_MORE}: besides the dilution, enter the final volume, the stock volume or the stock concentration.")),
        },
        (None, Some(stock), Some(total)) => {
            let f = factor_of_volumes(stock, total, &mut notes)?;
            let v = Volumes { stock: stock.base(), total: total.base(), has_unit: !stock.label.is_empty() };
            let (s, t) = (stock.text(), total.text());
            match (&c1, c2) {
                (Some(c), _) => ("final_concentration", f, Some(v), format!("final concentration = stock concentration × stock volume ÷ final volume = {} × {s} ÷ {t} = {}", c.q.text(), show::concentration(c, 1.0 / f))),
                (None, Some(c)) => ("stock_concentration", f, Some(v), format!("stock concentration = final concentration × final volume ÷ stock volume = {} × {t} ÷ {s} = {}", c.q.text(), show::concentration(c, f))),
                (None, None) => ("dilution_factor", f, Some(v), format!("dilution factor = final volume ÷ stock volume = {t} ÷ {s} = {}", number(f))),
            }
        }
        (None, _, _) => {
            return Err(match (&c1, c2, v1.is_some(), v2.is_some()) {
                (Some(_), _, true, _) => format!("{NEED_MORE}: the final concentration or the final volume."),
                (Some(_), _, _, true) => format!("{NEED_MORE}: the final concentration or the stock volume."),
                (_, Some(_), true, _) => format!("{NEED_MORE}: the stock concentration or the final volume."),
                (_, Some(_), _, true) => format!("{NEED_MORE}: the stock concentration or the stock volume."),
                _ => "Not enough values. Enter three of stock concentration, stock volume, final concentration and final volume, and write solve in the fourth. Or enter a dilution such as 1:10 as the final concentration, and one volume.".into(),
            })
        }
    };

    // The concentration that was not entered.
    let stock_concentration = c1_text.or_else(|| if solved_for == "stock_concentration" { c2.map(|c| show::concentration(c, factor)) } else { None });
    let final_concentration = c2_text.or_else(|| c1.as_ref().map(|c| show::concentration(c, 1.0 / factor)));
    let strongest: Option<(&Concentration, f64)> = c1.as_ref().map(|c| (c, 1.0)).or(c2.map(|c| (c, if solved_for == "stock_concentration" { factor } else { 1.0 })));
    if let Some((c, scale)) = strongest {
        let (typed, base) = (c.q.typed() * scale, c.q.base() * scale);
        let percent = matches!(c.kind, Kind::Percent | Kind::VolumePercent);
        if percent && round(typed) > 100.0 {
            return Err(format!("The stock would need {}%, which is more than 100%, so this dilution is not possible. Check the numbers and units.", number(typed)));
        }
        if c.is_parts() && round(base) > 1000.0 {
            return Err(format!("The stock would need {}, which is more than the whole solution, so this dilution is not possible. Check the numbers and units.", show::concentration(c, scale)));
        }
        if c.kind == Kind::Molar && base > DOUBTFUL_MOLARITY {
            notes.push(format!("{} M is more than the 55.5 M of pure water, so it is unlikely for a solution. Check the units.", number(base)));
        } else if c.kind == Kind::Mass && base >= DOUBTFUL_CONCENTRATION {
            notes.push(format!("{} g/L is more than any ordinary solution can hold. Check the units.", number(base)));
        } else if matches!(c.kind, Kind::Molar | Kind::Normal) && base >= CONCENTRATED && factor > 1.0 {
            notes.push("If the stock is a concentrated acid or alkali, mixing it with water gives off heat: put most of the water in first, then add the stock slowly.".into());
        } else if percent && typed >= STRONG_PERCENT && factor > 1.0 {
            notes.push("Strong solutions of liquids such as alcohol shrink when they are mixed with water: fill up to the final volume instead of measuring the solvent.".into());
            if c.kind == Kind::Percent {
                notes.push("% was read as an amount per volume (w/v or v/v). Concentrated acids are labelled in % by mass, for which this is not exact: use their molarity instead.".into());
            }
        }
    }
    let one_volume = v1.is_some() != v2.is_some();
    if one_volume && volumes.as_ref().is_some_and(|v| !v.has_unit) {
        notes.push("The volume has no unit, so the calculated volumes are in the same unit as the one that was entered.".into());
    }
    let one_concentration = c1.is_some() != c2.is_some();
    if one_concentration && c1.as_ref().or(c2).is_some_and(|c| c.kind == Kind::Plain) {
        notes.push("The concentration has no unit, so the calculated one is in the same unit.".into());
    }
    if factor == 1.0 {
        notes.push("Both concentrations are the same, so nothing is diluted and no solvent is needed.".into());
    }
    if volumes.is_none() {
        notes.push("Enter a stock volume or a final volume to get the amounts to mix.".into());
    }
    if let Some(v) = volumes.as_ref().filter(|v| v.has_unit && v.stock < SMALL_VOLUME * (1.0 - 1e-9) && solved_for == "stock_volume") {
        let step = [10.0, 100.0, 1000.0].into_iter().find(|k| round(v.stock * k) >= SMALL_VOLUME && *k < factor * (1.0 - 1e-9));
        notes.push(match step {
            Some(k) => format!(
                "{} is hard to pipette accurately. You can dilute in two steps: first 1 part of stock + {} parts of solvent, then take {} of that and fill up to {}.",
                v.text(v.stock), number(k - 1.0), v.text(v.stock * k), v.text(v.total)
            ),
            None => format!("{} is hard to pipette accurately. Dilute in several steps, or make a larger volume.", v.text(v.stock)),
        });
    }

    let solvent_parts = number(factor - 1.0);
    let parts = format!("1 part of stock + {solvent_parts} {} of solvent", if solvent_parts == "1" { "part" } else { "parts" });
    // What was entered is shown as entered.
    let volume_text = |entered: &Option<Quantity>, value: fn(&Volumes) -> f64| volumes.as_ref().map(|v| entered.as_ref().map_or_else(|| v.text(value(v)), Quantity::text));
    let stock_volume = volume_text(&v1, |v| v.stock);
    let final_volume = volume_text(&v2, |v| v.total);
    let solvent_to_add = volumes.as_ref().map(|v| v.text(if factor == 1.0 { 0.0 } else { v.total - v.stock }));
    let preparation = match (solved_for, &stock_volume, &final_volume, &solvent_to_add) {
        ("stock_volume" | "final_volume", Some(s), Some(t), Some(add)) if factor > 1.0 => Some(format!("Take {s} of the stock and fill up to a final volume of {t} with solvent. That is about {add} of solvent.")),
        _ => None,
    };

    let fold = number(factor);
    let rows = [
        ("stock_volume", "Stock volume", stock_volume.clone()),
        ("solvent_to_add", "Solvent to add", solvent_to_add.clone()),
        ("final_volume", "Final volume", final_volume.clone()),
        ("stock_concentration", "Stock concentration", stock_concentration.clone()),
        ("final_concentration", "Final concentration", final_concentration.clone().or_else(|| has_ratio.then(|| format!("1/{fold} of the stock")))),
        ("dilution_factor", "Dilution factor", Some(format!("{fold} ({parts})"))),
    ];
    let result = match solved_for {
        "dilution_factor" => fold,
        _ => rows.iter().find(|r| r.0 == solved_for).and_then(|r| r.2.clone()).unwrap_or_default(),
    };
    let mut report = String::new();
    for (_, name, value) in rows.iter().filter(|r| r.0 == solved_for) {
        report += &format!("{name}: {}\n", value.as_deref().unwrap_or(""));
    }
    for (_, name, value) in rows.iter().filter(|r| r.0 != solved_for) {
        if let Some(value) = value {
            report += &format!("\n{name}: {value}");
        }
    }
    report += &format!("\n\nCalculation: {calculation}");
    if let Some(p) = &preparation {
        report += &format!("\n\nTo prepare it: {p}");
    }
    if !notes.is_empty() {
        report += "\n\nNotes:";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }
    Ok(Dilution {
        solved_for,
        result,
        stock_concentration,
        final_concentration,
        stock_volume,
        solvent_to_add,
        final_volume,
        liters: volumes.filter(|v| v.has_unit).map(|v| [round(v.stock), if factor == 1.0 { 0.0 } else { round(v.total - v.stock) }, round(v.total)]),
        dilution_factor: round(factor),
        parts,
        calculation,
        preparation,
        notes,
        report,
    })
}
