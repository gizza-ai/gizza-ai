//! How many people a survey or an A/B test needs, and the reverse: the margin of error or
//! the smallest detectable difference for a given number of people.
//! Survey: Cochran, Sampling Techniques, with the finite population correction.
//! Two percentages: z-test (Fleiss 1981). Two averages: t-test.
mod parse;
mod stats;
#[cfg(test)]
mod tests;

pub use parse::{MAX_CHARS, MAX_COUNT, MAX_LEVEL, MAX_MARGIN, MAX_MEASURE, MAX_SHARE, MIN_LEVEL, MIN_MARGIN, MIN_MEASURE, MIN_RESPONSE, MIN_SHARE};
use parse::{choice, count, grouped, level, measure, percentage, plain};
use serde::{Serialize, Serializer};
use stats::Target;

pub const STUDIES: [&str; 4] = ["survey_percentage", "survey_average", "compare_percentages", "compare_averages"];
pub const DIFFERENCE_TYPES: [&str; 3] = ["auto", "points", "relative"];
pub const SIDES: [&str; 2] = ["two-sided", "one-sided"];

/// In percent, for a survey of a percentage.
pub const USUAL_MARGIN: f64 = 5.0;

/// All fields as text; an empty one is not filled in.
#[derive(Default, Clone)]
pub struct Input<'a> {
    pub study: &'a str,
    pub margin_of_error: &'a str,
    pub sample_size: &'a str,
    pub expected_percentage: &'a str,
    pub standard_deviation: &'a str,
    pub difference: &'a str,
    pub difference_type: &'a str,
    pub population: &'a str,
    pub response_rate: &'a str,
    pub confidence: &'a str,
    pub power: &'a str,
    pub sides: &'a str,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Plan {
    pub summary: String,
    pub study: &'static str,
    /// sample_size, margin_of_error or difference.
    pub solved_for: &'static str,
    /// Completed responses; per group for a comparison.
    #[serde(serialize_with = "whole")]
    pub sample_size: f64,
    /// Both groups together. Only for a comparison.
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "whole_option")]
    pub total_sample_size: Option<f64>,
    /// How many to ask at the response rate; per group for a comparison.
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "whole_option")]
    pub people_to_invite: Option<f64>,
    /// In percentage points, or in the unit of the standard deviation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_of_error: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_percentage: Option<f64>,
    /// The other group. Only if a difference was given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_percentage: Option<f64>,
    /// The given difference, or the smallest detectable one: a rise in percentage points,
    /// or a difference in the unit of the standard deviation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub difference: Option<f64>,
    /// The smallest detectable drop, in percentage points (negative).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detectable_drop: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "whole_option")]
    pub population: Option<f64>,
    pub confidence_percent: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_percent: Option<f64>,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

/// People as 385, not 385.0.
fn whole<S: Serializer>(v: &f64, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_u64(*v as u64)
}

fn whole_option<S: Serializer>(v: &Option<f64>, s: S) -> Result<S::Ok, S::Error> {
    v.map(|v| v as u64).serialize(s)
}

impl Plan {
    pub fn report(&self) -> &str {
        &self.report
    }
}

/// Up to whole people. 400 / 0.8 must not become 501 through rounding noise.
fn up(n: f64) -> f64 {
    (n * (1.0 - 1e-12)).ceil().max(1.0)
}

/// Without rounding noise, for JSON.
fn clean(v: f64) -> f64 {
    format!("{v:.9e}").parse().unwrap_or(v)
}

/// A calculated figure: two decimals, or three digits if it is small.
fn figure(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let decimals = (2 - v.abs().log10().floor() as i32).clamp(2, 20) as usize;
    grouped(format!("{v:.decimals$}").parse().unwrap_or(v))
}

/// The percentage `from` + `d`, with enough decimals to tell it from `from`.
fn moved(from: f64, d: f64) -> String {
    let decimals = (2 - d.abs().log10().floor() as i32).clamp(2, 20) as usize;
    plain(format!("{:.decimals$}", from + d).parse().unwrap_or(from + d))
}

