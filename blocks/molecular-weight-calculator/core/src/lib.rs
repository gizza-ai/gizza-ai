//! molecular-weight-calculator core — pure, deterministic chemistry math shared
//! by the chat skill block and the standalone web page. No wafer/wasm-bindgen
//! deps, no I/O, no network, no ML.
//!
//! Parses a **chemical (molecular) formula** and returns its molar mass, the
//! monoisotopic (exact) mass, the atom/element counts and the per-element mass
//! composition (with mass percent). The parser understands:
//!
//! - element symbols (`H`, `He`, `Na`, `Cl`, …) with optional subscript counts;
//! - nested groups in `()`, `[]` or `{}` with a group multiplier — e.g.
//!   `Ca(OH)2`, `K4[Fe(CN)6]`;
//! - hydrate / dot notation with a leading coefficient — `CuSO4·5H2O`,
//!   `CuSO4.5H2O`, `Na2CO3*10H2O` (`·` and its look-alikes, `.` and `*` all work);
//! - a leading whole-number coefficient on a segment — `2H2O`.
//!
//! Counts are whole numbers. A `.` before a digit can also be a decimal point
//! (`Fe0.95O`), which is an error rather than a hydrate; see [`is_decimal_point`].
//!
//! Standard atomic weights are IUPAC (abridged) values; the monoisotopic mass
//! uses the exact mass of each element's most abundant natural isotope. SMILES
//! is intentionally **not** supported (a full SMILES engine is out of scope) —
//! a SMILES-looking input errors with a clear message.

use serde::Serialize;

/// Default number of decimal places for the reported masses.
pub const DEFAULT_DECIMALS: u32 = 4;
/// Upper bound on the configurable decimal places.
pub const MAX_DECIMALS: u32 = 10;
/// The error for decimal places outside `0..=MAX_DECIMALS`.
pub const DECIMALS_ERROR: &str = "decimals must be a whole number from 0 to 10";
/// Deepest nesting of brackets. The parser recurses once per level.
const MAX_DEPTH: usize = 100;
const TOO_LARGE: &str = "formula is too large (atom count overflow)";
const CASE_HINT: &str = "element symbols are case-sensitive, with a capital first letter and a small second one (H2O, NaCl, HCl)";

/// Per-element row of the mass composition.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ElementComposition {
    /// Element symbol, e.g. "C".
    pub symbol: String,
    /// Element name, e.g. "Carbon".
    pub name: String,
    /// How many atoms of this element are in the molecule.
    pub count: u64,
    /// Standard atomic weight (g/mol), rounded to the requested decimals.
    pub atomic_weight: f64,
    /// Total mass this element contributes (count × atomic weight), rounded.
    pub mass: f64,
    /// Share of the total molar mass, in percent (2 dp).
    pub percent: f64,
}

/// The full analysis of one formula.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Analysis {
    /// The formula exactly as entered (trimmed).
    pub formula: String,
    /// The same composition re-written in Hill notation (C, then H, then the
    /// remaining elements alphabetically; all alphabetical when there is no C).
    pub hill_formula: String,
    /// Average molar mass in g/mol, rounded to the requested decimals.
    pub molar_mass: f64,
    /// Monoisotopic (exact) mass in Da — sum of each element's most abundant
    /// isotope mass — rounded to the requested decimals.
    pub monoisotopic_mass: f64,
    /// Unit of `molar_mass` — always "g/mol".
    pub mass_unit: String,
    /// Total number of atoms in one molecule.
    pub atom_count: u64,
    /// Number of distinct elements.
    pub element_count: u64,
    /// Per-element mass composition, in first-appearance order.
    pub composition: Vec<ElementComposition>,
    /// Human-readable one-line summary.
    pub summary: String,
}

