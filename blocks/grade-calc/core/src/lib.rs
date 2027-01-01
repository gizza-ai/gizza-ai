//! The score needed on a final exam, and the course grade from weighted categories
//! with what is still possible. All arithmetic is exact; only the output is rounded.
mod number;
mod table;
#[cfg(test)]
mod tests;

use num_traits::{Signed, Zero};
use number::{decimal, exact, int, shorten, sum, value, Kind, Round, Value, Q};
use serde::Serialize;
pub use table::{MAX_CHARS, MAX_ROWS};

pub const MAX_GRADE_LIMIT: u32 = 1_000;
pub const MAX_POINTS: u32 = 100_000;
pub const MAX_WEIGHTS_TOTAL: u32 = 1_000_000;
/// Categories written out in the calculation.
const MAX_WRITTEN: usize = 8;

/// Every field as text; blank means not given.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub current: &'a str,
    pub final_weight: &'a str,
    pub target: &'a str,
    pub categories: &'a str,
    pub final_points: &'a str,
    pub max_grade: &'a str,
    pub weights_total: &'a str,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// The needed score is between 0 and the highest grade.
    Reachable,
    /// Above the highest grade.
    NotReachable,
    /// 0 is enough.
    AlreadyReached,
    /// Nothing is left to grade.
    Reached,
    Missed,
}

#[derive(Debug, Serialize)]
pub struct Category {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    pub graded: bool,
    pub weight_percent: f64,
    /// What it adds to the course grade so far.
    pub adds: f64,
}

#[derive(Debug, Serialize)]
pub struct WhatIf {
    pub score: f64,
    pub course_grade: f64,
}

#[derive(Debug, Serialize)]
pub struct Grade {
    pub text: String,
    /// Rounded up to 2 decimals.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needed_points: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Status>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<f64>,
    /// None if nothing is graded yet.
    pub current_grade: Option<f64>,
    pub worst_possible: f64,
    pub best_possible: f64,
    pub max_grade: f64,
    pub graded_weight_percent: f64,
    pub ungraded_weight_percent: f64,
    pub calculation: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<Category>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub what_if: Vec<WhatIf>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// For the page: rounded once, from the exact values.
    #[serde(skip)]
    lines: Vec<String>,
    #[serde(skip)]
    summary: Vec<String>,
    #[serde(skip)]
    table: Vec<String>,
}

fn float(q: &Q, places: u32) -> f64 {
    decimal(q, places, Round::Nearest).parse().unwrap_or(f64::NAN)
}

/// Text for a calculation, with ≈ if digits were dropped.
struct Shown(String, bool);
fn shown(q: &Q) -> Shown {
    Shown(decimal(q, 4, Round::Nearest), exact(q, 4))
}
fn sign(exact: bool) -> &'static str {
    if exact { "=" } else { "≈" }
}

fn setting(text: &str, name: &str, min: u32, max: u32) -> Result<Option<Q>, String> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let mut notes = Vec::new();
    number::number(text, name, false, &mut notes)
        .ok()
        .filter(|q| *q >= int(min) && *q <= int(max))
        .map(Some)
        .ok_or_else(|| format!("{name} must be a number from {min} to {max}, not \"{}\".", shorten(text.trim())))
}

/// The grading scale.
struct Scale {
    max: Q,
    /// What a grade without a sign is multiplied with: 1, or 100 for 0.88.
    factor: Q,
    unit: &'static str,
}

impl Scale {
    fn on(&self, v: &Value) -> Q {
        match v.kind {
            Kind::Plain => &v.q * &self.factor,
            _ => &v.q * &self.max / int(100),
        }
    }

    /// 2 decimals, or more if the grade would otherwise look equal to a mark that it
    /// only comes close to.
    fn show(&self, q: &Q, marks: &[&Q]) -> String {
        let places = (2..9)
            .find(|p| {
                let text = decimal(q, *p, Round::Nearest);
                marks.iter().all(|m| *m == q || decimal(m, 9, Round::Nearest) != text)
            })
            .unwrap_or(9);
        format!("{}{}", decimal(q, places, Round::Nearest), self.unit)
    }
}

