//! gizza-ai/descriptive-stats core — descriptive statistics for a list of numbers:
//! count, sum, mean, median, mode, variance & standard deviation (population and
//! sample), quartiles (Q1/Q3/IQR), min, max, range. Computed exactly and rounded once.

mod parse;
#[cfg(test)]
mod tests;

use num_bigint::{BigInt, BigUint, Sign};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Stats {
    pub count: usize,
    pub sum: f64,
    pub mean: f64,
    pub median: f64,
    /// Most frequent value(s); empty when every value is unique.
    pub mode: Vec<f64>,
    pub min: f64,
    pub max: f64,
    pub range: f64,
    pub q1: f64,
    pub q3: f64,
    pub iqr: f64,
    /// Population variance / standard deviation (divide by N).
    pub variance_population: f64,
    pub std_dev_population: f64,
    /// Sample variance / standard deviation (divide by N-1); omitted when count < 2.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variance_sample: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub std_dev_sample: Option<f64>,
}

/// The inputs as exact integers: each value is `ints[i] / 10^scale`. Built from
/// the shortest decimal form of each f64, so 0.1 is one tenth and sums carry no
/// binary rounding noise.
struct Exact {
    /// Sorted ascending.
    ints: Vec<BigInt>,
    scale: u32,
}

impl Exact {
    fn new(sorted: &[f64]) -> Exact {
        let parts: Vec<(i64, i32)> = sorted
            .iter()
            .map(|v| {
                // "-1.25e-3" → (-125, -5); an f64 has at most 17 digits here.
                let text = format!("{v:e}");
                let (mantissa, exponent) = text.split_once('e').expect("LowerExp has an exponent");
                let decimals = mantissa.split_once('.').map_or(0, |(_, f)| f.len() as i32);
                let digits = mantissa.replace('.', "").parse().expect("17 digits fit in i64");
                (digits, exponent.parse::<i32>().expect("small exponent") - decimals)
            })
            .collect();
        let lowest = parts.iter().map(|p| p.1).min().unwrap_or(0).min(0);
        let highest = parts.iter().map(|p| p.1).max().unwrap_or(0);
        let mut powers = vec![BigInt::from(1)];
        for i in 0..(highest - lowest).max(0) as usize {
            powers.push(&powers[i] * 10);
        }
        Exact {
            ints: parts.iter().map(|&(d, e)| &powers[(e - lowest) as usize] * d).collect(),
            scale: -lowest as u32,
        }
    }

    /// Four times the linear-interpolation quartile (numpy default), `q` in 0..=4.
    fn quartile_x4(&self, q: usize) -> BigInt {
        let rank = (self.ints.len() - 1) * q;
        let (lo, part) = (rank / 4, rank % 4);
        let hi = lo + usize::from(part > 0);
        &self.ints[lo] * (4 - part) + &self.ints[hi] * part
    }
}

/// Decimal places that keep 6 significant digits of `num / den`, never fewer
/// than 6 places.
fn places(num: &BigInt, den: &BigInt) -> u32 {
    if num.sign() == Sign::NoSign {
        return 6;
    }
    let digits = |v: &BigInt| v.magnitude().to_string().len() as i64;
    // floor(log10(|num / den|)) is this or one less.
    let mut magnitude = digits(num) - digits(den);
    let (n, d) = (num.magnitude(), den.magnitude());
    let below = if magnitude >= 0 {
        *n < d * BigUint::from(10u8).pow(magnitude as u32)
    } else {
        n * BigUint::from(10u8).pow(-magnitude as u32) < *d
    };
    if below {
        magnitude -= 1;
    }
    (5 - magnitude).max(6) as u32
}

/// `num / den` (den > 0) rounded half away from zero to `places` decimals.
fn rounded(name: &str, num: &BigInt, den: &BigInt, places: u32) -> Result<f64, String> {
    let scaled = num.magnitude() * BigUint::from(10u8).pow(places) * 2u8 + den.magnitude();
    let digits = scaled / (den.magnitude() * 2u8);
    let sign = if num.sign() == Sign::Minus && digits != BigUint::ZERO { "-" } else { "" };
    let v: f64 = format!("{sign}{digits}e-{places}").parse().expect("a decimal number");
    if v.is_infinite() {
        return Err(format!(
            "the {name} is too large to represent (over about 1.8e308) — divide all the numbers by the same factor and try again"
        ));
    }
    if digits != BigUint::ZERO && !v.is_normal() {
        return Err(format!(
            "the {name} is too close to zero to represent (under about 2.2e-308) — multiply all the numbers by the same factor and try again"
        ));
    }
    Ok(v)
}

