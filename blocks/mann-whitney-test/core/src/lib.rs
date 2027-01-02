//! gizza-ai/mann-whitney-test core: the Mann-Whitney U test (Wilcoxon rank-sum test) for two
//! independent samples.
//!
//! H. B. Mann and D. R. Whitney, "On a Test of Whether one of Two Random Variables is
//! Stochastically Larger than the Other", Annals of Mathematical Statistics 18 (1947), 50-60.
//! The choice between the exact and the asymptotic p-value, and both values, are those of
//! scipy.stats.mannwhitneyu. With ties, the exact p-value is that of wilcox.test in R 4.6, which
//! counts them; SciPy's method='exact' does not.
mod dist;
mod parse;

use gizza_ai_number_text as number_text;
use parse::{Comma, Layout};
use serde::Serialize;

/// Per field.
pub const MAX_CHARS: usize = 200_000;
/// Per sample.
pub const MIN_VALUES: usize = 2;
pub const MAX_VALUES: usize = 5000;
/// SciPy takes the exact distribution if one sample has at most this many values.
pub const SMALL: usize = 8;
/// n1 x n2 for the exact method. Every small sample fits: 8 x 5000.
pub const MAX_EXACT_PAIRS: usize = SMALL * MAX_VALUES;
/// The smaller sample for the exact method; it decides about the memory.
pub const MAX_EXACT_SMALLER: usize = 100;
/// The ranks are shown for at most this many values in total.
pub const MAX_RANKS: usize = 50;
pub const ALPHA: f64 = 0.05;
pub const MIN_ALPHA: f64 = 0.0001;
pub const MAX_ALPHA: f64 = 0.5;

/// All parameters as text. Empty means the default.
#[derive(Default)]
pub struct Input<'a> {
    pub data: &'a str,
    pub data2: &'a str,
    pub alternative: &'a str,
    pub method: &'a str,
    pub continuity: &'a str,
    pub alpha: &'a str,
    pub layout: &'a str,
    pub comma: &'a str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sample {
    pub name: String,
    pub n: usize,
    pub median: f64,
    pub rank_sum: f64,
    pub mean_rank: f64,
    /// Pairs of one value from each sample in which this sample has the larger one; ties count half.
    pub u: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rank {
    pub sample: String,
    pub value: f64,
    pub rank: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Outcome {
    /// The report for people.
    pub text: String,
    /// U of the first sample: SciPy's statistic, and W in R.
    pub u1: f64,
    pub u2: f64,
    /// The smaller one, for tables in textbooks.
    pub u_min: f64,
    pub p_value: f64,
    /// "exact" or "asymptotic"
    pub method: &'static str,
    pub method_detail: String,
    pub alternative: &'static str,
    pub alpha: f64,
    pub significant: bool,
    pub conclusion: String,
    /// Of the normal approximation, also if the p-value is exact. None if all values are equal.
    pub z: Option<f64>,
    pub p_asymptotic: f64,
    pub continuity: bool,
    pub rank_biserial: f64,
    /// Share of pairs in which the first sample has the larger value; ties count half.
    pub probability_larger: f64,
    /// How many values occur more than once, in both samples together.
    pub tied_values: usize,
    pub samples: Vec<Sample>,
    /// How the input was read: lines, columns, groups or two_fields.
    pub layout: &'static str,
    /// Empty for large samples.
    pub ranks: Vec<Rank>,
    pub notes: Vec<String>,
}

fn choice<T: Copy>(name: &str, text: &str, options: &[(&str, T)]) -> Result<T, String> {
    let wanted = text.trim().to_lowercase().replace(['-', '.', ' '], "_");
    if wanted.is_empty() {
        return Ok(options[0].1);
    }
    options.iter().find(|o| o.0 == wanted).map(|o| o.1).ok_or_else(|| {
        let all: Vec<&str> = options.iter().map(|o| o.0).collect();
        format!("{name} must be {}, not \"{}\".", all.join(" or "), parse::short(text.trim()))
    })
}

fn read_alpha(text: &str) -> Result<f64, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(ALPHA);
    }
    let advice = format!("alpha must be a number from {MIN_ALPHA} to {MAX_ALPHA}, such as 0.05 for 5%, not \"{}\".", parse::short(text));
    let value = number_text::read(text).and_then(|n| n.to_f64()).map_err(|_| advice.clone())?;
    if text.contains(',') || !(MIN_ALPHA..=MAX_ALPHA).contains(&value) {
        return Err(advice);
    }
    Ok(value)
}

