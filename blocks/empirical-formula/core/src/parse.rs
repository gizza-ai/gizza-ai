//! "C 40.0%, H 6.71%, O 53.28%" in most of the ways people write it. What can be read in
//! two ways is an error, or is read the usual way with a note.
use crate::elements::{self, Element};
use crate::solve::MolarMass;
use crate::{number, round, EXAMPLE, MAX_CHARS, MAX_ELEMENTS};

/// Percentages may miss 100 by this much without a note, and with one.
pub const SUM_OK: f64 = 0.5;
pub const SUM_NOTED: f64 = 1.0;
pub const MIN_MASS: f64 = 1e-12;
pub const MAX_MASS: f64 = 1e12;
pub const MIN_MOLAR_MASS: f64 = 1.0;
pub const MAX_MOLAR_MASS: f64 = 1e6;

pub struct Part {
    pub element: Element,
    /// Percent or grams.
    pub amount: f64,
    /// Half a unit of the last digit typed.
    pub half: f64,
}

pub struct Composition {
    pub parts: Vec<Part>,
    /// The sum of the percentages, unless masses were entered.
    pub percent_sum: Option<f64>,
}

#[derive(Clone, Debug)]
struct Number {
    value: f64,
    half: f64,
    typed: String,
}

#[derive(Clone, Debug)]
enum Token {
    Separator,
    Word(String),
    Number(Number),
    Percent,
    /// Grams per unit.
    Mass(f64),
}

fn shorten(s: &str) -> String {
    match s.char_indices().nth(30) {
        Some((end, _)) => format!("{}…", s.get(..end).unwrap_or("")),
        None => s.to_string(),
    }
}

fn mass_unit(word: &str) -> Option<f64> {
    Some(match word {
        "g" | "gram" | "grams" => 1.0,
        "mg" | "milligram" | "milligrams" => 1e-3,
        "µg" | "μg" | "ug" | "mcg" => 1e-6,
        "ng" => 1e-9,
        "kg" | "kilogram" | "kilograms" => 1e3,
        _ => return None,
    })
}

fn is_percent_word(word: &str) -> bool {
    matches!(word, "percent" | "pct")
}

fn is_filler(word: &str) -> bool {
    matches!(word, "and" | "of" | "by" | "mass" | "weight" | "wt" | "is")
}

fn is_rest(word: &str) -> bool {
    matches!(word, "rest" | "remainder" | "balance" | "remaining")
}

/// "1.5", "1,234.5" or "12,5" with a dot as decimal mark.
fn decimal(typed: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let (dots, commas) = (typed.matches('.').count(), typed.matches(',').count());
    if commas == 0 && dots <= 1 {
        return Ok(typed.to_string());
    }
    let grouped = |s: &str, mark: char| {
        let mut parts = s.split(mark);
        let first = parts.next().unwrap_or("");
        (1..=3).contains(&first.len()) && !first.starts_with('0') && parts.all(|p| p.len() == 3)
    };
    let shown = shorten(typed);
    let bad = || format!("\"{shown}\" is not a number. Use a dot for decimals and no thousands separators, such as 1234.5, and put a space after a comma between two elements.");
    let mut noted = |value: String| {
        notes.push(format!("{typed} was read as {value}."));
        Ok(value)
    };
    if dots == 0 && commas == 1 {
        let (whole, fraction) = typed.split_once(',').ok_or_else(bad)?;
        if whole.is_empty() || fraction.is_empty() {
            return Err(bad());
        }
        if grouped(typed, ',') {
            return Err(format!("{typed} could be {whole}{fraction} or {whole}.{fraction}. Write the one you mean."));
        }
        return noted(format!("{whole}.{fraction}"));
    }
    if dots == 0 && grouped(typed, ',') {
        return noted(typed.replace(',', ""));
    }
    if dots == 1 && typed.rfind('.') > typed.rfind(',') {
        let (whole, fraction) = typed.split_once('.').ok_or_else(bad)?;
        if grouped(whole, ',') {
            return noted(format!("{}.{fraction}", whole.replace(',', "")));
        }
    } else if commas == 1 {
        let (whole, fraction) = typed.split_once(',').ok_or_else(bad)?;
        if grouped(whole, '.') && !fraction.is_empty() && !fraction.contains('.') {
            return noted(format!("{}.{fraction}", whole.replace('.', "")));
        }
    }
    Err(bad())
}

