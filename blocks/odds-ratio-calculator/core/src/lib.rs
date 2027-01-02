//! odds-ratio-calculator core: odds ratio, relative risk, risk difference and number needed
//! from a 2x2 table, with confidence intervals and p-values. Shared by the skill block and
//! the web page.
mod line;
mod names;
mod stats;
mod table;
#[cfg(test)]
mod tests;

use gizza_ai_number_text::{group, plain, shorten};
use serde::Serialize;
use stats::{Cells, Estimate};

pub const MAX_CHARS: usize = 2000;
pub const MAX_COUNT: u64 = 1_000_000_000;
pub const MIN_CONFIDENCE: f64 = 50.0;
pub const MAX_CONFIDENCE: f64 = 99.99;
pub const DEFAULT_CONFIDENCE: f64 = 95.0;
pub const LAYOUTS: [&str; 2] = ["rows", "columns"];

#[derive(Debug, Serialize)]
pub struct Group {
    pub name: String,
    pub events: u64,
    pub non_events: u64,
    pub total: u64,
    pub risk: f64,
}

/// `value` is null if it cannot be estimated, `low` and `high` if there is no interval.
#[derive(Debug, Serialize)]
pub struct Measure {
    pub value: Option<f64>,
    pub low: Option<f64>,
    pub high: Option<f64>,
    /// 0.5 was added to each cell.
    pub corrected: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct NumberNeeded {
    pub value: Option<f64>,
    pub rounded_up: Option<u64>,
    pub low: Option<f64>,
    pub high: Option<f64>,
    /// "more" or "fewer" events in group 1.
    pub events_in_group_1: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct Test {
    pub statistic: f64,
    pub p_value: f64,
}

#[derive(Debug, Serialize)]
pub struct Analysis {
    pub groups: [Group; 2],
    pub read_as: String,
    pub confidence_percent: f64,
    /// Odds in group 1 ÷ odds in group 2.
    pub odds_ratio: Measure,
    /// Risk in group 1 ÷ risk in group 2.
    pub relative_risk: Measure,
    /// Risk in group 1 − risk in group 2.
    pub risk_difference: Measure,
    pub number_needed: NumberNeeded,
    pub fisher_p_value: f64,
    pub chi_square: Option<Test>,
    pub chi_square_yates: Option<Test>,
    pub agreement: String,
    pub notes: Vec<String>,
    pub report: String,
}

/// Four digits, or more where rounding would move the number onto or over the limit.
fn show(v: f64, limit: f64) -> String {
    for digits in 4..=15 {
        let text = if v != 0.0 && !(1e-4..1e12).contains(&v.abs()) { format!("{v:.*e}", digits - 1) } else { plain(v, digits) };
        let shown: f64 = text.parse().unwrap_or(v);
        if v.partial_cmp(&limit) == shown.partial_cmp(&limit) {
            return if text.contains('e') { text } else { group(&text) };
        }
    }
    plain(v, 17)
}

fn show_p(p: f64, alpha: f64) -> String {
    if p < 1e-300 { "p is below 1e-300".into() } else { format!("p = {}", show(p, alpha)) }
}

impl Measure {
    fn new(e: Estimate, corrected: bool, reason: Option<String>) -> Self {
        Measure { value: Some(e.value), low: e.interval.map(|i| i.0), high: e.interval.map(|i| i.1), corrected, reason }
    }

    fn none(reason: &str) -> Self {
        Measure { value: None, low: None, high: None, corrected: false, reason: Some(reason.into()) }
    }

    fn excludes(&self, no_effect: f64) -> Option<bool> {
        Some(self.low? > no_effect || self.high? < no_effect)
    }

    /// `also` is the value in another unit.
    fn text(&self, no_effect: f64, also: &str) -> String {
        let reason = self.reason.as_deref().unwrap_or_default();
        match (self.value, self.low, self.high) {
            (Some(v), Some(l), Some(h)) => {
                let comma = if reason.is_empty() { "" } else { ", " };
                format!("{} ({} to {}){also}{comma}{reason}", show(v, no_effect), show(l, no_effect), show(h, no_effect))
            }
            (Some(v), ..) => format!("{}{also} (no interval, {reason})", show(v, no_effect)),
            _ => format!("not estimable, {reason}"),
        }
    }
}

/// The ratio as it is, or with 0.5 added to each cell if it divides by zero or has no interval.
fn ratio(cells: &Cells, zero: bool, raw: (u128, u128), of: impl Fn(f64) -> Estimate) -> Measure {
    if !zero {
        let e = of(0.0);
        let reason = e.interval.is_none().then(|| "because everyone had the event in both groups".to_string());
        return Measure::new(e, false, reason);
    }
    if cells.one_outcome() {
        return Measure::none(if cells.a == 0 { "because nobody had the event" } else { "because everyone had the event" });
    }
    let without = if raw.1 == 0 { "infinite" } else { "0" };
    Measure::new(of(0.5), true, Some(format!("with 0.5 added to each cell because of a zero (Haldane-Anscombe correction); without it: {without}")))
}

pub fn calculate(text: &str, groups_in: &str, confidence: f64) -> Result<Analysis, String> {
    let turned = match groups_in.trim().to_lowercase().as_str() {
        "" | "rows" => false,
        "columns" => true,
        _ => return Err(format!("groups_in cannot be \"{}\". Use rows or columns.", shorten(groups_in, 40))),
    };
    if !(MIN_CONFIDENCE..=MAX_CONFIDENCE).contains(&confidence) {
        let percent = plain(confidence * 100.0, 6);
        let hint = if (0.5..1.0).contains(&confidence) { format!(" Write {percent} for {percent}%.") } else { String::new() };
        return Err(format!("The confidence level must be from {MIN_CONFIDENCE} to {MAX_CONFIDENCE} percent, such as 95.{hint}"));
    }
    let table::Table { cells, names, events, non_events, read_as, mut notes } = table::parse(text, turned)?;
    let Cells { a, b, c, d } = cells;
    let (n1, n2) = (cells.n1(), cells.n2());
    let z = stats::z_for(confidence);
    let alpha: f64 = plain((100.0 - confidence) / 100.0, 10).parse().unwrap_or(0.05);

    let product = |x: u64, y: u64| u128::from(x) * u128::from(y);
    let odds_ratio = ratio(&cells, a == 0 || b == 0 || c == 0 || d == 0, (product(a, d), product(b, c)), |add| cells.odds_ratio(add, z));
    let relative_risk = ratio(&cells, a == 0 || c == 0, (product(a, n2), product(c, n1)), |add| cells.relative_risk(add, z));
    let difference = cells.risk_difference(z);
    let no_width = difference.interval.is_none().then(|| "because Wald's interval has no width when both risks are 0% or 100%".to_string());
    let risk_difference = Measure::new(difference, false, no_width);

    let more = if difference.value > 0.0 { "more" } else { "fewer" };
    let none = |reason| NumberNeeded { value: None, rounded_up: None, low: None, high: None, events_in_group_1: None, reason: Some(reason) };
    let number_needed = match (cells.number_needed(), difference.interval) {
        (None, _) => none("because the risks are equal"),
        (_, Some((l, h))) if l <= 0.0 && h >= 0.0 => none("because the interval of the risk difference includes 0"),
        (Some((v, up)), interval) => {
            let ends = interval.map(|(l, h)| (1.0 / l.abs().max(h.abs()), 1.0 / l.abs().min(h.abs())));
            NumberNeeded { value: Some(v), rounded_up: Some(up), low: ends.map(|e| e.0), high: ends.map(|e| e.1), events_in_group_1: Some(more), reason: None }
        }
    };

    let test = |yates| cells.chi_square(yates).map(|statistic| Test { statistic, p_value: stats::chi_square_p(statistic) });
    let (fisher_p_value, chi_square, chi_square_yates) = (cells.fisher(), test(false), test(true));

    // Which results are on which side?
    let p = |t: &Option<Test>| t.as_ref().map(|t| t.p_value < alpha);
    let results = [
        ("Fisher's p", Some(fisher_p_value < alpha)),
        ("the chi-square p", p(&chi_square)),
        ("the p with Yates's correction", p(&chi_square_yates)),
        ("the interval of the odds ratio", odds_ratio.excludes(1.0)),
        ("the interval of the relative risk", relative_risk.excludes(1.0)),
        ("the interval of the risk difference", risk_difference.excludes(0.0)),
    ];
    let side = |want: bool| results.iter().filter(|r| r.1 == Some(want)).map(|r| r.0).collect::<Vec<_>>().join(", ");
    let (yes, no) = (side(true), side(false));
    let level = plain(alpha, 6);
    let agreement = if yes.is_empty() {
        format!("At {level} the results agree: none of them shows a difference between the groups. That does not prove that there is none.")
    } else if no.is_empty() {
        format!("At {level} the results agree: all of them show a difference between the groups.")
    } else {
        format!("At {level} the results DISAGREE, so report all of them. A difference is shown by: {yes}. Not by: {no}.")
    };

    if !cells.one_outcome() && cells.smallest_expected() < 5.0 {
        notes.push(format!("The smallest expected count is {}, which is below 5. The chi-square p-values are then rough; Fisher's exact test is better. The intervals are rough too.", show(cells.smallest_expected(), 5.0)));
    }
    if risk_difference.low.is_some() && (a == 0 || b == 0 || c == 0 || d == 0) {
        notes.push("A group with a risk of 0% or 100% adds nothing to the width of Wald's interval, so the interval of the risk difference is too narrow.".into());
    }

    let risk = |x: u64, n: u64| x as f64 / n as f64;
    let named = |i: usize| {
        let name = shorten(&names[i], 60);
        if name.is_empty() || name.eq_ignore_ascii_case(&format!("group {}", i + 1)) { (format!("Group {}", i + 1), format!("group {}", i + 1)) } else { (format!("Group {} ({name})", i + 1), format!("group {} ({name})", i + 1)) }
    };
    let (g1, g2) = (named(0), named(1));
    let count = |v: u64| group(&v.to_string());
    let counted = |v: u64, n: &str, usual: &str| match n {
        "" => format!("{} {usual}{}", count(v), if v == 1 { "" } else { "s" }),
        n => format!("{} \"{}\"", count(v), shorten(n, 60)),
    };
    let echo = |title: &str, x: u64, y: u64| {
        let share = risk(x, x + y) * 100.0;
        let share = if y > 0 { show(share, 100.0) } else { "100".into() };
        format!("- {title}: {}, {}, total {}, risk {share}%", counted(x, &events, "event"), counted(y, &non_events, "non-event"), count(x + y))
    };
    let points = show(difference.value * 100.0, 0.0);
    let needed = match (&number_needed, number_needed.value, number_needed.rounded_up) {
        (n, Some(v), Some(up)) => {
            let title = if more == "more" { "harm, or to treat if the event is wanted" } else { "treat, or to harm if the event is wanted" };
            let interval = match (n.low, n.high) {
                (Some(l), Some(h)) => format!("({} to {})", show(l, 1.0), show(h, 1.0)),
                _ => "(no interval)".into(),
            };
            let (v, rounded) = (show(v, 1.0), if v.fract() == 0.0 { String::new() } else { format!(", rounded up {}", count(up)) });
            format!("- Number needed to {title}: {v} {interval}{rounded}. That is one event {more} for every {v} people in {}", g1.1)
        }
        (n, ..) => format!("- Number needed to treat or harm: not estimable, {}", n.reason.unwrap_or_default()),
    };
    let chi = |name: &str, t: &Option<Test>| match t {
        Some(t) => format!("- {name}: {}, {}", show(t.statistic, 0.0), show_p(t.p_value, alpha)),
        None => format!("- {name}: not possible, because all had the same outcome"),
    };
    let mut report = vec![
        format!("Table, read as {read_as}:"),
        echo(&g1.0, a, b),
        echo(&g2.0, c, d),
        String::new(),
        format!("Results with {}% confidence intervals:", plain(confidence, 6)),
        format!("- Odds ratio: {}", odds_ratio.text(1.0, "")),
        format!("- Relative risk: {}", relative_risk.text(1.0, "")),
        format!("- Risk difference: {}", risk_difference.text(0.0, &format!(", or {points} percentage points"))),
        needed,
        format!("Relative risk = risk in {} ÷ risk in {}. The odds ratio also divides group 1 by group 2, and the difference is group 1 − group 2.", g1.1, g2.1),
        String::new(),
        "Two-sided tests:".into(),
        format!("- Fisher's exact test: {}", show_p(fisher_p_value, alpha)),
        chi("Chi-square without correction", &chi_square),
        chi("Chi-square with Yates's correction", &chi_square_yates),
        agreement.clone(),
    ];
    if !notes.is_empty() {
        report.extend([String::new(), "Notes:".into()]);
        report.extend(notes.iter().map(|n| format!("- {n}")));
    }

    let side = |title: String, x: u64, y: u64| Group { name: title, events: x, non_events: y, total: x + y, risk: risk(x, x + y) };
    let name = |i: usize| if names[i].is_empty() { format!("Group {}", i + 1) } else { shorten(&names[i], 60) };
    Ok(Analysis {
        groups: [side(name(0), a, b), side(name(1), c, d)],
        read_as,
        confidence_percent: confidence,
        odds_ratio,
        relative_risk,
        risk_difference,
        number_needed,
        fisher_p_value,
        chi_square,
        chi_square_yates,
        agreement,
        notes,
        report: report.join("\n"),
    })
}
