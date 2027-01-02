//! Rounds the results once, for the text and the JSON together, and writes the text.
use gizza_ai_number_text::{fixed, group, plain};

use crate::price::{cents, Price};
use crate::read::Board;
use crate::CUBIC_METRES;

/// 4 digits, and at least 2 decimals: 5.333, 53.33, 5333.33, 0.01258.
pub fn round(v: f64) -> f64 {
    // First without the noise of the multiplications, so that halves go up.
    let v: f64 = plain(v, 12).parse().unwrap_or(v);
    let text = if v >= 100.0 { fixed(v, 2) } else { plain(v, 4) };
    text.parse().unwrap_or(v)
}

/// The number as it is shown.
pub fn amount(v: f64) -> String {
    group(&plain(round(v), 15))
}

fn feet(v: f64) -> String {
    let text = amount(v);
    format!("{text} board {}", if text == "1" { "foot" } else { "feet" })
}

/// "5.333 board feet (0.01258 m³)"
pub fn cubic(board_feet: f64) -> String {
    format!("{} ({} m³)", feet(board_feet), amount(board_feet * CUBIC_METRES))
}

/// The first three, without repeats.
pub fn size_list(all: &[String]) -> String {
    let mut unique: Vec<&String> = Vec::new();
    let mut more = 0;
    for s in all {
        if unique.contains(&s) {
            continue;
        }
        if unique.len() == 3 {
            more += 1;
        } else {
            unique.push(s);
        }
    }
    let shown = unique.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("; ");
    if more > 0 { format!("{shown}; and more") } else { shown }
}

/// One board of the list. Every number is rounded as it is shown.
#[derive(Clone, Debug)]
pub struct Row {
    pub size: String,
    pub thickness_in: f64,
    pub width_in: f64,
    pub length_ft: f64,
    /// None for a total in linear feet.
    pub quantity: Option<u32>,
    pub board_feet_each: f64,
    pub board_feet: f64,
    pub cubic_metres: f64,
    pub cost: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub summary: String,
    pub rows: Vec<Row>,
    /// None if the list has linear feet in it.
    pub pieces: Option<u64>,
    pub linear_feet: f64,
    /// Without waste, as all numbers that do not say otherwise.
    pub board_feet: f64,
    pub cubic_metres: f64,
    pub cost: Option<f64>,
    pub waste_percent: f64,
    pub board_feet_with_waste: f64,
    pub cubic_metres_with_waste: f64,
    pub cost_with_waste: Option<f64>,
    pub steps: Vec<String>,
    pub notes: Vec<String>,
    costs: Vec<String>,
    without_waste: String,
}

fn equal(shown: f64, exact: f64) -> bool {
    (shown - exact).abs() <= 1e-9 * exact.abs()
}

fn steps(b: &Board, total: f64, price: Option<&Price>, waste: f64) -> Vec<String> {
    let mut steps = Vec::new();
    let (t, w, l, each) = (b.thickness, b.width, b.length / 12.0, b.board_feet());
    let sign = |exact: bool| if exact { "=" } else { "≈" };
    let exact = [t, w, l, each].iter().all(|v| equal(round(*v), *v));
    steps.push(format!("{} in × {} in × {} ft ÷ 12 {} {}", amount(t), amount(w), amount(l), sign(exact), feet(each)));
    if b.count() > 1.0 {
        steps.push(format!("{} × {} {} {}", amount(each), group(&b.count().to_string()), sign(equal(round(each), each) && equal(round(total), total)), feet(total)));
    }
    let bought = total * (1.0 + waste / 100.0);
    if waste > 0.0 {
        steps.push(format!("{} + {}% waste {} {}", amount(total), plain(waste, 12), sign(equal(round(total), total) && equal(round(bought), bought)), feet(bought)));
    }
    if let Some(p) = price {
        let cost = bought * p.value;
        let shown: f64 = cents(cost).parse().unwrap_or(cost);
        steps.push(format!("{} × {} {} {}", amount(bought), p.shown(), sign(equal(round(bought), bought) && equal(shown, cost)), p.money(cost)));
    }
    steps
}

