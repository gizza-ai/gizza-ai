//! Bayes' theorem in three forms: a test with sensitivity and specificity, prior odds with
//! likelihood ratios, and a list of hypotheses.
mod format;
mod parse;
mod table;
#[cfg(test)]
mod tests;

use format::{count, input_percent, one_in, ratio, result_percent, tidy_float};
use parse::{probability, quote, Kind, Style};
pub use parse::{Prob, MAX_CHARS, MAX_RATIO, MIN_LIKELIHOOD, MIN_PROB, MIN_RATIO};
use serde::Serialize;
pub use table::{MAX_NAME_CHARS, MAX_ROWS, MAX_TABLE_CHARS};

/// Most test results in a row, and most likelihood ratios.
pub const MAX_STEPS: usize = 20;
/// Priors may miss 100% by this much, as rounded percentages do.
pub const SUM_TOLERANCE: f64 = 0.001;

#[derive(Default, Clone, Copy)]
pub struct Input<'a> {
    pub prior: &'a str,
    pub sensitivity: &'a str,
    pub specificity: &'a str,
    pub false_positive_rate: &'a str,
    pub results: &'a str,
    pub likelihood_ratio: &'a str,
    pub hypotheses: &'a str,
    pub normalize: bool,
}

#[derive(Serialize, Debug)]
pub struct Step {
    /// "positive", "negative" or the likelihood ratio.
    pub evidence: String,
    pub posterior: f64,
}

#[derive(Serialize, Debug)]
pub struct Posterior {
    pub name: String,
    pub prior: f64,
    pub likelihood: f64,
    pub posterior: f64,
}

/// Whole people; the exact shares are in the probabilities.
#[derive(Serialize, Debug)]
pub struct Frequencies {
    pub people: f64,
    pub true_positives: f64,
    pub false_negatives: f64,
    pub false_positives: f64,
    pub true_negatives: f64,
}

#[derive(Serialize, Debug)]
#[serde(untagged)]
pub enum Details {
    Test {
        prior: f64,
        sensitivity: f64,
        specificity: f64,
        false_positive_rate: f64,
        /// None if that result cannot occur.
        posterior_if_positive: Option<f64>,
        posterior_if_negative: Option<f64>,
        probability_of_positive: f64,
        likelihood_ratio_positive: Option<f64>,
        likelihood_ratio_negative: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        posterior_after_results: Option<f64>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        steps: Vec<Step>,
        natural_frequencies: Frequencies,
    },
    Odds {
        prior: f64,
        prior_odds: Option<f64>,
        posterior: f64,
        posterior_odds: Option<f64>,
        steps: Vec<Step>,
    },
    Hypotheses {
        most_probable: Vec<String>,
        probability_of_evidence: f64,
        hypotheses: Vec<Posterior>,
    },
}

#[derive(Serialize, Debug)]
pub struct Answer {
    /// "test", "odds" or "hypotheses".
    pub form: &'static str,
    pub answer: String,
    pub read_as: String,
    #[serde(flatten)]
    pub details: Details,
    pub tree: String,
    pub notes: Vec<String>,
}

impl Answer {
    /// The text on the page.
    pub fn report(&self) -> String {
        let mut out = format!("{}\n\nRead as: {}\n\n{}", self.answer, self.read_as, self.tree);
        if !self.notes.is_empty() {
            out += "\n\nNotes";
            for n in &self.notes {
                out += &format!("\n- {n}");
            }
        }
        out
    }
}

/// The two weights as probabilities, or None if both are 0: the evidence cannot occur.
fn normalized(yes: f64, no: f64) -> Option<Prob> {
    let sum = yes + no;
    (sum > 0.0).then(|| Prob { p: yes / sum, q: no / sum })
}

fn quotient(a: f64, b: f64) -> Option<f64> {
    (b > 0.0).then(|| tidy_float(a / b))
}

/// The number of people for the tree: 10,000, or more until each group has at least 5.
/// Groups too small for 1,000,000,000,000 people do not count; then the flag is true.
fn people_for(groups: &[f64]) -> (f64, bool) {
    const MOST: f64 = 1e12;
    let has_tiny = groups.iter().any(|g| *g > 0.0 && g * MOST < 5.0);
    let mut people = 1e4;
    while people < MOST && groups.iter().any(|g| g * MOST >= 5.0 && g * people < 4.999999) {
        people *= 10.0;
    }
    (people, has_tiny)
}

