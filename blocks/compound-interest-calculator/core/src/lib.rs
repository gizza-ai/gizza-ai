//! compound-interest-calculator core — pure future-value math, shared by the
//! chat skill block and the standalone web page. No wafer/wasm-bindgen deps.
//!
//! Computes the future value of an initial principal that grows with compound
//! interest, plus the future value of optional regular contributions (an
//! annuity). Any combination of compounding frequency and contribution
//! frequency is supported by first reducing the nominal annual rate to an
//! effective annual rate (EAR):
//!
//! - `EAR = (1 + r/n)^n - 1`   for periodic compounding (`n` periods/yr), or
//! - `EAR = e^r - 1`            for continuous compounding, where `r = rate/100`.
//!
//! Principal grows by `(1 + EAR)^t` over `t = years + months/12`. Contributions
//! are discrete: only the `k` deposits that fall inside the term count. They use
//! the annuity future-value at an equivalent contribution-period rate
//! `i_c = (1 + EAR)^(1/m) - 1` (`m` = contribution periods/yr), and the result
//! then grows for the time between the last deposit and the end of the term.
//! A zero rate falls back to `PMT * k`.
//!
//! Withdrawals (negative contributions) stop when a balance that started at zero
//! or above is used up; the last one pays out whatever is left.
//!
//! All math is `f64`; money is rounded to 2 decimals and rates to 4 decimals.

use serde::Serialize;

/// One row of the year-by-year growth schedule.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct YearRow {
    /// Elapsed years at this row (whole years, plus a final fractional row when
    /// the term includes extra months).
    pub year: f64,
    /// Account balance at the end of this period (money, 2 dp).
    pub balance: f64,
    /// Total contributed so far, excluding the initial principal (money, 2 dp).
    pub contributions_to_date: f64,
    /// Interest earned so far (money, 2 dp).
    pub interest_to_date: f64,
}

/// Structured compound-interest result.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CompoundResult {
    /// Value of the account at the end of the term (money, 2 dp).
    pub future_value: f64,
    /// The initial principal echoed back (money, 2 dp).
    pub principal: f64,
    /// Sum of the contributions made within the term, excluding principal
    /// (money, 2 dp; negative when contributions are withdrawals).
    pub total_contributions: f64,
    /// Future value minus principal minus total contributions (money, 2 dp).
    pub total_interest: f64,
    /// Effective annual rate implied by the nominal rate + compounding, as a
    /// percentage (4 dp).
    pub effective_annual_rate: f64,
    /// Years for the principal alone to double at the effective rate, or `null`
    /// when the rate is zero or negative (4 dp).
    pub years_to_double: Option<f64>,
    /// Total term in years (`years + months/12`).
    pub years: f64,
    /// Per-year growth schedule (capped — see [`MAX_SCHEDULE_ROWS`]).
    pub schedule: Vec<YearRow>,
    /// Human-readable one-line summary.
    pub summary: String,
}

/// Cap on the number of schedule rows returned, so a 1000-year term can't emit
/// a huge JSON blob. The final term boundary is always the last row.
pub const MAX_SCHEDULE_ROWS: usize = 121;

/// Hard cap on the term to keep the closed-form powers well-behaved.
pub const MAX_YEARS: f64 = 1000.0;

/// All optional inputs. Each field is `None` when unset; [`compute`] applies the
/// documented default for any `None`, so every surface (chat, CLI, page) funnels
/// through the same defaults + validation.
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    /// Initial principal / starting balance. Default 1000.
    pub principal: Option<f64>,
    /// Nominal annual interest rate as a percent (e.g. 5 for 5%). Default 5.
    pub annual_rate: Option<f64>,
    /// Whole/partial years in the term. Default 10.
    pub years: Option<f64>,
    /// Additional months added to `years`. Default 0.
    pub months: Option<f64>,
    /// Compounding frequency keyword. Default "monthly".
    pub compounding: Option<String>,
    /// Regular contribution amount per contribution period (negative =
    /// withdrawal). Default 0.
    pub contribution: Option<f64>,
    /// Contribution frequency keyword. Default "monthly".
    pub contribution_frequency: Option<String>,
    /// "end" (ordinary annuity) or "start" (annuity-due). Default "end".
    pub contribution_timing: Option<String>,
}

