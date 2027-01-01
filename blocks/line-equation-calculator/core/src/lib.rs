//! The equation of a straight line from two points, a point and a slope, a slope and an
//! intercept, or an equation, in exact fractions.
//!
//! `parse` reads the input, `format` writes numbers and equations. Values beyond what is needed
//! are checked against the line, so that a contradiction is an error and not a silent choice.
mod format;
mod parse;

use num_rational::BigRational as Q;
use num_traits::{One, Signed, ToPrimitive, Zero};
use parse::{Linear, Point};
use serde::Serialize;

/// Longest text of a field.
pub const MAX_CHARS: usize = 500;
/// Most digits of the numerator and of the denominator of an input value.
pub const MAX_DIGITS: u32 = 20;
pub const MAX_NESTING: usize = 20;
/// Significant digits of rounded decimals.
pub const DECIMAL_DIGITS: u32 = 10;

#[derive(Debug, Clone, Copy, Default)]
pub struct Input<'a> {
    pub point: &'a str,
    pub point2: &'a str,
    pub slope: &'a str,
    pub intercept: &'a str,
    pub equation: &'a str,
    pub through: &'a str,
}

#[derive(Debug, Clone, PartialEq)]
enum Line {
    Vertical { x: Q },
    Sloped { m: Q, b: Q },
}

/// A parallel or perpendicular line.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Related {
    pub equation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equation_decimal: Option<String>,
    pub standard: String,
    pub slope: Option<String>,
}

/// Everything about the line. None is null: it does not exist, or was not asked for.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Answer {
    /// "y = (1/3)x + 5/3" or "x = 4".
    pub equation: String,
    pub read_as: String,
    pub slope_intercept: Option<String>,
    /// Only if the equation has a fraction; with "≈" if a value is rounded.
    pub equation_decimal: Option<String>,
    pub point_slope: Option<String>,
    pub standard: String,
    pub slope: Option<String>,
    pub slope_decimal: Option<String>,
    pub angle_degrees: String,
    pub inclination_degrees: String,
    pub y_intercept: Option<String>,
    pub y_intercept_decimal: Option<String>,
    pub x_intercept: Option<String>,
    pub x_intercept_decimal: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_decimal: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub midpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub midpoint_decimal: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parallel: Option<Related>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub perpendicular: Option<Related>,
    pub steps: Vec<String>,
    pub notes: Vec<String>,
    /// Lines of the report that have exact and decimal values together.
    #[serde(skip)]
    details: Vec<String>,
}

impl Line {
    fn through(p: &Point, slope: Option<&Q>) -> Line {
        match slope {
            None => Line::Vertical { x: p.x.clone() },
            Some(m) => Line::Sloped { m: m.clone(), b: &p.y - m * &p.x },
        }
    }

    fn from_linear(l: &Linear) -> Result<Line, String> {
        if !l.y.is_zero() {
            return Ok(Line::Sloped { m: -&l.x / &l.y, b: -&l.c / &l.y });
        }
        if !l.x.is_zero() {
            return Ok(Line::Vertical { x: -&l.c / &l.x });
        }
        Err(if l.c.is_zero() {
            "This is true for every x and y, so it is not one line.".into()
        } else {
            "x and y cancel out and no point makes this true, so it is not a line.".into()
        })
    }

    fn slope(&self) -> Option<&Q> {
        match self {
            Line::Vertical { .. } => None,
            Line::Sloped { m, .. } => Some(m),
        }
    }

    /// None if the perpendicular is vertical.
    fn perpendicular_slope(&self) -> Option<Q> {
        match self {
            Line::Vertical { .. } => Some(Q::zero()),
            Line::Sloped { m, .. } => (!m.is_zero()).then(|| -m.recip()),
        }
    }

    fn contains(&self, p: &Point) -> bool {
        match self {
            Line::Vertical { x } => *x == p.x,
            Line::Sloped { m, b } => p.y == m * &p.x + b,
        }
    }

