//! CVSS v3.1 base, temporal and environmental scores from a vector string, after the
//! specification of FIRST: https://www.first.org/cvss/v3-1/specification-document
mod metrics;
mod parse;
#[cfg(test)]
mod tests;

use metrics::{weight, BASE, ENVIRONMENTAL, METRICS, PRIVILEGES, SCOPE_AT, TEMPORAL, TO_MODIFIED};
use parse::defined;
pub use parse::MAX_CHARS;
use serde::Serialize;

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
pub struct Score {
    pub score: f64,
    pub severity: &'static str,
}

#[derive(Serialize, Debug)]
pub struct MetricValue {
    pub metric: &'static str,
    pub name: &'static str,
    pub value: &'static str,
    pub meaning: &'static str,
    /// Scope has no weight: it selects the formula.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<f64>,
}

#[derive(Serialize, Debug)]
pub struct Scores {
    pub summary: String,
    /// In the preferred order, without metrics that are Not Defined.
    pub vector: String,
    pub base: Score,
    pub impact_subscore: f64,
    pub exploitability_subscore: f64,
    pub temporal: Score,
    /// False: E, RL and RC are all missing or X, so the temporal score is the base score.
    pub temporal_metrics_set: bool,
    /// Only if an environmental metric is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environmental: Option<Score>,
    pub metrics: Vec<MetricValue>,
    pub notes: Vec<String>,
}

/// Appendix A of the specification: up to one decimal, with integers, so that 4.000000001
/// from binary fractions stays 4.0 and 4.02 becomes 4.1.
fn roundup(value: f64) -> f64 {
    let scaled = (value * 100_000.0).round() as u64;
    let tenths = scaled / 10_000 + u64::from(scaled % 10_000 != 0);
    tenths as f64 / 10.0
}

/// Table 14 of the specification.
fn rated(score: f64) -> Score {
    let severity = match score {
        s if s >= 9.0 => "Critical",
        s if s >= 7.0 => "High",
        s if s >= 4.0 => "Medium",
        s if s > 0.0 => "Low",
        _ => "None",
    };
    Score { score, severity }
}

/// Impact and exploitability together, before the temporal metrics.
fn combined(impact: f64, exploitability: f64, scope_changed: bool) -> f64 {
    if impact <= 0.0 {
        return 0.0;
    }
    let factor = if scope_changed { 1.08 } else { 1.0 };
    roundup((factor * (impact + exploitability)).min(10.0))
}

/// The subscores are published with one decimal, rounded to the nearest.
fn one_decimal(value: f64) -> f64 {
    (value.max(0.0) * 10.0).round() / 10.0
}