fn r2(x: f64) -> f64 {
    let cents = x * 100.0;
    if !cents.is_finite() {
        return x; // far too large to have cents
    }
    cents.round() / 100.0 + 0.0 // `+ 0.0` turns -0.0 into 0.0
}

fn r4(x: f64) -> f64 {
    let scaled = x * 10_000.0;
    if !scaled.is_finite() {
        return x;
    }
    scaled.round() / 10_000.0 + 0.0
}

/// Format a money value with thousands separators and two decimals for the
/// summary line (e.g. `12345.6` → `12,345.60`). Amounts whose cents don't fit
/// a `u128` use the same exponent form as the JSON fields.
fn money(v: f64) -> String {
    let v = r2(v);
    if v.abs() >= 1e36 {
        return format!("{v:e}");
    }
    let neg = v < 0.0;
    let cents = (v.abs() * 100.0).round() as u128;
    let whole = cents / 100;
    let frac = cents % 100;
    let digits = whole.to_string();
    let mut grouped = String::new();
    let bytes = digits.as_bytes();
    for (idx, ch) in bytes.iter().enumerate() {
        if idx > 0 && (bytes.len() - idx) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(*ch as char);
    }
    format!("{}{}.{:02}", if neg { "-" } else { "" }, grouped, frac)
}

/// Compounding periods per year for a keyword; `None` = continuous.
fn compounding_periods(kw: &str) -> Result<Option<f64>, String> {
    let n = match normalize(kw).as_str() {
        "annually" | "yearly" | "annual" => 1.0,
        "semiannually" | "semiannual" | "halfyearly" | "biannually" => 2.0,
        "quarterly" => 4.0,
        "monthly" => 12.0,
        "weekly" => 52.0,
        "daily" => 365.0,
        "continuously" | "continuous" => return Ok(None),
        other => {
            return Err(format!(
                "unknown compounding '{other}'. Supported: annually, semiannually, \
                 quarterly, monthly, weekly, daily, continuously"
            ))
        }
    };
    Ok(Some(n))
}

/// Contribution periods per year for a keyword.
fn contribution_periods(kw: &str) -> Result<f64, String> {
    let m = match normalize(kw).as_str() {
        "annually" | "yearly" | "annual" => 1.0,
        "semiannually" | "semiannual" | "halfyearly" | "biannually" => 2.0,
        "quarterly" => 4.0,
        "monthly" => 12.0,
        "biweekly" | "fortnightly" => 26.0,
        "weekly" => 52.0,
        other => {
            return Err(format!(
                "unknown contribution_frequency '{other}'. Supported: annually, \
                 semiannually, quarterly, monthly, biweekly, weekly"
            ))
        }
    };
    Ok(m)
}

/// Lowercase and strip spaces/hyphens/underscores so "Semi-Annually",
/// "semi annually" and "semiannually" all normalize the same.
fn normalize(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '_'))
        .collect()
}

/// A deposit due within this many years (under an hour) of the end of the term
/// counts as due exactly then, so a term typed as `1.0833` years still means 13
/// months.
const TERM_TOLERANCE: f64 = 1e-4;

/// The account being modelled: a principal plus equal, discrete contributions.
struct Account {
    principal: f64,
    /// Effective annual rate as a fraction.
    ear: f64,
    /// Contribution per period; negative = withdrawal.
    pmt: f64,
    /// Contribution periods per year.
    m: f64,
    /// Contributions land at the start of each period instead of the end.
    due: bool,
    /// Set once withdrawals use up the balance.
    depleted: Option<Depletion>,
}

struct Depletion {
    /// 1-based number of the withdrawal that empties the account.
    k: f64,
    /// Contributions made by then (zero or negative).
    contributed: f64,
    /// Years from the start until the account is empty.
    at: f64,
}

impl Account {
    /// Whole number of contributions made within the first `t` years.
    fn count(&self, t: f64) -> f64 {
        if self.due {
            ((t - TERM_TOLERANCE) * self.m).ceil().max(1.0)
        } else {
            ((t + TERM_TOLERANCE) * self.m).floor()
        }
    }

    /// Time of contribution number `k` (1-based), in years.
    fn time_of(&self, k: f64) -> f64 {
        (if self.due { k - 1.0 } else { k }) / self.m
    }

