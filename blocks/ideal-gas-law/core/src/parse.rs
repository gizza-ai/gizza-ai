//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.
use crate::show::number;
use crate::units::{self, find, plain_digit, tidy, Match, Scale, Units};
use gizza_ai_molarity_calc_core as formulas;

/// Per field.
pub const MAX_CHARS: usize = 100;
/// Limits of every value, in kPa, L, mol, K, g or g/mol.
pub const MIN_VALUE: f64 = 1e-24;
pub const MAX_VALUE: f64 = 1e15;

/// A value in the base unit.
#[derive(Clone, Debug)]
pub struct Value {
    pub value: f64,
    /// As entered, if that was in another unit.
    pub typed: Option<String>,
}

pub enum Gas {
    Moles(Value),
    Grams(Value),
}

pub struct MolarMass {
    /// g/mol
    pub value: f64,
    /// "CO2: 1 carbon, 2 oxygen"
    pub formula: Option<String>,
}

struct Field {
    name: &'static str,
    example: &'static str,
    units: &'static str,
}

const PRESSURE: Field = Field { name: "pressure", example: "1 atm or 101.325 kPa", units: "Pa, hPa, kPa, MPa, bar, mbar, atm, mmHg, Torr, inHg, psi (absolute) or psig (gauge)" };
const VOLUME: Field = Field { name: "volume", example: "22.4 L or 500 mL", units: "L, mL, µL, m3, dm3, cm3, ft3, in3, US gal or UK gal" };
const AMOUNT: Field = Field { name: "amount", example: "2 mol or 5 g", units: "mol, mmol, µmol, kmol, lbmol or molecules, or g, mg, kg or lb for a mass" };
const TEMPERATURE: Field = Field { name: "temperature", example: "25 °C or 298.15 K", units: "K, °C (or C), °F (or F) or °R (or R)" };
const MOLAR_MASS: Field = Field { name: "molar_mass", example: "44.01 or CO2", units: "g/mol, kg/mol, kg/kmol, lb/lbmol or Da, or no unit for g/mol" };

/// Common gases that people enter by name.
const NAMES: &[(&str, &str)] = &[
    ("hydrogen", "H2"), ("helium", "He"), ("nitrogen", "N2"), ("oxygen", "O2"), ("ozone", "O3"), ("fluorine", "F2"), ("chlorine", "Cl2"),
    ("neon", "Ne"), ("argon", "Ar"), ("krypton", "Kr"), ("xenon", "Xe"), ("carbon dioxide", "CO2"), ("carbon monoxide", "CO"),
    ("methane", "CH4"), ("ethane", "C2H6"), ("ethylene", "C2H4"), ("acetylene", "C2H2"), ("propane", "C3H8"), ("butane", "C4H10"),
    ("ammonia", "NH3"), ("nitrous oxide", "N2O"), ("nitric oxide", "NO"), ("sulfur dioxide", "SO2"), ("sulfur hexafluoride", "SF6"),
    ("hydrogen sulfide", "H2S"), ("hydrogen chloride", "HCl"), ("water vapor", "H2O"), ("steam", "H2O"),
];
/// g/mol of dry air, U.S. Standard Atmosphere 1976.
const AIR: f64 = 28.9644;

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

fn is_raised(s: &str) -> bool {
    s.starts_with(|c| matches!(c, '¹' | '²' | '³' | '\u{2070}' | '\u{2074}'..='\u{2079}' | '\u{207a}' | '\u{207b}'))
}

/// The trimmed text, or None for a value to calculate.
fn given<'a>(input: &'a str, name: &str) -> Result<Option<&'a str>, String> {
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name} is too long. Enter one value, at most {MAX_CHARS} characters."));
    }
    let text = input.trim();
    Ok((!text.is_empty() && !is_solve(text)).then_some(text))
}

pub fn is_solve(text: &str) -> bool {
    let text = text.trim();
    text == "?" || text.eq_ignore_ascii_case("solve")
}

/// "e-3", "x 10^-3" and "×10⁻³" after a number: the exponent, and what follows it.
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

/// "-3 L" is "-3" and " L".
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
    let mut noted = |value: String| {
        notes.push(format!("{name}: {typed} was read as {value}."));
        Ok(value)
    };
    if dots == 0 && commas == 1 {
        let (whole, fraction) = typed.split_once(',').ok_or_else(bad)?;
        if groups_ok(typed, ',') {
            return Err(format!("{name}: {typed} could be {whole}{fraction} or {whole}.{fraction}. Write {whole}{fraction} or {whole}.{fraction}."));
        }
        if whole.is_empty() || fraction.is_empty() {
            return Err(bad());
        }
        return noted(format!("{whole}.{fraction}"));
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
            return noted(format!("{}.{fraction}", whole.replace('.', "")));
        }
    }
    Err(bad())
}