fn starts_number(chars: &[char], i: usize) -> bool {
    let digit = |i: usize| chars.get(i).is_some_and(|c| c.is_ascii_digit());
    digit(i) || (chars.get(i) == Some(&'.') && digit(i + 1))
}

/// The number at `i` and the position after it.
fn read_number(chars: &[char], i: usize, notes: &mut Vec<String>) -> Result<(Number, usize), String> {
    let mut end = i;
    while chars.get(end).is_some_and(|c| c.is_ascii_digit() || matches!(c, '.' | ',')) {
        end += 1;
    }
    // "40, H 6.7": the comma belongs to the list.
    while matches!(chars[end - 1], '.' | ',') {
        end -= 1;
    }
    let mut typed: String = chars[i..end].iter().collect();
    if typed.len() > 40 {
        return Err(format!("\"{}\" has too many digits. Use at most 40 characters for a number.", shorten(&typed)));
    }
    let mantissa = decimal(&typed, notes)?;
    let decimals = mantissa.split_once('.').map_or(0, |(_, f)| f.len()) as i32;
    let mut exponent = 0;
    if matches!(chars.get(end), Some('e' | 'E')) {
        let sign = usize::from(matches!(chars.get(end + 1), Some('-' | '+')));
        let digits: String = chars[end + 1 + sign..].iter().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            let stop = end + 1 + sign + digits.len();
            let text: String = chars[end..stop].iter().collect();
            exponent = text[1..].parse::<i32>().ok().filter(|e| e.abs() <= 30).ok_or_else(|| format!("The exponent of \"{}\" is out of range.", shorten(&(typed.clone() + &text))))?;
            typed += &text;
            end = stop;
        }
    }
    let value: f64 = format!("{mantissa}e{exponent}").parse().map_err(|_| format!("\"{}\" is not a number.", shorten(&typed)))?;
    Ok((Number { value, half: 0.5 * 10f64.powi(exponent - decimals), typed }, end))
}

/// The run of letters at `i`.
fn word_at(chars: &[char], i: usize) -> String {
    chars.get(i..).unwrap_or(&[]).iter().take_while(|c| c.is_alphabetic()).collect()
}

/// Whether a % or a unit of mass follows, after spaces.
fn unit_follows(chars: &[char], mut i: usize) -> bool {
    while chars.get(i).is_some_and(|c| c.is_whitespace()) {
        i += 1;
    }
    let word = word_at(chars, i);
    chars.get(i) == Some(&'%') || mass_unit(&word).is_some() || is_percent_word(&word)
}

fn formula_error(word: &str, digits: &str) -> String {
    let compound = format!("{word}{digits}");
    if compound == "CO2" || compound == "H2" || compound == "H2O" {
        return format!(
            "\"{compound}\" is not an element. For hydrogen or oxygen write H or O without a number. For combustion analysis, first convert to elements: mass of C = 0.2729 × mass of CO2, mass of H = 0.1119 × mass of H2O, mass of O = mass of the sample minus C and H. Then enter those masses, such as C 0.40 g, H 0.067 g, O 0.53 g."
        );
    }
    format!(
        "\"{}\" looks like a formula or has no space before the number. Enter elements, not formulas, each with a space and its percentage or mass, such as {EXAMPLE}. For O2 or N2 write O or N: the mass is the same.",
        shorten(&compound)
    )
}