    /// Balance at `t` years when `k` contributions have been made by then,
    /// ignoring depletion.
    fn value(&self, t: f64, k: f64) -> f64 {
        let fv_principal = self.principal * (1.0 + self.ear).powf(t);
        if self.pmt == 0.0 || k == 0.0 {
            return fv_principal;
        }
        let i_c = (1.0 + self.ear).powf(1.0 / self.m) - 1.0;
        let annuity = if i_c.abs() < 1e-12 {
            k
        } else {
            ((1.0 + i_c).powf(k) - 1.0) / i_c
        };
        let since_last = t - self.time_of(k);
        let growth = if since_last < 1e-9 {
            1.0
        } else if (since_last - 1.0 / self.m).abs() < 1e-9 {
            1.0 + i_c // exactly one period, without rounding the exponent
        } else {
            (1.0 + self.ear).powf(since_last)
        };
        fv_principal + self.pmt * (annuity * growth)
    }

    /// The first withdrawal within `t` years that the balance can't outlast.
    /// Accounts that start below zero (a debt) have nothing to run out of.
    fn find_depletion(&self, t: f64) -> Option<Depletion> {
        if self.pmt >= 0.0 || self.principal < 0.0 {
            return None;
        }
        for n in 1..=self.count(t) as u32 {
            let k = f64::from(n);
            let left = self.value(self.time_of(k), k);
            if !left.is_finite() {
                return None; // grows without bound
            }
            if left < self.principal * 1e-9 {
                return Some(Depletion {
                    k,
                    // The last withdrawal is short by whatever was missing.
                    contributed: self.pmt * k - left,
                    at: if self.principal == 0.0 {
                        0.0
                    } else {
                        self.time_of(k)
                    },
                });
            }
        }
        None
    }

    /// `(balance, contributed so far)` at `t` years.
    fn at(&self, t: f64) -> (f64, f64) {
        let k = self.count(t);
        match &self.depleted {
            Some(d) if k >= d.k => (0.0, d.contributed),
            _ => (self.value(t, k), self.pmt * k),
        }
    }
}

