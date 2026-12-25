//! probability-calc core: probabilities and quantiles of the normal, binomial,
//! Poisson, t, chi-square and F distributions. Shared by the chat block, the CLI
//! and the page.

mod dist;
mod input;
mod picture;
mod special;
#[cfg(test)]
mod reference;
#[cfg(test)]
mod tests;

use dist::{Dist, Prob};
pub use input::MAX_CHARS;

pub const DISTRIBUTIONS: [&str; 6] = ["normal", "binomial", "poisson", "t", "chi-square", "f"];
pub const FINDS: [&str; 12] = [
    "auto",
    "at-most",
    "less-than",
    "at-least",
    "more-than",
    "exactly",
    "between",
    "two-tailed",
    "density",
    "quantile",
    "upper-quantile",
    "two-tailed-quantile",
];
/// Largest n, Poisson mean and degrees of freedom.
pub const MAX_SIZE: f64 = 1e9;
pub const MIN_DF: f64 = 0.1;
/// Largest size of x, mean and sd for the continuous distributions.
const MAX_ABS: f64 = 1e100;
/// Largest size of x for counts, where every whole number is still exact.
const MAX_COUNT: f64 = 1e15;

/// All fields as text; empty means not given.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input<'a> {
    pub distribution: &'a str,
    pub find: &'a str,
    pub x: &'a str,
    pub x2: &'a str,
    pub probability: &'a str,
    pub mean: &'a str,
    pub sd: &'a str,
    pub n: &'a str,
    pub p: &'a str,
    pub df: &'a str,
    pub df2: &'a str,
}

/// One probability in the result.
#[derive(Clone, Debug)]
pub struct Line {
    pub key: &'static str,
    pub label: String,
    pub prob: f64,
    /// Exactly 1, not just rounded to it.
    certain: bool,
    text: String,
}

#[derive(Clone, Copy, Debug)]
pub struct Quantiles {
    pub probability: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub two_tailed: Option<(f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct Report {
    pub answer: String,
    pub find: &'static str,
    pub distribution: String,
    /// The probability, density or quantile asked for. None for
    /// two-tailed-quantile, which has two, and for an infinite density.
    pub value: Option<f64>,
    pub density: Option<f64>,
    pub quantiles: Option<Quantiles>,
    pub lines: Vec<Line>,
    pub mean: Option<f64>,
    pub variance: Option<f64>,
    pub notes: Vec<String>,
    dist: Dist,
    /// Heading above `lines`.
    lines_for: String,
    shaded: Vec<(f64, f64)>,
}

/// Rounded to `digits` significant digits, without trailing zeros.
pub(crate) fn sig(v: f64, digits: usize) -> String {
    if v == 0.0 || !v.is_finite() {
        return if v == 0.0 { "0".into() } else { v.to_string() };
    }
    let trim = |s: &str| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s.to_string() };
    let e = format!("{:.*e}", digits - 1, v);
    let (mantissa, exponent) = e.split_once('e').unwrap_or((&e, "0"));
    let power: i32 = exponent.parse().unwrap_or(0);
    if (-5..15).contains(&power) {
        trim(&format!("{:.*}", (digits as i32 - 1 - power).max(0) as usize, v))
    } else {
        format!("{}e{power}", trim(mantissa))
    }
}

/// An input value as entered, apart from its notation.
fn num(v: f64) -> String {
    sig(v, 15)
}

/// Drop the last digits, which rounding errors can reach.
pub fn round(v: f64) -> f64 {
    format!("{v:.11e}").parse().unwrap_or(v)
}

/// "= 0.95", "= 1 - 2e-12" or "< 1e-300": never 0 or 1 for something that is
/// only close to it.
fn relation(p: Prob, possible: bool) -> String {
    if p.value < 1e-300 && possible {
        return "< 1e-300".into();
    }
    let shown = sig(p.value, 8);
    if shown == "1" && p.rest > 0.0 {
        return format!("= 1 - {}", sig(p.rest, 4));
    }
    format!("= {shown}")
}

struct Param {
    name: &'static str,
    value: Option<f64>,
}

impl Param {
    fn read(name: &'static str, text: &str) -> Result<Self, String> {
        Ok(Param { name, value: input::number(name, text)? })
    }
    fn need(&self, what: &str) -> Result<f64, String> {
        self.value.ok_or_else(|| format!("{} is missing: enter {what}.", self.name))
    }
}

fn degrees(p: &Param, what: &str) -> Result<f64, String> {
    let v = p.need(what)?;
    if (MIN_DF..=MAX_SIZE).contains(&v) {
        Ok(v)
    } else {
        let hint = if v > MAX_SIZE { " For infinite degrees of freedom, a t distribution is the standard normal distribution." } else { "" };
        Err(format!("{} must be from {MIN_DF} to {MAX_SIZE}, but is {}.{hint}", p.name, num(v)))
    }
}

/// The fields that describe a distribution.
fn parameters(distribution: &str) -> &'static [&'static str] {
    match distribution {
        "normal" => &["mean", "sd"],
        "binomial" => &["n", "p"],
        "poisson" => &["mean"],
        "t" | "chi-square" => &["df"],
        "f" => &["df", "df2"],
        _ => &[],
    }
}