    fn text(&self) -> String {
        format::equation(self, &format::fraction)
    }

    fn related(&self) -> Related {
        Related {
            equation: self.text(),
            equation_decimal: format::equation_decimal(self),
            standard: format::standard(self),
            slope: self.slope().map(format::fraction),
        }
    }
}

fn slope_text(m: Option<&Q>) -> String {
    m.map_or("undefined".into(), format::fraction)
}

/// A number next to an operator: negative ones and fractions need parentheses.
fn operand(q: &Q) -> String {
    if q.is_negative() || !q.is_integer() {
        format!("({})", format::fraction(q))
    } else {
        format::fraction(q)
    }
}

/// What was entered, as exact values.
struct Given {
    points: Vec<Point>,
    /// Some(None) is an undefined slope.
    slope: Option<Option<Q>>,
    intercept: Option<Q>,
    equation: Option<Line>,
    through: Option<Point>,
}

fn read(input: &Input, notes: &mut Vec<String>) -> Result<Given, String> {
    let filled = |text: &str| !text.trim().is_empty();
    let named = |name: &'static str| move |e: String| format!("\"{name}\": {e}");
    let mut points = Vec::new();
    if filled(input.point) {
        points = parse::points(input.point, notes).map_err(named("point"))?;
    }
    if filled(input.point2) {
        points.extend(parse::points(input.point2, notes).map_err(named("point2"))?);
    }
    if points.len() > 2 {
        return Err("More than two points were entered. Use one in \"point\" and one in \"point2\".".into());
    }
    let slope = if filled(input.slope) { Some(parse::slope(input.slope, notes).map_err(named("slope"))?) } else { None };
    let intercept = if filled(input.intercept) {
        let hint = |e: String| {
            let is_point = input.intercept.contains(['(', ',', ';']);
            format!("\"intercept\": {e}{}", if is_point { " Enter only the y value: 5 for (0, 5)." } else { "" })
        };
        Some(parse::number(input.intercept, notes).map_err(hint)?)
    } else {
        None
    };
    let equation = if filled(input.equation) {
        Some(parse::equation(input.equation, notes).and_then(|l| Line::from_linear(&l)).map_err(named("equation"))?)
    } else {
        None
    };
    let mut through = Vec::new();
    if filled(input.through) {
        through = parse::points(input.through, notes).map_err(named("through"))?;
        if through.len() > 1 {
            return Err("\"through\": Enter only one point.".into());
        }
    }
    Ok(Given { points, slope, intercept, equation, through: through.pop() })
}

