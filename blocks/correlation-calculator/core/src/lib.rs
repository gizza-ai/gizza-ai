//! Correlation of two columns of numbers: Pearson, Spearman and Kendall with p-values, an
//! interval for r, and a scatter plot. Pure text in, text and SVG out.
mod cells;
mod dd;
mod plot;
mod special;
mod stats;
mod table;
#[cfg(test)]
mod tests;

use cells::{columns, quote, Column};
use dd::Dd;
use gizza_ai_number_text::{group, plain, shorten};
use stats::Corr;

pub const MAX_PAIRS: usize = 20_000;
pub const MAX_CHARS: usize = 1_000_000;
pub const MIN_CONFIDENCE: f64 = 50.0;
pub const MAX_CONFIDENCE: f64 = 99.99;
pub const DEFAULT_CONFIDENCE: f64 = 95.0;

pub struct Input<'a> {
    pub data: &'a str,
    pub x: &'a str,
    pub y: &'a str,
    pub confidence: f64,
}

#[derive(Debug)]
pub struct Solution {
    pub report: String,
    pub svg: String,
}

/// Six digits; more if the value would look like a perfect correlation.
fn show_r(c: Corr) -> String {
    if c.rest == 0.0 || c.r == 0.0 {
        return plain(c.r, 6);
    }
    let text = (6..=15).map(|d| plain(c.r, d)).find(|t| !matches!(t.as_str(), "1" | "-1"));
    text.unwrap_or_else(|| format!("{}{}", if c.r < 0.0 { "-0." } else { "0." }, "9".repeat(15)))
}

fn show_p(p: f64) -> String {
    if p < 1e-300 {
        return "p below 1e-300".into();
    }
    if p >= 1e-4 {
        return format!("p = {}", plain(p, 6));
    }
    let text = format!("{p:.5e}");
    match text.split_once('e') {
        Some((m, e)) => format!("p = {}e{e}", m.trim_end_matches('0').trim_end_matches('.')),
        None => format!("p = {text}"),
    }
}

/// A value of the input, shown briefly.
fn show(v: f64) -> String {
    if v == 0.0 || (1e-4..1e15).contains(&v.abs()) { plain(v, 10) } else { plain_e(v) }
}

fn plain_e(v: f64) -> String {
    let power = v.abs().log10().floor() as i32;
    format!("{}e{power}", plain(v / 10f64.powi(power), 10))
}

struct Pairs {
    x: Vec<Dd>,
    y: Vec<Dd>,
    /// Line or place of each pair.
    at: Vec<usize>,
}

/// Keeps the rows with two values. The note names the others.
fn pair_up(x: &Column, y: &Column, at: &[usize], place: &str, names: [&str; 2], notes: &mut Vec<String>) -> Result<Pairs, String> {
    let mut out = Pairs { x: Vec::new(), y: Vec::new(), at: Vec::new() };
    let mut dropped = Vec::new();
    let mut unreadable = 0;
    let mut rows = 0;
    for ((a, b), at) in x.values.iter().zip(&y.values).zip(at) {
        // An empty line in both lists is no row.
        if matches!((a, b), (Err(a), Err(b)) if a == "empty" && b == "empty") {
            continue;
        }
        rows += 1;
        if let (Ok(a), Ok(b)) = (a, b) {
            out.x.push(*a);
            out.y.push(*b);
            out.at.push(*at);
            continue;
        }
        let why: Vec<String> = [(a, names[0]), (b, names[1])].iter().filter_map(|(v, name)| v.as_ref().err().map(|e| format!("{name}: {e}"))).collect();
        unreadable += usize::from(why.iter().any(|w| w.contains("plain number")));
        dropped.push(format!("{place} {at} ({})", why.join(", ")));
    }
    let list = format!("{}{}", dropped.iter().take(5).cloned().collect::<Vec<_>>().join("; "), if dropped.len() > 5 { "; …" } else { "" });
    let n = out.x.len();
    if n < 3 {
        let after = if dropped.is_empty() { String::new() } else { format!(" Without two numbers: {list}.") };
        return Err(format!("A correlation needs at least 3 pairs of numbers, and there {} {n}.{after}", if n == 1 { "is" } else { "are" }));
    }
    if 2 * unreadable > rows {
        return Err(format!("In {unreadable} of {rows} rows a cell is not a plain number, so there would be little left: {list}. Write plain numbers, such as 1234.5."));
    }
    if !dropped.is_empty() {
        notes.push(format!("{} of {rows} rows {} left out, because a cell is missing or not a number: {list}.", dropped.len(), if dropped.len() == 1 { "was" } else { "were" }));
    }
    Ok(out)
}