/// The fields that `find` reads.
fn questions(find: &str) -> &'static [&'static str] {
    match find {
        "auto" => &["x", "x2", "probability"],
        "between" => &["x", "x2"],
        "quantile" | "upper-quantile" | "two-tailed-quantile" => &["probability"],
        _ => &["x"],
    }
}

/// The fields a choice of distribution and find uses. The page shows only these.
pub fn fields(distribution: &str, find: &str) -> Vec<&'static str> {
    [questions(find), parameters(distribution)].concat()
}

fn read_distribution(i: &Input, notes: &mut Vec<String>) -> Result<(Dist, String), String> {
    let id = i.distribution.trim().to_lowercase();
    let used = parameters(&id);
    if used.is_empty() {
        let problem = if id.is_empty() { "distribution is missing" } else { "Unknown distribution" };
        let meant = match id.as_str() {
            "gaussian" | "gauss" | "z" => " Did you mean normal?",
            "chi2" | "chisq" | "chi-squared" | "chi square" | "chisquare" => " Did you mean chi-square?",
            "student" | "student-t" | "students-t" | "student's t" => " Did you mean t?",
            _ => "",
        };
        return Err(format!("{problem}.{meant} Choose one of: {}.", DISTRIBUTIONS.join(", ")));
    }
    let given = [("mean", i.mean), ("sd", i.sd), ("n", i.n), ("p", i.p), ("df", i.df), ("df2", i.df2)];
    if let Some((name, _)) = given.iter().find(|(name, text)| !text.trim().is_empty() && !used.contains(name)) {
        let hint = match (id.as_str(), *name) {
            ("t", "mean" | "sd") => " Convert the value first: t = (sample mean - expected mean) / standard error, and enter t as x.",
            ("t" | "chi-square", "df2") => " Two degrees of freedom belong to the f distribution.",
            ("poisson", "n" | "p") => " Enter the average count as mean, which is n times p, or use the binomial distribution.",
            _ => "",
        };
        return Err(format!("{name} is not used by the {id} distribution, which takes {}. Remove {name} or change the distribution.{hint}", used.join(" and ")));
    }
    let mean = Param::read("mean", i.mean)?;
    let sd = Param::read("sd", i.sd)?;
    let df = Param::read("df", i.df)?;
    let df2 = Param::read("df2", i.df2)?;
    Ok(match id.as_str() {
        "normal" => {
            let (mean, sd) = match (mean.value, sd.value) {
                (None, None) => {
                    notes.push("mean and sd were not given, so this is the standard normal distribution, with mean 0 and standard deviation 1.".into());
                    (0.0, 1.0)
                }
                (Some(m), Some(s)) => (m, s),
                (Some(_), None) => return Err("sd is missing: enter the standard deviation as well, or leave out both mean and sd for the standard normal distribution.".into()),
                (None, Some(_)) => return Err("mean is missing: enter the mean as well, or leave out both mean and sd for the standard normal distribution.".into()),
            };
            if mean.abs() > MAX_ABS {
                return Err("mean must be between -1e100 and 1e100.".into());
            }
            if !(1e-100..=MAX_ABS).contains(&sd) {
                return Err(format!("sd, the standard deviation, must be above 0 (from 1e-100 to 1e100), but is {}.", num(sd)));
            }
            (Dist::Normal { mean, sd }, format!("Normal distribution, mean = {}, sd = {}", num(mean), num(sd)))
        }
        "binomial" => {
            let n = Param::read("n", i.n)?.need("the number of trials")?;
            if n.fract() != 0.0 || !(1.0..=MAX_SIZE).contains(&n) {
                return Err(format!("n, the number of trials, must be a whole number from 1 to {MAX_SIZE}, but is {}.", num(n)));
            }
            let p = input::probability("p", i.p)?.ok_or("p is missing: enter the chance of success in one trial, such as 0.25, 25% or 1/4.")?;
            if p.rest == 0.0 {
                notes.push("p = 1 was read as 100%, so every trial succeeds. For one percent write 1% or 0.01.".into());
            } else if p.value == 0.0 {
                notes.push("p = 0 means that no trial succeeds.".into());
            }
            (Dist::Binomial { n, p }, format!("Binomial distribution, n = {}, p = {}", num(n), sig(p.value, 12)))
        }
        "poisson" => {
            let mean = mean.need("the average count λ")?;
            if !(1e-100..=MAX_SIZE).contains(&mean) {
                return Err(format!("mean, the average count λ, must be above 0, at least 1e-100, and at most {MAX_SIZE}, but is {}.", num(mean)));
            }
            (Dist::Poisson { mean }, format!("Poisson distribution, mean λ = {}", num(mean)))
        }
        "t" => {
            let df = degrees(&df, "the degrees of freedom")?;
            (Dist::T { df }, format!("Student's t distribution, df = {}", num(df)))
        }
        "chi-square" => {
            let df = degrees(&df, "the degrees of freedom")?;
            (Dist::ChiSquare { df }, format!("Chi-square distribution, df = {}", num(df)))
        }
        _ => {
            let df1 = degrees(&df, "the numerator degrees of freedom")?;
            let df2 = degrees(&df2, "the denominator degrees of freedom")?;
            (Dist::F { df1, df2 }, format!("F distribution, numerator df = {}, denominator df = {}", num(df1), num(df2)))
        }
    })
}

