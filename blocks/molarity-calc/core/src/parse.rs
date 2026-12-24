//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.
use gizza_ai_molecular_weight_calculator_core as formulas;

/// Per field.
pub const MAX_CHARS: usize = 100;
/// Limits of every value, in M, g, mol, L or g/mol.
pub const MIN_VALUE: f64 = 1e-30;
pub const MAX_VALUE: f64 = 1e15;
/// Numbers without a unit from here on are refused: 250 is hardly meant in L.
pub const ASK_VOLUME: f64 = 10.0;
pub const ASK_MOLARITY: f64 = 20.0;
/// Nothing is lighter than a hydrogen atom.
pub const MIN_MOLAR_MASS: f64 = 1.0;
/// Atoms of one formula, roughly.
const MAX_ATOMS: f64 = 1e9;

pub enum Solute {
    Grams(f64),
    Moles(f64),
}

pub struct MolarMass {
    /// g/mol
    pub value: f64,
    /// "NaCl: 1 sodium, 1 chlorine"
    pub atoms: Option<String>,
}

type Units = &'static [(&'static str, f64)];

const MOLAR: Units = &[
    ("M", 1.0), ("mM", 1e-3), ("µM", 1e-6), ("nM", 1e-9), ("pM", 1e-12), ("fM", 1e-15),
    ("molar", 1.0), ("millimolar", 1e-3), ("micromolar", 1e-6), ("nanomolar", 1e-9), ("picomolar", 1e-12), ("femtomolar", 1e-15),
];
const AMOUNT: Units = &[
    ("mol", 1.0), ("mmol", 1e-3), ("µmol", 1e-6), ("nmol", 1e-9), ("pmol", 1e-12), ("fmol", 1e-15), ("kmol", 1e3),
    ("mole", 1.0), ("moles", 1.0),
];
const MASS: Units = &[
    ("g", 1.0), ("mg", 1e-3), ("µg", 1e-6), ("mcg", 1e-6), ("ng", 1e-9), ("pg", 1e-12), ("kg", 1e3),
    ("gram", 1.0), ("grams", 1.0), ("milligram", 1e-3), ("milligrams", 1e-3), ("kilogram", 1e3), ("kilograms", 1e3),
];
const VOLUME: Units = &[
    ("L", 1.0), ("mL", 1e-3), ("µL", 1e-6), ("nL", 1e-9), ("dL", 0.1), ("cL", 0.01),
    ("l", 1.0), ("ml", 1e-3), ("µl", 1e-6), ("nl", 1e-9), ("dl", 0.1), ("cl", 0.01),
    ("m3", 1e3), ("dm3", 1.0), ("cm3", 1e-3), ("cc", 1e-3), ("mm3", 1e-6),
    ("liter", 1.0), ("liters", 1.0), ("litre", 1.0), ("litres", 1.0),
    ("milliliter", 1e-3), ("milliliters", 1e-3), ("millilitre", 1e-3), ("millilitres", 1e-3),
];
const MOLAR_MASS: Units = &[
    ("g/mol", 1.0), ("gmol-1", 1.0), ("kg/mol", 1e3), ("kgmol-1", 1e3), ("mg/mmol", 1.0), ("µg/µmol", 1.0), ("ng/nmol", 1.0),
    ("Da", 1.0), ("kDa", 1e3), ("MDa", 1e6), ("u", 1.0), ("amu", 1.0),
];

fn factor(units: Units, unit: &str) -> Option<f64> {
    units.iter().find(|(name, _)| *name == unit).map(|(_, f)| *f)
}

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// Subscripts and superscripts as ordinary digits.
fn plain_digit(c: char) -> char {
    let digit = |start: u32| char::from_digit(c as u32 - start, 10).unwrap_or(c);
    match c {
        '\u{2080}'..='\u{2089}' => digit(0x2080),
        '\u{2070}' | '\u{2074}'..='\u{2079}' => digit(0x2070),
        '¹' => '1',
        '²' => '2',
        '³' => '3',
        '\u{207b}' | '\u{2212}' | '\u{2013}' => '-',
        '\u{207a}' => '+',
        _ => c,
    }
}

