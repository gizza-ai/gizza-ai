//! root-finder core: the real numbers x with f(x) = 0 or left = right. A scan finds sign changes
//! and near misses, Brent's method refines them, and every result is checked, because a pole
//! also changes the sign. Bisection and Newton's method show each step.
mod ast;
mod eval;
mod parse;
mod scan;
#[cfg(test)]
mod tests;

pub use parse::{FUNCTIONS, MAX_CHARS, MAX_DIGITS, MAX_EXPONENT, MAX_NESTING};
pub use scan::{MAX_ROOTS, POINTS};

use ast::Ast;
use eval::{compile, Setting};
use parse::{parse, quote};
use scan::{estimate, places, sample, sparse, thin, Fun, Kind, Point, Reason, Search, Window};
use serde::Serialize;

/// Without an interval, x from -WIDE to WIDE is searched.
pub const WIDE: f64 = 1e9;
/// The largest x of an interval or a start.
pub const MAX_X: f64 = 1e15;
pub const MAX_STEPS: usize = 100;
/// Digits of a root. The 15th and 16th are often off by one.
pub const DIGITS: usize = 14;
pub const TOLERANCE: f64 = 1e-10;
pub const MIN_TOLERANCE: f64 = 1e-15;
/// Poles and jumps in one answer.
pub const MAX_REJECTED: usize = 20;
pub const MAX_STRETCHES: usize = 10;
/// Without an interval, the search stays closer to 0 if there would be more roots than this.
const MANY: usize = 20;