/// Without the noise of the calculation.
fn clean(value: f64) -> f64 {
    format!("{value:.11e}").parse().unwrap_or(value)
}

/// For people: 4 digits, and an exponent for very small numbers.
fn show_p(p: f64) -> String {
    if p == 0.0 {
        "< 1e-300".into()
    } else if p < 1e-4 {
        format!("= {}", short_exponent(p, 3))
    } else {
        format!("= {}", number_text::plain(p, 4))
    }
}

fn short_exponent(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$e}");
    let (digits, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let digits = if digits.contains('.') { digits.trim_end_matches('0').trim_end_matches('.') } else { digits };
    format!("{digits}e{exponent}")
}

fn show(value: f64) -> String {
    if value != 0.0 && !(1e-6..1e15).contains(&value.abs()) {
        short_exponent(value, 11)
    } else {
        number_text::plain(value, 12)
    }
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let half = sorted.len() / 2;
    if sorted.len() % 2 == 1 { sorted[half] } else { clean(sorted[half - 1] / 2.0 + sorted[half] / 2.0) }
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Both,
    Less,
    Greater,
}

/// Names that say that the same subjects were measured twice.
fn sounds_paired(names: &[String; 2]) -> bool {
    let starts = |name: &String, list: &[&str]| list.iter().any(|w| name.to_lowercase().starts_with(w));
    let first = ["before", "pre", "baseline", "vorher", "avant", "antes"];
    let then = ["after", "post", "follow", "nachher", "après", "apres", "después", "despues"];
    starts(&names[0], &first) && starts(&names[1], &then) || starts(&names[1], &first) && starts(&names[0], &then)
}