const TINY: &str = "Some groups are too small to show in the tree and are rounded to 0. The percentages are not affected.";

/// "none" counts as empty: agents write it for a field that they do not use.
fn filled(s: &str) -> &str {
    if s.trim().eq_ignore_ascii_case("none") { "" } else { s }
}

pub fn calculate(i: &Input) -> Result<Answer, String> {
    let i = &Input {
        prior: filled(i.prior),
        sensitivity: filled(i.sensitivity),
        specificity: filled(i.specificity),
        false_positive_rate: filled(i.false_positive_rate),
        results: filled(i.results),
        likelihood_ratio: filled(i.likelihood_ratio),
        hypotheses: filled(i.hypotheses),
        normalize: i.normalize,
    };
    let is_set = |s: &str| !s.trim().is_empty();
    let test: Vec<&str> = [("sensitivity", i.sensitivity), ("specificity", i.specificity), ("false_positive_rate", i.false_positive_rate), ("results", i.results)].iter().filter(|(_, v)| is_set(v)).map(|(n, _)| *n).collect();
    if is_set(i.hypotheses) {
        let mut others = test;
        others.extend([("prior", i.prior), ("likelihood_ratio", i.likelihood_ratio)].iter().filter(|(_, v)| is_set(v)).map(|(n, _)| *n));
        if !others.is_empty() {
            return Err(format!("hypotheses cannot be combined with {}. The list has its own priors and likelihoods. Leave one or the other empty.", others.join(", ")));
        }
        return hypotheses(i);
    }
    if is_set(i.likelihood_ratio) {
        if !test.is_empty() {
            return Err(format!("likelihood_ratio cannot be combined with {}. Enter the likelihood ratio, or the sensitivity and specificity, not both.", test.join(", ")));
        }
        if !is_set(i.prior) {
            return Err("prior is missing: the probability before the evidence, such as 40% or odds 2:3.".into());
        }
        return odds(i);
    }
    if test.is_empty() && !is_set(i.prior) {
        return Err("Nothing to calculate. Enter prior, sensitivity and specificity (or false_positive_rate) for a test; prior and likelihood_ratio; or a list of hypotheses.".into());
    }
    if !is_set(i.prior) {
        return Err("prior is missing: how common the condition is before the test, such as 1% or 1 in 100.".into());
    }
    if test.is_empty() {
        return Err("Only prior is given. Also enter sensitivity and specificity (or false_positive_rate), or a likelihood_ratio.".into());
    }
    if !is_set(i.sensitivity) {
        return Err("sensitivity is missing: the share of people with the condition who test positive, such as 80%.".into());
    }
    if !is_set(i.specificity) && !is_set(i.false_positive_rate) {
        return Err("specificity or false_positive_rate is missing. Specificity is the share of people without the condition who test negative, such as 90%. The false positive rate is 100% minus that.".into());
    }
    screening(i)
}

/// One value, where a bare 1 is refused and other bare numbers are remembered.
fn single(label: &str, text: &str, kind: Kind, notes: &mut Vec<String>, styles: &mut Vec<(String, String, Prob, Style)>) -> Result<Prob, String> {
    let (prob, style) = probability(label, text, kind, notes)?;
    if style == Style::BareOne {
        return Err(parse::bare_one(label, text));
    }
    styles.push((label.into(), text.trim().into(), prob, style));
    Ok(prob)
}

/// 0.5 next to 80% can be a forgotten percent sign.
fn note_mixed(styles: &[(String, String, Prob, Style)], notes: &mut Vec<String>) {
    if styles.iter().any(|s| s.3 == Style::Percent) {
        for (label, text, prob, _) in styles.iter().filter(|s| s.3 == Style::Bare && s.2.p > 0.0) {
            notes.push(format!("{label}: {} has no percent sign and was read as {}. If you meant {text}%, add the sign.", quote(text), input_percent(*prob)));
        }
    }
}

fn note_certain(prior: Prob, notes: &mut Vec<String>) {
    if prior.p == 0.0 || prior.q == 0.0 {
        notes.push(format!("A prior of {} means that you are already certain. No evidence can change it.", input_percent(prior)));
    }
}

