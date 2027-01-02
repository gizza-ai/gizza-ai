//! Reads one drink: an optional name with a colon, then the count, the size and the strength.
//! Words that are not on a list are refused: nothing is skipped without a word about it.
use gizza_ai_number_text::{plain, shorten};

use crate::names;
use crate::number;
use crate::sizes::{metric, Country, Size, System, UK_FL_OZ, US_FL_OZ};
use crate::words::{beverage, container, is_about, is_number_word, is_size_name, is_strength_word, tokens, Spaced, Token};

mod finish;

pub const EXAMPLE: &str = "Write for example \"3 x 330 ml at 4.5%\", \"UK pint at 5.2%\" or \"175 ml wine, 13%\".";
const SIZES: &str = "Write the size in ml, such as 330 ml, or use: UK pint (568 ml), US pint (473 ml), half pint, 12 fl oz, single (25 ml), double (50 ml), US shot (1.5 fl oz), small, standard or large glass of wine (125, 175, 250 ml), bottle of wine (750 ml). Common cans are 330, 440 and 500 ml.";

pub struct Drink {
    pub name: Option<String>,
    pub count: u32,
    pub size: Size,
    /// Such as beer: shown, but not used.
    pub words: Vec<String>,
    pub abv: f64,
    /// `40% (80 proof)`
    pub strength: String,
    pub notes: Vec<String>,
}

const TWO_DRINKS: &str = "write each drink on its own line or after a semicolon";

/// A size that was given by a name that only fits some containers and drinks.
enum Named {
    /// small, standard or large
    WineGlass(String),
    /// single or double
    Spirit(String),
    UsShot,
}

struct Parser {
    tokens: Vec<Spaced>,
    at: usize,
    country: Country,
    count: Option<u32>,
    size: Option<Size>,
    strength: Option<(f64, String)>,
    words: Vec<String>,
    /// The containers that were named: can, bottle.
    containers: Vec<String>,
    /// A plural such as cans, which needs a count.
    plural: Option<String>,
    notes: Vec<String>,
    named: Option<Named>,
    /// The size was written as a number with a unit.
    measured: bool,
    /// A count without a multiplication sign: 3 cans, 2 pints.
    bare_count: Option<u32>,
    /// A name that was written without a colon.
    guessed: Option<String>,
}

pub fn line(line: &str, country: Country) -> Result<Drink, String> {
    let (mut name, mut rest) = names::split(line)?;
    let mut notes: Vec<String> = name.as_deref().and_then(names::note).into_iter().collect();
    let guessed = if name.is_none() { names::without_colon(rest) } else { None };
    let guessed = guessed.map(|(found, behind)| {
        rest = behind;
        name = Some(found.clone());
        notes.push("Words in front of the numbers that are not known here were read as the name of the drink. A name does not change the result.".into());
        found
    });
    let mut p = Parser {
        tokens: tokens(rest),
        at: 0,
        country,
        count: None,
        size: None,
        strength: None,
        words: vec![],
        containers: vec![],
        plural: None,
        notes,
        named: None,
        measured: false,
        bare_count: None,
        guessed,
    };
    p.approximately();
    while p.at < p.tokens.len() {
        p.step()?;
    }
    p.finish(name)
}

impl Parser {
    fn word(&self, i: usize) -> &str {
        match self.tokens.get(i).map(|t| &t.token) {
            Some(Token::Word(w, _)) => w,
            _ => "",
        }
    }

    fn number(&self, i: usize) -> Option<&str> {
        match self.tokens.get(i).map(|t| &t.token) {
            Some(Token::Number(n)) => Some(n),
            _ => None,
        }
    }

    fn is_sign(&self, i: usize, signs: &str) -> bool {
        matches!(self.tokens.get(i).map(|t| &t.token), Some(Token::Sign(c)) if signs.contains(*c))
    }

    fn is_times(&self, i: usize) -> bool {
        self.word(i) == "x" || self.is_sign(i, "×*✕✖")
    }

