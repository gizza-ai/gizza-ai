//! Reads one atom or ion, such as `Fe^3+`, `iron(III)`, `26` or `C-14`.
//! Input that could mean two things is an error or gets a note.
use crate::elements::{ALIASES, ELEMENTS, IONS};
use crate::{impossible, ion_plain, ion_text, name, symbol};

/// Longest accepted input, in characters. The longest sensible one is far shorter.
pub const MAX_CHARS: usize = 60;

/// Two capitals that are a common molecule or ion as well as a miswritten element.
const FORMULAS: [&str; 8] = ["CO", "CN", "NO", "NH", "HF", "HO", "HS", "PO"];
/// Nonmetals: a digit after these is often a number of atoms, as in O2-.
const NONMETALS: [u8; 10] = [1, 6, 7, 8, 9, 15, 16, 17, 35, 53];
/// The highest known oxidation state, in IrO4+.
const MAX_OXIDATION: i32 = 9;

#[derive(Debug, Clone, PartialEq)]
pub struct Atom {
    pub z: u8,
    pub charge: i32,
    pub notes: Vec<String>,
}

/// Plain signs and digits; the start of a superscript becomes `^`, of a subscript `_`.
fn normalize(text: &str) -> String {
    let mut out = String::new();
    let mut last = ' ';
    for c in text.trim().chars() {
        let (kind, plain) = match c {
            '⁰' => ('^', '0'),
            '¹' => ('^', '1'),
            '²' => ('^', '2'),
            '³' => ('^', '3'),
            '⁴'..='⁹' => ('^', char::from(b'4' + (c as u32 - '⁴' as u32) as u8)),
            '⁺' => ('^', '+'),
            '⁻' => ('^', '-'),
            '₀'..='₉' => ('_', char::from(b'0' + (c as u32 - '₀' as u32) as u8)),
            '₊' => ('_', '+'),
            '₋' => ('_', '-'),
            '−' | '–' | '‐' | '‑' | '﹣' | '-' => (' ', '-'),
            '+' => (' ', '+'),
            c if c.is_whitespace() => (' ', ' '),
            c => (' ', c),
        };
        if kind != ' ' && kind != last && !(kind == '^' && out.ends_with('^')) {
            out.push(kind);
        }
        out.push(plain);
        last = kind;
    }
    out
}

/// Input as shown in a message: short and without control characters.
fn quote(text: &str) -> String {
    let clean: String = text.trim().chars().filter(|c| !c.is_control()).take(20).collect();
    format!("\"{clean}{}\"", if text.trim().chars().count() > 20 { "…" } else { "" })
}

/// `3+`, `+3`, `++`, `-`, `0`. None if it is anything else; None inside if it is too large.
fn signed(text: &str) -> Option<i32> {
    let sign = |c: char| match c {
        '+' => Some(1),
        '-' => Some(-1),
        _ => None,
    };
    let first = text.chars().next()?;
    if let Some(s) = sign(first) {
        if text.len() <= 9 && text.chars().all(|c| c == first) {
            return Some(s * text.len() as i32);
        }
    }
    if text == "0" {
        return Some(0);
    }
    let (s, digits) = match sign(first) {
        Some(s) => (s, text.strip_prefix(first)?),
        None => {
            let last = text.chars().last()?;
            (sign(last)?, text.strip_suffix(last)?)
        }
    };
    number(digits).map(|n| s * n)
}

fn number(digits: &str) -> Option<i32> {
    (!digits.is_empty() && digits.len() <= 4 && digits.bytes().all(|b| b.is_ascii_digit())).then(|| digits.parse().ok())?
}

/// Roman numerals up to 118. L, LI and CI are left out: they look like element symbols.
fn roman(text: &str) -> Option<i32> {
    (1..=118).find(|n| {
        let tens = ["", "X", "XX", "XXX", "XL", "L", "LX", "LXX", "LXXX", "XC", "C", "CX"][n / 10];
        let ones = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"][n % 10];
        (*n < 40 || tens.contains('X')) && format!("{tens}{ones}").eq_ignore_ascii_case(text)
    }).map(|n| n as i32)
}

