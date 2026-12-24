//! Reads the fields. Text with two plausible readings is an error that names both, or is
//! read the usual way with a note.
use crate::Mode;

/// Per field.
pub const MAX_CHARS: usize = 100;
/// pH and pOH.
pub const MIN_PH: f64 = -1.5;
pub const MAX_PH: f64 = 15.5;
/// [H+] and [OH-] in M: the same range as for pH.
pub const MIN_ION: f64 = 3.2e-16;
pub const MAX_ION: f64 = 31.0;
/// Concentration of an acid or base in M. Few liquids contain more than 30 mol/L.
pub const MIN_CONC: f64 = 1e-15;
pub const MAX_CONC: f64 = 30.0;
/// Ka and Kb.
pub const MIN_K: f64 = 1e-20;
pub const MAX_K: f64 = 1.0;
pub const KW: f64 = 1e-14;

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// Raised digits and long minus signs as ordinary characters.
fn plain(c: char) -> char {
    match c {
        '⁰' => '0',
        '¹' => '1',
        '²' => '2',
        '³' => '3',
        '⁴'..='⁹' => char::from_digit(c as u32 - '⁰' as u32, 10).unwrap_or(c),
        '⁻' | '\u{2212}' | '\u{2013}' => '-',
        '⁺' => '+',
        _ => c,
    }
}

/// "1.5", "1,234.5" or "7,4" with a dot as decimal mark.
fn decimal(typed: &str, name: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let (dots, commas) = (typed.matches('.').count(), typed.matches(',').count());
    if commas == 0 && dots <= 1 {
        return Ok(typed.to_string());
    }
    let bad = || format!("{name}: \"{}\" is not a number. Write it with a dot for decimals and without separators, such as 0.025.", shorten(typed));
    let grouped = |s: &str| {
        let mut parts = s.split(',');
        let first = parts.next().unwrap_or("");
        (1..=3).contains(&first.len()) && !first.starts_with('0') && parts.all(|p| p.len() == 3)
    };
    match (dots, commas, typed.split_once(',')) {
        (0, 1, Some((whole, fraction))) => {
            if grouped(typed) {
                return Err(format!("{name}: {typed} could be {whole}{fraction} or {whole}.{fraction}. Write {whole}{fraction} or {whole}.{fraction}."));
            }
            if whole.is_empty() || fraction.is_empty() {
                return Err(bad());
            }
            notes.push(format!("{name}: {typed} was read as {whole}.{fraction}."));
            Ok(format!("{whole}.{fraction}"))
        }
        (0, _, _) if grouped(typed) => Ok(typed.replace(',', "")),
        (1, _, _) => match typed.split_once('.') {
            Some((whole, fraction)) if grouped(whole) && !fraction.contains(',') => Ok(format!("{}.{fraction}", whole.replace(',', ""))),
            _ => Err(bad()),
        },
        _ => Err(bad()),
    }
}

/// "-3 M" is "-3" and " M".
fn integer(text: &str) -> Option<(String, &str)> {
    let mut digits = String::new();
    let mut end = 0;
    for (i, c) in text.char_indices() {
        let p = plain(c);
        if !(p.is_ascii_digit() || digits.is_empty() && matches!(p, '-' | '+')) {
            break;
        }
        digits.push(p);
        end = i + c.len_utf8();
    }
    digits.ends_with(|c: char| c.is_ascii_digit()).then(|| (digits, &text[end..]))
}

/// The exponent in "e-3", "x 10^-3", "x 10⁻³" or "x 10-3" after a number, and what follows it.
fn exponent(rest: &str) -> Option<(String, &str)> {
    if let Some(r) = rest.strip_prefix(['e', 'E']) {
        return integer(r);
    }
    let r = rest.trim_start().strip_prefix(['x', 'X', '×', '*', '·'])?.trim_start().strip_prefix("10")?;
    match r.strip_prefix('^') {
        Some(r) => integer(r),
        // "x 10-3" lost its raised digits when it was copied. "x 103" could be anything.
        None if r.starts_with(|c| plain(c) != c || c == '-') => integer(r),
        None => None,
    }
}

