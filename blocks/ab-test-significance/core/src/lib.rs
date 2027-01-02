//! Was the difference between the control and the variants of an A/B test real?
//! Two-proportion z-test with the pooled standard error (R: prop.test with correct = FALSE)
//! and the unpooled interval. Fisher's exact test and Newcombe's interval for small counts.
mod groups;
mod number;
mod stats;
#[cfg(test)]
mod tests;

use groups::Group;
pub use groups::{MAX_CHARS, MAX_NAME, MAX_VARIANTS};
pub use number::MAX_COUNT;
use number::{grouped, looks_numeric, plain, shorten, with_commas};
use serde::Serialize;
pub use stats::MIN_EXPECTED;
use stats::Counts;

pub const SIDES: [&str; 2] = ["two-sided", "variant-better"];
pub const CORRECTIONS: [&str; 2] = ["holm", "none"];
pub const MIN_CONFIDENCE: f64 = 50.0;
pub const MAX_CONFIDENCE: f64 = 99.9999;
/// The traffic split is suspicious below this p.
pub const SPLIT_ALPHA: f64 = 0.01;
/// For the fields other than the groups.
pub const MAX_FIELD_CHARS: usize = 200;

const Z_TEST: &str = "two-proportion z-test (pooled standard error, no continuity correction)";
const FISHER: &str = "Fisher's exact test";
const WALD: &str = "unpooled standard error (Wald)";
const NEWCOMBE: &str = "Newcombe, from Wilson score intervals";
const LOOKING: &str = "These p-values are valid for one look at a finished test. Checking a running test again and again and stopping at the first significant result finds differences that are not there much more often.";
const SIZE: &str = "Significant means that chance alone is an unlikely explanation. It does not mean that the real lift is the measured one: look at the interval.";