/// Compute the compound-interest result from the supplied inputs, applying
/// defaults for any unset field. Errors on non-finite numbers, an out-of-range
/// term, or an unknown frequency keyword.
pub fn compute(i: &Inputs) -> Result<CompoundResult, String> {
    let principal = i.principal.unwrap_or(1000.0);
    let rate_pct = i.annual_rate.unwrap_or(5.0);
    let years = i.years.unwrap_or(10.0);
    let months = i.months.unwrap_or(0.0);
    let pmt = i.contribution.unwrap_or(0.0);
    let compounding = i.compounding.clone().unwrap_or_else(|| "monthly".into());
    let contrib_freq = i
        .contribution_frequency
        .clone()
        .unwrap_or_else(|| "monthly".into());
    let timing = i
        .contribution_timing
        .clone()
        .unwrap_or_else(|| "end".into());

    require_finite("principal", principal)?;
    require_finite("annual_rate", rate_pct)?;
    require_finite("years", years)?;
    require_finite("months", months)?;
    require_finite("contribution", pmt)?;
    if years < 0.0 || months < 0.0 {
        return Err("years and months must not be negative".into());
    }

    let t = years + months / 12.0;
    if t <= 0.0 {
        return Err("term must be greater than zero (set years and/or months)".into());
    }
    if t > MAX_YEARS {
        return Err(format!("term must be at most {MAX_YEARS} years"));
    }

    let due = match normalize(&timing).as_str() {
        "end" | "ordinary" => false,
        "start" | "beginning" | "due" => true,
        other => {
            return Err(format!(
                "unknown contribution_timing '{other}'. Supported: end, start"
            ))
        }
    };

    let r = rate_pct / 100.0;
    let ear = match compounding_periods(&compounding)? {
        Some(n) if r < -n => {
            return Err(format!(
                "annual_rate {}% is too low: compounded {}, it would lose more than the \
                 whole balance in one period. Use {}% or higher",
                trim(rate_pct),
                normalize(&compounding),
                trim(-100.0 * n),
            ))
        }
        Some(n) => (1.0 + r / n).powf(n) - 1.0,
        None => r.exp() - 1.0,
    };
    if !ear.is_finite() {
        return Err("annual_rate is too high to calculate — use a lower rate".into());
    }
    let m = contribution_periods(&contrib_freq)?;

    let mut account = Account {
        principal,
        ear,
        pmt,
        m,
        due,
        depleted: None,
    };
    account.depleted = account.find_depletion(t);

    let (future_value, total_contributions) = account.at(t);
    let total_interest = future_value - principal - total_contributions;
    if !(future_value.is_finite() && total_contributions.is_finite() && total_interest.is_finite())
    {
        return Err(
            "the resulting future value overflowed — reduce the term, the rate or the amounts"
                .into(),
        );
    }

    // Years for the principal alone to double at the effective rate.
    let years_to_double = if ear > 0.0 {
        Some(r4((2.0_f64).ln() / (1.0 + ear).ln()))
    } else {
        None
    };

    // Year-by-year schedule at each whole-year boundary, plus a final row at the
    // exact term when it has extra months. Capped at MAX_SCHEDULE_ROWS.
    let mut schedule = Vec::new();
    let whole_years = t.floor() as i64;
    let mut y = 1_i64;
    while y <= whole_years && schedule.len() + 1 < MAX_SCHEDULE_ROWS {
        schedule.push(year_row(&account, y as f64));
        y += 1;
    }
    // Always include the final term boundary (fractional or capped).
    let last_recorded = schedule.last().map(|r| r.year).unwrap_or(0.0);
    if (t - last_recorded).abs() > 1e-9 {
        schedule.push(year_row(&account, t));
    }

    let outcome = match &account.depleted {
        Some(d) if d.at == 0.0 => "runs out immediately".into(),
        Some(d) => format!("runs out after {}", fmt_term(d.at)),
        None => {
            let (from, to) = (r2(principal), r2(future_value));
            let verb = if to > from {
                "grows to"
            } else if to < from {
                "falls to"
            } else {
                "stays at"
            };
            format!("{verb} {}", money(future_value))
        }
    };
    let (moved, direction) = if pmt < 0.0 {
        (-total_contributions, "withdrawn")
    } else {
        (total_contributions, "contributed")
    };
    let summary = format!(
        "{} at {}% compounded {} over {} {} ({} {}, {} interest)",
        money(principal),
        trim(rate_pct),
        normalize(&compounding),
        fmt_term(t),
        outcome,
        money(moved),
        direction,
        money(total_interest),
    );

    Ok(CompoundResult {
        future_value: r2(future_value),
        principal: r2(principal),
        total_contributions: r2(total_contributions),
        total_interest: r2(total_interest),
        effective_annual_rate: r4(ear * 100.0),
        years_to_double,
        years: r4(t),
        schedule,
        summary,
    })
}

fn year_row(account: &Account, t: f64) -> YearRow {
    let (balance, contributed) = account.at(t);
    YearRow {
        year: r4(t),
        balance: r2(balance),
        contributions_to_date: r2(contributed),
        interest_to_date: r2(balance - account.principal - contributed),
    }
}

/// Trim a trailing `.0` from a whole number, keeping real fractions.
fn trim(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{}", r4(v))
    }
}

/// Render a term in years as "10 years", "6 months", or "2 years 1.5 months".
fn fmt_term(t: f64) -> String {
    let total = r2(t * 12.0);
    if total == 0.0 {
        return "less than 0.01 months".into();
    }
    let y = (total / 12.0).floor();
    let mo = r2(total - y * 12.0);
    let years = format!("{y} year{}", plural(y));
    let months = format!("{mo} month{}", plural(mo));
    if mo == 0.0 {
        years
    } else if y == 0.0 {
        months
    } else {
        format!("{years} {months}")
    }
}

fn plural(n: f64) -> &'static str {
    if n == 1.0 {
        ""
    } else {
        "s"
    }
}

fn require_finite(label: &str, v: f64) -> Result<(), String> {
    if !v.is_finite() {
        return Err(format!("{label} must be a finite number"));
    }
    Ok(())
}