/// Empty text means the default.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input<'a> {
    pub equation: &'a str,
    pub from: &'a str,
    pub to: &'a str,
    pub method: &'a str,
    pub start: &'a str,
    pub tolerance: Option<f64>,
    pub angle: &'a str,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Interval {
    pub from: f64,
    pub to: f64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Found {
    pub x: f64,
    /// f(x), or left - right.
    pub residual: f64,
    /// crosses, touches, edge or end
    pub kind: &'static str,
    pub iterations: usize,
    /// x can be this far off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uncertainty: Option<f64>,
    /// The same root without the tolerance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_precision: Option<f64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Rejected {
    pub x: f64,
    /// pole, jump or hole
    pub reason: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Stretch {
    pub from: f64,
    pub to: f64,
    pub meaning: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Step {
    pub n: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b: Option<f64>,
    pub x: f64,
    pub f: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slope: Option<f64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Outcome {
    /// How the input was read.
    pub equation: String,
    pub variable: String,
    /// scan, bisection or newton
    pub method: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub searched: Option<Interval>,
    pub roots: Vec<Found>,
    pub rejected: Vec<Rejected>,
    pub zero_stretches: Vec<Stretch>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Step>,
    pub notes: Vec<String>,
}

fn round(v: f64, digits: usize) -> f64 {
    let v: f64 = format!("{v:.*e}", digits.clamp(1, 17) - 1).parse().unwrap_or(v);
    if v == 0.0 { 0.0 } else { v }
}

/// Like `round`, but never below v, for a limit.
fn round_up(v: f64, digits: usize) -> f64 {
    let short = round(v, digits);
    if short >= v || !v.is_normal() {
        return short;
    }
    round(short + 10f64.powi(v.log10().floor() as i32 + 1 - digits as i32), digits)
}

/// How far off x can be, if it is not sure to 12 digits.
fn uncertainty(off: f64, size: f64, digits: usize) -> Option<f64> {
    // Without the dust of adding up.
    (off > 1e-12 * size).then(|| round_up(off * (1.0 - 1e-9), digits))
}

/// At most `digits` significant digits, without zeros at the end.
fn show(v: f64, digits: usize) -> String {
    let short = round(v, digits);
    if short != 0.0 && !(1e-6..1e15).contains(&short.abs()) { format!("{short:e}") } else { format!("{short}") }
}

fn plural(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

struct Equation {
    f: Ast,
    text: String,
    variable: String,
    notes: Vec<String>,
}

const FIELD: &str = "Equation";

/// x in "f(x)".
fn definition(text: &str) -> Option<&str> {
    let (name, rest) = text.trim().split_once('(')?;
    let inside = rest.trim_end().strip_suffix(')')?.trim();
    let single = name.trim().chars().count() == 1 && name.trim().chars().all(char::is_alphabetic) && name.trim() != "e";
    (single && !inside.is_empty() && inside.chars().all(|c| c.is_alphanumeric() || c == '_') && inside.chars().next().is_some_and(char::is_alphabetic)).then_some(inside)
}

fn read(text: &str) -> Result<Equation, String> {
    let err = |t: String| Err(format!("{FIELD}: {t}"));
    if text.chars().nth(MAX_CHARS).is_some() {
        return err(format!("too long. At most {MAX_CHARS} characters are possible."));
    }
    if text.trim().is_empty() {
        return err("missing. Enter for example cos(x) = x, or x^3 - 2x - 5 for x^3 - 2x - 5 = 0.".into());
    }
    if let Some(c) = text.chars().find(|c| matches!(c, '<' | '>' | '≤' | '≥' | '≠')) {
        return err(format!("“{c}” is not possible, only an equation with =. For a condition such as x > 0, set the interval instead."));
    }
    let clean = text.replace("==", "=").replace('＝', "=");
    let mut sides: Vec<&str> = clean.split('=').collect();
    let mut given = None;
    if sides.len() > 1 {
        given = definition(sides[0]).map(str::to_string);
        if given.is_some() {
            sides.remove(0);
        }
    }
    if sides.len() > 2 {
        return err("there is more than one equals sign. Enter one equation at a time, such as x^2 = 2.".into());
    }
    let mut notes = Vec::new();
    let mut parts = Vec::new();
    for s in &sides {
        let p = parse(s, FIELD, false)?;
        for n in p.notes {
            if !notes.contains(&n) {
                notes.push(n);
            }
        }
        parts.push(p.ast);
    }
    let zero = |a: &Ast| matches!(a, Ast::Num(n) if n.v == 0.0);
    let mut text = format!("{} = {}", parts[0].text(), parts.get(1).map_or("0".into(), Ast::text));
    let right = if parts.len() == 2 { parts.pop() } else { None };
    let left = parts.remove(0);
    let f = match right {
        None => left,
        Some(r) if zero(&r) => left,
        Some(r) if zero(&left) => {
            text = format!("{} = 0", r.text());
            r
        }
        Some(r) => {
            // y = x^2 - 4 is a function here, not an equation with two unknowns.
            let named = |a: &Ast, b: &Ast| matches!(a, Ast::Var(v) if v == "y" || v == "f") && b.vars().len() == 1 && !b.vars().iter().any(|v| matches!(a, Ast::Var(w) if v == w));
            let function = if named(&left, &r) { Some((left.text(), r.clone())) } else if named(&r, &left) { Some((r.text(), left.clone())) } else { None };
            match function {
                Some((name, g)) => {
                    text = format!("{} = 0", g.text());
                    notes.push(format!("{name} is read as the name of the function, so this finds where {name} = 0."));
                    g
                }
                None => Ast::Sum(vec![(false, left), (true, r)]),
            }
        }
    };
    let vars = f.vars();
    let variable = match vars.as_slice() {
        [] => return err(format!("there is no unknown in {}. Use a letter such as x.", quote(&text))),
        [v] => v.clone(),
        many => {
            let list = many.iter().take(6).cloned().collect::<Vec<_>>().join(", ");
            let hint = if many.iter().any(|a| many.iter().any(|b| a != b && a.to_lowercase() == b.to_lowercase())) {
                " Capital and small letters are different."
            } else if many.iter().any(|v| v == "E") {
                " For 2.71828..., write e."
            } else {
                ""
            };
            return err(format!("there can be only one unknown, but this has {list}. Write numbers for the other letters.{hint}"));
        }
    };
    if let Some(g) = given.filter(|g| *g != variable) {
        return err(format!("the function is given with {g}, but the formula has {variable}. Use the same letter."));
    }
    Ok(Equation { f, text, variable, notes })
}

/// A number such as -2, 1e-3 or 2*pi.
/// Gives the number and its rounding error.
fn number(text: &str, field: &str) -> Result<Option<(f64, f64)>, String> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let low = text.trim().to_lowercase();
    if low.contains('∞') || low.trim_start_matches(['+', '-', '−']).starts_with("inf") {
        return Err(format!("{field}: infinity is not possible. Write a number such as 1000, or leave both ends of the interval empty."));
    }
    const EXAMPLES: &str = "a number, such as 0, -2.5 or 2*pi";
    // Advice for equations, such as writing a*b*c, does not help here.
    if text.chars().count() <= MAX_CHARS {
        if let Some(word) = parse::strange_word(text) {
            let part = if word == text.trim() { String::new() } else { format!(", because of {}", quote(&word)) };
            return Err(format!("{field}: {} is not a number{part}. It must be {EXAMPLES}.", quote(text.trim())));
        }
    }
    let p = parse(text, field, true).map_err(|e| if e.contains("a number") { e } else { format!("{e} This field takes {EXAMPLES}.") })?;
    if let Some(v) = p.ast.vars().first() {
        return Err(format!("{field}: {} contains the letter {v}. It must be {EXAMPLES}.", quote(text.trim())));
    }
    let set = Setting::default();
    let v = compile(&p.ast, &set).and_then(|n| n.at(0.0, 0.0, &set)).map_err(|why| format!("{field}: {} has no value, because {why}.", quote(text.trim())))?;
    let (v, e) = (v.number(), v.scaled(0).e);
    if v.abs() > MAX_X {
        return Err(format!("{field}: must be from -1e15 to 1e15."));
    }
    Ok(Some((if v == 0.0 { 0.0 } else { v }, e)))
}

/// x as it is shown, and f there.
struct Shown {
    x: f64,
    /// If rounding x makes f worse, this belongs to the unrounded x.
    residual: f64,
    /// DIGITS digits do not show which root this is, so x has more, and its uncertainty matters.
    close: bool,
}

/// x with DIGITS digits: fewer if rounding errors hide the last ones, more if x would then look
/// like another root or pole.
fn shown(f: &Fun, x: f64, off: f64, kind: Kind) -> Shown {
    let sure = if off > 0.0 && x != 0.0 { (-(off / x.abs()).log10()).ceil().clamp(1.0, DIGITS as f64) as usize } else { DIGITS };
    let close = sure == DIGITS && crowded(f, x, (round(x, DIGITS) - x).abs(), kind);
    // x = 123456789012345 has one digit more, and all of them are right.
    let whole = x.fract() == 0.0 && x.abs() < 1e15 && f.value(x, 0.0).is_ok_and(|v| v.v == 0.0);
    let short = if close { (DIGITS + 1..17).map(|n| round(x, n)).find(|r| !crowded(f, x, (r - x).abs(), kind)).unwrap_or(x) } else if whole { x } else { round(x, sure) };
    let at = |x: f64| f.value(x, 0.0).ok().map(|v| v.number());
    let best = match (at(short), at(x)) {
        (Some(a), Some(b)) => if a.abs() <= b.abs() { a } else { b },
        (a, b) => a.or(b).unwrap_or(0.0),
    };
    Shown { x: short, residual: round(best, 3), close }
}

/// If x is changed by `error`, something else than the root at x is as close: f changes its sign
/// again within some of these steps.
fn crowded(f: &Fun, x: f64, error: f64, kind: Kind) -> bool {
    if error == 0.0 {
        return false;
    }
    // The sign on this side, or None if there is more than one.
    let side = |way: f64| {
        let mut signs = [0.5, 1.5, 2.0, 3.0, 5.0, 9.0, 17.0, 33.0, 64.0].iter().map(|n| f.value(x + way * n * error, 0.0).ok().map(|v| v.sign())).filter(|s| *s != Some(0));
        let first = signs.next();
        signs.all(|s| Some(s) == first).then_some(first.flatten())
    };
    match (side(-1.0), side(1.0), kind) {
        (Some(Some(a)), Some(Some(b)), Kind::Crosses | Kind::Touches) => (a == b) != (kind == Kind::Touches),
        (Some(_), Some(_), _) => false,
        _ => true,
    }
}

fn kind(k: Kind) -> &'static str {
    match k {
        Kind::Crosses => "crosses",
        Kind::Touches => "touches",
        Kind::Edge => "edge",
        Kind::End => "end",
    }
}

fn reason(r: Reason) -> &'static str {
    match r {
        Reason::Pole => "pole",
        Reason::Jump => "jump",
        Reason::Hole => "hole",
    }
}

/// The rest of a sentence about a place that is not a root.
fn because(reason: &str) -> &'static str {
    match reason {
        "pole" => "a pole, not a root: f grows without limit there",
        "jump" => "a jump, not a root: f goes past zero there without reaching it",
        _ => "a hole, not a root: f has no value there, such as 0/0",
    }
}