fn points(v: f64) -> String {
    let s = figure(v.abs());
    format!("{s} percentage point{}", if s == "1" { "" } else { "s" })
}

fn people(n: f64) -> String {
    if n == 1.0 { "1 person".into() } else { format!("{} people", grouped(n)) }
}

fn too_many(n: f64) -> Result<f64, String> {
    if n <= MAX_COUNT { Ok(n) } else { Err("The answer is more than 10^12 (a trillion) people. Allow a larger margin of error or difference.".into()) }
}

/// "none" is a common way to leave a field out.
fn filled(text: &str) -> &str {
    let text = text.trim();
    if ["none", "n/a", "null"].iter().any(|w| text.eq_ignore_ascii_case(w)) { "" } else { text }
}

pub fn calculate(input: &Input) -> Result<Plan, String> {
    let input = &Input {
        study: filled(input.study),
        margin_of_error: filled(input.margin_of_error),
        sample_size: filled(input.sample_size),
        expected_percentage: filled(input.expected_percentage),
        standard_deviation: filled(input.standard_deviation),
        difference: filled(input.difference),
        difference_type: filled(input.difference_type),
        population: filled(input.population),
        response_rate: filled(input.response_rate),
        confidence: filled(input.confidence),
        power: filled(input.power),
        sides: filled(input.sides),
    };
    let study = choice("study", input.study, &STUDIES)?;
    if study.starts_with("survey") { survey(study, input) } else { compare(study, input) }
}

/// Fields that belong to another study would mean that the wrong one is chosen.
fn refuse(study: &str, fields: &[(&str, &str, &str)]) -> Result<(), String> {
    match fields.iter().find(|(_, text, _)| !text.trim().is_empty()) {
        Some((name, _, hint)) => Err(format!("{name} is not used for study {study}. {hint}, or leave {name} empty.")),
        None => Ok(()),
    }
}

/// Fields that are harmless are only mentioned.
fn mention(notes: &mut Vec<String>, fields: &[(&str, bool)]) {
    for (name, _) in fields.iter().filter(|(_, filled)| *filled) {
        notes.push(format!("{name} is not used here."));
    }
}

/// The report: a headline, lines and notes.
fn write_report(headline: &str, lines: &[(&str, String)], notes: &[String]) -> String {
    let mut out = headline.to_string() + "\n";
    for (name, text) in lines {
        out += &format!("\n- {name}: {text}");
    }
    if !notes.is_empty() {
        out += "\n\nNotes:";
        for note in notes {
            out += &format!("\n- {note}");
        }
    }
    out
}

