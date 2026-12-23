//! Text to substances: arrows, plus signs, coefficients, charges, formulas.
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Zero};
use std::collections::BTreeMap;

/// Atoms of one element in one substance.
pub const MAX_ATOMS: u64 = 1_000_000;
pub const MAX_CHARGE: i64 = 999;

/// Z = 1 to 118, then deuterium and tritium, which balance separately from H.
const ELEMENTS: [&str; 120] = [
    "H", "He", "Li", "Be", "B", "C", "N", "O", "F", "Ne", "Na", "Mg", "Al", "Si", "P", "S", "Cl", "Ar", "K", "Ca",
    "Sc", "Ti", "V", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn", "Ga", "Ge", "As", "Se", "Br", "Kr", "Rb", "Sr", "Y",
    "Zr", "Nb", "Mo", "Tc", "Ru", "Rh", "Pd", "Ag", "Cd", "In", "Sn", "Sb", "Te", "I", "Xe", "Cs", "Ba", "La", "Ce",
    "Pr", "Nd", "Pm", "Sm", "Eu", "Gd", "Tb", "Dy", "Ho", "Er", "Tm", "Yb", "Lu", "Hf", "Ta", "W", "Re", "Os", "Ir",
    "Pt", "Au", "Hg", "Tl", "Pb", "Bi", "Po", "At", "Rn", "Fr", "Ra", "Ac", "Th", "Pa", "U", "Np", "Pu", "Am", "Cm",
    "Bk", "Cf", "Es", "Fm", "Md", "No", "Lr", "Rf", "Db", "Sg", "Bh", "Hs", "Mt", "Ds", "Rg", "Cn", "Nh", "Fl", "Mc",
    "Lv", "Ts", "Og", "D", "T",
];

fn element(symbol: &str) -> Option<&'static str> {
    ELEMENTS.iter().find(|e| **e == symbol).copied()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Substance {
    /// As written, with the charge spelled out: `SO4^2-(aq)`. Can be pasted back in.
    pub plain: String,
    /// The same with Unicode subscripts and superscripts.
    pub pretty: String,
    pub atoms: BTreeMap<&'static str, BigRational>,
    pub charge: i64,
}

#[derive(Debug, Clone)]
pub struct Term {
    pub text: String,
    /// The coefficient in front, if there was one.
    pub coefficient: Option<BigRational>,
    /// More than one if the charge can be read in two ways, as in `O2-`.
    pub readings: Vec<Substance>,
}

#[derive(Debug, Clone)]
pub struct Equation {
    pub left: Vec<Term>,
    pub right: Vec<Term>,
    pub reversible: bool,
    /// What to change if a sign was read as a separator but was meant as a charge.
    pub hint: Option<String>,
}

pub fn equation(text: &str) -> Result<Equation, String> {
    let chars = normalize(text)?;
    let mut hint = None;
    let (left, right, reversible) = split_arrow(&chars, &mut hint)?;
    let mut side = |chars: &[char], name: &str| -> Result<Vec<Term>, String> {
        if chars.iter().all(|c| c.is_whitespace()) {
            return Err(format!("There is nothing on the {name} of the arrow. Write both the reactants and the products, for example H2 + O2 -> H2O."));
        }
        split_terms(chars, &mut hint)?.iter().map(|t| term(t)).collect()
    };
    let left = side(&left, "left")?;
    let right = side(&right, "right")?;
    Ok(Equation { left, right, reversible, hint })
}

/// One spelling for minus signs, dots and subscripts.
fn normalize(text: &str) -> Result<Vec<char>, String> {
    let chars: Vec<char> = text
        .chars()
        .filter(|c| !matches!(c, '\u{200b}' | '\u{2060}' | '\u{feff}' | '\u{fe0f}'))
        .map(|c| match c {
            '−' | '–' | '—' | '‐' | '‑' | '¯' | '－' => '-',
            '＋' => '+',
            '•' | '∙' | '⋅' | '・' | '*' => '·',
            c => c,
        })
        .collect();
    let mut out = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        if chars[i] == '_' {
            i += 1;
            let braces = chars.get(i) == Some(&'{');
            i += braces as usize;
            let digits = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                out.push(chars[i]);
                i += 1;
            }
            if i == digits || (braces && chars.get(i) != Some(&'}')) {
                return Err("After _ there must be a whole number, as in H_2O or C_{12}.".into());
            }
            i += braces as usize;
        } else {
            while i < chars.len() && ('₀'..='₉').contains(&chars[i]) {
                out.push(char::from(b'0' + (chars[i] as u32 - '₀' as u32) as u8));
                i += 1;
            }
        }
        if i == start {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        // What follows a marked subscript is not part of it: SO₄2- is SO4^2-.
        let dashes = chars[i..].iter().take_while(|c| **c == '-').count();
        let minus = dashes > 0 && !chars.get(i + dashes).is_some_and(|c| arrow_part(*c));
        if minus || chars.get(i).is_some_and(|c| c.is_ascii_digit()) {
            out.push('^');
        }
    }
    Ok(out)
}