fn rejected(not: &[(f64, Reason)]) -> Vec<Rejected> {
    not.iter().map(|(x, r)| Rejected { x: round(*x, 12), reason: reason(*r) }).collect()
}

pub fn solve(input: &Input) -> Result<Outcome, String> {
    let method = match input.method.trim().to_lowercase().as_str() {
        "" | "scan" => "scan",
        "bisection" => "bisection",
        "newton" => "newton",
        other => return Err(format!("Method: {} is not known. Use scan, bisection or newton.", quote(other))),
    };
    let degrees = match input.angle.trim().to_lowercase().as_str() {
        "" | "radians" => false,
        "degrees" => true,
        other => return Err(format!("Angle: {} is not known. Use radians or degrees.", quote(other))),
    };
    let tolerance = input.tolerance.unwrap_or(TOLERANCE);
    if !(MIN_TOLERANCE..=1.0).contains(&tolerance) {
        return Err("Tolerance: must be a number from 1e-15 to 1, such as 0.0001.".into());
    }
    let eq = read(input.equation)?;
    let (from, to) = (number(input.from, "From")?, number(input.to, "To")?);
    let start = number(input.start, "Start")?;
    let set = Setting { degrees, ..Setting::default() };
    let node = compile(&eq.f, &set).map_err(|why| format!("{FIELD}: it has no real value for any {}, because {why}.", eq.variable))?;
    let f = Fun { node, set };
    let mut notes = eq.notes.clone();
    let mut angles = false;
    eq.f.visit(&mut |a| angles |= matches!(a, Ast::Call(f, _) if f.takes_angle() || f.gives_angle()));
    if angles {
        notes.push(if degrees { "Angles are in degrees.".into() } else { "Angles are in radians. For degrees, change the angle unit.".into() });
    } else if degrees {
        notes.push("The angle unit has no effect, because there is no trigonometric function.".into());
    }
    // An exponent with an odd number below the fraction line, written as a fraction or as a decimal.
    let odd = |fraction: fn(&Ast) -> Option<(i64, i64)>| eq.f.any(|a| matches!(a, Ast::Pow(b, x) if b.has_var() && matches!(fraction(x), Some((_, q)) if q > 1 && q % 2 == 1)));
    if !odd(Ast::written_fraction) && odd(Ast::rational) {
        notes.push("A negative number to a decimal power such as x^0.2 has no value here. For the real root, write x^(1/5).".into());
    }
    if odd(Ast::written_fraction) {
        notes.push("For a negative number, a power such as x^(1/3) is the real root.".into());
    }
    let mut out = Outcome { equation: eq.text.clone(), variable: eq.variable.clone(), method, searched: None, roots: Vec::new(), rejected: Vec::new(), zero_stretches: Vec::new(), steps: Vec::new(), notes };
    let interval = match (from, to) {
        (None, None) => None,
        (Some(a), Some(b)) if a.0 == b.0 => return Err("To: must be different from From.".into()),
        (Some(a), Some(b)) => {
            if a.0 > b.0 && method != "newton" {
                out.notes.push("From was larger than To, so they were swapped.".into());
            }
            Some(if a.0 < b.0 { (a, b) } else { (b, a) })
        }
        (Some(_), None) => return Err("To: missing. Give both ends of the interval, or leave both empty.".into()),
        _ => return Err("From: missing. Give both ends of the interval, or leave both empty.".into()),
    };
    if method == "newton" {
        let start = start.ok_or("Start: missing. Newton's method needs a first guess for the root, such as 2.")?;
        if interval.is_some() {
            out.notes.push("The interval was not used: Newton's method only needs the start.".into());
        }
        newton(&f, &eq, start, tolerance, &mut out);
    } else {
        if start.is_some() {
            out.notes.push("The start was not used: it is only for Newton's method.".into());
        }
        if method == "bisection" {
            let (a, b) = interval.ok_or("From: missing. Bisection needs an interval From and To where f(x) has different signs, such as 1 and 2. The method scan works without one.")?;
            bisection(&f, &eq, a, b, tolerance, &mut out)?;
        } else {
            if input.tolerance.is_some_and(|t| t != TOLERANCE) {
                out.notes.push("The tolerance was not used: a scan always gives full precision. It is for bisection and Newton's method.".into());
            }
            scan(&f, &eq, interval, &mut out);
        }
    }
    if eq.f.degree().is_some_and(|d| d >= 2) {
        out.notes.push("This is a polynomial. The tool polynomial-roots finds all its roots, also complex ones.".into());
    }
    Ok(out)
}

