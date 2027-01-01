//! Elements by symbol or name. The atomic weights are those of molecular-weight-calculator.
use gizza_ai_molecular_weight_calculator_core as weights;

const SYMBOLS: &str = "H He Li Be B C N O F Ne Na Mg Al Si P S Cl Ar K Ca Sc Ti V Cr Mn Fe Co Ni Cu Zn Ga Ge As Se Br Kr Rb Sr Y Zr Nb Mo Tc Ru Rh Pd Ag Cd In Sn Sb Te I Xe Cs Ba La Ce Pr Nd Pm Sm Eu Gd Tb Dy Ho Er Tm Yb Lu Hf Ta W Re Os Ir Pt Au Hg Tl Pb Bi Po At Rn Fr Ra Ac Th Pa U";
const HEAVIER: &str = "Np Pu Am Cm Bk Cf Es Fm Md No Lr Rf Db Sg Bh Hs Mt Ds Rg Cn Nh Fl Mc Lv Ts Og";
/// Their weight in the table is the mass number of one isotope.
const NO_STANDARD_WEIGHT: &str = "Tc Pm Po At Rn Fr Ra Ac";

#[derive(Clone, Debug)]
pub struct Element {
    pub symbol: &'static str,
    /// In lower case.
    pub name: String,
    /// g/mol
    pub weight: f64,
}

impl Element {
    pub fn has_standard_weight(&self) -> bool {
        !contains(NO_STANDARD_WEIGHT, self.symbol)
    }
}

fn contains(list: &str, symbol: &str) -> bool {
    list.split(' ').any(|s| s == symbol)
}

fn by_symbol(symbol: &str) -> Option<Element> {
    let symbol = SYMBOLS.split(' ').find(|s| *s == symbol)?;
    let row = weights::analyze(symbol, weights::MAX_DECIMALS).ok()?.composition.into_iter().next()?;
    Some(Element { symbol, name: row.name.to_lowercase(), weight: row.atomic_weight })
}

fn by_name(name: &str) -> Option<Element> {
    let name = match name {
        "aluminum" => "aluminium",
        "sulphur" => "sulfur",
        "cesium" => "caesium",
        other => other,
    };
    SYMBOLS.split(' ').filter_map(by_symbol).find(|e| e.name == name)
}

/// Atomic masses of the isotopes of hydrogen, from the mass number. Those of other elements
/// are within 0.5 % of it.
fn isotope_mass(element: &Element, mass_number: u32) -> f64 {
    match (element.symbol, mass_number) {
        ("H", 2) => 2.014,
        ("H", 3) => 3.016,
        (_, a) => f64::from(a),
    }
}

/// `shown` is how the isotope was written. None if the element has no such isotope.
pub fn isotope_error(shown: &str, word: &str, mass_number: u32) -> Option<String> {
    let e = by_symbol(word).or_else(|| by_name(&word.to_lowercase()))?;
    let relative = f64::from(mass_number) / e.weight;
    if !(0.7..=1.4).contains(&relative) && !(e.symbol == "H" && (1..=3).contains(&mass_number)) {
        return None;
    }
    let (symbol, name, weight) = (e.symbol, &e.name, e.weight);
    if (symbol, mass_number) == ("H", 1) {
        return Some(format!("{shown} is ordinary hydrogen. Enter H with its percentage or mass."));
    }
    let mass = isotope_mass(&e, mass_number);
    Some(format!(
        "{shown} is a single isotope, which is not supported: the tool counts atoms with standard atomic weights, {weight} for {name}, but this isotope has {mass}. Do not enter its amount as ordinary {name}, because the formula would be wrong. Convert it: multiply its mass by {} ({weight} ÷ {mass}), add any ordinary {name}, and enter the result as {symbol}. Write g after all amounts, because they no longer add up to 100 %, and leave the molar mass empty. {symbol} in the formula then counts both.",
        super::number(super::round(weight / mass, 4))
    ))
}

/// The symbols in a word such as NaCl, if there are at least two.
fn formula_symbols(word: &str) -> Option<Vec<String>> {
    let mut symbols: Vec<String> = Vec::new();
    for c in word.chars() {
        if c.is_ascii_uppercase() {
            symbols.push(c.to_string());
        } else {
            symbols.last_mut().filter(|s| s.len() == 1 && c.is_ascii_lowercase())?.push(c);
        }
    }
    let known = |s: &String| contains(SYMBOLS, s) || contains(HEAVIER, s) || s == "D" || s == "T";
    (symbols.len() > 1 && symbols.iter().all(known)).then_some(symbols)
}

/// `word` consists of letters only.
pub fn find(word: &str, notes: &mut Vec<String>) -> Result<Element, String> {
    if let Some(e) = by_symbol(word) {
        return Ok(e);
    }
    let lower = word.to_lowercase();
    if let Some(e) = by_name(&lower) {
        return Ok(e);
    }
    if contains(HEAVIER, word) {
        return Err(format!("{word}: elements above uranium have no standard atomic weight and are not supported."));
    }
    let mut letters = lower.chars();
    let proper: String = letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default();
    if let Some(e) = by_symbol(&proper) {
        let single: Vec<Element> = proper.chars().filter_map(|c| by_symbol(&c.to_uppercase().to_string())).collect();
        if let ([a, b], 2) = (single.as_slice(), proper.chars().count()) {
            return Err(format!(
                "\"{word}\" could be {proper} ({}) or the two elements {} ({}) and {} ({}). Write {proper}, or enter {} and {} separately with their own amounts.",
                e.name, a.symbol, a.name, b.symbol, b.name, a.symbol, b.symbol
            ));
        }
        notes.push(format!("{word} was read as {proper} ({}).", e.name));
        return Ok(e);
    }
    let shown: String = word.chars().take(30).collect();
    let hydrogen = match lower.as_str() {
        "d" | "deuterium" => Some(2),
        "t" | "tritium" => Some(3),
        "protium" => Some(1),
        _ => None,
    };
    if let Some(error) = hydrogen.and_then(|a| isotope_error(&format!("{shown} (hydrogen-{a})"), "H", a)) {
        return Err(error);
    }
    if let Some(symbols) = formula_symbols(word) {
        let mut each: Vec<String> = Vec::new();
        for s in symbols {
            if !each.contains(&s) {
                each.push(s);
            }
        }
        each.truncate(super::MAX_ELEMENTS);
        return Err(format!(
            "\"{shown}\" looks like a formula. Enter elements, not formulas: write {} separately, each with its own percentage or mass, such as {}.",
            super::join(&each),
            super::EXAMPLE
        ));
    }
    let hint = match lower.as_str() {
        "g" | "mg" | "kg" => " For the unit write g, mg or kg in small letters, after the number.",
        _ => "",
    };
    Err(format!("\"{shown}\" is not an element symbol or name.{hint} Enter each element with its percentage or mass, such as {}.", super::EXAMPLE))
}
