//! The result as text, Markdown, CSV and SVG.
use crate::{pair_name, percent, ratio, Allele, Class, Cross, Format, Gene, Genotype, Key};

/// "AaBb", but "Aa XHXh" if an allele of the cross has more than one letter.
fn join(parts: Vec<String>, genes: &[Gene]) -> String {
    let tight = genes.iter().all(|g| matches!(g.key, Key::Letter(_)));
    parts.join(if tight { "" } else { " " })
}

pub(crate) fn genotype(g: &Genotype, genes: &[Gene]) -> String {
    join(g.iter().map(pair_name).collect(), genes)
}

fn gamete(g: &[Allele], genes: &[Gene]) -> String {
    join(g.iter().map(Allele::to_string).collect(), genes)
}

/// A table; the first column is text and the others are numbers.
fn table(rows: &[Vec<String>]) -> String {
    let width = |c: usize| rows.iter().filter_map(|r| r.get(c)).map(|v| v.chars().count()).max().unwrap_or(0);
    let widths: Vec<usize> = (0..rows.first().map_or(0, Vec::len)).map(width).collect();
    let line = |row: &Vec<String>| {
        let cells: Vec<String> =
            row.iter().enumerate().map(|(c, v)| if c == 0 { format!("{v:<0$}", widths[c]) } else { format!("{v:>0$}", widths[c]) }).collect();
        cells.join("  ").trim_end().to_string() + "\n"
    };
    rows.iter().map(line).collect()
}