const FORWARD: &str = "→⟶⇒⟹➔➝➞➡⇨⭢";
const BOTH_WAYS: &str = "⇌⇄⇆⇋↔⇔⟷⟺";
const BACKWARD: &str = "←⟵⇐⟸";

fn arrow_part(c: char) -> bool {
    matches!(c, '=' | '<' | '>') || [FORWARD, BOTH_WAYS, BACKWARD].iter().any(|s| s.contains(c))
}

type Sides = (Vec<char>, Vec<char>, bool);

fn split_arrow(chars: &[char], hint: &mut Option<String>) -> Result<Sides, String> {
    let mut found: Option<(usize, usize)> = None;
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        while i < chars.len() && (chars[i] == '-' || arrow_part(chars[i])) {
            i += 1;
        }
        if i == start {
            i += 1;
        } else if chars[start..i].iter().any(|c| *c != '-') {
            if found.is_some() {
                return Err("There is more than one arrow or equals sign. Enter one equation at a time, with one -> between reactants and products.".into());
            }
            found = Some((start, i));
        }
    }
    let Some((mut start, end)) = found else {
        return Err("There is no arrow. Put -> (or =) between the reactants and the products, for example Fe + O2 -> Fe2O3.".into());
    };
    let attached = start > 0 && !chars[start - 1].is_whitespace();
    let dashes = chars[start..end].iter().take_while(|c| **c == '-').count();
    if attached && dashes > 0 {
        if chars[start + dashes] != '>' {
            start += dashes; // Cl-=, Cl-→: the minus is a charge
        } else {
            *hint = Some("If the substance before the arrow is a negative ion, put a space between its charge and the arrow: Cl- ->.".into());
        }
    }
    let arrow = &chars[start..end];
    let has = |set: &str| arrow.iter().any(|c| set.contains(*c));
    if has(BACKWARD) || (has("<") && !has(">")) {
        return Err("The arrow points to the left. Write the reactants first, then ->, then the products.".into());
    }
    Ok((chars[..start].to_vec(), chars[end..].to_vec(), has("<") || has(BOTH_WAYS)))
}

/// Split at the plus signs that are not charges.
fn split_terms(chars: &[char], hint: &mut Option<String>) -> Result<Vec<String>, String> {
    let mut terms = vec![String::new()];
    let mut depth = 0i32;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if c != '+' || depth > 0 {
            terms.last_mut().unwrap().push(c);
            i += 1;
            continue;
        }
        let end = i + chars[i..].iter().take_while(|c| **c == '+').count();
        let attached = i > 0 && !chars[i - 1].is_whitespace();
        // How many of the plus signs, and what after them, belong to the charge.
        let (charge_end, separator) = if !attached {
            (i, true)
        } else if chars[i - 1] == '^' || ends_term(&chars[end..]) {
            (end, false)
        } else {
            let digits = end + chars[end..].iter().take_while(|c| c.is_ascii_digit()).count();
            if digits > end && ends_term(&chars[digits..]) {
                (digits, false) // Fe+3
            } else {
                if hint.is_none() {
                    let before: String = terms.last().unwrap().trim().chars().take(30).collect();
                    *hint = Some(format!("The plus after \"{before}\" was read as the plus between two substances. If it is a charge, put a space and another plus after it: {before}+ + ..."));
                }
                (end - 1, true)
            }
        };
        if separator && end - charge_end != 1 {
            return Err("There are two plus signs in a row. Put one plus, with spaces around it, between two substances.".into());
        }
        terms.last_mut().unwrap().extend(&chars[i..charge_end]);
        if separator {
            terms.push(String::new());
        }
        i = charge_end.max(end);
    }
    if terms.iter().any(|t| t.trim().is_empty()) {
        return Err("A plus sign has no substance before or after it. Write a formula on both sides of every plus.".into());
    }
    Ok(terms)
}