/// Decides how grades without a % sign are meant. `what` is the name of each.
fn scale(grades: &[(String, Value)], max_grade: Option<Q>, notes: &mut Vec<String>) -> Result<Scale, String> {
    let hundred = int(100);
    let given = max_grade.is_some();
    let max = max_grade.unwrap_or_else(|| hundred.clone());
    let mut scale = Scale { unit: if max == hundred { "%" } else { "" }, max, factor: int(1) };
    let one = int(1);
    let plain: Vec<&(String, Value)> = grades.iter().filter(|(_, v)| v.kind == Kind::Plain && !v.q.is_zero()).collect();
    if !given {
        if let Some((_, largest)) = plain.iter().max_by(|a, b| a.1.q.cmp(&b.1.q)) {
            let below = plain.iter().find(|(_, v)| v.q < one);
            if largest.q <= one {
                let Some((_, example)) = below else {
                    return Err("The grade 1 can be 1% or 100%. Write the % sign.".into());
                };
                scale.factor = hundred.clone();
                notes.push(format!(
                    "Grades up to 1 were read as parts of 1, so {} is {}%. Write a % sign if you mean less than 1%.",
                    example.text,
                    decimal(&(&example.q * &hundred), 9, Round::Nearest)
                ));
            } else if let Some((what, v)) = below {
                return Err(format!(
                    "{what}: {} can be {}% or {}%, next to grades like {}. Write the % sign.",
                    v.text,
                    v.text,
                    decimal(&(&v.q * &hundred), 9, Round::Nearest),
                    largest.text
                ));
            } else if largest.q <= int(20) {
                return Err(format!(
                    "Grades of {} or less look like a scale that does not go to 100. Set max_grade (highest possible grade) to the top of your scale, such as 4, 10 or 20. If they are percentages, write {}%.",
                    largest.text, largest.text
                ));
            } else if let Some((_, v)) = plain.iter().find(|(_, v)| v.q <= int(10)) {
                notes.push(format!("{} was read as {}%.", v.text, v.text));
            }
        }
    } else if scale.max != hundred {
        if let Some((_, v)) = grades.iter().find(|(_, v)| v.kind != Kind::Plain) {
            notes.push(format!(
                "Percentages and points were converted in proportion to the highest grade: {} is {} of {}. Your school may convert differently.",
                v.text,
                decimal(&scale.on(v), 2, Round::Nearest),
                decimal(&scale.max, 2, Round::Nearest)
            ));
        }
    }
    let mut extra = Vec::new();
    for (what, v) in grades {
        let q = scale.on(v);
        if q > &scale.max * int(2) {
            return Err(match v.kind {
                Kind::Points => format!("{what}: {} is more than twice the points possible. Write the points earned first, then the points possible, like 45/50.", v.text),
                _ => format!(
                    "{what}: {} is more than twice the highest grade, {}{}. Write points with the points possible, like 45/50{}.",
                    v.text,
                    decimal(&scale.max, 2, Round::Nearest),
                    scale.unit,
                    if given { "" } else { ", or set max_grade if your scale goes higher" }
                ),
            });
        }
        if q > scale.max {
            extra.push(v.text.clone());
        }
    }
    if !extra.is_empty() {
        extra.truncate(5);
        notes.push(format!("More than the highest grade, so extra credit was assumed: {}.", extra.join(", ")));
    }
    Ok(scale)
}

/// What both ways of asking come down to. Weights are in percent of the course.
struct Course {
    scale: Scale,
    target: Option<Q>,
    /// Sum of score × weight.
    earned: Q,
    graded: Q,
    left: Q,
    /// What is left, as in "on the final".
    left_name: String,
    /// "the final" is one thing; several get an average.
    single: bool,
    points: Option<Q>,
}