pub fn solve(input: &Input) -> Result<Solution, String> {
    let level = input.confidence;
    if !(MIN_CONFIDENCE..=MAX_CONFIDENCE).contains(&level) {
        return Err(format!("The confidence level must be from {MIN_CONFIDENCE} to {MAX_CONFIDENCE} percent. Write 95 for 95%, not 0.95."));
    }
    let given = [input.data, input.x, input.y].map(|t| !t.trim().is_empty());
    if [input.data, input.x, input.y].iter().any(|t| t.chars().count() > MAX_CHARS) {
        return Err(format!("The input is longer than {} characters. Use at most {} pairs.", group(&MAX_CHARS.to_string()), group(&MAX_PAIRS.to_string())));
    }
    let split = match given {
        [true, false, false] => table::table(input.data)?,
        [false, true, true] => table::lists(input.x, input.y)?,
        [false, false, false] => return Err("Enter two columns of numbers in data, one pair per line, or two lists in x and y.".into()),
        [true, _, _] => return Err("Use either data (two columns) or x and y (two lists), not both. Empty the other one.".into()),
        [_, x, _] => return Err(format!("{} is empty. It needs as many values as {}. If you have two columns in one text, put them in data.", if x { "y" } else { "x" }, if x { "x" } else { "y" })),
    };
    if split.x.len() > MAX_PAIRS {
        return Err(format!("There are {} rows; at most {} are possible. Use a random sample of the rows.", group(&split.x.len().to_string()), group(&MAX_PAIRS.to_string())));
    }
    let mut notes = split.notes;
    let names = [0, 1].map(|i| split.names[i].as_deref().map_or(["x", "y"][i].to_string(), |n| shorten(n.trim(), 60)));
    // “x” for the first column also if it has a name, so that messages are clear.
    let titles = [0, 1].map(|i| if split.names[i].is_some() && names[i] != ["x", "y"][i] { format!("{} ({})", ["x", "y"][i], names[i]) } else { names[i].clone() });
    let titles = [titles[0].as_str(), titles[1].as_str()];
    let [cx, cy] = columns([&split.x, &split.y], titles, &mut notes)?;
    for (c, title) in [(&cx, titles[0]), (&cy, titles[1])] {
        if !c.unit.is_empty() {
            notes.push(format!("{} stands at every number of {title} and was not calculated with.", quote(&c.unit)));
        }
    }
    let at: Vec<usize> = split.x.iter().map(|c| c.at).collect();
    let p = pair_up(&cx, &cy, &at, split.place, ["x", "y"], &mut notes)?;
    for (v, title) in [(&p.x, titles[0]), (&p.y, titles[1])] {
        if v.iter().all(|a| *a == v[0]) {
            return Err(format!("All values of {title} are {}. A column that does not change has no correlation: the formula divides by its spread, which is 0. Check that the right column was pasted.{}", show(v[0].0), if split.how.ends_with("a comma") { " The commas were read as separators between x and y; if they are decimal commas, put a semicolon between the columns." } else { "" }));
        }
    }
    let n = p.x.len();
    let (pearson, influence) = stats::pearson(&p.x, &p.y, level / 100.0);
    let spearman = stats::spearman(&p.x, &p.y);
    let kendall = stats::kendall(&p.x, &p.y);

    let mut out = format!("Pearson's r = {}\n", show_r(pearson.c));
    let r2 = Corr { r: pearson.c.r * pearson.c.r, rest: pearson.c.rest };
    out += &format!("  r² = {}\n", show_r(r2));
    if pearson.c.rest == 0.0 {
        out += "  two-sided p = 0 (all points are on one straight line)\n";
    } else {
        out += &format!("  two-sided {} (t = {}, {} degree{} of freedom)\n", show_p(pearson.p), plain(pearson.t, 6), n - 2, if n == 3 { "" } else { "s" });
    }
    let percent = plain(level, 6);
    out += &match pearson.interval {
        Some((a, b)) => format!("  {percent}% confidence interval = {} to {} (Fisher z)\n", show_r(a), show_r(b)),
        None => format!("  {percent}% confidence interval: needs at least 4 pairs\n"),
    };
    out += &format!("Spearman's rho = {}\n", show_r(spearman.c));
    let perfect = spearman.c.rest == 0.0;
    if !perfect {
        out += &format!("  two-sided {} (t approximation)\n", show_p(spearman.p));
    }
    if let Some(e) = spearman.exact {
        out += &format!("  two-sided {} (exact, from all orders of the ranks)\n", show_p(e));
    }
    out += &format!("Kendall's tau-b = {}\n", show_r(kendall.c));
    let how = match (kendall.exact, kendall.ties) {
        (true, _) => "exact",
        (false, true) => "normal approximation with tie correction",
        (false, false) => "normal approximation",
    };
    out += &format!("  two-sided {} ({how})\n", show_p(kendall.p));
    out += &format!("Pairs (n) = {}\n", group(&n.to_string()));

    let first = (show(p.x[0].0), show(p.y[0].0));
    let last = (show(p.x[n - 1].0), show(p.y[n - 1].0));
    out += &format!("\nRead as: {}; first pair x = {}, y = {}; last pair x = {}, y = {}.\n", split.how, first.0, first.1, last.0, last.1);
    if names != ["x", "y"] {
        out += &format!("x is {}, y is {}.\n", quote(&names[0]), quote(&names[1]));
    }

    out += "\nNotes:\n- r measures only how close the points are to a straight line; look at the plot for curves, groups and outliers.\n";
    let mut marked = None;
    if let Some(i) = &influence {
        let moved = i.r.map_or(f64::INFINITY, |r| (r.r - pearson.c.r).abs());
        if moved > 0.1 {
            let point = format!("x = {}, y = {} ({} {})", show(p.x[i.index].0), show(p.y[i.index].0), split.place, p.at[i.index]);
            out += &match i.r {
                Some(r) => format!("- One point changes r a lot: without {point}, r = {} instead of {}.\n", show_r(r), show_r(pearson.c)),
                None => format!("- The whole correlation comes from one point: without {point}, a column is constant and there is no correlation.\n"),
            };
            marked = Some((i.index, i.r.map_or("without it: no r".to_string(), |r| format!("without it: r = {}", show_r(r)))));
        }
    }
    if n < 10 {
        out += if perfect { "- With fewer than 10 pairs the t approximation for Spearman's rho is rough, so the exact p is given.\n" } else { "- With fewer than 10 pairs the t approximation for Spearman's p is rough; the exact p is better.\n" };
    }
    if kendall.ties {
        out += "- There are equal values (ties): Spearman uses average ranks and Kendall uses tau-b. Kendall's p is then not exact";
        out += if n < 10 { ", and rough with so few pairs.\n" } else { ".\n" };
    }
    for note in &notes {
        out += &format!("- {note}\n");
    }

    let points: Vec<(f64, f64)> = p.x.iter().zip(&p.y).map(|(a, b)| (a.0, b.0)).collect();
    let axis = |i: usize, unit: &str| if unit.is_empty() || unit.starts_with('(') { names[i].clone() } else { format!("{} ({unit})", names[i]) };
    let axes = [axis(0, &cx.unit), axis(1, &cy.unit)];
    let svg = plot::svg(&plot::Picture {
        points: &points,
        names: [&axes[0], &axes[1]],
        title: &format!("r = {}, n = {}", show_r(pearson.c), group(&n.to_string())),
        marked: marked.as_ref().map(|(i, t)| (*i, t.as_str())),
    });
    Ok(Solution { report: out.trim_end().to_string(), svg })
}