const CROWD: &str = "With 14 digits, a root here would look the same as another root, a pole or a turn of f next to it, so x has more digits. Even the numbers of the computer are not close enough together to show it better than its uncertainty says.";

/// The results of a search, in order.
fn collect(f: &Fun, s: &mut Search, out: &mut Outcome, x: &str, points: &[Point]) {
    s.roots.sort_by(|a, b| a.x.total_cmp(&b.x));
    s.roots.dedup_by(|b, a| b.x - a.x <= 4.0 * f64::EPSILON * a.x.abs());
    s.not.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut crowd, mut hidden) = (false, false);
    for r in &s.roots {
        let Shown { x, residual, close } = shown(f, r.x, r.off, r.kind);
        let off = if r.off > 0.0 { (x - r.x).abs() + r.off } else { 0.0 };
        crowd |= close;
        hidden |= !close && uncertainty(off, r.x.abs(), 1).is_some();
        out.roots.push(Found { x, residual, kind: kind(r.kind), iterations: r.iterations, uncertainty: uncertainty(off, if close { 0.0 } else { r.x.abs() }, 1), full_precision: None });
    }
    if hidden {
        out.notes.push("Rounding errors hide the exact place of a root with an uncertainty. A form with fewer cancelling terms, such as (x - 1)^3 instead of x^3 - 3*x^2 + 3*x - 1, gives more digits.".into());
    }
    if crowd {
        out.notes.push(CROWD.into());
    }
    out.rejected = rejected(&s.not);
    if out.rejected.len() > MAX_REJECTED {
        out.notes.push(format!("{} more poles or jumps are not listed.", out.rejected.len() - MAX_REJECTED));
        out.rejected.truncate(MAX_REJECTED);
    }
    if s.flat.len() > MAX_STRETCHES {
        out.notes.push(format!("{} more stretches where f is zero or cannot be told from zero are not listed.", s.flat.len() - MAX_STRETCHES));
    }
    for r in s.flat.iter().take(MAX_STRETCHES) {
        // The end can be the number next to a border at 0, such as for ln(x) - ln(x).
        let end = |x: f64| if x.abs() < 1e-300 { 0.0 } else { round(x, 6) };
        let mut meaning = if r.exact { format!("every {x} that was tested here is a solution") } else { "f is zero here, or cannot be told from zero because of rounding errors".to_string() };
        if r.crosses {
            meaning.push_str("; f has different signs on both sides, so there is a root in this range or f jumps");
        }
        if !r.crosses && !r.exact && r.to - r.from < scan::NARROW {
            meaning.push_str("; there may be a double root in this range");
        }
        if points.first().is_some_and(|p| p.x == r.from) && points.last().is_some_and(|p| p.x == r.to) {
            meaning = format!("the equation holds for every {x} that was tested, within rounding, so it seems to be an identity");
        }
        if !r.holes.is_empty() {
            let list = r.holes.iter().take(5).map(|h| show(*h, 12)).collect::<Vec<_>>().join(", ");
            meaning.push_str(&format!("; except at {x} = {list}{}, where f has no value", if r.holes.len() > 5 { " and more" } else { "" }));
        }
        out.zero_stretches.push(Stretch { from: end(r.from), to: end(r.to), meaning });
    }
}

type End = (f64, f64);

