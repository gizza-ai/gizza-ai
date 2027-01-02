//! Kolmogorov-Smirnov test for two samples, or for one sample against a normal, uniform or
//! exponential distribution, and the Lilliefors test for a normal distribution.
//!
//! p-values are exact by default, like SciPy's for up to 10,000 values. `D` of two samples is
//! a whole number of steps of 1/(m n), so nothing there depends on rounding.

mod dist;
mod parse;
#[cfg(test)]
mod tests;

use dist::Side;
use parse::{list, parameter, short, Comma};
use serde::Serialize;

pub const MAX_VALUES: usize = 10_000;
pub const MAX_CHARS: usize = 200_000;
pub const MIN_ALPHA: f64 = 0.0001;
pub const MAX_ALPHA: f64 = 0.5;
pub const ALPHA: f64 = 0.05;
/// Largest number that is accepted.
const MAX_ABS: f64 = 1e100;

/// Everything as text; empty means not given.
#[derive(Default)]
pub struct Input<'a> {
    pub data: &'a str,
    /// estimated_normal, sample, normal, uniform or exponential.
    pub compare_to: &'a str,
    pub data2: &'a str,
    pub mean: &'a str,
    pub sd: &'a str,
    pub min: &'a str,
    pub max: &'a str,
    pub rate: &'a str,
    /// two_sided, data_smaller or data_larger.
    pub alternative: &'a str,
    /// exact or asymptotic.
    pub method: &'a str,
    pub alpha: &'a str,
    /// auto, separator, thousands or decimal.
    pub comma: &'a str,
}

#[derive(Serialize, Debug)]
pub struct Stats {
    pub n: usize,
    pub min: f64,
    pub median: f64,
    pub max: f64,
    pub mean: f64,
    /// With n - 1.
    pub sd: f64,
}

/// Where the two curves are D apart.
#[derive(Serialize, Debug)]
pub struct Location {
    pub x: f64,
    /// True if it is the limit just below x, before the step of the data at x.
    pub just_below: bool,
    /// Share of the data at or below this place.
    pub data_cdf: f64,
    /// The same for sample 2 or the distribution.
    pub other_cdf: f64,
}

#[derive(Serialize, Debug)]
pub struct Outcome {
    pub text: String,
    /// two-sample, one-sample or lilliefors.
    pub test: &'static str,
    /// Hypothesis that the test tries to reject.
    pub null_hypothesis: String,
    pub alternative: String,
    pub d: f64,
    /// null if a one-sided D is 0.
    pub d_location: Option<Location>,
    pub p_value: f64,
    /// exact, asymptotic or approximate.
    pub method: &'static str,
    pub method_detail: String,
    /// Exact p-value of two samples that takes ties into account; only if there are ties.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p_value_with_ties: Option<f64>,
    pub alpha: f64,
    pub significant: bool,
    pub data: Stats,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data2: Option<Stats>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distribution: Option<String>,
    pub reading: String,
    pub notes: Vec<String>,
}

/// At most `digits` significant digits, without trailing zeros.
fn show(x: f64, digits: usize) -> String {
    if x == 0.0 {
        return "0".into();
    }
    let scientific = format!("{:.*e}", digits - 1, x);
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let trim = |s: &str| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s.to_string() };
    if (-4..15).contains(&exponent) {
        let rounded: f64 = scientific.parse().unwrap_or(x);
        return trim(&format!("{rounded:.*}", (digits as i32 - 1 - exponent).max(0) as usize));
    }
    format!("{}e{exponent}", trim(mantissa))
}

/// Without the noise of floating point in the last digits.
fn tidy(x: f64) -> f64 {
    format!("{x:.11e}").parse().unwrap_or(x)
}

fn show_p(p: f64) -> String {
    if p < 1e-300 {
        "p < 1e-300".into()
    } else {
        format!("p = {}", show(p, 4))
    }
}

fn percent(share: f64) -> String {
    format!("{}%", show(share * 100.0, 4))
}

fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn stats(sorted: &[f64]) -> Stats {
    let n = sorted.len();
    let size = n as f64;
    let rough = sorted.iter().sum::<f64>() / size;
    let mean = rough + sorted.iter().map(|x| x - rough).sum::<f64>() / size;
    let sd = (sorted.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (size - 1.0).max(1.0)).sqrt();
    let median = if n % 2 == 1 { sorted[n / 2] } else { sorted[n / 2 - 1] / 2.0 + sorted[n / 2] / 2.0 };
    // A constant list must have its own value as the mean, and no spread.
    let (mean, sd) = if sorted[0] == sorted[n - 1] { (sorted[0], 0.0) } else { (mean, sd) };
    Stats { n, min: sorted[0], median: tidy(median), max: sorted[n - 1], mean, sd }
}

fn choose<T: Copy>(name: &str, value: &str, options: &[(&str, T)]) -> Result<T, String> {
    let value = value.trim();
    let wanted = if value.is_empty() { options[0].0 } else { value };
    options.iter().find(|(key, _)| *key == wanted).map(|(_, v)| *v).ok_or_else(|| {
        let keys: Vec<&str> = options.iter().map(|(key, _)| *key).collect();
        format!("{name} must be one of {}, not \"{}\".", keys.join(", "), short(value))
    })
}

#[derive(Clone, Copy)]
enum Dist {
    Normal { mean: f64, sd: f64 },
    Uniform { min: f64, max: f64 },
    Exponential { rate: f64 },
}

impl Dist {
    fn cdf(self, x: f64) -> f64 {
        match self {
            Dist::Normal { mean, sd } => 0.5 * libm::erfc((mean - x) / sd / std::f64::consts::SQRT_2),
            Dist::Uniform { min, max } => ((x - min) / (max - min)).clamp(0.0, 1.0),
            Dist::Exponential { rate } => -(-x.max(0.0) * rate).exp_m1(),
        }
    }