fn is_raised(s: &str) -> bool {
    s.starts_with(|c| matches!(c, '¹' | '²' | '³' | '\u{2070}' | '\u{2074}'..='\u{2079}' | '\u{207a}' | '\u{207b}'))
}

/// One spelling for each unit: "mol·L⁻¹" is "molL-1", "um" is "µm".
fn tidy_unit(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_whitespace() && !matches!(c, '·' | '\u{22c5}')).map(plain_digit).collect();
    let s = s.replace('\u{3bc}', "µ").replace('^', "");
    // u for micro, but not the unit u.
    let starts_micro = |s: &str| ["M", "mol", "g", "L", "l", "m"].iter().any(|u| s.starts_with(u));
    let s = match s.strip_prefix('u') {
        Some(rest) if starts_micro(rest) => format!("µ{rest}"),
        _ => s,
    };
    ["L", "l", "mol", "g"].iter().fold(s, |s, u| s.replace(&format!("/u{u}"), &format!("/µ{u}")))
}

/// mol/L, "mmol/mL", "mol L-1" or "mol dm-3" as a factor to mol/L.
fn per_volume(unit: &str, tops: Units) -> Option<f64> {
    tops.iter().find_map(|(name, f)| {
        let rest = unit.strip_prefix(name)?;
        let volume = if let Some(v) = rest.strip_prefix('/') {
            factor(VOLUME, v)
        } else if let Some(v) = rest.strip_suffix("-1") {
            factor(VOLUME, v)
        } else {
            factor(VOLUME, &format!("{}3", rest.strip_suffix("-3")?))
        };
        Some(f / volume?)
    })
}

struct Field {
    name: &'static str,
    example: &'static str,
}

/// The number at the start of the field, and the unit after it.
struct Reading {
    value: f64,
    unit: String,
    /// The number as typed.
    digits: String,
}

fn is_unknown(text: &str) -> bool {
    text.is_empty() || text == "?" || text.eq_ignore_ascii_case("solve")
}

fn check_length(name: &str, text: &str) -> Result<(), String> {
    match text.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{name} is too long. Enter one value, at most {MAX_CHARS} characters.")),
        None => Ok(()),
    }
}

/// "10", "10^-3", "e-3", "x 10^-3" and "×10⁻³" after a number: the exponent, and what
/// follows it.
fn exponent(rest: &str) -> Option<(String, &str)> {
    let after = if let Some(r) = rest.strip_prefix(['e', 'E']) {
        r
    } else {
        let r = rest.trim_start().strip_prefix(['x', 'X', '×', '*', '·', '\u{22c5}'])?.trim_start().strip_prefix("10")?;
        match r.strip_prefix('^') {
            Some(r) => r,
            // "x 10-3" lost its superscript in copying. "x 103" could be anything.
            None if is_raised(r) || r.starts_with(['-', '\u{2212}', '\u{2013}']) => r,
            None => return None,
        }
    };
    leading_integer(after)
}

/// "-3 M" is "-3" and " M".
fn leading_integer(after: &str) -> Option<(String, &str)> {
    let mut text = String::new();
    let mut end = 0;
    for (i, c) in after.char_indices() {
        let p = plain_digit(c);
        let sign = text.is_empty() && matches!(p, '-' | '+');
        if !p.is_ascii_digit() && !sign {
            break;
        }
        text.push(p);
        end = i + c.len_utf8();
    }
    text.ends_with(|c: char| c.is_ascii_digit()).then(|| (text, &after[end..]))
}