/// Nothing more of this substance follows, except its state.
fn ends_term(rest: &[char]) -> bool {
    let rest: String = rest.iter().skip_while(|c| c.is_whitespace()).take(4).collect();
    rest.is_empty() || rest.starts_with(['+', '↑', '↓']) || STATES.iter().any(|s| rest.starts_with(s))
}

const STATES: [&str; 4] = ["(aq)", "(s)", "(l)", "(g)"];

fn term(text: &str) -> Result<Term, String> {
    let text = text.trim();
    let mut rest = text;
    let mut state = "";
    loop {
        rest = rest.trim_end();
        if let Some(r) = rest.strip_suffix(['↑', '↓']) {
            rest = r;
        } else if let Some((r, s)) = STATES.iter().find_map(|s| Some((rest.strip_suffix(s)?, *s))) {
            if !state.is_empty() {
                return Err(format!("\"{}\" has two states of matter. Keep one.", short(text)));
            }
            (rest, state) = (r, s);
        } else {
            break;
        }
    }
    if rest.starts_with('-') {
        return Err(format!("\"{}\" starts with a minus. Coefficients cannot be negative; put the substance on the other side instead.", short(text)));
    }
    let (coefficient, formula) = number(rest).map_err(|e| format!("{e} (in \"{}\")", short(text)))?;
    let formula = formula.trim();
    if formula.is_empty() {
        let zero = if rest.starts_with('0') { " If you meant oxygen, use the letter O, not the digit 0." } else { "" };
        return Err(format!("\"{}\" has no formula.{zero}", short(text)));
    }
    if coefficient.as_ref().is_some_and(|c| c.is_zero()) {
        return Err(format!("The coefficient in \"{}\" is zero. Leave the coefficient out, or leave the substance out.", short(text)));
    }
    let readings = charge_readings(formula)
        .and_then(|r| r.into_iter().map(|(body, charge)| substance(&body, charge, state)).collect::<Result<Vec<_>, _>>())
        .map_err(|e| format!("{}: {e}", short(text)))?;
    Ok(Term { text: text.into(), coefficient, readings })
}

fn short(text: &str) -> String {
    match text.char_indices().nth(40) {
        Some((i, _)) => format!("{}...", &text[..i]),
        None => text.into(),
    }
}

/// A leading whole number, decimal or fraction, and what follows it.
fn number(text: &str) -> Result<(Option<BigRational>, &str), String> {
    fn digits(t: &str) -> (&str, &str) {
        t.split_at(t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len()))
    }
    let int = |t: &str| t.parse::<u64>().map(BigInt::from).unwrap_or_default();
    let (whole, mut rest) = digits(text);
    let mut value = BigRational::from_integer(int(whole));
    let mut size = whole.len();
    if let Some((d, r)) = rest.strip_prefix('.').map(digits).filter(|(d, _)| !whole.is_empty() && !d.is_empty()) {
        size += d.len();
        if size <= 9 {
            value += BigRational::new(int(d), BigInt::from(10u32).pow(d.len() as u32));
        }
        rest = r;
    } else if let Some((d, r)) = rest.strip_prefix('/').map(digits).filter(|(d, _)| !whole.is_empty() && !d.is_empty()) {
        size = size.max(d.len());
        if size <= 9 {
            if int(d).is_zero() {
                return Err("A fraction cannot have 0 below the line".into());
            }
            value /= BigRational::from_integer(int(d));
        }
        rest = r;
    } else if let Some(c) = rest.chars().next().filter(|c| "½¼¾".contains(*c)) {
        let (n, d) = match c { '½' => (1, 2), '¼' => (1, 4), _ => (3, 4) };
        value += BigRational::new(n.into(), d.into());
        size += 1;
        rest = &rest[c.len_utf8()..];
    }
    if size > 9 {
        return Err("A number in front of a formula can have at most 9 digits".into());
    }
    Ok((if size == 0 { None } else { Some(value) }, rest))
}

