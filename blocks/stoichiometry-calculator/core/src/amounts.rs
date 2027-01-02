//! What the entered amounts mean: `10 g H2`, `0.5 L of 2 M HCl`, `O2: excess`.
//! Text that is not understood is an error; nothing is skipped.
use crate::gas::Conditions;
use crate::scan::{tokens, Token};
use crate::substance::{find, in_equation, list, split_state, Found, Species};
use gizza_ai_number_text::shorten;

pub const MAX_CHARS: usize = 2000;
/// Limits of every entered value in g, mol, L or mol/L.
pub const MIN_VALUE: f64 = 1e-15;
pub const MAX_VALUE: f64 = 1e15;
/// Pure water has 55.5 mol/L.
const DOUBTFUL_MOLARITY: f64 = 60.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Amount {
    Excess,
    Grams(f64),
    Moles(f64),
    Solution { liters: f64, molar: f64 },
    Gas(f64),
}

impl Amount {
    /// None for an excess.
    pub fn moles(&self, s: &Species, gas: &Conditions) -> Result<Option<f64>, String> {
        Ok(Some(match self {
            Amount::Excess => return Ok(None),
            Amount::Moles(n) => *n,
            Amount::Solution { liters, molar } => liters * molar,
            Amount::Gas(l) => l / gas.liters_per_mol,
            Amount::Grams(g) => g / s.molar_mass.ok_or("Electrons have no useful mass. Enter them in mol, such as 2 mol e^-.")?,
        }))
    }
}

#[derive(Debug)]
pub struct Entry {
    pub species: usize,
    pub amount: Amount,
    /// The amount as it was read, such as "0.5 L × 2 M".
    pub shown: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Mass,
    Moles,
    Volume,
    Molarity,
}
use Kind::*;

const UNITS: &[(&str, Kind, f64)] = &[
    ("g", Mass, 1.0), ("kg", Mass, 1e3), ("mg", Mass, 1e-3), ("µg", Mass, 1e-6), ("ug", Mass, 1e-6), ("mcg", Mass, 1e-6), ("ng", Mass, 1e-9),
    ("t", Mass, 1e6), ("lb", Mass, 453.59237), ("lbs", Mass, 453.59237),
    ("mol", Moles, 1.0), ("mmol", Moles, 1e-3), ("µmol", Moles, 1e-6), ("umol", Moles, 1e-6), ("nmol", Moles, 1e-9), ("kmol", Moles, 1e3), ("mols", Moles, 1.0),
    ("L", Volume, 1.0), ("l", Volume, 1.0), ("mL", Volume, 1e-3), ("ml", Volume, 1e-3), ("µL", Volume, 1e-6), ("uL", Volume, 1e-6), ("dL", Volume, 0.1), ("cL", Volume, 0.01),
    ("m3", Volume, 1e3), ("dm3", Volume, 1.0), ("cm3", Volume, 1e-3), ("cc", Volume, 1e-3),
    ("M", Molarity, 1.0), ("mM", Molarity, 1e-3), ("µM", Molarity, 1e-6), ("uM", Molarity, 1e-6), ("nM", Molarity, 1e-9),
    ("mol/L", Molarity, 1.0), ("mol/l", Molarity, 1.0), ("mol/dm3", Molarity, 1.0), ("mmol/L", Molarity, 1e-3), ("mmol/l", Molarity, 1e-3), ("mmol/mL", Molarity, 1.0), ("mol/m3", Molarity, 1e-3),
];
/// Written in full, capitals do not matter.
const WORDS: &[(&str, &str)] = &[
    ("gram", "g"), ("grams", "g"), ("kilogram", "kg"), ("kilograms", "kg"), ("milligram", "mg"), ("milligrams", "mg"),
    ("tonne", "t"), ("tonnes", "t"), ("pound", "lb"), ("pounds", "lb"), ("mole", "mol"), ("moles", "mol"), ("millimole", "mmol"), ("millimoles", "mmol"),
    ("liter", "L"), ("liters", "L"), ("litre", "L"), ("litres", "L"), ("milliliter", "mL"), ("milliliters", "mL"), ("millilitre", "mL"), ("millilitres", "mL"),
    ("molar", "M"), ("millimolar", "mM"),
];

