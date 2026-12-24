//! Reads dice notation. What could mean two things is an error that says how
//! to write it, or is read the usual way with a note.
use crate::{Dice, Term, DEFAULT_ROWS, MAX_CHARS, MAX_NUMBER, MAX_ROWS, MAX_TARGET};

const EXAMPLES: &str = "such as 3d6, 2d20kh1 + 5 or 4d6dl1";

pub(crate) fn roll(text: &str) -> Result<(Vec<Term>, Vec<String>), String> {
    let text = text.trim();
    if text.is_empty() {
        return Err(format!("Enter a roll in dice notation, {EXAMPLES}."));
    }
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The roll is too long: at most {MAX_CHARS} characters are possible."));
    }
    let chars = text
        .chars()
        .map(|c| match c {
            '−' | '–' => '-',
            '×' | '·' => '*',
            c => c.to_ascii_lowercase(),
        })
        .collect();
    let mut p = Parser { chars, at: 0, notes: Vec::new() };
    let mut terms = Vec::new();
    let mut sign = 1;
    p.space();
    if p.eat('-') {
        sign = -1;
    } else {
        p.eat('+');
    }
    loop {
        let mut term = p.term()?;
        term.factor *= sign;
        terms.push(term);
        sign = match p.next() {
            None => break,
            Some('+') => 1,
            Some('-') => -1,
            Some(_) => {
                p.at -= 1;
                return Err(p.unexpected());
            }
        };
    }
    if terms.iter().all(|t| t.dice.is_none()) {
        return Err(format!("There are no dice in this roll. Write the number of dice, d and the number of faces, {EXAMPLES}."));
    }
    let mut notes: Vec<String> = Vec::new();
    for note in p.notes {
        if !notes.contains(&note) {
            notes.push(note);
        }
    }
    Ok((terms, notes))
}

struct Parser {
    chars: Vec<char>,
    at: usize,
    notes: Vec<String>,
}