fn scan(f: &Fun, eq: &Equation, interval: Option<(End, End)>, out: &mut Outcome) {
    let x = eq.variable.as_str();
    let auto = interval.is_none();
    let ((mut a, ea), (mut b, eb)) = interval.unwrap_or(((-WIDE, 0.0), (WIDE, 0.0)));
    let (xs, step, fine) = places(a, b, auto);
    let (xs, larger) = thin(f, xs);
    let (step, fine) = (step * larger as f64, fine * larger as f64);
    let search = |points: &[Point]| {
        let mut s = Search::new(f, step, fine);
        s.walk(points, 0);
        s
    };
    let tired = |s: &Search| s.stopped.is_some() && s.roots.len() < MAX_ROOTS;
    let points;
    let mut s;
    if auto {
        let mut all = Window::new(f, &xs);
        let mut w = 10.0;
        all.widen(w);
        if estimate(f, all.part(w)) > MAX_ROOTS {
            w = [1.0, 0.1, 0.01].into_iter().find(|w| estimate(f, all.part(*w)) <= MAX_ROOTS).unwrap_or(w);
        }
        while (10.0..WIDE).contains(&w) {
            all.widen(w * 10.0);
            if estimate(f, all.part(w * 10.0)) > MANY {
                break;
            }
            w *= 10.0;
        }
        s = search(all.part(w));
        if tired(&s) && w > 10.0 {
            w = 10.0;
            s = search(all.part(w));
        }
        // Each search starts again from 0, which takes long if there are poles but no roots.
        let mut work = f.set.work.get();
        while w < WIDE && work < scan::MAX_WORK / 2 && s.stopped.is_none() && s.roots.is_empty() && s.flat.is_empty() {
            all.widen(w * 10.0);
            let more = search(all.part(w * 10.0));
            work += f.set.work.get();
            // Rather a smaller interval that was searched completely.
            if tired(&more) {
                break;
            }
            (s, w) = (more, w * 10.0);
        }
        points = all.part(w).to_vec();
        (a, b) = (-w, w);
    } else {
        points = sample(f, &xs, (ea, eb));
        s = search(&points);
    }
    let points = points.as_slice();
    collect(f, &mut s, out, x, points);
    out.searched = Some(Interval { from: a, to: b });
    if let Some(stop) = s.stopped {
        // Everything before this x has been searched.
        let last = if s.roots.len() >= MAX_ROOTS { s.roots.last().map_or(stop, |r| r.x) } else { stop };
        out.notes.push(if s.roots.len() >= MAX_ROOTS {
            format!("Only the first {MAX_ROOTS} roots are listed, up to {x} = {}. Set a smaller interval for the others.", show(last, 6))
        } else {
            format!("The work limit was reached at {x} = {}, so nothing beyond it was searched. Set a smaller interval.", show(last, 6))
        });
        out.searched = Some(Interval { from: a, to: round(last, 6).min(b) });
    }
    if auto {
        out.notes.push(if b < WIDE {
            format!("No interval was given. Only -{b} to {b} is listed, because f changes too often further out. Set an interval to search there.")
        } else {
            format!("No interval was given, so {x} from -1e9 to 1e9 was searched, in steps of about {} up to 10 and of {}/100 of {x} or less further out.", 0.001 * larger as f64, larger)
        });
    } else {
        out.notes.push(format!("The interval was searched in steps of about {}.", show(step, 2)));
    }
    if sparse(points) {
        out.notes.push("The sign changes very often between the points of the scan, so roots are probably missing. Set a smaller interval.".into());
    }
    if points.iter().all(|p| p.val.is_none()) {
        out.notes.push(format!("f has no real value at any {x} that was tested, so there is nothing to find here."));
    } else {
        if s.gaps {
            out.notes.push("f has no real value (or one that is too large or too small to calculate) in some parts of the interval.".into());
        }
        if out.roots.is_empty() && out.zero_stretches.is_empty() {
            out.notes.push("No real root was found here. That is a normal result, but not a proof that there is none.".into());
            if let Some((c, v)) = s.closest.filter(|_| s.not.iter().all(|n| n.1 != Reason::Hole)) {
                out.notes.push(format!("f comes close to zero without reaching it: f = {} at {x} = {}.", show(v, 6), show(c, 6)));
            }
        }
        out.notes.push("Roots outside the interval, and pairs of roots closer together than the steps, can be missed.".into());
    }
    if out.roots.iter().any(|r| r.kind == "touches") {
        out.notes.push("“touches” means that f has the same sign on both sides: a double root, or a value too close to zero to tell from one.".into());
    }
    if out.roots.iter().any(|r| r.uncertainty.is_none() && r.residual.abs() > 1e-6) {
        out.notes.push("Where f(x) is not close to 0 and x has no uncertainty, f is so steep that the last digit of x changes it by that much.".into());
    }
}