pub fn calculate(input: &Input) -> Result<Grade, String> {
    let filled = |s: &str| !s.trim().is_empty();
    let mut notes = Vec::new();
    let max_grade = setting(input.max_grade, "max_grade", 1, MAX_GRADE_LIMIT)?;
    let points = setting(input.final_points, "final_points", 1, MAX_POINTS)?;
    let total = setting(input.weights_total, "weights_total", 1, MAX_WEIGHTS_TOTAL)?;
    let target = if filled(input.target) { Some(value(input.target, "target", &mut notes)?) } else { None };
    if filled(input.categories) {
        if filled(input.current) || filled(input.final_weight) {
            notes.push("The list of categories was used. The current grade and the weight of the final were ignored, because the list already says both.".into());
        }
        return from_categories(input.categories, target, max_grade, points, total, notes);
    }
    let need = |what: &str| {
        Err(format!("Enter {what}. To find the score needed on a final: current (88), final_weight (25%) and target (90). To work out a course grade: categories, one \"name, score, weight\" per line."))
    };
    if !filled(input.current) {
        return need("the current grade (current), or categories");
    }
    if !filled(input.final_weight) {
        return need("how much the final counts (final_weight)");
    }
    if total.is_some() {
        notes.push("weights_total was not used. It is only for categories.".into());
    }
    let current = value(input.current, "current", &mut notes)?;
    let weight = final_weight(input.final_weight, &mut notes)?;
    let mut grades = vec![("current".to_string(), current.clone())];
    grades.extend(target.iter().map(|t| ("target".to_string(), t.clone())));
    let scale = scale(&grades, max_grade, &mut notes)?;
    let graded = int(100) - &weight;
    if graded.is_zero() {
        notes.push("The final counts for the whole grade, so the current grade has no effect.".into());
    }
    let now = scale.on(&current);
    let course = Course {
        target: target.as_ref().map(|t| scale.on(t)),
        earned: &now * &graded,
        graded,
        left: weight,
        left_name: "the final".into(),
        single: true,
        points,
        scale,
    };
    Ok(answer(course, Some(now), Vec::new(), notes))
}

fn final_weight(text: &str, notes: &mut Vec<String>) -> Result<Q, String> {
    let name = "final_weight";
    let v = value(text, name, notes)?;
    let one = int(1);
    let percent = |q: &Q| decimal(q, 9, Round::Nearest);
    let q = match v.kind {
        Kind::Points => {
            notes.push(format!("The weight {} was read as {}% of the course grade, with the final included in the total.", v.text, decimal(&v.q, 2, Round::Nearest)));
            v.q
        }
        Kind::Plain if v.q == one => return Err(format!("{name}: 1 can be 1% or the whole grade. Write 1% or 100%.")),
        Kind::Plain if v.q < one && !v.q.is_zero() => {
            let q = &v.q * int(100);
            notes.push(format!("The weight {} was read as {}%. Write {}% if you mean less than 1%.", v.text, percent(&q), v.text));
            q
        }
        Kind::Percent if v.q < one && !v.q.is_zero() => {
            notes.push(format!("The weight {} is less than 1%. If you mean {}%, write that.", v.text, percent(&(&v.q * int(100)))));
            v.q
        }
        _ => v.q,
    };
    if q.is_zero() {
        return Err(format!("{name} is 0, so the final cannot change your grade. Enter how much it counts, such as 25%."));
    }
    if q > int(100) {
        return Err(format!("{name} is \"{}\", more than 100% of the grade. Enter a percentage up to 100, or points as final/total, like 100/500.", shorten(&v.text)));
    }
    Ok(q)
}