    /// Where a percent sign or word ends.
    fn percent(&self, i: usize) -> Option<usize> {
        match self.word(i) {
            "percent" | "pct" => Some(i + 1),
            "per" if self.word(i + 1) == "cent" => Some(i + 2),
            _ => self.is_sign(i, "%").then_some(i + 1),
        }
    }

    fn approximately(&mut self) {
        if self.is_sign(0, "~≈") || is_about(self.word(0)) {
            self.at = 1;
            self.notes.push("\"About\" was left out: the result is for exactly the size and strength that you wrote.".into());
        }
    }

    fn step(&mut self) -> Result<(), String> {
        let i = self.at;
        match self.tokens[i].token.clone() {
            Token::Number(raw) => self.after_number(&raw),
            Token::Word(word, raw) => self.after_word(&word, &raw),
            Token::Sign(c) => {
                let spaced = self.tokens[i].space_before && self.tokens.get(i + 1).is_some_and(|t| t.space_before);
                let inside = i > 0 && i + 1 < self.tokens.len() && !matches!(self.tokens[i - 1].token, Token::Sign(',' | '-' | '–' | '—' | '@'));
                match c {
                    ',' if inside => self.at += 1,
                    '-' | '–' | '—' if inside && spaced => self.at += 1,
                    '@' if inside => self.at += 1,
                    _ if self.is_times(i) => return self.trailing_count(),
                    _ => return Err(self.wrong_sign(c)),
                }
                Ok(())
            }
        }
    }

    fn wrong_sign(&self, c: char) -> String {
        match c {
            '(' | ')' | '[' | ']' => "Text in brackets is not read. Leave it out, and write a country in front of the unit: \"US pint\".".into(),
            '+' | '&' => "Write each drink on its own line, or put a semicolon between them.".into(),
            '~' | '≈' => Self::not_about(&c.to_string()),
            '½' | '¼' | '¾' | '⅓' | '⅔' => "Fractions are not read. Write \"half pint\" or a decimal number, such as 0.5 L.".into(),
            '-' | '–' | '—' | '−' => "A minus sign or a range such as 4-5% is not read. Write one number, and put spaces around a dash between the size and the strength.".into(),
            '/' => "A slash is not read. Write \"half pint\" or a decimal number for a fraction, and a comma between the size and the strength.".into(),
            '°' | 'º' => "Degrees are not read, because they can mean % ABV, proof or sugar. Write the strength in %, such as 40%.".into(),
            ':' => "There is a second colon. Only the name of the drink has a colon after it. If there are two drinks, write each on its own line or after a semicolon.".into(),
            _ => format!("The sign \"{c}\" is not expected there. {EXAMPLE}"),
        }
    }

    fn not_about(raw: &str) -> String {
        format!("Leave out \"{raw}\": the result is for exactly the numbers that you write, such as 330 ml at 5%.")
    }

    fn set_count(&mut self, count: u32) -> Result<(), String> {
        match self.count.replace(count) {
            None => Ok(()),
            Some(first) => Err(format!("There are two counts, {first} and {count}. If it is one kind of drink, multiply them and write one, such as {} x 330 ml. If there are two kinds, {TWO_DRINKS}.", u64::from(first) * u64::from(count))),
        }
    }

    fn set_size(&mut self, size: Size) -> Result<(), String> {
        let second = size.short();
        match self.size.replace(size) {
            None => Ok(()),
            Some(first) => Err(format!("There are two sizes, {} and {second}. Keep one, or write each drink on its own line or after a semicolon.", first.short())),
        }
    }

    fn set_strength(&mut self, raw: &str, proof: bool) -> Result<(), String> {
        let abv = number::strength(raw, proof, &mut self.notes)?;
        let percent = format!("{}%", plain(abv, 7));
        let shown = if proof { format!("{percent} ({} proof)", plain(abv * 2.0, 7)) } else { percent };
        if proof {
            match self.country {
                Country::Us => {}
                Country::NotGiven => self.notes.push("Proof was read as US proof, which is twice the % ABV. The old British proof is different.".into()),
                _ => return Err(format!("Proof is only read as US proof, and the country is not the US. Write the strength in %: {raw} US proof is {}%.", plain(abv, 7))),
            }
        }
        match self.strength.replace((abv, shown.clone())) {
            None => Ok(()),
            Some((_, first)) => Err(format!("There are two strengths, {first} and {shown}. Keep one, or write each drink on its own line or after a semicolon.")),
        }
    }