fn screening(i: &Input) -> Result<Answer, String> {
    let mut notes = Vec::new();
    let mut styles = Vec::new();
    let prior = single("prior", i.prior, Kind::Prior, &mut notes, &mut styles)?;
    let sens = single("sensitivity", i.sensitivity, Kind::Rate, &mut notes, &mut styles)?;
    let read = |label: &str, text: &str, notes: &mut Vec<String>, styles: &mut Vec<_>| -> Result<Option<Prob>, String> {
        if text.trim().is_empty() { Ok(None) } else { single(label, text, Kind::Rate, notes, styles).map(Some) }
    };
    let spec = read("specificity", i.specificity, &mut notes, &mut styles)?;
    let fpr = read("false_positive_rate", i.false_positive_rate, &mut notes, &mut styles)?;
    // `spec` holds the true negative rate as p and the false positive rate as q.
    let spec = match (spec, fpr) {
        (Some(s), Some(f)) if (s.p + f.p - 1.0).abs() > 1e-6 => {
            return Err(format!("specificity {} and false_positive_rate {} do not fit together. They must add up to 100%. Enter only one of them.", input_percent(s), input_percent(f)));
        }
        (Some(s), _) => s,
        (None, Some(f)) => f.not(),
        (None, None) => return Err("specificity or false_positive_rate is missing.".into()),
    };
    note_mixed(&styles, &mut notes);
    let fpr = spec.not();

    let positive_share = prior.p * sens.p + prior.q * fpr.p;
    let after = |now: Prob, is_positive: bool| if is_positive { normalized(now.p * sens.p, now.q * fpr.p) } else { normalized(now.p * sens.q, now.q * spec.p) };
    let (if_positive, if_negative) = (after(prior, true), after(prior, false));
    let mut answer = Vec::new();
    let mut steps = Vec::new();
    let mut last = None;
    let mut chain = format!("\n\nResults in order\nBefore: {}", result_percent(prior));
    if !i.results.trim().is_empty() {
        let results = parse::results("results", i.results, MAX_STEPS)?;
        let mut now = prior;
        for (n, r) in results.iter().enumerate() {
            let word = if *r { "positive" } else { "negative" };
            now = after(now, *r).ok_or(format!("results: result {} cannot be {word} with these values. A sensitivity, specificity or prior of exactly 0% or 100% makes it impossible.", n + 1))?;
            steps.push(Step { evidence: word.into(), posterior: tidy_float(now.p) });
            chain += &format!("\n{}. {word}: {}", n + 1, result_percent(now));
        }
        let positives = results.iter().filter(|r| **r).count();
        answer.push(format!("After {positives} positive and {} negative: {}{}", results.len() - positives, result_percent(now), one_in(now)));
        last = Some(tidy_float(now.p));
        if results.len() > 1 {
            notes.push("Several results are combined as if they were independent for a person with, and for a person without, the condition. Repeating the same test often repeats the same error, and then the real probability is less extreme.".into());
        }
    }
    for (word, value) in [("positive", if_positive), ("negative", if_negative)] {
        answer.push(match value {
            Some(v) => format!("After {}: {}{}", if last.is_some() { format!("one {word} result") } else { format!("a {word} test") }, result_percent(v), one_in(v)),
            None => format!("After a {word} test: not defined, because no one tests {word} with these values"),
        });
    }
    if sens.p < fpr.p {
        notes.push("A positive result makes the condition less likely with these values: the sensitivity is below the false positive rate. Check that specificity and false positive rate are not swapped.".into());
    } else if sens.p == fpr.p {
        notes.push("The sensitivity equals the false positive rate, so the result says nothing about the condition.".into());
    } else if fpr.p > 0.5 {
        notes.push(format!("A false positive rate of {} is unusually high. Check that specificity and false positive rate are not swapped.", input_percent(fpr)));
    }
    note_certain(prior, &mut notes);

    let (people, has_tiny) = people_for(&[prior.p * sens.p, prior.p * sens.q, prior.q * fpr.p, prior.q * spec.p]);
    if has_tiny {
        notes.push(TINY.into());
    }
    // Split step by step, so that the groups add up.
    let with = (people * prior.p).round();
    let without = people - with;
    let tp = if sens.q == 0.0 { with } else { (people * prior.p * sens.p).round().min(with) };
    let fp = if fpr.q == 0.0 { without } else { (people * prior.q * fpr.p).round().min(without) };
    let tree = format!(
        "{} people\n├─ {} have the condition ({})\n│  ├─ {} test positive ({})\n│  └─ {} test negative ({})\n└─ {} do not ({})\n   ├─ {} test positive ({})\n   └─ {} test negative ({})\n\nOf the {} who test positive, {} have the condition.\nOf the {} who test negative, {} have the condition.{}",
        count(people),
        count(with), input_percent(prior),
        count(tp), input_percent(sens),
        count(with - tp), input_percent(sens.not()),
        count(without), input_percent(prior.not()),
        count(fp), input_percent(fpr),
        count(without - fp), input_percent(spec),
        count(tp + fp), count(tp),
        count(people - tp - fp), count(with - tp),
        if steps.is_empty() { "" } else { &chain },
    );
    let show = |r: Option<f64>| r.map_or("not defined (division by 0)".into(), ratio);
    let (lr_pos, lr_neg) = (quotient(sens.p, fpr.p), quotient(sens.q, spec.p));
    let tree = format!("{tree}\n\nLikelihood ratio of a positive result: {}\nLikelihood ratio of a negative result: {}", show(lr_pos), show(lr_neg));
    Ok(Answer {
        form: "test",
        answer: answer.join("\n"),
        read_as: format!("prior {}, sensitivity {}, specificity {} (false positive rate {})", input_percent(prior), input_percent(sens), input_percent(spec), input_percent(fpr)),
        details: Details::Test {
            prior: tidy_float(prior.p),
            sensitivity: tidy_float(sens.p),
            specificity: tidy_float(spec.p),
            false_positive_rate: tidy_float(fpr.p),
            posterior_if_positive: if_positive.map(|v| tidy_float(v.p)),
            posterior_if_negative: if_negative.map(|v| tidy_float(v.p)),
            probability_of_positive: tidy_float(positive_share),
            likelihood_ratio_positive: lr_pos,
            likelihood_ratio_negative: lr_neg,
            posterior_after_results: last,
            steps,
            natural_frequencies: Frequencies { people, true_positives: tp, false_negatives: with - tp, false_positives: fp, true_negatives: without - fp },
        },
        tree,
        notes,
    })
}

