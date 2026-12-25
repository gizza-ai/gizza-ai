//! Buys and sells that bring a portfolio to its target allocation. All arithmetic is on
//! integers, so the trades always add up to the money that is added or withdrawn.
mod number;
mod parse;
mod plan;
mod whole;
#[cfg(test)]
mod tests;

use number::{show, show_short, ONE};
pub use parse::{MAX_CHARS, MAX_HOLDINGS, MAX_NAME};
use parse::Portfolio;
use plan::Asset;
use serde::Serialize;

/// All text fields can be empty except `holdings`.
#[derive(Default)]
pub struct Input<'a> {
    pub holdings: &'a str,
    pub targets: &'a str,
    pub cash_flow: &'a str,
    /// buy_and_sell (default) or cash_flow_only.
    pub method: &'a str,
    pub whole_shares: bool,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Trade {
    pub name: String,
    /// buy, sell or hold.
    pub action: &'static str,
    /// Never negative.
    pub amount: f64,
    /// Shares to trade; None without a price.
    pub shares: Option<f64>,
    pub price: Option<f64>,
    pub current_value: f64,
    /// None if nothing is invested yet.
    pub current_percent: Option<f64>,
    pub target_percent: f64,
    pub new_value: f64,
    pub new_percent: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Rebalance {
    pub summary: String,
    pub trades: Vec<Trade>,
    pub current_total: f64,
    pub cash_flow: f64,
    pub new_total: f64,
    pub total_buys: f64,
    pub total_sells: f64,
    /// Not invested, because of whole shares.
    pub left_over: f64,
    /// With cash_flow_only, if adding cash_flow does not reach the targets: the amount that would.
    pub cash_flow_to_reach_targets: Option<f64>,
    pub currency: Option<String>,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Rebalance {
    pub fn report(&self) -> &str {
        &self.report
    }
}

impl Portfolio {
    fn unit(&self) -> i128 {
        10_i128.pow(self.places as u32)
    }

    fn money(&self, v: i128) -> String {
        let sign = if v < 0 { "-" } else { "" };
        let digits = show(v.abs(), self.unit(), self.places);
        match self.currency {
            None => format!("{sign}{digits}"),
            // $5, but CHF 5
            Some(c) if c.is_ascii() && !c.ends_with('$') => format!("{sign}{c} {digits}"),
            Some(c) => format!("{sign}{c}{digits}"),
        }
    }

    fn float(&self, v: i128) -> f64 {
        v as f64 / self.unit() as f64
    }
}

/// a / b in percent, stored with 10^4.
fn share_of(a: i128, b: i128) -> i128 {
    number::divide(a * 1_000_000, b)
}

fn is_cash(name: &str) -> bool {
    name.eq_ignore_ascii_case("cash")
}

/// Terminal columns; most scripts from East Asia take two.
fn width(s: &str) -> usize {
    s.chars().map(|c| if matches!(u32::from(c), 0x1100..=0x115f | 0x2e80..=0xa4cf | 0xac00..=0xd7a3 | 0xf900..=0xfaff | 0xfe30..=0xfe6f | 0xff00..=0xff60 | 0x1f300..=0x1faff) { 2 } else { 1 }).sum()
}

fn table(rows: &[Vec<String>]) -> String {
    let columns = rows.first().map_or(0, Vec::len);
    let widths: Vec<usize> = (0..columns).map(|i| rows.iter().map(|r| width(&r[i])).max().unwrap_or(0).min(80)).collect();
    let mut out = String::new();
    for row in rows {
        let mut line = String::new();
        for (i, cell) in row.iter().enumerate() {
            let gap = " ".repeat(widths[i].saturating_sub(width(cell)));
            line += &if i == 0 { format!("{cell}{gap}") } else { format!("  {gap}{cell}") };
        }
        out += &format!("\n{}", line.trim_end());
    }
    out
}

pub fn calculate(input: &Input) -> Result<Rebalance, String> {
    let method = input.method.trim().to_ascii_lowercase();
    let one_way = match method.as_str() {
        "" | "buy_and_sell" => false,
        "cash_flow_only" => true,
        _ => return Err(format!("method: \"{}\" is not possible. Use one of: buy_and_sell, cash_flow_only.", number::shorten(&method))),
    };
    let mut notes = Vec::new();
    let p = parse::portfolio(input.holdings, input.targets, input.cash_flow, &mut notes)?;
    let flow = p.cash_flow;
    let before: i128 = p.holdings.iter().map(|h| h.value).sum();
    let after = before + flow;
    if one_way && flow == 0 {
        return Err("cash_flow is missing. With method cash_flow_only, enter the money you add (5000) or withdraw (-2000); or set method to buy_and_sell.".into());
    }
    if before == 0 && flow <= 0 {
        return Err("holdings: the total value is 0. Enter the value of at least one holding, or money to add in cash_flow.".into());
    }
    if after <= 0 {
        return Err(format!("cash_flow: you cannot withdraw {} from a portfolio worth {}. Withdraw less than the total.", p.money(-flow), p.money(before)));
    }

    let assets: Vec<Asset> = p.holdings.iter().map(|h| Asset { value: h.value, weight: h.weight, lot: h.lot }).collect();
    let plan::Plan { trades, goal } = plan::trades(&assets, flow, one_way, input.whole_shares, p.unit());
    let all: i128 = assets.iter().map(|a| a.weight).sum();
    let left = flow - trades.iter().map(|t| t.amount).sum::<i128>();
    let buys: i128 = trades.iter().map(|t| t.amount.max(0)).sum();
    let sells: i128 = trades.iter().map(|t| (-t.amount).max(0)).sum();
    if input.whole_shares && assets.iter().all(|a| a.lot.is_none()) {
        notes.push("Whole shares had no effect, because no holding has a price. Write shares and price, such as VTI, 120 @ 250.50.".into());
    }

    let whole = input.whole_shares && assets.iter().any(|a| a.lot.is_some());
    if whole {
        // How far each holding is from its target, before and after.
        let far = |i: usize| ((assets[i].value - goal[i]).abs(), (assets[i].value + trades[i].amount - goal[i]).abs());
        let names = |test: &dyn Fn(usize) -> bool| -> Vec<String> { (0..assets.len()).filter(|&i| test(i)).map(|i| format!("\"{}\"", number::shorten(&p.holdings[i].name))).collect() };
        let further = names(&|i| far(i).1 > far(i).0);
        if !further.is_empty() {
            notes.push(format!("To pay the withdrawal in whole shares, more was sold than the targets ask for. Further from the target than before: {}.", parse::few(further)));
        }
        let off = names(&|i| far(i).1 * 100 > after);
        if !one_way && !off.is_empty() {
            notes.push(format!("Because only whole shares are traded, these end more than 1 percentage point from their target: {}.", parse::few(off)));
        }
    }

    let mut list = Vec::new();
    let mut sentences = Vec::new();
    let mut rows = vec![["Holding", "Now", "Now %", "Target %", "Trade", "After", "After %"].map(String::from).to_vec()];
    for ((h, a), t) in p.holdings.iter().zip(&assets).zip(&trades) {
        let size = t.amount.abs();
        // Enough decimals to be within a cent, and no more than are stored.
        let share_places = a.lot.map_or(0, |(_, price)| ((price / ONE).to_string().len() + 2).min(8));
        let shares = t.shares.map(|n| if n.abs() == a.lot.map_or(0, |l| l.0) { n.abs() } else {
            let step = 10_i128.pow(8 - share_places as u32);
            number::divide(n.abs(), step) * step
        });
        let action = if t.amount > 0 { "buy" } else if t.amount < 0 { "sell" } else { "hold" };
        if t.amount != 0 {
            let amount = p.money(size);
            let detail = match (shares, a.lot) {
                (Some(n), Some((_, price))) => {
                    let price_text = show(price, ONE, show_short(price, ONE, 8).split_once('.').map_or(0, |(_, f)| f.len()).max(2));
                    format!(" ({} {} at {price_text})", show_short(n, ONE, 8), if n == ONE { "share" } else { "shares" })
                }
                _ => String::new(),
            };
            sentences.push((t.amount > 0, match (is_cash(&h.name), t.amount > 0) {
                (true, true) => format!("Add {amount} to {}", h.name),
                (true, false) => format!("Take {amount} from {}", h.name),
                (false, true) => format!("Buy {amount} of {}{detail}", h.name),
                (false, false) => format!("Sell {amount} of {}{detail}", h.name),
            }));
        }
        let now = (before > 0).then(|| share_of(a.value, before));
        let target = share_of(a.weight, all);
        let new = a.value + t.amount;
        let new_percent = share_of(new, after);
        let two = |v: i128| format!("{}%", show(v, 10_000, 2));
        rows.push(vec![
            h.name.clone(),
            show(a.value, p.unit(), p.places),
            now.map_or("-".into(), two),
            two(target),
            format!("{}{}", if t.amount > 0 { "+" } else { "" }, show(t.amount, p.unit(), p.places)),
            show(new, p.unit(), p.places),
            two(new_percent),
        ]);
        let float = |v: i128| v as f64 / ONE as f64;
        let percent = |v: i128| v as f64 / 10_000.0;
        list.push(Trade {
            name: h.name.clone(),
            action,
            amount: p.float(size),
            shares: shares.map(float),
            price: a.lot.map(|l| float(l.1)),
            current_value: p.float(a.value),
            current_percent: now.map(percent),
            target_percent: percent(target),
            new_value: p.float(new),
            new_percent: percent(new_percent),
        });
    }
    // Sell first: that pays for the buys.
    sentences.sort_by_key(|s| s.0);
    let mut lines: Vec<String> = sentences.into_iter().map(|s| s.1).collect();
    if lines.is_empty() {
        let near = assets.iter().any(|a| a.value * all != a.weight * after);
        lines.push(if near && whole {
            "No trades: a trade in whole shares would bring no holding closer to its target, or cost more than is available".into()
        } else if near { "No trades: the portfolio is as close to its targets as it can get".into() } else { "No trades: the portfolio is at its targets".into() });
    }
    if left > 0 {
        lines.push(format!("{} is left over, because only whole shares are traded", p.money(left)));
    }

    let mut needed = None;
    if one_way && flow > 0 {
        let reach = plan::contribution_to_reach(&assets);
        needed = reach.filter(|r| *r > flow);
        match reach {
            Some(r) if r > flow => notes.push(format!("Without selling, the targets are not reached yet. That takes {} in total instead of {}.", p.money(r), p.money(flow))),
            None => notes.push("Without selling, the targets cannot be reached: a holding with a target of 0% has a value.".into()),
            _ => {}
        }
    }
    let total = match flow {
        0 => format!("Total: {}", p.money(before)),
        f => format!("Total: {} {} {} {} = {}", p.money(before), if f > 0 { "+" } else { "-" }, p.money(f.abs()), if f > 0 { "added" } else { "withdrawn" }, p.money(after)),
    };
    let mut report = format!("{}\n\n{total}\n{}", lines.join("\n"), table(&rows));
    if !notes.is_empty() {
        report += &format!("\n\nNotes:\n- {}", notes.join("\n- "));
    }
    Ok(Rebalance {
        summary: format!("{}.", lines.join(". ")),
        trades: list,
        current_total: p.float(before),
        cash_flow: p.float(flow),
        new_total: p.float(after),
        total_buys: p.float(buys),
        total_sells: p.float(sells),
        left_over: p.float(left),
        cash_flow_to_reach_targets: needed.map(|v| p.float(v)),
        currency: p.currency.map(str::to_string),
        notes,
        report,
    })
}