/// Text without spaces. None if a space separates two numbers, as in `2 2+`.
fn close_up(text: &str) -> Option<String> {
    let parts: Vec<&str> = text.split_whitespace().collect();
    let apart = parts.windows(2).any(|w| w[0].ends_with(|c: char| c.is_ascii_digit()) && w[1].starts_with(|c: char| c.is_ascii_digit()));
    (!apart).then(|| parts.concat())
}

/// The value of the separate charge field; None if it is empty.
pub fn charge(text: &str, notes: &mut Vec<String>) -> Result<Option<i32>, String> {
    let wrong = || format!("The charge {} is not a whole number with a sign. Write it like 3+, +3, 2- or -2.", quote(text));
    let plain = close_up(&normalize(text).replace('^', "")).ok_or_else(wrong)?;
    if plain.is_empty() {
        return Ok(None);
    }
    if let Some(n) = number(&plain) {
        if n != 0 {
            notes.push(format!("The charge {n} has no sign, so it was read as {n}+. For a negative ion write -{n}."));
        }
        return Ok(Some(n));
    }
    signed(&plain).map(Some).ok_or_else(wrong)
}

/// Exact symbols of which the text is made, as in NaCl.
fn compound(word: &str) -> bool {
    let mut starts: Vec<usize> = word.char_indices().filter(|(_, c)| c.is_ascii_uppercase()).map(|(i, _)| i).collect();
    if starts.first() != Some(&0) || starts.len() < 2 {
        return false;
    }
    starts.push(word.len());
    starts.windows(2).all(|w| word.get(w[0]..w[1]).is_some_and(|s| ELEMENTS.iter().any(|e| e.0 == s)))
}