/// (symbol, name, standard atomic weight, monoisotopic mass) for elements 1–92.
/// Standard atomic weights are IUPAC abridged values; for elements with no
/// stable isotope the mass number of a common/long-lived isotope is used (in
/// line with IUPAC bracket notation). The monoisotopic mass is the exact mass
/// of the most abundant natural isotope.
const ELEMENTS: &[(&str, &str, f64, f64)] = &[
    ("H", "Hydrogen", 1.008, 1.0078250319),
    ("He", "Helium", 4.002602, 4.0026032541),
    ("Li", "Lithium", 6.94, 7.0160034366),
    ("Be", "Beryllium", 9.0121831, 9.012183065),
    ("B", "Boron", 10.81, 11.00930536),
    ("C", "Carbon", 12.011, 12.0),
    ("N", "Nitrogen", 14.007, 14.0030740052),
    ("O", "Oxygen", 15.999, 15.9949146221),
    ("F", "Fluorine", 18.998403163, 18.9984031627),
    ("Ne", "Neon", 20.1797, 19.9924401762),
    ("Na", "Sodium", 22.98976928, 22.989769282),
    ("Mg", "Magnesium", 24.305, 23.985041697),
    ("Al", "Aluminium", 26.9815385, 26.98153853),
    ("Si", "Silicon", 28.085, 27.9769265327),
    ("P", "Phosphorus", 30.973761998, 30.97376151),
    ("S", "Sulfur", 32.06, 31.9720711744),
    ("Cl", "Chlorine", 35.45, 34.968852682),
    ("Ar", "Argon", 39.948, 39.9623831237),
    ("K", "Potassium", 39.0983, 38.9637064864),
    ("Ca", "Calcium", 40.078, 39.962590863),
    ("Sc", "Scandium", 44.955908, 44.95590828),
    ("Ti", "Titanium", 47.867, 47.94794198),
    ("V", "Vanadium", 50.9415, 50.94395704),
    ("Cr", "Chromium", 51.9961, 51.94050623),
    ("Mn", "Manganese", 54.938044, 54.93804391),
    ("Fe", "Iron", 55.845, 55.93493633),
    ("Co", "Cobalt", 58.933194, 58.93319429),
    ("Ni", "Nickel", 58.6934, 57.93534241),
    ("Cu", "Copper", 63.546, 62.92959772),
    ("Zn", "Zinc", 65.38, 63.92914201),
    ("Ga", "Gallium", 69.723, 68.9255735),
    ("Ge", "Germanium", 72.630, 73.921177761),
    ("As", "Arsenic", 74.921595, 74.92159457),
    ("Se", "Selenium", 78.971, 79.9165218),
    ("Br", "Bromine", 79.904, 78.9183376),
    ("Kr", "Krypton", 83.798, 83.9114977282),
    ("Rb", "Rubidium", 85.4678, 84.9117897379),
    ("Sr", "Strontium", 87.62, 87.9056125),
    ("Y", "Yttrium", 88.90584, 88.9058403),
    ("Zr", "Zirconium", 91.224, 89.9046977),
    ("Nb", "Niobium", 92.90637, 92.906373),
    ("Mo", "Molybdenum", 95.95, 97.90540482),
    ("Tc", "Technetium", 98.0, 97.9072124),
    ("Ru", "Ruthenium", 101.07, 101.9043441),
    ("Rh", "Rhodium", 102.90550, 102.905498),
    ("Pd", "Palladium", 106.42, 105.9034804),
    ("Ag", "Silver", 107.8682, 106.9050916),
    ("Cd", "Cadmium", 112.414, 113.90336509),
    ("In", "Indium", 114.818, 114.903878776),
    ("Sn", "Tin", 118.710, 119.90220163),
    ("Sb", "Antimony", 121.760, 120.903812),
    ("Te", "Tellurium", 127.60, 129.906222748),
    ("I", "Iodine", 126.90447, 126.9044719),
    ("Xe", "Xenon", 131.293, 131.9041550856),
    ("Cs", "Caesium", 132.90545196, 132.905451961),
    ("Ba", "Barium", 137.327, 137.905247),
    ("La", "Lanthanum", 138.90547, 138.9063563),
    ("Ce", "Cerium", 140.116, 139.9054431),
    ("Pr", "Praseodymium", 140.90766, 140.9076576),
    ("Nd", "Neodymium", 144.242, 141.907729),
    ("Pm", "Promethium", 145.0, 144.9127559),
    ("Sm", "Samarium", 150.36, 151.9197397),
    ("Eu", "Europium", 151.964, 152.921238),
    ("Gd", "Gadolinium", 157.25, 157.9241123),
    ("Tb", "Terbium", 158.92535, 158.9253547),
    ("Dy", "Dysprosium", 162.500, 163.9291819),
    ("Ho", "Holmium", 164.93033, 164.9303288),
    ("Er", "Erbium", 167.259, 165.9302995),
    ("Tm", "Thulium", 168.93422, 168.9342179),
    ("Yb", "Ytterbium", 173.045, 173.9388664),
    ("Lu", "Lutetium", 174.9668, 174.9407752),
    ("Hf", "Hafnium", 178.49, 179.946557),
    ("Ta", "Tantalum", 180.94788, 180.9479958),
    ("W", "Tungsten", 183.84, 183.95093092),
    ("Re", "Rhenium", 186.207, 186.9557501),
    ("Os", "Osmium", 190.23, 191.961477),
    ("Ir", "Iridium", 192.217, 192.9629216),
    ("Pt", "Platinum", 195.084, 194.9647917),
    ("Au", "Gold", 196.966569, 196.96656879),
    ("Hg", "Mercury", 200.592, 201.9706434),
    ("Tl", "Thallium", 204.38, 204.9744278),
    ("Pb", "Lead", 207.2, 207.9766525),
    ("Bi", "Bismuth", 208.98040, 208.9803991),
    ("Po", "Polonium", 209.0, 208.9824308),
    ("At", "Astatine", 210.0, 209.9871479),
    ("Rn", "Radon", 222.0, 222.0175782),
    ("Fr", "Francium", 223.0, 223.019736),
    ("Ra", "Radium", 226.0, 226.0254103),
    ("Ac", "Actinium", 227.0, 227.0277523),
    ("Th", "Thorium", 232.0377, 232.0380558),
    ("Pa", "Protactinium", 231.03588, 231.0358842),
    ("U", "Uranium", 238.02891, 238.0507884),
];

/// Elements 93–118: real, but outside the table above.
const BEYOND_URANIUM: &[(&str, &str)] = &[
    ("Np", "neptunium"), ("Pu", "plutonium"), ("Am", "americium"), ("Cm", "curium"),
    ("Bk", "berkelium"), ("Cf", "californium"), ("Es", "einsteinium"), ("Fm", "fermium"),
    ("Md", "mendelevium"), ("No", "nobelium"), ("Lr", "lawrencium"), ("Rf", "rutherfordium"),
    ("Db", "dubnium"), ("Sg", "seaborgium"), ("Bh", "bohrium"), ("Hs", "hassium"),
    ("Mt", "meitnerium"), ("Ds", "darmstadtium"), ("Rg", "roentgenium"), ("Cn", "copernicium"),
    ("Nh", "nihonium"), ("Fl", "flerovium"), ("Mc", "moscovium"), ("Lv", "livermorium"),
    ("Ts", "tennessine"), ("Og", "oganesson"),
];