fn from_categories(
    text: &str,
    target: Option<Value>,
    max_grade: Option<Q>,
    mut points: Option<Q>,
    total: Option<Q>,
    mut notes: Vec<String>,
) -> Result<Grade, String> {
    let rows = table::read(text, max_grade.is_some() || total.is_some(), &mut notes)?;
    let mut grades: Vec<(String, Value)> = rows.iter().filter_map(|r| r.score.clone().map(|s| (r.name.clone(), s))).collect();
    grades.extend(target.iter().map(|t| ("target".to_string(), t.clone())));
    let scale = scale(&grades, max_grade, &mut notes)?;

    let by_points = rows[0].weight.is_none();
    let weights = weights(&rows, total, &mut notes)?;
    let hundred = int(100);
    let listed: Q = weights.iter().sum();
    let unlisted = &hundred - &listed;

    let (mut earned, mut graded) = (Vec::new(), Q::zero());
    let mut open: Vec<usize> = Vec::new();
    let mut categories = Vec::new();
    let mut lines = Vec::new();
    let mut terms = Vec::new();
    let mut all_exact = true;
    for (i, (row, weight)) in rows.iter().zip(&weights).enumerate() {
        let score = row.score.as_ref().map(|s| scale.on(s));
        let w = shown(weight);
        let adds = score.as_ref().map(|s| s * weight);
        match (&score, &adds) {
            (Some(s), Some(a)) => {
                earned.push(a.clone());
                graded += weight;
                let shown_score = shown(s);
                all_exact &= shown_score.1 && w.1;
                terms.push(format!("{} × {}%", shown_score.0, w.0));
                lines.push(format!("{}: {} × {}% adds {}", row.name, scale.show(s, &[]), decimal(weight, 2, Round::Nearest), scale.show(&(a / &hundred), &[])));
            }
            _ => {
                if !weight.is_zero() {
                    open.push(i);
                }
                lines.push(format!("{}: not graded yet, {}%", row.name, decimal(weight, 2, Round::Nearest)));
            }
        }
        categories.push(Category {
            name: row.name.clone(),
            graded: score.is_some(),
            score: score.as_ref().map(|s| float(s, 4)),
            weight_percent: float(weight, 4),
            adds: float(&(adds.unwrap_or_else(Q::zero) / &hundred), 4),
        });
    }
    let earned = sum(&earned);
    let left = &hundred - &graded;
    if unlisted.is_positive() {
        lines.push(format!("Not listed: {}%, treated as not graded yet", decimal(&unlisted, 2, Round::Nearest)));
    }
    let pieces = open.len() + usize::from(unlisted.is_positive());
    let single = pieces == 1;
    // The points possible may already be known.
    if let (true, false, [i]) = (single, unlisted.is_positive(), &open[..]) {
        if let Some(known) = &rows[*i].out_of {
            match &points {
                Some(p) if p != known => {
                    return Err(format!("final_points is {}, but {} has {} points possible in the list. Correct one of them.", decimal(p, 4, Round::Nearest), rows[*i].name, decimal(known, 4, Round::Nearest)))
                }
                _ => points = Some(known.clone()),
            }
        }
    } else if points.is_some() && pieces > 1 {
        return Err(format!("final_points works only if one thing is not graded yet, but here there are {pieces}. Leave it empty, or combine them into one line."));
    } else if points.is_some() && pieces == 0 {
        notes.push("Everything is graded, so final_points was not used.".into());
    } else if by_points && unlisted.is_positive() && single && points.is_none() {
        // The rest of a course that is counted in points.
        let course: Q = rows.iter().filter_map(|r| r.out_of.clone()).sum::<Q>() * &hundred / &listed;
        points = Some(course * &unlisted / &hundred);
    }
    let left_name = match (&open[..], unlisted.is_positive()) {
        ([i], false) => rows[*i].name.clone(),
        _ => "what is not graded yet".into(),
    };

    let now = (!graded.is_zero()).then(|| &earned / &graded);
    let mut calculation = Vec::new();
    if let Some(now) = &now {
        let sum = shown(&(&earned / &hundred));
        let now = shown(now);
        let g = shown(&graded);
        if terms.len() <= MAX_WRITTEN {
            calculation.push(format!("Earned so far: {} {} {}", terms.join(" + "), sign(all_exact && sum.1), sum.0));
        } else {
            calculation.push(format!("Earned so far: sum of score × weight {} {}", sign(sum.1), sum.0));
        }
        if graded != hundred {
            calculation.push(format!("Current grade: {} ÷ {}% {} {}", sum.0, g.0, sign(sum.1 && g.1 && now.1), now.0));
        }
    }
    let course = Course { target: target.as_ref().map(|t| scale.on(t)), scale, earned, graded, left, left_name, single, points };
    let mut grade = answer(course, now, calculation, notes);
    grade.categories = categories;
    grade.lines = lines;
    Ok(grade)
}