/// All fields as text; an empty one has its default.
#[derive(Default, Clone)]
pub struct Input<'a> {
    pub groups: &'a str,
    pub control: &'a str,
    pub confidence: &'a str,
    pub sides: &'a str,
    pub correction: &'a str,
    pub planned_split: &'a str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Control {
    pub name: String,
    pub visitors: u64,
    pub conversions: u64,
    pub rate_percent: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Variant {
    pub name: String,
    pub visitors: u64,
    pub conversions: u64,
    pub rate_percent: f64,
    pub verdict: String,
    pub significant: bool,
    /// Variant minus control, in percentage points.
    pub difference_points: f64,
    pub difference_low_points: f64,
    /// None for a one-sided test.
    pub difference_high_points: Option<f64>,
    /// In percent of the rate of the control. None without conversions in the control.
    pub relative_lift_percent: Option<f64>,
    pub relative_lift_low_percent: Option<f64>,
    pub relative_lift_high_percent: Option<f64>,
    /// None for Fisher's exact test.
    pub z: Option<f64>,
    pub p_value: f64,
    /// Only with several variants and Holm's correction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adjusted_p_value: Option<f64>,
    pub test: &'static str,
    pub interval_method: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Split {
    pub planned_percent: Vec<f64>,
    pub actual_percent: Vec<f64>,
    pub chi_square: f64,
    pub p_value: f64,
    pub mismatch: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Analysis {
    pub summary: String,
    pub confidence_percent: f64,
    pub sides: &'static str,
    /// holm or none. None with one variant, which needs no correction.
    pub correction: Option<&'static str>,
    pub control: Control,
    pub variants: Vec<Variant>,
    pub traffic_split: Split,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Analysis {
    pub fn report(&self) -> &str {
        &self.report
    }
}

fn choice(field: &str, text: &str, choices: &[&'static str]) -> Result<&'static str, String> {
    let t = text.trim().to_lowercase();
    if t.is_empty() {
        return Ok(choices[0]);
    }
    let found = choices.iter().find(|c| **c == t).copied();
    found.ok_or_else(|| format!("{field}: \"{}\" is not possible. Use one of: {}.", shorten(&t), choices.join(", ")))
}

fn field<'a>(name: &str, text: &'a str) -> Result<&'a str, String> {
    if text.chars().nth(MAX_FIELD_CHARS).is_some() {
        return Err(format!("{name}: the text is too long. At most {MAX_FIELD_CHARS} characters are possible."));
    }
    Ok(text.trim())
}

/// A decimal number with a point or a comma.
fn decimal(text: &str) -> Option<f64> {
    let (units, rest) = text.split_once(['.', ',']).unwrap_or((text, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    (!text.is_empty() && digits(units) && digits(rest) && units.len() + rest.len() > 0)
        .then(|| format!("{units}.{rest}0").parse().ok())
        .flatten()
}

fn confidence(text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let text = field("confidence", text)?;
    if text.is_empty() {
        return Ok(95.0);
    }
    let shown = shorten(text);
    let marked = text.strip_suffix('%').map(str::trim_end);
    let Some(mut v) = decimal(marked.unwrap_or(text)) else {
        return Err(format!("confidence: \"{shown}\" could not be read. Enter one percentage, such as 95%."));
    };
    if marked.is_none() && (0.5..1.0).contains(&v) {
        v = (v * 1e10).round() / 1e8;
        notes.push(format!("confidence: {shown} was read as {}%.", plain(v, 12)));
    }
    if !(MIN_CONFIDENCE..=MAX_CONFIDENCE).contains(&v) {
        return Err(format!(
            "confidence: \"{shown}\" is out of range. It must be from {MIN_CONFIDENCE}% to {MAX_CONFIDENCE}%. A significance level of 5% (alpha 0.05) is a confidence level of 95%."
        ));
    }
    Ok(v)
}

/// The planned shares, one per group. Equal if empty.
fn planned(text: &str, groups: &[Group]) -> Result<Vec<f64>, String> {
    let text = field("planned_split", text)?;
    let n = groups.len();
    if text.is_empty() || ["equal", "even"].contains(&text.to_lowercase().as_str()) {
        return Ok(vec![1.0; n]);
    }
    let order = groups.iter().map(|g| shorten(&g.name)).collect::<Vec<_>>().join(", ");
    let fail = |reason: &str| {
        let example = vec!["50"; n].join("/");
        format!("planned_split: \"{}\" {reason}. Give one share per group, in the order of the groups ({order}), such as {example}.", shorten(text))
    };
    // With another separator, a comma is a decimal comma.
    let separator: &[char] = if text.contains(['/', ':', ';']) {
        &['/', ':', ';']
    } else if text.contains(", ") || !text.contains([' ', '\t', '\n']) {
        &[',']
    } else {
        &[' ', '\t', '\n']
    };
    let parts: Vec<&str> = text.split(separator).map(str::trim).filter(|p| !p.is_empty()).collect();
    if parts.iter().any(|p| !looks_numeric(p)) {
        return Err(fail("could not be read"));
    }
    if parts.len() != n {
        return Err(fail(&format!("has {} shares, but there are {n} groups", parts.len())));
    }
    let percent = parts.iter().filter(|p| p.ends_with('%')).count();
    let mut shares = Vec::new();
    for p in &parts {
        if p.split_once(',').is_some_and(|(_, d)| d.trim_end_matches('%').len() == 3) {
            return Err(fail("has a comma that could be for thousands or for decimals. Write it without a comma"));
        }
        let share = decimal(p.trim_end_matches('%').trim_end()).ok_or_else(|| fail("could not be read"))?;
        if !(0.0001..=1e12).contains(&share) {
            return Err(fail("has a share that is 0, or out of range. Shares must be from 0.0001 to 10^12"));
        }
        shares.push(share);
    }
    let sum: f64 = shares.iter().sum();
    if percent > 0 && (percent < n || sum > 100.5) {
        return Err(fail(if percent < n { "has a percent sign for some shares only" } else { "is more than 100% together" }));
    }
    Ok(shares)
}

/// The position of the control.
fn control(text: &str, groups: &[Group], notes: &mut Vec<String>) -> Result<usize, String> {
    let text = field("control", text)?;
    let position = |name: &str| groups.iter().position(|g| g.name.to_lowercase() == name.to_lowercase());
    if text.is_empty() {
        let named: Vec<usize> = ["control", "control group", "original", "baseline"].iter().filter_map(|n| position(n)).collect();
        return Ok(match named[..] {
            [i] if i > 0 => {
                notes.push(format!("\"{}\" was taken as the control because of its name, although it is not the first group.", groups[i].name));
                i
            }
            _ => 0,
        });
    }
    position(text).ok_or_else(|| {
        let names = groups.iter().map(|g| shorten(&g.name)).collect::<Vec<_>>().join(", ");
        format!("control: there is no group \"{}\". The groups are: {names}.", shorten(text))
    })
}

/// Without rounding noise, for the structured result.
fn tidy(v: f64) -> f64 {
    format!("{v:.11e}").parse().unwrap_or(v)
}

/// Four digits, or more if p would look equal to the significance level.
fn p_text(p: f64, alpha: f64) -> String {
    if p < 1e-300 {
        return "below 1e-300".into();
    }
    for digits in 4..=12 {
        let s = if p < 0.0001 { format!("{p:.*e}", digits as usize - 1) } else { plain(p, digits) };
        if s.parse::<f64>().is_ok_and(|v| (v < alpha) == (p < alpha) && (v == 1.0) == (p == 1.0)) {
            return s;
        }
    }
    plain(p, 15)
}

/// With a sign, in four digits, or all digits of a large number.
fn signed(v: f64) -> String {
    let digits = if v.abs() < 1000.0 { 4 } else { v.abs().log10() as i32 + 1 };
    let s = with_commas(&plain(v, digits));
    if v > 0.0 { format!("+{s}") } else { s }
}

/// Percentages with enough decimals to show the difference.
fn rate_text(rate: f64, difference: f64) -> String {
    let (is_none, is_all) = (rate == 0.0, rate == 1.0);
    let needed = if difference == 0.0 { 2 } else { (2.0 - (difference.abs() * 100.0).log10().floor()) as i32 };
    let text = |decimals: usize| {
        let s = format!("{:.decimals$}", rate * 100.0);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    // 1 of a million is not 0%.
    let honest = |s: &String| (s == "0") == is_none && (s == "100") == is_all;
    let least = needed.clamp(2, 14) as usize;
    (least..=14).map(text).find(honest).unwrap_or_else(|| text(14)) + "%"
}

fn interval_text(low: f64, high: Option<f64>, unit: &str) -> String {
    match high {
        Some(high) => format!("from {}{} to {}{unit}", signed(low), if unit == "%" { unit } else { "" }, signed(high)),
        None => format!("{}{unit} or more", signed(low)),
    }
}

struct Settings {
    confidence: f64,
    alpha: f64,
    one_sided: bool,
    z: f64,
}

/// Everything except the correction for several variants.
fn compare(a: &Group, b: &Group, s: &Settings) -> Variant {
    let (ca, cb) = (a.counts, b.counts);
    let exact = stats::smallest_expected(ca, cb) < MIN_EXPECTED;
    let (z, p) = if exact {
        let (two_sided, higher) = stats::fisher(ca, cb);
        (None, if s.one_sided { higher } else { two_sided })
    } else {
        let z = stats::pooled_z(ca, cb);
        let p = if s.one_sided { stats::normal_tail(z) } else { 2.0 * stats::normal_tail(z.abs()) };
        (Some(z), p.min(1.0))
    };
    let newcombe = exact || ca.is_extreme() || cb.is_extreme();
    let (low, high) = if newcombe { stats::newcombe(ca, cb, s.z) } else { stats::wald(ca, cb, s.z) };
    let lifts = stats::lift_interval(ca, cb, s.z);
    let upper = |v: f64| (!s.one_sided).then_some(tidy(v * 100.0));
    Variant {
        name: b.name.clone(),
        visitors: cb.n,
        conversions: cb.c,
        rate_percent: tidy(cb.rate() * 100.0),
        verdict: String::new(),
        significant: false,
        difference_points: tidy(stats::difference(ca, cb) * 100.0),
        difference_low_points: tidy(low * 100.0),
        difference_high_points: upper(high),
        relative_lift_percent: stats::lift(ca, cb).map(|l| tidy(l * 100.0)),
        relative_lift_low_percent: lifts.map(|l| tidy(l.0 * 100.0)),
        relative_lift_high_percent: lifts.and_then(|l| upper(l.1)),
        z: z.map(tidy),
        p_value: p,
        adjusted_p_value: None,
        test: if exact { FISHER } else { Z_TEST },
        interval_method: if newcombe { NEWCOMBE } else { WALD },
    }
}

fn verdict(v: &Variant, control: &str, s: &Settings) -> String {
    let level = plain(s.confidence, 12);
    let name = &v.name;
    if v.significant {
        let way = if v.difference_points > 0.0 { "higher" } else { "lower" };
        format!("Significant at {level}% confidence: the rate of {name} is {way} than that of {control}.")
    } else if s.one_sided && v.difference_points < 0.0 {
        format!("Not significant at {level}% confidence: this test only looks for a higher rate, and the rate of {name} is lower than that of {control}. Only a two-sided test, chosen before you look at the result, could show a real drop.")
    } else if v.difference_points == 0.0 {
        format!("Not significant at {level}% confidence: {name} and {control} have the same rate.")
    } else {
        format!("Not significant at {level}% confidence: the difference between {name} and {control} could be chance. That does not show that the rates are equal.")
    }
}

fn describe(v: &Variant, a: &Group, s: &Settings) -> Vec<String> {
    let level = plain(s.confidence, 12);
    let cb = Counts { n: v.visitors, c: v.conversions };
    let d = stats::difference(a.counts, cb);
    let side = |g: Counts, name: &str| format!("{name} {} ({} of {})", rate_text(g.rate(), d), grouped(g.c as f64), grouped(g.n as f64));
    let lift = match (v.relative_lift_percent, v.relative_lift_low_percent) {
        (Some(l), Some(low)) => format!("{}% ({level}% interval: {})", signed(l), interval_text(low, v.relative_lift_high_percent, "%")),
        (Some(l), None) => format!("{}% (no interval: it needs conversions in both groups, and visitors who did not convert)", signed(l)),
        (None, _) => format!("not defined, because {} has no conversions", a.name),
    };
    let alpha = s.alpha;
    let kind = if s.one_sided { "one-sided p (variant better)" } else { "two-sided p" };
    let mut p = format!("{kind}: {}", p_text(v.p_value, alpha));
    if let Some(z) = v.z {
        p = format!("z = {}, {p}", format_z(z));
    }
    if let Some(adjusted) = v.adjusted_p_value {
        p += &format!(", after Holm's correction: {}", p_text(adjusted, alpha));
    }
    // R's prop.test and the chi-square test report this number.
    let chi = v.z.filter(|_| !s.one_sided).map_or(String::new(), |z| format!(", the same as a chi-square test (chi-square = {})", plain(z * z, 5)));
    vec![
        v.verdict.clone(),
        format!("- Conversion rate: {}, {}", side(a.counts, &a.name), side(cb, &v.name)),
        format!("- Difference: {} percentage points ({level}% interval: {})", signed(v.difference_points), interval_text(v.difference_low_points, v.difference_high_points, " points")),
        format!("- Relative lift: {lift}"),
        format!("- {p}"),
        format!("- Test: {}{chi}", v.test),
    ]
}

fn format_z(z: f64) -> String {
    let s = format!("{z:.4}");
    if z.abs() < 0.00005 && z != 0.0 { plain(z, 3) } else if z == 0.0 { "0".into() } else { s }
}

pub fn calculate(input: &Input) -> Result<Analysis, String> {
    let mut notes = Vec::new();
    let groups = groups::groups(input.groups, &mut notes)?;
    let level = confidence(input.confidence, &mut notes)?;
    let sides = choice("sides", input.sides, &SIDES)?;
    let correction = choice("correction", input.correction, &CORRECTIONS)?;
    let shares = planned(input.planned_split, &groups)?;
    let at = control(input.control, &groups, &mut notes)?;
    let one_sided = sides == "variant-better";
    let alpha = tidy((100.0 - level) / 100.0);
    let s = Settings { confidence: level, alpha, one_sided, z: stats::z_critical(if one_sided { alpha } else { alpha / 2.0 }) };

    let a = &groups[at];
    let mut variants: Vec<Variant> =
        groups.iter().enumerate().filter(|(i, _)| *i != at).map(|(_, b)| compare(a, b, &s)).collect();
    let several = variants.len() > 1;
    let is_holm = several && correction == "holm";
    let adjusted = stats::holm(&variants.iter().map(|v| v.p_value).collect::<Vec<_>>());
    let mut unlike = Vec::new();
    for (v, adjusted) in variants.iter_mut().zip(adjusted) {
        v.significant = if is_holm { adjusted } else { v.p_value } < alpha;
        v.adjusted_p_value = is_holm.then(|| tidy(adjusted));
        v.verdict = verdict(v, &a.name, &s);
        let excludes_zero = v.difference_low_points > 0.0 || v.difference_high_points.is_some_and(|h| h < 0.0);
        if excludes_zero != v.significant {
            unlike.push((v.name.clone(), is_holm && (v.p_value < alpha) != v.significant));
        }
        v.p_value = tidy(v.p_value);
    }

    let visitors: Vec<u64> = groups.iter().map(|g| g.counts.n).collect();
    let (chi, split_p, smallest) = stats::split(&visitors, &shares);
    let (sum, total) = (shares.iter().sum::<f64>(), visitors.iter().sum::<u64>() as f64);
    let split = Split {
        planned_percent: shares.iter().map(|w| tidy(100.0 * w / sum)).collect(),
        actual_percent: visitors.iter().map(|&n| tidy(100.0 * n as f64 / total)).collect(),
        chi_square: tidy(chi),
        p_value: tidy(split_p),
        mismatch: split_p < SPLIT_ALPHA,
    };

    // Warnings about the numbers first, then what always holds.
    for v in &variants {
        if v.test == FISHER {
            notes.push(format!("{}: fewer than {MIN_EXPECTED} conversions (or visitors who did not convert) would be expected in a group, so Fisher's exact test was used instead of the z-test, and the interval of the difference is by {NEWCOMBE}.{}", v.name, if v.relative_lift_low_percent.is_some() { " The interval of the lift is only approximate." } else { "" }));
        } else if v.interval_method == NEWCOMBE {
            notes.push(format!("{}: a rate is 0% or 100%, so the interval of the difference is by {NEWCOMBE}.", v.name));
        }
    }
    for (name, by_correction) in &unlike {
        notes.push(if *by_correction {
            format!("{name}: the interval leaves out 0, but after the correction for several variants the result is not significant. The verdict follows the corrected p-value.")
        } else {
            format!("{name}: a borderline result. The test and the interval use different formulas and do not agree about 0. The verdict follows the p-value.")
        });
    }
    if smallest < MIN_EXPECTED {
        notes.push("There are too few visitors for a reliable check of the traffic split.".into());
    }
    if several {
        notes.push(if is_holm {
            format!("With {} variants, the verdicts use p-values with Holm's correction, so that the risk of any false positive is at most {}%. The intervals are not corrected.", variants.len(), plain(alpha * 100.0, 6))
        } else {
            format!("The p-values of the {} variants are not corrected, so the risk of at least one false positive is higher than {}%.", variants.len(), plain(alpha * 100.0, 6))
        });
    }
    if variants.iter().any(|v| v.significant) {
        notes.push(SIZE.into());
    }
    notes.push(LOOKING.into());

    let percents = |v: &[f64]| v.iter().map(|p| format!("{}%", plain(*p, 4))).collect::<Vec<_>>().join(" / ");
    let split_line = format!(
        "planned {}, actual {} (chi-square = {}, p = {})",
        percents(&split.planned_percent), percents(&split.actual_percent), plain(chi, 5), p_text(split_p, SPLIT_ALPHA)
    );
    let split_text = if split.mismatch {
        format!("Traffic split: WARNING, this does not fit the plan: {split_line}. Something may be wrong with the test, and then its results are not reliable. If you planned another split, enter it as planned_split.")
    } else {
        format!("Traffic split: fits the plan. {}.", capitalized(&split_line))
    };

    let mut summary: Vec<String> = variants
        .iter()
        .map(|v| {
            let p = v.adjusted_p_value.map_or_else(|| format!("p = {}", p_text(v.p_value, alpha)), |p| format!("corrected p = {}", p_text(p, alpha)));
            let lift = v.relative_lift_percent.map_or(String::new(), |l| format!(", {}% relative", signed(l)));
            format!("{} Difference {} percentage points{lift}, {}.", v.verdict, signed(v.difference_points), p.replace("= below", "below"))
        })
        .collect();
    if split.mismatch {
        summary.push("Warning: the traffic split does not fit the plan (sample ratio mismatch), so the results may not be reliable.".into());
    }
    let mut blocks: Vec<String> = variants.iter().map(|v| describe(v, a, &s).join("\n")).collect();
    // A warning comes first.
    blocks.insert(if split.mismatch { 0 } else { blocks.len() }, split_text.replace("= below", "below"));
    blocks.push(format!("Notes:\n{}", notes.iter().map(|n| format!("- {n}")).collect::<Vec<_>>().join("\n")));
    Ok(Analysis {
        summary: summary.join("\n"),
        confidence_percent: level,
        sides,
        correction: several.then_some(correction),
        control: Control { name: a.name.clone(), visitors: a.counts.n, conversions: a.counts.c, rate_percent: tidy(a.counts.rate() * 100.0) },
        variants,
        traffic_split: split,
        notes,
        report: blocks.join("\n\n"),
    })
}

fn capitalized(s: &str) -> String {
    let mut chars = s.chars();
    chars.next().map_or(String::new(), |c| c.to_uppercase().collect::<String>() + chars.as_str())
}
