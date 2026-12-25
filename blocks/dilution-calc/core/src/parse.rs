//! Reads the fields. Text with two plausible readings is an error, or is read the
//! usual way with a note.
use crate::show::number;

/// Per field.
pub const MAX_CHARS: usize = 100;
/// Limits of every number, in the unit that was typed.
pub const MIN_VALUE: f64 = 1e-15;
pub const MAX_VALUE: f64 = 1e15;

/// Names of a unit and its power of ten.
type Units = &'static [(&'static str, i32)];

const MOLAR: Units = &[
    ("M", 0), ("mM", -3), ("µM", -6), ("nM", -9), ("pM", -12), ("fM", -15),
    ("molar", 0), ("millimolar", -3), ("micromolar", -6), ("nanomolar", -9), ("picomolar", -12), ("femtomolar", -15),
];
const NORMAL: Units = &[("N", 0), ("mN", -3), ("µN", -6), ("normal", 0)];
const AMOUNT: Units = &[("mol", 0), ("mmol", -3), ("µmol", -6), ("nmol", -9), ("pmol", -12), ("fmol", -15), ("kmol", 3)];
pub const MASS: Units = &[("g", 0), ("mg", -3), ("µg", -6), ("mcg", -6), ("ng", -9), ("pg", -12), ("kg", 3)];
const ACTIVITY: Units = &[("U", 0), ("mU", -3), ("kU", 3), ("unit", 0), ("units", 0)];
const CELLS: Units = &[("cells", 0), ("cell", 0)];
const COLONIES: Units = &[("CFU", 0), ("cfu", 0)];
const VOLUME: Units = &[
    ("L", 0), ("mL", -3), ("µL", -6), ("nL", -9), ("dL", -1), ("cL", -2),
    ("l", 0), ("ml", -3), ("µl", -6), ("nl", -9), ("dl", -1), ("cl", -2),
    ("m3", 3), ("dm3", 0), ("cm3", -3), ("cc", -3), ("mm3", -6),
    ("liter", 0), ("liters", 0), ("litre", 0), ("litres", 0), ("Liter", 0), ("Liters", 0), ("Litre", 0), ("Litres", 0),
    ("milliliter", -3), ("milliliters", -3), ("millilitre", -3), ("millilitres", -3),
    ("microliter", -6), ("microliters", -6), ("microlitre", -6), ("microlitres", -6),
];
/// Usual spellings, to suggest for wrong capitals.
const USUAL: &[&str] = &[
    "M", "mM", "µM", "nM", "pM", "mol/L", "mmol/L", "µmol/L", "g/L", "mg/L", "µg/L", "mg/mL", "µg/mL", "ng/mL", "µg/µL", "ng/µL", "mg/dL",
    "U/mL", "U/µL", "cells/mL", "CFU/mL", "L", "mL", "µL", "nL", "dL", "cL",
];

/// What a concentration measures. Only the same kinds can be compared.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// No unit.
    Plain,
    Molar,
    Normal,
    /// Mass per volume, with % (w/v) and ppm. The base is g/L.
    Mass,
    /// % without w/v or v/v.
    Percent,
    VolumePercent,
    /// 10x
    Fold,
    Activity,
    Cells,
    Colonies,
}

/// A number with its unit, as typed.
#[derive(Clone, Debug)]
pub struct Quantity {
    /// "5.25" and -3 for 5.25e-3, so that units change only the exponent.
    mantissa: String,
    exponent: i32,
    /// Of the unit, to mol/L, g/L or L.
    unit_exponent: i32,
    pub label: String,
}

impl Quantity {
    /// In the typed unit times 10^-shift.
    fn scaled(&self, shift: i32) -> f64 {
        format!("{}e{}", self.mantissa, self.exponent + shift).parse().unwrap_or(0.0)
    }
    /// In the unit that was typed.
    pub fn typed(&self) -> f64 {
        self.scaled(0)
    }
    pub fn base(&self) -> f64 {
        self.scaled(self.unit_exponent)
    }
    pub fn text(&self) -> String {
        with_unit(self.typed(), &self.label)
    }
}

/// "5.25%", "10x", "5 mM"
pub fn with_unit(value: f64, label: &str) -> String {
    let space = if label.is_empty() || label.starts_with('%') || label == "x" { "" } else { " " };
    format!("{}{space}{label}", number(value))
}

#[derive(Clone, Debug)]
pub struct Concentration {
    pub q: Quantity,
    pub kind: Kind,
}

