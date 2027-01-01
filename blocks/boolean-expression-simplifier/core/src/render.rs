//! Terms as text, the Karnaugh map and the page's report.
use crate::primes::Cube;
use crate::{list, Form, Simplified};

const LINE: usize = 76;
/// Longer lists of rows are left out of the report.
const MAX_ROWS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Notation {
    Algebra,
    Words,
    Code,
}

impl Notation {
    pub fn parse(text: &str) -> Result<Self, String> {
        match text.trim() {
            "" | "algebra" => Ok(Notation::Algebra),
            "words" => Ok(Notation::Words),
            "code" => Ok(Notation::Code),
            _ => Err("notation must be algebra, words or code.".into()),
        }
    }
}

pub struct Style<'a> {
    pub notation: Notation,
    pub variables: &'a [String],
}

impl Style<'_> {
    /// Each name is a letter, with or without a number, so AB' is clear.
    fn short(&self) -> bool {
        self.variables.iter().all(|v| v.chars().skip(1).all(|c| c.is_ascii_digit()))
    }

    fn literals(&self, cube: Cube, negate: bool) -> Vec<String> {
        let n = self.variables.len();
        let bit = |bits: u16, i: usize| bits >> (n - 1 - i) & 1 == 1;
        (0..n)
            .filter(|&i| !bit(cube.free, i))
            .map(|i| match (bit(cube.value, i) != negate, self.notation) {
                (true, _) => self.variables[i].clone(),
                (_, Notation::Algebra) => format!("{}'", self.variables[i]),
                (_, Notation::Words) => format!("NOT {}", self.variables[i]),
                (_, Notation::Code) => format!("!{}", self.variables[i]),
            })
            .collect()
    }

    fn and(&self) -> &'static str {
        match self.notation {
            Notation::Algebra if self.short() => "",
            Notation::Algebra => "·",
            Notation::Words => " AND ",
            Notation::Code => " && ",
        }
    }

    fn or(&self) -> &'static str {
        match self.notation {
            Notation::Algebra => " + ",
            Notation::Words => " OR ",
            Notation::Code => " || ",
        }
    }

    pub fn product(&self, cube: Cube) -> String {
        let literals = self.literals(cube, false);
        if literals.is_empty() { "1".into() } else { literals.join(self.and()) }
    }

    pub fn sum_of_products(&self, cubes: &[Cube]) -> String {
        let brackets = self.notation != Notation::Algebra && cubes.len() > 1;
        let terms: Vec<String> = cubes
            .iter()
            .map(|&c| if brackets && self.literals(c, false).len() > 1 { format!("({})", self.product(c)) } else { self.product(c) })
            .collect();
        if terms.is_empty() { "0".into() } else { terms.join(self.or()) }
    }

    /// `cubes` cover the rows that are 0, so each one becomes a sum of the opposite literals.
    pub fn product_of_sums(&self, cubes: &[Cube]) -> String {
        let factors: Vec<String> = cubes
            .iter()
            .map(|&c| {
                let literals = self.literals(c, true);
                match literals.len() {
                    0 => "0".into(),
                    1 => literals[0].clone(),
                    _ if cubes.len() == 1 => literals.join(self.or()),
                    _ => format!("({})", literals.join(self.or())),
                }
            })
            .collect();
        if factors.is_empty() { "1".into() } else { factors.join(self.and()) }
    }
}

/// 00, 01, 11, 10: neighbours differ in one variable.
fn gray(bits: usize) -> Vec<usize> {
    (0..1 << bits).map(|i| i ^ (i >> 1)).collect()
}

pub fn karnaugh_map(variables: &[String], ones: &[bool], dont_care: &[bool]) -> String {
    let (down, across) = (variables.len() / 2, variables.len() - variables.len() / 2);
    let cell = |row: usize| if dont_care[row] { 'X' } else if ones[row] { '1' } else { '0' };
    let mut lines = vec![
        format!("Rows: {}. Columns: {}.", variables[..down].join(" "), variables[down..].join(" ")),
        format!("{:down$} |{}", "", gray(across).iter().map(|c| format!(" {c:0across$b}")).collect::<String>()),
        format!("{}+{}", "-".repeat(down + 1), "-".repeat((across + 1) << across)),
    ];
    for r in gray(down) {
        let cells: String = gray(across).iter().map(|c| format!(" {:>across$}", cell(r << across | c))).collect();
        lines.push(format!("{r:0down$b} |{cells}"));
    }
    lines.join("\n")
}