/// Separate the charge from the formula. Two results mean both are possible.
fn charge_readings(formula: &str) -> Result<Vec<(String, i64)>, String> {
    const UNREADABLE: &str = "the charge is not readable. Write it as ^2- or ^+ at the end, for example SO4^2- or Na^+.";
    let superscript = |c: char| match c {
        '⁺' => Some('+'),
        '⁻' => Some('-'),
        '¹' => Some('1'),
        '²' => Some('2'),
        '³' => Some('3'),
        '⁰' | '⁴'..='⁹' => Some(char::from(b'0' + (c as u32 - '⁰' as u32) as u8)),
        _ => None,
    };
    if let Some(at) = formula.find(|c| superscript(c).is_some()) {
        let charge: Option<String> = formula[at..].trim().chars().map(superscript).collect();
        let charge = charge.and_then(|c| explicit_charge(&c)).ok_or(UNREADABLE)?;
        return Ok(vec![(formula[..at].into(), charge)]);
    }
    if let Some((body, charge)) = formula.split_once('^') {
        let charge = charge.trim();
        let inner = [('{', '}'), ('(', ')')].iter().find_map(|(a, b)| charge.strip_prefix(*a)?.strip_suffix(*b));
        let charge = explicit_charge(inner.unwrap_or(charge)).ok_or(UNREADABLE)?;
        return Ok(vec![(body.into(), charge)]);
    }
    // Fe{3+}, Fe(3+)
    if let Some(at) = formula.rfind(['{', '(']) {
        let inner = formula[at + 1..].strip_suffix(['}', ')']);
        if let Some(charge) = inner.and_then(explicit_charge) {
            return Ok(vec![(formula[..at].into(), charge)]);
        }
    }
    let before_tail = formula.trim_end_matches(|c: char| c.is_ascii_digit());
    let body = before_tail.trim_end_matches(['+', '-']);
    let signs = &before_tail[body.len()..];
    if signs.is_empty() {
        return Ok(vec![(formula.into(), 0)]);
    }
    let tail = &formula[before_tail.len()..];
    let bare = body.trim_end_matches(|c: char| c.is_ascii_digit());
    let digits = &body[bare.len()..];
    // SO4-2, SO4--, Na+, SO4 2-
    if !tail.is_empty() || signs.len() > 1 || digits.is_empty() {
        let charge = explicit_charge(&format!("{signs}{tail}")).ok_or(UNREADABLE)?;
        return Ok(vec![(body.into(), charge)]);
    }
    if bare.ends_with(char::is_whitespace) {
        let charge = explicit_charge(&format!("{digits}{signs}")).ok_or(UNREADABLE)?;
        return Ok(vec![(bare.into(), charge)]);
    }
    let sign = if signs == "+" { 1 } else { -1 };
    let subscript = (body.to_string(), sign);
    let (rest, last) = digits.split_at(digits.len() - 1);
    let last: i64 = last.parse().unwrap_or(0);
    let charge = (format!("{bare}{rest}"), sign * last);
    Ok(match usual_reading(bare, rest, last, sign) {
        Some(true) => vec![charge],
        Some(false) => vec![subscript],
        None => vec![charge, subscript],
    })
}

/// `2-`, `-2`, `--`, `-`
fn explicit_charge(text: &str) -> Option<i64> {
    let text = text.trim();
    let digits = text.trim_matches(['+', '-']);
    let sign = text.chars().find(|c| matches!(c, '+' | '-'))?;
    let signs = text.len() - digits.len();
    if !(text.starts_with(digits) || text.ends_with(digits)) || text.chars().any(|c| "+-".contains(c) && c != sign) {
        return None;
    }
    let size = match digits {
        "" => signs as i64,
        d if signs == 1 && d.bytes().all(|b| b.is_ascii_digit()) => d.parse().ok()?,
        _ => return None,
    };
    (1..=MAX_CHARGE).contains(&size).then_some(if sign == '+' { size } else { -size })
}