fn tokens(text: &str, notes: &mut Vec<String>) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if starts_number(&chars, i) {
            let (n, end) = read_number(&chars, i, notes)?;
            out.push(Token::Number(n));
            i = end;
            continue;
        }
        if c.is_alphabetic() {
            let word = word_at(&chars, i);
            i += word.chars().count();
            if let Some(next) = chars.get(i).copied() {
                if starts_number(&chars, i) {
                    // "C40%" is clear, "C40" could be a formula.
                    let (_, end) = read_number(&chars, i, &mut Vec::new())?;
                    if !unit_follows(&chars, end) {
                        let digits: String = chars[i..].iter().take_while(|c| c.is_alphanumeric() || **c == '.').collect();
                        return Err(formula_error(&word, digits.trim_end_matches('.')));
                    }
                } else if ('\u{2080}'..='\u{2089}').contains(&next) {
                    let plain = |c: &char| char::from_digit((*c as u32).wrapping_sub(0x2080), 10).unwrap_or(*c);
                    let digits: String = chars[i..].iter().map(plain).take_while(|c| c.is_ascii_alphanumeric()).collect();
                    return Err(formula_error(&word, &digits));
                }
            }
            out.push(match mass_unit(&word) {
                // "g" only after a number: nothing else is spelled like it.
                Some(f) => Token::Mass(f),
                None if is_percent_word(&word) => Token::Percent,
                None => Token::Word(word),
            });
            continue;
        }
        i += 1;
        match c {
            '%' => out.push(Token::Percent),
            ',' | ';' | '\n' => out.push(Token::Separator),
            ':' | '=' | '(' | ')' | '|' | '\u{feff}' => {}
            // "%, w/w": both words are fillers.
            '/' if matches!(out.last(), Some(Token::Word(w)) if w == "w" || w == "m") => {
                let same = word_at(&chars, i);
                if same != "w" && same != "m" {
                    return Err("\"/\" is only possible in w/w and m/m. Enter single numbers, without calculations or fractions.".into());
                }
                out.pop();
                i += 1;
            }
            '.' if out.is_empty() || i == chars.len() || chars[i].is_whitespace() => {}
            '-' | '\u{2212}' | '\u{2013}' | '\u{2014}' => {
                if starts_number(&chars, i) {
                    return Err("There is a minus sign or a dash directly before a number. Amounts cannot be negative and ranges are not possible: enter one number above 0 for each element.".into());
                }
            }
            c if c.is_whitespace() => {}
            '~' | '≈' | '<' | '>' | '±' | '/' | '*' | '+' | '×' | '^' => {
                return Err(format!("\"{c}\" is not possible here. Enter one plain number for each element, without ranges, uncertainties or calculations, such as {EXAMPLE}."));
            }
            c => return Err(format!("The character \"{}\" is not possible here. Enter each element with its percentage or mass, such as {EXAMPLE}.", c.escape_default())),
        }
    }
    Ok(out)
}

enum Amount {
    Rest,
    Percent(Number),
    Mass(Number, f64),
    Bare(Number),
}

struct Reader {
    tokens: Vec<Token>,
    at: usize,
}

impl Reader {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn skip(&mut self, separators: bool) {
        while match self.peek() {
            Some(Token::Separator) => separators,
            Some(Token::Word(w)) => is_filler(w),
            _ => false,
        } {
            self.at += 1;
        }
    }

    /// The unit after a number that was just read.
    fn amount(&mut self, n: Number) -> Result<Amount, String> {
        let start = self.at;
        self.skip(false);
        match self.peek().cloned() {
            Some(Token::Percent) => {
                self.at += 1;
                Ok(Amount::Percent(n))
            }
            Some(Token::Mass(f)) => {
                self.at += 1;
                Ok(Amount::Mass(n, f))
            }
            Some(Token::Word(w)) if matches!(w.as_str(), "mol" | "mole" | "moles" | "mmol" | "at" | "atom" | "atoms" | "atomic" | "ppm" | "oz" | "lb" | "lbs" | "gr" | "t" | "ton" | "tons" | "tonne" | "tonnes") => Err(format!(
                "\"{} {w}\" is not a percentage by mass or a mass. Enter percent by mass (%), or a mass in g, mg, µg or kg. Amounts in mol and atomic percent (at%, mol%) are not possible: multiply mol by the atomic weight first.",
                n.typed
            )),
            Some(Token::Number(next)) => Err(format!(
                "\"{} {}\" is two numbers with a space between them. Write one number without spaces, such as 1500, or put its element next to each number.",
                n.typed, next.typed
            )),
            _ => {
                self.at = start;
                Ok(Amount::Bare(n))
            }
        }
    }

    /// "C 40.0 Mg, H 6.71 Mg": Mg is meant as mg, because it has no number of its own.
    fn check_capital_unit(&self, n: &Number) -> Result<(), String> {
        let Some(Token::Word(w)) = self.peek() else { return Ok(()) };
        if !matches!(w.as_str(), "Mg" | "MG") {
            return Ok(());
        }
        let own = self.tokens[self.at + 1..].iter().find(|t| match t {
            Token::Separator => false,
            Token::Word(w) => !is_filler(w),
            _ => true,
        });
        match own {
            Some(Token::Number(_)) => Ok(()),
            Some(Token::Word(next)) if is_rest(next) || next.eq_ignore_ascii_case("magnesium") || next == "Mg" => Ok(()),
            _ => Err(format!("\"{} {w}\": {w} is magnesium. For milligrams write mg in small letters, such as {} mg.", n.typed, n.typed)),
        }
    }