/// "1.5", "1,234.5" or "12,5" with a dot as decimal mark.
fn decimal(typed: &str, name: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let (dots, commas) = (typed.matches('.').count(), typed.matches(',').count());
    if commas == 0 && dots <= 1 {
        return Ok(typed.to_string());
    }
    let groups_ok = |s: &str, mark: char| {
        let mut parts = s.split(mark);
        let first = parts.next().unwrap_or("");
        (1..=3).contains(&first.len()) && !first.starts_with('0') && parts.all(|p| p.len() == 3)
    };
    let bad = || format!("{name}: \"{}\" is not a number. Write it with a dot for decimals and without separators, such as 1234.5.", shorten(typed));
    let note = |value: &str| format!("{name}: {typed} was read as {value}.");
    if dots == 0 && commas == 1 {
        let (whole, fraction) = typed.split_once(',').ok_or_else(bad)?;
        if groups_ok(typed, ',') {
            return Err(format!("{name}: {typed} could be {whole}{fraction} or {whole}.{fraction}. Write {whole}{fraction} or {whole}.{fraction}."));
        }
        if whole.is_empty() || fraction.is_empty() {
            return Err(bad());
        }
        let value = format!("{whole}.{fraction}");
        notes.push(note(&value));
        return Ok(value);
    }
    if dots == 0 && groups_ok(typed, ',') {
        return Ok(typed.replace(',', ""));
    }
    if dots == 1 && typed.rfind('.') > typed.rfind(',') {
        let (whole, fraction) = typed.split_once('.').ok_or_else(bad)?;
        if groups_ok(whole, ',') {
            return Ok(format!("{}.{fraction}", whole.replace(',', "")));
        }
    } else if commas == 1 {
        let (whole, fraction) = typed.split_once(',').ok_or_else(bad)?;
        if groups_ok(whole, '.') && !fraction.contains('.') && !fraction.is_empty() {
            let value = format!("{}.{fraction}", whole.replace('.', ""));
            notes.push(note(&value));
            return Ok(value);
        }
    }
    Err(bad())
}

fn read(text: &str, field: &Field, notes: &mut Vec<String>) -> Result<Reading, String> {
    let name = field.name;
    let shown = shorten(text);
    let invalid = || format!("{name}: \"{shown}\" is not a number with a unit. Enter for example {}, or leave the field empty to calculate it.", field.example);
    let unsigned = text.strip_prefix('+').unwrap_or(text).trim_start();
    if unsigned.starts_with(['-', '\u{2212}', '\u{2013}']) {
        return Err(format!("{name} cannot be negative. Enter a value above 0, such as {}.", field.example));
    }
    let end = unsigned.find(|c: char| !c.is_ascii_digit() && c != '.' && c != ',').unwrap_or(unsigned.len());
    let (typed, rest) = unsigned.split_at(end);
    if !typed.contains(|c: char| c.is_ascii_digit()) {
        return Err(invalid());
    }
    let mut mantissa = decimal(typed, name, notes)?;
    let power_of_ten = typed == "10" && (rest.starts_with('^') || is_raised(rest));
    let (exp, rest) = if power_of_ten {
        // 10^-3 is 1 × 10^-3.
        mantissa = "1".into();
        let r = rest.strip_prefix('^').unwrap_or(rest);
        leading_integer(r).ok_or_else(invalid)?
    } else {
        exponent(rest).unwrap_or(("0".into(), rest))
    };
    let unit = rest.trim();
    if unit.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(format!("{name}: \"{shown}\" has a space or a sign between digits. Enter one number without spaces, such as 1500, then the unit."));
    }
    if unit.starts_with(['/', '-', '\u{2013}', '+', '*', '±']) {
        return Err(format!("{name}: \"{shown}\" is not one number. Enter a single decimal number, such as 0.5, without fractions, ranges or calculations."));
    }
    let value: f64 = format!("{mantissa}e{exp}").parse().map_err(|_| invalid())?;
    if value == 0.0 && !mantissa.contains(|c: char| ('1'..='9').contains(&c)) {
        return Err(format!("{name} is 0. Enter a value above 0, or leave the field empty to calculate it."));
    }
    let digits = unsigned[..unsigned.len() - rest.len()].trim().to_string();
    Ok(Reading { value, unit: unit.to_string(), digits })
}

fn in_range(value: f64, name: &str) -> Result<f64, String> {
    if (MIN_VALUE..=MAX_VALUE).contains(&value) {
        Ok(value)
    } else {
        Err(format!("{name} is out of range. Values from {MIN_VALUE:e} to {MAX_VALUE:e} in M, g, mol, L or g/mol are possible."))
    }
}