/// "m³" and "mol·L⁻¹" as "m3" and "mol/L".
fn unit(word: &str) -> Option<(&'static str, Kind, f64)> {
    let plain: String = word
        .trim_end_matches('.')
        .chars()
        .filter(|c| *c != '^')
        .map(|c| match c {
            'μ' => 'µ',
            '³' => '3',
            '¹' => '1',
            '⁻' | '−' => '-',
            '·' | '⋅' | '*' | '.' => ' ',
            c => c,
        })
        .collect();
    let plain = match plain.split_once(' ') {
        Some((n, per)) => format!("{n}/{}", per.strip_suffix("-1").or(per.strip_suffix("-3").filter(|p| *p == "dm").map(|_| "dm3"))?),
        None => plain,
    };
    let lower = plain.to_ascii_lowercase();
    let name = WORDS.iter().find(|(w, _)| *w == lower).map_or(plain.as_str(), |(_, u)| u);
    UNITS.iter().find(|(u, ..)| *u == name).copied()
}

fn wrong_unit(number: &str, word: &str, species: &[Species]) -> String {
    let quote = format!("\"{number} {}\"", shorten(word, 30));
    if matches!(find(word, "", species), Found::One(_)) {
        let more = if word == "Mg" { " For milligrams write mg." } else { "" };
        return format!("{quote} has no unit. Write {number} g {word} or {number} mol {word}.{more}");
    }
    // 10gZn: the formula sticks to the unit
    let glued = word.char_indices().skip(1).find_map(|(k, _)| {
        let ((name, ..), rest) = (unit(&word[..k])?, &word[k..]);
        in_equation(split_state(rest).0, species).then_some((name, rest))
    });
    if let Some((name, rest)) = glued {
        return format!("{quote} has no space between the unit and the formula. Write {number} {name} {}.", shorten(rest, 30));
    }
    let lower = word.to_lowercase();
    let why = match word {
        "m" => "is unclear: m is metre or molality. For molarity write M, for volume mL or L.".into(),
        "N" => "is a normality or an amount of nitrogen without a unit. Write a molarity with M, or a unit such as g.".into(),
        "MM" | "Mm" => "is unclear. For millimolar write mM.".into(),
        "G" => "is unclear. For grams write g.".into(),
        _ if word.starts_with('%') || lower == "percent" => "is a percentage. Multiply the mass by it (37 % of 10 g is 3.7 g) and enter the mass of the pure substance.".into(),
        _ if lower.ends_with("/mol") => "is a molar mass. Leave it out; it is calculated from the formula.".into(),
        _ if ["g/l", "mg/ml", "g/ml", "mg/l", "kg/l", "g/cm3", "kg/m3", "g/cm³"].contains(&lower.as_str()) => "is a density or mass concentration. Multiply it by the volume and enter the mass in g.".into(),
        _ if ["°c", "c", "k", "°f", "atm", "bar", "kpa", "torr", "mmhg", "pa", "hpa", "mpa", "mbar", "psi"].contains(&lower.as_str()) => "is a temperature or pressure. Put it in gas_temperature or gas_pressure.".into(),
        _ if ["oz", "gal", "gallon", "gallons", "ton", "tons", "gr", "pint", "pints"].contains(&lower.as_str()) => "is a unit with more than one meaning. Use g, kg, lb, mL or L.".into(),
        _ if ["molecules", "atoms", "molecule", "atom", "ions"].contains(&lower.as_str()) => "is a number of particles. Divide it by 6.02214076e23 and enter mol.".into(),
        _ => match UNITS.iter().find(|(u, ..)| u.eq_ignore_ascii_case(word)) {
            Some((u, ..)) => format!("has the wrong capitals. Did you mean {u}?"),
            None => "has no unit that is known here. Use g, mg, kg, lb, mol, mmol, mL or L, such as 10 g H2, or M for molarity, such as 0.5 L of 2 M HCl.".into(),
        },
    };
    format!("{quote} {why}")
}

#[derive(Default)]
struct Piece {
    species: Option<usize>,
    values: Vec<(Kind, f64, String)>,
    gas: bool,
    solution: bool,
    /// Marked (aq).
    aqueous: bool,
    excess: bool,
    several: bool,
}