pub fn outcome(boards: &[Board], price: Option<&Price>, waste: f64, mut notes: Vec<String>) -> Outcome {
    let total: f64 = boards.iter().map(|b| b.board_feet() * b.count()).sum();
    let bought = total * (1.0 + waste / 100.0);
    let money = |bf: f64| price.and_then(|p| cents(bf * p.value).parse::<f64>().ok());
    let with_price = |bf: f64| match price {
        Some(p) => format!("{}, {} at {} per board foot", cubic(bf), p.money(bf * p.value), p.shown()),
        None => cubic(bf),
    };
    let rows: Vec<Row> = boards
        .iter()
        .map(|b| {
            let bf = b.board_feet() * b.count();
            Row {
                size: b.size(),
                thickness_in: round(b.thickness),
                width_in: round(b.width),
                length_ft: round(b.length / 12.0),
                quantity: b.quantity,
                board_feet_each: round(b.board_feet()),
                board_feet: round(bf),
                cubic_metres: round(bf * CUBIC_METRES),
                cost: money(bf),
            }
        })
        .collect();
    if let (Some(cost), true) = (money(total), rows.len() > 1) {
        let sum: f64 = rows.iter().filter_map(|r| r.cost).sum();
        if (sum - cost).abs() > 0.005 {
            notes.push("The total cost is calculated before rounding, so it can differ a little from the sum of the rounded costs.".into());
        }
    }
    let first = match waste > 0.0 {
        true => format!("Total with {}% waste: {}", plain(waste, 12), with_price(bought)),
        false => format!("Total: {}", with_price(total)),
    };
    Outcome {
        summary: first,
        pieces: boards.iter().map(|b| b.quantity.map(u64::from)).sum(),
        linear_feet: round(boards.iter().map(|b| b.length / 12.0 * b.count()).sum()),
        board_feet: round(total),
        cubic_metres: round(total * CUBIC_METRES),
        cost: money(total),
        waste_percent: waste,
        board_feet_with_waste: round(bought),
        cubic_metres_with_waste: round(bought * CUBIC_METRES),
        cost_with_waste: money(bought),
        steps: if let [b] = boards { steps(b, total, price, waste) } else { Vec::new() },
        notes,
        costs: boards.iter().filter_map(|b| price.map(|p| p.money(b.board_feet() * b.count() * p.value))).collect(),
        without_waste: if waste > 0.0 { format!("Without waste: {}", with_price(total)) } else { String::new() },
        rows,
    }
}

fn table(cells: &[Vec<String>]) -> String {
    let columns = cells.first().map_or(0, Vec::len);
    let widths: Vec<usize> = (0..columns).map(|c| cells.iter().map(|r| r[c].chars().count()).max().unwrap_or(0).min(80)).collect();
    let mut out = String::new();
    for row in cells {
        let mut line = String::new();
        for (i, (cell, w)) in row.iter().zip(&widths).enumerate() {
            let pad = " ".repeat(w.saturating_sub(cell.chars().count()));
            line += &if i == 0 { format!("{cell}{pad}") } else { format!("  {pad}{cell}") };
        }
        out += line.trim_end();
        out.push('\n');
    }
    out
}

impl Outcome {
    /// The text of the page.
    pub fn report(&self) -> String {
        let mut out = format!("{}\n", self.summary);
        if !self.without_waste.is_empty() {
            out += &format!("{}\n", self.without_waste);
        }
        let length = format!("{} linear ft", amount(self.linear_feet));
        out += &match self.pieces {
            Some(1) => format!("1 board, {length}\n\n"),
            Some(n) => format!("{} boards, {length} in total\n\n", group(&n.to_string())),
            None => format!("{length} in total\n\n"),
        };
        let mut head = vec!["Size".to_string(), "Qty".into(), "bf each".into(), "bf".into()];
        if !self.costs.is_empty() {
            head.push("Cost".into());
        }
        let mut cells = vec![head];
        for (i, r) in self.rows.iter().enumerate() {
            let (qty, each) = match r.quantity {
                Some(q) => (group(&q.to_string()), amount(r.board_feet_each)),
                None => ("-".into(), "-".into()),
            };
            let mut row = vec![r.size.clone(), qty, each, amount(r.board_feet)];
            row.extend(self.costs.get(i).cloned());
            cells.push(row);
        }
        out += &table(&cells);
        for (title, lines) in [("Steps", &self.steps), ("Notes", &self.notes)] {
            if !lines.is_empty() {
                out += &format!("\n{title}\n");
                for l in lines {
                    out += &format!("- {l}\n");
                }
            }
        }
        out.trim_end().to_string()
    }
}