/// Which quantity is asked for, and a complaint about fields it does not use.
fn read_find(i: &Input, notes: &mut Vec<String>) -> Result<&'static str, String> {
    let id = i.find.trim().to_lowercase();
    let find = if id.is_empty() { "auto" } else { *FINDS.iter().find(|f| **f == id).ok_or_else(|| format!("Unknown value for find. Choose one of: {}.", FINDS.join(", ")))? };
    let [x, x2, probability] = [i.x, i.x2, i.probability].map(|t| !t.trim().is_empty());
    if find == "auto" {
        return match (x, x2, probability) {
            (true, false, false) => {
                notes.push("Read as P(X ≤ x), because only x was given. Set find for another direction.".into());
                Ok("at-most")
            }
            (true, true, false) => Ok("between"),
            (false, false, true) => {
                notes.push("Read as a quantile, with the probability below x, because only a probability was given. Set find to upper-quantile or two-tailed-quantile for the others.".into());
                Ok("quantile")
            }
            (false, true, false) => Err("x is missing: enter the lower end of the range as x and the upper end as x2.".into()),
            (_, _, true) => Err("Both a value and a probability were given. Enter x to get a probability, or probability to get a value, not both.".into()),
            (false, false, false) => Err("Enter x to get a probability, or probability to get a value (quantile).".into()),
        };
    }
    if find.ends_with("quantile") {
        if x || x2 {
            return Err(format!("find is {find}, which calculates x from probability. Remove {}, or choose another find.", if x { "x" } else { "x2" }));
        }
    } else if probability {
        return Err(format!("find is {find}, which calculates a probability from x. Remove probability, or set find to quantile."));
    } else if x2 && find != "between" {
        return Err(format!("find is {find}, which uses only x. Remove x2, or set find to between."));
    }
    Ok(find)
}

fn read_value(name: &'static str, text: &str, d: &Dist, what: &str) -> Result<f64, String> {
    let v = Param::read(name, text)?.need(what)?;
    if d.discrete() {
        if v.fract() != 0.0 {
            let (below, above) = (num(v.floor()), num(v.ceil()));
            return Err(format!("{name} must be a whole number, because this distribution counts things, but is {}. Use {below} or {above}: P(X ≤ {below}) and P(X < {above}) are the same.", num(v)));
        }
        if v.abs() > MAX_COUNT {
            return Err(format!("{name} must be between -1e15 and 1e15 for a count."));
        }
    } else if v.abs() > MAX_ABS {
        return Err(format!("{name} must be between -1e100 and 1e100."));
    }
    Ok(v)
}