/// One line between semicolons, as pieces between its commas.
fn pieces(line: &str, species: &[Species], gas: &Conditions, notes: &mut Vec<String>) -> Result<Vec<Piece>, String> {
    let all = tokens(&line.replace(" / ", "/").replace(" /", "/"), notes)?;
    let mut out = vec![Piece::default()];
    let mut i = 0;
    while i < all.len() {
        let piece = out.last_mut().expect("never empty");
        match &all[i] {
            Token::Break => out.push(Piece::default()),
            Token::Number { value, shown } => {
                let word = |k: usize| match all.get(k) {
                    Some(Token::Word(w)) => Some(w.as_str()),
                    _ => None,
                };
                // CSV: H2,10,g
                if all.get(i + 1) == Some(&Token::Break) && word(i + 2).is_some_and(|w| unit(w).is_some()) {
                    i += 1;
                }
                let Some(next) = word(i + 1) else {
                    return Err(format!("The number {shown} in \"{}\" has no unit. Write for example {shown} g or {shown} mol.", shorten(line, 40)));
                };
                i += 1;
                let joined = word(i + 1).filter(|w| w.trim_start_matches(['L', 'l', 'd', 'm']).starts_with(['-', '⁻', '−', '^'])).and_then(|w| unit(&format!("{next}.{w}")));
                i += joined.is_some() as usize;
                let (name, kind, factor) = joined.or_else(|| unit(next)).ok_or_else(|| wrong_unit(shown, next, species))?;
                let base = value * factor;
                if base != 0.0 && !(MIN_VALUE..=MAX_VALUE).contains(&base) {
                    return Err(format!("{shown} {name} is outside the limits of {MIN_VALUE:e} to {MAX_VALUE:e} g, mol, L or mol/L."));
                }
                piece.values.push((kind, base, format!("{shown} {name}")));
            }
            Token::Word(w) => match w.to_ascii_lowercase().as_str() {
                "of" | "a" | "an" | "at" | "in" | "x" | "*" | "·" if !matches!(find(w, "", species), Found::One(_)) => {}
                "with" => out.push(Piece::default()),
                "gas" | "gaseous" => piece.gas = true,
                "solution" | "aqueous" => piece.solution = true,
                "excess" => piece.excess = true,
                "stp" => {
                    piece.gas = true;
                    if !gas.is_stp() {
                        return Err(format!("\"{}\" says STP, but the gas conditions are {}. Set gas_temperature to 0 °C and gas_pressure to 1 atm (or 1 bar).", shorten(line, 40), gas.text));
                    }
                }
                "(g)" => piece.gas = true,
                "(aq)" => piece.aqueous = true,
                "(s)" | "(l)" => {}
                _ => {
                    let (name, mut state) = split_state(w);
                    if let Some(Token::Word(next)) = all.get(i + 1).filter(|_| state.is_empty()) {
                        if let ("", s) = split_state(next) {
                            state = s;
                            i += 1;
                        }
                    }
                    piece.gas |= state == "(g)";
                    piece.aqueous |= state == "(aq)";
                    let found = match find(name, state, species) {
                        Found::One(k) => k,
                        Found::Same(k) => {
                            notes.push(format!("{} was taken as {} of the equation, which has the same atoms.", shorten(name, 40), species[k].bare));
                            k
                        }
                        Found::No(e) => return Err(format!("\"{}\": {e}", shorten(line, 40))),
                        Found::Unreadable => {
                            return Err(format!("\"{}\" was not understood in \"{}\". Write an amount and a formula from the equation ({}), such as 10 g {}.", shorten(w, 30), shorten(line, 40), list(species), species[0].bare));
                        }
                    };
                    piece.several |= piece.species.is_some();
                    piece.species = Some(found);
                }
            },
        }
        i += 1;
    }
    Ok(out)
}

