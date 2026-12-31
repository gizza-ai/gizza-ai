//! percentage-calculator core — pure percentage math, shared by the chat skill
//! block and the standalone web page. No wafer/wasm-bindgen deps.
//!
//! One tool covers the five everyday percentage questions:
//! - `percent_of`        — "what is P% of X?"            (percent, base)
//! - `what_percent`      — "X is what percent of Y?"      (part, whole)
//! - `change`            — "% change from X to Y"         (from, to)
//! - `apply_change`      — "increase/decrease X by P%"     (base, percent)
//! - `percent_of_total`  — "X is what share of a total?"  (value, total)
//!
//! Inputs may be negative; only divisors are required to be non-zero. All math
//! is `f64`. Reported values are rounded to 6 decimal places; one smaller than
//! 0.000001 keeps 6 significant digits, so a non-zero answer never reads as 0.

use serde::Serialize;

/// One named numeric measure of the result (e.g. "result", "absolute_change").
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Measure {
    /// Measure name.
    pub name: String,
    /// The computed value, rounded (see [`round`]).
    pub value: f64,
    /// Unit suffix: "%" for a percentage, "" for a plain number.
    pub unit: String,
}

/// An input value echoed back in the result for transparency.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InputEcho {
    /// Input label (e.g. "percent", "base").
    pub name: String,
    /// The supplied value.
    pub value: f64,
}

/// Structured percentage result.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Percentage {
    /// The canonical mode name (e.g. "percent_of", "change").
    pub mode: String,
    /// The inputs echoed back, in the order they were consumed.
    pub inputs: Vec<InputEcho>,
    /// The primary answer plus any supporting values (e.g. the absolute change).
    pub measures: Vec<Measure>,
    /// Human-readable one-line summary.
    pub summary: String,
}

/// Round to 6 decimals to keep output tidy and deterministic across platforms.
/// Below 0.000001 that would leave 0 or a single digit, so keep 6 significant
/// digits there.
fn round(x: f64) -> f64 {
    let size = x.abs();
    let rounded = if x.fract() == 0.0 {
        // Already whole. Scaling a large value would add noise or overflow.
        x
    } else if size < 1e-6 {
        format!("{x:.5e}").parse().unwrap_or(x)
    } else {
        (x * 1_000_000.0).round() / 1_000_000.0
    };
    rounded + 0.0 // turns -0 into 0
}

/// Remove the binary noise from `d`, a difference of two numbers no larger than
/// `scale`. When they nearly cancel, only the digits that `scale` can carry mean
/// anything: 1000000.0000001 - 1000000 is 0.0000001, not 0.000000100117.
fn without_noise(d: f64, scale: f64) -> f64 {
    if !d.is_finite() || d.abs() >= 1e-6 * scale.max(1.0) {
        return d;
    }
    if d.abs() <= 4.0 * f64::EPSILON * scale {
        return 0.0;
    }
    let decimals = (15.0 - scale.log10().floor()).max(0.0) as usize;
    format!("{d:.decimals$}").parse().unwrap_or(d)
}

fn echo(name: &str, value: f64) -> InputEcho {
    InputEcho {
        name: name.to_string(),
        value,
    }
}

fn measure(name: &str, value: f64, unit: &str) -> Measure {
    Measure {
        name: name.to_string(),
        value: round(value),
        unit: unit.to_string(),
    }
}

/// Validate that a value is a finite number.
fn require_finite(label: &str, v: f64) -> Result<(), String> {
    if !v.is_finite() {
        return Err(format!("{label} must be a finite number"));
    }
    Ok(())
}

/// Validate that a divisor is finite and non-zero; `why` explains the refusal.
fn require_nonzero(label: &str, v: f64, why: &str) -> Result<(), String> {
    require_finite(label, v)?;
    if v == 0.0 {
        return Err(format!(
            "{label} must not be zero (division by zero): {why}"
        ));
    }
    Ok(())
}

/// Refuse an answer that `f64` cannot hold. `is_zero` says whether the exact
/// answer is 0, to tell a real 0 from one that is too small to represent.
fn require_representable(label: &str, v: f64, is_zero: bool) -> Result<(), String> {
    if !v.is_finite() {
        return Err(format!(
            "{label} must be a finite number, but it is too large to calculate; enter smaller numbers"
        ));
    }
    if v == 0.0 && !is_zero {
        return Err(format!(
            "{label} is not zero, but it is too small to calculate; enter larger numbers"
        ));
    }
    Ok(())
}