fn bisection(f: &Fun, eq: &Equation, (from, ea): End, (to, eb): End, tolerance: f64, out: &mut Outcome) -> Result<(), String> {
    let x = eq.variable.as_str();
    out.searched = Some(Interval { from, to });
    let (mut a, mut b) = (from, to);
    let end = |x0: f64, e: f64, field: &str| f.value(x0, e).map_err(|why| format!("{field}: f({}) has no real value, because {why}. Choose another interval.", show(x0, 6)));
    let (fa, fb) = (end(a, ea, "From")?, end(b, eb, "To")?);
    for (x0, v, field) in [(a, fa, "From"), (b, fb, "To")] {
        if v.sign() == 0 {
            // A step that also works at x = 0.
            let h = ((to - from) / 100.0).min(1e-2 * x0.abs().max(1.0));
            if Search::new(f, h, h).noise(Point { x: x0, val: Some(v) }) {
                return Err(format!("{field}: the sign of f({}) is not certain, because rounding errors are larger than the value. Choose another interval.", show(x0, 6)));
            }
            let end = shown(f, x0, 0.0, Kind::End);
            out.roots.push(Found { x: end.x, residual: end.residual, kind: "end", iterations: 0, uncertainty: None, full_precision: None });
        }
    }
    if !out.roots.is_empty() {
        out.notes.push("An end of the interval is already a root, so no steps were needed.".into());
        return Ok(());
    }
    if fa.sign() == fb.sign() {
        return Err(format!(
            "From, To: bisection needs different signs at the ends, but f({}) = {} and f({}) = {}. Choose another interval, or use the method scan, which finds a suitable one.",
            show(a, 6),
            show(fa.number(), 6),
            show(b, 6),
            show(fb.number(), 6)
        ));
    }
    let mut last = a;
    let mut last_value = Some(fa);
    for n in 1..=MAX_STEPS {
        let m = a + (b - a) / 2.0;
        if m <= a || m >= b {
            break;
        }
        last = m;
        let v = f.value(m, 0.0).ok();
        out.steps.push(Step { n, a: Some(round(a, 15)), b: Some(round(b, 15)), x: round(m, 15), f: v.map(|v| round(v.number(), 6)), slope: None });
        last_value = v;
        let Some(v) = v else { break };
        if v.v == 0.0 || (b - a) / 2.0 < tolerance {
            break;
        }
        if (v.v > 0.0) == (fa.v > 0.0) { a = m } else { b = m }
    }
    // The last x is in the middle, or an end if the interval could not be halved again.
    let half = (last - a).max(b - last);
    let step = (to - from) / POINTS as f64;
    let mut s = Search::new(f, step, step);
    let changes = s.examine((a, b), last, (from, to));
    let mut width = half;
    match (last_value, s.roots.iter().min_by(|r, t| (r.x - last).abs().total_cmp(&(t.x - last).abs()))) {
        (None, _) => {
            out.rejected = rejected(&s.not);
            // One place without a value, not a whole stretch.
            if out.rejected.is_empty() && !s.gaps {
                let why = s.nature(last);
                out.rejected = rejected(&[(last, if changes || why == Reason::Pole { why } else { Reason::Hole })]);
            }
            let what = out.rejected.first().map_or(String::new(), |r| format!(" That is {}.", because(r.reason)));
            out.notes.push(format!("f has no value at {x} = {}, so the bisection stopped there.{what}", show(last, 12)));
        }
        (Some(value), Some(r)) => {
            let precise = shown(f, r.x, r.off, r.kind);
            let short = if precise.close { last } else { round(last, DIGITS) };
            let off = (short - r.x).abs().max(if value.v == 0.0 { 0.0 } else { half }) + r.off;
            width = off;
            out.roots.push(Found { x: short, residual: round(value.number(), 3), kind: kind(r.kind), iterations: out.steps.len(), uncertainty: uncertainty(off, if precise.close { 0.0 } else { short.abs() }, 2), full_precision: Some(precise.x) });
            if precise.close {
                out.notes.push(CROWD.into());
            }
            if value.v != 0.0 && half >= tolerance {
                out.notes.push(if out.steps.len() == MAX_STEPS {
                    format!("The tolerance was not reached in {MAX_STEPS} steps.")
                } else {
                    format!("The tolerance {} was not reached: next to {x} = {}, computer numbers are further apart than that.", show(tolerance, 3), show(last, 12))
                });
            }
        }
        (Some(_), None) => {
            out.rejected = rejected(&s.not);
            out.notes.push(match out.rejected.first() {
                Some(r) => format!("The sign changes at {x} = {}, but that is {}.", show(r.x, 12), because(r.reason)),
                None => format!("The bisection ended at {x} = {}, but rounding errors are larger than f there, so it is not certain that this is a root.", show(last, 12)),
            });
        }
    }
    // One sign change can hide others.
    let (xs, step, fine) = places(from, to, false);
    let (xs, larger) = thin(f, xs);
    let (step, fine) = (step * larger as f64, fine * larger as f64);
    let mut all = Search::new(f, step, fine);
    all.walk(&sample(f, &xs, (ea, eb)), 0);
    let others: Vec<String> = all.roots.iter().filter(|r| (r.x - last).abs() > 2.0 * width + r.off + 1e-9 * last.abs().max(step)).take(3).map(|r| show(r.x, 12)).collect();
    if !others.is_empty() {
        let list = others.join(", ");
        out.notes.push(if out.roots.is_empty() {
            format!("This interval has a root elsewhere, such as {x} = {list}. Choose a smaller interval around it, or use the method scan.")
        } else {
            format!("Bisection finds one root, but this interval has more, such as {x} = {list}. The method scan lists them.")
        });
    }
    Ok(())
}

/// The slope changes its sign within `off` of x, so its value at x is only a rounding error.
fn flat(f: &Fun, x: f64, off: f64) -> bool {
    let slope = |x: f64| f.value(x, 0.0).map_or(f64::NAN, |v| v.d);
    slope(x - off) * slope(x + off).signum() < 0.0
}