/// Why a unit does not fit the field.
fn unit_error(typed: &str, unit: &str, field: &Field, expected: &[Units], list: &str) -> String {
    let name = field.name;
    let shown = shorten(typed);
    let lower = unit.to_lowercase();
    // UM is µM.
    let lower = lower.strip_prefix('u').map(|rest| format!("µ{rest}")).unwrap_or(lower);
    // The first is the usual one: mL, not ml.
    let close = expected.iter().flat_map(|u| u.iter()).find(|(n, _)| n.to_lowercase() == lower);
    if let Some((right, _)) = close {
        return format!("{name}: the unit \"{shown}\" is unclear. Capital letters matter in units: m is milli, M is mega or molar. If you mean {right}, write {right}.");
    }
    let hint = if factor(MOLAR, unit).is_some() || per_volume(unit, AMOUNT).is_some() {
        " That is a molarity."
    } else if factor(MASS, unit).is_some() || factor(AMOUNT, unit).is_some() {
        " That is a mass or an amount."
    } else if factor(VOLUME, unit).is_some() {
        " That is a volume. For a liquid, multiply the volume by the density to get the mass."
    } else {
        ""
    };
    format!("{name}: \"{shown}\" is not a unit for this field.{hint} Use {list}.")
}

pub fn molarity(input: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let field = Field { name: "molarity", example: "0.5 M or 10 mM" };
    check_length(field.name, input)?;
    let text = input.trim();
    if is_unknown(text) {
        return Ok(None);
    }
    let r = read(text, &field, notes)?;
    let unit = tidy_unit(&r.unit);
    let n = &r.digits;
    let f = match unit.as_str() {
        "" if r.value >= ASK_MOLARITY => return Err(format!("molarity: {n} has no unit, and {n} mol/L would be very concentrated. Write {n} mM or {n} M.")),
        "" => {
            notes.push(format!("molarity: {n} has no unit and was read as {n} M (mol/L). For millimolar write {n} mM."));
            1.0
        }
        "m" | "molal" => return Err(format!("molarity: \"{n} {}\" could be molality (mol per kg of solvent), which this tool does not use. For mol per liter write {n} M.", r.unit)),
        "N" | "mN" | "normal" => return Err("molarity: N is normality, which depends on the reaction. Divide it by the number of equivalents per mole, 2 for H2SO4 as an acid, and enter the result in M.".into()),
        _ if unit.starts_with("mol/kg") || unit.starts_with("mmol/kg") => return Err("molarity: mol/kg is a molality. This tool needs mol per liter of solution, such as 0.5 M.".into()),
        _ if unit.starts_with('%') => return Err("molarity: a percentage is not a molarity. For % (w/v), 5% is 5 g in 100 mL: enter that mass and volume, and leave molarity empty.".into()),
        _ if per_volume(&unit, MASS).is_some() => {
            let (mass, volume) = r.unit.split_once('/').unwrap_or(("g", "L"));
            return Err(format!("molarity: \"{}\" is a mass concentration. To convert it, enter mass {n} {} and volume 1 {}, and leave molarity empty.", shorten(text), mass.trim(), volume.trim()));
        }
        _ => factor(MOLAR, &unit)
            .or_else(|| per_volume(&unit, AMOUNT))
            .ok_or_else(|| unit_error(&r.unit, &unit, &field, &[MOLAR, &[("mol/L", 1.0), ("mmol/L", 1e-3), ("µmol/L", 1e-6), ("nmol/L", 1e-9)]], "M, mM, µM (or uM), nM, pM, fM, mol/L, mmol/L or mol/m3"))?,
    };
    in_range(r.value * f, field.name).map(Some)
}