fn one_at_a_time(text: &str) -> String {
    format!("{} is not a single atom. Enter one element or one ion of one atom, such as Fe or Fe^3+, not a molecule, a compound or a list.", quote(text))
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let next = (corner + usize::from(x != *y)).min(row[j] + 1).min(row[j + 1] + 1);
            corner = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

struct Word {
    z: u8,
    /// Charge of names such as chloride and ferric.
    charge: Option<i32>,
    is_name: bool,
}

fn element(word: &str, text: &str, notes: &mut Vec<String>) -> Result<Word, String> {
    let found = |z: u8, is_name: bool| Ok(Word { z, charge: None, is_name });
    if let Some(i) = ELEMENTS.iter().position(|e| e.0 == word) {
        return found(i as u8 + 1, false);
    }
    if let Some(i) = ELEMENTS.iter().position(|e| e.0.eq_ignore_ascii_case(word)) {
        let z = i as u8 + 1;
        let upper = word.to_ascii_uppercase();
        if compound(&upper) {
            if word == upper && FORMULAS.contains(&word) {
                return Err(format!(
                    "{word} could be {name} or a formula of {} and {}. For {name} write {}. Molecules are not supported.",
                    &word[..1], &word[1..], symbol(z), name = name(z)
                ));
            }
            if word == upper || FORMULAS.contains(&upper.as_str()) {
                notes.push(format!("{word} was read as {} ({}).", name(z), symbol(z)));
            }
        }
        return found(z, false);
    }
    let lower = word.to_ascii_lowercase();
    if let Some(i) = ELEMENTS.iter().position(|e| e.1 == lower) {
        return found(i as u8 + 1, true);
    }
    if let Some(&(alias, z)) = ALIASES.iter().find(|a| a.0 == lower) {
        if z == 1 {
            notes.push(format!("{} is an isotope of hydrogen, with the same electron configuration.", if alias.starts_with('t') { "T (tritium)" } else { "D (deuterium)" }));
        }
        return found(z, alias.len() > 1);
    }
    if let Some(&(_, z, charge)) = IONS.iter().find(|a| a.0 == lower) {
        return Ok(Word { z, charge: Some(charge), is_name: true });
    }
    if lower == "mercurous" {
        return Err("The mercurous ion, Hg2^2+, is not a single atom. For an ion of one mercury atom write Hg^2+ (mercuric) or Hg^+.".into());
    }
    // FeII; a single I is iodine, as in KI
    let base = word.trim_end_matches(['I', 'V', 'X']);
    let numerals = word.strip_prefix(base).unwrap_or_default();
    if numerals.len() > 1 && roman(numerals).is_some() && ELEMENTS.iter().any(|e| e.0 == base) {
        let z = ELEMENTS.iter().position(|e| e.0 == base).unwrap_or(0) as u8 + 1;
        return Err(numeral(z, numerals));
    }
    if compound(word) {
        return Err(one_at_a_time(text));
    }
    let near = ELEMENTS.iter().map(|e| (distance(&lower, e.1), e)).min_by_key(|(d, _)| *d);
    // Two typos only in a long word with the right first letter; natrium is not yttrium
    let close = |d: usize, name: &str| d == 1 && lower.len() >= 4 || d == 2 && lower.len() >= 8 && lower.get(..1) == name.get(..1);
    let hint = match near {
        Some((d, e)) if close(d, e.1) => format!("Did you mean {} ({})?", e.1, e.0),
        _ => "Enter a symbol such as Fe, an English name such as iron, or an atomic number from 1 to 118.".into(),
    };
    Err(format!("{} is not an element. {hint}", quote(word)))
}

/// `Fe II` is Fe+ in spectroscopy, but many write it for iron(II).
fn numeral(z: u8, numeral: &str) -> String {
    let (symbol, n) = (symbol(z), roman(numeral).unwrap_or(2));
    let max = i32::from(z);
    if n > max + 1 {
        return impossible(z, &format!("{symbol} {numeral}"));
    }
    let atom = match n {
        1 => format!("the neutral atom write {symbol}"),
        n => format!("the spectrum name, charge {}+, write {}", n - 1, ion_plain(z, n - 1)),
    };
    let ion = match n {
        n if n > max => format!("A charge of {n}+ is not possible for {}.", name(z)),
        n if n > MAX_OXIDATION => format!("For the charge {n}+ write {}.", ion_plain(z, n)),
        n => format!("For oxidation state {n} write {symbol}({numeral}) or {symbol}^{n}+."),
    };
    format!("{symbol} {numeral} has two meanings. {ion} For {atom}.")
}

/// Whether a mass number is possible for the element.
fn mass(z: u8, n: i32) -> bool {
    let z = i32::from(z);
    match z {
        1 => (1..=3).contains(&n),
        2 => (3..=8).contains(&n),
        _ => 2 * n >= 3 * z && n <= 3 * z,
    }
}

pub fn atom(text: &str) -> Result<Atom, String> {
    if text.trim().is_empty() {
        return Err("Enter an element: a symbol such as Fe, a name such as iron, or an atomic number from 1 to 118. An ion is written like Fe^3+.".into());
    }
    if text.trim().chars().count() > MAX_CHARS {
        return Err(format!("The element is longer than {MAX_CHARS} characters. Enter one element or ion, such as Fe^3+."));
    }
    let all = normalize(text);
    if all.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '+' | '-' | '.')) {
        if let Some(atom) = by_number(&all, text)? {
            return Ok(atom);
        }
    }

    let mut notes = Vec::new();
    // A number before the symbol: 14C, ^14C
    let body = all.strip_prefix('^').unwrap_or(&all);
    let rest = body.trim_start_matches(|c: char| c.is_ascii_digit());
    let before = body.strip_suffix(rest).unwrap_or_default();
    let rest = rest.trim_start();

    let tail = rest.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    let word = rest.strip_suffix(tail).unwrap_or_default();
    if word.is_empty() || tail.starts_with(char::is_alphabetic) {
        return Err(format!("{} is not an element. Enter a symbol such as Fe, an English name such as iron, or an atomic number from 1 to 118.", quote(text)));
    }
    // H2O, Ca(OH)2, "Fe, Cu": letters after digits or separators
    let mut tail = tail.trim_end();
    let mut asks_ion = false;
    let lower = tail.to_ascii_lowercase();
    for suffix in ["cation", "anion", "ion", "atom"] {
        if lower.ends_with(suffix) {
            asks_ion = suffix != "atom";
            tail = tail.get(..tail.len() - suffix.len()).unwrap_or_default().trim_end();
            break;
        }
    }
    let found = element(word, text, &mut notes)?;
    let z = found.z;
    let sym = symbol(z);

    if !before.is_empty() {
        let n = number(before).unwrap_or(0);
        if !mass(z, n) && n != i32::from(z) {
            return Err(format!("{before} before {word} is neither a mass number nor the atomic number of {}. Enter one atom, such as {sym} or {sym}^2+.", name(z)));
        }
        notes.push(format!("The {before} before {word} was read as a mass number or atomic number. It does not change the configuration."));
    }

    if let Some((n, rest)) = isotope_and_charge(tail, &found) {
        notes.push(isotope(z, n));
        tail = rest;
    }
    let written = if tail.is_empty() { None } else { after(tail, &found, word, text, &mut notes)? };
    if let (Some(implied), Some(c)) = (found.charge, written) {
        if implied != c {
            return Err(format!("{} means {}, but the charge entered is different. Enter {sym} with the charge you need.", word.to_lowercase(), ion_text(z, implied)));
        }
    }
    if asks_ion && written.or(found.charge).unwrap_or(0) == 0 {
        return Err(format!("The charge of the {} ion is missing. Write it after the symbol, such as {sym}^2+ or {sym}^-.", name(z)));
    }
    Ok(Atom { z, charge: written.or(found.charge).unwrap_or(0), notes })
}