/// Compute descriptive statistics from a text list of numbers.
pub fn describe(text: &str) -> Result<Stats, String> {
    let mut nums = parse::parse_numbers(text)?;
    nums.sort_by(f64::total_cmp);
    let data = Exact::new(&nums);
    let ints = &data.ints;
    let n = ints.len();
    let unit = BigInt::from(10).pow(data.scale);
    let sum: BigInt = ints.iter().sum();
    let range = &ints[n - 1] - &ints[0];

    // Values on the scale of the data also keep enough places to tell close
    // inputs apart: 1.0000001 and 1.0000003 must not both print as 1.
    let spread = places(&range, &unit);
    let value = |name: &str, num: &BigInt, divisor: usize| {
        let den = &unit * divisor;
        rounded(name, num, &den, spread.max(places(num, &den)))
    };

    // Mode: highest frequency; empty if all values appear once.
    let runs: Vec<&[BigInt]> = ints.chunk_by(|a, b| a == b).collect();
    let max_freq = runs.iter().map(|r| r.len()).max().unwrap_or(1);
    let mode = if max_freq <= 1 {
        Vec::new()
    } else {
        runs.iter()
            .filter(|r| r.len() == max_freq)
            .map(|r| value("mode", &r[0], 1))
            .collect::<Result<_, _>>()?
    };

    // n² times the population variance: n·Σx² − (Σx)².
    let squares: BigInt = ints.iter().map(|x| x * x).sum();
    let spread_sq = squares * n - &sum * &sum;
    let unit_sq = &unit * &unit;
    let variance = |divisor: usize| -> Result<(f64, f64), String> {
        let den = &unit_sq * n * divisor;
        let v = rounded("variance", &spread_sq, &den, places(&spread_sq, &den))?;
        // Root of the variance to 20 more places, so rounding happens once.
        let sd_places = places(&spread_sq, &den) + 20;
        let sd = (&spread_sq * BigInt::from(100).pow(sd_places) / &den).sqrt();
        let sd_den = BigInt::from(10).pow(sd_places);
        Ok((v, rounded("standard deviation", &sd, &sd_den, places(&sd, &sd_den))?))
    };
    let (variance_population, std_dev_population) = variance(n)?;
    let (variance_sample, std_dev_sample) = if n >= 2 {
        let (v, sd) = variance(n - 1)?;
        (Some(v), Some(sd))
    } else {
        (None, None)
    };

    let (q1, q3) = (data.quartile_x4(1), data.quartile_x4(3));
    Ok(Stats {
        count: n,
        sum: value("sum", &sum, 1)?,
        mean: value("mean", &sum, n)?,
        median: value("median", &data.quartile_x4(2), 4)?,
        mode,
        min: value("minimum", &ints[0], 1)?,
        max: value("maximum", &ints[n - 1], 1)?,
        range: value("range", &range, 1)?,
        q1: value("first quartile", &q1, 4)?,
        q3: value("third quartile", &q3, 4)?,
        iqr: value("interquartile range", &(q3 - q1), 4)?,
        variance_population,
        std_dev_population,
        variance_sample,
        std_dev_sample,
    })
}

/// Plain digits for everyday sizes, exponent form where they would be a long
/// run of zeros.
fn show(v: f64) -> String {
    if v != 0.0 && !(1e-6..1e21).contains(&v.abs()) {
        format!("{v:e}")
    } else {
        v.to_string()
    }
}

/// Human-readable summary (used by the page).
pub fn summary(text: &str) -> Result<String, String> {
    let s = describe(text)?;
    let mode = if s.mode.is_empty() {
        "none (all unique)".to_string()
    } else {
        s.mode.iter().map(|&m| show(m)).collect::<Vec<_>>().join(", ")
    };
    Ok(format!(
        "count: {}\nsum: {}\nmean: {}\nmedian: {}\nmode: {}\nmin: {}\nmax: {}\nrange: {}\nQ1: {}\nQ3: {}\nIQR: {}\nvariance (pop): {}\nstd dev (pop): {}\nvariance (sample): {}\nstd dev (sample): {}",
        s.count, show(s.sum), show(s.mean), show(s.median), mode, show(s.min), show(s.max), show(s.range),
        show(s.q1), show(s.q3), show(s.iqr), show(s.variance_population), show(s.std_dev_population),
        s.variance_sample.map(show).unwrap_or_else(|| "n/a".into()),
        s.std_dev_sample.map(show).unwrap_or_else(|| "n/a".into()),
    ))
}
