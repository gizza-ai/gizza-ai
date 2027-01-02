//! Empirical formula, and molecular formula with a molar mass, from the percentages or
//! masses of the elements.
mod elements;
mod parse;
mod solve;
#[cfg(test)]
mod tests;

pub use parse::{MAX_MASS, MAX_MOLAR_MASS, MIN_MASS, MIN_MOLAR_MASS, SUM_NOTED, SUM_OK};
use solve::Candidate;
pub use solve::{MAX_ATOMS, MAX_MASS_ERROR};

pub const MAX_CHARS: usize = 2000;
pub const MAX_ELEMENTS: usize = 20;
/// Percentage points. The usual limit for elemental analyses in journals.
pub const DEFAULT_TOLERANCE: f64 = 0.4;
pub const MIN_TOLERANCE: f64 = 0.1;
pub const MAX_TOLERANCE: f64 = 5.0;
/// Share of a formula in the weight of all formulas from which it is certain.
const CERTAIN: f64 = 0.9;
/// Below this share, or that of a formula beyond the tolerance, there is no result.
const UNSETTLED: f64 = 0.12;
/// Largest difference in percentage points that is explained by few digits.
pub const MAX_ROUNDING: f64 = 1.5;
/// Weight, relative to the best formula, from which another one is named.
const RIVAL: f64 = 0.01;
pub const MAX_RIVALS: usize = 5;
/// A molar mass that is further off, relative to it, leaves doubt.
const MASS_DOUBT: f64 = 0.015;
pub(crate) const EXAMPLE: &str = "C 40.0%, H 6.71%, O 53.28%";

#[derive(Debug, Clone)]
pub struct Row {
    pub symbol: &'static str,
    pub name: String,
    /// Grams, if masses were entered.
    pub mass: Option<f64>,
    /// Share of all elements entered.
    pub percent: f64,
    /// In the masses entered, or in 100 g.
    pub moles: f64,
    /// To the smallest number of moles.
    pub ratio: f64,
    /// The ratio times the multiplier.
    pub scaled: f64,
    pub atoms: u64,
    /// In the formula found.
    pub formula_percent: f64,
    /// Percentage points.
    pub difference: f64,
}

#[derive(Debug, Clone)]
pub struct Molecular {
    pub formula: String,
    pub formula_as_entered: String,
    pub multiple: u64,
    /// Before rounding.
    pub exact_multiple: f64,
    pub mass: f64,
}

#[derive(Debug, Clone)]
pub struct Outcome {
    /// Hill order: C, H, then alphabetical.
    pub formula: String,
    pub formula_as_entered: String,
    pub mass: f64,
    pub multiplier: u64,
    pub molecular: Option<Molecular>,
    pub certain: bool,
    /// Other formulas that are possible, the most likely first.
    pub alternatives: Vec<String>,
    pub percent_sum: Option<f64>,
    pub rows: Vec<Row>,
    pub largest_difference: f64,
    pub notes: Vec<String>,
}

pub(crate) fn round(x: f64, digits: usize) -> f64 {
    format!("{x:.*e}", digits - 1).parse().unwrap_or(x)
}

/// 6 significant digits without noise: 99.99, 0.0333, 1e-9.
pub(crate) fn number(x: f64) -> String {
    let r = round(x, 6);
    if r == 0.0 || (1e-4..1e6).contains(&r.abs()) { r.to_string() } else { format!("{r:e}") }
}

fn write<'a>(atoms: impl Iterator<Item = (&'a str, u64)>) -> String {
    atoms.map(|(s, n)| if n == 1 { s.to_string() } else { format!("{s}{n}") }).collect()
}

fn hill(symbols: &[&str], counts: &[u64]) -> String {
    let mut atoms: Vec<(&str, u64)> = symbols.iter().copied().zip(counts.iter().copied()).collect();
    let carbon = symbols.contains(&"C");
    let place = |s: &str| match s {
        "C" if carbon => 0,
        "H" if carbon => 1,
        _ => 2,
    };
    atoms.sort_by_key(|(s, _)| (place(s), s.to_string()));
    write(atoms.into_iter())
}