pub fn mass(input: &str, notes: &mut Vec<String>) -> Result<Option<Solute>, String> {
    let field = Field { name: "mass", example: "5.8 g, 250 mg or 0.1 mol" };
    check_length(field.name, input)?;
    let text = input.trim();
    if is_unknown(text) {
        return Ok(None);
    }
    let r = read(text, &field, notes)?;
    let unit = tidy_unit(&r.unit);
    let n = &r.digits;
    if let Some(f) = factor(AMOUNT, &unit) {
        return in_range(r.value * f, field.name).map(|n| Some(Solute::Moles(n)));
    }
    let f = match unit.as_str() {
        "" => {
            notes.push(format!("mass: {n} has no unit and was read as {n} g. For milligrams write {n} mg, for moles {n} mol."));
            1.0
        }
        "gr" => return Err(format!("mass: \"gr\" could be grams or grains. For grams write {n} g.")),
        _ => factor(MASS, &unit).ok_or_else(|| unit_error(&r.unit, &unit, &field, &[MASS, AMOUNT], "g, mg, µg (or ug), ng, pg or kg, or mol, mmol, µmol, nmol or pmol for an amount"))?,
    };
    in_range(r.value * f, field.name).map(|g| Some(Solute::Grams(g)))
}

pub fn volume(input: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let field = Field { name: "volume", example: "500 mL or 2 L" };
    check_length(field.name, input)?;
    let text = input.trim();
    if is_unknown(text) {
        return Ok(None);
    }
    let r = read(text, &field, notes)?;
    let unit = tidy_unit(&r.unit);
    let n = &r.digits;
    let f = match unit.as_str() {
        "" if r.value >= ASK_VOLUME => return Err(format!("volume: {n} has no unit and could be milliliters or liters. Write {n} mL or {n} L.")),
        "" => {
            notes.push(format!("volume: {n} has no unit and was read as {n} L. For milliliters write {n} mL."));
            1.0
        }
        u if ["gal", "gallon", "gallons", "oz", "floz", "pint", "pints", "pt", "qt", "quart", "quarts", "cup", "cups"].contains(&u.to_lowercase().as_str()) => {
            return Err(format!("volume: \"{}\" has different sizes in the US and the UK. Convert it to mL or L first.", shorten(&r.unit)))
        }
        _ => factor(VOLUME, &unit).ok_or_else(|| unit_error(&r.unit, &unit, &field, &[VOLUME], "L, mL, µL (or uL), nL, dL, cL, m3, dm3 or cm3"))?,
    };
    in_range(r.value * f, field.name).map(Some)
}

pub fn molar_mass(input: &str, notes: &mut Vec<String>) -> Result<Option<MolarMass>, String> {
    let field = Field { name: "molar_mass", example: "58.44 or NaCl" };
    check_length(field.name, input)?;
    let text = input.trim();
    if is_unknown(text) {
        return Ok(None);
    }
    if !text.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '+' | '-' | '\u{2212}' | '\u{2013}')) {
        return formula(text).map(Some);
    }
    let r = read(text, &field, notes)?;
    let unit = tidy_unit(&r.unit);
    let f = if unit.is_empty() { Some(1.0) } else { factor(MOLAR_MASS, &unit) };
    let Some(f) = f else {
        if formula(&r.unit).is_ok() {
            return Err(format!("molar_mass: \"{}\" has a number before the formula. Enter only the formula of one molecule, {}, or only the molar mass in g/mol.", shorten(text), shorten(&r.unit)));
        }
        return Err(unit_error(&r.unit, &unit, &field, &[MOLAR_MASS], "g/mol, kg/mol, Da or kDa, or no unit for g/mol. Or enter a formula such as NaCl"));
    };
    let value = in_range(r.value * f, field.name)?;
    if value < MIN_MOLAR_MASS {
        return Err(format!("molar_mass: {} g/mol is less than a hydrogen atom has. Enter it in g/mol, such as 58.44, or write the unit, such as 0.05844 kg/mol.", crate::show::number(value)));
    }
    Ok(Some(MolarMass { value, atoms: None }))
}