/// Breaks at spaces; the following lines are indented.
fn wrap(text: &str, indent: &str) -> String {
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let line = lines.last_mut().expect("starts with one line");
        if line.is_empty() {
            line.push_str(word);
        } else if line.chars().count() + 1 + word.chars().count() <= LINE {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push(format!("{indent}{word}"));
        }
    }
    lines.join("\n")
}

fn indented(formula: &str) -> String {
    format!("  {}", wrap(formula, "    "))
}

fn count(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

fn section(name: &str, part: &str, form: &Form) -> String {
    let title = if form.proven_minimal { format!("Simplest {name}") } else { format!("Shortest {name} found") };
    let cost = if form.terms == 0 {
        "constant".to_string()
    } else {
        format!("{}, {}", count(form.terms, part), count(form.literals, "literal"))
    };
    let mut out = format!("{title} ({cost}):\n{}", indented(&form.expression));
    if !form.other_minimal_forms.is_empty() {
        out += "\nJust as short:";
        for other in &form.other_minimal_forms {
            out += &format!("\n{}", indented(other));
        }
    }
    if form.proven_minimal && !form.all_listed {
        out += "\nMore forms of the same length may exist.";
    }
    out
}

fn prime_table(s: &Simplified) -> String {
    let mut out = format!("Prime implicants: {}, {} essential", s.prime_count, s.essential_count);
    if s.primes.len() < s.prime_count {
        out += &format!(" (the first {} are listed)", s.primes.len());
    }
    let width = s.primes.iter().map(|p| p.term.chars().count()).max().unwrap_or(0).min(60);
    for p in &s.primes {
        let rows = match p.rows.len() {
            1 => format!("row {}", p.rows[0]),
            2..=16 => format!("rows {}", list(&p.rows)),
            many => format!("{many} rows"),
        };
        let mark = if p.essential {
            "  essential"
        } else if p.only_dont_cares {
            "  only don't-cares"
        } else {
            ""
        };
        out += &format!("\n  {:<width$}  {}  {rows}{mark}", p.term, p.pattern);
    }
    out
}

/// What the page shows.
pub fn report(s: &Simplified) -> String {
    let mut parts = Vec::new();
    match (s.kind, s.dont_cares.is_empty()) {
        ("tautology", true) => parts.push("Always 1 (a tautology).".to_string()),
        ("contradiction", true) => parts.push("Always 0 (a contradiction).".to_string()),
        _ => {}
    }
    parts.push(section("sum of products", "term", &s.sop));
    parts.push(section("product of sums", "factor", &s.pos));
    let mut read = wrap(&format!("Read as: {}", s.read_as), "  ");
    if let Some(first) = s.variables.first() {
        read += &format!("\n{}", wrap(&format!("Variables: {} ({first} is the highest bit of the row numbers)", s.variables.join(", ")), "  "));
        if !s.minterms.is_empty() && s.minterms.len() <= MAX_ROWS {
            read += &format!("\n{}", wrap(&format!("Rows that are 1: {}", list(&s.minterms)), "  "));
        }
        if !s.dont_cares.is_empty() && s.dont_cares.len() <= MAX_ROWS {
            read += &format!("\n{}", wrap(&format!("Don't-care rows: {}", list(&s.dont_cares)), "  "));
        }
    }
    parts.push(read);
    if !s.notes.is_empty() {
        parts.push(s.notes.iter().map(|n| wrap(n, "  ")).collect::<Vec<_>>().join("\n"));
    }
    if let Some(map) = &s.karnaugh_map {
        parts.push(format!("Karnaugh map{}\n{map}", if s.dont_cares.is_empty() { "" } else { " (X is a don't-care)" }));
    }
    if s.prime_count > 0 && !s.variables.is_empty() {
        parts.push(prime_table(s));
    }
    parts.join("\n\n")
}