impl Concentration {
    pub fn is_parts(&self) -> bool {
        self.q.label.starts_with("pp")
    }
}

/// The final concentration can be a part of the stock instead.
pub enum Target {
    Concentration(Concentration),
    /// How many times the stock is diluted.
    Factor(f64),
}

fn exponent_of(units: Units, unit: &str) -> Option<i32> {
    units.iter().find(|(name, _)| *name == unit).map(|(_, e)| *e)
}

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// Superscripts as ordinary digits.
fn plain_digit(c: char) -> char {
    match c {
        '\u{2070}' | '\u{2074}'..='\u{2079}' => char::from_digit(c as u32 - 0x2070, 10).unwrap_or(c),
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

/// One spelling for each unit: "mol·L⁻¹" is "molL-1", "um" is "µm", "mg per ml" is "mg/ml".
fn tidy_unit(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_whitespace() && !matches!(c, '·' | '\u{22c5}')).map(plain_digit).collect();
    let s = s.replace('\u{3bc}', "µ").replace('^', "");
    let s = if s.starts_with("percent") { s.replacen("percent", "%", 1) } else { s.replace("per", "/") };
    // u for micro, but not in units/mL.
    let starts_micro = |s: &str| ["M", "mol", "g", "L", "l", "m", "N"].iter().any(|u| s.starts_with(u));
    let s = match s.strip_prefix('u') {
        Some(rest) if starts_micro(rest) => format!("µ{rest}"),
        _ => s,
    };
    s.replace("/uL", "/µL").replace("/ul", "/µL")
}

/// mL for ml
fn capital_l(volume: &str) -> String {
    match volume.strip_suffix('l') {
        Some(prefix) if prefix.chars().count() <= 1 => format!("{prefix}L"),
        _ => volume.to_string(),
    }
}

/// "mg/mL", "mmol/mL", "mol L-1" or "mol dm-3": the exponent to base units per liter,
/// and the unit written with a slash.
fn per_volume(unit: &str, tops: Units) -> Option<(i32, String)> {
    tops.iter().find_map(|(name, e)| {
        let rest = unit.strip_prefix(name)?;
        let volume = if let Some(v) = rest.strip_prefix('/').or_else(|| rest.strip_suffix("-1")) {
            v.to_string()
        } else {
            format!("{}3", rest.strip_suffix("-3")?)
        };
        let top = if *name == "mcg" { "µg" } else { name };
        Some((e - exponent_of(VOLUME, &volume)?, format!("{top}/{}", capital_l(&volume))))
    })
}

pub struct Field {
    pub name: &'static str,
    example: &'static str,
}

pub const STOCK_CONCENTRATION: Field = Field { name: "stock_concentration", example: "5 M or 10 mg/mL" };
pub const FINAL_CONCENTRATION: Field = Field { name: "final_concentration", example: "0.1 M or 1:10" };
pub const STOCK_VOLUME: Field = Field { name: "stock_volume", example: "10 mL or 50 uL" };
pub const FINAL_VOLUME: Field = Field { name: "final_volume", example: "500 mL or 2 L" };

pub fn is_unknown(text: &str) -> bool {
    let text = text.trim();
    text.is_empty() || text == "?" || text.eq_ignore_ascii_case("solve")
}

fn check_length(name: &str, text: &str) -> Result<(), String> {
    match text.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{name} is too long. Enter one value, at most {MAX_CHARS} characters.")),
        None => Ok(()),
    }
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

/// "1,234,567": groups of three. The text is ASCII.
fn is_grouped(s: &str, mark: char) -> bool {
    let mut parts = s.split(mark);
    let first = parts.next().unwrap_or("");
    (1..=3).contains(&first.len()) && !first.starts_with('0') && parts.all(|p| p.len() == 3)
}

/// "1.5", "1,234.5" or "12,5" with a dot as decimal mark.
fn decimal(typed: &str, name: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let (dots, commas) = (typed.matches('.').count(), typed.matches(',').count());
    if commas == 0 && dots <= 1 {
        return Ok(typed.to_string());
    }
    let bad = || format!("{name}: \"{}\" is not a number. Write it with a dot for decimals and without separators, such as 1234.5.", shorten(typed));
    let note = |value: &str| format!("{name}: {typed} was read as {value}.");
    if dots == 0 && commas == 1 {
        let (whole, fraction) = typed.split_once(',').ok_or_else(bad)?;
        if is_grouped(typed, ',') {
            return Err(format!("{name}: {typed} could be {whole}{fraction} or {whole}.{fraction}. Write {whole}{fraction} or {whole}.{fraction}."));
        }
        if whole.is_empty() || fraction.is_empty() {
            return Err(bad());
        }
        let value = format!("{whole}.{fraction}");
        notes.push(note(&value));
        return Ok(value);
    }
    if dots == 0 && is_grouped(typed, ',') {
        return Ok(typed.replace(',', ""));
    }
    if dots == 1 && typed.rfind('.') > typed.rfind(',') {
        let (whole, fraction) = typed.split_once('.').ok_or_else(bad)?;
        if is_grouped(whole, ',') {
            return Ok(format!("{}.{fraction}", whole.replace(',', "")));
        }
    } else if commas == 1 {
        let (whole, fraction) = typed.split_once(',').ok_or_else(bad)?;
        if is_grouped(whole, '.') && !fraction.contains('.') && !fraction.is_empty() {
            let value = format!("{}.{fraction}", whole.replace('.', ""));
            notes.push(note(&value));
            return Ok(value);
        }
    }
    Err(bad())
}

/// The number at the start of the field, and the unit after it as typed.
fn read(text: &str, field: &Field, notes: &mut Vec<String>) -> Result<(Quantity, String), String> {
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
    let (exp, rest) = if typed == "10" && (rest.starts_with('^') || is_raised(rest)) {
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
    if unit.starts_with(['/', ':', '-', '\u{2013}', '+', '*', '±']) {
        let dilution = if name == FINAL_CONCENTRATION.name { " A dilution is written without a unit, such as 1:10 or 1+9." } else { "" };
        return Err(format!("{name}: \"{shown}\" is not one number. Enter a single decimal number, such as 0.5, without fractions, ranges or calculations.{dilution}"));
    }
    if !mantissa.contains(|c: char| ('1'..='9').contains(&c)) {
        return Err(format!("{name} is 0. Enter a value above 0, or leave the field empty to calculate it."));
    }
    let q = Quantity { mantissa, exponent: exp.parse().unwrap_or(9999), unit_exponent: 0, label: String::new() };
    check_range(q.typed(), name)?;
    Ok((q, unit.to_string()))
}

fn check_range(value: f64, name: &str) -> Result<(), String> {
    if (MIN_VALUE..=MAX_VALUE).contains(&value) {
        Ok(())
    } else {
        Err(format!("{name} is out of range. Numbers from {MIN_VALUE:e} to {MAX_VALUE:e} are possible."))
    }
}

/// Why a unit does not fit the field.
fn unit_error(typed: &str, unit: &str, name: &str, wants_volume: bool, list: &str) -> String {
    let shown = shorten(typed);
    let lower = unit.to_lowercase();
    // UM is µM.
    let micro = lower.strip_prefix('u').map(|rest| format!("µ{rest}")).unwrap_or_default();
    let usual = USUAL.iter().filter(|u| exponent_of(VOLUME, u).is_some() == wants_volume).find(|u| {
        let u = u.to_lowercase();
        u == lower || u == micro
    });
    if let Some(right) = usual {
        return format!("{name}: the unit \"{shown}\" is unclear. Capital letters matter in units: m is milli, M is mega or molar. If you mean {right}, write {right}.");
    }
    let hint = if exponent_of(VOLUME, unit).is_some() {
        " That is a volume."
    } else if exponent_of(MASS, unit).is_some() || exponent_of(AMOUNT, unit).is_some() {
        " That is a mass or an amount, and this tool dilutes a solution that already exists."
    } else if concentration_unit(unit).is_some() {
        " That is a concentration."
    } else {
        ""
    };
    format!("{name}: \"{shown}\" is not a unit for this field.{hint} Use {list}.")
}

/// Kind, exponent and label of a tidy unit.
fn concentration_unit(unit: &str) -> Option<(Kind, i32, String)> {
    let percent: String = unit.to_lowercase().chars().filter(|c| !matches!(c, '(' | ')')).collect();
    match percent.as_str() {
        "" => return Some((Kind::Plain, 0, String::new())),
        "x" | "×" => return Some((Kind::Fold, 0, "x".into())),
        "%" => return Some((Kind::Percent, 0, "%".into())),
        // 1 g in 100 mL is 10 g/L.
        "%w/v" | "w/v%" | "%m/v" | "%wt/vol" => return Some((Kind::Mass, 1, "% (w/v)".into())),
        "%v/v" | "v/v%" | "%vol" | "vol%" | "%abv" => return Some((Kind::VolumePercent, 0, "% (v/v)".into())),
        "ppm" => return Some((Kind::Mass, -3, "ppm".into())),
        "ppb" => return Some((Kind::Mass, -6, "ppb".into())),
        _ => {}
    }
    if let Some(e) = exponent_of(MOLAR, unit) {
        return Some((Kind::Molar, e, unit.into()));
    }
    if let Some(e) = exponent_of(NORMAL, unit) {
        return Some((Kind::Normal, e, unit.into()));
    }
    [(Kind::Molar, AMOUNT), (Kind::Mass, MASS), (Kind::Activity, ACTIVITY), (Kind::Cells, CELLS), (Kind::Colonies, COLONIES)]
        .into_iter()
        .find_map(|(kind, tops)| per_volume(unit, tops).map(|(e, label)| (kind, e, label)))
}

const CONCENTRATION_UNITS: &str = "M, mM, µM (or uM), nM, mol/L, N, g/L, mg/mL, µg/mL, %, % (w/v), % (v/v), ppm, ppb, x (as in 10x), U/mL, cells/mL or CFU/mL";

fn read_concentration(text: &str, field: &Field, notes: &mut Vec<String>) -> Result<Concentration, String> {
    let name = field.name;
    let (mut q, typed_unit) = read(text, field, notes)?;
    let unit = tidy_unit(&typed_unit);
    let n = number(q.typed());
    let lower: String = unit.to_lowercase().chars().filter(|c| !matches!(c, '(' | ')')).collect();
    if unit == "m" || unit == "molal" || unit.starts_with("mol/kg") || unit.starts_with("mmol/kg") {
        return Err(format!("{name}: \"{}\" is or could be a molality (mol per kg of solvent), and C1V1 = C2V2 does not hold for that. For mol per liter write {n} M.", shorten(text)));
    }
    if ["%w/w", "w/w%", "%m/m", "%wt", "wt%", "%wt/wt", "%byweight", "%bymass"].contains(&lower.as_str()) {
        return Err(format!("{name}: % by mass (w/w) cannot be used with volumes, because it depends on the density of both solutions. Convert it to M or g/L first: g/L = % × 10 × density in g/mL. Bottles of concentrated acid often print the molarity too."));
    }
    if lower == "ppt" {
        return Err(format!("{name}: ppt could be parts per thousand or parts per trillion. Write {n} g/L for the first or {n} ng/L for the second."));
    }
    if lower.starts_with("iu/") {
        return Err(format!("{name}: IU (international units) are used mostly for medicines, and this tool is not for doses. For the activity of an enzyme write {n} U/mL."));
    }
    let Some((kind, unit_exponent, label)) = concentration_unit(&unit) else {
        // "M HCl"
        let first = typed_unit.split_whitespace().next().unwrap_or("");
        if first.len() < typed_unit.len() && concentration_unit(&tidy_unit(first)).is_some() {
            return Err(format!("{name}: \"{}\" has text after the unit. Leave out the name of the substance and write {}.", shorten(text), with_unit(q.typed(), first)));
        }
        return Err(unit_error(&typed_unit, &unit, name, false, CONCENTRATION_UNITS));
    };
    (q.unit_exponent, q.label) = (unit_exponent, label);
    let c = Concentration { q, kind };
    if matches!(kind, Kind::Percent | Kind::VolumePercent) && c.q.typed() > 100.0 {
        return Err(format!("{name}: {} is more than 100%. Check the number, or write % (w/v) if you mean grams per 100 mL.", c.q.text()));
    }
    if c.is_parts() && c.q.base() > 1000.0 {
        return Err(format!("{name}: {} is more than the whole solution. Check the number.", c.q.text()));
    }
    Ok(c)
}

pub fn stock_concentration(input: &str, notes: &mut Vec<String>) -> Result<Option<Concentration>, String> {
    let field = &STOCK_CONCENTRATION;
    check_length(field.name, input)?;
    let text = input.trim();
    if is_unknown(text) {
        return Ok(None);
    }
    if ratio(text, field.name).is_some() {
        return Err(format!("{}: \"{}\" is a dilution. Enter it as final_concentration.", field.name, shorten(text)));
    }
    read_concentration(text, field, notes).map(Some)
}

pub fn target(input: &str, notes: &mut Vec<String>) -> Result<Option<Target>, String> {
    let field = &FINAL_CONCENTRATION;
    check_length(field.name, input)?;
    let text = input.trim();
    if is_unknown(text) {
        return Ok(None);
    }
    if let Some(r) = ratio(text, field.name) {
        let r = r?;
        notes.extend(r.note);
        return Ok(Some(Target::Factor(r.factor)));
    }
    read_concentration(text, field, notes).map(|c| Some(Target::Concentration(c)))
}

struct Ratio {
    factor: f64,
    note: Option<String>,
}

/// "10", "1,000", "2.5" or "1e6", without a unit.
fn part(s: &str) -> Option<f64> {
    let s = s.trim();
    let (digits, exponent) = s.split_once(['e', 'E']).unwrap_or((s, "0"));
    let all = |s: &str, marks: &[char]| s.contains(|c: char| c.is_ascii_digit()) && s.chars().all(|c| c.is_ascii_digit() || marks.contains(&c));
    if !all(digits, &['.', ',']) || !all(exponent, &[]) {
        return None;
    }
    let (whole, _) = digits.split_once('.').unwrap_or((digits, ""));
    // The note shows how 1,000 was read; 1 part in 1.000 would be no dilution.
    let digits = if whole.contains(',') && is_grouped(whole, ',') {
        digits.replace(',', "")
    } else {
        digits.replace(',', ".")
    };
    format!("{digits}e{exponent}").parse().ok()
}

/// "1:10", "1/10", "1 in 10", "1+9" or "10-fold". None if it is something else.
fn ratio(text: &str, name: &str) -> Option<Result<Ratio, String>> {
    let lower = text.to_lowercase().replace('\u{2236}', ":");
    let short = lower.strip_suffix("dilution").unwrap_or(&lower).trim();
    let shown = shorten(short);
    let checked = |values: &[f64]| -> Result<(), String> {
        if values.contains(&0.0) {
            return Err(format!("{name}: \"{shown}\" has a part that is 0. Write the parts of stock and the parts in total, such as 1:10."));
        }
        values.iter().try_for_each(|v| check_range(*v, name))
    };
    if let Some(n) = short.strip_suffix("fold") {
        let factor = part(n.trim_end().trim_end_matches('-'))?;
        return Some(checked(&[factor]).and_then(|()| {
            if factor < 1.0 {
                return Err(format!("{name}: a {shown} dilution would be stronger than the stock. Write the factor as a number above 1, such as 10-fold."));
            }
            Ok(Ratio { factor, note: None })
        }));
    }
    let (mark, a, b) = [":", "/", "+", " in ", " to "].into_iter().find_map(|mark| {
        let (a, b) = short.split_once(mark)?;
        Some((mark, part(a)?, part(b)?))
    })?;
    Some(checked(&[a, b]).and_then(|()| {
        let (x, y) = (number(a), number(b));
        if mark == "+" {
            return Ok(Ratio { factor: (a + b) / a, note: None });
        }
        let colon = mark == ":" || mark == " to ";
        if colon && a == b {
            return Err(format!("{name}: {shown} could mean equal parts of stock and solvent, or no dilution. For equal parts write {x}+{y}."));
        }
        if a > b {
            return Err(format!("{name}: {shown} has more stock than total. Write the stock first, such as {y}:{x}. For {x} parts of stock plus {y} parts of solvent write {x}+{y}."));
        }
        let parts = if x == "1" { "part" } else { "parts" };
        let note = format!(
            "{shown} was read as {x} {} of stock in {y} parts in total ({x} + {}), as usual in laboratories. Product labels often mean {x} {} of stock plus {y} parts of solvent: for that write {x}+{y}.",
            parts, number(b - a), parts
        );
        Ok(Ratio { factor: b / a, note: (a < b).then_some(note) })
    }))
}

/// Volume in L, or without a unit.
pub fn volume(input: &str, field: &Field, notes: &mut Vec<String>) -> Result<Option<Quantity>, String> {
    let name = field.name;
    check_length(name, input)?;
    let text = input.trim();
    if is_unknown(text) {
        return Ok(None);
    }
    if text.starts_with('+') {
        return Err(format!("{name}: \"{}\" with a plus sign could be an amount that is added. Enter the {} without the sign.", shorten(text), if name == FINAL_VOLUME.name { "total volume after dilution, stock plus solvent," } else { "volume of the stock" }));
    }
    let (mut q, typed_unit) = read(text, field, notes)?;
    let unit = tidy_unit(&typed_unit);
    if unit.is_empty() {
        return Ok(Some(q));
    }
    let bare = unit.to_lowercase().replace('.', "");
    if ["gal", "gallon", "gallons", "oz", "floz", "ounce", "ounces", "fluidounces", "pint", "pints", "pt", "qt", "quart", "quarts", "cup", "cups", "tbsp", "tsp"].contains(&bare.as_str()) {
        return Err(format!("{name}: \"{}\" has different sizes in different countries. Convert it to mL (a US gallon is 3785.41 mL, a UK gallon 4546.09 mL), or enter only the number: the result is then in the same unit.", shorten(&typed_unit)));
    }
    let Some(e) = exponent_of(VOLUME, &unit) else {
        return Err(unit_error(&typed_unit, &unit, name, true, "L, mL, µL (or uL), nL, dL, cL, m3, dm3 or cm3"));
    };
    q.unit_exponent = e;
    q.label = capital_l(&unit);
    Ok(Some(q))
}

/// Both concentrations in the same unit, or why they cannot be compared.
pub fn comparable(stock: &Concentration, target: &Concentration, notes: &mut Vec<String>) -> Result<(f64, f64), String> {
    use Kind::*;
    // 1 g in 100 mL is 10 g/L.
    let grams = |c: &Concentration| if c.kind == Percent { c.q.scaled(1) } else { c.q.base() };
    let pair = Ok((stock.q.base(), target.q.base()));
    let either = |k: Kind| [stock, target].into_iter().find(|c| c.kind == k);
    let (s, t) = (stock.q.text(), target.q.text());
    let part = if target.kind == Percent { " If you mean a part of the stock, write a dilution such as 1/2." } else { "" };
    match (stock.kind, target.kind) {
        (Mass, Mass) => {
            if stock.is_parts() != target.is_parts() {
                notes.push(PPM_NOTE.into());
            }
            pair
        }
        (a, b) if a == b => {
            if a == Plain {
                notes.push("The concentrations have no unit. They were read as numbers in the same unit.".into());
            }
            pair
        }
        (Percent, Mass) | (Mass, Percent) => {
            if let Some(p) = either(Percent) {
                notes.push(format!("{} was read as grams per 100 mL (w/v), which is {} g/L.", p.q.text(), number(grams(p))));
            }
            if stock.is_parts() || target.is_parts() {
                notes.push(PPM_NOTE.into());
            }
            Ok((grams(stock), grams(target)))
        }
        (Percent, VolumePercent) | (VolumePercent, Percent) => {
            if let Some(p) = either(Percent) {
                notes.push(format!("{} was read as {} (v/v), like the other concentration.", p.q.text(), p.q.text()));
            }
            pair
        }
        (Plain, _) | (_, Plain) => {
            let (field, number_text, other, unit) = if stock.kind == Plain { ("stock_concentration", s, "final", &target.q.label) } else { ("final_concentration", t, "stock", &stock.q.label) };
            let value = if stock.kind == Plain { 1.0 } else { target.q.typed() };
            let part = if value < 1.0 { format!(" For a part of the stock write a dilution, such as 1/{}.", number(1.0 / value)) } else { String::new() };
            let sample = with_unit(if stock.kind == Plain { stock.q.typed() } else { value }, unit);
            Err(format!("{field}: {number_text} has no unit, but the {other} concentration has one. Write the unit, such as {sample}.{part}"))
        }
        (Molar, Mass | Percent) | (Mass | Percent, Molar) => Err(format!(
            "{s} and {t} cannot be compared without the molar mass of the substance. Convert one of them: mol/L = g/L ÷ molar mass in g/mol (1 mg/mL is 1 g/L, 1% (w/v) is 10 g/L).{part}"
        )),
        (Molar, Normal) | (Normal, Molar) => Err(format!("{s} and {t} cannot be compared directly. Normality = molarity × equivalents per mole, which is 1 for HCl and 2 for H2SO4 as an acid. Enter both in M or both in N.")),
        (_, Fold) => Err(format!("The final concentration {t} means {} times the working strength, but the stock concentration is {s}. For a dilution by a factor of {} write 1/{}.", number(target.q.typed()), number(target.q.typed()), number(target.q.typed()))),
        _ => Err(format!("The stock concentration {s} and the final concentration {t} measure different things. Enter both in the same kind of unit.{part}")),
    }
}

const PPM_NOTE: &str = "1 ppm was read as 1 mg/L, as usual for dilute solutions in water.";