/// Weights in percent of the course.
fn weights(rows: &[table::Row], total: Option<Q>, notes: &mut Vec<String>) -> Result<Vec<Q>, String> {
    let (one, hundred) = (int(1), int(100));
    let text = |q: &Q| decimal(q, 4, Round::Nearest);
    let given: Vec<&Value> = rows.iter().filter_map(|r| r.weight.as_ref()).collect();
    if given.is_empty() {
        let max: Vec<Q> = rows.iter().filter_map(|r| r.out_of.clone()).collect();
        let sum: Q = max.iter().sum();
        let full = total.unwrap_or_else(|| sum.clone());
        if sum > full {
            return Err(format!("The points possible add up to {}, more than weights_total ({}). Correct one of them.", text(&sum), text(&full)));
        }
        if sum < full {
            notes.push(format!("The points possible add up to {} of {}. The other {} were treated as not graded yet.", text(&sum), text(&full), text(&(&full - &sum))));
        }
        return Ok(max.iter().map(|m| m * &hundred / &full).collect());
    }
    let sum: Q = given.iter().map(|w| &w.q).sum();
    if sum.is_zero() {
        return Err("All weights are 0. At least one category needs a weight above 0.".into());
    }
    let any_percent = given.iter().any(|w| w.kind == Kind::Percent);
    let largest = given.iter().map(|w| &w.q).max().cloned().unwrap_or_else(Q::zero);
    let mut unit = "%";
    let mut full = hundred.clone();
    if let Some(total) = total {
        if any_percent && total != hundred {
            return Err("weights_total is for weights without a % sign, such as points or credits. Leave it empty, or remove the % signs.".into());
        }
        unit = if total == hundred { "%" } else { "" };
        full = total;
    } else if !any_percent && largest <= one {
        if !given.iter().any(|w| w.q < one && !w.q.is_zero()) {
            return Err("Weights of 1 can be 1%, or equal shares. Write percentages, like 50% and 50%, or set weights_total to what they add up to.".into());
        }
        if sum > one {
            return Err(format!("The weights add up to {}. Weights written like 0.25 must not add up to more than 1. Correct them, or write percentages.", text(&sum)));
        }
        notes.push("The weights were read as parts of 1, so 0.25 is 25%.".into());
        full = one;
        unit = "";
    } else if let Some(w) = given.iter().find(|w| w.kind == Kind::Plain && w.q < one && !w.q.is_zero()) {
        return Err(format!("The weight {} can be {}% or {}%, next to weights above 1. Write all weights with a % sign.", w.text, w.text, text(&(&w.q * &hundred))));
    } else if !any_percent && given.len() > 1 && largest <= int(5) {
        return Err(format!(
            "The weights add up to only {}. If they are shares or credits, set weights_total to {}. If they are percentages of the grade, write them with a % sign.",
            text(&sum),
            text(&sum)
        ));
    }
    if sum != full {
        let off = (&sum - &full).abs();
        if off <= &full / int(1000) {
            notes.push(format!("The weights add up to {}{unit}. That is close enough to {}{unit} to be rounding, so they were scaled to it.", text(&sum), text(&full)));
            full = sum;
        } else if sum > full {
            let fix = if any_percent {
                "Correct them. If one is extra credit, add its points to the score of another category instead.".to_string()
            } else {
                format!("Correct them. If they are points or shares, set weights_total to {}.", text(&sum))
            };
            return Err(format!("The weights add up to {}{unit}, more than {}{unit}. {fix}", text(&sum), text(&full)));
        } else {
            notes.push(format!(
                "The weights add up to {}{unit}, not {}{unit}. The other {}{unit} was treated as not graded yet. If that is wrong, correct the weights.",
                text(&sum),
                text(&full),
                text(&(&full - &sum))
            ));
        }
    }
    let zeros = given.iter().filter(|w| w.q.is_zero()).count();
    if zeros > 0 {
        notes.push(format!("{zeros} {} a weight of 0 and no effect.", if zeros == 1 { "category has" } else { "categories have" }));
    }
    Ok(given.iter().map(|w| &w.q * &hundred / &full).collect())
}