    /// A country in front of a unit, and where the unit is.
    fn prefix(&self, i: usize) -> (Option<System>, usize) {
        match self.word(i) {
            "us" | "usa" | "american" => (Some(System::Us), i + 1),
            "uk" | "british" | "imperial" => (Some(System::Uk), i + 1),
            _ => (None, i),
        }
    }

    /// `pint`, `half pint`, `half a pint`: is it a half, is it a plural, the country and the end.
    fn pint(&self, i: usize) -> Option<(bool, bool, Option<System>, usize)> {
        let (before, mut i) = self.prefix(i);
        let half = self.word(i) == "half";
        let mut system = before;
        if half {
            i += 1;
            if self.is_sign(i, "-") || self.word(i) == "a" {
                i += 1;
            }
            if system.is_none() {
                (system, i) = self.prefix(i);
            }
        }
        let plural = match self.word(i) {
            "pint" => false,
            "pints" => true,
            _ => return None,
        };
        Some((half, plural, system, i + 1))
    }

    fn pint_system(&self, written: Option<System>) -> Result<Option<System>, String> {
        match (written, self.country) {
            (Some(s), _) => Ok(Some(s)),
            (None, Country::Uk) => Ok(Some(System::Uk)),
            (None, Country::Us) => Ok(Some(System::Us)),
            (None, Country::NotGiven) => Ok(None),
            (None, Country::Australia) => Err("A pint in Australia is 570 ml in most places and 425 ml in South Australia. Write the size in ml.".into()),
        }
    }

    /// `fl oz`, `oz`, with a country in front or not.
    fn fluid_ounce(&self, i: usize) -> Option<(Option<System>, bool, usize)> {
        let (system, i) = self.prefix(i);
        match (self.word(i), self.word(i + 1)) {
            ("fl", "oz") | ("fluid", "ounce" | "ounces" | "oz") => Some((system, true, i + 2)),
            ("floz", _) => Some((system, true, i + 1)),
            ("oz" | "ounce" | "ounces", _) => Some((system, false, i + 1)),
            _ => None,
        }
    }

    /// single, double, US shot, large glass of wine: the size, if it is a plural, and the end.
    fn named(&mut self, i: usize) -> Result<Option<(Size, bool, usize)>, String> {
        let word = self.word(i).to_string();
        if let (Some(System::Us), j) = self.prefix(i) {
            let plural = self.word(j) == "shots";
            if !plural && self.word(j) != "shot" {
                return Ok(None);
            }
            self.named = Some(Named::UsShot);
            return Ok(Some((Size::us_shot(), plural, j + 1)));
        }
        let uk_only = |what: &str, ml: u32| match self.country {
            Country::NotGiven | Country::Uk => Ok(()),
            _ => Err(format!("\"{what}\" is only known as a UK measure of {ml} ml, and the country is not the UK. Write the size in ml or fl oz.")),
        };
        if let Some((one, ml, large)) = match word.as_str() {
            "single" | "singles" => Some(("single", 25, 35)),
            "double" | "doubles" => Some(("double", 50, 70)),
            _ => None,
        } {
            let next = self.word(i + 1).to_string();
            if matches!(next.as_str(), "shot" | "shots") {
                return Err(format!("A {one} shot is {ml} ml in the UK and {} fl oz in the US. Write the size in ml or fl oz.", if ml == 25 { "1.5" } else { "3" }));
            }
            uk_only(one, ml)?;
            self.notes.push(format!("A {one} was read as the UK measure of {ml} ml. Some bars pour {large} ml: then write {large} ml."));
            let end = if matches!(next.as_str(), "measure" | "measures") { i + 2 } else { i + 1 };
            let plural = word.ends_with('s') || next == "measures";
            self.named = Some(Named::Spirit(word));
            return Ok(Some((Size::of(one, f64::from(ml)), plural, end)));
        }
        let (ml, name) = match word.as_str() {
            "small" => (125, "small"),
            "medium" | "standard" => (175, "standard"),
            "large" => (250, "large"),
            _ => return Ok(None),
        };
        // Only for wine: a large glass of beer has no fixed size. The words of the wine stay.
        let mut j = i + 1;
        let mut plural = false;
        if matches!(self.word(j), "glass" | "glasses") {
            plural = self.word(j) == "glasses";
            j += 1;
        }
        let end = j;
        while matches!(self.word(j), "of" | "red" | "white" | "rosé" | "rose" | "sparkling") {
            j += 1;
        }
        let is_wine = |w: &str| matches!(w, "wine" | "wines");
        if !is_wine(self.word(j)) && !self.words.iter().any(|w| is_wine(&w.to_lowercase())) {
            return Err(format!("\"{word}\" has a fixed size only for a glass of wine. {SIZES}"));
        }
        uk_only(&format!("{name} glass of wine"), ml)?;
        self.notes.push(format!("A {name} glass of wine was read as the UK size of {ml} ml. If yours is different, write the size in ml."));
        self.named = Some(Named::WineGlass(word));
        Ok(Some((Size::of(&format!("{name} glass"), f64::from(ml)), plural, end)))
    }

