//! Text to tokens. Units are looked up here, because their names can have several words.
use crate::num::Num;
use crate::units::{self, Measures, Unit};

#[derive(Clone, Debug)]
pub enum Tok {
    Num { text: String, value: Num, whole: bool },
    /// A unit and the power that belongs to its spelling, as in m2 or square metre.
    Unit(Unit, i64),
    /// The word "in": the inch, or the sign for a conversion.
    In,
    To,
    /// One of + - * / ^ ( )
    Op(char),
    /// "per", a division sign that is a word.
    Per,
    Pi,
    Func(&'static str),
    /// A superscript, or "squared" and "cubed".
    Sup(i64),
    /// "SI" as the target of a conversion.
    Si,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub tok: Tok,
    /// Whether there is a space before it.
    pub spaced: bool,
}

impl Tok {
    pub fn is_unit(&self) -> bool {
        matches!(self, Tok::Unit(..) | Tok::In)
    }
}

pub const FUNCTIONS: [&str; 12] = ["sqrt", "cbrt", "abs", "sin", "cos", "tan", "asin", "acos", "atan", "exp", "ln", "log10"];

/// Input as it is quoted in messages.
pub fn quote(text: &str) -> String {
    let mut short: String = text.chars().take(40).map(|c| if c.is_control() { ' ' } else { c }).collect();
    if text.chars().count() > 40 {
        short.push('…');
    }
    format!("“{short}”")
}

fn superscript(c: char) -> Option<char> {
    "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|s| s == c).and_then(|i| char::from_digit(i as u32, 10)).or((c == '⁻').then_some('-'))
}

fn starts_word(c: char) -> bool {
    c.is_alphabetic() || c == '°'
}

/// Checks separators: 1,500 and 1,234,567.8 are fine; 1,5 and 1.234.567 are not.
fn number(text: &str, notes: &mut Vec<String>) -> Result<Num, String> {
    let mantissa = text.split(['e', 'E']).next().unwrap_or(text);
    if mantissa.matches('.').count() > 1 {
        return Err(format!("{} is not a number: use one decimal point, and no points between thousands", quote(text)));
    }
    if !mantissa.contains(',') {
        return Num::parse(text);
    }
    let whole = mantissa.split('.').next().unwrap_or("");
    let mut groups = whole.split(',');
    let first = groups.next().unwrap_or("");
    let fine = (1..=3).contains(&first.len()) && !first.starts_with('0') && groups.all(|g| g.len() == 3) && !mantissa.split('.').nth(1).unwrap_or("").contains(',');
    let plain = text.replace(',', "");
    if !fine {
        return Err(format!("{} is unclear: write decimals with a point (1.5) and thousands without separator (1500)", quote(text)));
    }
    if whole.matches(',').count() == 1 && !mantissa.contains('.') {
        notes.push(format!("“{text}” was read as {plain}, with a comma between thousands; write decimals with a point"));
    }
    Num::parse(&plain)
}

pub struct Lexed {
    pub tokens: Vec<Token>,
    pub notes: Vec<String>,
}

struct Lexer<'a> {
    chars: Vec<char>,
    at: usize,
    out: Vec<Token>,
    notes: Vec<String>,
    measures: Measures,
    /// Set by "square" and "cubic" for the next unit.
    power: Option<i64>,
    source: &'a str,
}

/// “1 fl. oz” is 1 fl oz: a point between a letter and a space, a sign or the end is dropped.
fn without_abbreviation_dots(chars: &[char]) -> Vec<char> {
    let dot = |i: usize| {
        let after_word = i > 0 && chars[i - 1].is_alphabetic();
        chars[i] == '.' && after_word && chars.get(i + 1).is_none_or(|c| !c.is_alphanumeric() && *c != '.')
    };
    (0..chars.len()).filter(|&i| !dot(i)).map(|i| chars[i]).collect()
}

pub fn lex(source: &str, measures: Measures) -> Result<Lexed, String> {
    let chars: Vec<char> = source
        .chars()
        .flat_map(|c| match c {
            '\u{3bc}' => vec!['µ'],
            '\u{2126}' => vec!['Ω'],
            '\u{212b}' => vec!['Å'],
            '℃' => vec!['°', 'C'],
            '℉' => vec!['°', 'F'],
            '−' | '–' | '‐' | '‑' => vec!['-'],
            '×' | '·' | '⋅' | '∙' | '•' => vec!['*'],
            '÷' | '∕' | '⁄' => vec!['/'],
            '′' | '’' | '‘' => vec!['\''],
            '″' | '”' | '“' => vec!['"'],
            '\u{feff}' | '\u{200b}' => vec![' '],
            c => vec![c],
        })
        .collect();
    let chars = without_abbreviation_dots(&chars);
    let mut lexer = Lexer { chars, at: 0, out: Vec::new(), notes: Vec::new(), measures, power: None, source };
    lexer.run()?;
    Ok(Lexed { tokens: lexer.out, notes: lexer.notes })
}