    fn pair(&mut self, notes: &mut Vec<String>) -> Result<(Element, Amount), String> {
        match self.peek().cloned() {
            Some(Token::Word(w)) if !is_rest(&w) => {
                self.at += 1;
                let element = elements::find(&w, notes)?;
                self.skip(true);
                // "Carbon (C) 40%"
                if let Some(Token::Word(again)) = self.peek() {
                    if elements::find(again, &mut Vec::new()).is_ok_and(|e| e.symbol == element.symbol) {
                        self.at += 1;
                        self.skip(true);
                    }
                }
                match self.peek().cloned() {
                    Some(Token::Number(n)) => {
                        self.at += 1;
                        self.check_capital_unit(&n)?;
                        Ok((element, self.amount(n)?))
                    }
                    Some(Token::Word(w)) if is_rest(&w) => {
                        self.at += 1;
                        Ok((element, Amount::Rest))
                    }
                    _ => Err(format!("There is no number for {} ({}). Enter each element with its percentage or mass, such as {EXAMPLE}.", element.symbol, element.name)),
                }
            }
            Some(Token::Mass(_) | Token::Percent) => Err(format!("A unit must follow a number. Enter each element with its percentage or mass, such as {EXAMPLE}.")),
            Some(first) => {
                self.at += 1;
                let (amount, shown) = match first {
                    Token::Number(n) => {
                        let shown = n.typed.clone();
                        (self.amount(n)?, shown)
                    }
                    _ => (Amount::Rest, "rest".to_string()),
                };
                self.skip(true);
                match self.peek().cloned() {
                    Some(Token::Word(w)) if !is_rest(&w) => {
                        self.at += 1;
                        Ok((elements::find(&w, notes)?, amount))
                    }
                    _ => Err(format!("There is no element for \"{shown}\". Write each number next to its element, such as {EXAMPLE}.")),
                }
            }
            None => Err("Nothing entered.".into()),
        }
    }
}

/// Isotopes written with a mass number: "C-13 5%", "13C 5%", "¹³C", "^13C". Their number is
/// always one too many or an error for another reason, so this only explains errors.
fn isotope(input: &str) -> Option<String> {
    let chars: Vec<char> = input.chars().collect();
    let digit = |i: usize| -> Option<u32> {
        let c = *chars.get(i)?;
        c.to_digit(10).or_else(|| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|s| s == c).map(|d| d as u32))
    };
    let digits = |i: usize| (i..).map_while(digit).take(4).fold((0, i), |(n, end), d| (n * 10 + d, end + 1));
    // An amount after it tells "13C 5%" from "13C, 5H".
    let amount_follows = |mut i: usize| {
        while chars.get(i).is_some_and(|c| c.is_whitespace() || matches!(c, ':' | '=')) {
            i += 1;
        }
        starts_number(&chars, i) && read_number(&chars, i, &mut Vec::new()).is_ok_and(|(_, end)| unit_follows(&chars, end))
    };
    let mut i = 0;
    while i < chars.len() {
        let before = i.checked_sub(1).and_then(|b| chars.get(b)).copied();
        let joined = before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '.' | ','));
        let mut shown = i;
        let (word, number, end);
        if digit(i).is_some() {
            let (n, after) = digits(i);
            (word, number) = (word_at(&chars, after), n);
            end = after + word.chars().count();
            let raised = before == Some('^') || !chars[i].is_ascii_digit();
            if before == Some('^') {
                shown -= 1;
            }
            if joined || !(raised || amount_follows(end)) {
                i = after;
                continue;
            }
        } else if chars[i].is_alphabetic() {
            word = word_at(&chars, i);
            let dash = i + word.chars().count();
            if !matches!(chars.get(dash), Some('-' | '\u{2010}' | '\u{2011}')) || digit(dash + 1).is_none() || joined {
                i = dash;
                continue;
            }
            (number, end) = digits(dash + 1);
            if !amount_follows(end) {
                i = end;
                continue;
            }
        } else {
            i += 1;
            continue;
        }
        let text: String = chars[shown..end].iter().collect();
        if let Some(error) = elements::isotope_error(&text, &word, number) {
            return Some(error);
        }
        i = end.max(i + 1);
    }
    None
}

pub fn composition(input: &str, notes: &mut Vec<String>) -> Result<Composition, String> {
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The composition is too long. Enter at most {MAX_CHARS} characters."));
    }
    read(input, notes).map_err(|error| isotope(input).unwrap_or(error))
}