    fn after_number(&mut self, raw: &str) -> Result<(), String> {
        let mut i = self.at + 1;
        // 12-oz can, 80-proof
        let is_unit = |w: &str| metric(w).is_some() || matches!(w, "oz" | "ounce" | "fl" | "proof");
        if self.is_sign(i, "-") && !self.tokens[i].space_before && is_unit(self.word(i + 1)) && !self.tokens[i + 1].space_before {
            i += 1;
        }
        if let Some(end) = self.percent(i) {
            self.at = self.after_percent(end);
            return self.set_strength(raw, false);
        }
        if self.word(i) == "proof" {
            self.at = i + 1;
            return self.set_strength(raw, true);
        }
        if let Some((factor, unit)) = metric(self.word(i)) {
            // 3,5 cl,40% can also be three columns: the count 3, then 5 cl.
            let columns = (i..self.tokens.len()).any(|k| self.is_sign(k, ",") && self.tokens.get(k + 1).is_some_and(|t| !t.space_before));
            self.at = i + 1;
            self.measured = true;
            let ml = number::volume(raw, unit, factor, columns, &mut self.notes)?;
            let shown = plain(ml / factor, 7);
            return self.set_size(if unit == "ml" { Size::Fixed { ml, label: format!("{shown} ml") } } else { Size::of(&format!("{shown} {unit}"), ml) });
        }
        if let Some((written, is_fluid, end)) = self.fluid_ounce(i) {
            self.at = end;
            self.measured = true;
            let system = written.unwrap_or(match self.country {
                Country::Uk | Country::Australia => System::Uk,
                _ => System::Us,
            });
            let ounce = if system == System::Uk { UK_FL_OZ } else { US_FL_OZ };
            let ml = number::volume(raw, "fl oz", ounce, false, &mut self.notes)?;
            if !is_fluid {
                self.notes.push("\"oz\" was read as fluid ounces.".into());
            }
            if written.is_none() && self.country == Country::NotGiven {
                self.notes.push("Fluid ounces were read as US fluid ounces of 29.57 ml. For the UK ones of 28.41 ml, write \"UK fl oz\".".into());
            }
            return self.set_size(Size::of(&format!("{} {} fl oz", plain(ml / ounce, 7), system.name()), ml));
        }
        if let Some((half, plural, written, end)) = self.pint(i) {
            self.at = end;
            let system = self.pint_system(written)?;
            if raw.bytes().all(|b| b.is_ascii_digit()) {
                let n = number::count(raw)?;
                // 3 x 1 pint is fine, 3 x 2 pints has two counts.
                if n != 1 || self.count.is_none() {
                    self.set_count(n)?;
                    self.bare_count = Some(n);
                }
                if plural {
                    self.plural = Some("pints".into());
                }
                return self.set_size(Size::Pint { amount: 1.0, half, system });
            }
            if half {
                return Err(format!("\"{raw}\" half pints is not a whole number. {EXAMPLE}"));
            }
            let pint = System::Us.pint_ml();
            let amount = number::volume(raw, if plural { "pints" } else { "pint" }, pint, false, &mut self.notes)? / pint;
            if !plural && amount >= f64::from(finish::UNCLEAR_PINTS) {
                return Err(format!("It is not clear what {raw} is in front of \"pint\". Write \"{raw} pints\" if it is the number of pints, or \"pint\" alone for one."));
            }
            return self.set_size(Size::Pint { amount, half, system });
        }
        if self.is_times(i) {
            return self.leading_count(raw, i);
        }
        if let Some(next) = self.number(i) {
            return Err(self.two_numbers(raw, next, i));
        }
        if self.is_sign(i, "-–—−") && self.number(i + 1).is_some() {
            return Err(self.wrong_sign('-'));
        }
        if self.word(i) == "pack" || (self.is_sign(i, "-") && self.word(i + 1) == "pack") {
            return Err(format!("Write a pack as a multiplication, such as {raw} x 330 ml at 5%."));
        }
        if is_strength_word(self.word(i)) || matches!(self.word(i), "vol" | "volume") {
            return Err(Self::no_percent(raw));
        }
        // 2 cans of 330 ml, 3 beers, 2 large glasses of wine, 2 doubles
        let is_noun = container(self.word(i)).or(beverage(self.word(i))).is_some();
        if is_noun || self.named_ahead(i) {
            let n = number::count(raw)?;
            self.set_count(n)?;
            self.bare_count = Some(n);
            self.at = i;
            return Ok(());
        }
        if matches!(self.tokens.get(i).map(|t| &t.token), None | Some(Token::Sign(',' | '@')) | Some(Token::Word(..))) && (self.word(i).is_empty() || matches!(self.word(i), "at" | "of")) {
            return Err(match (&self.size, &self.strength) {
                (Some(_), Some(_)) => format!("It is not clear what {raw} is. If it is the count, write it first: {raw} x 330 ml at 5%."),
                (Some(_), None) => Self::no_percent(raw),
                _ => format!("{raw} has no unit. Write {raw} ml if it is the size. A strength needs a % sign and a count an x, such as 3 x 330 ml at 5%.{}", self.or_name(raw)),
            });
        }
        self.at = i;
        Err(self.unknown(i))
    }