/// `26`, or `26 2+` with a space. None if letters follow the number.
fn by_number(all: &str, text: &str) -> Result<Option<Atom>, String> {
    let rest = all.trim_start_matches(|c: char| c.is_ascii_digit());
    let digits = all.strip_suffix(rest).unwrap_or_default();
    // 1e2 is a number, 14C is not
    if !digits.is_empty() && rest.trim_start().starts_with(char::is_alphabetic) && all.parse::<f64>().is_err() {
        return Ok(None);
    }
    let z = number(digits).and_then(|n| u8::try_from(n).ok()).filter(|n| (1..=118).contains(n));
    if rest.is_empty() {
        return match z {
            Some(z) => Ok(Some(Atom { z, charge: 0, notes: Vec::new() })),
            None => Err(format!("There is no element with atomic number {}. Known elements have 1 to 118.", quote(digits).trim_matches('"'))),
        };
    }
    let plain = rest.trim_start().trim_start_matches('^');
    match (z, signed(plain)) {
        (Some(z), Some(charge)) if rest.starts_with([' ', '^']) => Ok(Some(Atom { z, charge, notes: Vec::new() })),
        (Some(z), Some(_)) => {
            let s = symbol(z);
            Err(format!("{} could be an atomic number or a charge. For an ion of {} write the symbol, such as {s}^2+, or put a space between them: {z} 2+.", quote(text), name(z)))
        }
        _ => Err(format!("{} is not an element. An atomic number is one whole number from 1 to 118, such as 26. For an ion write the symbol and charge, such as Fe^3+.", quote(text))),
    }
}

/// `-56 3+` after Fe, or ` 238 4+` after uranium: the mass number and the rest.
fn isotope_and_charge<'a>(tail: &'a str, found: &Word) -> Option<(i32, &'a str)> {
    let start = tail.trim_start();
    let digits = start.strip_prefix('-');
    let hyphen = digits.is_some();
    let digits = digits.or(found.is_name.then_some(start))?;
    let rest = digits.trim_start_matches(|c: char| c.is_ascii_digit());
    let n = number(digits.strip_suffix(rest)?).filter(|n| mass(found.z, *n))?;
    // "neon 20 +" is not clear enough
    let clear = rest.starts_with([' ', '^', '(', '[', '{']) && (hyphen || !matches!(rest.trim(), "+" | "-"));
    clear.then_some((n, rest.trim_start()))
}