fn odds(i: &Input) -> Result<Answer, String> {
    let mut notes = Vec::new();
    let mut styles = Vec::new();
    let prior = single("prior", i.prior, Kind::Prior, &mut notes, &mut styles)?;
    let ratios = parse::ratios("likelihood_ratio", i.likelihood_ratio, MAX_STEPS, &mut notes)?;
    let show = |v: Prob| match quotient(v.p, v.q) {
        Some(o) if o >= 1.0 || o == 0.0 => format!("odds {}:1", ratio(o)),
        Some(o) => format!("odds 1:{}", ratio(1.0 / o)),
        None => "certain".into(),
    };
    let mut now = prior;
    let mut steps = Vec::new();
    let mut tree = format!("Before: {} = {}", result_percent(prior), show(prior));
    for r in &ratios {
        now = normalized(now.p * r, now.q).ok_or("likelihood_ratio: a ratio of 0 contradicts a prior of 100%. One of them must be less certain.")?;
        steps.push(Step { evidence: ratio(*r), posterior: tidy_float(now.p) });
        tree += &format!("\n└─ × {} → {} = {}", ratio(*r), show(now), result_percent(now));
    }
    if ratios.len() > 1 {
        notes.push("Several likelihood ratios are multiplied as if the pieces of evidence were independent, both when the hypothesis is true and when it is false. If they are related, the real probability is less extreme.".into());
    }
    note_certain(prior, &mut notes);
    let (people, has_tiny) = people_for(&[now.p, now.q]);
    if has_tiny {
        notes.push(TINY.into());
    }
    tree += &format!("\n\nOf {} people with this evidence, {} have the condition.", count(people), count(people * now.p));
    let list: Vec<String> = ratios.iter().map(|r| ratio(*r)).collect();
    Ok(Answer {
        form: "odds",
        answer: format!("Posterior probability: {}{}", result_percent(now), one_in(now)),
        read_as: format!("prior {}, likelihood ratio {}", input_percent(prior), list.join(" × ")),
        details: Details::Odds { prior: tidy_float(prior.p), prior_odds: quotient(prior.p, prior.q), posterior: tidy_float(now.p), posterior_odds: quotient(now.p, now.q), steps },
        tree,
        notes,
    })
}