    /// `1 000 ml`, `3 330 ml`, `4.5 330 ml`: what to write instead, in a form that is accepted.
    fn two_numbers(&self, raw: &str, next: &str, i: usize) -> String {
        let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
        // All groups of three digits, or a group that cannot be a number alone, such as 000.
        let mut joined = raw.to_string();
        let mut end = i;
        while let Some(group) = self.number(end).filter(|g| digits(raw) && raw.len() < 4 && !raw.starts_with('0') && digits(g) && (g.len() == 3 || g.starts_with('0'))) {
            joined.push_str(group);
            end += 1;
        }
        let is_joined = end > i;
        let end = end.max(i + 1);
        let unit = match metric(self.word(end)) {
            Some((_, unit)) => format!(" {unit}"),
            None if self.is_times(end) => " x 330 ml".into(),
            None if self.fluid_ounce(end).is_some() => " fl oz".into(),
            None if self.percent(end).is_some() => "%".into(),
            None => String::new(),
        };
        let what = if joined.len() > 15 {
            format!("The number that begins with {raw} has spaces in it. Write it without them.")
        } else if is_joined && next.starts_with('0') {
            format!("There is a space in the number. Write {joined}{unit} without the space.")
        } else if number::count(raw).is_ok() && !unit.is_empty() && !unit.ends_with(['x', '%']) && !self.is_times(end) {
            let together = if is_joined { format!(" If it is one number, write {joined}{unit} without the space.") } else { String::new() };
            let size = if end > i + 1 { String::new() } else { format!(" If it is the count, write {raw} x {next}{unit}.") };
            format!("It is not clear what {raw} is.{size}{together}")
        } else if is_joined && !unit.is_empty() {
            format!("It is not clear what {raw} is. If it is one number, write {joined}{unit} without the space.")
        } else if !unit.is_empty() && !self.is_times(end) && unit != "%" && raw.replace(',', ".").parse::<f64>().is_ok_and(|n| n <= number::MAX_ABV) {
            format!("It is not clear what {raw} is. If it is the strength, write {raw}%.")
        } else {
            let small = raw.replace(',', ".").parse::<f64>().is_ok_and(|n| n < 10.0);
            format!("It is not clear what {raw} is. Write its unit, such as {raw} {}.", if small { "L" } else { "ml" })
        };
        what + &self.or_name(raw)
    }

