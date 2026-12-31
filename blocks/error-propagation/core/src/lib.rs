//! error-propagation core: the law of propagation of uncertainty, equations (10) and (13)
//! of the GUM (JCGM 100:2008), with partial derivatives of the whole formula. A simulation
//! (GUM Supplement 1) checks whether the first order is good enough at this point.
mod format;
mod formula;
#[cfg(test)]
mod tests;
mod values;

pub use formula::{FUNCTIONS, MAX_CHARS as MAX_FORMULA};
pub use values::{MAX_CHARS as MAX_VALUES, MAX_VARIABLES};

use format::{pair, range, show, tidy};
use formula::Formula;
use serde::Serialize;

pub const MAX_COVERAGE: f64 = 10.0;
pub const DRAWS: usize = 20_000;
/// The simulated range may differ from the first order by this part of the uncertainty.
pub const TOLERANCE: f64 = 0.1;
/// Part of the draws without a result that is worth a warning.
const FAILED: f64 = 0.001;
/// The probability below minus one standard deviation of a normal distribution.
const LOW_TAIL: f64 = 0.158_655_253_931_457;

/// Empty text means the default.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub formula: &'a str,
    pub values: &'a str,
    pub correlations: &'a str,
    pub angle_unit: &'a str,
    pub digits: &'a str,
    pub coverage_factor: &'a str,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Contribution {
    pub name: String,
    pub value: f64,
    pub uncertainty: f64,
    /// The partial derivative of the formula. None for an exact value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensitivity: Option<f64>,
    /// |sensitivity| × uncertainty
    pub contribution: f64,
    /// Part of the squared uncertainty of the result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_percent: Option<f64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Rounded {
    pub value: String,
    pub uncertainty: String,
    pub text: String,
    pub concise: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Expanded {
    pub coverage_factor: f64,
    pub uncertainty: f64,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Check {
    pub draws: usize,
    /// About 68% of the simulated results are between low and high.
    pub low: f64,
    pub high: f64,
    pub failed_percent: f64,
    pub first_order_ok: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Outcome {
    pub summary: String,
    pub value: f64,
    /// None if partial derivatives cannot give it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uncertainty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relative_uncertainty_percent: Option<f64>,
    /// None if the uncertainty is 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rounded: Option<Rounded>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expanded: Option<Expanded>,
    pub contributions: Vec<Contribution>,
    /// What the correlations add to the squared uncertainty; negative if they lower it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correlation_share_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check: Option<Check>,
    pub warnings: Vec<String>,
    pub notes: Vec<String>,
}

fn choice<T: Copy>(field: &str, text: &str, options: &[(&str, T)]) -> Result<T, String> {
    let given = text.trim().to_lowercase();
    options.iter().find(|(name, _)| *name == given).map(|(_, v)| *v).ok_or_else(|| {
        let names: Vec<&str> = options.iter().map(|o| o.0).filter(|n| !n.is_empty()).collect();
        format!("{field}: \"{}\" is not possible. Use {}.", values::shorten(text), names.join(" or "))
    })
}

/// Normal random numbers from a fixed start, so that the same input gives the same result.
struct Random {
    state: u64,
    spare: Option<f64>,
}

impl Random {
    fn uniform(&mut self) -> f64 {
        // SplitMix64
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn normal(&mut self) -> f64 {
        if let Some(v) = self.spare.take() {
            return v;
        }
        let r = (-2.0 * (1.0 - self.uniform()).ln()).sqrt();
        let (s, c) = (std::f64::consts::TAU * self.uniform()).sin_cos();
        self.spare = Some(r * s);
        r * c
    }
}

/// The middle 68% of the results, and the part of the draws without a result.
fn simulate(f: &Formula, x: &[f64], u: &[f64], l: &[Vec<f64>], unit: f64) -> (f64, f64, f64) {
    let mut random = Random { state: 2008, spare: None };
    let (mut z, mut at, mut stack) = (vec![0.0; x.len()], x.to_vec(), Vec::new());
    let mut results = Vec::with_capacity(DRAWS);
    for _ in 0..DRAWS {
        for i in 0..x.len() {
            z[i] = if u[i] > 0.0 { random.normal() } else { 0.0 };
            let shift: f64 = l[i][..=i].iter().zip(&z).map(|(a, b)| a * b).sum();
            at[i] = x[i] + u[i] * shift;
        }
        let y = f.value(&at, unit, &mut stack);
        if y.is_finite() {
            results.push(y);
        }
    }
    let failed = 1.0 - results.len() as f64 / DRAWS as f64;
    if results.is_empty() {
        return (f64::NAN, f64::NAN, failed);
    }
    results.sort_by(f64::total_cmp);
    let last = (results.len() - 1) as f64;
    let quantile = |p: f64| {
        let at = p * last;
        let (i, part) = (at.floor() as usize, at.fract());
        results[i] + part * (results[(i + 1).min(results.len() - 1)] - results[i])
    };
    (quantile(LOW_TAIL), quantile(1.0 - LOW_TAIL), failed)
}

fn percent(v: f64) -> String {
    let size = v.abs();
    match () {
        _ if size == 0.0 => "0%".into(),
        _ if size < 0.05 => format!("{}<0.1%", if v < 0.0 { "-" } else { "" }),
        _ => format!("{v:.1}%"),
    }
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    let degrees = choice("Angle unit", input.angle_unit, &[("", false), ("radians", false), ("degrees", true)])?;
    let digits = choice("Digits", input.digits, &[("", 2), ("1", 1), ("2", 2)])?;
    let coverage = match input.coverage_factor.trim() {
        "" => 1.0,
        t => t.parse::<f64>().ok().filter(|k| (1.0..=MAX_COVERAGE).contains(k)).ok_or_else(|| format!("Coverage factor: \"{}\" is not possible. Enter a number from 1 to {MAX_COVERAGE}, such as 2.", values::shorten(t)))?,
    };
    let unit = if degrees { std::f64::consts::PI / 180.0 } else { 1.0 };
    let mut notes = Vec::new();
    let mut warnings = Vec::new();
    let vars = values::values(input.values, degrees, &mut notes)?;
    let formula = formula::parse(&input.formula.replace('µ', "μ"), &vars)?;
    let matrix = values::correlations(input.correlations, &vars, &mut notes)?;
    let l = match &matrix {
        Some(m) => values::triangle(m)?,
        None => (0..vars.len()).map(|i| (0..vars.len()).map(|j| f64::from(u8::from(i == j))).collect()).collect(),
    };
    if let Some(text) = &formula.read_as {
        notes.insert(0, format!("Formula read as {text}."));
    }
    notes.extend(formula.notes.iter().cloned());

    let x: Vec<f64> = vars.iter().map(|v| v.value).collect();
    let u: Vec<f64> = vars.iter().map(|v| v.uncertainty).collect();
    let mut angle = None;
    let exact = formula.derive(&x, &u, unit, &mut angle)?;
    let value = if exact.value.abs() <= 2.0 * exact.error { 0.0 } else { exact.value };
    let slopes: Vec<f64> = exact.slopes.iter().map(|(g, e)| if g.abs() <= 2.0 * e { 0.0 } else { *g }).collect();
    let signed: Vec<f64> = slopes.iter().zip(&u).map(|(g, u)| g * u).collect();
    let largest = signed.iter().fold(0.0, |m: f64, v| m.max(v.abs()));
    // u² = sᵀ R s = |Lᵀ s|²
    let total = if largest == 0.0 { 0.0 } else {
        let sum: f64 = (0..x.len()).map(|j| (j..x.len()).map(|i| l[i][j] * (signed[i] / largest)).sum::<f64>().powi(2)).sum();
        if sum < 1e-20 { 0.0 } else { largest * sum.sqrt() }
    };
    if !total.is_finite() || !value.is_finite() {
        return Err("Formula: a number in the calculation is too large. Use larger units, so that the values are closer to 1.".into());
    }
    let blur = exact.error + exact.slopes.iter().zip(&u).map(|((_, e), u)| e * u).sum::<f64>();
    if total > 0.0 && blur > 0.01 * total {
        return Err("Formula: the uncertainty is too small compared with the numbers in the calculation, which has about 15 significant digits. Subtract the large common part first, and calculate with the differences.".into());
    }

    if value == 0.0 && total == 0.0 && exact.error > 1e-9 {
        notes.push(format!("The calculation has about 15 significant digits. With numbers of this size, a result smaller than about {} cannot be told from 0.", show(2.0 * exact.error, 1)));
    }

    match (angle, formula.trig()) {
        (Some((name, a)), _) => notes.push(if degrees {
            format!("Angles are in degrees: {name} was calculated for {} degrees.", show(a, 6))
        } else {
            format!("Angles are in radians: {name} was calculated for {} rad. If your angles are in degrees, set the angle unit to degrees.", show(a, 6))
        }),
        (None, Some(name)) => notes.push(format!("The angle from {name} is in {}.", if degrees { "degrees" } else { "radians" })),
        (None, None) if degrees => notes.push("The angle unit has no effect, because the formula has no sin, cos, tan or inverse of these. A formula such as r*theta needs theta in radians.".into()),
        _ => {}
    }
    let list = |keep: &dyn Fn(usize) -> bool| {
        let names: Vec<&str> = vars.iter().enumerate().filter(|(i, _)| keep(*i)).map(|(_, v)| v.name.as_str()).collect();
        (!names.is_empty()).then(|| names.join(", "))
    };
    if let Some(names) = list(&|i| !formula.used[i]) {
        notes.push(format!("Not used in the formula: {names}."));
    }
    if let Some(names) = list(&|i| formula.used[i] && u[i] == 0.0) {
        notes.push(format!("No uncertainty given, so treated as exact: {names}."));
    }

    let name = formula.result.clone().unwrap_or_else(|| "Result".into());
    let uncertain = (0..x.len()).any(|i| formula.used[i] && u[i] > 0.0);
    let mut check = None;
    let mut unusable = false;
    if uncertain {
        let (low, high, failed) = simulate(&formula, &x, &u, &l, unit);
        // The rounding noise also one uncertainty away, because it can be 0 at 0.
        let noise = [-1.0, 1.0].iter().fold(exact.error, |m, side| {
            let at: Vec<f64> = x.iter().zip(&u).map(|(x, u)| x + side * u).collect();
            formula.derive(&at, &u, unit, &mut None).map_or(m, |e| m.max(e.error))
        }) * 100.0;
        let away = (low - (value - total)).abs().max((high - (value + total)).abs());
        let differs = !(away <= TOLERANCE * total + noise);
        unusable = total == 0.0 && differs;
        let (a, b) = range(low, high);
        let simulated = format!("In a simulation with 20,000 normally distributed draws, 68% of the results are between {a} and {b}");
        if unusable {
            let zero = list(&|i| formula.used[i] && u[i] > 0.0).unwrap_or_default();
            warnings.push(format!("The uncertainty cannot be calculated from partial derivatives here: they are zero at this point ({zero}), so the formula gives ± 0, which is wrong. {simulated}. Use that range instead."));
        } else if differs && low.is_finite() {
            warnings.push(format!("The partial derivatives give only a rough uncertainty here, because the formula is strongly curved within the uncertainties. {simulated}; the first-order range is {} to {}.", range(value - total, value + total).0, range(value - total, value + total).1));
        }
        if failed > FAILED {
            warnings.push(format!("The formula has no value for {} of the simulated inputs, such as a root of a negative number. The uncertainty reaches outside the range where the formula works.", percent(failed * 100.0)));
        }
        if low.is_finite() {
            check = Some(Check { draws: DRAWS, low: a.parse().unwrap_or(low), high: b.parse().unwrap_or(high), failed_percent: tidy(failed * 100.0, 4), first_order_ok: !differs && failed <= FAILED });
        }
        if total == 0.0 && !unusable {
            notes.push("The uncertainties have no effect on the result: they cancel out, or the formula is flat here.".into());
        }
    }

    let full = |v: f64| {
        let extra = if total > 0.0 && value != 0.0 { (value.abs() / total).log10().ceil() as i32 + 4 } else { 12 };
        tidy(v, extra.clamp(12, 15))
    };
    let share = |part: f64| (total > 0.0).then(|| tidy((part / total).powi(2) * 100.0, 6));
    let contributions: Vec<Contribution> = (0..x.len()).filter(|i| formula.used[*i]).map(|i| Contribution {
        name: vars[i].name.clone(),
        value: tidy(x[i], 15),
        uncertainty: tidy(u[i], 12),
        sensitivity: (u[i] > 0.0).then(|| tidy(slopes[i], 12)),
        contribution: tidy(signed[i].abs(), 12),
        share_percent: share(signed[i]),
    }).collect();
    let correlation_share_percent = matrix.is_some().then(|| share(1.0)).flatten().map(|_| {
        let own: f64 = signed.iter().map(|s| (s / total).powi(2)).sum();
        let v = (1.0 - own) * 100.0;
        if v.abs() < 1e-9 { 0.0 } else { tidy(v, 6) }
    });
    if correlation_share_percent.is_some_and(|p| p != 0.0) {
        notes.push("With correlations, the shares of the variables do not add up to 100%. The share of the correlations is the rest; it is negative if they make the result more certain.".into());
    }
    let rounded = (total > 0.0).then(|| pair(value, total, digits)).map(|p| Rounded { value: p.value, uncertainty: p.uncertainty, text: p.text, concise: p.concise });
    let mut summary = match &rounded {
        Some(r) => format!("{name} = {}", r.text),
        None if unusable => format!("{name} = {} with an uncertainty that partial derivatives cannot give", show(value, 12)),
        None => format!("{name} = {} (no uncertainty)", show(value, 12)),
    };
    if !unusable && !warnings.is_empty() {
        summary += " (rough, see the warning)";
    }
    Ok(Outcome {
        summary,
        value: full(value),
        uncertainty: (!unusable).then(|| tidy(total, 12)),
        relative_uncertainty_percent: (value != 0.0 && total > 0.0).then(|| tidy(total / value.abs() * 100.0, 6)),
        rounded,
        expanded: (coverage > 1.0 && total > 0.0).then(|| Expanded { coverage_factor: coverage, uncertainty: tidy(total * coverage, 12), text: format!("{name} = {}", pair(value, total * coverage, digits).text) }),
        contributions,
        correlation_share_percent,
        check,
        warnings,
        notes,
    })
}

impl Outcome {
    /// The text on the page.
    pub fn report(&self) -> String {
        let mut out = vec![self.summary.clone()];
        out.extend(self.warnings.iter().map(|w| format!("\nWarning: {w}")));
        out.push(String::new());
        out.push(format!("Value, unrounded:         {}", show(self.value, 15)));
        if let (Some(r), Some(u)) = (&self.rounded, self.uncertainty) {
            out.push(format!("Uncertainty, unrounded:   {}", show(u, 12)));
            if let Some(p) = self.relative_uncertainty_percent {
                out.push(format!("Relative uncertainty:     {}%", show(p, 3)));
            }
            out.push(format!("Short notation:           {}", r.concise));
        }
        if let Some(e) = &self.expanded {
            out.push(format!("Expanded, k = {:<12}{}", show(e.coverage_factor, 6), e.text));
        }
        // Narrow enough for a phone.
        let mut rows = vec![["Variable", "±", "Slope", "Effect", "Share"].map(String::from)];
        for c in &self.contributions {
            rows.push([c.name.clone(), show(c.uncertainty, 4), c.sensitivity.map_or("-".into(), |s| show(s, 5)), show(c.contribution, 4), c.share_percent.map_or("-".into(), percent)]);
        }
        let width = |k: usize| rows.iter().map(|r| r[k].chars().count()).max().unwrap_or(0).min(80);
        let widths: Vec<usize> = (0..5).map(width).collect();
        if !self.contributions.is_empty() {
            out.push(String::new());
            for r in &rows {
                let mut line = format!("{:<w$}", r[0], w = widths[0]);
                for k in 1..5 {
                    line += &format!("  {:>w$}", r[k], w = widths[k]);
                }
                out.push(line);
            }
            if let Some(p) = self.correlation_share_percent {
                out.push(format!("Share of the correlations: {}", percent(p)));
            }
        }
        if let Some(c) = self.check.as_ref().filter(|c| c.first_order_ok && self.rounded.is_some()) {
            let (a, b) = (show(c.low, 15), show(c.high, 15));
            out.push(format!("\nChecked with a simulation of 20,000 draws: 68% of the results are between {a} and {b}, which agrees."));
        }
        if !self.notes.is_empty() {
            out.push("\nNotes:".into());
            out.extend(self.notes.iter().map(|n| format!("- {n}")));
        }
        out.join("\n")
    }
}