struct Reading<'a> {
    value: f64,
    /// With an exponent, as concentrations and constants are written, but never a pH.
    scientific: bool,
    /// The number for messages, with a dot as decimal mark.
    digits: String,
    unit: &'a str,
}

fn read<'a>(name: &str, text: &'a str, example: &str, notes: &mut Vec<String>) -> Result<Reading<'a>, String> {
    let shown = shorten(text);
    let invalid = || format!("{name}: \"{shown}\" is not a value this field can use. Enter a number, such as {example}.");
    let several = || format!("{name}: \"{shown}\" is not one value. Enter a single number, such as {example}, without ranges, fractions or calculations. Write a power of ten as 1e-3.");
    let (negative, unsigned) = match text.chars().next() {
        Some(c) if plain(c) == '-' => (true, text[c.len_utf8()..].trim_start()),
        Some('+') => (false, text[1..].trim_start()),
        _ => (false, text),
    };
    let end = unsigned.find(|c: char| !c.is_ascii_digit() && c != '.' && c != ',').unwrap_or(unsigned.len());
    let (typed, rest) = unsigned.split_at(end);
    if !typed.contains(|c: char| c.is_ascii_digit()) {
        return Err(invalid());
    }
    let raised = rest.starts_with(|c| plain(c) != c && (plain(c).is_ascii_digit() || c == '⁻'));
    let (mantissa, exp, after) = if typed == "10" && (rest.starts_with('^') || raised) {
        let (exp, after) = integer(rest.strip_prefix('^').unwrap_or(rest)).ok_or_else(invalid)?;
        (String::from("1"), Some(exp), after)
    } else {
        let mantissa = decimal(typed, name, notes)?;
        match exponent(rest) {
            Some((exp, after)) => (mantissa, Some(exp), after),
            None => (mantissa, None, rest),
        }
    };
    let unit = after.trim();
    if unit.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(format!("{name}: \"{shown}\" has a space between digits. Enter one number without spaces, such as {example}."));
    }
    if unit.starts_with(|c| matches!(plain(c), 'x' | 'X' | '×' | '*' | '·')) && unit.contains("10") {
        return Err(format!("{name}: the power of ten in \"{shown}\" is not clear. Write it as 1.5e-3 or 1.5 x 10^-3."));
    }
    if unit.starts_with(|c| matches!(plain(c), '-' | '+' | '/' | '±' | '*' | '×' | '^')) {
        return Err(several());
    }
    let size: f64 = format!("{mantissa}e{}", exp.as_deref().unwrap_or("0")).parse().map_err(|_| invalid())?;
    // A tiny number that became 0 is out of range instead.
    let value = if size == 0.0 && mantissa.contains(|c: char| ('1'..='9').contains(&c)) { f64::MIN_POSITIVE } else { size };
    let digits = format!("{}{mantissa}{}", if negative { "-" } else { "" }, exp.as_ref().map_or(String::new(), |e| format!("e{e}")));
    Ok(Reading { value: if negative { 0.0 - value } else { value }, scientific: exp.is_some(), digits, unit })
}

/// "pH = 7.4" without the name, if the text starts with it in any case.
fn strip_name<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let head = text.get(..name.len())?;
    if !head.eq_ignore_ascii_case(name) {
        return None;
    }
    let rest = text[name.len()..].trim_start();
    Some(rest.strip_prefix(['=', ':']).unwrap_or(rest).trim_start())
}

fn trimmed<'a>(name: &str, text: &'a str) -> Result<&'a str, String> {
    let text = text.trim();
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name} is too long. Enter one value, at most {MAX_CHARS} characters."));
    }
    Ok(text)
}