fn markdown_cell(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if matches!(c, '|' | '\\' | '*' | '_' | '`' | '<' | '[' | ']') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn markdown(rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    for (i, row) in rows.iter().enumerate() {
        out += &format!("| {} |\n", row.iter().map(|c| markdown_cell(c)).collect::<Vec<_>>().join(" | "));
        if i == 0 {
            let line: Vec<&str> = (0..row.len()).map(|c| if c == 0 { "---" } else { "---:" }).collect();
            out += &format!("| {} |\n", line.join(" | "));
        }
    }
    out
}

fn csv_cell(text: &str) -> String {
    if text.contains([',', '"']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.into()
    }
}

/// The part of all daughters or all sons, for a cross with an X-linked gene.
fn of_sex(class: &Class, male: bool, total: usize) -> String {
    format!("{} of {}", percent(class.count, total / 2), if male { "sons" } else { "daughters" })
}

const COLORS: [&str; 8] = ["#fde68a", "#bfdbfe", "#bbf7d0", "#fecaca", "#ddd6fe", "#fed7aa", "#a5f3fc", "#e2e8f0"];
const FONT: &str = "font-family=\"system-ui, -apple-system, 'Segoe UI', Roboto, 'DejaVu Sans', sans-serif\"";

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// One allele with its mark raised.
fn svg_allele(a: &Allele) -> String {
    match a.mark {
        None => a.base.clone(),
        Some(m) => format!("{}<tspan dy=\"-0.45em\" font-size=\"70%\">{m}</tspan><tspan dy=\"0.315em\">\u{200b}</tspan>", a.base),
    }
}

impl Cross {
    fn parent(&self, i: usize) -> String {
        genotype(&self.genes.iter().map(|g| g.parents[i].clone()).collect(), &self.genes)
    }

    fn parent_label(&self, i: usize) -> String {
        let x = self.genes.iter().find(|g| g.key == Key::X);
        let sex = x.map_or("", |g| if g.parents[i][1].is_y { " (father)" } else { " (mother)" });
        format!("Parent {}{sex}", i + 1)
    }

    /// Daughters come first in both lists, so half of the count is theirs.
    fn class_rows(&self, title: &str, classes: &[Class]) -> Vec<Vec<String>> {
        let mut rows = vec![vec![title.to_string(), "Squares".into(), "Chance".into()]];
        if self.has_x() {
            rows[0].push("Within the sex".into());
        }
        let mut before = 0;
        for c in classes {
            let mut row = vec![c.name.clone(), format!("{} of {}", c.count, self.total), percent(c.count, self.total)];
            if self.has_x() {
                row.push(of_sex(c, before >= self.total / 2, self.total));
            }
            before += c.count;
            rows.push(row);
        }
        rows
    }

    fn square_rows(&self) -> Vec<Vec<String>> {
        let mut rows = vec![vec![String::new()]];
        rows[0].extend(self.gametes[0].iter().map(|g| gamete(g, &self.genes)));
        for (side, cells) in self.gametes[1].iter().zip(&self.cells) {
            let mut row = vec![gamete(side, &self.genes)];
            row.extend(cells.iter().map(|c| genotype(&c.0, &self.genes)));
            rows.push(row);
        }
        rows
    }

    pub fn report(&self, format: Format) -> String {
        let phenotypes = self.class_rows("Phenotype", &self.phenotypes);
        let genotypes = self.class_rows("Genotype", &self.genotypes);
        if format == Format::Csv {
            return self.csv();
        }
        let (parents, head) = (
            format!("{} × {}", self.parent(0), self.parent(1)),
            [("Phenotype ratio", ratio(&self.phenotypes)), ("Genotype ratio", ratio(&self.genotypes))],
        );
        let above = format!("{} across the top, {} down the side", self.parent_label(0), self.parent_label(1).to_lowercase());
        if format == Format::Markdown {
            let mut out = format!("**{parents}**\n\n");
            for (name, value) in head {
                out += &format!("- {name}: {value}\n");
            }
            out += &format!("\n{}\n{}\n{above}:\n\n{}", markdown(&phenotypes), markdown(&genotypes), markdown(&self.square_rows()));
            if !self.notes.is_empty() {
                out += "\n";
            }
            for note in &self.notes {
                out += &format!("- {}\n", markdown_cell(note));
            }
            return out.trim_end().into();
        }
        let mut out = format!("{parents}\n");
        for (name, value) in head {
            out += &format!("{name}: {value}\n");
        }
        out += &format!("\n{}\n{}\nPunnett square ({above})\n{}", table(&phenotypes), table(&genotypes), table(&self.square_rows()));
        if !self.notes.is_empty() {
            out += "\n";
        }
        for note in &self.notes {
            out += &format!("Note: {note}\n");
        }
        out.trim_end().into()
    }

    fn csv(&self) -> String {
        let mut out = String::from("type,offspring,squares,total,percent");
        if self.has_x() {
            out += ",percent_within_sex";
        }
        for (kind, classes) in [("phenotype", &self.phenotypes), ("genotype", &self.genotypes)] {
            for c in classes {
                let number = |total| percent(c.count, total).trim_end_matches('%').to_string();
                out += &format!("\n{kind},{},{},{},{}", csv_cell(&c.name), c.count, self.total, number(self.total));
                if self.has_x() {
                    out += &format!(",{}", number(self.total / 2));
                }
            }
        }
        out
    }

    /// The square as a picture, with one color per phenotype if there are at most 8.
    pub fn svg(&self) -> String {
        let n = self.gametes[0].len();
        let longest = self.cells.iter().flatten().map(|c| genotype(&c.0, &self.genes).chars().count()).max().unwrap_or(2);
        let font = [24, 20, 16, 13][self.genes.len().clamp(1, 4) - 1];
        let cell = (longest * font * 7 / 10 + 16).max([96, 80, 64, 52][self.genes.len().clamp(1, 4) - 1]);
        let height = cell.min(96);
        let colored = self.phenotypes.len() <= COLORS.len();
        let side = cell + 34;
        let (left, top) = (side, 78);
        let legend: Vec<String> = if colored {
            self.phenotypes.iter().map(|c| format!("{}: {} of {} ({})", c.name, c.count, self.total, percent(c.count, self.total))).collect()
        } else {
            vec![format!("{} different phenotypes", self.phenotypes.len())]
        };
        // Wide characters take about 16 units, others 9.
        let units = |s: &str| s.chars().map(|c| if (c as u32) < 0x1100 { 9 } else { 16 }).sum::<usize>();
        let label = [0, 1].map(|i| format!("{}: {}", self.parent_label(i), self.parent(i)));
        let width = (left + n * cell + 16).max(legend.iter().map(|l| units(l) + 60).max().unwrap_or(0)).max(left + units(&label[0]));
        let legend_top = top + n * height + 26;
        let total_height = legend_top + legend.len() * 26 + 10;

        let text = |x: usize, y: usize, size: usize, attrs: &str, body: &str| format!("<text x=\"{x}\" y=\"{y}\" font-size=\"{size}\" {attrs}>{body}</text>");
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {total_height}\" width=\"{width}\" height=\"{total_height}\" role=\"img\" {FONT} fill=\"#0f172a\"><title>Punnett square for {} × {}</title><rect width=\"100%\" height=\"100%\" fill=\"#fff\"/>",
            self.parent(0),
            self.parent(1)
        );
        out += &text(left + n * cell / 2, 24, 15, "text-anchor=\"middle\" font-weight=\"600\"", &label[0]);
        let middle = top + n * height / 2;
        out += &text(18, middle, 15, &format!("text-anchor=\"middle\" font-weight=\"600\" transform=\"rotate(-90 18 {middle})\""), &label[1]);
        let heading = |g: &[Allele]| join(g.iter().map(svg_allele).collect(), &self.genes);
        for (c, g) in self.gametes[0].iter().enumerate() {
            out += &text(left + c * cell + cell / 2, 62, font, "text-anchor=\"middle\" font-weight=\"700\"", &heading(g));
        }
        for (r, (g, row)) in self.gametes[1].iter().zip(&self.cells).enumerate() {
            let y = top + r * height;
            let base = y + height / 2 + font / 3;
            out += &text(34 + cell / 2, base, font, "text-anchor=\"middle\" font-weight=\"700\"", &heading(g));
            for (c, (genotype, phenotype)) in row.iter().enumerate() {
                let x = left + c * cell;
                let fill = if colored { COLORS[*phenotype] } else { "#fff" };
                out += &format!("<rect x=\"{x}\" y=\"{y}\" width=\"{cell}\" height=\"{height}\" fill=\"{fill}\" stroke=\"#334155\"/>");
                let pairs = genotype.iter().map(|p| svg_allele(&p[0]) + &svg_allele(&p[1])).collect();
                out += &text(x + cell / 2, base, font, "text-anchor=\"middle\"", &join(pairs, &self.genes));
            }
        }
        for (i, line) in legend.iter().enumerate() {
            let y = legend_top + i * 26;
            if colored {
                out += &format!("<rect x=\"16\" y=\"{y}\" width=\"18\" height=\"18\" rx=\"3\" fill=\"{}\" stroke=\"#334155\"/>", COLORS[i]);
            }
            out += &text(if colored { 44 } else { 16 }, y + 14, 15, "", &escape(line));
        }
        out + "</svg>"
    }
}