impl Lexer<'_> {
    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.at + ahead).copied()
    }

    fn last(&self) -> Option<&Tok> {
        self.out.last().map(|t| &t.tok)
    }

    fn note(&mut self, note: String) {
        if !note.is_empty() && !self.notes.contains(&note) {
            self.notes.push(note);
        }
    }

    fn run(&mut self) -> Result<(), String> {
        loop {
            let from = self.at;
            while self.peek(0).is_some_and(char::is_whitespace) {
                self.at += 1;
            }
            let spaced = self.at > from;
            let Some(c) = self.peek(0) else { break };
            if self.power.is_some() && !starts_word(c) {
                return Err("“square” and “cubic” need a unit after them, as in “square metre”".into());
            }
            let count = self.out.len();
            if c.is_ascii_digit() || (c == '.' && self.peek(1).is_some_and(|d| d.is_ascii_digit())) {
                self.number()?;
            } else if starts_word(c) || c == '%' || c == '‰' {
                self.word()?;
            } else {
                self.sign(c)?;
            }
            if let Some(token) = self.out.get_mut(count) {
                token.spaced = spaced;
            }
        }
        if self.power.is_some() {
            return Err("“square” and “cubic” need a unit after them, as in “square metre”".into());
        }
        Ok(())
    }

    fn push(&mut self, tok: Tok) {
        self.out.push(Token { tok, spaced: false });
    }

    fn number(&mut self) -> Result<(), String> {
        let from = self.at;
        while self.peek(0).is_some_and(|c| c.is_ascii_digit() || c == '.' || (c == ',' && self.peek(1).is_some_and(|d| d.is_ascii_digit()))) {
            self.at += 1;
        }
        let sign = usize::from(matches!(self.peek(1), Some('+' | '-')));
        if matches!(self.peek(0), Some('e' | 'E')) && self.peek(1 + sign).is_some_and(|d| d.is_ascii_digit()) {
            self.at += 1 + sign;
            while self.peek(0).is_some_and(|c| c.is_ascii_digit()) {
                self.at += 1;
            }
        }
        let text: String = self.chars[from..self.at].iter().collect();
        let mut notes = Vec::new();
        let value = number(&text, &mut notes)?;
        notes.into_iter().for_each(|n| self.note(n));
        let text = text.replace(',', "");
        if text == "0" && matches!(self.peek(0), Some('x' | 'X' | 'b')) && self.peek(1).is_some_and(|d| d.is_ascii_hexdigit()) {
            return Err("hexadecimal and binary numbers are not supported".into());
        }
        let whole = text.chars().all(|c| c.is_ascii_digit());
        self.push(Tok::Num { text, value, whole });
        if matches!(self.peek(0), Some('x' | 'X')) && self.peek(1).is_some_and(|d| d.is_ascii_digit()) {
            self.at += 1;
            self.push(Tok::Op('*'));
        }
        Ok(())
    }

    fn sign(&mut self, c: char) -> Result<(), String> {
        let next = self.peek(1);
        let (tok, length) = match (c, next) {
            ('-' | '=', Some('>')) => (Tok::To, 2),
            ('→' | '➞' | '⟶' | '➔', _) => (Tok::To, 1),
            ('*', Some('*')) => (Tok::Op('^'), 2),
            ('+' | '-' | '*' | '/' | '^' | '(' | ')', _) => (Tok::Op(c), 1),
            ('√', _) => (Tok::Func("sqrt"), 1),
            ('\'' | '"', _) => return self.mark(c),
            ('=' | '?', _) if self.chars[self.at..].iter().all(|c| c.is_whitespace() || matches!(c, '=' | '?')) && !self.out.is_empty() => {
                self.at = self.chars.len();
                return Ok(());
            }
            // 5 km = ? mi
            ('=', _) if self.chars[self.at + 1..].iter().find(|c| !c.is_whitespace()) == Some(&'?') => {
                let skip = self.chars[self.at..].iter().take_while(|c| **c != '?').count();
                (Tok::To, skip + 1)
            }
            ('=', _) => return Err("“=” is not used here: write a conversion with “in”, as in “5 km in mi”".into()),
            ('$' | '€' | '£' | '¥', _) => return Err("currencies are not supported; use currency-converter".into()),
            (',' | ';', _) => return Err(format!("“{c}” is not used here: enter one expression, and write decimals with a point")),
            ('[' | ']' | '{' | '}', _) => return Err("use round brackets ( )".into()),
            _ if superscript(c).is_some() => {
                let mut digits = String::new();
                while let Some(d) = self.peek(0).and_then(superscript) {
                    digits.push(d);
                    self.at += 1;
                }
                let power = digits.parse().map_err(|_| format!("the exponent “{digits}” is not a number"))?;
                self.push(Tok::Sup(power));
                return Ok(());
            }
            _ => return Err(format!("the character {} is not used in expressions", quote(&c.to_string()))),
        };
        self.at += length;
        self.push(tok);
        Ok(())
    }

    /// ' and " are feet and inches, or minutes and seconds of arc after degrees.
    fn mark(&mut self, c: char) -> Result<(), String> {
        self.at += 1;
        if !matches!(self.last(), Some(Tok::Num { .. })) {
            return Err(format!("{c} is only used after a number, for feet and inches as in 5' 3\""));
        }
        let before = self.out.len().checked_sub(2).and_then(|i| self.out.get(i)).map(|t| &t.tok);
        let after = |symbol: &str| matches!(before, Some(Tok::Unit(u, 1)) if u.is(symbol));
        let arc = if c == '\'' { after("deg") } else { after("arcmin") };
        let word = match (c, arc) {
            ('\'', true) => "arcmin",
            ('"', true) => "arcsec",
            ('\'', false) => "ft",
            _ => "in",
        };
        if !arc {
            self.note("' and \" were read as feet and inches; for angles start with degrees, as in 5° 30' 10\"".into());
        }
        if let Some(found) = units::find(word, self.measures)? {
            self.push(Tok::Unit(found.unit, 1));
        }
        Ok(())
    }

    /// The word at a position and where it ends.
    fn read(&self, from: usize) -> Option<(String, usize)> {
        let first = *self.chars.get(from)?;
        if !starts_word(first) {
            return None;
        }
        let mut end = from + 1;
        // 30°15' has no unit “°15”, but °C is one word.
        while self.chars.get(end).is_some_and(|c| c.is_alphabetic() || *c == '°' || (first != '°' && (c.is_ascii_digit() || *c == '_'))) {
            end += 1;
        }
        Some((self.chars[from..end].iter().collect(), end))
    }

    /// Whether the last number is an exponent, as in s^2 or s^-2.
    fn in_exponent(&self) -> bool {
        let back = |n: usize| self.out.len().checked_sub(n).map(|i| &self.out[i].tok);
        matches!(back(2), Some(Tok::Op('^'))) || (matches!(back(2), Some(Tok::Op('-'))) && matches!(back(3), Some(Tok::Op('^'))))
    }

    /// The longest unit of several words that starts here.
    fn phrase(&self, first: &str, end: usize) -> Option<(String, usize)> {
        // In “5 N in lbf” the word in is not part of a unit.
        let amount = matches!(self.last(), Some(Tok::Num { .. })) && !self.in_exponent();
        if first.eq_ignore_ascii_case("in") && self.chars.get(end) != Some(&'-') && !amount && !matches!(self.last(), Some(Tok::In)) {
            return None;
        }
        let (mut spaces, mut hyphens, mut end) = (first.to_string(), first.to_string(), end);
        let mut best = None;
        for _ in 0..3 {
            let mut next = end;
            while self.chars.get(next).is_some_and(|c| c.is_whitespace()) {
                next += 1;
            }
            let mut tight = false;
            if next == end {
                if self.chars.get(end) != Some(&'-') {
                    break;
                }
                next += 1;
                tight = true;
            }
            let Some((word, stop)) = self.read(next) else { break };
            spaces = format!("{spaces} {word}");
            hyphens = format!("{hyphens}{}{word}", if tight { '-' } else { ' ' });
            end = stop;
            if let Some(name) = [&hyphens, &spaces].into_iter().find(|p| units::is_phrase(p)) {
                best = Some((name.clone(), end));
            }
        }
        best
    }

    fn word(&mut self) -> Result<(), String> {
        let c = self.chars[self.at];
        if c == '%' || c == '‰' {
            self.at += 1;
            return self.unit(&c.to_string());
        }
        let Some((mut word, mut end)) = self.read(self.at) else { return Ok(()) };
        // "25 ° C"
        if word == "°" {
            let mut next = end;
            while self.chars.get(next) == Some(&' ') {
                next += 1;
            }
            if let Some((letter, stop)) = self.read(next).filter(|(w, _)| ["C", "F", "K", "R"].contains(&w.as_str())) {
                (word, end) = (format!("°{letter}"), stop);
            }
        }
        if let Some((name, stop)) = self.phrase(&word, end) {
            self.at = stop;
            return self.unit(&name);
        }
        self.at = end;
        let after_operand = matches!(self.last(), Some(Tok::Num { .. } | Tok::Unit(..) | Tok::In | Tok::Pi | Tok::Sup(_) | Tok::Op(')')));
        let lower = word.to_lowercase();
        let keyword = match lower.as_str() {
            "in" => Some(Tok::In),
            "to" | "into" => Some(Tok::To),
            "per" => Some(Tok::Per),
            "of" | "times" => Some(Tok::Op('*')),
            "x" if after_operand => Some(Tok::Op('*')),
            "and" | "plus" => Some(Tok::Op('+')),
            "minus" => Some(Tok::Op('-')),
            "pi" | "π" => Some(Tok::Pi),
            "squared" => Some(Tok::Sup(2)),
            "cubed" => Some(Tok::Sup(3)),
            "convert" | "calculate" | "what" | "is" if self.out.is_empty() => return Ok(()),
            _ if word == "SI" => Some(Tok::Si),
            _ => None,
        };
        if let Some(tok) = keyword {
            if let (Some(power), Tok::In) = (self.power, &tok) {
                self.power = None;
                let inch = units::find("inch", self.measures)?.map(|f| f.unit);
                self.push(inch.map_or(Tok::In, |unit| Tok::Unit(unit, power)));
                return Ok(());
            }
            self.push(tok);
            return Ok(());
        }
        if let "square" | "sq" | "cubic" | "cu" = lower.as_str() {
            self.power = Some(if lower.starts_with('s') { 2 } else { 3 });
            return Ok(());
        }
        if lower == "as" && !matches!(self.last(), Some(Tok::Num { .. })) {
            return Err("write a conversion with “in” or “to”, as in “5 km in mi”".into());
        }
        let mut next = self.at;
        while self.chars.get(next).is_some_and(|c| c.is_whitespace()) {
            next += 1;
        }
        if self.chars.get(next) == Some(&'(') {
            if let Some(name) = FUNCTIONS.iter().find(|f| **f == lower) {
                self.push(Tok::Func(name));
                return Ok(());
            }
            if lower == "log" {
                return Err("“log” is used for both ln and log10: write one of them".into());
            }
            if !matches!(units::find(&word, self.measures), Ok(Some(_))) {
                return Err(format!("unknown function {}: there are {}", quote(&word), FUNCTIONS.join(", ")));
            }
        }
        self.unit(&word)?;
        // N-m and kilowatt-hour: a hyphen between two units, without spaces.
        if self.peek(0) == Some('-') && self.peek(1).is_some_and(starts_word) {
            let right = self.read(self.at + 1).map(|(w, _)| w).unwrap_or_default();
            self.at += 1;
            self.push(Tok::Op('*'));
            let hours = right.to_lowercase().starts_with("hour") && ["watt", "amp", "ampere"].iter().any(|w| lower.ends_with(w));
            if !hours {
                self.note(format!("“{word}-{right}” was read as {word} times {right}"));
            }
        }
        Ok(())
    }

    fn unit(&mut self, word: &str) -> Result<(), String> {
        let power = self.power.take().unwrap_or(1);
        let mut found = units::find(word, self.measures)?.map(|f| (f, 1));
        if found.is_none() && word.contains('_') {
            found = units::find(&word.replace('_', " "), self.measures)?.map(|f| (f, 1));
        }
        if found.is_none() {
            // m2 and ft3
            let digit = word.chars().last().and_then(|c| c.to_digit(10)).filter(|d| *d > 1);
            let stem = word.trim_end_matches(|c: char| c.is_ascii_digit());
            if let Some(d) = digit.filter(|_| stem.len() + 1 == word.len()) {
                found = units::find(stem, self.measures)?.map(|f| (f, i64::from(d)));
            }
        }
        let Some((found, own)) = found else {
            let hint = match units::near(word) {
                Some(name) => format!("did you mean “{name}”?"),
                None if self.source.chars().count() < 60 => "write symbols such as km, lb or kWh, or full names, and “*” between units that are multiplied".into(),
                None => "write symbols such as km, lb or kWh, or full names".into(),
            };
            return Err(format!("unknown unit {}: {hint}", quote(word)));
        };
        let own_note = found.unit.def().note;
        match found.note {
            Some(note) if note.is_empty() => {}
            Some(note) => {
                self.note(note);
                self.note(own_note.into());
            }
            None => self.note(own_note.into()),
        }
        self.push(Tok::Unit(found.unit, power * own));
        Ok(())
    }
}