/// The value for `Mode::Ph` and `Mode::Poh`.
pub fn ph(mode: Mode, input: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let (title, ion, other, other_mode) = match mode {
        Mode::Poh => ("pOH", "[OH-]", "pH", Mode::Ph),
        _ => ("pH", "[H+]", "pOH", Mode::Poh),
    };
    let ion_mode = if mode == Mode::Poh { Mode::Oh } else { Mode::H };
    let text = trimmed("value", input)?;
    if text.is_empty() {
        return Err(format!("value is empty. Enter the {title}, such as 7.4."));
    }
    if strip_name(text, other).is_some() {
        return Err(format!("value: \"{}\" is a {other}, but a {title} was chosen. {}.", shorten(text), other_mode.choose(true)));
    }
    let named = strip_name(text, title);
    let r = read("value", named.unwrap_or(text), "7.4", notes)?;
    let n = &r.digits;
    if !r.unit.is_empty() {
        return Err(format!("value: a {title} is a number without a unit, but \"{}\" follows it. For a concentration of ions {}, or choose the kind of acid or base.", shorten(r.unit), ion_mode.choose(false)));
    }
    if named.is_none() && (r.scientific || r.value != 0.0 && r.value.abs() < 0.1) {
        return Err(format!("value: {n} could be a {title} or a concentration. If it is {ion} in M, {}. If it is the {title}, write \"{title} {n}\".", ion_mode.choose(false)));
    }
    if !(MIN_PH..=MAX_PH).contains(&r.value) {
        return Err(format!("value: a {title} of {n} does not occur in water. Values from {MIN_PH} to {MAX_PH} are possible."));
    }
    Ok(r.value)
}

/// The factor to M.
fn unit_factor(r: &Reading, notes: &mut Vec<String>) -> Result<f64, String> {
    let n = &r.digits;
    let unit: String = r.unit.chars().filter(|c| !c.is_whitespace()).map(|c| if c == 'μ' || c == 'µ' { 'u' } else { c }).collect();
    let shown = shorten(r.unit);
    match unit.as_str() {
        "" => {
            if r.value >= 1.0 {
                notes.push(format!("value: {n} has no unit and was read as {n} M (mol/L). For millimolar write {n} mM."));
            }
            return Ok(1.0);
        }
        "M" => return Ok(1.0),
        "mM" => return Ok(1e-3),
        "uM" => return Ok(1e-6),
        "nM" => return Ok(1e-9),
        "pM" => return Ok(1e-12),
        "m" => return Err(format!("value: a small m is molality or milli, not molar. Write {n} M or {n} mM.")),
        "MM" | "mm" | "Mm" => return Err(format!("value: \"{shown}\" is not a concentration. M is molar and m is milli, so write {n} mM.")),
        "um" | "nm" | "pm" => return Err(format!("value: \"{shown}\" is a length. Write the M for molar as a capital letter.")),
        "N" => return Err(format!("value: N is normality. For acids and bases with one H+ or OH- per formula unit it is the same number in M. Otherwise divide {n} by the number of H+ or OH-, and enter M.")),
        _ => {}
    }
    let lower = unit.to_lowercase();
    let per_liter = ["/l", "/liter", "/litre", "/dm3", "/dm³", "/dm^3", "l-1", "l^-1", "l⁻¹", "dm-3", "dm^-3", "dm⁻³"];
    let factor = match per_liter.iter().find_map(|e| lower.strip_suffix(e)).map(|a| a.trim_end_matches(['·', '*', '.'])) {
        Some("mol" | "moles" | "mole") => Some(1.0),
        // "Mmol/L" would be megamoles.
        Some("mmol") if !unit.starts_with('M') => Some(1e-3),
        Some("umol") => Some(1e-6),
        Some("nmol") => Some(1e-9),
        Some("pmol") if !unit.starts_with('P') => Some(1e-12),
        _ => match lower.as_str() {
            "molar" => Some(1.0),
            "millimolar" => Some(1e-3),
            "micromolar" => Some(1e-6),
            "mol/m3" | "mol/m³" | "mol/m^3" => Some(1e-3),
            _ => None,
        },
    };
    let units = "Use M (mol/L), mM, µM or uM, nM or pM";
    if let Some(f) = factor {
        return Ok(f);
    }
    // "0.1 M HCl"
    if r.unit.split_whitespace().nth(1).is_some() && r.unit.starts_with(['M', 'm', 'µ', 'μ', 'u', 'n', 'p']) {
        return Err(format!("value: \"{shown}\" is more than a unit. Enter only the number and unit, such as {n} M, without the name or formula of the substance."));
    }
    if lower.contains(['%', 'g']) || lower.starts_with("pp") {
        return Err(format!("value: \"{shown}\" is a concentration by mass or percent. Divide the grams per liter by the molar mass in g/mol to get M, and enter that."));
    }
    if matches!(lower.as_str(), "mol" | "mmol" | "umol" | "moles") {
        return Err(format!("value: \"{shown}\" is an amount, not a concentration. Divide it by the volume in liters, and enter M."));
    }
    Err(format!("value: \"{shown}\" is not a unit for a concentration. {units}, or no unit for M."))
}