/// Write a number out: whole numbers as `30` rather than `30.0`, and scientific
/// notation where plain digits would be mostly zeros.
fn plain(v: f64) -> String {
    let size = v.abs();
    if size >= 1e21 || (size < 1e-12 && size > 0.0) {
        let text = format!("{v:.14e}");
        let (digits, exponent) = text.split_once('e').unwrap_or((&text, "0"));
        let digits = digits.trim_end_matches('0').trim_end_matches('.');
        return format!("{digits}e{exponent}");
    }
    format!("{v}")
}

/// Format a computed value for the summary.
fn fmt(v: f64) -> String {
    plain(round(v))
}

/// Format an input for the summary: the number that was entered, not a rounded
/// one, except that binary noise (0.30000000000000004) is dropped.
fn fmt_input(v: f64) -> String {
    let rounded = round(v);
    if (rounded - v).abs() <= 4.0 * f64::EPSILON * v.abs() {
        plain(rounded)
    } else {
        plain(v)
    }
}

/// Text from the user for an error message, cut to a readable length.
fn shown(text: &str) -> String {
    let mut short: String = text.chars().take(60).collect();
    if short.len() < text.len() {
        short.push('…');
    }
    short
}

/// The error for text in a number field. It says what to type instead when the
/// text is a number with a sign or a separator that is not accepted.
pub fn not_a_number(label: &str, text: &str) -> String {
    let advice = suggest_number(text.trim())
        .unwrap_or_else(|| "use only digits, with a point for decimals, e.g. 1200.5".into());
    format!("{label} must be a number (got {:?}): {advice}", shown(text))
}

fn suggest_number(text: &str) -> Option<String> {
    let mut removed: Vec<&str> = Vec::new();
    let mut rest = text.replace('\u{2212}', "-");
    if rest != text {
        removed.push("with a plain minus sign");
    }
    if let Some(number) = rest.strip_suffix('%') {
        rest = number.trim_end().to_string();
        removed.push("without the % sign");
    }
    const CURRENCY: [char; 5] = ['$', '€', '£', '¥', '₹'];
    if rest.contains(CURRENCY) {
        rest = rest.replacen(CURRENCY, "", 1).trim().to_string();
        removed.push("without the currency sign");
    }

    let sign = if rest.starts_with('-') { "-" } else { "" };
    let digits = rest
        .strip_prefix(['-', '+'])
        .unwrap_or(&rest)
        .trim_start()
        .to_string();
    let mut other_reading = None;
    let number = if is_plain(&digits) {
        digits
    } else if let Some(number) = ungroup(
        &digits,
        &[',', ' ', '\u{a0}', '\u{202f}', '\'', '’', '_'],
        '.',
    ) {
        removed.push("without the thousands separator");
        // 1,200 is 1200 or, with a decimal comma, 1.2.
        if digits.matches(',').count() == 1 && !digits.contains('.') {
            other_reading = Some(digits.replace(',', "."));
        }
        number
    } else if let Some(number) = ungroup(&digits, &['.', ' ', '\u{a0}', '\u{202f}', '\'', '’'], ',')
    {
        removed.push(if digits.contains(',') {
            "with a point for decimals and no thousands separator"
        } else {
            "without the thousands separator"
        });
        number
    } else if is_plain(&digits.replacen(',', ".", 1)) {
        removed.push("with a point for decimals");
        digits.replacen(',', ".", 1)
    } else {
        return None;
    };

    let how = if removed.is_empty() {
        "as a plain number, without quotes or spaces".to_string()
    } else {
        removed.join(", ")
    };
    let mut advice = format!("enter {sign}{number}, {how}");
    if let Some(other) = other_reading {
        advice.push_str(&format!(
            " (or {sign}{other} if the comma is a decimal comma)"
        ));
    }
    Some(advice)
}

/// Digits with at most one decimal point.
fn is_plain(s: &str) -> bool {
    s.contains(|c: char| c.is_ascii_digit())
        && s.chars().all(|c| c.is_ascii_digit() || c == '.')
        && s.matches('.').count() <= 1
}