/// Is the last digit before a sign the charge (Fe3+) or a subscript (NO3-)?
/// None if chemists write both, as in O2- for oxide and for superoxide.
fn usual_reading(bare: &str, rest: &str, last: i64, sign: i64) -> Option<bool> {
    let start = bare.rfind(|c: char| !c.is_ascii_lowercase()).unwrap_or(0);
    let symbol = bare.get(start..).unwrap_or("");
    if last == 0 {
        return Some(false);
    }
    if !rest.is_empty() {
        // SO42-, but C6H12- could be H12 with 1- or H1 with 2-
        return if last <= 4 && rest != "1" && symbol != "H" { Some(true) } else { None };
    }
    if bare.ends_with(']') {
        return Some(true);
    }
    if start == 0 && element(symbol).is_some() {
        let halogen = ["F", "Cl", "Br", "I"].contains(&symbol);
        let nonmetal = halogen
            || ["H", "C", "N", "O", "P", "S", "Se", "He", "Ne", "Ar", "Kr", "Xe", "Rn"].contains(&symbol);
        return match (sign, last) {
            (1, _) if !nonmetal => Some(true),
            (-1, _) if halogen => Some(false),
            (-1, 2) if ["S", "Se", "Te"].contains(&symbol) => Some(true),
            (-1, 3) if ["P", "As", "Sb"].contains(&symbol) => Some(true),
            (-1, 4) if ["C", "Si", "Ge"].contains(&symbol) => Some(true),
            _ => None,
        };
    }
    // NO3-, NH4+, Ag(NH3)2+, but VO2+ is VO2 with 1+ or VO with 2+
    if sign == 1 && (last == 2 || last == 3) && !bare.ends_with(')') {
        return None;
    }
    Some(false)
}

fn substance(body: &str, charge: i64, state: &str) -> Result<Substance, String> {
    let body = body.trim();
    let mut s = Substance { plain: String::new(), pretty: String::new(), atoms: BTreeMap::new(), charge };
    if body == "e" {
        if charge > 0 {
            return Err("an electron is e-. Positrons are not supported.".into());
        }
        s.charge = -1;
        s.plain.push('e');
    } else {
        formula(body, &mut s)?;
        // H20, C6H1206: no compound has that much hydrogen
        let four = BigRational::from_integer(4.into());
        let hydrogen = s.atoms.get("H").cloned().unwrap_or_default();
        let others: BigRational = s.atoms.iter().filter(|(e, _)| **e != "H").map(|(_, n)| n).sum();
        if s.plain.contains('0') && hydrogen > others * &four + four {
            return Err(format!("this formula has {hydrogen} hydrogen atoms, probably because a zero was typed for the letter O. Water is H2O, not H20."));
        }
    }
    s.pretty = s.plain.clone();
    if body != "e" {
        s.pretty = subscripts(&s.plain);
    }
    if s.charge != 0 {
        let size = s.charge.unsigned_abs();
        let sign = if s.charge > 0 { '+' } else { '-' };
        let text = if size == 1 { sign.to_string() } else { format!("{size}{sign}") };
        s.plain += &format!("^{text}");
        s.pretty.extend(text.chars().map(|c| match c {
            '+' => '⁺',
            '-' => '⁻',
            d => ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][d as usize - '0' as usize],
        }));
    }
    s.plain += state;
    s.pretty += state;
    Ok(s)
}

/// Digits after a letter or bracket become subscripts; the 5 in ·5H2O does not.
fn subscripts(plain: &str) -> String {
    let mut sub = false;
    plain
        .chars()
        .map(|c| {
            sub = if c.is_ascii_digit() { sub } else { c.is_ascii_alphabetic() || ")]}".contains(c) };
            match c.to_digit(10) {
                Some(d) if sub => char::from_u32('₀' as u32 + d).unwrap_or(c),
                _ => c,
            }
        })
        .collect()
}

/// `CuSO4·5H2O`: parts joined by dots, all but the first with an optional multiplier.
fn formula(body: &str, s: &mut Substance) -> Result<(), String> {
    let mut rest = body;
    let mut first = true;
    loop {
        let (factor, tail) = if first { (None, rest) } else { number(rest)? };
        let end = tail.find(['·', '.']).unwrap_or(tail.len());
        let part = tail[..end].trim();
        if part.is_empty() {
            return Err("a dot must stand between two formulas, as in CuSO4·5H2O. Leave it out if it marks a radical.".into());
        }
        s.plain += &rest[..rest.len() - tail.len()];
        s.plain += part;
        let factor = factor.unwrap_or_else(BigRational::one);
        if factor.is_zero() {
            return Err("the number after the dot cannot be zero.".into());
        }
        for (symbol, n) in group(part)? {
            let total = s.atoms.entry(symbol).or_insert_with(BigRational::zero);
            *total += &factor * BigRational::from_integer(n.into());
            if *total > BigRational::from_integer(MAX_ATOMS.into()) {
                return Err(too_many(symbol));
            }
        }
        let Some(dot) = tail[end..].chars().next() else { return Ok(()) };
        rest = tail[end + dot.len_utf8()..].trim_start();
        let digit = |c: char| c.is_ascii_digit();
        // CuSO4.5H2O is a hydrate, but Fe1.5O2 is hardly Fe1·5O2.
        if dot == '.' && part.ends_with(digit) && rest.starts_with(digit) && !["H2O", "D2O"].contains(&number(rest)?.1.trim()) {
            return Err("the dot is unclear. Before anything but water, write · or * instead, as in CaCl2·6NH3. Subscripts must be whole numbers: write Fe2O3, not FeO1.5.".into());
        }
        s.plain.push('·');
        first = false;
    }
}

