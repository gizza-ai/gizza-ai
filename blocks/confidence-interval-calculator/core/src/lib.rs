//! confidence-interval-calculator core: intervals for one mean or one
//! proportion, from summary statistics or raw data. No dependencies.

mod dist;
mod parse;
#[cfg(test)]
mod tests;

use dist::{beta_quantile, t_critical, z_critical};
use parse::Looks;
pub use parse::{MAX_CHARS, MAX_VALUES};

pub const MAX_N: f64 = 1e9;
pub const MIN_CONFIDENCE: f64 = 50.0;
pub const MAX_CONFIDENCE: f64 = 99.9999;
pub const MAX_DECIMALS: f64 = 10.0;

/// Everything the caller may pass. Blank strings and `None` mean "not given".
#[derive(Debug, Clone, Default)]
pub struct Input {
    pub kind: String,
    pub data: String,
    pub n: Option<f64>,
    pub mean: Option<f64>,
    pub sd: Option<f64>,
    pub population_sd: Option<f64>,
    pub successes: Option<f64>,
    pub percent: Option<f64>,
    pub confidence: Option<f64>,
    pub side: String,
    pub proportion_method: String,
    pub decimals: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Side {
    Both,
    Lower,
    Upper,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Method {
    Wilson,
    WilsonCc,
    ClopperPearson,
    AgrestiCoull,
    Jeffreys,
    Wald,
}

impl Method {
    pub const ALL: [Method; 6] = [
        Method::Wilson,
        Method::WilsonCc,
        Method::ClopperPearson,
        Method::AgrestiCoull,
        Method::Jeffreys,
        Method::Wald,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Method::Wilson => "wilson",
            Method::WilsonCc => "wilson-cc",
            Method::ClopperPearson => "clopper-pearson",
            Method::AgrestiCoull => "agresti-coull",
            Method::Jeffreys => "jeffreys",
            Method::Wald => "wald",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Method::Wilson => "Wilson score",
            Method::WilsonCc => "Wilson with continuity correction",
            Method::ClopperPearson => "Clopper-Pearson (exact)",
            Method::AgrestiCoull => "Agresti-Coull",
            Method::Jeffreys => "Jeffreys",
            Method::Wald => "Wald (normal approximation)",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Limits {
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct Report {
    /// "mean" or "proportion"
    pub kind: &'static str,
    pub confidence: f64,
    pub side: &'static str,
    /// `None` when the interval has no limit on that side.
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub estimate: f64,
    /// Only for intervals of the form estimate ± margin.
    pub margin_of_error: Option<f64>,
    pub method: &'static str,
    pub method_label: &'static str,
    pub n: f64,
    pub successes: Option<f64>,
    pub sd: Option<f64>,
    pub standard_error: Option<f64>,
    pub critical_value: Option<f64>,
    pub degrees_of_freedom: Option<f64>,
    /// The same interval by every proportion method, in `Method::ALL` order.
    pub all_methods: Vec<(Method, Limits)>,
    pub interpretation: String,
    pub notes: Vec<String>,
    style: Style,
}

// ---------------------------------------------------------------- numbers

/// How to print values on the scale of the estimate.
#[derive(Debug, Clone, Copy)]
enum Style {
    Fixed(usize),
    Scientific(usize),
}

impl Style {
    /// Enough decimals to show about four significant digits of `width`.
    fn auto(width: f64, largest: f64, min: i32) -> Style {
        let decimals = if width > 0.0 {
            3 - width.log10().floor() as i32
        } else {
            // No width: show the value itself, up to 12 significant digits.
            let shortest = clean(largest, 12).to_string();
            shortest.split_once('.').map_or(0, |(_, f)| f.len() as i32)
        };
        if decimals > 12 || largest >= 1e15 {
            let digits = if largest > 0.0 { largest.log10().floor() as i32 + decimals } else { 6 };
            Style::Scientific(digits.clamp(6, 14) as usize)
        } else {
            Style::Fixed(decimals.max(min) as usize)
        }
    }

    fn show(self, v: f64) -> String {
        let s = match self {
            Style::Fixed(d) => format!("{v:.d$}"),
            Style::Scientific(d) => format!("{v:.d$e}"),
        };
        // "-0.00" is rounding noise.
        match s.strip_prefix('-') {
            Some(rest) if !rest.bytes().any(|b| (b'1'..=b'9').contains(&b)) => rest.to_string(),
            _ => s,
        }
    }

    fn show_percent(self, p: f64) -> String {
        let style = match self {
            Style::Fixed(d) => Style::Fixed(d.saturating_sub(2)),
            s => s,
        };
        format!("{}%", style.show(p * 100.0))
    }
}

/// Round to `digits` significant digits, to drop floating-point noise.
fn clean(v: f64, digits: usize) -> f64 {
    format!("{:.*e}", digits - 1, v).parse().unwrap_or(v)
}

/// Six significant digits, for standard deviations and standard errors.
fn short(v: f64) -> String {
    let v = clean(v, 6);
    if v != 0.0 && !(1e-6..1e15).contains(&v) {
        format!("{v:e}")
    } else {
        v.to_string()
    }
}

fn round_to(v: f64, decimals: usize) -> f64 {
    // Adding 0.0 turns -0.0 into 0.0.
    format!("{v:.decimals$}").parse::<f64>().unwrap_or(v) + 0.0
}

// ------------------------------------------------------------- validation

fn choice<T: Copy>(name: &str, value: &str, options: &[(&str, T)]) -> Result<T, String> {
    let v = value.trim().to_lowercase();
    if v.is_empty() {
        return Ok(options[0].1);
    }
    options.iter().find(|(k, _)| *k == v).map(|(_, t)| *t).ok_or_else(|| {
        let names: Vec<&str> = options.iter().map(|(k, _)| *k).collect();
        let shown: String = value.trim().chars().take(30).collect();
        format!("{name} must be one of {}, not \"{shown}\".", names.join(", "))
    })
}

fn whole(name: &str, v: f64, min: f64, max: f64) -> Result<f64, String> {
    if v.fract() != 0.0 || !(min..=max).contains(&v) {
        return Err(format!("{name} must be a whole number from {min} to {max}, not {v}."));
    }
    Ok(v)
}

fn check_confidence(c: Option<f64>) -> Result<f64, String> {
    let c = c.unwrap_or(95.0);
    if c > 0.0 && c <= 1.0 {
        return Err(format!(
            "confidence is a percentage: for {c} write {}.",
            clean(c * 100.0, 12)
        ));
    }
    if !(MIN_CONFIDENCE..=MAX_CONFIDENCE).contains(&c) {
        return Err(format!(
            "confidence must be from {MIN_CONFIDENCE} to {MAX_CONFIDENCE} percent, not {c}."
        ));
    }
    Ok(c)
}

fn check_sd(name: &str, v: f64) -> Result<f64, String> {
    if !v.is_finite() || v < 0.0 {
        return Err(format!("{name} is a standard deviation and cannot be negative (got {v})."));
    }
    Ok(v)
}

/// Error out if any of the named fields is filled in.
fn forbid(fields: &[(&str, bool)], reason: &str) -> Result<(), String> {
    let used: Vec<&str> = fields.iter().filter(|(_, set)| *set).map(|(n, _)| *n).collect();
    if used.is_empty() {
        Ok(())
    } else {
        Err(format!("Clear {}: {reason}", used.join(" and ")))
    }
}

// ----------------------------------------------------------------- entry

pub fn calculate(input: &Input) -> Result<Report, String> {
    let kind = choice("type", &input.kind, &[("auto", 0), ("mean", 1), ("proportion", 2)])?;
    let side = choice(
        "side",
        &input.side,
        &[("two-sided", Side::Both), ("lower", Side::Lower), ("upper", Side::Upper)],
    )?;
    let method = choice("proportion_method", &input.proportion_method, &Method::ALL.map(|m| (m.id(), m)))?;
    let confidence = check_confidence(input.confidence)?;
    let decimals = input
        .decimals
        .map(|d| whole("decimals", d, 0.0, MAX_DECIMALS))
        .transpose()?
        .map(|d| d as usize);
    if let Some(n) = input.n {
        whole("n", n, 1.0, MAX_N)?;
    }
    parse::check_size(&input.data)?;

    let has_data = !input.data.trim().is_empty();
    let mean_fields = [
        ("mean", input.mean.is_some()),
        ("sd", input.sd.is_some()),
        ("population_sd", input.population_sd.is_some()),
    ];
    let proportion_fields = [
        ("successes", input.successes.is_some()),
        ("percent", input.percent.is_some()),
    ];
    let mean_given = mean_fields.iter().any(|f| f.1);
    let proportion_given = proportion_fields.iter().any(|f| f.1);

    let is_mean = match kind {
        1 => true,
        2 => false,
        _ if mean_given && proportion_given => {
            return Err("Values for a mean (mean, sd, population_sd) and for a proportion (successes, percent) are both filled in. Clear one group, or set type to mean or proportion to see which fields to clear.".into())
        }
        _ if mean_given => true,
        _ if proportion_given => false,
        _ if has_data => match parse::looks_like(&input.data) {
            Looks::Numbers => true,
            Looks::Outcomes => false,
            Looks::ZeroOne => {
                return Err("Every value in data is 0 or 1. Set type to proportion if they are yes/no outcomes, or to mean if they are measurements.".into())
            }
        },
        _ => {
            return Err("Nothing to calculate yet. For a mean, give data, or mean, sd and n. For a proportion, give successes and n.".into())
        }
    };

    if is_mean {
        forbid(&proportion_fields, "not used for the interval of a mean. For a proportion, set type to proportion.")?;
        mean_interval(input, has_data, confidence, side, decimals)
    } else {
        forbid(&mean_fields, "not used for the interval of a proportion. For a mean, set type to mean.")?;
        proportion_interval(input, has_data, confidence, side, method, decimals)
    }
}

/// Probability left in one tail.
fn tail(confidence: f64, side: Side) -> f64 {
    let alpha = (100.0 - confidence) / 100.0;
    if side == Side::Both {
        alpha / 2.0
    } else {
        alpha
    }
}

fn side_name(side: Side) -> &'static str {
    match side {
        Side::Both => "two-sided",
        Side::Lower => "lower",
        Side::Upper => "upper",
    }
}

// ------------------------------------------------------------------ mean

/// Mean and sample standard deviation. Working relative to the first value
/// keeps the digits of data with a large common offset.
fn mean_and_sd(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let origin = values[0];
    let shift = values.iter().map(|v| v - origin).sum::<f64>() / n;
    let (mut squares, mut rest) = (0.0, 0.0);
    for v in values {
        let d = (v - origin) - shift;
        squares += d * d;
        rest += d;
    }
    let sd = if n > 1.0 { ((squares - rest * rest / n) / (n - 1.0)).sqrt() } else { 0.0 };
    (origin + shift, sd)
}

fn mean_interval(
    input: &Input,
    has_data: bool,
    confidence: f64,
    side: Side,
    decimals: Option<usize>,
) -> Result<Report, String> {
    let population_sd = input.population_sd.map(|s| check_sd("population_sd", s)).transpose()?;
    let (mean, sample_sd, n) = if has_data {
        forbid(
            &[("n", input.n.is_some()), ("mean", input.mean.is_some()), ("sd", input.sd.is_some())],
            "calculated from data. Enter either data or summary statistics.",
        )?;
        let values = parse::numbers(&input.data)?;
        if values.is_empty() {
            return Err("data contains no numbers.".into());
        }
        let (m, s) = mean_and_sd(&values);
        (m, (values.len() > 1).then_some(s), values.len() as f64)
    } else {
        let mut missing = Vec::new();
        if input.mean.is_none() {
            missing.push("mean (the sample mean)");
        }
        if input.sd.is_none() && population_sd.is_none() {
            missing.push("sd (the sample standard deviation)");
        }
        if input.n.is_none() {
            missing.push("n (the sample size)");
        }
        let (Some(m), Some(n), true) = (input.mean, input.n, missing.is_empty()) else {
            return Err(format!("For a mean, also give {}, or paste the raw values into data.", missing.join(", ")));
        };
        if input.sd.is_some() && population_sd.is_some() {
            return Err("Give sd or population_sd, not both: sd (from the sample) gives a t interval, population_sd (known in advance) a z interval.".into());
        }
        (m, input.sd.map(|s| check_sd("sd", s)).transpose()?, n)
    };

    let tail = tail(confidence, side);
    let (sd, df, critical) = match (population_sd, sample_sd) {
        (Some(sigma), _) => (sigma, None, z_critical(tail)),
        (None, Some(s)) if n >= 2.0 => (s, Some(n - 1.0), t_critical(tail, n - 1.0)),
        _ => {
            return Err("A t interval needs at least 2 values, because one value says nothing about the spread. Add values, or give population_sd if it is known.".into())
        }
    };
    let se = sd / n.sqrt();
    let margin = critical * se;
    let (lower, upper) = (mean - margin, mean + margin);
    if ![mean, sd, lower, upper].iter().all(|v| v.is_finite()) {
        return Err("The values are too large to calculate with. Use a larger unit, for example millions.".into());
    }

    let mut notes = Vec::new();
    if sd == 0.0 {
        notes.push("The standard deviation is 0, so the interval has no width. That usually means too few or rounded values, not certainty.".to_string());
    } else if n < 30.0 {
        notes.push(format!("With a small sample (n = {n}), this interval is only reliable if the values come from a roughly normal distribution, without strong skew or outliers."));
    }
    let largest = mean.abs().max(lower.abs()).max(upper.abs());
    let style = decimals.map_or_else(|| Style::auto(margin, largest, 2), Style::Fixed);
    let (method, method_label) = if df.is_some() {
        ("t", "t interval (standard deviation estimated from the sample)")
    } else {
        ("z", "z interval (known population standard deviation)")
    };
    Ok(finish(
        Report {
            kind: "mean",
            confidence,
            side: side_name(side),
            lower: (side != Side::Upper).then_some(lower),
            upper: (side != Side::Lower).then_some(upper),
            estimate: mean,
            margin_of_error: Some(margin),
            method,
            method_label,
            n,
            successes: None,
            sd: Some(sd),
            standard_error: Some(se),
            critical_value: Some(critical),
            degrees_of_freedom: df,
            all_methods: Vec::new(),
            interpretation: String::new(),
            notes,
            style,
        },
        decimals,
    ))
}

// ------------------------------------------------------------ proportion

/// Unclipped limits for proportion `p` of `n`. `x` = p * n need not be whole.
fn raw_limits(method: Method, p: f64, n: f64, tail: f64) -> (f64, f64) {
    let (x, q) = (p * n, 1.0 - p);
    let z = z_critical(tail);
    let z2 = z * z;
    match method {
        Method::Wald => {
            let m = z * (p * q / n).sqrt();
            (p - m, p + m)
        }
        Method::AgrestiCoull => {
            let n2 = n + z2;
            let c = (x + z2 / 2.0) / n2;
            let m = z * (c * (1.0 - c) / n2).sqrt();
            (c - m, c + m)
        }
        Method::Wilson => {
            let c = (x + z2 / 2.0) / (n + z2);
            let m = z / (n + z2) * (p * q * n + z2 / 4.0).sqrt();
            (c - m, c + m)
        }
        Method::WilsonCc => {
            // Newcombe (1998), method 4.
            let d = 2.0 * (n + z2);
            let root = |v: f64| z * v.max(0.0).sqrt();
            let lo = (2.0 * x + z2 - 1.0 - root(z2 - 2.0 - 1.0 / n + 4.0 * p * (n * q + 1.0))) / d;
            let hi = (2.0 * x + z2 + 1.0 + root(z2 + 2.0 - 1.0 / n + 4.0 * p * (n * q - 1.0))) / d;
            (lo, hi)
        }
        Method::ClopperPearson => (
            if x > 0.0 { beta_quantile(tail, x, n - x + 1.0) } else { 0.0 },
            if x < n { beta_quantile(1.0 - tail, x + 1.0, n - x) } else { 1.0 },
        ),
        Method::Jeffreys => (
            beta_quantile(tail, x + 0.5, n - x + 0.5),
            beta_quantile(1.0 - tail, x + 0.5, n - x + 0.5),
        ),
    }
}

/// Limits kept inside 0 to 1. With no successes the lower limit is exactly 0,
/// and with only successes the upper limit is exactly 1.
fn proportion_limits(method: Method, p: f64, n: f64, tail: f64) -> (f64, f64) {
    let (lo, hi) = raw_limits(method, p, n, tail);
    let edge = method != Method::Wald && method != Method::AgrestiCoull;
    (
        if edge && p == 0.0 { 0.0 } else { lo.clamp(0.0, 1.0) },
        if edge && p == 1.0 { 1.0 } else { hi.clamp(0.0, 1.0) },
    )
}

fn proportion_interval(
    input: &Input,
    has_data: bool,
    confidence: f64,
    side: Side,
    method: Method,
    decimals: Option<usize>,
) -> Result<Report, String> {
    let mut notes = Vec::new();
    let (p, n) = if has_data {
        forbid(
            &[("n", input.n.is_some()), ("successes", input.successes.is_some()), ("percent", input.percent.is_some())],
            "calculated from data. Enter either data or summary statistics.",
        )?;
        let o = parse::outcomes(&input.data)?;
        if o.n == 0 {
            return Err("data contains no values.".into());
        }
        if !o.counted.is_empty() && o.counted != ["1"] {
            notes.push(format!("Counted as successes: {}.", o.counted.join(", ")));
        }
        (o.successes as f64 / o.n as f64, o.n as f64)
    } else {
        let Some(n) = input.n else {
            return Err("For a proportion, also give n (the total number of trials or people), or paste the yes/no outcomes into data.".into());
        };
        match (input.successes, input.percent) {
            (Some(_), Some(_)) => return Err("Give successes or percent, not both.".into()),
            (None, None) => {
                return Err("For a proportion, also give successes (how many of the n had the outcome), or percent if you only know the percentage.".into())
            }
            (Some(x), None) => {
                whole("successes", x, 0.0, MAX_N)?;
                if x > n {
                    return Err(format!("successes ({x}) cannot be more than n ({n})."));
                }
                (x / n, n)
            }
            (None, Some(percent)) => (from_percent(percent, n, &mut notes)?, n),
        }
    };

    let tail = tail(confidence, side);
    let all: Vec<(Method, (f64, f64))> =
        Method::ALL.iter().map(|&m| (m, proportion_limits(m, p, n, tail))).collect();
    let (lower, upper) = all.iter().find(|(m, _)| *m == method).map_or((0.0, 1.0), |a| a.1);

    if method == Method::Wald || method == Method::AgrestiCoull {
        let (lo, hi) = raw_limits(method, p, n, tail);
        if (lo < 0.0 && side != Side::Upper) || (hi > 1.0 && side != Side::Lower) {
            notes.push(format!("The {} formula gave a limit outside 0% to 100%; it is cut off there.", method.label()));
        }
    }
    if method == Method::Wald && n * p.min(1.0 - p) < 10.0 {
        notes.push("Wald is unreliable here: it needs at least about 10 successes and 10 failures. Use Wilson instead.".into());
    }

    let clip = |(lo, hi): (f64, f64)| Limits {
        lower: Some(if side == Side::Upper { 0.0 } else { lo }),
        upper: Some(if side == Side::Lower { 1.0 } else { hi }),
    };
    let width = match side {
        Side::Both => (upper - lower) / 2.0,
        Side::Lower => p - lower,
        Side::Upper => upper - p,
    };
    let style = decimals.map_or_else(|| Style::auto(width.max(0.0), 1.0, 4), Style::Fixed);
    let wald = method == Method::Wald;
    let se = (p * (1.0 - p) / n).sqrt();
    let uses_z = !matches!(method, Method::ClopperPearson | Method::Jeffreys);
    let main = clip((lower, upper));
    Ok(finish(
        Report {
            kind: "proportion",
            confidence,
            side: side_name(side),
            lower: main.lower,
            upper: main.upper,
            estimate: p,
            margin_of_error: wald.then_some(z_critical(tail) * se),
            method: method.id(),
            method_label: method.label(),
            n,
            successes: Some(clean(p * n, 12)),
            sd: None,
            standard_error: wald.then_some(se),
            critical_value: uses_z.then(|| z_critical(tail)),
            degrees_of_freedom: None,
            all_methods: all.into_iter().map(|(m, l)| (m, clip(l))).collect(),
            interpretation: String::new(),
            notes,
            style,
        },
        decimals,
    ))
}

/// The proportion for a percentage, which is usually rounded. It is used as
/// given, unless no whole count out of n comes near it.
fn from_percent(percent: f64, n: f64, notes: &mut Vec<String>) -> Result<f64, String> {
    if percent > 0.0 && percent < 1.0 {
        return Err(format!(
            "percent {percent} could mean {percent}% or {0}%. Write {0} for {0}%. For a rate below 1%, enter successes (the count) instead.",
            clean(percent * 100.0, 12)
        ));
    }
    if !(0.0..=100.0).contains(&percent) {
        return Err(format!("percent must be from 0 to 100, not {percent}."));
    }
    let p = percent / 100.0;
    let x = p * n;
    let nearest = x.round();
    if (x - nearest).abs() < 1e-6 {
        return Ok(nearest / n);
    }
    // The size of the last digit that was written.
    let places = percent.to_string().split_once('.').map_or(0, |(_, f)| f.len());
    let unit = 10f64.powi(-2 - places as i32);
    if (nearest / n - p).abs() > unit * 1.000_001 {
        let show = |k: f64| format!("{k} of {n} ({}%)", clean(k / n * 100.0, 4));
        return Err(format!(
            "No whole number of successes out of {n} gives {percent}%: the closest are {} and {}. Check n, or enter successes instead.",
            show(x.floor()),
            show(x.ceil())
        ));
    }
    notes.push(format!(
        "{percent}% of {n} is {}, not a whole number, so the percentage was probably rounded. It is used as given; enter successes for the exact interval.",
        clean(x, 8)
    ));
    Ok(p)
}

// ---------------------------------------------------------------- output

/// Write the interpretation and remove floating-point noise from the numbers.
fn finish(mut r: Report, decimals: Option<usize>) -> Report {
    r.interpretation = interpret(&r);
    let tidy = |v: f64| decimals.map_or_else(|| clean(v, 15) + 0.0, |d| round_to(v, d));
    r.estimate = tidy(r.estimate);
    for v in [&mut r.lower, &mut r.upper, &mut r.margin_of_error] {
        *v = v.map(tidy);
    }
    for v in [&mut r.sd, &mut r.standard_error] {
        *v = v.map(|s| clean(s, 15));
    }
    r.critical_value = r.critical_value.map(|c| clean(c, 10));
    for (_, l) in &mut r.all_methods {
        l.lower = l.lower.map(tidy);
        l.upper = l.upper.map(tidy);
    }
    r
}

/// A value on the scale of the estimate: "9.26", or "0.4500 (45.00%)".
fn value(r: &Report, v: f64) -> String {
    if r.kind == "mean" {
        r.style.show(v)
    } else {
        format!("{} ({})", r.style.show(v), r.style.show_percent(v))
    }
}

fn range(r: &Report) -> String {
    match (r.side, r.lower, r.upper) {
        ("lower", Some(lo), _) => format!("at least {}", value(r, lo)),
        ("upper", _, Some(hi)) => format!("at most {}", value(r, hi)),
        (_, Some(lo), Some(hi)) => format!("{} to {}", value(r, lo), value(r, hi)),
        _ => String::new(),
    }
}

fn interpret(r: &Report) -> String {
    let what = if r.kind == "mean" { "population mean" } else { "population proportion" };
    let range = range(r);
    let range = if r.side == "two-sided" {
        format!("between {}", range.replacen(" to ", " and ", 1))
    } else {
        range
    };
    format!("With {}% confidence, the {what} is {range}.", r.confidence)
}

/// The plain-text report shown on the page.
pub fn report(r: &Report) -> String {
    let title = match r.side {
        "lower" => "lower confidence bound",
        "upper" => "upper confidence bound",
        _ => "confidence interval",
    };
    let mut out = vec![
        format!("{}% {title} for the {}: {}", r.confidence, r.kind, range(r)),
        String::new(),
        r.interpretation.clone(),
        String::new(),
    ];
    if r.kind == "mean" {
        out.push(format!("Sample mean: {}", value(r, r.estimate)));
        out.push(format!("Sample size: {}", r.n));
        if let Some(sd) = r.sd {
            let name = if r.method == "t" { "Sample standard deviation" } else { "Population standard deviation" };
            out.push(format!("{name}: {}", short(sd)));
        }
    } else {
        let x = r.successes.unwrap_or(0.0);
        out.push(format!("Sample proportion: {}, {x} of {}", value(r, r.estimate), r.n));
    }
    out.push(format!("Method: {}", r.method_label));
    if let Some(se) = r.standard_error {
        out.push(format!("Standard error: {}", short(se)));
    }
    if let Some(c) = r.critical_value {
        match r.degrees_of_freedom {
            Some(df) => out.push(format!("Critical value: t = {c:.4} with {df} degrees of freedom")),
            None => out.push(format!("Critical value: z = {c:.4}")),
        }
    }
    if let Some(m) = r.margin_of_error {
        out.push(format!("Margin of error: {}{}", if r.side == "two-sided" { "±" } else { "" }, r.style.show(m)));
    }
    if !r.all_methods.is_empty() {
        out.push(String::new());
        out.push("All methods:".into());
        for (m, l) in &r.all_methods {
            let (lo, hi) = (l.lower.unwrap_or(0.0), l.upper.unwrap_or(1.0));
            out.push(format!("  {}: {} to {}", m.label(), r.style.show(lo), r.style.show(hi)));
        }
    }
    for note in &r.notes {
        out.push(String::new());
        out.push(format!("Note: {note}"));
    }
    out.join("\n")
}