/// The line, how it was given, and the steps that lead to it.
fn solve(g: &Given) -> Result<(Line, String, Vec<String>), String> {
    let mut steps = Vec::new();
    let from_slope = |p: &Point, m: Option<&Q>, steps: &mut Vec<String>| {
        let line = Line::through(p, m);
        if let Line::Sloped { m, b } = &line {
            if !p.x.is_zero() {
                steps.push(format!("Intercept: b = y1 - m × x1 = {} - {} × {} = {}", operand(&p.y), operand(m), operand(&p.x), format::fraction(b)));
            }
        }
        line
    };
    let (line, read_as) = match (g.points.as_slice(), &g.slope, &g.intercept, &g.equation) {
        ([p, q], ..) => {
            if p == q {
                return Err(format!("Both points are {}. One point does not determine a line: enter a different second point, or a slope.", format::point(p)));
            }
            let (rise, run) = (&q.y - &p.y, &q.x - &p.x);
            let quotient = format!("({} - {})/({} - {})", operand(&q.y), operand(&p.y), operand(&q.x), operand(&p.x));
            let m = (!run.is_zero()).then(|| &rise / &run);
            steps.push(match &m {
                Some(m) => format!("Slope: m = (y2 - y1)/(x2 - x1) = {quotient} = {}", format::fraction(m)),
                None => format!("Slope: m = (y2 - y1)/(x2 - x1) = {quotient} divides by 0, so the slope is undefined and the line is vertical"),
            });
            (from_slope(p, m.as_ref(), &mut steps), format!("the line through {} and {}", format::point(p), format::point(q)))
        }
        ([p], Some(m), ..) => {
            let line = from_slope(p, m.as_ref(), &mut steps);
            let slope = m.as_ref().map_or("undefined slope".into(), |m| format!("slope {}", format::fraction(m)));
            (line, format!("the line through {} with {slope}", format::point(p)))
        }
        (_, Some(m), Some(b), _) => {
            let Some(m) = m else {
                return Err("A vertical line has no y-intercept, so \"slope\" undefined and \"intercept\" do not go together. Enter a point of the line instead of the intercept.".into());
            };
            (Line::Sloped { m: m.clone(), b: b.clone() }, format!("the line with slope {} and y-intercept {}", format::fraction(m), format::fraction(b)))
        }
        (_, _, _, Some(line)) => {
            if let Line::Sloped { .. } = line {
                steps.push(format!("Solve the equation for y: {}", line.text()));
            } else {
                steps.push(format!("Solve the equation for x: {}", line.text()));
            }
            (line.clone(), format!("the equation {}", format::standard(line)))
        }
        ([p], None, Some(b), None) => {
            if p.x.is_zero() {
                return Err(format!("The point {} is on the y-axis, so with a y-intercept it does not determine a line. Enter another point or a slope.", format::point(p)));
            }
            let m = (&p.y - b) / &p.x;
            steps.push(format!("Slope from (0, b) to the point: m = (y1 - b)/x1 = ({} - {})/{} = {}", operand(&p.y), operand(b), operand(&p.x), format::fraction(&m)));
            (Line::Sloped { m, b: b.clone() }, format!("the line through {} with y-intercept {}", format::point(p), format::fraction(b)))
        }
        (points, slope, intercept, None) => {
            let have = match (points.len(), slope, intercept) {
                (1, ..) => "Only one point was entered. Add \"point2\", \"slope\" or \"intercept\".",
                (_, Some(_), _) => "Only a slope was entered. Add \"point\" or \"intercept\".",
                (_, _, Some(_)) => "Only an intercept was entered. Add \"slope\" or \"point\".",
                _ if g.through.is_some() => "\"through\" is only for the parallel and perpendicular lines. Enter the line itself too: two points, a point and a slope, or an equation.",
                _ => "Enter two points, a point and a slope, a slope and a y-intercept, or an equation.",
            };
            return Err(have.into());
        }
    };
    check(g, &line, &read_as)?;
    Ok((line, read_as, steps))
}

/// Everything that was entered must fit the line.
fn check(g: &Given, line: &Line, read_as: &str) -> Result<(), String> {
    let end = format!("does not fit {read_as} ({}). Correct or remove one of them.", line.text());
    if let Some(p) = g.points.iter().find(|p| !line.contains(p)) {
        return Err(format!("The point {} {end} For the parallel and perpendicular lines through a point, enter it in \"through\".", format::point(p)));
    }
    if let Some(m) = &g.slope {
        if m.as_ref() != line.slope() {
            return Err(format!("The slope {} {end} Its slope is {}.", slope_text(m.as_ref()), slope_text(line.slope())));
        }
    }
    if let Some(given) = &g.intercept {
        if !matches!(line, Line::Sloped { b, .. } if b == given) {
            return Err(format!("The y-intercept {} {end}", format::fraction(given)));
        }
    }
    match &g.equation {
        Some(other) if other != line => Err(format!("The equation {} {end}", format::standard(other))),
        _ => Ok(()),
    }
}