/// The amount in a piece.
fn amount(p: &Piece, s: &Species, line: &str, notes: &mut Vec<String>) -> Result<(Amount, String), String> {
    let line = shorten(line.trim(), 40);
    let name = &s.bare;
    let each: Vec<&str> = p.values.iter().map(|(.., t)| t.as_str()).collect();
    if p.excess {
        return if each.is_empty() {
            Ok((Amount::Excess, "excess".into()))
        } else {
            Err(format!("\"{line}\" has an amount and \"excess\". Keep one: with the amount, the tool finds out what is in excess."))
        };
    }
    let find = |kind| p.values.iter().find(|(k, ..)| *k == kind).map(|(_, v, _)| *v);
    let (amount, shown) = match p.values.as_slice() {
        [] => return Err(format!("There is no amount for {name}. Write for example 10 g {name}, 0.5 mol {name} or excess {name}, or leave it out.")),
        [(Mass, g, t)] => {
            if p.solution {
                return Err(format!("\"{line}\" is unclear: a mass of solution is not the mass of {name}. Enter the mass of pure {name}, or volume and molarity, such as 0.5 L of 2 M {name}."));
            }
            if p.aqueous || s.state == "(aq)" {
                notes.push(format!("{t} is the mass of {name} itself, not of the solution."));
            }
            (Amount::Grams(*g), t.clone())
        }
        [(Moles, n, t)] => (Amount::Moles(*n), t.clone()),
        [(Volume, l, t)] => {
            if !p.solution && !p.aqueous && (p.gas || s.is_gas() || s.is_common_gas()) {
                if !p.gas && !s.is_gas() {
                    notes.push(format!("{t} {name} was read as a gas volume."));
                }
                (Amount::Gas(*l), format!("{t} of gas"))
            } else if s.state == "(aq)" || p.solution || p.aqueous {
                return Err(format!("The molarity of the {name} solution is missing. Write for example {t} of 2 M {name}."));
            } else if s.is_water() {
                return Err(format!("A volume alone is not enough for {name}. For liquid water enter the mass: 1 mL is about 1 g. For steam write {t} {name} gas."));
            } else {
                return Err(format!("A volume alone is not enough for {name}. For a solution add the molarity: {t} of 2 M {name}. For a gas write {t} {name} gas. For a liquid or solid enter the mass, which is volume × density."));
            }
        }
        [(Molarity, _, t)] => return Err(format!("The volume of the {t} {name} solution is missing. Write for example 0.5 L of {t} {name}.")),
        [_, _] if find(Volume).is_some() && find(Molarity).is_some() => {
            let (liters, molar) = (find(Volume).unwrap_or(0.0), find(Molarity).unwrap_or(0.0));
            if molar > DOUBTFUL_MOLARITY {
                notes.push(format!("A molarity of {} mol/L is higher than that of any ordinary solution. Check the unit.", crate::report::number(molar)));
            }
            let text = |kind| p.values.iter().find(|(k, ..)| *k == kind).map_or("", |(.., t)| t.as_str());
            (Amount::Solution { liters, molar }, format!("{} × {}", text(Volume), text(Molarity)))
        }
        _ => return Err(format!("\"{line}\" has more than one amount for {name} ({}). Keep one. Only a volume and a molarity belong together.", each.join(", "))),
    };
    if (p.solution || p.aqueous) && p.gas {
        return Err(format!("\"{line}\" says both gas and solution. Keep one."));
    }
    Ok((amount, shown))
}

fn check_length(field: &str, text: &str) -> Result<(), String> {
    if text.len() > MAX_CHARS && text.chars().count() > MAX_CHARS {
        return Err(format!("{field} is longer than {MAX_CHARS} characters."));
    }
    Ok(())
}

/// "Substance, Amount, Unit": only words that head a column.
fn is_heading(line: &str, species: &[Species]) -> bool {
    const HEADS: [&str; 24] = [
        "substance", "compound", "formula", "reactant", "reactants", "reagent", "reagents", "chemical", "species", "name", "amount", "amounts",
        "mass", "moles", "quantity", "volume", "unit", "units", "value", "concentration", "molarity", "g", "mol", "given",
    ];
    let mut words = line.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).peekable();
    words.peek().is_some() && words.all(|w| HEADS.contains(&w.to_lowercase().as_str()) && !matches!(find(w, "", species), Found::One(_)))
}