/// The number at the start of the field, and the unit after it.
struct Reading {
    value: f64,
    unit: String,
    /// The number as typed, with its sign.
    digits: String,
}

impl Reading {
    /// The typed text for the result, unless it already is in the base unit.
    fn typed(&self, factor: f64) -> Option<String> {
        (factor != 1.0).then(|| format!("{} {}", self.digits, self.unit.split_whitespace().collect::<Vec<_>>().join(" ")))
    }
}

fn read(text: &str, field: &Field, notes: &mut Vec<String>) -> Result<Reading, String> {
    let name = field.name;
    let shown = shorten(text);
    let invalid = || format!("{name}: \"{shown}\" is not a number with a unit. Enter for example {}, or leave the field empty to calculate it.", field.example);
    let (sign, unsigned) = match text.strip_prefix(['-', '\u{2212}', '\u{2013}']) {
        Some(rest) => ("-", rest.trim_start()),
        None => ("", text.strip_prefix('+').unwrap_or(text).trim_start()),
    };
    let end = unsigned.find(|c: char| !c.is_ascii_digit() && c != '.' && c != ',').unwrap_or(unsigned.len());
    let (typed, rest) = unsigned.split_at(end);
    if !typed.contains(|c: char| c.is_ascii_digit()) {
        let lower = text.to_lowercase();
        if ["stp", "ntp", "satp"].contains(&lower.as_str()) {
            return Err(format!("{name}: {} has more than one definition. Enter the values: STP is 0 °C and 1 bar (IUPAC since 1982) or 0 °C and 1 atm (older books); NTP is usually 20 °C and 1 atm; SATP is 25 °C and 1 bar.", lower.to_uppercase()));
        }
        return Err(invalid());
    }
    let mut mantissa = decimal(typed, name, notes)?;
    let power_of_ten = typed == "10" && (rest.starts_with('^') || is_raised(rest));
    let (exp, rest) = if power_of_ten {
        // 10^-3 is 1 × 10^-3.
        mantissa = "1".into();
        leading_integer(rest.strip_prefix('^').unwrap_or(rest)).ok_or_else(invalid)?
    } else {
        exponent(rest).unwrap_or(("0".into(), rest))
    };
    let unit = rest.trim();
    if unit.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(format!("{name}: \"{shown}\" has a space or a sign between digits. Enter one number without spaces, such as 1500, then the unit."));
    }
    if unit.starts_with(['/', '-', '\u{2212}', '\u{2013}', '+', '*', '±', '^']) || is_raised(unit) {
        return Err(format!("{name}: \"{shown}\" is not one number. Enter a single decimal number, such as 0.5, without fractions, ranges or calculations."));
    }
    let value: f64 = format!("{sign}{mantissa}e{exp}").parse().map_err(|_| invalid())?;
    if value == 0.0 && mantissa.contains(|c: char| ('1'..='9').contains(&c)) {
        return Err(out_of_range(name));
    }
    let digits = format!("{sign}{}", unsigned[..unsigned.len() - rest.len()].trim());
    Ok(Reading { value, unit: unit.to_string(), digits })
}

fn out_of_range(name: &str) -> String {
    format!("{name} is out of range. Values from {MIN_VALUE:e} to {MAX_VALUE:e} in kPa, L, mol, K, g or g/mol are possible.")
}

fn in_range(value: f64, field: &Field) -> Result<f64, String> {
    let name = field.name;
    if value == 0.0 {
        Err(format!("{name} is 0. Enter a value above 0, or leave the field empty to calculate it."))
    } else if value < 0.0 {
        Err(format!("{name} cannot be negative. Enter a value above 0, such as {}.", field.example))
    } else if (MIN_VALUE..=MAX_VALUE).contains(&value) {
        Ok(value)
    } else {
        Err(out_of_range(name))
    }
}

/// "a, b or c"
fn alternatives(items: &[String]) -> String {
    match items {
        [rest @ .., last] if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => items.concat(),
    }
}

fn no_unit(field: &Field, digits: &str, units: &[&str]) -> String {
    let list: Vec<String> = units.iter().map(|u| format!("{digits} {u}")).collect();
    format!("{}: {digits} has no unit. Write for example {}.", field.name, alternatives(&list))
}

