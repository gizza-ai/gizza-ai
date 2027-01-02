//! The balanced equation as a list of substances with molar masses, and finding
//! the one that a piece of text means.
use gizza_ai_chem_equation_balancer_core as balancer;
use gizza_ai_molecular_weight_calculator_core as weights;

pub struct Species {
    /// As the balancer writes it, with charge and state: `SO4^2-(aq)`.
    pub formula: String,
    /// The same without the state.
    pub bare: String,
    pub pretty: String,
    pub coefficient: u64,
    pub state: &'static str,
    /// None for electrons.
    pub molar_mass: Option<f64>,
    atoms: Vec<(&'static str, f64)>,
    charge: i64,
}

impl Species {
    pub fn is_gas(&self) -> bool {
        self.state == "(g)"
    }

    pub fn is_water(&self) -> bool {
        self.charge == 0 && self.atoms == [("H", 2.0), ("O", 1.0)]
    }

    /// Gases that nobody measures as a liquid or a solution.
    pub fn is_common_gas(&self) -> bool {
        const GASES: [&str; 20] = [
            "H2", "N2", "O2", "O3", "F2", "Cl2", "CO", "CO2", "NO", "N2O", "CH4", "C2H2", "C2H4", "C2H6", "C3H8", "He", "Ne", "Ar", "Kr", "Xe",
        ];
        self.state.is_empty() && GASES.contains(&self.bare.as_str())
    }
}

const STATES: [&str; 4] = ["(aq)", "(s)", "(l)", "(g)"];

pub fn split_state(text: &str) -> (&str, &'static str) {
    STATES.iter().find_map(|s| Some((text.strip_suffix(s)?, *s))).unwrap_or((text, ""))
}

pub fn balance(equation: &str) -> Result<balancer::Balanced, String> {
    if equation.trim().is_empty() {
        return Err("The equation is empty. Enter for example H2 + O2 -> H2O.".into());
    }
    let balanced = balancer::balance(equation, "as-written").map_err(|e| {
        // The balancer has a parameter that this tool does not have.
        let e = e.replace(" (set medium to acidic)", "").replace(" (set medium to basic)", "");
        let unit = |w: &str| {
            let w = w.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
            ["g", "kg", "mg", "mol", "mmol", "L", "mL", "M", "grams", "gram", "moles"].contains(&w)
        };
        let hint = if equation.split_whitespace().any(unit) { " Write only formulas in the equation, and put the amounts in the amounts field." } else { "" };
        format!("Equation: {e}{hint}")
    })?;
    // The balancer allows H2O -> H2O, because only one set of coefficients fits.
    if let Some(same) = balanced.reactants.iter().find(|r| balanced.products.iter().any(|p| p.formula == r.formula)) {
        return Err(format!("Equation: {0} is on both sides of the arrow, so it does not react. Write what it turns into. For a change of state write the states, such as H2O(l) -> H2O(g).", same.formula));
    }
    Ok(balanced)
}

pub fn species(b: &balancer::Balanced) -> Result<Vec<Species>, String> {
    b.reactants
        .iter()
        .chain(&b.products)
        .map(|i| {
            let (bare, state) = split_state(&i.formula);
            let (atoms, charge) = composition(bare)?;
            let mut mass = 0.0;
            for (symbol, n) in &atoms {
                mass += n * atomic_weight(symbol).ok_or_else(|| {
                    format!("There is no standard atomic weight for {symbol} in {bare}. Molar masses are known here for elements up to uranium.")
                })?;
            }
            Ok(Species {
                formula: i.formula.clone(),
                bare: bare.into(),
                pretty: i.pretty.clone(),
                coefficient: i.coefficient,
                state,
                molar_mass: (!atoms.is_empty()).then_some(mass),
                atoms,
                charge,
            })
        })
        .collect()
}

fn atomic_weight(symbol: &str) -> Option<f64> {
    match symbol {
        // Masses of the isotopes, AME2020
        "D" => Some(2.014_101_778),
        "T" => Some(3.016_049_281),
        // Newer IUPAC values (2017 and 2024) than in the shared table
        "Ar" => Some(39.95),
        "Zr" => Some(91.222),
        _ => weights::analyze(symbol, weights::MAX_DECIMALS).ok().map(|a| a.molar_mass),
    }
}

/// Elements up to uranium without a standard atomic weight (CIAAW). The shared table has
/// the mass number of their longest-lived isotope, for Tc one of the two that are equal
/// within the uncertainty of their half-lives.
const NO_STANDARD_WEIGHT: [&str; 8] = ["Tc", "Pm", "Po", "At", "Rn", "Fr", "Ra", "Ac"];

pub fn mass_number_note(species: &[Species]) -> Option<String> {
    let used: Vec<String> = NO_STANDARD_WEIGHT
        .iter()
        .filter(|e| species.iter().any(|s| s.atoms.iter().any(|(a, _)| a == *e)))
        .filter_map(|e| Some(format!("{} for {e}", atomic_weight(e)?)))
        .collect();
    (!used.is_empty()).then(|| format!("No IUPAC standard atomic weight exists here, so the mass number of one of the most stable isotopes was used: {}.", used.join(", ")))
}

/// Atoms and charge of one formula, read by the balancer: in `X -> X` both
/// coefficients are 1.
fn composition(formula: &str) -> Result<(Vec<(&'static str, f64)>, i64), String> {
    let mut b = balancer::balance(&format!("{formula} -> {formula}"), "as-written")?;
    b.atoms.sort_by_key(|(e, _)| *e);
    Ok((b.atoms, b.charge.unwrap_or(0)))
}

/// Formula without the marks that people write in different ways.
fn loose(text: &str) -> String {
    text.chars()
        .filter_map(|c| match c {
            '^' | '_' | '{' | '}' | '\u{200b}' | '\u{feff}' => None,
            '₀'..='₉' => char::from_digit(c as u32 - '₀' as u32, 10),
            '⁰' | '⁴'..='⁹' => char::from_digit(c as u32 - '⁰' as u32, 10),
            '¹' => Some('1'),
            '²' => Some('2'),
            '³' => Some('3'),
            '⁺' => Some('+'),
            '⁻' | '−' | '–' => Some('-'),
            '·' | '•' | '*' | '∙' | '⋅' => Some('.'),
            c => Some(c),
        })
        .collect()
}

pub enum Found {
    One(usize),
    /// The same atoms, written in another way than in the equation.
    Same(usize),
    /// Written like this it is not in the equation. The text says what to do.
    No(String),
    /// Not a formula at all.
    Unreadable,
}

pub fn list(species: &[Species]) -> String {
    let all: Vec<&str> = species.iter().take(8).map(|s| s.bare.as_str()).collect();
    format!("{}{}", all.join(", "), if species.len() > 8 { ", ..." } else { "" })
}

/// Whether the formula is in the equation, perhaps more than once or written in another way.
pub fn in_equation(word: &str, species: &[Species]) -> bool {
    species.iter().any(|s| loose(&s.bare) == loose(word)) || matches!(find(word, "", species), Found::Same(_))
}

/// Which substance of the equation the word means. `state` was written after it.
pub fn find(word: &str, state: &str, species: &[Species]) -> Found {
    let pick = |hits: Vec<usize>| -> Option<Result<usize, String>> {
        match hits.as_slice() {
            [] => None,
            [one] => Some(Ok(*one)),
            many => {
                let with_state: Vec<usize> = many.iter().copied().filter(|i| !state.is_empty() && species[*i].state == state).collect();
                Some(match with_state.as_slice() {
                    [one] => Ok(*one),
                    _ => {
                        let names: Vec<&str> = many.iter().map(|i| species[*i].formula.as_str()).collect();
                        let bare = |i: &usize| loose(&species[*i].bare);
                        let advice = if many.iter().any(|i| many.iter().any(|k| i != k && bare(i) == bare(k))) {
                            if many.iter().any(|i| species[*i].state.is_empty()) {
                                "Write a state such as (l) or (g) after each of them in the equation, and after the formula here."
                            } else {
                                "Write it with its state, exactly as in the equation."
                            }
                        } else {
                            "Write the formula exactly as in the equation."
                        };
                        Err(format!("{word} could be {}. {advice}", names.join(" or ")))
                    }
                })
            }
        }
    };
    let matching = |test: &dyn Fn(&Species) -> bool| (0..species.len()).filter(|i| test(&species[*i])).collect::<Vec<_>>();
    let wanted = loose(word);
    match pick(matching(&|s| loose(&s.bare) == wanted)) {
        Some(Ok(i)) => return Found::One(i),
        Some(Err(e)) => return Found::No(e),
        None => {}
    }
    let near = species.iter().find(|s| loose(&s.bare).eq_ignore_ascii_case(&wanted));
    if let Some(s) = near {
        return Found::No(format!("{word} is not in the equation. Did you mean {}? Capital and small letters matter.", s.bare));
    }
    if !word.chars().any(|c| c.is_ascii_uppercase()) {
        return Found::Unreadable;
    }
    match composition(word) {
        Ok((atoms, charge)) => match pick(matching(&|s| s.atoms == atoms && s.charge == charge)) {
            Some(Ok(i)) => Found::Same(i),
            Some(Err(e)) => Found::No(e),
            None => Found::No(format!("{word} is not in the equation, which has {}.", list(species))),
        },
        Err(e) if word.chars().any(|c| c.is_ascii_digit()) => Found::No(e),
        Err(_) => Found::Unreadable,
    }
}