/// The best formula, unless too many others are as likely.
fn choose(found: &solve::Search, tolerance: f64) -> Option<&Candidate> {
    // With one digit, 1.3 may be 1, but that is no result.
    let best = found.fitting.iter().find(|c| solve::tolerates(tolerance.max(MAX_ROUNDING), c.deviation))?;
    let beyond = found.others.first().map_or(0.0, |o| found.support(o));
    (found.support(best) >= UNSETTLED.max(beyond)).then_some(best)
}

fn join(names: &[String]) -> String {
    match names {
        [rest @ .., last] if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => names.concat(),
    }
}

/// `tolerance` in percentage points.
pub fn calculate(composition: &str, molar_mass: &str, tolerance: f64) -> Result<Outcome, String> {
    if !(MIN_TOLERANCE..=MAX_TOLERANCE).contains(&tolerance) {
        return Err(format!("tolerance must be from {MIN_TOLERANCE} to {MAX_TOLERANCE} percentage points. The default is {DEFAULT_TOLERANCE}."));
    }
    let mut notes = Vec::new();
    let input = parse::composition(composition, &mut notes)?;
    let target = parse::molar_mass(molar_mass, &mut notes)?;

    let total: f64 = input.parts.iter().map(|p| p.amount).sum();
    let elements: Vec<solve::Element> = input
        .parts
        .iter()
        .map(|p| solve::Element { weight: p.element.weight, percent: p.amount / total * 100.0, entered: input.percent_sum.map_or(p.amount / total * 100.0, |_| p.amount), rounding: p.half / p.amount })
        .collect();
    let symbols: Vec<&str> = input.parts.iter().map(|p| p.element.symbol).collect();
    let name = |c: &Candidate| hill(&symbols, &c.counts);
    let unit = |c: &Candidate| solve::mass(&elements, &c.counts);

    let moles: Vec<f64> = input.parts.iter().map(|p| p.amount / p.element.weight).collect();
    let smallest = (1..moles.len()).fold(0, |best, i| if moles[i] < moles[best] { i } else { best });
    let ratios: Vec<f64> = moles.iter().map(|m| m / moles[smallest]).collect();

    let prior = solve::Prior::new(&symbols);
    let found = solve::search(&elements, tolerance, target.as_ref(), &prior);
    let chosen = choose(&found, tolerance).cloned();

    let Some(chosen) = chosen else {
        let most = (1..moles.len()).fold(0, |best, i| if moles[i] > moles[best] { i } else { best });
        if found.fitting.is_empty() && ratios[most] > MAX_ATOMS as f64 {
            let (much, trace) = (symbols[most], symbols[smallest]);
            return Err(format!(
                "No formula with up to {MAX_ATOMS} atoms fits these numbers: there are {} atoms of {much} for each atom of {trace}. Check the numbers and units of {much} and {trace}. If {trace} is only an impurity, leave it out.",
                number(round(ratios[most], 4))
            ));
        }
        let list: Vec<String> = symbols.iter().zip(&ratios).map(|(s, r)| format!("{s} {}", number(round(*r, 4)))).collect();
        let mut near: Vec<&Candidate> = Vec::new();
        if found.fitting.is_empty() {
            // From simple to large, each clearly closer than the one before.
            let mut all: Vec<&Candidate> = found.others.iter().filter(|c| c.deviation <= 10.0 && c.atoms() <= 60).collect();
            all.sort_by(|a, b| a.atoms().cmp(&b.atoms()).then(a.deviation.total_cmp(&b.deviation)));
            for c in all {
                if near.last().map_or(true, |n| c.deviation < n.deviation * 0.6) {
                    near.push(c);
                }
            }
            near.drain(..near.len().saturating_sub(3));
        } else {
            near.extend(found.fitting.first().into_iter().chain(found.rivals(&found.fitting[0], 0.0)).take(MAX_RIVALS));
        }
        let near: Vec<String> = near.iter().map(|c| format!("{} (off by {} percentage points)", name(c), number(round(c.deviation, 2)))).collect();
        let closest = if near.is_empty() { String::new() } else { format!(" Closest formulas: {}.", near.join(", ")) };
        let ratio = format!("Moles relative to the smallest: {}.", list.join(", "));
        // Only if it is true for these numbers.
        let measured = if choose(&solve::search(&elements, MAX_TOLERANCE, target.as_ref(), &prior), MAX_TOLERANCE).is_some() {
            format!(" For measured data, a larger tolerance (up to {MAX_TOLERANCE}) prefers simpler formulas.")
        } else {
            String::new()
        };
        return Err(if found.fitting.is_empty() {
            format!(
                "No formula with up to {MAX_ATOMS} atoms fits these numbers: all percentages must agree within {} percentage points, and all ratios must be close to whole numbers after multiplying. {ratio}{closest} Check the numbers and whether an element is missing or is only an impurity.{measured}",
                number(tolerance)
            )
        } else {
            let more = if target.is_some() { "The molar mass does not settle it either. Check it, or enter more digits." } else { "Enter more digits, or add the molar mass." };
            format!("These numbers do not settle the formula. {ratio}{closest} {more}{measured}")
        });
    };

    let multiplier = chosen.counts[smallest];
    let percents = solve::percents(&elements, &chosen.counts);
    let rows: Vec<Row> = input
        .parts
        .iter()
        .enumerate()
        .map(|(i, p)| Row {
            symbol: p.element.symbol,
            name: p.element.name.clone(),
            mass: input.percent_sum.is_none().then_some(p.amount),
            percent: elements[i].percent,
            moles: moles[i],
            ratio: ratios[i],
            scaled: ratios[i] * multiplier as f64,
            atoms: chosen.counts[i],
            formula_percent: percents[i],
            difference: percents[i] - elements[i].percent,
        })
        .collect();

    let formula = name(&chosen);
    let single = rows.len() == 1;
    let mass = unit(&chosen);
    let as_entered = |k: u64| write(symbols.iter().copied().zip(chosen.counts.iter().map(|n| n * k)));
    let units = target.as_ref().map(|m| solve::nearest_multiple(m.value, mass));
    let whole_mass = mass * units.unwrap_or(1) as f64;
    let fits_mass = target.as_ref().map_or(true, |m| m.may_be(whole_mass));
    let confirmed = target.as_ref().is_some_and(|m| m.matches(whole_mass));
    let mass_error = target.as_ref().map_or(0.0, |m| if (m.value - whole_mass).abs() > m.half * 1.1 { (m.value - whole_mass).abs() / whole_mass } else { 0.0 });

    // Digits coarser than the usual tolerance, as in 60 %.
    let coarse: Vec<&str> = elements.iter().zip(&symbols).filter(|(e, _)| e.rounding * e.percent > DEFAULT_TOLERANCE).map(|(_, s)| *s).collect();
    let few_digits = !coarse.is_empty() && !confirmed;
    let settled = single || (found.certainty(&chosen) >= CERTAIN && !few_digits);
    let units_settled = !fits_mass || chosen.units_certainty >= CERTAIN;
    let certain = settled && fits_mass && units_settled && mass_error <= MASS_DOUBT;
    let rivals: Vec<&Candidate> = if settled { Vec::new() } else { found.rivals(&chosen, RIVAL).into_iter().take(MAX_RIVALS).collect() };
    if !settled {
        let of = |f: &dyn Fn(&Candidate) -> bool| join(&rivals.iter().filter(|c| f(c)).map(|c| name(c)).collect::<Vec<_>>());
        let digits = of(&|c| c.exact);
        let measured = of(&|c| !c.exact && solve::tolerates(tolerance, c.deviation));
        let mut why = Vec::new();
        if found.needs_more_digits(&chosen) {
            why.push(format!("{formula} is right only if your numbers are more accurate than their few digits show."));
        } else if few_digits {
            why.push(format!("The amount of {} has so few digits that other numbers of atoms are possible.", coarse.join(" and ")));
        }
        if !digits.is_empty() {
            why.push(format!("The digits entered also allow {digits}."));
        }
        if !measured.is_empty() {
            why.push(format!("If the numbers are measured, {measured} would also be within {} percentage points.", number(tolerance)));
        }
        if let Some(c) = rivals.iter().find(|c| !c.exact && !solve::tolerates(tolerance, c.deviation)) {
            why.push(format!("{} differs by {} percentage points. If your numbers are measured with that much error, increase the tolerance.", name(c), number(round(c.deviation, 2))));
        }
        if why.is_empty() {
            why.push(format!("{formula} fits, but so many formulas of this size are possible that one would often fit by chance."));
        }
        let more = if target.is_none() { "Enter more digits or the molar mass." } else { "Enter more digits." };
        notes.insert(0, format!("Not certain: {} {more}", why.join(" ")));
    } else if !fits_mass {
        notes.insert(0, format!("Not certain: {formula} fits the composition but not the molar mass. Check both."));
    }
    if confirmed && !single {
        let alone = found.from_composition();
        if alone[0].counts != chosen.counts || found.composition_share(&chosen) < CERTAIN {
            let others: Vec<String> = alone.iter().filter(|c| c.counts != chosen.counts).take(3).map(|c| name(c)).collect();
            if !others.is_empty() {
                notes.push(format!("{formula} was chosen because it matches the molar mass; the composition alone would also allow {}.", join(&others)));
            }
        }
    }
    for r in &rows {
        if (r.scaled - r.atoms as f64).abs() > 0.15 {
            notes.push(format!("{} came out at {:.2} and was taken as {}. The percentages agree within {} percentage points.", r.symbol, r.scaled, r.atoms, number(round(chosen.deviation, 2))));
        }
    }
    if single {
        notes.push("With one element, the empirical formula is just its symbol.".into());
    }

    let mut molecular = None;
    if let (Some(m), Some(units)) = (&target, units) {
        let exact_multiple = m.value / mass;
        if fits_mass {
            let counts: Vec<u64> = chosen.counts.iter().map(|n| n * units).collect();
            if mass_error > 0.01 {
                let doubt = if mass_error > MASS_DOUBT { "Not certain, check the molar mass or the composition: the" } else { "The" };
                notes.push(format!("{doubt} molar mass entered, {} g/mol, differs by {:.1} % from that of the molecular formula, {} g/mol.", number(m.value), mass_error * 100.0, number(whole_mass)));
            }
            if !units_settled {
                let (low, high, error) = m.multiples(mass);
                notes.push(format!("Not certain: {units} is the closest number of units of {formula}, but the molar mass is not exact enough to settle it. {low} to {high} are possible if it may be off by {} g/mol.{}", number(error), if error > m.half { "" } else { " That is half a unit of its last digit, so more digits help." }));
            }
            molecular = Some(Molecular { formula: hill(&symbols, &counts), formula_as_entered: as_entered(units), multiple: units, exact_multiple, mass: whole_mass });
        } else {
            let lower = (exact_multiple.floor().max(1.0)) as u64;
            let options: Vec<String> = [lower, lower + 1].iter().map(|k| format!("{} g/mol for {}", number(mass * *k as f64), as_entered(*k))).collect();
            // Only if it is true for these numbers.
            let hint = found
                .others
                .iter()
                .filter(|c| c.deviation <= MAX_TOLERANCE && c.counts != chosen.counts && m.matches(unit(c) * solve::nearest_multiple(m.value, unit(c)) as f64))
                .min_by(|a, b| a.deviation.total_cmp(&b.deviation))
                .and_then(|c| {
                    let enough = (c.deviation * 10.0).ceil() / 10.0;
                    let wider = solve::search(&elements, enough, target.as_ref(), &prior);
                    choose(&wider, enough).filter(|w| w.counts == c.counts).map(|c| {
                        format!(" {} matches the molar mass but differs by {} percentage points: if your percentages are that uncertain, set the tolerance to {enough}.", name(c), number(round(c.deviation, 2)))
                    })
                })
                .unwrap_or_default();
            notes.insert(0, format!(
                "No molecular formula: {} g/mol ÷ {} g/mol = {:.3}, which is not close to a whole number. The molar mass or the composition is wrong. Possible would be {}.{hint}",
                number(m.value),
                number(mass),
                exact_multiple,
                options.join(" or ")
            ));
        }
    }

    Ok(Outcome {
        formula,
        formula_as_entered: as_entered(1),
        mass,
        multiplier,
        molecular,
        certain,
        alternatives: rivals.iter().map(|c| name(c)).collect(),
        percent_sum: input.percent_sum,
        rows,
        largest_difference: chosen.deviation,
        notes,
    })
}