fn unclear(field: &Field, r: &Reading, options: &[&str]) -> String {
    let list: Vec<String> = options.iter().map(|u| format!("{} {u}", r.digits)).collect();
    format!("{}: the unit \"{}\" is unclear, because m is milli and M is mega. Write {}.", field.name, shorten(&r.unit), alternatives(&list))
}

/// Why a unit does not fit the field.
fn unknown_unit(field: &Field, r: &Reading) -> String {
    let unit = tidy(&r.unit);
    let known = |units: Units| find(units, &unit) != Match::Unknown;
    let hint = if known(units::PRESSURE) {
        " That is a pressure."
    } else if known(units::VOLUME) {
        " That is a volume."
    } else if known(units::AMOUNT) || known(units::MASS) {
        " That is an amount or a mass."
    } else if units::scale(&unit).is_some() {
        " That is a temperature."
    } else {
        ""
    };
    format!("{}: \"{}\" is not a unit for this field.{hint} Use {}.", field.name, shorten(&r.unit), field.units)
}

/// Units of pressure followed by "g" or "a", as in psig and bara: the factor, and
/// whether it is a gauge pressure.
fn gauge_or_absolute(unit: &str) -> Option<(f64, bool)> {
    let lower = unit.to_lowercase();
    [("(gauge)", true), ("gauge", true), ("(g)", true), ("g", true), ("(absolute)", false), ("absolute", false), ("(abs)", false), ("abs", false), ("(a)", false), ("a", false)]
        .into_iter()
        .filter(|(suffix, _)| lower.ends_with(suffix))
        .find_map(|(suffix, gauge)| {
            // Only ASCII is cut off, so this is the start of a character.
            let base = unit.get(..unit.len().checked_sub(suffix.len())?)?;
            match find(units::PRESSURE, base) {
                Match::Found(f) => Some((f, gauge)),
                _ => None,
            }
        })
}

/// Absolute, in kPa.
pub fn pressure(input: &str, notes: &mut Vec<String>) -> Result<Option<Value>, String> {
    let field = &PRESSURE;
    let Some(text) = given(input, field.name)? else { return Ok(None) };
    let r = read(text, field, notes)?;
    let unit = tidy(&r.unit);
    let n = &r.digits;
    match unit.as_str() {
        "" => return Err(no_unit(field, n, &["atm", "kPa", "bar", "Pa"])),
        "at" => return Err(format!("pressure: \"at\" is the technical atmosphere, but could be a typing error. Write {n} atm for standard atmospheres or {n} kgf/cm2 for technical ones.")),
        "Mbar" => return Err(format!("pressure: Mbar is a megabar, a million bar. Write {n} mbar for millibar, or convert it to GPa.")),
        _ => {}
    }
    let (factor, gauge) = match find(units::PRESSURE, &unit) {
        Match::Found(f) => (f, false),
        Match::Unclear(options) => return Err(unclear(field, &r, &options)),
        Match::Unknown => gauge_or_absolute(&unit).ok_or_else(|| unknown_unit(field, &r))?,
    };
    let mut value = r.value * factor;
    if gauge {
        value += units::ATM;
        if value <= 0.0 {
            return Err(format!("pressure: {n} {} is below a perfect vacuum, which is -14.6959 psig or -1.01325 barg.", r.unit));
        }
        notes.push(format!("pressure: {n} {} was read as gauge pressure, so 1 atm of air pressure was added: {} kPa absolute. If the air pressure is different, add it yourself and enter the absolute pressure.", r.unit, number(value)));
    } else if r.value < 0.0 {
        return Err("pressure cannot be negative: this field is the absolute pressure. For a gauge reading below air pressure write the unit as psig or barg.".into());
    } else if unit.eq_ignore_ascii_case("psi") {
        notes.push(format!("pressure: {n} psi was read as absolute pressure. If it was read from a gauge, such as on a tire or a tank, write {n} psig."));
    } else if unit == "mPa" {
        notes.push(format!("pressure: {n} mPa was read as millipascal. For megapascal write {n} MPa."));
    }
    Ok(Some(Value { value: in_range(value, field)?, typed: r.typed(factor).or_else(|| gauge.then(|| format!("{n} {}", r.unit))) }))
}