/// Elements that make a part of a formula a compound. Without one of these a
/// part is a metal or an alloy.
const NONMETALS: &[&str] = &[
    "H", "He", "C", "N", "O", "F", "Ne", "P", "S", "Cl", "Ar", "Se", "Br", "Kr", "I", "Xe", "At", "Rn",
];

/// Single elements that do form hydrates and solvates, such as Cl2.6H2O.
const ELEMENT_HOSTS: &[&str] = &[
    "He", "Ne", "Ar", "Kr", "Xe", "Rn", "N2", "O2", "F2", "Cl2", "Br2", "I2", "P4", "S8", "C60", "C70",
];

/// Look up an element by symbol, returning (name, atomic weight, monoisotopic).
fn lookup(symbol: &str) -> Option<(&'static str, f64, f64)> {
    ELEMENTS
        .iter()
        .find(|(s, ..)| *s == symbol)
        .map(|(_, name, w, m)| (*name, *w, *m))
}

/// Ordered element→count accumulator (preserves first-appearance order for a
/// stable, human-friendly composition table).
#[derive(Default)]
struct Counts {
    order: Vec<&'static str>,
    map: std::collections::HashMap<&'static str, u64>,
}

impl Counts {
    fn add(&mut self, symbol: &'static str, n: u64) -> Result<(), String> {
        if let Some(count) = self.map.get_mut(symbol) {
            *count = count.checked_add(n).ok_or_else(|| TOO_LARGE.to_string())?;
        } else {
            self.order.push(symbol);
            self.map.insert(symbol, n);
        }
        Ok(())
    }

    /// Fold another set of counts into this one, each multiplied by `mult`.
    fn merge(&mut self, other: &Counts, mult: u64) -> Result<(), String> {
        for &symbol in &other.order {
            let n = other.map[symbol]
                .checked_mul(mult)
                .ok_or_else(|| TOO_LARGE.to_string())?;
            self.add(symbol, n)?;
        }
        Ok(())
    }

    fn is_empty(&self) -> bool {
        self.order.is_empty()
    }
}

fn closing_for(open: char) -> char {
    match open {
        '(' => ')',
        '[' => ']',
        _ => '}',
    }
}

/// Read an element symbol at `pos`: one uppercase letter + at most one lowercase.
fn read_symbol(chars: &[char], pos: &mut usize) -> String {
    let mut s = String::new();
    s.push(chars[*pos]);
    *pos += 1;
    if *pos < chars.len() && chars[*pos].is_ascii_lowercase() {
        s.push(chars[*pos]);
        *pos += 1;
    }
    s
}

/// Read consecutive ASCII digits as a count; `None` when there is no number.
/// A count of 0 is an error.
fn read_number(chars: &[char], pos: &mut usize) -> Result<Option<u64>, String> {
    let start = *pos;
    while *pos < chars.len() && chars[*pos].is_ascii_digit() {
        *pos += 1;
    }
    if *pos == start {
        return Ok(None);
    }
    let text: String = chars[start..*pos].iter().collect();
    match text.parse::<u64>() {
        Ok(0) => Err("a count of 0 is not possible — leave that part out, or type the letter O if you meant oxygen".to_string()),
        Ok(n) => Ok(Some(n)),
        Err(_) => Err(format!("count '{}' is too large", shorten(&text))),
    }
}

/// Text for an error message, cut to a readable length.
fn shorten(text: &str) -> String {
    let mut out: String = text.chars().take(40).collect();
    if out.len() < text.len() {
        out.push('…');
    }
    out
}

/// The error for `symbol`, read at `start`, which is not in `ELEMENTS`.
fn unknown_symbol(chars: &[char], start: usize, symbol: &str) -> String {
    if let Some((_, name)) = BEYOND_URANIUM.iter().find(|(s, _)| *s == symbol) {
        let split = symbol.to_ascii_uppercase();
        let hint = if split.chars().all(|c| NONMETALS.contains(&c.to_string().as_str())) {
            format!("; if you meant two elements, write {split}")
        } else {
            String::new()
        };
        return format!("element '{symbol}' ({name}) is not supported — only hydrogen (H) to uranium (U) are{hint}");
    }
    if symbol == "D" {
        return "'D' (deuterium) is not supported, nor are other isotopes — use H for ordinary hydrogen. In symbols such as Cd or Nd the second letter is small".to_string();
    }
    // Two capitals that are one element in the right case: NACL, HCL, MGO.
    let pair = |i: usize| {
        let (a, b) = (*chars.get(i)?, *chars.get(i + 1)?);
        let right = format!("{a}{}", b.to_ascii_lowercase());
        (a.is_ascii_uppercase() && b.is_ascii_uppercase() && lookup(&right).is_some()).then_some(right)
    };
    if symbol.len() == 1 {
        if let Some(right) = start.checked_sub(1).and_then(pair).or_else(|| pair(start)) {
            return format!("unknown element symbol '{symbol}' — did you mean '{right}'? {CASE_HINT}");
        }
        if symbol == "T" {
            return "'T' (tritium) is not supported, nor are other isotopes — use H for ordinary hydrogen".to_string();
        }
    }
    format!("unknown element symbol '{symbol}' — {CASE_HINT}")
}