/// Remove thousands separators from a number whose groups all have 3 digits, and
/// write its decimal separator as a point. `None` when it is not grouped so.
fn ungroup(s: &str, separators: &[char], decimal: char) -> Option<String> {
    let (whole, fraction) = match s.split_once(decimal) {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (s, None),
    };
    let separator = whole.chars().find(|c| separators.contains(c))?;
    let mut groups = whole.split(separator);
    let first = groups.next()?;
    let is_digits = |g: &str| g.chars().all(|c| c.is_ascii_digit());
    let grouped = (1..=3).contains(&first.len())
        && !first.starts_with('0')
        && is_digits(first)
        && groups.all(|g| g.len() == 3 && is_digits(g))
        && fraction.is_none_or(|f| !f.is_empty() && is_digits(f));
    grouped.then(|| {
        let whole = whole.replace(separator, "");
        fraction.map_or(whole.clone(), |f| format!("{whole}.{f}"))
    })
}

/// Compute a percentage result for the chosen `mode` from its inputs.
///
/// `mode` is matched case-insensitively and tolerates spaces, hyphens and
/// underscores (e.g. "Percent Of" == "percent_of"); a few common aliases are
/// accepted too. Only the inputs relevant to the chosen mode are read; the rest
/// are ignored. A missing required input — or a zero divisor — is an error.
///
/// Recognised modes and the inputs they use:
/// - `percent_of` — `percent`, `base`
/// - `what_percent` — `part`, `whole`
/// - `change` — `from`, `to`
/// - `apply_change` — `base`, `percent`
/// - `percent_of_total` — `value`, `total`
pub fn compute(mode: &str, i: &Inputs) -> Result<Percentage, String> {
    let canon = normalize_mode(mode);
    match canon.as_str() {
        "percent_of" => {
            let percent = i.get("percent")?;
            let base = i.get("base")?;
            require_finite("percent", percent)?;
            require_finite("base", base)?;
            let result = percent / 100.0 * base;
            require_representable("the result", result, percent == 0.0 || base == 0.0)?;
            let summary = format!(
                "{}% of {} = {}",
                fmt_input(percent),
                fmt_input(base),
                fmt(result)
            );
            Ok(Percentage {
                mode: "percent_of".into(),
                inputs: vec![echo("percent", percent), echo("base", base)],
                measures: vec![measure("result", result, "")],
                summary,
            })
        }
        "what_percent" => {
            let part = i.get("part")?;
            let whole = i.get("whole")?;
            require_finite("part", part)?;
            require_nonzero("whole", whole, "a percent of 0 is undefined")?;
            let result = part / whole * 100.0;
            require_representable("the result", result, part == 0.0)?;
            let summary = format!(
                "{} is {}% of {}",
                fmt_input(part),
                fmt(result),
                fmt_input(whole)
            );
            Ok(Percentage {
                mode: "what_percent".into(),
                inputs: vec![echo("part", part), echo("whole", whole)],
                measures: vec![measure("result", result, "%")],
                summary,
            })
        }
        "change" => {
            let from = i.get("from")?;
            let to = i.get("to")?;
            require_nonzero(
                "from",
                from,
                "a percent change from 0 is undefined; enter a starting value other than 0",
            )?;
            require_finite("to", to)?;
            let abs_change = without_noise(to - from, to.abs().max(from.abs()));
            // Relative to the size of the base, so a rise from -50 to -25 is +50%.
            let result = abs_change / from.abs() * 100.0;
            require_representable("the change", result, abs_change == 0.0)?;
            let summary = if abs_change == 0.0 {
                format!(
                    "from {} to {} is no change (0%)",
                    fmt_input(from),
                    fmt_input(to)
                )
            } else {
                format!(
                    "from {} to {} is a {}% {} (change of {})",
                    fmt_input(from),
                    fmt_input(to),
                    fmt(result.abs()),
                    if abs_change > 0.0 {
                        "increase"
                    } else {
                        "decrease"
                    },
                    fmt(abs_change)
                )
            };
            Ok(Percentage {
                mode: "change".into(),
                inputs: vec![echo("from", from), echo("to", to)],
                measures: vec![
                    measure("result", result, "%"),
                    measure("absolute_change", abs_change, ""),
                ],
                summary,
            })
        }
        "apply_change" => {
            let base = i.get("base")?;
            let percent = i.get("percent")?;
            require_finite("base", base)?;
            require_finite("percent", percent)?;
            let product = base * percent;
            let abs_change = if product.is_finite() {
                product / 100.0
            } else {
                base / 100.0 * percent
            };
            let result = without_noise(base + abs_change, base.abs());
            require_representable("the result", result, true)?;
            let summary = if percent == 0.0 {
                format!("{} with no change (0%) = {}", fmt_input(base), fmt(result))
            } else {
                format!(
                    "{} {} by {}% = {}",
                    fmt_input(base),
                    if percent > 0.0 {
                        "increased"
                    } else {
                        "decreased"
                    },
                    fmt_input(percent.abs()),
                    fmt(result)
                )
            };
            Ok(Percentage {
                mode: "apply_change".into(),
                inputs: vec![echo("base", base), echo("percent", percent)],
                measures: vec![
                    measure("result", result, ""),
                    measure("absolute_change", abs_change, ""),
                ],
                summary,
            })
        }
        "percent_of_total" => {
            let value = i.get("value")?;
            let total = i.get("total")?;
            require_finite("value", value)?;
            require_nonzero("total", total, "a share of 0 is undefined")?;
            let result = value / total * 100.0;
            let remaining = without_noise(total - value, total.abs().max(value.abs()));
            let remaining_percent = remaining / total * 100.0;
            require_representable("the result", result, value == 0.0)?;
            require_representable("the remaining amount", remaining, true)?;
            require_representable("the remaining percent", remaining_percent, true)?;
            let summary = format!(
                "{} is {}% of {} (remaining {} = {}%)",
                fmt_input(value),
                fmt(result),
                fmt_input(total),
                fmt(remaining),
                fmt(remaining_percent)
            );
            Ok(Percentage {
                mode: "percent_of_total".into(),
                inputs: vec![echo("value", value), echo("total", total)],
                measures: vec![
                    measure("result", result, "%"),
                    measure("remaining", remaining, ""),
                    measure("remaining_percent", remaining_percent, "%"),
                ],
                summary,
            })
        }
        other => {
            let mut error = format!(
                "unknown mode '{}'. Supported: percent_of, what_percent, \
                 change, apply_change, percent_of_total",
                shown(other)
            );
            if other == "decrease" {
                error.push_str(
                    ". To decrease a base, use apply_change with a negative percent, e.g. -10",
                );
            }
            Err(error)
        }
    }
}