    /// The first number after a name without a colon can belong to the name: Heineken 0.0.
    fn or_name(&self, raw: &str) -> String {
        match &self.guessed {
            Some(name) if self.at == 0 => format!(" If {raw} belongs to the name, put a colon behind it: \"{name} {raw}: 330 ml at 5%\"."),
            _ => String::new(),
        }
    }

    /// 0.05 could be 5% as a fraction, or 0.05%.
    fn no_percent(raw: &str) -> String {
        match raw.replace(',', ".").parse::<f64>() {
            Ok(v) if v > 0.0 && v < 1.0 => format!("The strength {raw} has no % sign. Write {}% or {raw}%, whichever you mean.", plain(v * 100.0, 10)),
            _ => format!("The strength {raw} has no % sign. Write {raw}%."),
        }
    }

    fn named_ahead(&self, i: usize) -> bool {
        let (_, j) = self.prefix(i);
        is_size_name(self.word(j)) || j > i && matches!(self.word(j), "shot" | "shots")
    }

    /// `3 x` in front of a size.
    fn leading_count(&mut self, raw: &str, times: usize) -> Result<(), String> {
        let next = times + 1;
        let fits = self.number(next).is_some_and(|_| self.percent(next + 1).is_none()) || self.pint(next).is_some() || self.named_ahead(next) || container(self.word(next)).or(beverage(self.word(next))).is_some();
        if self.size.is_some() {
            return Err(if fits {
                format!("A second drink begins at \"{raw} x\". Write each drink on its own line, or put a semicolon between them.")
            } else {
                format!("\"{raw} x\" is behind the size. Write the count first: \"{raw} x 330 ml at 5%\".")
            });
        }
        if !fits {
            return Err(format!("After \"{raw} x\" comes the size. {EXAMPLE}"));
        }
        self.at = next;
        self.set_count(number::count(raw)?)
    }

    /// `330 ml 4.5% x 3`, or the x in `3 cans x 330 ml`.
    fn trailing_count(&mut self) -> Result<(), String> {
        let i = self.at;
        let Some(raw) = self.number(i + 1).map(str::to_string) else {
            return Err(format!("A number is missing at the multiplication sign. {EXAMPLE}"));
        };
        if self.size.is_none() && self.count.is_some() && !self.containers.is_empty() {
            self.at = i + 1;
            return Ok(());
        }
        let alone = self.tokens.get(i + 2).map_or(true, |_| self.is_sign(i + 2, ",@") || self.word(i + 2) == "at" || self.number(i + 2).is_some() || container(self.word(i + 2)).is_some());
        if self.size.is_none() && self.containers.is_empty() || !alone {
            return Err(format!("The multiplication sign is not clear there. It is only for the count, which comes first. {EXAMPLE}"));
        }
        self.at = i + 2;
        self.set_count(number::count(&raw)?)
    }

    /// What may follow a percent sign: ABV, vol, alc./vol., alcohol by volume.
    fn after_percent(&self, mut i: usize) -> usize {
        if self.word(i) == "abv" {
            return i + 1;
        }
        let alcohol = matches!(self.word(i), "alc" | "alcohol");
        if alcohol {
            i += 1;
        }
        let link = self.word(i) == "by" || alcohol && self.is_sign(i, "/");
        let j = if link { i + 1 } else { i };
        if matches!(self.word(j), "vol" | "volume") { j + 1 } else { i }
    }