/// `possible` and `rest_possible` say whether the event and its opposite can
/// happen at all, which a probability rounded to 0 does not show.
fn line(key: &'static str, label: String, p: Prob, possible: bool, rest_possible: bool) -> Line {
    Line { key, text: format!("{label} {}", relation(p, possible)), label, prob: round(p.value), certain: p.value > 0.0 && !rest_possible && p.rest == 0.0 }
}

/// All probabilities around one value.
fn lines_at(d: &Dist, x: f64) -> Vec<Line> {
    let (min, max) = d.support();
    let v = num(x);
    let at_most = d.at_most(x);
    if d.discrete() {
        let below = d.less_than(x);
        return vec![
            line("exactly", format!("P(X = {v})"), d.exactly(x), min <= x && x <= max, min != x || x != max),
            line("less_than", format!("P(X < {v})"), below, x > min, x <= max),
            line("at_most", format!("P(X ≤ {v})"), at_most, x >= min, x < max),
            line("more_than", format!("P(X > {v})"), at_most.not(), x < max, x >= min),
            line("at_least", format!("P(X ≥ {v})"), below.not(), x <= max, x > min),
        ];
    }
    let mut lines = vec![
        line("less_than", format!("P(X < {v})"), at_most, x > min, true),
        line("at_most", format!("P(X ≤ {v})"), at_most, x > min, true),
        line("more_than", format!("P(X > {v})"), at_most.not(), true, x > min),
        line("at_least", format!("P(X ≥ {v})"), at_most.not(), true, x > min),
    ];
    if let (Some(c), Some(p)) = (d.center(), d.two_tailed(x)) {
        let distance = sig((x - c).abs(), 12);
        let from = match c {
            c if c == 0.0 => "X".into(),
            c if c < 0.0 => format!("X + {}", num(-c)),
            c => format!("X - {}", num(c)),
        };
        lines.push(line("two_tailed", format!("P(|{from}| ≥ {distance})"), p, true, x != c));
    }
    lines
}

/// All probabilities around a range.
fn lines_between(d: &Dist, a: f64, b: f64) -> Vec<Line> {
    let (min, max) = d.support();
    let (va, vb) = (num(a), num(b));
    let whole = d.between(a, b);
    let mut lines = Vec::new();
    let mut add = |key, label: String, lo: f64, hi: f64| {
        let p = if lo > hi { Prob::new(0.0, 1.0) } else { d.between(lo, hi) };
        lines.push(line(key, label, p, lo <= hi && lo <= max && hi >= min, lo > hi || lo > min || hi < max));
    };
    if d.discrete() {
        add("between", format!("P({va} ≤ X ≤ {vb})"), a, b);
        add("between_exclusive", format!("P({va} < X < {vb})"), a + 1.0, b - 1.0);
        add("above_x_up_to_x2", format!("P({va} < X ≤ {vb})"), a + 1.0, b);
        add("from_x_below_x2", format!("P({va} ≤ X < {vb})"), a, b - 1.0);
    } else {
        lines.push(line("between", format!("P({va} ≤ X ≤ {vb})"), whole, b > min, true));
    }
    lines.push(line("outside", format!("P(X < {va} or X > {vb})"), whole.not(), a > min || b < max, a <= max && b >= min));
    lines
}

pub fn calculate(i: &Input) -> Result<Report, String> {
    let mut notes = Vec::new();
    let (d, name) = read_distribution(i, &mut notes)?;
    let find = read_find(i, &mut notes)?;
    let (mean, variance) = d.moments();
    let mut r = Report {
        answer: String::new(),
        find,
        distribution: name,
        value: None,
        density: None,
        quantiles: None,
        lines: Vec::new(),
        mean: mean.map(round),
        variance: variance.map(round),
        notes,
        dist: d,
        lines_for: String::new(),
        shaded: Vec::new(),
    };
    if find.ends_with("quantile") {
        quantiles(i, &d, &mut r)?;
    } else {
        probabilities(i, &d, &mut r)?;
    }
    if r.lines.iter().any(|l| l.text.ends_with("< 1e-300")) {
        r.notes.push("Probabilities below 1e-300 are too small to calculate; in the JSON result they can be 0.".into());
    }
    Ok(r)
}