/// In L.
pub fn volume(input: &str, notes: &mut Vec<String>) -> Result<Option<Value>, String> {
    let field = &VOLUME;
    let Some(text) = given(input, field.name)? else { return Ok(None) };
    let r = read(text, field, notes)?;
    let unit = tidy(&r.unit);
    let n = &r.digits;
    let lower = unit.to_lowercase();
    match lower.as_str() {
        "" => return Err(no_unit(field, n, &["L", "mL", "m3"])),
        "gal" | "gallon" | "gallons" => return Err(format!("volume: a gallon is 3.785 L in the US and 4.546 L in the UK. Write {n} US gal or {n} UK gal.")),
        "scf" | "scm" | "sl" | "ncm" | "sm3" => return Err(standard_volume(&r)),
        _ if unit == "Nm3" || unit == "NL" => return Err(standard_volume(&r)),
        _ => {}
    }
    let factor = match find(units::VOLUME, &unit) {
        Match::Found(f) => f,
        Match::Unclear(options) => return Err(unclear(field, &r, &options)),
        Match::Unknown => return Err(unknown_unit(field, &r)),
    };
    Ok(Some(Value { value: in_range(r.value * factor, field)?, typed: r.typed(factor) }))
}

fn standard_volume(r: &Reading) -> String {
    format!("volume: \"{}\" is a volume at standard conditions, so it is an amount of gas. This field needs the volume at your pressure and temperature, in L, m3 or ft3.", shorten(&r.unit))
}

/// `molar_mass_given` matters for a number without a unit.
pub fn amount(input: &str, molar_mass_given: bool, notes: &mut Vec<String>) -> Result<Option<Gas>, String> {
    let field = &AMOUNT;
    let Some(text) = given(input, field.name)? else { return Ok(None) };
    let r = read(text, field, notes)?;
    let unit = tidy(&r.unit);
    let n = &r.digits;
    match unit.as_str() {
        "" if molar_mass_given => return Err(format!("amount: {n} has no unit and could be moles or grams. Write {n} mol or {n} g.")),
        "" => {
            notes.push(format!("amount: {n} has no unit and was read as {n} mol. For a mass write {n} g, and enter the molar mass."));
            return Ok(Some(Gas::Moles(Value { value: in_range(r.value, field)?, typed: None })));
        }
        "atoms" | "atom" => return Err(format!("amount: the gas law counts molecules, and a molecule can have several atoms, such as 2 in O2. Write {n} molecules, after dividing by the atoms per molecule.")),
        "M" => return Err(format!("amount: M is a concentration, mol per liter. For moles write {n} mol.")),
        "Mg" => return Err(format!("amount: the unit \"Mg\" is unclear. Write {n} mg for milligrams or {n} t for metric tons.")),
        _ => {}
    }
    if let Match::Found(f) = find(units::AMOUNT, &unit) {
        return Ok(Some(Gas::Moles(Value { value: in_range(r.value * f, field)?, typed: r.typed(f) })));
    }
    match (find(units::MASS, &unit), find(units::AMOUNT, &unit)) {
        (Match::Found(f), _) => Ok(Some(Gas::Grams(Value { value: in_range(r.value * f, field)?, typed: r.typed(f) }))),
        (Match::Unclear(options), _) | (_, Match::Unclear(options)) => Err(unclear(field, &r, &options)),
        _ => {
            // "2 mol O2", "5 g of air"
            if let Some((first, rest)) = r.unit.split_once(char::is_whitespace) {
                let first_unit = tidy(first);
                let is_unit = |u: Units| matches!(find(u, &first_unit), Match::Found(_));
                if is_unit(units::AMOUNT) || is_unit(units::MASS) {
                    let gas = rest.trim().strip_prefix("of ").unwrap_or(rest).trim();
                    return Err(format!("amount: enter only {n} {first} here, and the gas in molar_mass: {}.", shorten(gas)));
                }
            }
            Err(unknown_unit(field, &r))
        }
    }
}