impl Outcome {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let both = |hill: &str, entered: &str| if hill == entered { hill.to_string() } else { format!("{hill} (Hill order), or {entered} in your order") };
        let mut out = format!("Empirical formula: {}\n", both(&self.formula, &self.formula_as_entered));
        if let Some(m) = &self.molecular {
            out += &format!("Molecular formula: {}\n", both(&m.formula, &m.formula_as_entered));
        }
        out += &format!("\nEmpirical formula mass: {} g/mol\n", number(self.mass));
        if let Some(m) = &self.molecular {
            out += &format!("Molar mass ÷ this: {:.3}, so {} × the empirical formula ({} g/mol)\n", m.exact_multiple, m.multiple, number(m.mass));
        }
        for note in &self.notes {
            out += &format!("\n- {note}");
        }
        if !self.notes.is_empty() {
            out.push('\n');
        }

        let names: Vec<&str> = self.rows.iter().map(|r| r.name.as_str()).collect();
        out += &format!("\nElements: {}\n", names.join(", "));

        // At most 33 characters wide, to fit on a phone.
        let times = format!("× {}", self.multiplier);
        let from = if self.percent_sum.is_some() { "Moles in 100 g and their ratio" } else { "Moles and their ratio" };
        out += &format!("\n{from}\n   {:<9}{:<8}", "Moles", "Ratio");
        if self.multiplier > 1 {
            out += &format!("{times:<8}");
        }
        out += "Atoms\n";
        for r in &self.rows {
            out += &format!("{:<3}{:<8} {:<8}", r.symbol, number(round(r.moles, 5)), format!("{:.3}", r.ratio));
            if self.multiplier > 1 {
                out += &format!("{:<8}", format!("{:.3}", r.scaled));
            }
            out += &format!("{}\n", r.atoms);
        }
        out += &format!("\nCheck: percent by mass\n   {:<9}{:<9}Difference\n", "Entered", "Formula");
        for r in &self.rows {
            // Not -0.00.
            let d = (r.difference * 100.0).round() / 100.0 + 0.0;
            out += &format!("{:<3}{:<9}{:<9}{}{d:.2}\n", r.symbol, format!("{:.2}", r.percent), format!("{:.2}", r.formula_percent), if d > 0.0 { "+" } else { "" });
        }
        if let Some(sum) = self.percent_sum {
            out += &format!("Sum of the percentages entered: {} %", number(sum));
            if (sum - 100.0).abs() > 1e-9 {
                out += " (scaled to 100 above)";
            }
        }
        out.trim_end().to_string()
    }
}