fn probabilities(i: &Input, d: &Dist, r: &mut Report) -> Result<(), String> {
    let x = read_value("x", i.x, d, if r.find == "between" { "the lower end of the range" } else { "the value to calculate the probability for" })?;
    let v = num(x);
    let (min, _) = d.support();
    if r.find == "between" {
        let x2 = read_value("x2", i.x2, d, "the upper end of the range")?;
        if x > x2 {
            return Err(format!("x is the lower end of the range and x2 the upper end, but {v} is above {}. Swap them.", num(x2)));
        }
        if x == x2 && !d.discrete() {
            return Err("x and x2 are equal. A range of a continuous distribution needs two different ends.".into());
        }
        r.lines = lines_between(d, x, x2);
        r.lines_for = format!("For {v} to {}", num(x2));
        r.shaded = vec![(x, x2)];
        if d.discrete() {
            r.notes.push(format!("Both ends are included: {v} and {} count. The versions without them are listed.", num(x2)));
        }
        outside_support(d, r, x.min(x2), x2);
    } else {
        r.lines = lines_at(d, x);
        r.lines_for = format!("For x = {v}");
        outside_support(d, r, x, x);
        if !d.discrete() {
            let f = d.density(x);
            r.density = f.is_finite().then(|| round(f));
            let text = if f == 0.0 && min < x { "< 1e-300".into() } else if f.is_infinite() { "is infinite".into() } else { format!("= {}", sig(f, 8)) };
            r.lines_for = format!("For x = {v} (density f({v}) {text})");
            if r.find == "density" {
                r.value = r.density;
                r.answer = format!("f({v}) {text} (density, not a probability)");
                return Ok(());
            }
            if r.find == "exactly" {
                r.value = Some(0.0);
                r.answer = format!("P(X = {v}) = 0, as for every single value of a continuous distribution. The density f({v}) {text}");
                return Ok(());
            }
        }
        let inf = f64::INFINITY;
        r.shaded = match r.find {
            "at-most" => vec![(-inf, x)],
            "less-than" => vec![(-inf, if d.discrete() { x - 1.0 } else { x })],
            "at-least" => vec![(x, inf)],
            "more-than" => vec![(if d.discrete() { x + 1.0 } else { x }, inf)],
            "two-tailed" => {
                let c = d.center().ok_or("two-tailed is only defined here for the normal and t distributions, which are symmetric. For a chi-square or F test, the p-value is usually P(X ≥ x): set find to at-least. For counts, choose at-most, at-least or between.")?;
                let distance = (x - c).abs();
                vec![(-inf, c - distance), (c + distance, inf)]
            }
            _ => vec![(x, x)],
        };
    }
    let key = match r.find {
        "at-most" => "at_most",
        "less-than" => "less_than",
        "at-least" => "at_least",
        "more-than" => "more_than",
        "two-tailed" => "two_tailed",
        "between" => "between",
        _ => "exactly",
    };
    let found = r.lines.iter().find(|l| l.key == key).ok_or("This probability is not defined for the distribution.")?;
    r.value = Some(found.prob);
    r.answer = found.text.clone();
    let percent = sig(found.prob * 100.0, 6);
    if found.prob >= 1e-6 && (percent != "100" || found.certain) {
        r.answer += &format!(" ({percent}%)");
    }
    if r.find == "exactly" || r.find == "density" {
        // The same number under both names, because a PMF is often called a PDF.
        r.density = r.value;
    }
    Ok(())
}

fn outside_support(d: &Dist, r: &mut Report, lo: f64, hi: f64) {
    let (min, max) = d.support();
    if lo < min && min == 0.0 {
        r.notes.push("Values below 0 are impossible in this distribution.".into());
    }
    if let Dist::Binomial { n, .. } = d {
        if hi > *n && max > 0.0 {
            r.notes.push(format!("More than {} successes are impossible in {0} trials.", num(*n)));
        }
    }
}