/// The value in M for the other modes.
pub fn concentration(mode: Mode, input: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let ion = matches!(mode, Mode::H | Mode::Oh);
    let what = match mode {
        Mode::H => "[H+]",
        Mode::Oh => "[OH-]",
        Mode::StrongAcid | Mode::WeakAcid => "the concentration of the acid",
        _ => "the concentration of the base",
    };
    let text = trimmed("value", input)?;
    if text.is_empty() {
        return Err(format!("value is empty. Enter {what}, such as {}.", if ion { "2.5e-4 M" } else { "0.1 M" }));
    }
    for m in [Mode::Poh, Mode::Ph] {
        if strip_name(text, m.id()).is_some() {
            return Err(format!("value: \"{}\" is not a concentration. {}, or enter {what} in M.", shorten(text), m.choose(true)));
        }
    }
    let r = read("value", text, "0.1 M or 2.5e-4", notes)?;
    let n = &r.digits;
    if r.value < 0.0 {
        return Err(format!("value: a concentration cannot be negative, but {n} is. If you copied a power of ten, write it as 1e-3. If it is a pH, {}.", Mode::Ph.choose(false)));
    }
    if r.value == 0.0 {
        return Err(format!("value: 0 is not possible for {what}. Pure water has pH 7 at 25 °C, with 1e-7 M of H+ and OH-."));
    }
    if ion && r.unit.is_empty() && !r.scientific && (1.0..=14.0).contains(&r.value) {
        let p = if mode == Mode::H { Mode::Ph } else { Mode::Poh };
        return Err(format!("value: {n} without a unit could be {what} in M or a {}. Write {n} M, or {}.", p.title(), p.choose(false)));
    }
    let value = r.value * unit_factor(&r, notes)?;
    // 1000 µM is not exactly 1000 × 1e-6.
    let value = crate::show::round(value, 15);
    let (min, max) = if ion { (MIN_ION, MAX_ION) } else { (MIN_CONC, MAX_CONC) };
    if !(min..=max).contains(&value) {
        return Err(format!("value: {what} must be from {min:e} to {max} M in this tool. If you meant millimolar or micromolar, write mM or µM."));
    }
    Ok(value)
}

/// "" and "none": no constant.
pub fn is_none(text: &str) -> bool {
    let text = text.trim();
    text.is_empty() || text.eq_ignore_ascii_case("none")
}

