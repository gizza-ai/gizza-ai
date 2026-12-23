//! The table as aligned text, Markdown, CSV or LaTeX, and the page's report.
use crate::parse::name_label;
use crate::{Column, Format, Truth};

/// Longer headings are replaced by a number and explained below the table.
const MAX_STEP_HEADING: usize = 16;
const MAX_RESULT_HEADING: usize = 40;
const LINE: usize = 72;

pub struct Layout<'a> {
    pub variables: &'a [String],
    pub steps: &'a [Column],
    pub result: &'a Column,
    /// What to print for false and for true.
    pub letters: [char; 2],
    pub true_first: bool,
}

impl Layout<'_> {
    /// The rows from top to bottom: variables, steps, result.
    fn rows(&self) -> impl Iterator<Item = Vec<char>> + '_ {
        let (n, count) = (self.variables.len(), self.result.bits.len());
        (0..count).map(move |i| {
            let row = if self.true_first { count - 1 - i } else { i };
            (0..n)
                .map(|v| row >> (n - 1 - v) & 1 == 1)
                .chain(self.steps.iter().map(|s| s.bits[row]))
                .chain([self.result.bits[row]])
                .map(|bit| self.letters[usize::from(bit)])
                .collect()
        })
    }

    fn headings(&self, latex: bool) -> Vec<String> {
        let names = self.variables.iter().map(|v| name_label(v, latex));
        let steps = self.steps.iter().map(|s| s.label.clone());
        names.chain(steps).chain([self.result.label.clone()]).collect()
    }
}

/// Columns a terminal or code font uses; East Asian wide characters take two.
fn width(text: &str) -> usize {
    text.chars()
        .map(|c| match c as u32 {
            0x300..=0x36f => 0,
            0x1100..=0x115f | 0x2e80..=0xa4cf | 0xac00..=0xd7a3 | 0xf900..=0xfaff | 0xff00..=0xff60 | 0x20000..=0x3ffff => 2,
            _ => 1,
        })
        .sum()
}

pub fn table(layout: &Layout, format: Format) -> String {
    match format {
        Format::Text => text(layout),
        Format::Markdown => {
            let mut lines = vec![layout.headings(false).iter().map(|h| h.replace('_', "\\_")).collect::<Vec<_>>()];
            lines.push(vec![":-:".to_string(); lines[0].len()]);
            lines.extend(layout.rows().map(|r| r.iter().map(char::to_string).collect()));
            lines.iter().map(|l| format!("| {} |", l.join(" | "))).collect::<Vec<_>>().join("\n")
        }
        Format::Csv => {
            let rows = layout.rows().map(|r| r.iter().map(char::to_string).collect::<Vec<_>>().join(","));
            [layout.headings(false).join(",")].into_iter().chain(rows).collect::<Vec<_>>().join("\n")
        }
        Format::Latex => {
            let groups = [layout.variables.len(), layout.steps.len(), 1];
            let columns: Vec<String> = groups.iter().filter(|&&n| n > 0).map(|&n| "c".repeat(n)).collect();
            let cell = |c: &char| if c.is_ascii_digit() { c.to_string() } else { format!("\\mathrm{{{c}}}") };
            let rows: Vec<String> =
                layout.rows().map(|r| r.iter().map(cell).collect::<Vec<_>>().join(" & ")).collect();
            format!(
                "\\[\n\\begin{{array}}{{{}}}\n{} \\\\ \\hline\n{}\n\\end{{array}}\n\\]",
                columns.join("|"),
                layout.headings(true).join(" & "),
                rows.join(" \\\\\n")
            )
        }
    }
}

fn text(layout: &Layout) -> String {
    let mut legend = Vec::new();
    let mut headings = layout.headings(false);
    let (last, first_step) = (headings.len() - 1, layout.variables.len());
    for heading in &mut headings[first_step..last] {
        if width(heading) > MAX_STEP_HEADING {
            let short = format!("[{}]", legend.len() + 1);
            legend.push(format!("{short} = {heading}"));
            *heading = short;
        }
    }
    if width(&headings[last]) > MAX_RESULT_HEADING {
        headings[last] = "Result".into();
    }
    let widths: Vec<usize> = headings.iter().map(|h| width(h)).collect();
    let line = |cells: &[String]| {
        let mut out = String::new();
        for (i, cell) in cells.iter().enumerate() {
            if i > 0 {
                out += if i >= first_step { " | " } else { " " };
            }
            out += cell;
            out += &" ".repeat(widths[i] - width(cell));
        }
        out.trim_end().to_string()
    };
    let mut rule = String::new();
    for (i, w) in widths.iter().enumerate() {
        if i > 0 {
            rule += if i >= first_step { "-+-" } else { "-" };
        }
        rule += &"-".repeat(*w);
    }
    let mut lines = vec![line(&headings), rule];
    lines.extend(layout.rows().map(|r| line(&r.iter().map(char::to_string).collect::<Vec<_>>())));
    if !legend.is_empty() {
        lines.push(String::new());
        lines.extend(legend);
    }
    lines.join("\n")
}

fn wrap(text: &str) -> String {
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let line = lines.last_mut().expect("starts with one line");
        if line.is_empty() {
            line.push_str(word);
        } else if width(line) + 1 + width(word) <= LINE {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push(format!("  {word}"));
        }
    }
    lines.join("\n")
}

fn list(rows: &[usize]) -> String {
    rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")
}

/// What the page shows. Markdown, CSV and LaTeX stay clean for pasting.
pub fn report(t: &Truth) -> String {
    if t.format != Format::Text {
        return t.table.clone();
    }
    let (ones, zeros) = (t.rows_with(true), t.rows_with(false));
    let mut summary = vec![match t.kind() {
        "tautology" => "Always true (a tautology).".to_string(),
        "contradiction" => "Always false (a contradiction).".to_string(),
        _ => format!("True in {} of {} rows.", ones.len(), t.result.len()),
    }];
    if !t.variables.is_empty() {
        if !ones.is_empty() {
            summary.push(wrap(&format!("Minterms: Σm({})", list(&ones))));
        }
        if !zeros.is_empty() {
            summary.push(wrap(&format!("Maxterms: ΠM({})", list(&zeros))));
        }
    }
    let mut out = format!("Read as: {}\n\n{}\n\n{}", t.expression, t.table, summary.join("\n"));
    if !t.notes.is_empty() {
        out += &format!("\n\n{}", t.notes.iter().map(|n| wrap(n)).collect::<Vec<_>>().join("\n"));
    }
    out
}