fn answer(c: Course, now: Option<Q>, mut calculation: Vec<String>, notes: Vec<String>) -> Grade {
    let Course { scale, target, earned, graded, left, left_name, single, points } = c;
    let (zero, hundred) = (Q::zero(), int(100));
    let max = scale.max.clone();
    let so_far = &earned / &hundred;
    let grade_with = |score: &Q| &so_far + score * &left / &hundred;
    let (worst, best) = (grade_with(&zero), grade_with(&max));
    let marks: Vec<&Q> = target.iter().chain([&max, &zero]).collect();
    let show = |q: &Q| scale.show(q, &marks);
    let max_text = show(&max);
    let of_max = if scale.unit.is_empty() { format!(" (highest grade: {max_text})") } else { String::new() };
    let left_text = decimal(&left, 2, Round::Nearest);
    let on = if single && left_name == "the final" { left_name.clone() } else { format!("{left_name} ({left_text}% of the grade)") };

    let mut needed = None;
    let mut needed_points = None;
    let mut status = None;
    let text = match &target {
        None if left.is_zero() => format!("Your course grade is {}{of_max}.", show(&worst)),
        None => {
            if let (Some(now), true) = (&now, calculation.is_empty()) {
                let (n, g, m, l, b) = (shown(now), shown(&graded), shown(&max), shown(&left), shown(&best));
                calculation.push(format!("Best: {} × {}% + {} × {}% {} {}", n.0, g.0, m.0, l.0, sign(n.1 && g.1 && l.1 && m.1 && b.1), b.0));
            }
            let range = format!("You can still finish between {} and {}{of_max}.", show(&worst), show(&best));
            match &now {
                Some(now) => format!("Your current grade is {}. {range}", show(now)),
                None => format!("Nothing is graded yet. {range}"),
            }
        }
        Some(t) if left.is_zero() => {
            let reached = worst >= *t;
            status = Some(if reached { Status::Reached } else { Status::Missed });
            let gap = decimal(&(&worst - t).abs(), 2, Round::Up);
            let gap = match (scale.unit.is_empty(), gap == "1") {
                (true, _) => gap,
                (_, true) => "1 percentage point".into(),
                _ => format!("{gap} percentage points"),
            };
            format!(
                "Your course grade is {}{of_max}. Everything is graded, and the target of {} is {}.",
                show(&worst),
                show(t),
                if reached { "reached".to_string() } else { format!("missed by {gap}") }
            )
        }
        Some(t) => {
            let need = (t * &hundred - &earned) / &left;
            let mut up = decimal(&need, 2, Round::Up);
            // A highest grade such as 4.333 must stay reachable.
            if need <= max && up.parse::<f64>().is_ok_and(|u| u > float(&max, 9)) {
                up = decimal(&max, 9, Round::Nearest);
            }
            let up_text = format!("{up}{}{}", scale.unit, if exact(&need, 2) { "" } else { " (rounded up)" });
            // The formula, with the rounded parts marked.
            let (a, b, l, r) = (shown(t), shown(&so_far), shown(&left), shown(&need));
            let first = match &now {
                Some(now) if calculation.is_empty() => {
                    let (n, g) = (shown(now), shown(&graded));
                    format!("({} − {} × {}%) ÷ {}% {} ", a.0, n.0, g.0, l.0, sign(n.1 && g.1 && a.1 && l.1 && b.1))
                }
                _ => String::new(),
            };
            calculation.push(format!("Needed: {first}({} − {}) ÷ {}% {} {}", a.0, b.0, l.0, sign(a.1 && b.1 && l.1 && r.1), r.0));

            let average = if single { "" } else { "an average of " };
            let in_points = points.as_ref().map(|p| {
                let q = &need / &max * p;
                let whole = decimal(&q, 0, Round::Up);
                let text = decimal(&q, 2, Round::Up);
                needed_points = Some(text.parse().unwrap_or(f64::NAN));
                let whole = if text == whole { String::new() } else { format!(", so {whole} if only whole points are given") };
                format!(" That is {text} of {} points{whole}.", decimal(p, 4, Round::Nearest))
            });
            needed = Some(up.parse().unwrap_or(f64::NAN));
            if need > max {
                status = Some(Status::NotReachable);
                format!(
                    "You would need {average}{up_text} on {on} to finish with {}{of_max}. That is more than {max_text}, so it is not reachable without extra credit. With {max_text} you finish with {}.",
                    show(t),
                    show(&best)
                )
            } else if !need.is_positive() {
                status = Some(Status::AlreadyReached);
                needed_points = None;
                format!("You already have your target of {}{of_max}. Even with 0{} on {on} you finish with {}.", show(t), scale.unit, show(&worst))
            } else {
                status = Some(Status::Reachable);
                format!(
                    "You need {average}at least {up_text} on {on} to finish with {}{of_max}.{}",
                    show(t),
                    in_points.unwrap_or_default()
                )
            }
        }
    };
    let scores = [100, 90, 80, 70, 60, 50, 0].map(|p| &max * int(p) / &hundred);
    let outcomes: Vec<(&Q, Q)> = if left.is_zero() { Vec::new() } else { scores.iter().map(|s| (s, grade_with(s))).collect() };
    let what_if = outcomes.iter().map(|(s, g)| WhatIf { score: float(s, 4), course_grade: float(g, 4) }).collect();
    let percent = |q: &Q| decimal(q, 2, Round::Nearest);
    let mut summary = Vec::new();
    if let Some(now) = &now {
        summary.push(format!("Current grade: {} ({}% of the course is graded)", show(now), percent(&graded)));
    }
    let mut table = Vec::new();
    if !left.is_zero() {
        summary.push(format!("Best still possible: {}", show(&best)));
        summary.push(format!("Worst still possible: {}", show(&worst)));
        table = outcomes.iter().map(|(s, g)| format!("{} → {}", show(s), show(g))).collect();
    }
    Grade {
        text,
        needed,
        needed_points,
        status,
        target: target.as_ref().map(|t| float(t, 4)),
        current_grade: now.as_ref().map(|n| float(n, 4)),
        worst_possible: float(&worst, 4),
        best_possible: float(&best, 4),
        max_grade: float(&max, 9),
        graded_weight_percent: float(&graded, 4),
        ungraded_weight_percent: float(&left, 4),
        calculation,
        categories: Vec::new(),
        what_if,
        notes,
        lines: Vec::new(),
        summary,
        table,
    }
}

impl Grade {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let mut out = format!("{}\n\n{}\n", self.text, self.summary.join("\n"));
        if !self.lines.is_empty() {
            out += &format!("\nCategories\n{}\n", self.lines.join("\n"));
        }
        if !self.calculation.is_empty() {
            out += &format!("\nCalculation\n{}\n", self.calculation.join("\n"));
        }
        if !self.table.is_empty() {
            let left = if self.categories.is_empty() { "the final" } else { "the ungraded part" };
            out += &format!("\nScore on {left} → course grade\n{}\n", self.table.join("\n"));
        }
        if !self.notes.is_empty() {
            out += "\nNotes";
            for note in &self.notes {
                out += &format!("\n- {note}");
            }
        }
        out.trim_end().to_string()
    }
}