fn newton(f: &Fun, eq: &Equation, (start, error): End, tolerance: f64, out: &mut Outcome) {
    let name = eq.variable.as_str();
    let mut x = start;
    let mut moved = 0.0f64;
    let mut done = false;
    for n in 0..=MAX_STEPS {
        let value = f.value(x, 0.0);
        let shown = value.as_ref().ok().map(|v| (round(v.number(), 6), v.slope()));
        out.steps.push(Step { n, a: None, b: None, x: round(x, 15), f: shown.map(|s| s.0), slope: shown.map(|s| round(s.1, 6)).filter(|d| d.is_finite()) });
        let v = match value {
            Ok(v) => v,
            Err(why) => {
                out.notes.push(format!("No root: step {n} went to {name} = {}, where f has no value, because {why}. Try another start.", show(x, 12)));
                return;
            }
        };
        if v.v == 0.0 || done {
            done = true;
            break;
        }
        if n == MAX_STEPS {
            break;
        }
        if v.d == 0.0 || !v.d.is_finite() {
            out.notes.push(format!("No root: the slope at {name} = {} is {}, so there is no next step. Try another start.", show(x, 12), if v.d == 0.0 { "zero" } else { "not a number" }));
            return;
        }
        let next = x - v.v / v.d;
        // How far x can be from the number that is meant, such as pi/2.
        let off = (4.0 * f64::EPSILON * x.abs()).max(if n == 0 { error } else { 0.0 });
        // Right next to a double root the slope is as small, but so is the step.
        if v.sign() != 0 && (next - x).abs() > 1000.0 * off && flat(f, x, off) {
            out.notes.push(format!("No root: the slope at {name} = {} is zero within rounding errors ({}), so there is no next step. Try another start.", show(x, 12), show(v.slope(), 3)));
            return;
        }
        if next.abs() > MAX_X && (next - x).abs() < 0.01 * MAX_X {
            out.notes.push(format!("No root: step {} would go beyond 1e15, the largest possible x. Try another start.", n + 1));
            return;
        }
        if next.abs() > MAX_X || !next.is_finite() {
            if flat(f, x, 4.0 * f64::EPSILON * x.abs().max(1.0)) {
                out.notes.push(format!("No root: the slope at {name} = {} is {}, so close to zero that the next step would go beyond 1e15. Try another start.", show(x, 12), show(v.slope(), 3)));
                return;
            }
            out.notes.push(format!("No root: after step {n} the values run away beyond 1e15. Try another start, or the method scan."));
            return;
        }
        if out.steps.iter().any(|s| s.x == round(next, 15)) && (next - x).abs() > 1e-6 * x.abs().max(tolerance) {
            out.notes.push(format!("No root: step {} would go back to {name} = {}, so the values repeat forever. Try another start, or the method scan.", n + 1, show(next, 12)));
            return;
        }
        moved = (next - x).abs();
        done = moved < tolerance || moved <= 4.0 * f64::EPSILON * next.abs();
        x = next;
    }
    let iterations = out.steps.len() - 1;
    if !done {
        out.notes.push(format!("No root: after {MAX_STEPS} steps the last two values still differ by {}. Try another start, or the method scan.", show(moved, 3)));
        return;
    }
    // Small steps alone prove nothing.
    let mut found = None;
    for wide in [20.0, 1000.0] {
        let h = (wide * moved).max(1e-8 * x.abs().max(1e-6)) * if wide > 20.0 { 1.0 } else { 0.99 };
        let mut s = Search::new(f, h, h);
        s.between(x - h, x + h);
        s.roots.retain(|r| r.kind != Kind::End || r.x == x);
        found = s.roots.iter().copied().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()));
        if found.is_some() {
            break;
        }
    }
    let precise = found.map(|r| shown(f, r.x, r.off, r.kind));
    let close = precise.as_ref().is_some_and(|p| p.close);
    let Shown { x: short, residual: value, .. } = shown(f, x, 0.0, Kind::End);
    // Such as acos(tanh(x)), which only comes closer and closer to zero.
    let h = 1e-2 * x.abs().max(1.0);
    if found.is_none_or(|r| r.kind == Kind::Touches) && value == 0.0 && Search::new(f, h, h).noise(Point { x, val: f.value(x, 0.0).ok() }) {
        out.notes.push(format!("No root: at {name} = {} rounding errors are larger than f, so it cannot be told from zero.", show(x, 12)));
        return;
    }
    // Such as x/x = 1, where every x is a solution.
    let around = [-0.1, -0.01, 0.01, 0.1].map(|n| f.value(x + n * x.abs().max(1.0), 0.0));
    if found.is_none() && value == 0.0 && around.iter().all(|v| v.as_ref().is_ok_and(|v| v.sign() == 0)) {
        out.notes.push(format!("No single root: f is zero, or cannot be told from zero because of rounding errors, at {name} = {} and everywhere around it.", show(x, 12)));
        return;
    }
    let kind_of = match found {
        Some(r) => r.kind,
        // f may have no value on one side, such as sqrt(x) at 0.
        None if value == 0.0 => {
            let h = 1e-3 * x.abs().max(1e-3);
            match (f.value(x - h, 0.0), f.value(x + h, 0.0)) {
                (Ok(a), Ok(b)) if (a.v > 0.0) == (b.v > 0.0) => Kind::Touches,
                (Ok(_), Ok(_)) => Kind::Crosses,
                _ => Kind::Edge,
            }
        }
        None => {
            out.notes.push(format!("No root: the steps became smaller than the tolerance at {name} = {}, but f is {} there and does not reach zero nearby.", show(x, 12), show(value, 3)));
            return;
        }
    };
    let precise = Some(precise.map_or(short, |p| p.x));
    // A small last step does not mean a small error: at a triple root the error is twice the step.
    let off = match found {
        Some(r) => (short - r.x).abs() + r.off,
        None if f.value(x, 0.0).is_ok_and(|v| v.e == 0.0) => 0.0,
        None => {
            let s = Search::new(f, h, h);
            (s.clear(x, x + h).x - x).max(x - s.clear(x, x - h).x)
        }
    };
    out.roots.push(Found { x: short, residual: value, kind: kind(kind_of), iterations, uncertainty: uncertainty(off, if close { 0.0 } else { short.abs() }, 2), full_precision: precise });
    if close {
        out.notes.push(CROWD.into());
    }
    if kind_of == Kind::Touches {
        out.notes.push("f touches zero here without changing its sign (a double root), so Newton's method is slow.".into());
    }
    out.notes.push("Newton's method finds one root, not always the one closest to the start. The method scan looks for all roots in an interval.".into());
}