impl Parser {
    fn space(&mut self) {
        while self.chars.get(self.at).is_some_and(|c| c.is_whitespace()) {
            self.at += 1;
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.space();
        self.chars.get(self.at).copied()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek();
        self.at += usize::from(c.is_some());
        c
    }

    fn eat(&mut self, c: char) -> bool {
        let found = self.peek() == Some(c);
        self.at += usize::from(found);
        found
    }

    fn number(&mut self) -> Result<Option<u32>, String> {
        self.space();
        let digits: String = self.chars[self.at..].iter().take_while(|c| c.is_ascii_digit()).collect();
        self.at += digits.len();
        if digits.is_empty() {
            return Ok(None);
        }
        digits.parse().ok().filter(|n| *n <= MAX_NUMBER).map(Some).ok_or_else(|| format!("{digits} is too large: numbers in a roll can be at most {MAX_NUMBER}."))
    }

    /// Factors joined with *, at most one of them dice.
    fn term(&mut self) -> Result<Term, String> {
        let mut term = Term { factor: 1, dice: None };
        loop {
            let number = self.number()?;
            if self.eat('d') {
                let dice = self.dice(number)?;
                if term.dice.replace(dice).is_some() {
                    return Err("Dice can only be multiplied by a whole number, not by other dice.".into());
                }
                if term.factor != 1 {
                    self.notes.push(format!("{0} * dice was read as the total of one roll times {0}. To roll the dice {0} times and add everything, multiply the number of dice instead.", term.factor));
                }
            } else {
                let n = number.ok_or_else(|| self.unexpected())?;
                term.factor *= i64::from(n);
                if term.factor > i64::from(MAX_NUMBER) {
                    return Err(format!("The multiplied numbers are too large: at most {MAX_NUMBER} is possible."));
                }
            }
            if !self.eat('*') {
                break;
            }
        }
        if term.factor == 0 && term.dice.is_some() {
            return Err("Dice cannot be multiplied by 0: the total would always be 0.".into());
        }
        Ok(term)
    }

    /// What follows the d.
    fn dice(&mut self, count: Option<u32>) -> Result<Dice, String> {
        let count = count.unwrap_or(1);
        if count == 0 {
            return Err("The number of dice is 0. Roll at least 1 die, such as 1d6.".into());
        }
        let (faces, fudge) = if self.eat('%') {
            (100, false)
        } else if self.eat('f') {
            (3, true)
        } else {
            match self.number()? {
                Some(0) => return Err("A die with 0 faces is not possible. Write the number of faces after d, such as 1d6.".into()),
                Some(n) => (n, false),
                None if self.peek().is_none_or(|c| "+-*kd".contains(c)) => return Err(format!("The number of faces is missing after d. For six-sided dice write {count}d6.")),
                None => return Err(self.unexpected()),
            }
        };
        if faces == 66 || faces == 666 {
            let tables = if faces == 66 { "1d6*10 + 1d6" } else { "1d6*100 + 1d6*10 + 1d6" };
            self.notes.push(format!("d{faces} was read as a die with {faces} faces. For the d{faces} of tabletop games, where every digit is a d6, write {tables}."));
        }
        let mut dice = Dice { count, faces, fudge, drop_low: 0, drop_high: 0 };
        let name = format!("{count}d{}", if fudge { "F".into() } else { faces.to_string() });
        self.modifiers(&mut dice, &name)?;
        Ok(dice)
    }

    fn modifiers(&mut self, dice: &mut Dice, name: &str) -> Result<(), String> {
        let mut found: Vec<String> = Vec::new();
        while let Some(verb @ ('k' | 'd')) = self.peek() {
            let start = self.at;
            if self.chars[start..].starts_with(&['d', 'i', 's']) {
                break;
            }
            self.at += 1;
            let end = [('h', 'h'), ('l', 'l')].into_iter().find(|(c, _)| self.eat(*c)).map(|(_, end)| end);
            let given = self.number()?;
            if end.is_none() && given.is_none() && self.peek().is_some_and(|c| !"+-*".contains(c)) {
                return Err(self.unexpected());
            }
            let n = given.unwrap_or(1);
            let full = format!("{verb}{}{n}", end.unwrap_or(if verb == 'k' { 'h' } else { 'l' }));
            if n == 0 {
                return Err(format!("{full} is not possible: the number of dice to keep or drop must be at least 1."));
            }
            let missing_plus = if verb == 'd' && end.is_none() { format!(" If d{n} is another die, write a plus: {name} + 1d{n}.") } else { String::new() };
            if verb == 'k' && n > dice.count {
                return Err(format!("{full} keeps more dice than {name} has."));
            }
            if verb == 'd' && n >= dice.count {
                return Err(format!("{full} would leave no dice of {name}.{missing_plus}"));
            }
            if !found.is_empty() {
                let both = ["dh", "dl"].iter().all(|k| found[0].starts_with(k) || full.starts_with(k));
                if found.len() > 1 || !both {
                    return Err(format!("{} and {full} on the same dice are not clear. Use one of them, or drop from both ends with dl and dh, such as 4d6dl1dh1.{missing_plus}", found.join(", ")));
                }
            }
            let rest = dice.count - n;
            match &full[..2] {
                "kh" => dice.drop_low = rest,
                "kl" => dice.drop_high = rest,
                "dl" => dice.drop_low = n,
                _ => dice.drop_high = n,
            }
            if dice.drop_low + dice.drop_high >= dice.count {
                return Err(format!("{} and {full} would leave no dice of {name}.", found.join(", ")));
            }
            let written: String = self.chars[start..self.at].iter().filter(|c| !c.is_whitespace()).collect();
            if end.is_none() || given.is_none() {
                let other = full.replace(['h', 'l'], if full.contains('h') { "l" } else { "h" });
                let (verb, end, opposite) = (if verb == 'k' { "keep" } else { "drop" }, if full.contains('h') { "highest" } else { "lowest" }, if full.contains('h') { "lowest" } else { "highest" });
                self.notes.push(format!("{written} was read as {full}, {verb} the {end} {n}. For the {opposite} write {other}."));
            }
            if verb == 'k' && rest == 0 {
                self.notes.push(format!("{full} changes nothing, because it only applies to {name}, the dice directly before it."));
            }
            found.push(full);
        }
        Ok(())
    }

    /// The error for the character at the current position.
    fn unexpected(&mut self) -> String {
        let Some(c) = self.peek() else {
            return "The roll ends too early: a number or dice are missing at the end.".into();
        };
        let rest = &self.chars[self.at..];
        let starts = |s: &str| s.chars().zip(rest).filter(|(a, b)| a == *b).count() == s.len();
        let advice = match c {
            ',' => "Write numbers without thousands separators, such as 1000, and calculate one roll at a time.",
            '.' => "Only whole numbers are possible, without thousands separators.",
            '/' | '÷' | ':' => "Division is not supported, because games round differently. Calculate the roll without it.",
            '(' | ')' | '[' | ']' | '{' | '}' => "Brackets are not supported. Multiply each part instead, such as 2d6*2 + 6 for (2d6 + 3)*2.",
            '!' => "Exploding dice are not supported, because their totals have no upper limit.",
            '>' | '<' | '=' => "This could compare the total or count single dice. To compare the total, enter the number as target. Counting successes is not supported.",
            'x' => "x could multiply or mark exploding dice. To multiply the total write *, such as 5d4*10. Exploding dice are not supported.",
            'r' => "Rerolls are not supported, because r means one reroll in some programs and repeated rerolls in others.",
            'w' => "Write d for dice, such as 3d6.",
            'h' | 'l' => "To keep dice write kh or kl, to drop dice write dh or dl, with a number and directly after the dice, such as 4d6dl1.",
            '+' | '-' | '*' => "Two operators follow each other, or one is missing its number.",
            '0'..='9' => "Write + between two parts, and no spaces inside a number.",
            _ if starts("adv") => "For advantage write 2d20kh1, with a bonus 2d20kh1 + 5.",
            _ if starts("dis") => "For disadvantage write 2d20kl1, with a bonus 2d20kl1 + 5.",
            _ => "Use dice such as 3d6, d% or 4dF, then kh, kl, dh or dl with a number, and join parts with +, - and *.",
        };
        // Control characters and combining marks would garble the message.
        let shown = if c.is_ascii_graphic() || c.is_alphanumeric() { format!("\"{c}\"") } else { format!("The character U+{:04X}", c as u32) };
        format!("{shown} at position {} is not expected. {advice}", self.at + 1)
    }
}

pub(crate) fn target(text: &str) -> Result<Option<i64>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let (sign, digits) = match text.strip_prefix(['-', '−', '–']) {
        Some(rest) => (-1, rest),
        None => (1, text.strip_prefix('+').unwrap_or(text)),
    };
    if digits.is_empty() || digits.chars().any(|c| !c.is_ascii_digit()) {
        let advice = if digits.contains([',', '.', ' ']) { "without decimals, spaces or thousands separators" } else { "without other characters; the result has the chances for at least, more than, exactly, at most and less than this total" };
        return Err(format!("The target must be one whole number such as 15, {advice}."));
    }
    digits.parse().ok().filter(|n| *n <= MAX_TARGET).map(|n: i64| Some(sign * n)).ok_or_else(|| format!("The target must be from -{MAX_TARGET} to {MAX_TARGET}."))
}

pub(crate) fn max_rows(text: &str) -> Result<usize, String> {
    match text.trim() {
        "" => Ok(DEFAULT_ROWS),
        t => t.parse().ok().filter(|n| (1..=MAX_ROWS).contains(n)).ok_or_else(|| format!("max_rows must be a whole number from 1 to {MAX_ROWS}, without thousands separators.")),
    }
}