fn read(input: &str, notes: &mut Vec<String>) -> Result<Composition, String> {
    let mut reader = Reader { tokens: tokens(input, notes)?, at: 0 };
    let mut pairs: Vec<(Element, Amount)> = Vec::new();
    loop {
        reader.skip(true);
        if reader.peek().is_none() {
            break;
        }
        let (element, amount) = reader.pair(notes)?;
        if pairs.iter().any(|(e, _)| e.symbol == element.symbol) {
            return Err(format!("{} ({}) is entered twice. Enter each element once, with its total amount.", element.symbol, element.name));
        }
        if pairs.len() == MAX_ELEMENTS {
            return Err(format!("Enter at most {MAX_ELEMENTS} elements."));
        }
        pairs.push((element, amount));
    }
    if pairs.is_empty() {
        return Err(format!("Enter each element with its percentage by mass or its mass, such as {EXAMPLE}."));
    }

    let any = |f: fn(&Amount) -> bool| pairs.iter().any(|(_, a)| f(a));
    let percent = any(|a| matches!(a, Amount::Percent(_)));
    let mass = any(|a| matches!(a, Amount::Mass(..)));
    let bare = any(|a| matches!(a, Amount::Bare(_)));
    let has_rest = any(|a| matches!(a, Amount::Rest));
    if percent && mass {
        return Err("Percentages and masses are mixed. Enter all elements in %, or all as masses.".into());
    }
    if mass && has_rest {
        return Err("\"rest\" works only with percentages. Enter the mass of that element: the mass of the sample minus the other elements.".into());
    }
    if mass && bare {
        let missing: Vec<&str> = pairs.iter().filter(|(_, a)| matches!(a, Amount::Bare(_))).map(|(e, _)| e.symbol).collect();
        return Err(format!("There is no unit for {}. Write the unit after every number, such as Fe 34.97 g, O 15.03 g.", missing.join(", ")));
    }
    let given: f64 = pairs.iter().map(|(_, a)| if let Amount::Percent(n) | Amount::Bare(n) = a { n.value } else { 0.0 }).sum();
    if !mass && bare {
        if !percent && !has_rest && (given - 100.0).abs() > SUM_NOTED + 1e-9 {
            return Err(format!("The numbers have no unit and add up to {}. Write % after percentages by mass, or g after masses, such as Fe 34.97 g, O 15.03 g.", number(given)));
        }
        notes.push("Numbers without a unit were read as percent by mass.".into());
    }

    let mut parts = Vec::new();
    let halves: f64 = pairs.iter().map(|(_, a)| if let Amount::Percent(n) | Amount::Bare(n) = a { n.half } else { 0.0 }).sum();
    let rests = pairs.iter().filter(|(_, a)| matches!(a, Amount::Rest)).count();
    if rests > 1 {
        return Err("Only one element can be the rest.".into());
    }
    for (element, amount) in pairs {
        let (n, factor) = match amount {
            Amount::Percent(n) | Amount::Bare(n) => (n, 1.0),
            Amount::Mass(n, f) => (n, f),
            Amount::Rest => {
                let value = 100.0 - given;
                if value <= 1e-9 {
                    return Err(format!("Nothing is left for {}: the other percentages already add up to {} %.", element.symbol, number(given)));
                }
                notes.push(format!("{} was taken as the rest, {} %.", element.symbol, number(value)));
                parts.push(Part { element, amount: value, half: halves });
                continue;
            }
        };
        if n.value == 0.0 {
            notes.push(format!("{} is 0 and was left out.", element.symbol));
            continue;
        }
        let amount = n.value * factor;
        if mass && !(MIN_MASS..=MAX_MASS).contains(&amount) {
            return Err(format!("The mass of {} is out of range. Masses from {MIN_MASS:e} g to {MAX_MASS:e} g are possible.", element.symbol));
        }
        if !mass && amount > 100.0 {
            return Err(format!("{} has {} %. A percentage by mass cannot be above 100. For masses write g after the numbers.", element.symbol, number(amount)));
        }
        parts.push(Part { element, amount, half: n.half * factor });
    }
    if parts.is_empty() {
        return Err("All amounts are 0. Enter the percentage or mass of each element.".into());
    }
    for p in &parts {
        if !p.element.has_standard_weight() {
            notes.push(format!("{} has no standard atomic weight; {} g/mol, the mass number of one isotope, was used.", p.element.symbol, p.element.weight));
        }
    }
    if mass {
        return Ok(Composition { parts, percent_sum: None });
    }
    let sum: f64 = parts.iter().map(|p| p.amount).sum();
    let gap = 100.0 - sum;
    let (sum_text, gap_text) = (number(sum), number(gap.abs()));
    if gap > SUM_NOTED + 1e-9 {
        return Err(format!(
            "The percentages add up to {sum_text} %, so {gap_text} % is missing. Add the missing element. If the rest is a single element that you know, write for example \"O rest\"; it is not assumed. For the ratio of only these elements, write g instead of %."
        ));
    }
    if gap < -SUM_NOTED - 1e-9 {
        return Err(format!("The percentages add up to {sum_text} %, which is {gap_text} % too much. Check the numbers. If they are masses, write g instead of %."));
    }
    if gap.abs() > SUM_OK + 1e-9 {
        let more = if gap > 0.0 { " If an element is missing, the formula is wrong: 1 % of hydrogen can be several atoms." } else { "" };
        notes.push(format!("The percentages add up to {sum_text} %, not 100 %.{more}"));
    }
    Ok(Composition { parts, percent_sum: Some(sum) })
}