/// Same as [`compute`] but returns the result as a pretty-printed JSON string
/// (for the web page). Errors are returned as the error string.
pub fn compute_json(mode: &str, i: &Inputs) -> Result<String, String> {
    let p = compute(mode, i)?;
    serde_json::to_string_pretty(&p).map_err(|e| format!("serialization failed: {e}"))
}

/// Normalize a mode name: lowercase, collapse spaces/hyphens to underscores, and
/// map common aliases to the canonical mode. An alias must mean exactly what its
/// mode computes: "decrease" is none, because apply_change takes the direction
/// from the sign of the percent and would increase.
fn normalize_mode(s: &str) -> String {
    let lower: String = s
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c == ' ' || c == '-' { '_' } else { c })
        .collect();
    match lower.as_str() {
        "percentage_of" | "of" => "percent_of".into(),
        "is_what_percent" | "what_percentage" | "percentage" => "what_percent".into(),
        "percent_change" | "percentage_change" => "change".into(),
        "apply_percent" | "increase" | "add_percent" => "apply_change".into(),
        "share" | "of_total" | "percent_share" => "percent_of_total".into(),
        other => other.into(),
    }
}

/// The full set of optional numeric inputs. Each field is `None` when unset.
/// `compute` reads only the fields relevant to the chosen mode.
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub percent: Option<f64>,
    pub base: Option<f64>,
    pub part: Option<f64>,
    pub whole: Option<f64>,
    pub from: Option<f64>,
    pub to: Option<f64>,
    pub value: Option<f64>,
    pub total: Option<f64>,
}

impl Inputs {
    fn opt(&self, name: &str) -> Option<f64> {
        match name {
            "percent" => self.percent,
            "base" => self.base,
            "part" => self.part,
            "whole" => self.whole,
            "from" => self.from,
            "to" => self.to,
            "value" => self.value,
            "total" => self.total,
            _ => None,
        }
    }

