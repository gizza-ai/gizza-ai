//! What is checked when the whole line is read: it does not depend on the order of the words.
use super::{Drink, Named, Parser, SIZES};
use crate::sizes::{Country, Size};

/// From here a number in front of a singular is not simply a count: 8, 16 and 20 fl oz are pints
/// and half pints, 25 ml is a single.
pub(super) const UNCLEAR_PINTS: u32 = 8;
const UNCLEAR_COUNT: u32 = 25;

fn is_kind_of_wine(word: &str) -> bool {
    matches!(word.to_lowercase().as_str(), "wine" | "red" | "white" | "rosé" | "rose" | "sparkling")
}

/// Colours are left out: white rum.
fn is_no_spirit(word: &str) -> bool {
    matches!(
        word.to_lowercase().as_str(),
        "beer" | "lager" | "ale" | "cider" | "stout" | "wine" | "prosecco" | "champagne" | "cava" | "port" | "sherry" | "sake" | "mead" | "seltzer" | "alcopop"
    )
}

impl Parser {
    /// small is for a glass of wine and single for a spirit, wherever the other words are in the line.
    fn named_size_fits(&self) -> Result<(), String> {
        let container = |fits: fn(&str) -> bool| self.containers.iter().find(|c| !fits(c));
        let refuse = |word: &str, other: &str, only: &str, ml: u32| {
            Err(format!("\"{word}\" together with \"{other}\" has no fixed size here: {only}. Write the size in ml instead of \"{word}\", such as {ml} ml."))
        };
        match &self.named {
            Some(Named::WineGlass(word)) => {
                let other = container(|c| matches!(c, "glass" | "glasses" | "drink" | "drinks")).or_else(|| self.words.iter().find(|w| !is_kind_of_wine(w)));
                other.map_or(Ok(()), |o| refuse(word, o, "small, standard and large are only the sizes of a glass of wine", 750))
            }
            Some(Named::Spirit(word)) => {
                let other = container(|c| matches!(c, "measure" | "measures" | "drink" | "drinks")).or_else(|| self.words.iter().find(|w| is_no_spirit(w)));
                other.map_or(Ok(()), |o| refuse(word, o, "single and double are only measures of spirits", 330))
            }
            Some(Named::UsShot) => {
                let other = container(|c| !matches!(c, "can" | "cans" | "tin" | "tins" | "bottle" | "bottles"));
                other.map_or(Ok(()), |o| refuse("US shot", o, "a US shot is a small glass of 1.5 fl oz", 330))
            }
            None => Ok(()),
        }
    }

    pub(super) fn finish(mut self, name: Option<String>) -> Result<Drink, String> {
        let is_bottle = self.containers.iter().any(|c| c.starts_with("bottle"));
        let is_shot = self.containers.iter().any(|c| c.starts_with("shot"));
        self.named_size_fits()?;
        let is_wine = self.words.iter().any(|w| matches!(w.to_lowercase().as_str(), "wine" | "prosecco" | "champagne" | "cava"))
            && self.words.iter().all(|w| is_kind_of_wine(w) || matches!(w.to_lowercase().as_str(), "prosecco" | "champagne" | "cava" | "port" | "sherry"));
        if self.size.is_none() && is_bottle && is_wine {
            self.size = Some(Size::of("bottle", 750.0));
            self.notes.push("A bottle of wine was read as 750 ml. If yours is different, write the size in ml.".into());
        }
        if self.size.is_none() && is_shot {
            if self.country != Country::Us {
                return Err("A shot is 1.5 fl oz in the US, 25 or 35 ml in the UK and often 30 ml in Australia. Write \"US shot\" or the size in ml.".into());
            }
            self.size = Some(Size::us_shot());
        }
        let size = match self.size {
            Some(size) => size,
            None => {
                let what = self.containers.first().map_or(String::new(), |c| format!(" (\"{c}\" has no fixed size)"));
                let hint = match self.count {
                    Some(n) if n >= 25 => format!(" {n} was read as the count: if it is the size, write {n} ml."),
                    _ => String::new(),
                };
                return Err(format!("The size of the drink is missing{what}.{hint} {SIZES}"));
            }
        };
        let Some((abv, strength)) = self.strength else {
            return Err("The strength is missing. Write the % ABV from the label, such as 5%.".into());
        };
        // Mini 2 bottles of wine: the unknown word could be about the size.
        if let (Some(name), false, Size::Fixed { .. }) = (&self.guessed, self.measured, &size) {
            return Err(format!("\"{name}\" is not known here, and it could say something about the size. Write the size in ml, or put a colon behind the name: \"{name}: 750 ml at 13%\"."));
        }
        if let Some(n) = self.bare_count {
            let plural = self.plural.is_some();
            let from = if matches!(size, Size::Pint { .. }) { UNCLEAR_PINTS } else { UNCLEAR_COUNT };
            if let (Some(name), false, 2..) = (&self.guessed, plural, n) {
                return Err(format!("It is not clear if {n} is the count or belongs to the name. Write \"{name}: {n} x 330 ml at 5%\" or \"{name} {n}: 330 ml at 5%\"."));
            }
            if !self.measured && !plural && n >= from {
                let short = size.short();
                let what = short.split(" (").next().unwrap_or(&short);
                return Err(format!("It is not clear if {n} is the count or the size. For {n} drinks write \"{n} x {what}\". For one, write \"{what}\" without the number, or only the size with its unit, such as 330 ml."));
            }
            if n >= UNCLEAR_COUNT {
                self.notes.push(format!("{n} was read as the count, so {n} drinks. If it is the size, write it with its unit, such as {n} ml."));
            }
        }
        let count = match (self.count, self.plural) {
            (Some(n), _) => n,
            (None, Some(word)) => return Err(format!("It is not clear how many {word} there are. Write the count first, such as 3 x 330 ml at 5%.")),
            (None, None) => 1,
        };
        Ok(Drink { name, count, size, words: self.words, abv, strength, notes: self.notes })
    }
}