/// "40.57 g for 0.25 mol": an error that says how to divide them.
fn mass_and_amount(chars: &[char]) -> Option<String> {
    let (mut mass, mut amount) = (None, None);
    let mut i = 0;
    while i < chars.len() {
        if !starts_number(chars, i) {
            i += 1;
            continue;
        }
        let (n, end) = read_number(chars, i, &mut Vec::new()).ok()?;
        i = end + chars[end..].iter().take_while(|c| c.is_whitespace()).count();
        let word = word_at(chars, i);
        if let Some(factor) = mass_unit(&word) {
            mass = Some((n.value * factor, format!("{} {word}", n.typed)));
        } else if let "mol" | "mole" | "moles" | "mmol" = word.as_str() {
            amount = Some((n.value * if word == "mmol" { 1e-3 } else { 1.0 }, format!("{} {word}", n.typed)));
        }
    }
    let ((grams, mass), (mol, amount)) = (mass?, amount?);
    let result = if mol > 0.0 && grams > 0.0 { format!(" = {} g/mol", number(round(grams / mol, 4))) } else { String::new() };
    Some(format!("molar_mass: this is a mass and an amount. Divide the mass by the amount and enter the result: {mass} ÷ {amount}{result}."))
}

/// "180.16", "180.16 g/mol", "about 240".
pub fn molar_mass(input: &str, notes: &mut Vec<String>) -> Result<Option<MolarMass>, String> {
    if input.chars().nth(100).is_some() {
        return Err("molar_mass is too long. Enter one number in g/mol, such as 180.16.".into());
    }
    let mut text = input.trim();
    if text.is_empty() {
        return Ok(None);
    }
    for prefix in ["about", "approximately", "approx.", "approx", "ca.", "~", "≈"] {
        if let Some(rest) = text.strip_prefix(prefix) {
            text = rest.trim_start();
            break;
        }
    }
    let shown = shorten(text);
    let invalid = || format!("molar_mass: \"{shown}\" is not a molar mass. Enter one number in g/mol, such as 180.16, or leave it empty.");
    let chars: Vec<char> = text.chars().collect();
    if matches!(chars.first(), Some('-' | '\u{2212}' | '\u{2013}')) {
        return Err("molar_mass cannot be negative. Enter a number in g/mol, such as 180.16.".into());
    }
    if !starts_number(&chars, 0) {
        return Err(invalid());
    }
    let from = notes.len();
    let (n, end) = read_number(&chars, 0, notes).map_err(|e| format!("molar_mass: {e}"))?;
    for note in &mut notes[from..] {
        *note = format!("molar_mass: {note}");
    }
    let unit: String = chars[end..].iter().filter(|c| !c.is_whitespace()).collect();
    let factor = match unit.as_str() {
        "" | "g/mol" | "gmol-1" | "gmol^-1" | "g·mol-1" | "g·mol⁻¹" | "gmol⁻¹" | "g/mole" | "amu" | "u" | "Da" => 1.0,
        "kg/mol" | "kDa" => 1e3,
        "g" => return Err(format!("molar_mass: \"{shown}\" is a mass. If it is the mass of 1 mol, write {} g/mol. Otherwise divide it by the number of moles.", n.typed)),
        _ => return Err(mass_and_amount(&chars).unwrap_or_else(invalid)),
    };
    let value = n.value * factor;
    if !(MIN_MOLAR_MASS..=MAX_MOLAR_MASS).contains(&value) {
        return Err(format!("molar_mass must be from {MIN_MOLAR_MASS} to {MAX_MOLAR_MASS} g/mol."));
    }
    Ok(Some(MolarMass { value, half: n.half * factor }))
}