fn too_many(symbol: &str) -> String {
    format!("more than {MAX_ATOMS} atoms of {symbol} in one formula is not supported.")
}

/// Count the atoms in a formula without dots.
fn group(text: &str) -> Result<BTreeMap<&'static str, u64>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut stack: Vec<(char, BTreeMap<&'static str, u64>)> = vec![(' ', BTreeMap::new())];
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        let inner = match c {
            '(' | '[' | '{' => {
                stack.push((c, BTreeMap::new()));
                continue;
            }
            ')' | ']' | '}' => {
                let (open, inner) = stack.pop().unwrap_or_default();
                if !matches!((open, c), ('(', ')') | ('[', ']') | ('{', '}')) {
                    return Err(format!("the bracket {c} has no matching opening bracket."));
                }
                if inner.is_empty() {
                    return Err(format!("the brackets {open}{c} are empty."));
                }
                inner
            }
            'A'..='Z' => {
                let start = i - 1;
                i += chars[i..].iter().take_while(|c| c.is_ascii_lowercase()).count();
                let symbol: String = chars[start..i].iter().collect();
                BTreeMap::from([(element(&symbol).ok_or_else(|| unknown(&symbol))?, 1)])
            }
            c => return Err(unexpected(c, text)),
        };
        let start = i;
        i += chars[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        let digits: String = chars[start..i].iter().collect();
        let count = if digits.is_empty() { 1 } else { digits.parse().unwrap_or(u64::MAX) };
        if digits.starts_with('0') {
            return Err("a subscript cannot start with 0. For oxygen use the letter O, not the digit 0. Subscripts must be whole numbers.".into());
        }
        let Some((_, outer)) = stack.last_mut() else { return Err("the brackets do not match.".into()) };
        for (symbol, n) in inner {
            let total = outer.entry(symbol).or_insert(0);
            *total = n.saturating_mul(count).saturating_add(*total);
            if *total > MAX_ATOMS {
                return Err(too_many(symbol));
            }
        }
    }
    match stack.pop() {
        Some((_, atoms)) if stack.is_empty() => Ok(atoms),
        Some((open, _)) => Err(format!("the bracket {open} is not closed.")),
        None => Err("the brackets do not match.".into()),
    }
}

fn unknown(symbol: &str) -> String {
    let abbreviation = match symbol {
        "Me" => "CH3",
        "Et" => "C2H5",
        "Pr" => "C3H7",
        "Bu" => "C4H9",
        "Ph" => "C6H5",
        "Bn" => "C7H7",
        "Ts" => "C7H7SO2",
        _ => "",
    };
    if !abbreviation.is_empty() {
        return format!("{symbol} is not an element. Write the group out as {abbreviation}.");
    }
    let first = symbol.get(..1).filter(|s| symbol.len() > 1 && element(s).is_some());
    match first {
        Some(first) => format!("{symbol} is not an element. Every element starts with a capital letter, so write {first} and then the next element with its own capital."),
        None => format!("{symbol} is not an element. The second letter of a symbol is small: write Na and Cl, not NA and CL."),
    }
}

fn unexpected(c: char, text: &str) -> String {
    match c {
        c if c.is_whitespace() => format!("there is a space inside \"{}\". Put a plus between two substances, or remove the space.", short(text)),
        'a'..='z' => format!("\"{c}\" is not expected here. Element symbols start with a capital letter, for example Na or Cl."),
        '+' | '-' => "a charge must be at the end, for example SO4^2- or Na^+.".into(),
        ',' => "a comma is not expected here. Write numbers without thousands separators, and a plus between substances.".into(),
        c => format!("\"{}\" is not expected in a formula.", c.escape_debug()),
    }
}
