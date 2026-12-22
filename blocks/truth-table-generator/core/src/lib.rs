//! Truth table of a boolean expression: every row, and optionally every step.
mod lex;
mod parse;
mod render;
#[cfg(test)]
mod tests;

pub use render::report;

pub const MAX_CHARS: usize = 1000;
/// 1,024 rows.
pub const MAX_VARIABLES: usize = 10;
pub const MAX_NAME: usize = 30;
pub const MAX_STEPS: usize = 20;
pub const MAX_BRACKETS: usize = 100;

/// The settings as text, as every surface passes them. Empty means default.
#[derive(Debug, Clone, Copy, Default)]
pub struct Options<'a> {
    pub variables: &'a str,
    pub values: &'a str,
    pub order: &'a str,
    pub format: &'a str,
    pub steps: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Format {
    Text,
    Markdown,
    Csv,
    Latex,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub label: String,
    /// One value per row, counting up from all variables false.
    pub bits: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Truth {
    /// The expression as it was read, with every bracket written out.
    pub expression: String,
    pub variables: Vec<String>,
    pub result: Vec<bool>,
    /// The table in the chosen format.
    pub table: String,
    pub format: Format,
    pub notes: Vec<String>,
}

impl Truth {
    /// Row numbers with this result; the first variable is the highest binary digit.
    pub fn rows_with(&self, value: bool) -> Vec<usize> {
        (0..self.result.len()).filter(|&i| self.result[i] == value).collect()
    }

    pub fn kind(&self) -> &'static str {
        match (self.result.contains(&true), self.result.contains(&false)) {
            (true, false) => "tautology",
            (false, true) => "contradiction",
            _ => "contingency",
        }
    }
}

pub fn truth_table(expression: &str, options: &Options) -> Result<Truth, String> {
    let letters = match options.values.trim() {
        "" | "1/0" => ['0', '1'],
        "T/F" => ['F', 'T'],
        _ => return Err("values must be 1/0 or T/F.".into()),
    };
    let true_first = match options.order.trim() {
        "" | "false-first" => false,
        "true-first" => true,
        _ => return Err("order must be false-first or true-first.".into()),
    };
    let format = match options.format.trim() {
        "" | "text" => Format::Text,
        "markdown" => Format::Markdown,
        "csv" => Format::Csv,
        "latex" => Format::Latex,
        _ => return Err("format must be text, markdown, csv or latex.".into()),
    };

    let lexed = lex::lex(expression, options.variables)?;
    let style = if lexed.words { parse::Style::Words } else { parse::Style::Symbols };
    let parsed = parse::parse(&lexed, style)?;
    if options.steps && parsed.steps.len() > MAX_STEPS {
        return Err(format!(
            "The expression has {} intermediate steps, and at most {MAX_STEPS} fit in a table. Turn steps off, or enter a part of the expression.",
            parsed.steps.len()
        ));
    }
    // LaTeX needs its own labels; the logic is the same.
    let shown = if format == Format::Latex { parse::parse(&lexed, parse::Style::Latex)? } else { parsed.clone() };
    let layout = render::Layout {
        variables: &lexed.variables,
        steps: if options.steps { &shown.steps } else { &[] },
        result: &shown.result,
        letters,
        true_first,
    };
    let table = render::table(&layout, format);
    let mut notes = lexed.notes;
    notes.extend(parsed.notes);
    Ok(Truth {
        expression: parsed.result.label,
        variables: lexed.variables,
        result: parsed.result.bits,
        table,
        format,
        notes,
    })
}