pub fn test(input: &Input) -> Result<Outcome, String> {
    let side = choice("alternative", input.alternative, &[("two_sided", Side::Both), ("less", Side::Less), ("greater", Side::Greater)])?;
    let wanted = choice("method", input.method, &[("auto", None), ("exact", Some(true)), ("asymptotic", Some(false))])?;
    let continuity = choice("continuity", input.continuity, &[("true", true), ("false", false)])?;
    let layout = choice("layout", input.layout, &[("auto", Layout::Auto), ("lines", Layout::Lines), ("columns", Layout::Columns), ("groups", Layout::Groups)])?;
    let comma = choice("comma", input.comma, &[("auto", Comma::Auto), ("decimal", Comma::Decimal), ("separator", Comma::Separator)])?;
    let alpha = read_alpha(input.alpha)?;
    let parse::Samples { names, values, layout, mut notes } = parse::samples(input.data, input.data2, layout, comma)?;

    // All values from low to high, with the doubled average rank of each.
    let n1 = values[0].len();
    let n2 = values[1].len();
    let n = n1 + n2;
    let all: Vec<f64> = values.concat();
    let mut order: Vec<usize> = (0..n).collect();
    // `partial_cmp` counts 0 and -0 as equal; the reader never gives NaN.
    order.sort_by(|a, b| all[*a].partial_cmp(&all[*b]).unwrap_or(std::cmp::Ordering::Equal));
    let mut sorted_ranks: Vec<usize> = Vec::with_capacity(n);
    let (mut tie_term, mut tied_values) = (0.0, 0);
    for tied in order.chunk_by(|a, b| all[*a] == all[*b]) {
        let start = sorted_ranks.len();
        sorted_ranks.extend(std::iter::repeat_n(2 * start + tied.len() + 1, tied.len()));
        let t = tied.len() as f64;
        tie_term += t * t * t - t;
        tied_values += if tied.len() > 1 { tied.len() } else { 0 };
    }
    let mut ranks = vec![0; n];
    for (i, r) in order.iter().zip(&sorted_ranks) {
        ranks[*i] = *r;
    }
    if let Some(w) = order.windows(2).map(|w| (all[w[0]], all[w[1]])).find(|(a, b)| a != b && b - a <= 1e-12 * a.abs().max(b.abs())) {
        notes.push(format!("{} and {} are counted as different values. If the difference is only rounding, round the data, so that they are ties.", w.0, w.1));
    }

    let doubled_sum: usize = ranks[..n1].iter().sum();
    let pairs = (n1 * n2) as f64;
    let u1 = (doubled_sum - n1 * (n1 + 1)) as f64 / 2.0;
    let u2 = pairs - u1;

    // The normal approximation
    let all_equal = tied_values == n && all.iter().all(|v| *v == all[0]);
    let (nf, distance) = (n as f64, u1 - pairs / 2.0);
    let sd = (pairs / 12.0 * (nf + 1.0 - tie_term / (nf * (nf - 1.0)))).sqrt();
    let correction = match (continuity, side) {
        (false, _) => 0.0,
        (true, Side::Both) => if distance == 0.0 { 0.0 } else { 0.5 * distance.signum() },
        (true, Side::Greater) => 0.5,
        (true, Side::Less) => -0.5,
    };
    let z = if all_equal { None } else { Some((distance - correction) / sd) };
    let p_asymptotic = z.map_or(1.0, |z| match side {
        Side::Both => (2.0 * dist::upper_tail(z.abs())).min(1.0),
        Side::Greater => dist::upper_tail(z),
        Side::Less => dist::upper_tail(-z),
    });

    let exact = wanted.unwrap_or(n1.min(n2) <= SMALL && tied_values == 0);
    let possible = n1 * n2 <= MAX_EXACT_PAIRS && n1.min(n2) <= MAX_EXACT_SMALLER;
    if exact && !possible {
        return Err(format!(
            "method = exact needs a sample with at most {MAX_EXACT_SMALLER} values and n1 x n2 of at most {MAX_EXACT_PAIRS}; here it is {n1} x {n2} = {}. Set method to asymptotic or auto; for samples this large the normal approximation is good.",
            n1 * n2
        ));
    }
    let p_value = if exact {
        let (low, high) = dist::exact(&sorted_ranks, n1, doubled_sum);
        match side {
            Side::Both => (2.0 * low.min(high)).min(1.0),
            Side::Greater => high,
            Side::Less => low,
        }
    } else {
        p_asymptotic
    };
    let (p_value, p_asymptotic) = (clean(p_value), clean(p_asymptotic));
    let significant = p_value <= alpha;

    let corrected = match (tied_values > 0, continuity) {
        (true, true) => "with tie correction and a continuity correction of 0.5",
        (true, false) => "with tie correction, without continuity correction",
        (false, true) => "with a continuity correction of 0.5",
        (false, false) => "without continuity correction",
    };
    let method_detail = match (exact, tied_values > 0) {
        (true, false) => "exact distribution of U".to_string(),
        (true, true) => "exact distribution of U, with the ties counted (permutation test)".to_string(),
        (false, _) => format!("normal approximation, {corrected}"),
    };

    if all_equal {
        notes.push("All values are equal, so the samples cannot be told apart: p = 1, and there is no z.".into());
    } else if !exact && tied_values > 0 && n1.min(n2) <= SMALL {
        notes.push("With ties and a sample this small the normal approximation is rough. Set method to exact for an exact p-value that counts the ties, as R 4.6 gives it.".into());
    }
    if exact && tied_values == 0 {
        let smallest = (if side == Side::Both { 2.0 } else { 1.0 }) / dist::choices(n, n1);
        if smallest > alpha {
            notes.push(format!(
                "With {n1} and {n2} values the smallest possible p-value is {}, so this test can never be significant at alpha = {}. Collect more data.",
                show_p(smallest).trim_start_matches("= "),
                show(alpha)
            ));
        }
    }
    if sounds_paired(&names) {
        notes.insert(0, format!(
            "{} and {} sound like two measurements of the same subjects. Such paired data need the Wilcoxon signed-rank test (scipy.stats.wilcoxon, or wilcox.test with paired = TRUE in R), not this one. This result only holds if the samples are different subjects.",
            names[0], names[1]
        ));
    }

    let (a, b) = (&names[0], &names[1]);
    let at = format!("at alpha = {}", show(alpha));
    let conclusion = match (significant, side) {
        (true, Side::Both) if u1 == u2 => format!("Significant {at}."),
        (true, Side::Both) => format!("Significant {at}: {a} tends to have {} values than {b}.", if u1 > u2 { "larger" } else { "smaller" }),
        (true, Side::Greater) => format!("Significant {at}: {a} tends to have larger values than {b}."),
        (true, Side::Less) => format!("Significant {at}: {a} tends to have smaller values than {b}."),
        (false, Side::Both) => format!("Not significant {at}: no clear difference between {a} and {b} was found. This does not show that they are the same."),
        (false, Side::Greater) => format!("Not significant {at}: no clear sign that {a} tends to have larger values than {b}."),
        (false, Side::Less) => format!("Not significant {at}: no clear sign that {a} tends to have smaller values than {b}."),
    };

    let sample = |i: usize, doubled: usize, u: f64| Sample {
        name: names[i].clone(),
        n: values[i].len(),
        median: median(&values[i]),
        rank_sum: doubled as f64 / 2.0,
        mean_rank: clean(doubled as f64 / 2.0 / values[i].len() as f64),
        u,
    };
    let samples = vec![sample(0, doubled_sum, u1), sample(1, n * (n + 1) - doubled_sum, u2)];
    let listed = if n <= MAX_RANKS {
        (0..n).map(|i| Rank { sample: names[usize::from(i >= n1)].clone(), value: all[i], rank: ranks[i] as f64 / 2.0 }).collect()
    } else {
        Vec::new()
    };
    let mut outcome = Outcome {
        text: String::new(),
        u1,
        u2,
        u_min: u1.min(u2),
        p_value,
        method: if exact { "exact" } else { "asymptotic" },
        method_detail,
        alternative: match side {
            Side::Both => "two_sided",
            Side::Less => "less",
            Side::Greater => "greater",
        },
        alpha,
        significant,
        conclusion,
        z: z.map(clean),
        p_asymptotic,
        continuity,
        rank_biserial: clean((u1 - u2) / pairs),
        probability_larger: clean(u1 / pairs),
        tied_values,
        samples,
        layout,
        ranks: listed,
        notes,
    };
    outcome.text = outcome.report(corrected);
    Ok(outcome)
}