fn quantiles(i: &Input, d: &Dist, r: &mut Report) -> Result<(), String> {
    let p = input::probability("probability", i.probability)?.ok_or("probability is missing: enter the area in the tail, such as 0.05, 5% or 1/20.")?;
    if p.value == 0.0 || p.rest == 0.0 {
        return Err("probability must be above 0 and below 1 to find a value. If you mean one percent, write 1% or 0.01.".into());
    }
    let half = p.value / 2.0;
    let q = Quantiles {
        probability: p.value,
        lower: d.quantile(p).map(round),
        upper: d.quantile(p.not()).map(round),
        two_tailed: d.quantile(Prob::new(half, 1.0 - half)).zip(d.quantile(Prob::new(1.0 - half, half))).map(|(a, b)| (round(a), round(b))),
    };
    r.quantiles = Some(q);
    let (shown, half) = (sig(p.value, 12), sig(half, 12));
    let too_far = || "The value is too large or too close to 0 to be calculated (outside 1e-150 to 1e150). Use a less extreme probability or more degrees of freedom.".to_string();
    let inf = f64::INFINITY;
    let step = if d.discrete() { 1.0 } else { 0.0 };
    let single = |v: f64| if d.discrete() { num(v) } else { sig(v, 8) };
    let at = match r.find {
        "two-tailed-quantile" => {
            let (a, b) = q.two_tailed.ok_or_else(too_far)?;
            r.shaded = vec![(-inf, a - step), (b + step, inf)];
            r.answer = if d.discrete() {
                r.lines = lines_between(d, a, b);
                r.lines_for = format!("For {} to {}", num(a), num(b));
                format!("x = {} and {}: at most {half} lies below the first and at most {half} above the second", single(a), single(b))
            } else {
                format!("x = {} and {}, with {half} below the first and {half} above the second", single(a), single(b))
            };
            None
        }
        "quantile" => {
            let x = q.lower.ok_or_else(too_far)?;
            r.shaded = vec![(-inf, x)];
            r.answer = format!("x = {}, {} {shown}", single(x), if d.discrete() { "the smallest count with P(X ≤ x) ≥" } else { "where P(X ≤ x) =" });
            Some(x)
        }
        _ => {
            let x = q.upper.ok_or_else(too_far)?;
            r.shaded = vec![(x + step, inf)];
            r.answer = format!("x = {}, {} {shown}", single(x), if d.discrete() { "the smallest count with P(X > x) ≤" } else { "where P(X > x) =" });
            if d.discrete() {
                r.notes.push(format!("For a test that rejects at x or more, the critical count is {}: the smallest c with P(X ≥ c) ≤ {shown}.", num(x + 1.0)));
            }
            Some(x)
        }
    };
    if let Some(x) = at {
        r.value = Some(x);
        if d.discrete() {
            r.lines = lines_at(d, x);
            r.lines_for = format!("For x = {}", num(x));
        }
    }
    if d.discrete() {
        r.notes.push("Counts move in steps, so usually no count has exactly this probability. The probabilities that belong to the answer are listed.".into());
    }
    if p.value > 0.5 && r.find != "quantile" {
        let what = if r.find == "upper-quantile" { "above x".to_string() } else { "of both tails together".to_string() };
        r.notes.push(format!("probability is the area {what}, and {shown} is a large one. For a confidence or significance level, enter {} instead.", sig(p.rest, 12)));
    }
    Ok(())
}

impl Report {
    /// The result as text, for the page.
    pub fn text(&self) -> String {
        let mut out = format!("{}\n{}\n", self.answer, self.distribution);
        let show = |v: Option<f64>| v.map_or("undefined".into(), |v| sig(v, 8));
        out += &format!("Mean {}, standard deviation {}\n", show(self.mean), show(self.sd()));
        if let Some(q) = self.quantiles {
            let one = |v: Option<f64>| v.map_or("cannot be calculated".into(), |v| sig(v, if self.dist.discrete() { 15 } else { 8 }));
            let two = q.two_tailed.map_or("cannot be calculated".into(), |(a, b)| format!("{} and {}", one(Some(a)), one(Some(b))));
            out += &format!("\nWith probability {}\nbelow x (quantile): x = {}\nabove x (upper-quantile): x = {}\nsplit over both tails (two-tailed-quantile): x = {two}\n", sig(q.probability, 12), one(q.lower), one(q.upper));
        }
        if !self.lines.is_empty() {
            out += &format!("\n{}\n", self.lines_for);
            for l in &self.lines {
                out += &format!("{}\n", l.text);
            }
        }
        if !self.notes.is_empty() {
            out += "\nNotes\n";
            for n in &self.notes {
                out += &format!("- {n}\n");
            }
        }
        out.trim_end().to_string()
    }

    /// Standard deviation of the distribution.
    pub fn sd(&self) -> Option<f64> {
        match self.dist {
            Dist::Normal { sd, .. } => Some(sd),
            _ => self.dist.moments().1.map(|v| round(v.sqrt())),
        }
    }
}