fn survey(study: &'static str, input: &Input) -> Result<Plan, String> {
    let is_share = study == "survey_percentage";
    refuse(study, &[("difference", input.difference, "To compare two groups, set study to compare_percentages or compare_averages")])?;
    if is_share {
        refuse(study, &[("standard_deviation", input.standard_deviation, "To measure an average, set study to survey_average")])?;
    } else {
        refuse(study, &[("expected_percentage", input.expected_percentage, "To measure a percentage, set study to survey_percentage")])?;
    }
    let mut notes = Vec::new();
    let confidence = level("confidence", input.confidence, 95.0, &mut notes)?;
    let margin = if is_share {
        percentage("margin_of_error", input.margin_of_error, MIN_MARGIN, MAX_MARGIN, "5%")?
    } else {
        measure("margin_of_error", input.margin_of_error, &mut notes)?
    };
    let given = count("sample_size", input.sample_size, 1.0, &mut notes)?;
    let margin = if is_share && margin.is_none() && given.is_none() {
        notes.push(format!("margin_of_error is not given, so the usual {USUAL_MARGIN}% is used."));
        Some(USUAL_MARGIN)
    } else {
        margin
    };
    let share = percentage("expected_percentage", input.expected_percentage, MIN_SHARE, MAX_SHARE, "50%")?;
    let sd = measure("standard_deviation", input.standard_deviation, &mut notes)?;
    let population = count("population", input.population, 1.0, &mut notes)?;
    let response = percentage("response_rate", input.response_rate, MIN_RESPONSE, 100.0, "25%")?;
    // The spread of one answer, in the unit of the margin.
    let p = share.unwrap_or(50.0);
    let spread = if is_share {
        (p * (100.0 - p)).sqrt()
    } else {
        sd.ok_or("standard_deviation is missing. Enter how much single values differ, from an earlier study or a small trial.")?
    };
    let z = stats::z_critical((1.0 - confidence / 100.0) / 2.0);

    let (n, margin, solved_for) = match (margin, given) {
        (Some(_), Some(_)) => {
            return Err("margin_of_error and sample_size are both filled in. Leave one of them empty; that one is calculated.".into())
        }
        (None, None) => {
            return Err("margin_of_error is missing. Enter it, in the unit of the standard deviation, to get the sample size. Or enter sample_size to get the margin of error.".into());
        }
        (Some(margin), None) => {
            let endless = (z * spread / margin).powi(2);
            // Below 1 the correction would make it larger.
            let n = match population {
                Some(size) if endless > 1.0 => endless / (1.0 + (endless - 1.0) / size),
                _ => endless,
            };
            let n = up(n);
            (too_many(population.map_or(n, |size| n.min(size)))?, margin, "sample_size")
        }
        (None, Some(n)) => {
            let left = match population {
                Some(size) if n > size => {
                    return Err(format!("sample_size ({}) is larger than population ({}). Correct one of them.", grouped(n), grouped(size)))
                }
                Some(size) if n == size => 0.0,
                Some(size) => (size - n) / (size - 1.0),
                None => 1.0,
            };
            (n, z * spread * (left / n).sqrt(), "margin_of_error")
        }
    };
    let everyone = population == Some(n);
    let invite = response.filter(|_| solved_for == "sample_size").map(|r| up(n / (r / 100.0)));

    mention(
        &mut notes,
        &[
            ("response_rate", response.is_some() && invite.is_none()),
            ("power", !input.power.trim().is_empty()),
            ("sides", choice("sides", input.sides, &SIDES)? != SIDES[0]),
            ("difference_type", choice("difference_type", input.difference_type, &DIFFERENCE_TYPES)? != DIFFERENCE_TYPES[0]),
        ],
    );
    if let (Some(invite), Some(size)) = (invite, population) {
        if invite > size {
            notes.push(format!("{} is more than the population. Invite everyone, and get at least {}% of them to answer.", grouped(invite), figure((n / size * 1e4).ceil() / 100.0)));
        }
    }
    if !everyone {
        if is_share && n * p.min(100.0 - p) / 100.0 < 10.0 {
            notes.push(format!("With {} you can expect fewer than 10 answers of the rarer kind. The formula is not reliable then, so ask more people.", people(n)));
        } else if !is_share && n < 30.0 {
            notes.push("With fewer than 30 people the real margin of error is somewhat larger, because the standard deviation is only an estimate.".into());
        }
    }

    let margin_text = if is_share { points(margin) } else { figure(margin) };
    let headline = if solved_for == "sample_size" {
        format!("Sample size: {} completed response{}", grouped(n), if n == 1.0 { "" } else { "s" })
    } else {
        format!("Margin of error: ±{margin_text}")
    };
    let mut lines = Vec::new();
    if solved_for == "sample_size" {
        lines.push(("Margin of error", format!("±{margin_text}")));
    } else {
        lines.push(("Sample size", format!("{} completed response{}", grouped(n), if n == 1.0 { "" } else { "s" })));
    }
    lines.push(("Confidence level", format!("{}% (z = {z:.3})", plain(confidence))));
    if is_share {
        let why = if share.is_none() { " (not given, so the most cautious value)" } else { "" };
        lines.push(("Expected percentage", format!("{}%{why}", plain(p))));
    } else {
        lines.push(("Standard deviation", grouped(spread)));
    }
    lines.push(("Population", match population {
        Some(_) if everyone => format!("{}: this is everyone, so there is no sampling error", people(n)),
        Some(size) => people(size),
        None => "not given, so taken as very large".into(),
    }));
    if let (Some(invite), Some(r)) = (invite, response) {
        lines.push(("To invite", format!("{} at a response rate of {}%", people(invite), plain(r))));
    }
    Ok(Plan {
        summary: format!("{headline}, {} at {}% confidence.", if solved_for == "sample_size" { format!("for a margin of error of ±{margin_text}") } else { format!("with {}", people(n)) }, plain(confidence)),
        study,
        solved_for,
        sample_size: n,
        people_to_invite: invite,
        margin_of_error: Some(clean(margin)),
        expected_percentage: is_share.then_some(p),
        population,
        confidence_percent: confidence,
        report: write_report(&headline, &lines, &notes),
        notes,
        ..Plan::default()
    })
}