    /// Fetch a required input, erroring if it was not supplied.
    fn get(&self, name: &str) -> Result<f64, String> {
        self.opt(name)
            // A number field in the browser turns "15%" into nothing, so this is
            // also what someone sees who typed that.
            .ok_or_else(|| {
                format!(
                    "missing required input '{name}' for this mode: \
                     enter plain digits, e.g. 15, not 15% or 1,200"
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn i() -> Inputs {
        Inputs::default()
    }

    fn val(p: &Percentage, name: &str) -> f64 {
        p.measures.iter().find(|m| m.name == name).unwrap().value
    }

    #[test]
    fn percent_of_basic() {
        let mut inp = i();
        inp.percent = Some(15.0);
        inp.base = Some(200.0);
        let p = compute("percent_of", &inp).unwrap();
        assert_eq!(val(&p, "result"), 30.0);
        assert_eq!(p.summary, "15% of 200 = 30");
    }

    #[test]
    fn what_percent_basic() {
        let mut inp = i();
        inp.part = Some(30.0);
        inp.whole = Some(200.0);
        let p = compute("what_percent", &inp).unwrap();
        assert_eq!(val(&p, "result"), 15.0);
        assert_eq!(p.summary, "30 is 15% of 200");
    }

    #[test]
    fn change_increase() {
        let mut inp = i();
        inp.from = Some(200.0);
        inp.to = Some(230.0);
        let p = compute("change", &inp).unwrap();
        assert_eq!(val(&p, "result"), 15.0);
        assert_eq!(val(&p, "absolute_change"), 30.0);
        assert!(p.summary.contains("15% increase"), "{}", p.summary);
    }

    #[test]
    fn change_decrease_is_negative() {
        let mut inp = i();
        inp.from = Some(50.0);
        inp.to = Some(40.0);
        let p = compute("change", &inp).unwrap();
        assert_eq!(val(&p, "result"), -20.0);
        assert_eq!(val(&p, "absolute_change"), -10.0);
        assert!(p.summary.contains("decrease"), "{}", p.summary);
    }

    #[test]
    fn apply_change_increase() {
        let mut inp = i();
        inp.base = Some(200.0);
        inp.percent = Some(15.0);
        let p = compute("apply_change", &inp).unwrap();
        assert_eq!(val(&p, "result"), 230.0);
        assert_eq!(val(&p, "absolute_change"), 30.0);
        assert!(p.summary.contains("increased"), "{}", p.summary);
    }

    #[test]
    fn apply_change_negative_decreases() {
        let mut inp = i();
        inp.base = Some(80.0);
        inp.percent = Some(-25.0);
        let p = compute("apply_change", &inp).unwrap();
        assert_eq!(val(&p, "result"), 60.0);
        assert_eq!(val(&p, "absolute_change"), -20.0);
        assert!(p.summary.contains("decreased"), "{}", p.summary);
    }

    #[test]
    fn percent_of_total_with_remaining() {
        let mut inp = i();
        inp.value = Some(30.0);
        inp.total = Some(200.0);
        let p = compute("percent_of_total", &inp).unwrap();
        assert_eq!(val(&p, "result"), 15.0);
        assert_eq!(val(&p, "remaining"), 170.0);
        assert_eq!(val(&p, "remaining_percent"), 85.0);
    }

    #[test]
    fn fractional_percent_is_rounded() {
        let mut inp = i();
        inp.part = Some(1.0);
        inp.whole = Some(3.0);
        let p = compute("what_percent", &inp).unwrap();
        assert_eq!(val(&p, "result"), 33.333333);
    }

    #[test]
    fn mode_name_is_case_and_separator_insensitive() {
        let mut inp = i();
        inp.percent = Some(10.0);
        inp.base = Some(50.0);
        let p = compute("Percent-Of", &inp).unwrap();
        assert_eq!(p.mode, "percent_of");
    }

    #[test]
    fn aliases_map_to_canonical_modes() {
        let mut inp = i();
        inp.from = Some(10.0);
        inp.to = Some(11.0);
        let p = compute("percent change", &inp).unwrap();
        assert_eq!(p.mode, "change");
        assert_eq!(val(&p, "result"), 10.0);
    }

    #[test]
    fn missing_input_errors() {
        let mut inp = i();
        inp.percent = Some(10.0);
        let err = compute("percent_of", &inp).unwrap_err();
        assert!(err.contains("missing required input 'base'"), "{err}");
        assert!(err.contains("not 15% or 1,200"), "{err}");
    }

    #[test]
    fn division_by_zero_errors() {
        let mut inp = i();
        inp.part = Some(5.0);
        inp.whole = Some(0.0);
        let err = compute("what_percent", &inp).unwrap_err();
        assert!(err.contains("must not be zero"), "{err}");
    }

    #[test]
    fn unknown_mode_errors() {
        let inp = i();
        let err = compute("compound_interest", &inp).unwrap_err();
        assert!(err.contains("unknown mode"), "{err}");
    }

    #[test]
    fn negative_base_is_allowed() {
        let mut inp = i();
        inp.percent = Some(50.0);
        inp.base = Some(-40.0);
        let p = compute("percent_of", &inp).unwrap();
        assert_eq!(val(&p, "result"), -20.0);
    }

    #[test]
    fn json_round_trips() {
        let mut inp = i();
        inp.percent = Some(15.0);
        inp.base = Some(200.0);
        let json = compute_json("percent_of", &inp).unwrap();
        assert!(json.contains("\"mode\": \"percent_of\""));
        assert!(json.contains("\"result\""));
    }

    /// Run `mode` with the named inputs.
    fn run(mode: &str, args: &[(&str, f64)]) -> Result<Percentage, String> {
        let mut inp = i();
        for &(name, v) in args {
            let field = match name {
                "percent" => &mut inp.percent,
                "base" => &mut inp.base,
                "part" => &mut inp.part,
                "whole" => &mut inp.whole,
                "from" => &mut inp.from,
                "to" => &mut inp.to,
                "value" => &mut inp.value,
                "total" => &mut inp.total,
                _ => panic!("{name}"),
            };
            *field = Some(v);
        }
        compute(mode, &inp)
    }

    fn summary(mode: &str, args: &[(&str, f64)]) -> String {
        run(mode, args).unwrap().summary
    }

    // Expected values below are worked out by hand from the definitions, or with
    // Python's `decimal`/`fractions` where noted.

    #[test]
    fn decrease_never_increases() {
        for mode in ["decrease", "Decrease", " DECREASE "] {
            let err = run(mode, &[("base", 100.0), ("percent", 10.0)]).unwrap_err();
            assert!(err.contains("unknown mode 'decrease'. Supported:"), "{err}");
            assert!(
                err.contains("apply_change with a negative percent"),
                "{err}"
            );
        }
        // What the error advises: 100 * (1 - 10/100) = 90.
        let p = run("apply_change", &[("base", 100.0), ("percent", -10.0)]).unwrap();
        assert_eq!(val(&p, "result"), 90.0);
        assert_eq!(p.summary, "100 decreased by 10% = 90");
    }

    #[test]
    fn remaining_aliases_give_the_answer_they_name() {
        let cases: [(&str, &[(&str, f64)], f64); 13] = [
            ("of", &[("percent", 15.0), ("base", 200.0)], 30.0),
            ("percentage_of", &[("percent", 15.0), ("base", 200.0)], 30.0),
            ("percentage", &[("part", 30.0), ("whole", 200.0)], 15.0),
            ("what_percentage", &[("part", 30.0), ("whole", 200.0)], 15.0),
            ("is_what_percent", &[("part", 30.0), ("whole", 200.0)], 15.0),
            ("percent_change", &[("from", 50.0), ("to", 40.0)], -20.0),
            ("percentage_change", &[("from", 50.0), ("to", 40.0)], -20.0),
            ("increase", &[("base", 100.0), ("percent", 10.0)], 110.0),
            ("add_percent", &[("base", 100.0), ("percent", 10.0)], 110.0),
            (
                "apply_percent",
                &[("base", 100.0), ("percent", 10.0)],
                110.0,
            ),
            ("share", &[("value", 30.0), ("total", 200.0)], 15.0),
            ("of_total", &[("value", 30.0), ("total", 200.0)], 15.0),
            ("percent_share", &[("value", 30.0), ("total", 200.0)], 15.0),
        ];
        for (mode, args, expected) in cases {
            assert_eq!(val(&run(mode, args).unwrap(), "result"), expected, "{mode}");
        }
    }

    #[test]
    fn change_is_relative_to_the_size_of_a_negative_start() {
        // (50 - -50) / |-50| * 100 = 200
        let p = run("change", &[("from", -50.0), ("to", 50.0)]).unwrap();
        assert_eq!(val(&p, "result"), 200.0);
        assert!(p.summary.contains("200% increase"), "{}", p.summary);
    }

    #[test]
    fn small_values_are_not_shown_as_zero() {
        // Python: 1e-7/100*1e9 = 1, 1/8e9*100 = 1.25e-08, 1e-6/100*1e-6 = 1e-14.
        assert_eq!(
            summary("percent_of", &[("percent", 1e-7), ("base", 1e9)]),
            "0.0000001% of 1000000000 = 1"
        );
        let p = run("what_percent", &[("part", 1.0), ("whole", 8e9)]).unwrap();
        assert_eq!(val(&p, "result"), 1.25e-8);
        assert_eq!(p.summary, "1 is 0.0000000125% of 8000000000");
        let p = run("percent_of", &[("percent", 1e-6), ("base", 1e-6)]).unwrap();
        assert_eq!(val(&p, "result"), 1e-14);
        assert_eq!(p.summary, "0.000001% of 0.000001 = 1e-14");
        // 1/3 of a millionth, to six significant digits.
        let p = run("what_percent", &[("part", 1e-8), ("whole", 3.0)]).unwrap();
        assert_eq!(val(&p, "result"), 3.33333e-7);
        // An input is quoted as entered, not rounded: 0.1234567% of 1e9 = 1234567.
        assert_eq!(
            summary("percent_of", &[("percent", 0.1234567), ("base", 1e9)]),
            "0.1234567% of 1000000000 = 1234567"
        );
    }

    #[test]
    fn binary_noise_is_not_shown() {
        // 100% off leaves exactly 0, also where base * 100 / 100 != base.
        for n in 1..2000 {
            let base = f64::from(n) / 1000.0;
            let p = run("apply_change", &[("base", base), ("percent", -100.0)]).unwrap();
            assert_eq!(val(&p, "result"), 0.0, "{base}");
        }
        let p = run("change", &[("from", 0.3), ("to", 0.1 + 0.2)]).unwrap();
        assert_eq!(p.summary, "from 0.3 to 0.3 is no change (0%)");
        assert_eq!(
            summary("change", &[("from", 1e6), ("to", 1000000.0000001)]),
            "from 1000000 to 1000000.0000001 is a 0.00000000001% increase (change of 0.0000001)"
        );
        // Below 15 digits of the inputs, but still a change.
        assert_eq!(
            val(
                &run("change", &[("from", 1e8), ("to", 100000000.0000005)]).unwrap(),
                "absolute_change"
            ),
            5e-7
        );
        // No minus sign on zero.
        let json = compute_json(
            "percent_of",
            &Inputs {
                percent: Some(-5.0),
                base: Some(0.0),
                ..i()
            },
        )
        .unwrap();
        assert!(!json.contains("\"value\": -0.0"), "{json}");
    }

    #[test]
    fn answers_beyond_f64_are_errors() {
        let cases: [(&str, &[(&str, f64)], &str); 8] = [
            (
                "percent_of",
                &[("percent", 1e308), ("base", 1e308)],
                "too large",
            ),
            (
                "what_percent",
                &[("part", 1e308), ("whole", 1e-308)],
                "too large",
            ),
            ("change", &[("from", 1e-308), ("to", 1e308)], "too large"),
            ("change", &[("from", -1e308), ("to", 1e308)], "too large"),
            (
                "apply_change",
                &[("base", 1e308), ("percent", 100.0)],
                "too large",
            ),
            (
                "percent_of_total",
                &[("value", 1e308), ("total", -1e308)],
                "too large",
            ),
            (
                "percent_of",
                &[("percent", 1e-200), ("base", 1e-200)],
                "too small",
            ),
            (
                "what_percent",
                &[("part", 1e-200), ("whole", 1e200)],
                "too small",
            ),
        ];
        for (mode, args, expected) in cases {
            let err = run(mode, args).unwrap_err();
            assert!(err.contains(expected), "{mode} {args:?}: {err}");
        }
    }

    #[test]
    fn large_answers_that_fit_are_computed_and_readable() {
        // 1e21 * 1.1 = 1.1e21
        let p = run("apply_change", &[("base", 1e21), ("percent", 10.0)]).unwrap();
        assert_eq!(val(&p, "result"), 1.1e21);
        assert_eq!(p.summary, "1e21 increased by 10% = 1.1e21");
        // Rounding used to overflow above 1.8e302.
        let p = run("percent_of", &[("percent", 50.0), ("base", 1e308)]).unwrap();
        assert_eq!(val(&p, "result"), 5e307);
        assert_eq!(p.summary, "50% of 1e308 = 5e307");
        // base * percent overflows, the answer 1e307 * 1.5 does not.
        let p = run("apply_change", &[("base", 1e307), ("percent", 50.0)]).unwrap();
        assert_eq!(p.summary, "1e307 increased by 50% = 1.5e307");
        assert_eq!(
            summary("change", &[("from", 1e300), ("to", 2e300)]),
            "from 1e300 to 2e300 is a 100% increase (change of 1e300)"
        );
        // Whole numbers up to 2^53 stay exact.
        assert_eq!(
            summary(
                "percent_of",
                &[("percent", 100.0), ("base", 9007199254740991.0)]
            ),
            "100% of 9007199254740991 = 9007199254740991"
        );
    }

    #[test]
    fn no_change_reads_as_english() {
        let p = run("change", &[("from", 3.0), ("to", 3.0)]).unwrap();
        assert_eq!(p.summary, "from 3 to 3 is no change (0%)");
        assert_eq!((val(&p, "result"), val(&p, "absolute_change")), (0.0, 0.0));
        let p = run("apply_change", &[("base", 100.0), ("percent", 0.0)]).unwrap();
        assert_eq!(p.summary, "100 with no change (0%) = 100");
        assert_eq!(
            (val(&p, "result"), val(&p, "absolute_change")),
            (100.0, 0.0)
        );
    }

    #[test]
    fn zero_divisors_are_explained() {
        let cases: [(&str, &[(&str, f64)], &str); 3] = [
            (
                "change",
                &[("from", 0.0), ("to", 5.0)],
                "a percent change from 0 is undefined",
            ),
            (
                "what_percent",
                &[("part", 5.0), ("whole", 0.0)],
                "a percent of 0 is undefined",
            ),
            (
                "percent_of_total",
                &[("value", 5.0), ("total", 0.0)],
                "a share of 0 is undefined",
            ),
        ];
        for (mode, args, expected) in cases {
            let err = run(mode, args).unwrap_err();
            assert!(
                err.contains("must not be zero") && err.contains(expected),
                "{err}"
            );
        }
    }

    #[test]
    fn text_that_is_almost_a_number_says_what_to_enter() {
        for (text, advice) in [
            ("15%", "enter 15, without the % sign"),
            ("-7.5 %", "enter -7.5, without the % sign"),
            ("$200", "enter 200, without the currency sign"),
            ("-$200", "enter -200, without the currency sign"),
            ("20 €", "enter 20, without the currency sign"),
            (
                "1,200",
                "enter 1200, without the thousands separator (or 1.200 if the comma is a decimal comma)",
            ),
            ("$1,234.50", "enter 1234.50, without the currency sign, without the thousands separator"),
            ("1,234,567", "enter 1234567, without the thousands separator"),
            ("1 200", "enter 1200, without the thousands separator"),
            ("1.234.567", "enter 1234567, without the thousands separator"),
            ("1.234,56", "enter 1234.56, with a point for decimals and no thousands separator"),
            ("12,5", "enter 12.5, with a point for decimals"),
            ("0,500", "enter 0.500, with a point for decimals"),
            ("\u{2212}5", "enter -5, with a plain minus sign"),
            ("15", "enter 15, as a plain number, without quotes or spaces"),
        ] {
            let error = not_a_number("base", text);
            assert_eq!(error, format!("base must be a number (got {text:?}): {advice}"));
        }
        for text in [
            "",
            "abc",
            "%",
            "$",
            "1,2,3",
            "12,34,567",
            "1/2",
            "10-20",
            "--5",
            "1..2",
            ".",
        ] {
            let error = not_a_number("base", text);
            assert!(error.contains("use only digits"), "{text}: {error}");
        }
        assert!(not_a_number("base", &"é".repeat(90_000)).len() < 300);
    }
}