/// Ka of a weak acid or Kb of a weak base.
pub fn constant(acid: bool, input: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let (own, substance, example, strong) = if acid { ("a", "acid", "pKa 4.76 or Ka 1.8e-5", Mode::StrongAcid) } else { ("b", "base", "pKb 4.75 or Kb 1.8e-5", Mode::StrongBase) };
    let (strong, capital) = (strong.choose(false), strong.choose(true));
    if is_none(input) {
        return Err(format!("constant is empty. A weak {substance} needs its K{own} or pK{own}, such as {example}. Tables in textbooks list it."));
    }
    let text = trimmed("constant", input)?;
    // (starts with, is a pK, is for an acid)
    let names = [("pka", true, true), ("pkb", true, false), ("ka", false, true), ("kb", false, false)];
    let named = names.iter().find_map(|(name, p, a)| Some((strip_name(text, name)?, *p, *a)));
    let r = read("constant", named.map_or(text, |n| n.0), example, notes)?;
    let (n, x) = (&r.digits, r.value);
    if !r.unit.is_empty() {
        return Err(format!("constant: \"{}\" after the number is not used. Enter only the constant, such as {example}, without a unit or a name.", shorten(r.unit)));
    }
    let (is_p, of_acid) = match named {
        Some((_, p, a)) => (p, a),
        None if x > 0.0 && x < 0.1 => {
            notes.push(format!("constant: {n} was read as K{own}, because pK{own} values are larger."));
            (false, acid)
        }
        None if x >= 1.0 && acid => {
            notes.push(format!("constant: {n} was read as pKa, because Ka of a weak acid is below 1."));
            (true, true)
        }
        // Tables often list the pKa of the conjugate acid for a base.
        None if x >= 1.0 => return Err(format!("constant: {n} could be the pKb of the base or the pKa of its conjugate acid. Write pKb {n} or pKa {n}.")),
        None if x > 0.0 => return Err(format!("constant: {n} could be K{own} or pK{own}. Write K{own} {n} or pK{own} {n}.")),
        None => return Err(format!("constant: {n} is not possible for a weak {substance}. K{own} is above 0. If it is a pK{own} of 0 or below, {strong}.")),
    };
    let letter = if of_acid { "a" } else { "b" };
    if is_p && x != 0.0 && (r.scientific || x.abs() < 0.01) {
        return Err(format!("constant: pK{letter} {n} looks like a K{letter}. Write K{letter} {n}, or the pK{letter} as a plain number, such as 4.76."));
    }
    if !is_p && x <= 0.0 {
        return Err(format!("constant: K{letter} must be above 0. If {n} is a pK{letter}, write pK{letter} {n}."));
    }
    if !is_p && of_acid == acid && x > MAX_K {
        return Err(format!("constant: K{letter} {n} is above 1, which is a strong {substance}. If it is the pK{letter}, write pK{letter} {n}. Otherwise {strong}."));
    }
    let given = if is_p { 10f64.powf(-x) } else { x };
    let k = if of_acid == acid {
        given
    } else {
        let (from, to) = if acid { ("Kb", "Ka") } else { ("Ka", "Kb") };
        notes.push(format!("constant: this is a constant of the conjugate {}. It was converted with {to} = 10⁻¹⁴ ÷ {from}.", if acid { "base" } else { "acid" }));
        KW / given
    };
    if k > MAX_K * (1.0 + 1e-9) {
        return Err(format!("constant: this gives a K{own} above 1 (pK{own} below 0), which is a strong {substance}. {capital}, or check the constant."));
    }
    if k < MIN_K * (1.0 - 1e-9) {
        return Err(format!("constant: this gives a K{own} below {MIN_K:e} (pK{own} above 20), which has no effect in water. Check the constant."));
    }
    Ok(k)
}

/// H+ or OH- per formula unit.
pub fn ions(input: &str) -> Result<u8, String> {
    match trimmed("ions", input)? {
        "" | "1" | "1.0" => Ok(1),
        "2" | "2.0" => Ok(2),
        other => Err(format!("ions: \"{}\" is not possible. Enter 1, such as for HCl or NaOH, or 2, such as for Ba(OH)2. Phosphoric and citric acid with 3 H+ are weak: {} and enter the first Ka.", shorten(other), Mode::WeakAcid.choose(false))),
    }
}