/// The angle from the direction of the x-axis: from -90 to 90 degrees, and from 0 to 180.
fn angles(line: &Line, notes: &mut Vec<String>) -> (String, String) {
    let Line::Sloped { m, .. } = line else {
        return ("90".into(), "90".into());
    };
    let angle = m.to_f64().unwrap_or(f64::NAN).atan().to_degrees();
    let texts = (format::float(angle), format::float(if m.is_negative() { angle + 180.0 } else { angle }));
    if texts.0.trim_start_matches('-') == "90" || texts.1 == "180" {
        notes.push("The angle is rounded: the line is not exactly vertical or horizontal.".into());
    }
    texts
}

pub fn calculate(input: &Input) -> Result<Answer, String> {
    let mut notes = Vec::new();
    let given = read(input, &mut notes)?;
    let (line, read_as, mut steps) = solve(&given)?;
    let zero = Q::zero;
    let (y_intercept, x_intercept) = match &line {
        Line::Vertical { x } => (None, Some(x.clone())),
        Line::Sloped { m, b } => (Some(b.clone()), (!m.is_zero()).then(|| -b / m)),
    };
    let on_y = y_intercept.map(|y| Point { x: zero(), y });
    let on_x = x_intercept.map(|x| Point { x, y: zero() });
    if let (Line::Sloped { m, b }, Some(p)) = (&line, &on_x) {
        steps.push(format!("x-intercept: x = -b/m = {}/{} = {}", operand(&-b), operand(m), format::fraction(&p.x)));
    }
    let slope = line.slope();
    let point_slope = match (slope, given.points.first().or(on_y.as_ref())) {
        (Some(m), Some(p)) => Some((format::point_slope(m, p), format::point(p))),
        _ => None,
    };
    let standard = format::standard(&line);
    if line.text() != standard {
        let k = format::common_denominator(&line);
        let first = if k.is_one() { String::new() } else { format!("multiply by {k} and ") };
        steps.push(format!("Standard form: {first}put x and y on one side: {standard}"));
    }
    let (angle, inclination) = angles(&line, &mut notes);
    let equation_decimal = format::equation_decimal(&line);

    let mut details = vec![match slope {
        Some(_) => format!("Slope-intercept form: {}", line.text()),
        None => "Slope-intercept form: none, because the line is vertical".into(),
    }];
    if let Some(d) = &equation_decimal {
        details.push(format!("In decimals: {d}"));
    }
    if let Some((text, p)) = &point_slope {
        details.push(format!("Point-slope form: {text}, from the point {p}"));
    }
    details.push(format!("Standard form: {standard}\n"));
    details.push(format!("Slope: {}", slope.map_or("undefined".into(), format::with_decimal)));
    // Of all fractions, only the slopes 0, 1 and -1 have an angle that is a fraction of degrees.
    let about = if slope.is_some_and(|m| !m.is_zero() && !m.abs().is_one()) { "≈ " } else { "" };
    details.push(match slope {
        Some(m) if m.is_negative() => format!("Angle with the x-axis: {about}{angle}°, or {inclination}° counterclockwise"),
        _ => format!("Angle with the x-axis: {about}{angle}°"),
    });
    details.push(match (&on_y, &line) {
        (Some(p), _) => format!("y-intercept: {}", format::point_with_decimal(p)),
        (_, Line::Vertical { x }) if x.is_zero() => "y-intercept: every point, because the line is the y-axis".into(),
        _ => "y-intercept: none".into(),
    });
    details.push(match (&on_x, &line) {
        (Some(p), _) => format!("x-intercept: {}", format::point_with_decimal(p)),
        (_, Line::Sloped { b, .. }) if b.is_zero() => "x-intercept: every point, because the line is the x-axis".into(),
        _ => "x-intercept: none".into(),
    });
    match &line {
        Line::Vertical { x } if x.is_zero() => notes.push("The line is the y-axis, so there is no single y-intercept.".into()),
        Line::Sloped { m, b } if m.is_zero() && b.is_zero() => notes.push("The line is the x-axis, so there is no single x-intercept.".into()),
        _ => {}
    }

    let mut answer = Answer {
        equation: line.text(),
        read_as,
        slope_intercept: slope.map(|_| line.text()),
        equation_decimal,
        point_slope: point_slope.map(|p| p.0),
        standard,
        slope: slope.map(format::fraction),
        slope_decimal: slope.map(format::decimal),
        angle_degrees: angle,
        inclination_degrees: inclination,
        y_intercept: on_y.as_ref().map(|p| format::fraction(&p.y)),
        y_intercept_decimal: on_y.as_ref().map(|p| format::decimal(&p.y)),
        x_intercept: on_x.as_ref().map(|p| format::fraction(&p.x)),
        x_intercept_decimal: on_x.as_ref().map(|p| format::decimal(&p.x)),
        distance: None,
        distance_decimal: None,
        midpoint: None,
        midpoint_decimal: None,
        parallel: None,
        perpendicular: None,
        steps,
        notes: Vec::new(),
        details,
    };
    if let [p, q] = given.points.as_slice() {
        let (dx, dy) = (&q.x - &p.x, &q.y - &p.y);
        let squared = &dx * &dx + &dy * &dy;
        let (exact, near) = format::square_root(&squared);
        let two = Q::from_integer(2.into());
        let middle = Point { x: (&p.x + &q.x) / &two, y: (&p.y + &q.y) / &two };
        answer.details.push(match &exact {
            Some(e) if *e == near => format!("\nDistance between the points: {e}"),
            Some(e) => format!("\nDistance between the points: {e} {} {near}", if e.contains('√') { "≈" } else { "=" }),
            None => format!("\nDistance between the points: ≈ {near}"),
        });
        answer.details.push(format!("Midpoint: {}", format::point_with_decimal(&middle)));
        answer.steps.push(format!("Distance: √({}² + {}²) = √{} {} {}", operand(&dx), operand(&dy), operand(&squared), if exact.as_ref().is_some_and(|e| !e.contains('√')) { "=" } else { "≈" }, near));
        answer.distance = exact;
        answer.distance_decimal = Some(near);
        answer.midpoint = Some(format::point(&middle));
        answer.midpoint_decimal = Some(format::point_decimal(&middle));
    }
    if let Some(p) = &given.through {
        let turned = line.perpendicular_slope();
        let parallel = Line::through(p, slope).related();
        let perpendicular = Line::through(p, turned.as_ref()).related();
        if line.contains(p) {
            notes.push(format!("{} is on the line, so the parallel through it is the line itself.", format::point(p)));
        }
        for (i, (name, r)) in [("Parallel", &parallel), ("Perpendicular", &perpendicular)].into_iter().enumerate() {
            let same = if r.equation == r.standard { String::new() } else { format!(", standard form {}", r.standard) };
            answer.details.push(format!("{}{name} through {}: {}{same}", if i == 0 { "\n" } else { "" }, format::point(p), r.equation));
        }
        answer.steps.push(match (slope, &turned) {
            (Some(m), Some(t)) => format!("Perpendicular slope: -1/m = -1/{} = {}", operand(m), format::fraction(t)),
            (Some(_), None) => "The line is horizontal, so the perpendicular is vertical".into(),
            _ => "The line is vertical, so the perpendicular is horizontal".into(),
        });
        answer.parallel = Some(parallel);
        answer.perpendicular = Some(perpendicular);
    }
    for note in notes {
        if !answer.notes.contains(&note) {
            answer.notes.push(note);
        }
    }
    Ok(answer)
}

impl Answer {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let mut out = format!("{}\n\nRead as: {}\n\n{}", self.equation, self.read_as, self.details.join("\n"));
        if !self.steps.is_empty() {
            out += "\n\nSteps";
            for (i, step) in self.steps.iter().enumerate() {
                out += &format!("\n{}. {step}", i + 1);
            }
        }
        if !self.notes.is_empty() {
            out += "\n\nNotes";
            for note in &self.notes {
                out += &format!("\n- {note}");
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