fn compare(study: &'static str, input: &Input) -> Result<Plan, String> {
    let is_share = study == "compare_percentages";
    refuse(study, &[("margin_of_error", input.margin_of_error, "Enter the smallest difference you want to detect as difference")])?;
    if is_share {
        refuse(study, &[("standard_deviation", input.standard_deviation, "To compare two averages, set study to compare_averages")])?;
    } else {
        refuse(study, &[("expected_percentage", input.expected_percentage, "To compare two percentages, set study to compare_percentages")])?;
    }
    let mut notes = Vec::new();
    let confidence = level("confidence", input.confidence, 95.0, &mut notes)?;
    let power = level("power", input.power, 80.0, &mut notes)?;
    let two_sided = choice("sides", input.sides, &SIDES)? == SIDES[0];
    let kind = choice("difference_type", input.difference_type, &DIFFERENCE_TYPES)?;
    let given = count("sample_size", input.sample_size, 2.0, &mut notes)?;
    let response = percentage("response_rate", input.response_rate, MIN_RESPONSE, 100.0, "90%")?;
    let alpha = 1.0 - confidence / 100.0;
    if power / 100.0 <= alpha {
        return Err("power must be higher than the significance level (100% minus confidence). Increase one of them.".into());
    }
    let target = Target { alpha, power: power / 100.0, two_sided };

    // The current percentage, or the standard deviation.
    let base = if is_share {
        percentage("expected_percentage", input.expected_percentage, MIN_SHARE, MAX_SHARE, "10%")?
            .ok_or("expected_percentage is missing. Enter the current percentage, before the change, such as 10%.")?
    } else {
        measure("standard_deviation", input.standard_deviation, &mut notes)?
            .ok_or("standard_deviation is missing. Enter how much single values differ, from an earlier study or a small trial. If you have an effect size (Cohen's d), enter 1 here and the effect size as the difference.")?
    };
    let (wanted, signed) = if is_share {
        let change = parse::change(input.difference, kind, base, &mut notes)?;
        (change.as_ref().map(|c| c.points), change.is_some_and(|c| c.signed))
    } else {
        if kind == "relative" {
            return Err("difference_type cannot be relative for averages, because the current average is not known. Enter the difference in the unit of the standard deviation.".into());
        }
        (measure("difference", input.difference, &mut notes)?, true)
    };
    if wanted.is_some() && given.is_some() {
        return Err("difference and sample_size are both filled in. Leave one of them empty; that one is calculated.".into());
    }
    mention(&mut notes, &[("population", !input.population.trim().is_empty())]);
    if response.is_some() && given.is_some() {
        mention(&mut notes, &[("response_rate", true)]);
    }

    let mut plan = Plan { study, confidence_percent: confidence, power_percent: Some(power), expected_percentage: is_share.then_some(base), ..Plan::default() };
    let mut lines = Vec::new();
    let relative = |d: f64| format!("{}%", figure(d.abs() / base * 100.0));
    let headline;
    if let Some(d) = wanted {
        let n = if is_share { target.percentages_n(base / 100.0, d / 100.0) } else { target.averages_n(d / base) };
        let n = too_many(up(n).max(2.0))?;
        plan.solved_for = "sample_size";
        plan.sample_size = n;
        plan.difference = Some(clean(d));
        plan.people_to_invite = response.map(|r| up(n / (r / 100.0)));
        headline = format!("Sample size: {} per group, {} in total", grouped(n), grouped(2.0 * n));
        if is_share {
            let sign = if d < 0.0 { "-" } else { "+" };
            plan.new_percentage = Some(clean(base + d));
            lines.push(("To detect", format!("{}% against {}% ({sign}{}, {sign}{} relative)", plain(base), plain(clean(base + d)), points(d), relative(d))));
            if !signed && d < base {
                let drop = up(target.percentages_n(base / 100.0, -d / 100.0)).max(2.0);
                lines.push(("For a drop of the same size", format!("{} per group ({}% against {}%)", grouped(drop), plain(base), plain(clean(base - d)))));
            }
            let (a, b) = (base, base + d);
            if n * a.min(b).min(100.0 - a).min(100.0 - b) / 100.0 < 10.0 {
                notes.push("With so few people you can expect fewer than 10 of the rarer kind in a group. The formula is not reliable then, so use more people.".into());
            }
        } else {
            lines.push(("To detect", format!("a difference of {} between the averages", grouped(d))));
        }
    } else {
        let Some(n) = given else {
            let example = if is_share { "\"2 points\" or \"20% relative\"" } else { "2.5" };
            return Err(format!("difference is missing. Enter the smallest difference you want to detect, such as {example}, to get the sample size. Or enter sample_size, per group, to get the smallest detectable difference."));
        };
        plan.solved_for = "difference";
        plan.sample_size = n;
        let with = format!("{} per group, {} in total", grouped(n), grouped(2.0 * n));
        if is_share {
            let rise = target.percentages_difference(base / 100.0, n, true).map(|d| d * 100.0);
            let drop = target.percentages_difference(base / 100.0, n, false).map(|d| -d * 100.0);
            let describe = |d: Option<f64>, way: &str| match d {
                Some(d) => format!("{} ({}% to {}%, {} relative)", points(d), plain(base), moved(base, d), relative(d)),
                None => format!("not detectable, even {way}"),
            };
            headline = match (rise, drop) {
                (Some(d), _) => format!("Smallest detectable rise: {}", points(d)),
                (None, Some(d)) => format!("Smallest detectable drop: {}", points(d)),
                _ => "No difference is detectable with so few people".to_string(),
            };
            lines.push(("Rise", describe(rise, "to 100%")));
            lines.push(("Drop", describe(drop, "to 0%")));
            plan.difference = rise.map(clean);
            plan.detectable_drop = drop.map(clean);
            if n * base.min(100.0 - base) / 100.0 < 10.0 {
                notes.push("With so few people you can expect fewer than 10 of the rarer kind in a group. The formula is not reliable then, so use more people.".into());
            }
        } else {
            let d = target.averages_effect(n) * base;
            headline = format!("Smallest detectable difference: {}", figure(d));
            plan.difference = Some(clean(d));
        }
        lines.push(("Sample size", with));
    }
    plan.total_sample_size = Some(2.0 * plan.sample_size);
    if !is_share {
        let d = plan.difference.unwrap_or(0.0) / base;
        lines.push(("Standard deviation", format!("{} (effect size d = {})", grouped(base), figure(d))));
    }
    lines.push(("Confidence level", format!("{}%, {} (significance level {}%)", plain(confidence), if two_sided { SIDES[0] } else { SIDES[1] }, plain(clean(100.0 - confidence)))));
    lines.push(("Power", format!("{}%{}", plain(power), if input.power.trim().is_empty() { " (the usual value)" } else { "" })));
    if let (Some(invite), Some(r)) = (plan.people_to_invite, response) {
        lines.push(("To invite", format!("{} per group at a response rate of {}%, {} in total", people(invite), plain(r), grouped(2.0 * invite))));
    }
    let invite = plan.people_to_invite.map(|n| format!(" Invite {} per group, {} in total.", grouped(n), grouped(2.0 * n))).unwrap_or_default();
    plan.summary = format!("{headline}, {}at {}% confidence and {}% power.{invite}", if given.is_some() { format!("with {} per group ", people(plan.sample_size)) } else { String::new() }, plain(confidence), plain(power));
    plan.report = write_report(&headline, &lines, &notes);
    plan.notes = notes;
    Ok(plan)
}