/// The charge in what follows the element; None if that is only a mass number.
fn after(tail: &str, found: &Word, word: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<i32>, String> {
    let z = found.z;
    let sym = symbol(z);
    // O2- and "O2 -", but not "O 2-"
    let attached = tail.starts_with(|c: char| c.is_ascii_digit());
    let tail = tail.trim();
    let mut core = tail;
    let mut explicit = false;
    while let Some(inner) = core
        .strip_prefix('^')
        .or_else(|| [('(', ')'), ('{', '}'), ('[', ']')].iter().find_map(|(a, b)| core.strip_prefix(*a)?.strip_suffix(*b)))
    {
        core = inner.trim();
        explicit = true;
    }
    let bracket = tail.starts_with('(');
    if let Some(n) = roman(core) {
        if bracket && (n <= MAX_OXIDATION || n > i32::from(z)) {
            return Ok(Some(n));
        }
        return Err(numeral(z, &core.to_ascii_uppercase()));
    }
    // Fe(-II), Fe(+III)
    if let Some(n) = core.strip_prefix(['+', '-']).and_then(|r| roman(r.trim_start())) {
        let n = if core.starts_with('-') { -n } else { n };
        if explicit {
            return Ok(Some(n));
        }
        return Err(format!("{} is not clear. For one {} ion with this charge write {}. Molecules and compounds are not supported.", quote(text), name(z), ion_plain(z, n)));
    }
    let no_charge = || format!("{} after {word} is not a charge. Write it like {sym}^2+ or {sym}^-.", quote(tail));
    let Some(core) = close_up(core) else {
        // "Hg2 2+", but "Fe-5 3+" has no number of atoms
        return Err(if core.starts_with(['+', '-']) { no_charge() } else { one_at_a_time(text) });
    };
    if core.chars().any(char::is_alphabetic) || core.contains([',', ';', '/', '_', '(']) {
        return Err(one_at_a_time(text));
    }
    if let Some(n) = number(&core) {
        if n == 0 && explicit {
            return Ok(Some(0));
        }
        // uranium 235 can only be the isotope
        if !explicit && found.is_name && mass(z, n) {
            notes.push(isotope(z, n));
            return Ok(None);
        }
        return Err(format!("The number {n} after {word} has no sign. For an ion write {sym}^{n}+ or {sym}^{n}-. Molecules such as {sym}{n} are not supported, and an isotope is written {sym}-{n}."));
    }
    // Hg2^2+, O2^-
    let digits_first = core.trim_start_matches(|c: char| c.is_ascii_digit());
    if digits_first.len() < core.len() && !matches!(digits_first, "+" | "-") {
        return Err(one_at_a_time(text));
    }
    let charge = signed(&core).ok_or_else(no_charge)?;
    if explicit {
        return Ok(Some(charge));
    }
    let n = -charge;
    if n > 0 && core.len() > 1 && core.strip_prefix('-').is_some_and(|d| d.starts_with(|c: char| c.is_ascii_digit())) && mass(z, n) {
        if !found.is_name && crate::anion(z, n).is_ok() {
            return Err(format!("{sym}-{n} could be the isotope {}-{n} or an ion. For the ion write {}, for the atom write {sym}.", name(z), ion_plain(z, charge)));
        }
        notes.push(isotope(z, n));
        return Ok(None);
    }
    let digits = core.strip_suffix(digits_first).unwrap_or_default();
    // Hg22+ is also how Hg2^2+ looks without superscripts
    if attached && (digits.len() > 1 || NONMETALS.contains(&z) || tail.contains(' ')) {
        let (atoms, rest) = match digits.split_at(1) {
            (_, "") => (digits, ""),
            (_, rest) if rest.starts_with('0') => (digits, ""),
            split => split,
        };
        notes.push(format!("{sym}{core} was read as one atom with the charge {digits}{digits_first}, not as the molecular ion {sym}{atoms}^{rest}{digits_first}."));
    }
    Ok(Some(charge))
}

fn isotope(z: u8, n: i32) -> String {
    format!("The {n} was read as a mass number: {}-{n}. All isotopes of an element have the same electron configuration.", name(z))
}