/// The error for a character that cannot be part of a formula.
fn unexpected_char(c: char) -> String {
    let hint = match c {
        'a'..='z' => {
            return format!("unexpected character '{c}' in formula — {CASE_HINT}. Names and SMILES notation are not supported; for benzene enter C6H6");
        }
        '=' | '#' | '@' | '/' | '\\' => {
            " — SMILES notation is not supported; enter a molecular formula such as C6H6 for benzene"
        }
        '+' | '-' | '^' | '\u{2212}' | '\u{2013}' | '\u{207a}' | '\u{207b}' | '¹' | '²' | '³' | '\u{2070}' | '\u{2074}'..='\u{2079}' => {
            " — charges, bonds, isotope labels and SMILES notation are not supported; enter the plain formula, such as NH4 for NH4+ or SO4 for SO4^2-"
        }
        '0'..='9' => " — write a count directly after its element or group, and leave out charges",
        _ => "",
    };
    format!("unexpected character '{c}' in formula{hint}")
}

/// Parse a bracket-balanced sequence of elements/groups. When `close` is set,
/// stop (and consume) at that closing bracket; otherwise parse to the end.
fn parse_sequence(chars: &[char], pos: &mut usize, close: Option<char>, depth: usize) -> Result<Counts, String> {
    if depth > MAX_DEPTH {
        return Err(format!("brackets are nested too deeply (at most {MAX_DEPTH} levels)"));
    }
    let mut counts = Counts::default();
    while *pos < chars.len() {
        let c = chars[*pos];
        if Some(c) == close {
            *pos += 1;
            return Ok(counts);
        }
        match c {
            '(' | '[' | '{' => {
                let want = closing_for(c);
                *pos += 1;
                let inner = parse_sequence(chars, pos, Some(want), depth + 1)?;
                let mult = read_number(chars, pos)?.unwrap_or(1);
                if counts.is_empty() && mult == 1 {
                    counts = inner;
                } else {
                    counts.merge(&inner, mult)?;
                }
            }
            ')' | ']' | '}' => {
                return Err(format!("unbalanced '{c}' — check the brackets in the formula"));
            }
            c if c.is_ascii_uppercase() => {
                let start = *pos;
                let symbol = read_symbol(chars, pos);
                let n = read_number(chars, pos)?.unwrap_or(1);
                let Some((known, ..)) = ELEMENTS.iter().find(|(s, ..)| *s == symbol) else {
                    return Err(unknown_symbol(chars, start, &symbol));
                };
                counts.add(known, n)?;
            }
            c if c.is_whitespace() => {
                *pos += 1;
            }
            c => return Err(unexpected_char(c)),
        }
    }
    if close.is_some() {
        return Err("unbalanced brackets — a group was never closed".to_string());
    }
    Ok(counts)
}

/// Dots and look-alikes that join the parts of a hydrate or adduct.
fn is_separator(c: char) -> bool {
    matches!(c, '.' | '*' | '·' | '•' | '\u{22c5}' | '\u{2219}' | '\u{2027}' | '\u{30fb}')
}

/// Subscript digits, as copied from web pages and documents, as plain digits.
fn plain_digit(c: char) -> char {
    match c {
        '\u{2080}'..='\u{2089}' => (b'0' + (c as u32 - 0x2080) as u8) as char,
        c => c,
    }
}

/// The distinct element symbols in a part of a formula; `None` when it contains
/// anything else than elements, counts and brackets. The parser reports that.
fn symbols_in(part: &[char]) -> Option<Vec<String>> {
    let mut found: Vec<String> = Vec::new();
    let mut pos = 0;
    while pos < part.len() {
        let c = part[pos];
        if c.is_ascii_uppercase() {
            let symbol = read_symbol(part, &mut pos);
            lookup(&symbol)?;
            if !found.contains(&symbol) {
                found.push(symbol);
            }
        } else if c.is_ascii_digit() || c.is_whitespace() || "()[]{}".contains(c) {
            pos += 1;
        } else {
            return None;
        }
    }
    Some(found)
}

/// Whether the `.` between `left` and `right` is a decimal point. `right` starts
/// with a digit; both parts reach to the next separator.
///
/// `CuSO4.5H2O` and `C1.5H3` look alike, so this asks whether both sides can be
/// compounds of their own. If not, the dot cannot join them.
fn is_decimal_point(left: &[char], right: &[char]) -> bool {
    let digits_before = left.iter().rev().take_while(|c| c.is_ascii_digit()).count();
    let count = &left[left.len() - digits_before..];
    // 0.95 and 2.05. No count or coefficient starts with 0.
    if right[0] == '0' || (!count.is_empty() && count.iter().all(|c| *c == '0')) {
        return true;
    }
    let (Some(before), Some(after)) = (symbols_in(left), symbols_in(right)) else {
        return false;
    };
    // The coefficient 1.5 in 1.5H2O, and the count 6.5 at the end of a formula.
    if before.is_empty() || after.is_empty() {
        return true;
    }
    let is_metal = |symbols: &[String]| symbols.iter().all(|s| !NONMETALS.contains(&s.as_str()));
    let left_text: String = left.iter().filter(|c| !c.is_whitespace()).collect();
    let host = left_text.trim_start_matches(|c: char| c.is_ascii_digit());
    // Fe2.5O4, YBa2.1Cu3O7, C2.5H6O.
    if is_metal(&before) || (before.len() == 1 && !ELEMENT_HOSTS.contains(&host)) {
        return true;
    }
    let guest: String = right.iter().filter(|c| c.is_ascii_alphanumeric()).collect();
    if guest.trim_start_matches(|c: char| c.is_ascii_digit()) == "H2O" {
        return false;
    }
    // Nobody writes a count of 1, so CH1.5O2N is 1.5. A lone element or an alloy
    // is no guest: CH2.5O, LaNi4.7Al.
    if count == ['1'] || after.len() == 1 || is_metal(&after) {
        return true;
    }
    // The rest of an organic formula, as in CH2.5NO and C18H22N2.5O3S: a guest
    // without carbon, hydrogen or a metal. SO3 looks the same, so it needs a '·'.
    let has = |symbols: &[String], s: &str| symbols.iter().any(|x| x == s);
    let is_hydrocarbon = before.iter().all(|s| s == "C" || s == "H");
    let has_metal = after.iter().any(|s| !NONMETALS.contains(&s.as_str()));
    has(&before, "C") && !has(&after, "C") && !has(&after, "H") && (is_hydrocarbon || !has_metal)
}