impl Outcome {
    /// The answer as text for the page.
    pub fn report(&self) -> String {
        let x = self.variable.as_str();
        let mut out: Vec<String> = Vec::new();
        let place = match (&self.searched, self.method) {
            (Some(s), _) => format!(" from {x} = {} to {}", show(s.from, 6), show(s.to, 6)),
            _ => String::new(),
        };
        let method = match self.method {
            "bisection" => "Bisection",
            "newton" => "Newton's method",
            _ => "Scan with Brent's method",
        };
        out.push(match self.roots.len() {
            0 if !self.zero_stretches.is_empty() => format!("No single real root found{place}, but f is at or near zero on a whole stretch"),
            0 => format!("No real root found{place}"),
            n => format!("{} found{place}", plural(n, "real root")),
        });
        if !self.roots.is_empty() {
            out.push(String::new());
        }
        for r in &self.roots {
            let mut line = format!("{x} = {}", show(r.x, 17));
            if let Some(u) = r.uncertainty {
                line.push_str(&format!(" ± {}", show(u, 2)));
            }
            out.push(line);
            let what = match r.kind {
                "touches" => ", touches zero",
                "edge" => ", at the edge of the real values",
                "end" => ", at an end of the interval",
                _ => "",
            };
            out.push(format!("    f({x}) = {}, {}{what}", show(r.residual, 3), plural(r.iterations, "iteration")));
            if let Some(p) = r.full_precision.filter(|p| *p != r.x) {
                out.push(format!("    in full precision: {}", show(p, 17)));
            }
        }
        for z in &self.zero_stretches {
            out.push(format!("\nFrom {x} = {} to {}: {}", show(z.from, 6), show(z.to, 6), z.meaning));
        }
        if !self.rejected.is_empty() {
            out.push("\nNot roots".into());
            for r in &self.rejected {
                out.push(format!("{x} = {}: {}", show(r.x, 12), match r.reason {
                    "pole" => "pole, the sign changes but f grows without limit",
                    "jump" => "jump, the sign changes but f is not zero",
                    _ => "hole, f has no value there (such as 0/0)",
                }));
            }
        }
        out.push(format!("\nRead as: {}", self.equation));
        if !self.equation.ends_with(" = 0") {
            out.push(format!("f({x}) is the left side minus the right side."));
        }
        out.push(format!("Method: {method}"));
        if !self.steps.is_empty() {
            out.push("\nSteps".into());
            out.push(self.table());
        }
        if !self.notes.is_empty() {
            out.push("\nNotes".into());
            out.extend(self.notes.iter().map(|n| format!("- {n}")));
        }
        out.join("\n")
    }

    fn table(&self) -> String {
        let x = self.variable.as_str();
        let number = |v: Option<f64>, digits: usize| v.map_or("none".to_string(), |v| show(v, digits));
        let mut rows: Vec<Vec<String>> = Vec::new();
        if self.method == "bisection" {
            rows.push(vec!["n".into(), "a".into(), "b".into(), format!("{x} = (a + b)/2"), format!("f({x})")]);
            rows.extend(self.steps.iter().map(|s| vec![s.n.to_string(), number(s.a, 12), number(s.b, 12), number(Some(s.x), 12), number(s.f, 4)]));
        } else {
            rows.push(vec!["n".into(), x.into(), format!("f({x})"), "slope".into()]);
            rows.extend(self.steps.iter().map(|s| vec![s.n.to_string(), number(Some(s.x), DIGITS), number(s.f, 4), number(s.slope, 4)]));
        }
        let widths: Vec<usize> = (0..rows[0].len()).map(|i| rows.iter().map(|r| r[i].chars().count()).max().unwrap_or(0).min(80)).collect();
        // The JSON answer has all rows.
        let cut = if rows.len() > 45 { 25..rows.len() - 10 } else { 0..0 };
        let dots = format!("... {} more rows ...", cut.len());
        rows.iter().enumerate().filter(|(i, _)| !cut.contains(i) || *i == cut.start).map(|(i, r)| if cut.contains(&i) { dots.clone() } else { r.iter().zip(&widths).map(|(c, w)| format!("{c:<w$}")).collect::<Vec<_>>().join("  ").trim_end().to_string() }).collect::<Vec<_>>().join("\n")
    }
}