/// Same as [`compute`] but returns pretty-printed JSON (for the web page).
pub fn compute_json(i: &Inputs) -> Result<String, String> {
    let res = compute(i)?;
    serde_json::to_string_pretty(&res).map_err(|e| format!("serialization failed: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inp() -> Inputs {
        Inputs::default()
    }

    #[test]
    fn lump_sum_annual_compounding() {
        // 1000 at 5% compounded annually for 10 years = 1000 * 1.05^10.
        let mut i = inp();
        i.principal = Some(1000.0);
        i.annual_rate = Some(5.0);
        i.years = Some(10.0);
        i.months = Some(0.0);
        i.compounding = Some("annually".into());
        i.contribution = Some(0.0);
        let r = compute(&i).unwrap();
        assert_eq!(r.future_value, 1628.89); // 1628.894627...
        assert_eq!(r.total_contributions, 0.0);
        assert_eq!(r.total_interest, 628.89);
        assert_eq!(r.effective_annual_rate, 5.0);
    }

    #[test]
    fn monthly_contributions_ordinary_annuity() {
        // Classic: PV 0, 100/month, 12 monthly-compounded periods at 6% nominal.
        // FV = 100 * ((1.005^12 - 1)/0.005) = 1233.556...
        let mut i = inp();
        i.principal = Some(0.0);
        i.annual_rate = Some(6.0);
        i.years = Some(1.0);
        i.compounding = Some("monthly".into());
        i.contribution = Some(100.0);
        i.contribution_frequency = Some("monthly".into());
        i.contribution_timing = Some("end".into());
        let r = compute(&i).unwrap();
        assert_eq!(r.future_value, 1233.56);
        assert_eq!(r.total_contributions, 1200.0);
        assert_eq!(r.total_interest, 33.56);
    }

    #[test]
    fn annuity_due_beats_ordinary() {
        let mut i = inp();
        i.principal = Some(0.0);
        i.annual_rate = Some(6.0);
        i.years = Some(1.0);
        i.compounding = Some("monthly".into());
        i.contribution = Some(100.0);
        i.contribution_timing = Some("start".into());
        let due = compute(&i).unwrap().future_value;
        i.contribution_timing = Some("end".into());
        let ordinary = compute(&i).unwrap().future_value;
        assert!(
            due > ordinary,
            "due {due} should exceed ordinary {ordinary}"
        );
    }

    #[test]
    fn continuous_compounding_uses_e_rt() {
        // 1000 at 5% continuous for 10y = 1000 * e^0.5 = 1648.72...
        let mut i = inp();
        i.principal = Some(1000.0);
        i.annual_rate = Some(5.0);
        i.years = Some(10.0);
        i.compounding = Some("continuously".into());
        let r = compute(&i).unwrap();
        assert_eq!(r.future_value, 1648.72);
        // EAR of 5% continuous = e^0.05 - 1 = 5.1271%.
        assert_eq!(r.effective_annual_rate, 5.1271);
    }

    #[test]
    fn zero_rate_is_just_deposits() {
        let mut i = inp();
        i.principal = Some(500.0);
        i.annual_rate = Some(0.0);
        i.years = Some(2.0);
        i.contribution = Some(50.0);
        i.contribution_frequency = Some("monthly".into());
        let r = compute(&i).unwrap();
        // 500 + 50*24 = 1700, no interest.
        assert_eq!(r.future_value, 1700.0);
        assert_eq!(r.total_interest, 0.0);
        assert_eq!(r.years_to_double, None);
    }

    #[test]
    fn defaults_apply_when_unset() {
        // All-default: 1000, 5%, 10y, monthly, no contributions.
        let r = compute(&inp()).unwrap();
        // 1000 * (1 + 0.05/12)^120 = 1647.01
        assert_eq!(r.future_value, 1647.01);
        assert!(r.summary.contains("grows to"));
    }

    #[test]
    fn schedule_has_final_and_whole_year_rows() {
        let mut i = inp();
        i.principal = Some(1000.0);
        i.annual_rate = Some(10.0);
        i.years = Some(3.0);
        i.compounding = Some("annually".into());
        let r = compute(&i).unwrap();
        assert_eq!(r.schedule.len(), 3);
        assert_eq!(r.schedule[0].year, 1.0);
        assert_eq!(r.schedule[0].balance, 1100.0);
        assert_eq!(r.schedule[2].balance, 1331.0);
    }

    #[test]
    fn fractional_term_adds_final_row() {
        let mut i = inp();
        i.years = Some(2.0);
        i.months = Some(6.0);
        i.compounding = Some("annually".into());
        i.contribution = Some(0.0);
        let r = compute(&i).unwrap();
        // whole-year rows at 1 and 2, plus a final row at 2.5.
        assert_eq!(r.schedule.len(), 3);
        assert_eq!(r.schedule.last().unwrap().year, 2.5);
        assert_eq!(r.years, 2.5);
    }

    #[test]
    fn schedule_is_capped() {
        let mut i = inp();
        i.years = Some(500.0);
        i.compounding = Some("annually".into());
        let r = compute(&i).unwrap();
        assert!(r.schedule.len() <= MAX_SCHEDULE_ROWS);
        assert_eq!(r.schedule.last().unwrap().year, 500.0);
    }

    #[test]
    fn negative_contribution_is_withdrawal() {
        let mut i = inp();
        i.principal = Some(10000.0);
        i.annual_rate = Some(4.0);
        i.years = Some(1.0);
        i.compounding = Some("monthly".into());
        i.contribution = Some(-100.0);
        i.contribution_frequency = Some("monthly".into());
        let r = compute(&i).unwrap();
        assert_eq!(r.total_contributions, -1200.0);
        assert!(r.future_value < 10000.0);
    }

    #[test]
    fn unknown_compounding_errors() {
        let mut i = inp();
        i.compounding = Some("hourly".into());
        let err = compute(&i).unwrap_err();
        assert!(err.contains("unknown compounding"), "{err}");
    }

    #[test]
    fn unknown_frequency_errors() {
        let mut i = inp();
        i.contribution = Some(10.0);
        i.contribution_frequency = Some("hourly".into());
        let err = compute(&i).unwrap_err();
        assert!(err.contains("unknown contribution_frequency"), "{err}");
    }

    #[test]
    fn zero_term_errors() {
        let mut i = inp();
        i.years = Some(0.0);
        i.months = Some(0.0);
        let err = compute(&i).unwrap_err();
        assert!(err.contains("term must be greater than zero"), "{err}");
    }

    #[test]
    fn negative_term_errors() {
        let mut i = inp();
        i.years = Some(-1.0);
        let err = compute(&i).unwrap_err();
        assert!(err.contains("must not be negative"), "{err}");
    }

    #[test]
    fn nonfinite_principal_errors() {
        let mut i = inp();
        i.principal = Some(f64::NAN);
        let err = compute(&i).unwrap_err();
        assert!(err.contains("finite"), "{err}");
    }

    #[test]
    fn frequency_keywords_are_normalized() {
        let mut i = inp();
        i.compounding = Some("Semi-Annually".into());
        i.contribution = Some(0.0);
        let r = compute(&i).unwrap();
        // EAR of 5% semiannual = (1.025)^2 - 1 = 5.0625%.
        assert_eq!(r.effective_annual_rate, 5.0625);
    }

    #[test]
    fn json_round_trips() {
        let json = compute_json(&inp()).unwrap();
        assert!(json.contains("\"future_value\""));
        assert!(json.contains("\"schedule\""));
        assert!(json.contains("\"effective_annual_rate\""));
    }

    /// Inputs at 5% compounded monthly unless changed by the caller.
    fn plan(principal: f64, years: f64, months: f64, pmt: f64, freq: &str, timing: &str) -> Inputs {
        Inputs {
            principal: Some(principal),
            years: Some(years),
            months: Some(months),
            contribution: Some(pmt),
            contribution_frequency: Some(freq.into()),
            contribution_timing: Some(timing.into()),
            ..inp()
        }
    }

    // Unless noted, the expected amounts below come from a separate Python
    // program that steps through the term one deposit at a time in 50-digit
    // decimal arithmetic, without using the annuity formula.

    #[test]
    fn only_whole_deposits_within_the_term_count() {
        // By hand: 6000 * (1.07^10 - 1) / 0.07 * 1.07^0.5 for the first.
        for (timing, deposited, fv) in [("end", 60000.0, 85751.07), ("start", 66000.0, 97960.09)] {
            let mut i = plan(0.0, 10.0, 6.0, 6000.0, "annually", timing);
            i.annual_rate = Some(7.0);
            i.compounding = Some("annually".into());
            let r = compute(&i).unwrap();
            assert_eq!(
                (r.total_contributions, r.future_value),
                (deposited, fv),
                "{timing}"
            );
            let last = r.schedule.last().unwrap();
            assert_eq!(
                (last.contributions_to_date, last.balance),
                (deposited, fv),
                "{timing}"
            );
        }
        for (i, deposited, fv) in [
            // 6000 * (1 + 0.05/12)^6
            (
                plan(0.0, 0.0, 6.0, 6000.0, "annually", "start"),
                6000.0,
                6151.57,
            ),
            (plan(0.0, 0.0, 6.0, 6000.0, "annually", "end"), 0.0, 0.0),
            (
                plan(1000.0, 5.0, 1.0, 250.0, "quarterly", "end"),
                5000.0,
                6955.85,
            ),
            (
                plan(1000.0, 1.0, 1.0, 100.0, "weekly", "end"),
                5600.0,
                6807.81,
            ),
            (
                plan(1000.0, 1.0, 1.0, 100.0, "weekly", "start"),
                5700.0,
                6913.36,
            ),
            (
                plan(1000.0, 1.0, 1.0, 100.0, "monthly", "end"),
                1300.0,
                2388.54,
            ),
        ] {
            let r = compute(&i).unwrap();
            assert_eq!(
                (r.total_contributions, r.future_value),
                (deposited, fv),
                "{i:?}"
            );
        }
    }

    #[test]
    fn rounded_decimal_years_still_reach_the_last_deposit() {
        // 1.0833 years is 13 months to four decimals.
        for (timing, years) in [("end", 1.0833), ("start", 1.0834)] {
            let r = compute(&plan(1000.0, years, 0.0, 100.0, "monthly", timing)).unwrap();
            assert_eq!(r.total_contributions, 1300.0, "{timing}");
        }
    }

    #[test]
    fn withdrawals_stop_when_the_balance_runs_out() {
        let mut i = plan(200_000.0, 30.0, 0.0, -2000.0, "monthly", "end");
        i.annual_rate = Some(4.0);
        let r = compute(&i).unwrap();
        assert_eq!(
            (r.future_value, r.total_contributions, r.total_interest),
            (0.0, -243_684.75, 43_684.75)
        );
        assert_eq!(
            r.summary,
            "200,000.00 at 4% compounded monthly over 30 years runs out after 10 years 2 months \
             (243,684.75 withdrawn, 43,684.75 interest)"
        );
        assert!(r.schedule[9].balance > 0.0);
        for row in &r.schedule[10..] {
            assert_eq!((row.balance, row.contributions_to_date), (0.0, -243_684.75));
        }

        let r = compute(&plan(10_000.0, 10.0, 0.0, -500.0, "monthly", "end")).unwrap();
        assert_eq!((r.future_value, r.total_contributions), (0.0, -10_463.17));
        assert!(
            r.summary.contains("runs out after 1 year 9 months"),
            "{}",
            r.summary
        );
    }

    #[test]
    fn withdrawals_without_interest_pay_out_the_principal() {
        // 300 + 300 + 300 + 100 = 1000: four withdrawals.
        for (timing, when) in [("end", "4 months"), ("start", "3 months")] {
            let mut i = plan(1000.0, 1.0, 0.0, -300.0, "monthly", timing);
            i.annual_rate = Some(0.0);
            let r = compute(&i).unwrap();
            assert_eq!(
                (r.future_value, r.total_contributions, r.total_interest),
                (0.0, -1000.0, 0.0)
            );
            assert!(
                r.summary.contains(&format!("runs out after {when} (")),
                "{}",
                r.summary
            );
        }
    }

    #[test]
    fn withdrawals_from_an_empty_account_pay_nothing() {
        let r = compute(&plan(0.0, 10.0, 0.0, -100.0, "monthly", "end")).unwrap();
        assert_eq!((r.future_value, r.total_contributions), (0.0, 0.0));
        assert!(r.summary.contains("runs out immediately"), "{}", r.summary);
        assert!(!compute_json(&plan(0.0, 1.0, 0.0, -1.0, "monthly", "end"))
            .unwrap()
            .contains("-0.0"));
    }

    #[test]
    fn withdrawals_the_interest_covers_never_run_out() {
        // 120000 * 5% / 12 = 500 a month: the balance stays where it is.
        let r = compute(&plan(120_000.0, 100.0, 0.0, -500.0, "monthly", "end")).unwrap();
        assert_eq!(
            (r.future_value, r.total_contributions),
            (120_000.0, -600_000.0)
        );
        assert!(
            r.summary
                .contains("stays at 120,000.00 (600,000.00 withdrawn"),
            "{}",
            r.summary
        );
    }

    #[test]
    fn a_starting_debt_is_not_treated_as_depleted() {
        // -1000 * (1 + 0.05/12)^120, the mirror of the default lump sum.
        let r = compute(&plan(-1000.0, 10.0, 0.0, 0.0, "monthly", "end")).unwrap();
        assert_eq!(r.future_value, -1647.01);
        // Zero rate: -1000 - 12 * 100.
        let mut i = plan(-1000.0, 1.0, 0.0, -100.0, "monthly", "end");
        i.annual_rate = Some(0.0);
        assert_eq!(compute(&i).unwrap().future_value, -2200.0);
    }

    #[test]
    fn rates_above_20_percent_and_below_zero_work() {
        for (rate, fv, verb) in [
            (24.0, 10_765.16, "grows to"),
            (25.0, 11_873.56, "grows to"),
            (-1.0, 904.80, "falls to"),
        ] {
            let mut i = inp();
            i.annual_rate = Some(rate);
            let r = compute(&i).unwrap();
            assert_eq!(r.future_value, fv);
            assert!(r.summary.contains(verb), "{}", r.summary);
        }
    }

    #[test]
    fn page_example_matches() {
        // ln 2 / (12 * ln(1 + 0.05/12)) = 13.89180...
        assert_eq!(compute(&inp()).unwrap().years_to_double, Some(13.8918));
        let page = include_str!("../../page/content.md");
        assert!(page.contains("\"years_to_double\": 13.8918,"));
    }

    #[test]
    fn term_is_written_in_normalised_years_and_months() {
        // Calendar arithmetic: 12 months make a year.
        for (years, months, text) in [
            (1.0, 18.0, "over 2 years 6 months "),
            (1.5, 7.5, "over 2 years 1.5 months "),
            (0.0, 12.0, "over 1 year "),
            (0.0, 1.0, "over 1 month "),
            (0.0833, 0.0, "over 1 month "),
            (1.99999, 0.0, "over 2 years "),
            (10.0, 6.0, "over 10 years 6 months "),
        ] {
            let r = compute(&plan(1000.0, years, months, 0.0, "monthly", "end")).unwrap();
            assert!(r.summary.contains(text), "{years} {months}: {}", r.summary);
        }
    }

    #[test]
    fn huge_amounts_agree_between_summary_and_fields() {
        let mut i = plan(1000.0, 1000.0, 0.0, 100.0, "weekly", "end");
        i.annual_rate = Some(20.0);
        i.compounding = Some("daily".into());
        let r = compute(&i).unwrap();
        // About 1.844e91.
        assert!((r.future_value / 1.844e91 - 1.0).abs() < 1e-3);
        assert!(r.summary.contains("grows to 1.844"), "{}", r.summary);
        assert!(
            r.summary.contains("e91 (5,200,000.00 contributed"),
            "{}",
            r.summary
        );

        // Too large for cents, but still a number rather than null.
        i.principal = Some(1e308);
        i.annual_rate = Some(0.0);
        i.contribution = Some(0.0);
        assert_eq!(compute(&i).unwrap().future_value, 1e308);
    }

    #[test]
    fn impossible_rates_are_named_in_the_error() {
        for (rate, compounding, lowest) in [
            (-200.0, "annually", "-100%"),
            (-500.0, "semiannually", "-200%"),
        ] {
            let mut i = inp();
            i.annual_rate = Some(rate);
            i.years = Some(1.5);
            i.compounding = Some(compounding.into());
            let err = compute(&i).unwrap_err();
            assert!(
                err.contains("annual_rate") && err.contains("too low"),
                "{err}"
            );
            assert!(err.contains(&format!("Use {lowest} or higher")), "{err}");
        }
        let mut i = inp();
        i.annual_rate = Some(1e308);
        let err = compute(&i).unwrap_err();
        assert!(err.contains("annual_rate is too high"), "{err}");
    }
}