/// The error for a fraction whose point or slash is at `at`.
fn fraction_error(chars: &[char], at: usize) -> String {
    let before = chars[..at].iter().rev().take_while(|c| c.is_ascii_digit()).count();
    let after = chars[at + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
    let number: String = chars[at - before..=at + after].iter().collect();
    let dot = if chars[at] == '.' && chars[at - before] != '0' {
        " If the '.' joins two parts, as in a hydrate, write '·' or '*' instead."
    } else {
        ""
    };
    format!(
        "fractional amounts such as '{}' are not supported — multiply the formula up to whole numbers and divide the result: \
         for CaSO4·0.5H2O enter 2CaSO4·H2O and halve the masses, for Fe0.95O enter Fe95O100 and divide them by 100.{dot}",
        shorten(&number)
    )
}

/// Parse a full formula (including hydrate/dot notation) into element counts.
fn parse_formula(formula: &str) -> Result<Counts, String> {
    let chars: Vec<char> = formula.chars().map(plain_digit).collect();
    let digit_at = |i: usize| chars.get(i).is_some_and(|c| c.is_ascii_digit());
    for (i, c) in chars.iter().enumerate() {
        let is_fraction = match c {
            '¼' | '½' | '¾' | '\u{2150}'..='\u{215e}' => true,
            '/' | '\u{2044}' | ',' => i > 0 && digit_at(i - 1) && digit_at(i + 1),
            _ => false,
        };
        if is_fraction {
            return Err(fraction_error(&chars, i));
        }
    }

    let mut total = Counts::default();
    let mut start = 0;
    while start <= chars.len() {
        let end_from = |from: usize| chars[from..].iter().position(|c| is_separator(*c)).map_or(chars.len(), |n| from + n);
        let end = end_from(start);
        let part = &chars[start..end];
        if chars.get(end) == Some(&'.') && digit_at(end + 1) {
            let right_end = end_from(end + 1);
            let right = &chars[end + 1..right_end];
            // In CuSO4.0.5H2O the first dot joins and the second is the decimal point.
            let is_coefficient = right.iter().all(|c| c.is_ascii_digit())
                && chars.get(right_end) == Some(&'.')
                && digit_at(right_end + 1);
            if !is_coefficient && is_decimal_point(part, right) {
                return Err(fraction_error(&chars, end));
            }
        }
        start = end + 1;

        let seg: String = part.iter().collect();
        let seg = seg.trim();
        if seg.is_empty() {
            continue;
        }
        let chars: Vec<char> = seg.chars().collect();
        let mut pos = 0usize;
        // A leading whole number multiplies the whole segment (e.g. 5H2O).
        let coeff = read_number(&chars, &mut pos)?.unwrap_or(1);
        let counts = parse_sequence(&chars, &mut pos, None, 0)?;
        if counts.is_empty() {
            return Err(format!("segment '{}' has no elements", shorten(seg)));
        }
        total.merge(&counts, coeff)?;
    }
    if total.is_empty() {
        return Err("no elements found — enter a formula like H2O, C6H12O6 or Ca(OH)2".to_string());
    }
    Ok(total)
}

fn round_to(x: f64, decimals: u32) -> f64 {
    let factor = 10f64.powi(decimals as i32);
    (x * factor).round() / factor
}

/// Build the Hill-system formula string from the combined counts.
fn hill_formula(counts: &Counts) -> String {
    let mut ordered: Vec<&str> = Vec::new();
    if counts.map.contains_key("C") {
        ordered.push("C");
        if counts.map.contains_key("H") {
            ordered.push("H");
        }
        let mut rest: Vec<&str> = counts
            .map
            .keys()
            .copied()
            .filter(|s| *s != "C" && *s != "H")
            .collect();
        rest.sort();
        ordered.extend(rest);
    } else {
        let mut all: Vec<&str> = counts.map.keys().copied().collect();
        all.sort();
        ordered.extend(all);
    }
    let mut out = String::new();
    for symbol in ordered {
        let n = counts.map[symbol];
        out.push_str(symbol);
        if n != 1 {
            out.push_str(&n.to_string());
        }
    }
    out
}

/// Format a rounded mass for the summary line (no trailing `.0` noise beyond the
/// requested precision — `serde`/`format!` already print the shortest form).
fn fmt_mass(x: f64) -> String {
    format!("{x}")
}

/// Analyze `formula`, rounding the masses to `decimals`. Errors on an
/// empty/invalid formula, an unknown element or `decimals` over `MAX_DECIMALS`.
pub fn analyze(formula: &str, decimals: u32) -> Result<Analysis, String> {
    if decimals > MAX_DECIMALS {
        return Err(DECIMALS_ERROR.to_string());
    }
    let trimmed = formula.trim();
    if trimmed.is_empty() {
        return Err("enter a chemical formula, e.g. H2O, C6H12O6 or Ca(OH)2".to_string());
    }

    let counts = parse_formula(trimmed)?;

    let mut molar = 0.0f64;
    let mut mono = 0.0f64;
    let mut atom_count = 0u64;
    // (symbol, name, weight, count)
    let mut rows: Vec<(&'static str, &'static str, f64, u64)> = Vec::new();
    for &symbol in &counts.order {
        let n = counts.map[symbol];
        // parse_sequence already validated the symbol, so lookup succeeds.
        let (name, weight, monoiso) = lookup(symbol).unwrap();
        molar += weight * n as f64;
        mono += monoiso * n as f64;
        atom_count = atom_count.checked_add(n).ok_or_else(|| TOO_LARGE.to_string())?;
        rows.push((symbol, name, weight, n));
    }

    if molar <= 0.0 {
        return Err("could not compute a positive molar mass for that formula".to_string());
    }

    let composition: Vec<ElementComposition> = rows
        .iter()
        .map(|(symbol, name, weight, n)| {
            let mass = weight * *n as f64;
            ElementComposition {
                symbol: symbol.to_string(),
                name: (*name).to_string(),
                count: *n,
                atomic_weight: round_to(*weight, decimals),
                mass: round_to(mass, decimals),
                percent: round_to(mass / molar * 100.0, 2),
            }
        })
        .collect();

    let molar_mass = round_to(molar, decimals);
    let monoisotopic_mass = round_to(mono, decimals);
    let hill = hill_formula(&counts);
    let element_count = counts.order.len() as u64;
    let summary = format!(
        "{hill}: molar mass {} g/mol, monoisotopic mass {} Da ({atom_count} atom{}, {element_count} element{})",
        fmt_mass(molar_mass),
        fmt_mass(monoisotopic_mass),
        if atom_count == 1 { "" } else { "s" },
        if element_count == 1 { "" } else { "s" },
    );

    Ok(Analysis {
        formula: trimmed.to_string(),
        hill_formula: hill,
        molar_mass,
        monoisotopic_mass,
        mass_unit: "g/mol".to_string(),
        atom_count,
        element_count,
        composition,
        summary,
    })
}

/// Same as [`analyze`] but returns pretty-printed JSON (for the web page / CLI).
pub fn analyze_json(formula: &str, decimals: u32) -> Result<String, String> {
    let res = analyze(formula, decimals)?;
    serde_json::to_string_pretty(&res).map_err(|e| format!("serialization failed: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_masses_and_composition() {
        let a = analyze("H2O", DEFAULT_DECIMALS).unwrap();
        assert_eq!(a.molar_mass, 18.015);
        assert_eq!(a.monoisotopic_mass, 18.0106);
        assert_eq!(a.atom_count, 3);
        assert_eq!(a.element_count, 2);
        assert_eq!(a.hill_formula, "H2O");
        assert_eq!(a.mass_unit, "g/mol");
        assert_eq!(a.composition[0].symbol, "H");
        assert_eq!(a.composition[0].count, 2);
        assert_eq!(a.composition[0].percent, 11.19);
        assert_eq!(a.composition[1].symbol, "O");
        assert_eq!(a.composition[1].percent, 88.81);
        // Percentages sum to 100 (2 dp).
        let total: f64 = a.composition.iter().map(|c| c.percent).sum();
        assert!((total - 100.0).abs() < 0.02, "percents summed to {total}");
    }

    #[test]
    fn sodium_chloride() {
        let a = analyze("NaCl", DEFAULT_DECIMALS).unwrap();
        assert_eq!(a.molar_mass, 58.4398);
        assert_eq!(a.atom_count, 2);
        assert_eq!(a.hill_formula, "ClNa");
    }

    #[test]
    fn glucose_hill_and_mass() {
        let a = analyze("C6H12O6", DEFAULT_DECIMALS).unwrap();
        assert_eq!(a.molar_mass, 180.156);
        assert_eq!(a.atom_count, 24);
        assert_eq!(a.element_count, 3);
        assert_eq!(a.hill_formula, "C6H12O6");
    }

    #[test]
    fn caffeine() {
        let a = analyze("C8H10N4O2", DEFAULT_DECIMALS).unwrap();
        assert_eq!(a.molar_mass, 194.194);
        assert_eq!(a.hill_formula, "C8H10N4O2");
    }

    #[test]
    fn parentheses_group_multiplier() {
        // Ca(OH)2 = Ca + 2·(O + H) = 40.078 + 2·17.007 = 74.092
        let a = analyze("Ca(OH)2", DEFAULT_DECIMALS).unwrap();
        assert_eq!(a.molar_mass, 74.092);
        assert_eq!(a.atom_count, 5);
        assert_eq!(a.element_count, 3);
    }

    #[test]
    fn nested_brackets() {
        // K4[Fe(CN)6] = 4 K + Fe + 6 C + 6 N
        let a = analyze("K4[Fe(CN)6]", DEFAULT_DECIMALS).unwrap();
        assert_eq!(a.atom_count, 4 + 1 + 6 + 6);
        assert_eq!(a.element_count, 4);
    }

    #[test]
    fn hydrate_dot_notation() {
        // CuSO4·5H2O: 159.602 + 5·18.015 = 249.677
        let dot = analyze("CuSO4·5H2O", DEFAULT_DECIMALS).unwrap();
        let period = analyze("CuSO4.5H2O", DEFAULT_DECIMALS).unwrap();
        let star = analyze("CuSO4*5H2O", DEFAULT_DECIMALS).unwrap();
        assert_eq!(dot.molar_mass, 249.677);
        assert_eq!(period.molar_mass, 249.677);
        assert_eq!(star.molar_mass, 249.677);
        assert_eq!(dot.atom_count, 21);
        // O is 4 (sulfate) + 5 (water) = 9; H is 10.
        assert_eq!(dot.hill_formula, "CuH10O9S");
    }

    #[test]
    fn leading_coefficient() {
        let one = analyze("H2O", DEFAULT_DECIMALS).unwrap();
        let three = analyze("3H2O", DEFAULT_DECIMALS).unwrap();
        assert_eq!(three.atom_count, one.atom_count * 3);
        assert_eq!(round_to(three.molar_mass, 3), round_to(one.molar_mass * 3.0, 3));
    }

    #[test]
    fn decimals_are_configurable() {
        let a = analyze("H2O", 1).unwrap();
        assert_eq!(a.molar_mass, 18.0);
        let b = analyze("H2O", 6).unwrap();
        assert_eq!(b.monoisotopic_mass, 18.010565);
    }

    #[test]
    fn json_shape() {
        let s = analyze_json("H2O", DEFAULT_DECIMALS).unwrap();
        assert!(s.contains("\"molar_mass\": 18.015"));
        assert!(s.contains("\"composition\""));
    }

    #[test]
    fn empty_is_error() {
        assert!(analyze("   ", DEFAULT_DECIMALS).is_err());
    }

    #[test]
    fn unknown_element_is_error() {
        let e = analyze("Xz2", DEFAULT_DECIMALS).unwrap_err();
        assert!(e.contains("unknown element"), "got: {e}");
    }

    #[test]
    fn unbalanced_brackets_is_error() {
        assert!(analyze("Ca(OH2", DEFAULT_DECIMALS).is_err());
        assert!(analyze("CaOH)2", DEFAULT_DECIMALS).is_err());
    }

    #[test]
    fn smiles_is_rejected_with_hint() {
        let e = analyze("c1ccccc1", DEFAULT_DECIMALS).unwrap_err();
        assert!(e.contains("SMILES"), "got: {e}");
    }

    fn error(formula: &str) -> String {
        match analyze(formula, DEFAULT_DECIMALS) {
            Ok(a) => panic!("{formula} gave {}", a.summary),
            Err(e) => e,
        }
    }

    fn assert_mass(formula: &str, divide_by: f64, published: f64, tolerance: f64) {
        let mass = analyze(formula, DEFAULT_DECIMALS).unwrap().molar_mass / divide_by;
        assert!((mass - published).abs() <= tolerance, "{formula}: {mass}, published {published}");
    }

    #[test]
    fn decimal_subscripts_are_rejected() {
        for (formula, number) in [
            ("Fe0.95O", "'0.95'"),
            ("Na0.5CoO2", "'0.5'"),
            ("La1.85Sr0.15CuO4", "'1.85'"),
            ("C1.5H3", "'1.5'"),
            ("C1.5H2O", "'1.5'"),
            ("Fe2.5O4", "'2.5'"),
            ("C2.5H6O", "'2.5'"),
            ("CH2.5O", "'2.5'"),
            ("CH2.5NO", "'2.5'"),
            ("C18H22N2.5O3S", "'2.5'"),
            ("C20H25N2.5O3S", "'2.5'"),
            ("CH1.5O2N", "'1.5'"),
            ("YBa2.1Cu3O7", "'2.1'"),
            ("LaNi4.7Al", "'4.7'"),
            ("Fe2.05O3", "'2.05'"),
            ("Fe.95O", "'.95'"),
            ("La.7Sr.3MnO3", "'.7'"),
            ("(La.8Sr.2)MnO3", "'.8'"),
            ("Fe₀.₉₅O", "'0.95'"),
            ("YBa2Cu3O6.5", "'6.5'"),
            ("CuSO4.5", "'4.5'"),
        ] {
            let e = error(formula);
            assert!(e.contains("fractional") && e.contains(number), "{formula}: {e}");
        }
    }

    #[test]
    fn fractional_coefficients_are_rejected_with_a_way_out() {
        for (formula, number) in [
            ("CaSO4·0.5H2O", "'0.5'"),
            ("CuSO4.0.5H2O", "'0.5'"),
            ("Na2CO3.1.5H2O2", "'1.5'"),
            ("CaSO4*1.5H2O", "'1.5'"),
            ("1.5H2O", "'1.5'"),
            ("CaSO4·.5H2O", "'.5'"),
            ("CaSO4.1/2H2O", "'1/2'"),
            ("CaSO4·0,5H2O", "'0,5'"),
            ("CaSO4·½H2O", "'½'"),
        ] {
            let e = error(formula);
            assert!(e.contains("fractional") && e.contains(number) && e.contains("2CaSO4·H2O"), "{formula}: {e}");
        }
        // The advice works. Calcium sulfate hemihydrate is listed doubled, as
        // Ca2H2O9S2, 290.3: https://pubchem.ncbi.nlm.nih.gov/compound/3033839
        assert_mass("2CaSO4·H2O", 1.0, 290.3, 0.05);
        // Fe0.95O from the IUPAC weights: 0.95 × 55.845 + 15.999 = 69.05175.
        assert_mass("Fe95O100", 100.0, 69.05175, 1e-9);
    }

    #[test]
    fn an_ambiguous_period_gets_a_hint() {
        assert!(error("Fe2.5O4").contains("write '·' or '*'"));
        assert!(!error("CaSO4·0.5H2O").contains("write '·' or '*'"));
    }

    #[test]
    fn a_period_still_joins_compounds() {
        // Kaolinite, 258.16: https://pubchem.ncbi.nlm.nih.gov/compound/71300855
        assert_mass("Al2O3.2SiO2.2H2O", 1.0, 258.16, 0.01);
        // Every other form of the same compound gives the same masses.
        for (period, dot) in [
            ("Na2CO3.10H2O", "Na2CO3·10H2O"),
            ("Na1Cl1.2H2O", "NaCl·2H2O"),
            ("MgO.5H2O", "MgO·5H2O"),
            ("CuSO4.5(H2O)", "CuSO4·5H2O"),
            ("CuSO4 . 5H2O", "CuSO4·5H2O"),
            ("3CdSO4.8H2O", "3CdSO4·8H2O"),
            ("KAl(SO4)2.12H2O", "KAl(SO4)2·12H2O"),
            ("FeSO4.(NH4)2SO4.6H2O", "FeSO4·(NH4)2SO4·6H2O"),
            ("AlCl3.6NH3", "AlCl3·6NH3"),
            ("3CaO.2SiO2.3H2O", "3CaO·2SiO2·3H2O"),
            ("CaCl2.2MgCl2.12H2O", "CaCl2·2MgCl2·12H2O"),
            ("C2H8N2.2HCl", "C2H8N2·2HCl"),
            ("Cl2.6H2O", "Cl2·6H2O"),
            ("C60.2C6H6", "C60·2C6H6"),
            ("C4H8O2.2ZnCl2", "C4H8O2·2ZnCl2"),
            ("C6H15N.3HF", "C6H15N·3HF"),
        ] {
            let (a, b) = (analyze(period, 4).unwrap(), analyze(dot, 4).unwrap());
            assert_eq!((a.molar_mass, a.hill_formula), (b.molar_mass, b.hill_formula), "{period}");
        }
    }

    #[test]
    fn zero_counts_are_rejected() {
        for formula in ["H2O0", "0H2O", "Ca(OH)0", "CuSO4·0H2O", "H00"] {
            assert!(error(formula).contains("count of 0"), "{formula}");
        }
        assert!(analyze("C10H20", 4).is_ok());
    }

    #[test]
    fn wrong_capitals_are_named_as_the_cause() {
        for formula in ["h2o", "co", "water", "cuso4.5h2o", "Hcl"] {
            assert!(error(formula).contains("case-sensitive"), "{formula}: {}", error(formula));
        }
        for (formula, right) in [("NACL", "'Na'"), ("HCL", "'Cl'"), ("MGO", "'Mg'"), ("TICL4", "'Ti'")] {
            let e = error(formula);
            assert!(e.contains("case-sensitive") && e.contains(right), "{formula}: {e}");
        }
    }

    #[test]
    fn real_elements_outside_the_table_are_named() {
        for (formula, name) in [("Pu", "plutonium"), ("Og", "oganesson"), ("AmO2", "americium")] {
            let e = error(formula);
            assert!(e.contains(name) && e.contains("uranium"), "{formula}: {e}");
        }
        assert!(error("No2").contains("write NO"));
        assert!(!error("Pu").contains("write"));
        assert!(error("D2O").contains("deuterium"));
        assert!(error("T2O").contains("tritium"));
        // All 118 elements are in one of the two tables, once.
        let all: std::collections::HashSet<&str> =
            ELEMENTS.iter().map(|e| e.0).chain(BEYOND_URANIUM.iter().map(|e| e.0)).collect();
        assert_eq!((ELEMENTS.len(), BEYOND_URANIUM.len(), all.len()), (92, 26, 118));
    }

    #[test]
    fn pasted_subscripts_and_dots_are_read() {
        // Water, 18.015: https://pubchem.ncbi.nlm.nih.gov/compound/962
        assert_mass("H₂O", 1.0, 18.015, 0.0005);
        assert_eq!(analyze("H₂O", 4).unwrap().formula, "H₂O");
        // CuSO4·5H2O, 249.69: https://pubchem.ncbi.nlm.nih.gov/compound/24463
        for dot in ['⋅', '∙', '‧', '・', '·', '•', '*', '.'] {
            assert_mass(&format!("CuSO4{dot}5H2O"), 1.0, 249.69, 0.02);
        }
        assert_mass("CuSO₄·5H₂O", 1.0, 249.69, 0.02);
    }

    #[test]
    fn charges_are_named_in_the_error() {
        for formula in ["NH4+", "SO4^2-", "SO₄²⁻", "SO4 2-", "[Cu(NH3)4]2+"] {
            assert!(error(formula).contains("charges"), "{formula}: {}", error(formula));
        }
    }

    #[test]
    fn decimals_over_the_limit_are_rejected() {
        assert_eq!(MAX_DECIMALS, 10);
        assert!(analyze("H2O", 10).is_ok());
        for decimals in [11, u32::MAX] {
            assert_eq!(analyze("H2O", decimals).unwrap_err(), DECIMALS_ERROR);
        }
    }

    #[test]
    fn huge_counts_and_deep_nesting_are_errors() {
        assert_eq!(error("H18446744073709551615He1"), TOO_LARGE);
        assert_eq!(error("H18446744073709551615H"), TOO_LARGE);
        assert_eq!(analyze("H18446744073709551614He", 4).unwrap().atom_count, u64::MAX);
        let nested = |n: usize| format!("{}H{}", "(".repeat(n), ")".repeat(n));
        assert_eq!(analyze(&nested(MAX_DEPTH), 4).unwrap().atom_count, 1);
        assert!(error(&nested(MAX_DEPTH + 1)).contains("nested too deeply"));
        assert!(error(&nested(60_000)).contains("nested too deeply"));
    }

    #[test]
    fn one_atom_is_singular() {
        assert!(analyze("He", 4).unwrap().summary.ends_with("(1 atom, 1 element)"));
        assert!(analyze("H2", 4).unwrap().summary.ends_with("(2 atoms, 1 element)"));
    }
}