pub fn entries(text: &str, species: &[Species], gas: &Conditions, notes: &mut Vec<String>) -> Result<Vec<Entry>, String> {
    check_length("amounts", text)?;
    let first = &species[0].bare;
    let mut out: Vec<Entry> = Vec::new();
    let mut started = false;
    for line in text.split(['\n', '\r', ';']) {
        let line = line.trim();
        // List marks, and the rule under the heading of a Markdown table
        let line = line.strip_prefix("- ").or(line.strip_prefix("* ")).or(line.strip_prefix("• ")).unwrap_or(line);
        if line.chars().all(|c| c.is_whitespace() || "|-:,".contains(c)) {
            continue;
        }
        if !started && is_heading(line, species) {
            notes.push(format!("The first line \"{}\" was taken as a heading.", shorten(line, 40)));
            started = true;
            continue;
        }
        started = true;
        let all = pieces(line, species, gas, notes)?;
        if all.iter().any(|p| p.several) {
            return Err(format!("\"{}\" has two substances without a separator. Put each substance with its amount on its own line, or separate them with a semicolon.", shorten(line, 40)));
        }
        let named = all.iter().filter(|p| p.species.is_some()).count();
        let found = if named == 1 {
            // One substance: 2 M HCl, 0.5 L
            let mut whole = Piece::default();
            for p in all {
                whole.species = whole.species.or(p.species);
                whole.values.extend(p.values);
                whole.gas |= p.gas;
                whole.solution |= p.solution;
                whole.aqueous |= p.aqueous;
                whole.excess |= p.excess;
            }
            vec![whole]
        } else {
            all.into_iter().filter(|p| p.species.is_some() || !p.values.is_empty() || p.excess || p.gas || p.solution || p.aqueous).collect()
        };
        if found.iter().any(|p| p.species.is_none()) {
                let what = if named == 0 { "does not say which substance" } else { "has an amount without a substance" };
                return Err(format!("\"{}\" {what}. Write each amount with a formula from the equation ({}), such as 10 g {first}, one per line.", shorten(line, 40), list(species)));
        }
        for p in &found {
            let i = p.species.unwrap_or(0);
            if out.iter().any(|e| e.species == i) {
                return Err(format!("{} is listed twice in amounts. Add the amounts up and enter it once.", species[i].bare));
            }
            let (amount, shown) = amount(p, &species[i], line, notes)?;
            if p.values.iter().any(|(_, v, _)| *v == 0.0) {
                return Err(format!("The amount of {} is 0, so nothing can react. Enter an amount above 0, or leave it out if it is not limiting.", species[i].bare));
            }
            out.push(Entry { species: i, amount, shown });
        }
    }
    if out.is_empty() {
        return Err(format!("amounts is empty. Enter the amount of at least one substance, such as 10 g {first}."));
    }
    Ok(out)
}

/// What was really obtained. The formula may be left out if there is one product.
pub fn actual(text: &str, species: &[Species], split: usize, gas: &Conditions, notes: &mut Vec<String>) -> Result<Option<Entry>, String> {
    check_length("actual_yield", text)?;
    if text.trim().is_empty() {
        return Ok(None);
    }
    let advice = |e: String| format!("actual_yield: {e}");
    let products = &species[split..];
    let example = format!("12.5 g {}", products[0].bare);
    if text.contains('%') {
        return Err(advice(format!("this is the amount you obtained, not a percentage. Write for example {example}. The percent yield is calculated.")));
    }
    let line = text.trim();
    if line.contains([';', '\n']) {
        return Err(advice(format!("enter one product only, for example {example}.")));
    }
    let all = pieces(line, species, gas, notes).map_err(advice)?;
    let named: Vec<usize> = all.iter().filter_map(|p| p.species).collect();
    if named.len() > 1 || all.iter().any(|p| p.several) {
        return Err(advice(format!("enter one product only, for example {example}.")));
    }
    let mut whole = Piece::default();
    for p in all {
        whole.values.extend(p.values);
        whole.gas |= p.gas;
        whole.solution |= p.solution;
        whole.aqueous |= p.aqueous;
        whole.excess |= p.excess;
    }
    let i = match (named.first(), products) {
        (Some(i), _) if *i < split => {
            return Err(advice(format!("{} is a reactant. Enter the product that you obtained, for example {example}.", species[*i].bare)));
        }
        (Some(i), _) => *i,
        (None, [_]) => split,
        (None, _) => {
            return Err(advice(format!("the reaction has more than one product ({}). Say which one it is, for example {example}.", list(products))));
        }
    };
    if whole.excess {
        return Err(advice(format!("a yield cannot be \"excess\". Write for example {example}.")));
    }
    let (amount, shown) = amount(&whole, &species[i], line, notes).map_err(advice)?;
    Ok(Some(Entry { species: i, amount, shown }))
}