impl Outcome {
    fn report(&self, corrected: &str) -> String {
        let (a, b) = (&self.samples[0], &self.samples[1]);
        let sides = match self.alternative {
            "less" => format!("one-sided: {} smaller", a.name),
            "greater" => format!("one-sided: {} larger", a.name),
            _ => "two-sided".into(),
        };
        let mut out = format!("U = {}, p {} ({sides}; {})\n{}\n", show(self.u1), show_p(self.p_value), self.method_detail, self.conclusion);

        out += "\nU statistic\n";
        for (s, role) in [(a, "first sample: SciPy's statistic, W in R"), (b, "second sample")] {
            out += &format!("U = {} for {} ({role})\n", show(s.u), s.name);
        }
        out += &format!("Smaller U, for tables in textbooks: {}\n", show(self.u_min));

        out += "\nSamples\n";
        for s in [a, b] {
            out += &format!("{}: n = {}, median {}, rank sum {}, mean rank {}\n", s.name, s.n, show(s.median), show(s.rank_sum), number_text::plain(s.mean_rank, 6));
        }

        out += "\nEffect size\n";
        out += &format!("Rank-biserial correlation r = {} (from -1 to 1; above 0 if {} tends to be larger)\n", number_text::plain(self.rank_biserial, 4), a.name);
        out += &format!(
            "{} has the larger value in {} of {} pairs ({}%){}\n",
            a.name,
            show(self.u1),
            a.n * b.n,
            number_text::plain(self.probability_larger * 100.0, 4),
            if self.tied_values > 0 { ", ties between the samples counted as half" } else { "" }
        );

        out += "\nNormal approximation\n";
        out += &match self.z {
            Some(z) => format!("z = {}, p {}, {corrected}\n", number_text::plain(z, 4), show_p(self.p_asymptotic)),
            None => "None, because all values are equal.\n".into(),
        };

        if !self.ranks.is_empty() {
            out += "\nRanks, from the lowest value (rank 1); ties get their average rank\n";
            for (s, ranks) in [(a, &self.ranks[..a.n]), (b, &self.ranks[a.n..])] {
                let list: Vec<String> = ranks.iter().map(|r| format!("{} ({})", show(r.value), show(r.rank))).collect();
                out += &format!("{}: {}\n", s.name, list.join(", "));
            }
        }
        if !self.notes.is_empty() {
            out += "\nNotes\n";
            for note in &self.notes {
                out += &format!("{note}\n");
            }
        }
        out.truncate(out.trim_end().len());
        out
    }
}

#[cfg(test)]
mod tests;