    fn text(self) -> String {
        match self {
            Dist::Normal { mean, sd } => format!("normal distribution with mean {} and standard deviation {}", show(mean, 6), show(sd, 6)),
            Dist::Uniform { min, max } => format!("uniform distribution from {} to {}", show(min, 6), show(max, 6)),
            Dist::Exponential { rate } => format!("exponential distribution with rate {} (mean {})", show(rate, 6), show(1.0 / rate, 6)),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Target {
    Sample,
    /// Mean and sd come from the data: the Lilliefors test.
    EstimatedNormal,
    Normal,
    Uniform,
    Exponential,
}

/// Reads the parameters of the distribution. Those that it does not use get a note.
fn distribution(input: &Input, target: Target, own: &Stats, notes: &mut Vec<String>) -> Result<Dist, String> {
    let given = [("mean", input.mean), ("sd", input.sd), ("min", input.min), ("max", input.max), ("rate", input.rate)];
    let used: &[&str] = match target {
        Target::Normal | Target::EstimatedNormal => &["mean", "sd"],
        Target::Uniform => &["min", "max"],
        Target::Exponential => &["rate", "mean"],
        Target::Sample => &[],
    };
    unused(&given.iter().copied().filter(|(name, _)| !used.contains(name)).collect::<Vec<_>>(), notes);
    let get = |wanted: &str| given.iter().find(|(name, _)| *name == wanted).map_or(Ok(None), |(name, text)| parameter(name, text));
    match target {
        Target::Uniform => {
            let (Some(min), Some(max)) = (get("min")?, get("max")?) else {
                return Err("For a uniform distribution, enter both min and max.".into());
            };
            if min >= max {
                return Err("min must be smaller than max.".into());
            }
            Ok(Dist::Uniform { min, max })
        }
        Target::Exponential => {
            let rate = match (get("rate")?, get("mean")?) {
                (Some(rate), None) if rate > 0.0 => rate,
                (None, Some(mean)) if mean > 0.0 => 1.0 / mean,
                (Some(_), Some(_)) => return Err("For an exponential distribution, enter rate or mean, not both: mean = 1 / rate.".into()),
                (None, None) => return Err("For an exponential distribution, enter rate (events per unit) or mean, where mean = 1 / rate.".into()),
                _ => return Err("rate or mean of an exponential distribution must be greater than 0.".into()),
            };
            Ok(Dist::Exponential { rate })
        }
        _ => {
            let (mean, sd) = (get("mean")?, get("sd")?);
            if target == Target::EstimatedNormal {
                if mean.is_some() || sd.is_some() {
                    return Err("With compare_to = estimated_normal, mean and sd come from the data. Leave both empty, or set compare_to to normal to use yours.".into());
                }
                if own.n < 5 {
                    return Err("With compare_to = estimated_normal, the data needs at least 5 numbers.".into());
                }
                if own.sd == 0.0 {
                    return Err("All numbers are the same, so a normal distribution cannot be estimated from them.".into());
                }
                return Ok(Dist::Normal { mean: own.mean, sd: own.sd });
            }
            let (Some(mean), Some(sd)) = (mean, sd) else {
                return Err("For a normal distribution, enter both mean and sd (for a standard normal distribution 0 and 1). If you do not know them, set compare_to to estimated_normal: it takes them from the data and corrects the p-value (Lilliefors test).".into());
            };
            if sd <= 0.0 {
                return Err("sd must be greater than 0.".into());
            }
            Ok(Dist::Normal { mean, sd })
        }
    }
}

fn unused(params: &[(&str, &str)], notes: &mut Vec<String>) {
    let names: Vec<&str> = params.iter().filter(|(_, text)| !text.trim().is_empty()).map(|(name, _)| *name).collect();
    if !names.is_empty() {
        notes.push(format!("Not used for this test: {}.", names.join(", ")));
    }
}

/// The parameter looks like it was calculated from the data.
fn same(text: &str, own: f64, scale: f64) -> bool {
    let Ok(Some(value)) = parameter("", text) else { return false };
    let decimals = text.trim().split_once('.').map_or(0, |(_, part)| part.len());
    let rounded = (1..=15).contains(&decimals) && !text.contains(['e', 'E']) && format!("{own:.decimals$}").parse() == Ok(value);
    rounded || (value - own).abs() <= 0.002 * scale
}

struct TwoSample {
    /// D times m n.
    steps: i64,
    location: Option<Location>,
    /// After how many pooled values the curves can be compared; None without ties.
    ends: Option<Vec<bool>>,
    /// Values that are in the data more than once, or in both samples.
    tied: usize,
}

fn compare_samples(a: &[f64], b: &[f64], side: Side) -> TwoSample {
    let (m, n) = (a.len(), b.len());
    let (mut i, mut j) = (0, 0);
    // The largest difference in each direction, and the first place where it is reached.
    let mut above = (0i64, 0.0, 0, 0);
    let mut below = (0i64, 0.0, 0, 0);
    let mut ends = vec![false; m + n + 1];
    let mut tied = 0;
    while i < m || j < n {
        let x = match (a.get(i), b.get(j)) {
            (Some(&x), Some(&y)) => x.min(y),
            (Some(&x), None) => x,
            (_, y) => *y.unwrap_or(&0.0),
        };
        let before = i + j;
        i += a[i..].iter().take_while(|&&v| v == x).count();
        j += b[j..].iter().take_while(|&&v| v == x).count();
        tied += usize::from(i + j - before > 1);
        ends[i + j] = true;
        let diff = i as i64 * n as i64 - j as i64 * m as i64;
        if diff > above.0 {
            above = (diff, x, i, j);
        }
        if -diff > below.0 {
            below = (-diff, x, i, j);
        }
    }
    let (steps, x, i, j) = match side {
        Side::Above => above,
        Side::Below => below,
        Side::Both if below.0 > above.0 => below,
        Side::Both => above,
    };
    let location = (steps > 0).then(|| Location { x, just_below: false, data_cdf: i as f64 / m as f64, other_cdf: j as f64 / n as f64 });
    TwoSample { steps, location, ends: (tied > 0).then_some(ends), tied }
}

/// D and the first place where it is reached.
fn compare_to_curve(sorted: &[f64], dist: Dist, side: Side) -> (f64, Option<Location>) {
    let n = sorted.len() as f64;
    let mut above = (0.0, None);
    let mut below = (0.0, None);
    for (i, &x) in sorted.iter().enumerate() {
        let (low, high, curve) = (i as f64 / n, (i + 1) as f64 / n, dist.cdf(x));
        if high - curve > above.0 {
            above = (high - curve, Some(Location { x, just_below: false, data_cdf: high, other_cdf: curve }));
        }
        if curve - low > below.0 {
            below = (curve - low, Some(Location { x, just_below: true, data_cdf: low, other_cdf: curve }));
        }
    }
    match side {
        Side::Above => above,
        Side::Below => below,
        Side::Both if above.0 > below.0 => above,
        Side::Both => below,
    }
}

pub fn test(input: &Input) -> Result<Outcome, String> {
    if input.compare_to.trim().is_empty() {
        return Err("compare_to is missing. Set it to sample (with data2), estimated_normal (is the data normal?), normal (with mean and sd), uniform (with min and max) or exponential (with rate).".into());
    }
    let target = choose("compare_to", input.compare_to, &[("sample", Target::Sample), ("estimated_normal", Target::EstimatedNormal), ("normal", Target::Normal), ("uniform", Target::Uniform), ("exponential", Target::Exponential)])?;
    let side = match input.alternative.trim() {
        word @ ("greater" | "less" | "left" | "right" | "one_sided" | "one-sided" | "smaller" | "larger") => {
            return Err(format!("alternative \"{word}\" is not clear: it can be about the values or about the cumulative curve. Use data_smaller if the data should have smaller values (SciPy and R call this greater) or data_larger if it should have larger values (SciPy and R call this less)."))
        }
        word => choose("alternative", if word == "two-sided" { "two_sided" } else { word }, &[("two_sided", Side::Both), ("data_smaller", Side::Above), ("data_larger", Side::Below)])?,
    };
    let exact = choose("method", input.method, &[("exact", true), ("asymptotic", false)])?;
    let comma = choose("comma", input.comma, &[("auto", Comma::Auto), ("separator", Comma::Separator), ("thousands", Comma::Thousands), ("decimal", Comma::Decimal)])?;
    let alpha = parameter("alpha", input.alpha)?.unwrap_or(ALPHA);
    if !(MIN_ALPHA..=MAX_ALPHA).contains(&alpha) {
        return Err(format!("alpha must be from {MIN_ALPHA} to {MAX_ALPHA}, such as 0.05 for 5%."));
    }

    if input.data.trim().is_empty() {
        return Err("data is empty. Enter the numbers of the sample, such as 4.1, 5.3, 6.0.".into());
    }
    let first = list(if target == Target::Sample { "Sample 1" } else { "Data" }, input.data, comma)?;
    let mut notes = first.notes;
    let mut a = first.values;
    if a.len() < 2 {
        return Err("The data has only one number. A test needs at least 2, and is of little use with fewer than about 5.".into());
    }
    a.sort_by(f64::total_cmp);
    let own = stats(&a);

    if target == Target::Sample {
        if input.data2.trim().is_empty() {
            return Err("data2 is empty. Enter the second sample there (if it is a second column in data, move it), or set compare_to to estimated_normal, normal, uniform or exponential to test one sample against a distribution.".into());
        }
        let second = list("Sample 2", input.data2, comma)?;
        notes.extend(second.notes);
        unused(&[("mean", input.mean), ("sd", input.sd), ("min", input.min), ("max", input.max), ("rate", input.rate)], &mut notes);
        let reading = if first.reading == second.reading { format!("In both samples, {}.", first.reading) } else { format!("In sample 1, {}; in sample 2, {}.", first.reading, second.reading) };
        let mut b = second.values;
        if b.len() < 2 {
            return Err("Sample 2 has only one number. Each sample needs at least 2. To test against a distribution, set compare_to.".into());
        }
        b.sort_by(f64::total_cmp);
        return Ok(two_samples(&a, &b, own, side, exact, alpha, reading, notes));
    }
    unused(&[("data2", input.data2)], &mut notes);
    let dist = distribution(input, target, &own, &mut notes)?;
    let estimated = target == Target::EstimatedNormal;
    if estimated && side != Side::Both {
        return Err("With compare_to = estimated_normal, only the two-sided test is possible. Set alternative to two_sided.".into());
    }
    let reading = format!("In the data, {}.", first.reading);
    Ok(one_sample(input, estimated, &a, own, dist, side, exact, alpha, reading, notes))
}

#[allow(clippy::too_many_arguments)]
fn two_samples(a: &[f64], b: &[f64], own: Stats, side: Side, exact: bool, alpha: f64, reading: String, mut notes: Vec<String>) -> Outcome {
    let (m, n) = (a.len(), b.len());
    let found = compare_samples(a, b, side);
    let d = found.steps as f64 / (m as f64 * n as f64);
    let mut p_value_with_ties = None;
    let (p, method, method_detail) = if exact {
        let p = dist::two_sample(m, n, found.steps, side, None);
        if let Some(ends) = &found.ends {
            let tied = dist::two_sample(m, n, found.steps, side, Some(ends));
            notes.push(format!(
                "Ties: {} more than once in the two samples together. The exact method assumes that no value repeats, so its p-value is only an upper limit here. Counted with these ties, as R's ks.test does, {}{}.",
                count(found.tied, "value occurs", "values occur"),
                show_p(tied),
                if is_significant(tied, alpha) != is_significant(p, alpha) { format!(", which is significant at alpha = {}", show(alpha, 6)) } else { String::new() },
            ));
            p_value_with_ties = Some(tidy(tied));
        }
        (p, "exact", "Exact: all orders of the pooled values are counted, as in SciPy's ks_2samp.".to_string())
    } else {
        if found.ends.is_some() {
            notes.push(format!("Ties: {} more than once in the two samples together. The test assumes that no value repeats, so the p-value is only approximate, normally too large.", count(found.tied, "value occurs", "values occur")));
        }
        let size = m as f64 * n as f64 / (m + n) as f64;
        let limit = if side == Side::Both { dist::limit_two_sided(size.sqrt() * d) } else { dist::limit_one_sided(size.sqrt() * d) };
        let formula = if side == Side::Both { "the one-sample distribution at the effective size m n / (m + n)" } else { "Hodges' formula" };
        (if found.steps == 0 { 1.0 } else { dist::two_sample_large(m, n, d, side) }, "asymptotic", format!("Asymptotic (for large samples), as in SciPy's ks_2samp: {formula}. The simpler limit that R and many textbooks use gives {}.", show_p(limit)))
    };
    let smallest = dist::smallest_two_sample(m, n, side);
    if exact && !is_significant(smallest, alpha) {
        notes.push(format!("With samples of {m} and {n}, the smallest possible p-value without ties is {}, so the result can never be significant at alpha = {}. You need more data.", show(smallest, 4), show(alpha, 6)));
    }
    if m.min(n) < 5 {
        notes.push("With fewer than 5 values in a sample, the test misses all but very large differences.".into());
    }
    let alternative = match side {
        Side::Both => "The two samples come from different distributions.",
        Side::Above => "Sample 1 tends to have smaller values than sample 2: its cumulative curve is above that of sample 2 somewhere. SciPy and R call this \"greater\".",
        Side::Below => "Sample 1 tends to have larger values than sample 2: its cumulative curve is below that of sample 2 somewhere. SciPy and R call this \"less\".",
    };
    let significant = is_significant(p, alpha);
    let finding = match (significant, side) {
        (true, Side::Both) => "the two samples seem to come from different distributions",
        (true, Side::Above) => "sample 1 seems to have smaller values than sample 2",
        (true, Side::Below) => "sample 1 seems to have larger values than sample 2",
        (false, Side::Both) => "the data does not show that the distributions differ. That does not prove that they are the same",
        (false, Side::Above) => "the data does not show that sample 1 has smaller values than sample 2",
        (false, Side::Below) => "the data does not show that sample 1 has larger values than sample 2",
    };
    Outcome {
        text: headline(d, p, alpha, finding),
        test: "two-sample",
        null_hypothesis: "Both samples come from the same distribution.".into(),
        alternative: alternative.into(),
        d: tidy(d),
        d_location: found.location.map(tidy_location),
        p_value: tidy(p),
        method,
        method_detail,
        p_value_with_ties,
        alpha,
        significant,
        data: tidy_stats(own),
        data2: Some(tidy_stats(stats(b))),
        distribution: None,
        reading,
        notes,
    }
}

#[allow(clippy::too_many_arguments)]
fn one_sample(input: &Input, estimated: bool, a: &[f64], own: Stats, dist: Dist, side: Side, exact: bool, alpha: f64, reading: String, mut notes: Vec<String>) -> Outcome {
    let n = a.len();
    let (d, location) = compare_to_curve(a, dist, side);
    let root = (n as f64).sqrt();
    let (p, test, method, method_detail) = if estimated {
        if !exact {
            notes.push("Not used for this test: method. The Lilliefors test has its own formula.".into());
        }
        let plain = dist::two_sided(n, d);
        notes.push(format!("Mean and sd were estimated from the same data, so this is the Lilliefors test. The plain Kolmogorov-Smirnov test would give {}, which is too large in this case.", show_p(plain)));
        (dist::lilliefors(n, d), "lilliefors", "approximate", "Approximate: the formulas of Dallal and Wilkinson and of Stephens for the Lilliefors test, as in lillie.test of R's nortest package.".to_string())
    } else if exact {
        let p = if side == Side::Both { dist::two_sided(n, d) } else { dist::one_sided(n, d) };
        (p, "one-sample", "exact", format!("Exact distribution of D for n = {n}, as in SciPy's kstest."))
    } else if side == Side::Both {
        (dist::limit_two_sided(root * d), "one-sample", "asymptotic", "Asymptotic: Kolmogorov's limit for large samples, as in SciPy's kstest with method asymp and in R.".into())
    } else {
        (dist::limit_one_sided(root * d), "one-sample", "asymptotic", "Asymptotic: the limit exp(-2 n D^2) for large samples, as in R. SciPy always uses the exact distribution for one-sided tests.".into())
    };

    if !estimated {
        let (from_data, known, subject) = match dist {
            Dist::Normal { .. } => (same(input.mean, own.mean, own.sd) && (same(input.sd, own.sd, own.sd) || same(input.sd, own.sd * ((n - 1) as f64 / n as f64).sqrt(), own.sd)), "mean and sd", "Mean and sd are"),
            Dist::Uniform { min, max } => (min == own.min || max == own.max, "min and max", "Min or max is"),
            Dist::Exponential { rate } => {
                let text = if input.rate.trim().is_empty() { same(input.mean, own.mean, own.mean) } else { same(input.rate, 1.0 / own.mean, 1.0 / own.mean) };
                (own.mean > 0.0 && (text || (rate * own.mean - 1.0).abs() < 0.002), "the rate or mean", "The rate or mean is")
            }
        };
        if from_data {
            let fix = match dist {
                Dist::Normal { .. } if n >= 5 && side == Side::Both && own.sd > 0.0 => {
                    let (d, _) = compare_to_curve(a, Dist::Normal { mean: own.mean, sd: own.sd }, side);
                    format!(" In that case set compare_to to estimated_normal (Lilliefors test): {}.", show_p(dist::lilliefors(n, d)))
                }
                _ => String::new(),
            };
            notes.push(format!("{subject} the same as in this data, or very close to it. If you calculated that from it, this p-value is too large and a real difference can be missed.{fix}"));
        } else {
            notes.push(format!("The p-value is only right if you knew {known} without this data. If they were calculated from it, the p-value is too large."));
        }
    }
    let repeated = a.chunk_by(|x, y| x == y).filter(|group| group.len() > 1).count();
    if repeated > 0 {
        notes.push(format!("Ties: {} more than once in the data. In a continuous distribution that does not happen, so the numbers were probably rounded, and the p-value is only approximate.", count(repeated, "value occurs", "values occur")));
    }
    let outside = match dist {
        Dist::Normal { .. } => 0,
        Dist::Uniform { min, max } => a.iter().filter(|&&x| x < min || x > max).count(),
        Dist::Exponential { .. } => a.iter().filter(|&&x| x < 0.0).count(),
    };
    if outside > 0 {
        notes.push(format!("{} impossible in this distribution: {}.", count(outside, "value is", "values are"), if matches!(dist, Dist::Exponential { .. }) { "below 0" } else { "outside min to max" }));
    }
    if n < 5 {
        notes.push("With fewer than 5 values, the test misses all but very large differences.".into());
    }

    let name = dist.text();
    let alternative = match side {
        Side::Both => "The data comes from a different distribution.".to_string(),
        Side::Above => "The data tends to have smaller values than the distribution: its cumulative curve is above that of the distribution somewhere. SciPy and R call this \"greater\".".into(),
        Side::Below => "The data tends to have larger values than the distribution: its cumulative curve is below that of the distribution somewhere. SciPy and R call this \"less\".".into(),
    };
    let null_hypothesis = if estimated { "The data comes from a normal distribution, with any mean and standard deviation.".into() } else { format!("The data comes from the {name}.") };
    let significant = is_significant(p, alpha);
    let finding = match (significant, side) {
        (true, Side::Both) if estimated => "the data does not seem to come from a normal distribution".to_string(),
        (false, Side::Both) if estimated => "the data does not contradict a normal distribution. That does not prove that it is normal".into(),
        (true, Side::Both) => format!("the data does not seem to come from the {name}"),
        (false, Side::Both) => format!("the data does not contradict the {name}. That does not prove that it comes from it"),
        (true, Side::Above) => format!("the data seems to have smaller values than the {name}"),
        (true, Side::Below) => format!("the data seems to have larger values than the {name}"),
        (false, Side::Above) => format!("the data does not show smaller values than the {name}"),
        (false, Side::Below) => format!("the data does not show larger values than the {name}"),
    };
    Outcome {
        text: headline(d, p, alpha, &finding),
        test,
        null_hypothesis,
        alternative,
        d: tidy(d),
        d_location: location.map(tidy_location),
        p_value: tidy(p),
        method,
        method_detail,
        p_value_with_ties: None,
        alpha,
        significant,
        data: tidy_stats(own),
        data2: None,
        distribution: Some(name),
        reading,
        notes,
    }
}

/// p equal to alpha counts; 1/20 must not fail because of rounding.
fn is_significant(p: f64, alpha: f64) -> bool {
    p <= alpha * (1.0 + 1e-9)
}

fn headline(d: f64, p: f64, alpha: f64, finding: &str) -> String {
    format!("{} at alpha = {}: {finding} (D = {}, {}).", if is_significant(p, alpha) { "Significant" } else { "Not significant" }, show(alpha, 6), show(d, 4), show_p(p))
}

fn tidy_stats(s: Stats) -> Stats {
    Stats { mean: tidy(s.mean), sd: tidy(s.sd), ..s }
}

fn tidy_location(l: Location) -> Location {
    Location { data_cdf: tidy(l.data_cdf), other_cdf: tidy(l.other_cdf), ..l }
}

impl Outcome {
    /// The result as text, for the page.
    pub fn report(&self) -> String {
        let mut out = format!("{}\n\nD = {}\n", self.text, show(self.d, 6));
        let (one, two) = if self.data2.is_some() { ("sample 1", "sample 2") } else { ("the data", "the distribution") };
        match &self.d_location {
            Some(l) => {
                let place = if l.just_below { "just below" } else { "at" };
                out += &format!("First reached {place} x = {}: {} of {one} and {} of {two} are {} it.\n", show(l.x, 10), percent(l.data_cdf), percent(l.other_cdf), if l.just_below { "below" } else { "at or below" });
            }
            None => out += &format!("The curve of {one} is never on that side of the curve of {two}.\n"),
        }
        out += &format!("{}\n{}\n", if self.p_value < 1e-300 { "p < 1e-300".into() } else { format!("p = {}", show(self.p_value, 6)) }, self.method_detail);
        if let Some(p) = self.p_value_with_ties {
            out += &format!("Counted with the ties: {}\n", show_p(p));
        }
        out += &format!("\nHypotheses\nTested: {}\nAlternative: {}\n", self.null_hypothesis, self.alternative);
        out += "\nData\n";
        let line = |name: &str, s: &Stats| format!("{name}: n = {}, min {}, median {}, max {}, mean {}, sd {}\n", s.n, show(s.min, 10), show(s.median, 10), show(s.max, 10), show(s.mean, 6), show(s.sd, 6));
        match &self.data2 {
            Some(second) => out += &(line("Sample 1", &self.data) + &line("Sample 2", second)),
            None => out += &line("Sample", &self.data),
        }
        out += &self.reading;
        if !self.notes.is_empty() {
            out += &format!("\n\nNotes\n{}", self.notes.iter().map(|n| format!("- {n}")).collect::<Vec<_>>().join("\n"));
        }
        out
    }
}