    fn after_word(&mut self, word: &str, raw: &str) -> Result<(), String> {
        let i = self.at;
        if let Some((half, plural, written, end)) = self.pint(i) {
            self.at = end;
            if plural {
                self.plural = Some(raw.to_string());
            }
            let system = self.pint_system(written)?;
            return self.set_size(Size::Pint { amount: 1.0, half, system });
        }
        if let Some((size, plural, end)) = self.named(i)? {
            self.at = end;
            if plural {
                self.plural = Some("glasses or measures".into());
            }
            return self.set_size(size);
        }
        if word == "x" {
            return self.trailing_count();
        }
        if is_strength_word(word) {
            let j = if self.is_sign(i + 1, ":") { i + 2 } else { i + 1 };
            let Some(n) = self.number(j).map(str::to_string) else {
                return Err(format!("After \"{raw}\" comes the strength, such as ABV 5.2%."));
            };
            let end = self.percent(j + 1).ok_or_else(|| Self::no_percent(&n))?;
            self.at = self.after_percent(end);
            return self.set_strength(&n, false);
        }
        self.at += 1;
        if matches!(word, "of" | "at" | "with") && i + 1 < self.tokens.len() {
            return Ok(());
        }
        if word == "each" && self.count.is_some() {
            return Ok(());
        }
        if matches!(word, "a" | "an") && self.count.is_none() && self.size.is_none() && i + 1 < self.tokens.len() {
            self.count = Some(1);
            return Ok(());
        }
        if let Some(plural) = container(word) {
            if let Some(first) = self.containers.first() {
                return Err(format!("There are two containers, {first} and {word}. Keep one, or write each drink on its own line."));
            }
            self.containers.push(word.to_string());
            if plural {
                self.plural = Some(word.to_string());
            }
            return Ok(());
        }
        if let Some(plural) = beverage(word) {
            self.words.push(if plural { raw.get(..raw.len() - 1).unwrap_or(raw) } else { raw }.to_string());
            if plural {
                self.plural = Some(word.to_string());
            }
            return Ok(());
        }
        Err(self.unknown(i))
    }

    fn unknown(&self, i: usize) -> String {
        let Some(Token::Word(word, raw)) = self.tokens.get(i).map(|t| &t.token) else {
            return match self.tokens.get(i).map(|t| &t.token) {
                Some(Token::Sign(c)) => self.wrong_sign(*c),
                _ => format!("Something is missing at the end. {EXAMPLE}"),
            };
        };
        match word.as_str() {
            "and" | "plus" => "Write each drink on its own line, or put a semicolon between them.".into(),
            "pack" | "packs" | "crate" | "case" => "Write a pack as a multiplication, such as 6 x 330 ml at 5%.".into(),
            "by" | "weight" | "abw" => "Only the strength by volume (% ABV) is read, not by weight.".into(),
            "us" | "usa" | "american" | "uk" | "british" | "imperial" => format!("\"{raw}\" must be in front of the unit, such as 12 US fl oz, UK pint or US shot."),
            "schooner" | "schooners" | "pot" | "middy" | "nip" | "magnum" | "magnums" | "half" => format!("\"{raw}\" has no size here. {SIZES}"),
            "each" => "\"each\" needs a count in front, such as 3 x 330 ml at 5% each. For one drink, leave it out.".into(),
            w if is_about(w) => Self::not_about(raw),
            w if w == "one" || is_number_word(w) => format!("Write \"{raw}\" with digits, such as 2 x 330 ml."),
            _ => {
                let word = shorten(raw, 30);
                let name = if i == 0 && word.chars().count() > 2 { word.as_str() } else { "My drink" };
                let second = if self.size.is_some() && self.strength.is_some() { format!(" If a second drink begins there, {TWO_DRINKS}.") } else { String::new() };
                format!("\"{word}\" is not known here.{second} A name goes in front, with a colon: \"{name}: 330 ml at 5%\". Count, size and strength are written like 3 x 330 ml at 4.5%.")
            }
        }
    }
}