pub fn calculate(input: &str) -> Result<Scores, String> {
    let parse::Vector { version, letters, notes } = parse::parse(input)?;
    let letter = |i: usize| letters[i].unwrap_or("X");

    let changed = letter(SCOPE_AT) == "C";
    let base_weight = |i: usize| weight(i, letter(i), changed);
    let exploitability = 8.22 * base_weight(0) * base_weight(1) * base_weight(2) * base_weight(3);
    let iss = 1.0 - (1.0 - base_weight(5)) * (1.0 - base_weight(6)) * (1.0 - base_weight(7));
    let impact = if changed { 7.52 * (iss - 0.029) - 3.25 * (iss - 0.02).powi(15) } else { 6.42 * iss };
    let base = combined(impact, exploitability, changed);

    let maturity: Vec<f64> = TEMPORAL.map(|i| weight(i, letter(i), false)).collect();
    let with_temporal = |score: f64| roundup(score * maturity[0] * maturity[1] * maturity[2]);
    let temporal_metrics_set = TEMPORAL.into_iter().any(|i| defined(letters[i]));

    let environmental = ENVIRONMENTAL.into_iter().any(|i| defined(letters[i])).then(|| {
        let modified = |i: usize| if defined(letters[i + TO_MODIFIED]) { letter(i + TO_MODIFIED) } else { letter(i) };
        let changed = modified(SCOPE_AT) == "C";
        let w = |i: usize| weight(i, modified(i), changed);
        // CR, IR and AR are at 11 to 13, C, I and A at 5 to 7.
        let left = |i: usize| 1.0 - weight(i + 6, letter(i + 6), false) * w(i);
        let miss = (1.0 - left(5) * left(6) * left(7)).min(0.915);
        let impact = if changed { 7.52 * (miss - 0.029) - 3.25 * (miss * 0.9731 - 0.02).powi(13) } else { 6.42 * miss };
        rated(with_temporal(combined(impact, 8.22 * w(0) * w(1) * w(2) * w(3), changed)))
    });

    let modified_changed = if defined(letters[SCOPE_AT + TO_MODIFIED]) { letter(SCOPE_AT + TO_MODIFIED) == "C" } else { changed };
    let metrics = (0..METRICS.len())
        .filter_map(|i| {
            let value = letters[i]?;
            let metric = &METRICS[i];
            let weight = match i {
                _ if i >= TO_MODIFIED && value == "X" => None,
                _ if i == SCOPE_AT || i == SCOPE_AT + TO_MODIFIED => None,
                _ if i == PRIVILEGES + TO_MODIFIED => Some(weight(PRIVILEGES, value, modified_changed)),
                _ => Some(weight(i, value, changed)),
            };
            let meaning = metric.values.iter().find(|v| v.0 == value).map_or("", |v| v.1);
            Some(MetricValue { metric: metric.key, name: metric.name, value, meaning, weight })
        })
        .collect();

    let vector = (0..METRICS.len()).filter(|&i| defined(letters[i])).fold(format!("CVSS:{version}"), |text, i| format!("{text}/{}:{}", METRICS[i].key, letter(i)));
    let (base, temporal) = (rated(base), rated(with_temporal(base)));
    let mut summary = format!("Base score {:.1} ({})", base.score, base.severity);
    if temporal_metrics_set {
        summary += &format!(", temporal score {:.1} ({})", temporal.score, temporal.severity);
    }
    if let Some(e) = environmental {
        summary += &format!(", environmental score {:.1} ({})", e.score, e.severity);
    }
    Ok(Scores {
        summary,
        vector,
        base,
        impact_subscore: one_decimal(impact),
        exploitability_subscore: one_decimal(exploitability),
        temporal,
        temporal_metrics_set,
        environmental,
        metrics,
        notes,
    })
}

impl Scores {
    /// The result as text, for the page.
    pub fn report(&self) -> String {
        let line = |name: &str, s: &Score| format!("{name} score: {:.1} ({})", s.score, s.severity);
        let mut lines = vec![line("Base", &self.base)];
        lines.push(if self.temporal_metrics_set {
            line("Temporal", &self.temporal)
        } else {
            format!("{}, same as base: no temporal metrics set", line("Temporal", &self.temporal))
        });
        lines.extend(self.environmental.as_ref().map(|e| line("Environmental", e)));
        lines.push(String::new());
        lines.push(format!("Vector: {}", self.vector));
        lines.push(format!("Subscores: impact {:.1}, exploitability {:.1}", self.impact_subscore, self.exploitability_subscore));
        for (title, range) in [("Base metrics", BASE), ("Temporal metrics", TEMPORAL), ("Environmental metrics", ENVIRONMENTAL)] {
            let keys: Vec<&str> = METRICS[range].iter().map(|m| m.key).collect();
            let mut group = self.metrics.iter().filter(|m| keys.contains(&m.metric)).peekable();
            if group.peek().is_none() {
                continue;
            }
            lines.push(String::new());
            lines.push(title.into());
            lines.extend(group.map(|m| {
                let weight = m.weight.map(|w| format!(", weight {w}")).unwrap_or_default();
                format!("- {} ({}): {}{weight}", m.name, m.metric, m.meaning)
            }));
        }
        if !self.notes.is_empty() {
            lines.push(String::new());
            lines.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        }
        lines.join("\n")
    }
}

/// For the page's metric picker: one line per metric, "key<TAB>name<TAB>letter|meaning<TAB>...".
pub fn choices() -> String {
    let line = |m: &metrics::Metric| m.values.iter().fold(format!("{}\t{}", m.key, m.name), |text, v| format!("{text}\t{}|{}", v.0, v.1));
    METRICS.iter().map(line).collect::<Vec<_>>().join("\n")
}