/// All-capital text in which two letters are more likely one element.
fn miswritten(f: &str) -> Option<&'static str> {
    if f.contains(|c: char| c.is_ascii_lowercase()) {
        return None;
    }
    let pairs = [("CU", "Cu"), ("NI", "Ni"), ("SI", "Si"), ("SN", "Sn"), ("PB", "Pb"), ("BI", "Bi")];
    if let Some((_, right)) = pairs.iter().find(|(p, _)| f.contains(p)) {
        return Some(right);
    }
    if f.starts_with("CS") && f != "CS" && f != "CS2" {
        return Some("Cs");
    }
    ["COSO", "COCO", "CO(NO"].iter().any(|p| f.starts_with(p)).then_some("Co")
}

/// The molar mass of "NaCl", "Ca(OH)2" or "CuSO4·5H2O".
fn formula(text: &str) -> Result<MolarMass, String> {
    let shown = shorten(text);
    let fail = |why: &str| Err(format!("molar_mass: \"{shown}\" {why}"));
    // A raised + or - and raised digits are charges.
    if text.contains(['+', '-', '^', '\u{207a}', '\u{207b}', '\u{2212}', '\u{2013}', '¹', '²', '³', '\u{2070}']) || text.contains(|c| ('\u{2074}'..='\u{2079}').contains(&c)) {
        return fail("contains a charge, a bond or a minus sign. Write the formula without them, such as SO4 or C2H5OH, or enter the molar mass in g/mol.");
    }
    let plain: String = text.chars().map(plain_digit).map(|c| if matches!(c, '•' | '*' | '\u{22c5}' | '\u{2219}') { '·' } else { c }).collect();
    let segments: Vec<&str> = plain.split(['.', '·']).map(str::trim).collect();
    if segments.iter().any(|s| s.is_empty() || s.chars().all(|c| c.is_ascii_digit())) {
        return fail("has a dot that is not followed by a whole number and a formula, as in CuSO4.5H2O. For a fraction such as 0.5 H2O, enter the molar mass in g/mol.");
    }
    if segments.iter().any(|s| s.contains(char::is_whitespace)) {
        return fail("contains a space. Enter one formula without spaces, and write water of crystallization with a dot, such as CuSO4.5H2O.");
    }
    // Numbers in the formula. Their product limits the number of atoms.
    let mut product = 1.0;
    for s in plain.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()) {
        if s.starts_with('0') {
            return fail("has a number that starts with 0. If that is the letter O for oxygen, write O, such as CO2.");
        }
        product *= s.parse::<f64>().unwrap_or(f64::INFINITY);
    }
    if product > MAX_ATOMS {
        return fail("has too many atoms. Enter the molar mass in g/mol.");
    }
    if let Some(right) = miswritten(&plain) {
        return fail(&format!("could mean two things: {} in capitals is two elements, {right} is one. Write {right} if you mean that element, or enter the molar mass in g/mol.", right.to_uppercase()));
    }
    let a = match formulas::analyze(&segments.join("·"), formulas::MAX_DECIMALS) {
        Ok(a) => a,
        Err(e) if e.contains("bracket") || e.contains("unbalanced") => return fail("has a bracket without a partner. Check the brackets, as in Ca(OH)2."),
        Err(_) => return fail("is not a formula that this tool can read. Enter the molar mass in g/mol, such as 58.44, or a formula with the capital letters of the element symbols, such as NaCl. Names and abbreviations such as Tris or EDTA are not known, nor are elements above uranium."),
    };
    if a.composition.iter().any(|e| e.symbol == "Ac") {
        return fail("contains Ac, which is actinium. For acetate write CH3COO, such as CH3COONa.");
    }
    let hydrogen: u64 = a.composition.iter().filter(|e| e.symbol == "H").map(|e| e.count).sum();
    let others = a.atom_count - hydrogen;
    // Methane, with 4 to 1, has the most.
    if hydrogen > (4 * others).max(2) {
        return fail(&format!("has {hydrogen} hydrogen atoms and {others} other atoms, which is not possible. If a 0 should be the letter O, write O, such as H2O."));
    }
    let atoms: Vec<String> = a.composition.iter().map(|e| format!("{} {}", e.count, e.name.to_lowercase())).collect();
    Ok(MolarMass { value: a.molar_mass, atoms: Some(format!("{}: {}", plain.trim(), atoms.join(", "))) })
}