/// In K.
pub fn temperature(input: &str, notes: &mut Vec<String>) -> Result<Option<Value>, String> {
    let field = &TEMPERATURE;
    let Some(text) = given(input, field.name)? else { return Ok(None) };
    let r = read(text, field, notes)?;
    let n = &r.digits;
    if r.unit.is_empty() || matches!(r.unit.as_str(), "°" | "º" | "˚" | "deg" | "degree" | "degrees") {
        return Err(no_unit(field, n, &["°C", "K", "°F"]));
    }
    let scale = units::scale(&r.unit).ok_or_else(|| unknown_unit(field, &r))?;
    let value = match scale {
        Scale::Kelvin => r.value,
        Scale::Millikelvin => r.value / 1e3,
        Scale::Celsius => r.value + 273.15,
        Scale::Fahrenheit => (r.value + 459.67) / 1.8,
        Scale::Rankine => r.value / 1.8,
    };
    if value < 0.0 {
        let celsius = if scale == Scale::Kelvin { format!(" For degrees Celsius write {n} °C.") } else { String::new() };
        return Err(format!("temperature: {n} {} is below absolute zero (0 K, -273.15 °C, -459.67 °F).{celsius}", r.unit));
    }
    if value == 0.0 {
        return Err("temperature: this is absolute zero, where the gas law does not work. Enter a temperature above 0 K. If you mean 0 °C, write 0 °C.".into());
    }
    let typed = r.typed(if scale == Scale::Kelvin { 1.0 } else { 0.0 });
    Ok(Some(Value { value: in_range(value, field)?, typed }))
}

pub fn molar_mass(input: &str, notes: &mut Vec<String>) -> Result<Option<MolarMass>, String> {
    let field = &MOLAR_MASS;
    let Some(text) = given(input, field.name)? else { return Ok(None) };
    if !text.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '+' | '-' | '\u{2212}' | '\u{2013}')) {
        return gas(text).map(Some);
    }
    let r = read(text, field, notes)?;
    let unit = tidy(&r.unit);
    let factor = match find(units::MOLAR_MASS, &unit) {
        _ if unit.is_empty() => 1.0,
        Match::Found(f) => f,
        _ if gas(&r.unit).is_ok() => return Err(format!("molar_mass: \"{}\" has a number before the formula. Enter only one molecule, {}, and the number of moles in amount.", shorten(text), shorten(&r.unit))),
        _ => return Err(unknown_unit(field, &r) + " Or enter a formula such as CO2."),
    };
    let value = in_range(r.value * factor, field)?;
    if value < 1.0 {
        return Err(format!("molar_mass: {} g/mol is less than a hydrogen atom has. Enter it in g/mol, such as 44.01, or write the unit, such as 0.04401 kg/mol.", number(value)));
    }
    Ok(Some(MolarMass { value, formula: None }))
}

/// The molar mass of "CO2", "oxygen" or "air".
fn gas(text: &str) -> Result<MolarMass, String> {
    let lower = text.to_lowercase();
    if lower == "air" || lower == "dry air" {
        return Ok(MolarMass { value: AIR, formula: Some("dry air".into()) });
    }
    let formula = NAMES.iter().find(|(name, _)| *name == lower).map_or(text, |(_, f)| *f);
    match formula {
        "H" | "N" | "O" | "F" | "Cl" => return Err(format!("molar_mass: {formula} is a single atom, but this gas consists of molecules with two atoms. Write {formula}2. If you do mean single atoms, enter their molar mass in g/mol.")),
        "Co" => return Err("molar_mass: Co is cobalt, which is not a gas. Write CO for carbon monoxide or CO2 for carbon dioxide.".into()),
        "Hf" => return Err("molar_mass: Hf is hafnium, which is not a gas. Write HF for hydrogen fluoride.".into()),
        "N20" => return Err("molar_mass: N20 has a zero, so it would be 20 nitrogen atoms. Write N2O, with the letter O, for nitrous oxide.".into()),
        _ => {}
    }
    // "co2" or "HE"
    if let Some((name, right)) = NAMES.iter().find(|(_, f)| *f != formula && f.to_lowercase() == formula.to_lowercase()) {
        return Err(format!("molar_mass: \"{}\" does not have the capitals of a formula. Write {right} for {name}.", shorten(text)));
    }
    if formula.contains(char::is_whitespace) {
        return Err(format!("molar_mass: \"{}\" is not a formula or a gas name that this tool knows. Enter the molar mass in g/mol, such as 44.01, or a formula without spaces, such as CO2. For a mixture enter its average molar mass.", shorten(text)));
    }
    // The molarity tool has the formula parser. 1 mol/L and 1 L only complete its input.
    let solution = formulas::calculate(&formulas::Input { molarity: "1 M", mass: "solve", volume: "1 L", molar_mass: formula })
        .map_err(|e| e.replace("such as Tris or EDTA are not known", "are not known, except for common gases such as oxygen or air").replace("58.44", "44.01").replace("NaCl", "CO2"))?;
    let value = solution.molar_mass.ok_or("molar_mass: enter the molar mass in g/mol.")?;
    Ok(MolarMass { value, formula: solution.formula })
}