fn hypotheses(i: &Input) -> Result<Answer, String> {
    let mut notes = Vec::new();
    let mut rows = table::parse(i.hypotheses, &mut notes)?;
    let sum: f64 = rows.iter().map(|r| r.prior.p).sum();
    if sum == 0.0 {
        return Err("All priors are 0. At least one hypothesis must be possible.".into());
    }
    let off = (sum - 1.0).abs();
    if off > SUM_TOLERANCE + 1e-9 && !i.normalize {
        let shown = format::ratio(tidy_float(sum * 100.0));
        return Err(format!(
            "The priors add up to {shown}%, not 100%. {} Or set normalize to true to scale them to 100%.",
            if sum < 1.0 { "Add the missing hypothesis, or correct the priors." } else { "Correct the priors: only one hypothesis can be true." }
        ));
    }
    if off > 1e-9 {
        for r in &mut rows {
            r.prior.p /= sum;
        }
        for n in 0..rows.len() {
            rows[n].prior.q = rows.iter().enumerate().filter(|(m, _)| *m != n).map(|(_, r)| r.prior.p).sum();
        }
        notes.push(format!("The priors added up to {}%. They were divided by that sum, so that they add up to 100%.", format::ratio(tidy_float(sum * 100.0))));
    }
    let weights: Vec<f64> = rows.iter().map(|r| r.prior.p * r.likelihood.p).collect();
    let evidence: f64 = weights.iter().sum();
    if evidence <= 0.0 {
        return Err("The evidence is impossible under every hypothesis with a prior above 0, so there is no posterior. At least one of their likelihoods must be above 0.".into());
    }
    let posterior: Vec<Prob> = (0..rows.len())
        .map(|n| Prob { p: weights[n] / evidence, q: weights.iter().enumerate().filter(|(m, _)| *m != n).map(|(_, w)| w).sum::<f64>() / evidence })
        .collect();
    let best = posterior.iter().map(|v| v.p).fold(0.0, f64::max);
    let most_probable: Vec<String> = rows.iter().zip(&posterior).filter(|(_, v)| v.p >= best * (1.0 - 1e-9)).map(|(r, _)| r.name.clone()).collect();

    let groups: Vec<f64> = rows.iter().zip(&weights).flat_map(|(r, w)| [*w, r.prior.p * r.likelihood.q]).collect();
    let (people, has_tiny) = people_for(&groups);
    if has_tiny {
        notes.push(TINY.into());
    }
    let mut tree = format!("{} cases", count(people));
    let mut total = 0.0;
    for (n, r) in rows.iter().enumerate() {
        let is_last = n + 1 == rows.len();
        let (branch, stem) = if is_last { ("└─", "   ") } else { ("├─", "│  ") };
        let all = (people * r.prior.p).round();
        let with = (people * weights[n]).round().min(all);
        total += with;
        tree += &format!(
            "\n{branch} {} {} ({})\n{stem}├─ {} with the evidence ({})\n{stem}└─ {} without ({})",
            count(all), r.name, input_percent(r.prior), count(with), input_percent(r.likelihood), count(all - with), input_percent(r.likelihood.not())
        );
    }
    tree += &format!("\n\n{} cases have the evidence. Groups are rounded to whole cases.", count(total));
    let mut answer = String::from("Posterior probabilities");
    for (r, v) in rows.iter().zip(&posterior) {
        answer += &format!("\n- {}: {}", r.name, result_percent(*v));
    }
    let evidence_shown = result_percent(Prob { p: evidence, q: (1.0 - evidence).max(0.0) });
    answer += &format!("\nMost probable: {}\nProbability of the evidence: {evidence_shown}", most_probable.join(", "));
    Ok(Answer {
        form: "hypotheses",
        answer,
        read_as: rows.iter().map(|r| format!("{}: prior {}, likelihood {}", r.name, input_percent(r.prior), input_percent(r.likelihood))).collect::<Vec<_>>().join("; "),
        details: Details::Hypotheses {
            most_probable,
            probability_of_evidence: tidy_float(evidence),
            hypotheses: rows.iter().zip(&posterior).map(|(r, v)| Posterior { name: r.name.clone(), prior: tidy_float(r.prior.p), likelihood: tidy_float(r.likelihood.p), posterior: tidy_float(v.p) }).collect(),
        },
        tree,
        notes,
    })
}
