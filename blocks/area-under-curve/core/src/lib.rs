//! Area under a curve: the definite integral of a function, or the area under given points.
mod ast;
mod cuts;
mod data;
mod edge;
mod eval;
mod integrate;
mod lex;
mod parse;
mod period;
mod plot;
mod quad;
mod repeat;
mod show;
mod verdict;
#[cfg(test)]
mod tests;

use ast::Ast;
use eval::Func;
use integrate::{at_pole, integrate, Answer, Place, Problem, Value};
use parse::quote;
use period::period;
use plot::Picture;
use repeat::{endless, repeated};
use show::{number, value};

pub use data::{MAX_CHARS as MAX_DATA_CHARS, MAX_POINTS};
pub use integrate::MAX_X;
pub use parse::{FUNCTIONS, MAX_CHARS, MAX_NESTING, MAX_POWER};
pub const MAX_BREAKS: usize = 50;

#[derive(Clone, Copy, Debug, Default)]
pub struct Input<'a> {
    pub function: &'a str,
    pub from: &'a str,
    pub to: &'a str,
    pub breaks: &'a str,
    pub data: &'a str,
}

#[derive(Debug)]
pub struct Solution {
    pub report: String,
    pub svg: String,
}

/// A limit or a break point.
struct Constant {
    v: f64,
    /// As read.
    text: String,
    /// Entered with digits only, so that it is not rounded from something like pi/2.
    digits: bool,
}

/// A number without a variable, such as `2*pi`, or infinity.
fn constant(text: &str, name: &str, notes: &mut Vec<String>) -> Result<Constant, String> {
    let t = text.trim();
    let low = t.to_lowercase().replace('−', "-").replace(' ', "");
    let bare = low.trim_start_matches(['-', '+']);
    if matches!(bare, "inf" | "infinity" | "∞" | "oo" | "infty") && low.len() - bare.len() <= 1 {
        let (v, text) = if low.starts_with('-') { (f64::NEG_INFINITY, "-infinity") } else { (f64::INFINITY, "infinity") };
        return Ok(Constant { v, text: text.into(), digits: false });
    }
    if t.split_whitespace().any(|w| matches!(w, "to" | "and" | "..")) || t.contains("..") {
        return Err(format!("{name}: {} has more than one value. Enter one number, such as 0, pi/2 or infinity.", quote(t)));
    }
    let p = parse::parse(t).map_err(|e| format!("{name}: {e}"))?;
    if p.ast.has_x() {
        return Err(format!("{name}: {} must be a number, such as 2.5, -1, pi/2 or infinity.", quote(t)));
    }
    let v = Func::new(&p.ast).at(0.0).v;
    if !v.is_finite() {
        return Err(format!("{name}: {} has no real value.", quote(t)));
    }
    if v.abs() > MAX_X || v != 0.0 && v.abs() < 1e-100 {
        return Err(format!("{name}: {} is out of range. Limits go from -1e15 to 1e15; for more write infinity.", quote(t)));
    }
    for n in p.notes.into_iter().chain(zero_power(&p.ast)) {
        if !n.contains("power of ten") && !notes.contains(&n) {
            notes.push(n);
        }
    }
    let shown = p.ast.text("x");
    let simple = matches!(&p.ast, Ast::Num(..)) || matches!(&p.ast, Ast::Neg(a) if matches!(**a, Ast::Num(..)));
    Ok(Constant { v, text: if simple { shown } else { format!("{shown} ({})", number(v)) }, digits: simple })
}

/// A part without the variable that has no value, such as 1/0.
fn impossible(a: &Ast, var: &str) -> Option<String> {
    if let Some(e) = a.parts().iter().find_map(|p| impossible(p, var)) {
        return Some(e);
    }
    if let Ast::Log(b, _) = a {
        let v = Func::new(b).at(0.0).v;
        if v <= 0.0 || v == 1.0 {
            return Some(format!("The base of a logarithm must be positive and not 1, but here it is {}. Write for example log_3(x).", b.text(var)));
        }
    }
    let none = |b: &Ast| !b.has_x() && Func::new(b).at(0.0).v == 0.0;
    if matches!(a, Ast::Div(_, b) if none(b)) {
        return Some(format!("{} is a division by zero. Change this part.", quote(&a.text(var))));
    }
    let v = if a.has_x() { return None } else { Func::new(a).at(0.0) };
    let what = if v.outside() {
        "has no real value"
    } else if v.v.is_finite() {
        return None;
    } else {
        "has no value, or one that is larger than a computer can store (1e308)"
    };
    Some(format!("{} {what}. Change this part.", quote(&a.text(var))))
}

fn zero_power(a: &Ast) -> Option<String> {
    let zero = |a: &Ast| !a.has_x() && Func::new(a).at(0.0).v == 0.0;
    a.any(&|a| matches!(a, Ast::Pow(a, b) if zero(a) && zero(b))).then(|| "0^0 was taken as 1. That is usual for powers, but some books leave 0^0 without a value.".into())
}

fn break_points(text: &str, notes: &mut Vec<String>) -> Result<Vec<f64>, String> {
    for word in text.split(|c: char| c.is_whitespace() || c == ';') {
        let c: Vec<char> = word.chars().collect();
        if c.windows(3).any(|w| w[1] == ',' && w[0].is_ascii_digit() && w[2].is_ascii_digit()) {
            return Err(format!("Break points: {} could be a decimal comma or several points. Decimals need a point (0.5), and between two points write a semicolon, or a space after the comma: 1; 2 or 1, 2.", quote(word)));
        }
    }
    let parts: Vec<&str> = text.split([',', ';', '\n']).map(str::trim).filter(|p| !p.is_empty()).collect();
    if parts.len() > MAX_BREAKS {
        return Err(format!("There are {} break points; at most {MAX_BREAKS} are possible.", parts.len()));
    }
    let mut out = Vec::new();
    for p in parts {
        let v = constant(p, "Break points", notes).map_err(|e| if e.contains("no sign between") { format!("{e} Write a comma between two points: 1, 2.") } else { e })?.v;
        if v.is_infinite() {
            return Err("Break points: infinity is not possible here. Enter places where f has a peak, a corner or a pole.".into());
        }
        out.push(v);
    }
    Ok(out)
}

pub fn solve(i: &Input) -> Result<Solution, String> {
    let (f, d) = (!i.function.trim().is_empty(), !i.data.trim().is_empty());
    match (f, d) {
        (false, false) => Err("Enter a function with its limits, such as x^2 from 0 to 3, or paste x,y data.".into()),
        (true, true) => Err("There are a function and data. Clear one of them: each is a calculation by itself.".into()),
        (true, false) => function(i),
        (false, true) => {
            if [i.from, i.to, i.breaks].iter().any(|t| !t.trim().is_empty()) {
                return Err("From, To and Break points belong to a function. Clear them: data are always used from the first to the last x. For a part of the data, delete the other lines.".into());
            }
            points(i.data)
        }
    }
}

fn limit_missing(name: &str) -> String {
    format!("{name} is missing. Enter a number, such as 0, pi/2 or infinity.")
}

fn add_notes(report: &mut String, notes: &[String]) {
    if !notes.is_empty() {
        *report += "\n\nNotes";
        for n in notes {
            *report += &format!("\n- {n}");
        }
    }
}

/// `x = 2`, without the noise of a search for the place.
fn place(x: f64, scale: f64) -> String {
    if x.is_infinite() {
        return if x > 0.0 { "infinity".into() } else { "-infinity".into() };
    }
    if x.abs() < 1e-12 * scale { "0".into() } else { number(x) }
}

fn function(i: &Input) -> Result<Solution, String> {
    let p = parse::parse(i.function).map_err(|e| format!("Function: {e}"))?;
    let mut notes = p.notes;
    for (t, n) in [(i.from, "From"), (i.to, "To")] {
        if t.trim().is_empty() {
            return Err(limit_missing(n));
        }
    }
    if let Some(e) = impossible(&p.ast, &p.var) {
        return Err(format!("Function: {e}"));
    }
    notes.extend(zero_power(&p.ast));
    let (from, to) = (constant(i.from, "From", &mut notes)?, constant(i.to, "To", &mut notes)?);
    let (a, b) = (from.v, to.v);
    let breaks = break_points(i.breaks, &mut notes)?;
    let var = p.var;
    let f = Func::new(&p.ast);
    let text = p.ast.text(&var);
    let read_as = format!("Read as: f({var}) = {text}, from {var} = {} to {var} = {}", from.text, to.text);
    if p.ast.any(&|a| matches!(a, Ast::Call(f, _) if f.uses_angles())) {
        notes.push("Angles are in radians.".into());
    }
    let title = format!("f({var}) = {}", gizza_ai_number_text::shorten(&text, 70));
    if a == b {
        if a.is_infinite() {
            return Err("From and To are both infinite on the same side. Change one of them.".into());
        }
        notes.push("From and To are the same, so there is no area.".into());
        let mut report = format!("Integral: 0\n\n{read_as}");
        add_notes(&mut report, &notes);
        let curve = sample(&f, a - 1.0, a + 1.0, None);
        return Ok(Solution { report, svg: plot::svg(&Picture { title: &title, curve: &curve, shaded: (a, a), dots: false, marks: &[a] }) });
    }
    let (lo, hi) = (a.min(b), a.max(b));
    let outside: Vec<String> = breaks.iter().filter(|x| **x <= lo || **x >= hi).map(|x| number(*x)).collect();
    if !outside.is_empty() {
        notes.push(format!("Break points that are not between the limits were not used: {}.", outside.join(", ")));
    }
    let inside: Vec<f64> = breaks.into_iter().filter(|x| *x > lo && *x < hi).collect();
    let size = [lo, hi].iter().filter(|x| x.is_finite()).fold(1e-300, |s: f64, x| s.max(x.abs()));
    // Many periods or waves: one period is enough
    let whole = match period(&p.ast) {
        Some(p) if lo.is_infinite() || hi.is_infinite() => endless(&f, &p, lo, hi),
        Some(p) if inside.is_empty() && { let n = (hi - lo) / p.length.0; n >= 20.0 || n >= 3.0 && n * p.waves >= 200.0 } => repeated(&f, &p, lo, hi),
        _ => None,
    };
    let mut answer = match whole {
        Some(answer) => answer,
        None => integrate(&f, lo, hi, &inside).map_err(|e| problem(e, &p.ast, &var, size))?,
    };
    for (c, dir) in [(&from, b - a), (&to, a - b)] {
        let value = f.at(c.v).v.abs();
        if let (Answer::Value(v), true) = (&mut answer, value.is_finite() && c.v.is_finite() && c.v.fract() != 0.0) {
            // 0.1 is stored with a small error
            let e = f64::EPSILON / 2.0 * c.v.abs() * value;
            v.err += e;
            v.area_err += e;
        }
        if c.digits && c.v != 0.0 && value.is_finite() && at_pole(&f, c.v, dir.signum(), (hi - lo).min(c.v.abs()) / 2.0) {
            notes.push(format!("{var} = {} is so close to a place where f goes to infinity that a computer cannot tell them apart. That place was taken as the limit.", c.text));
            if let Answer::Value(v) = &mut answer {
                v.err += 2.0 * f64::EPSILON * c.v.abs() * value;
                v.area_err += 2.0 * f64::EPSILON * c.v.abs() * value;
            }
        }
    }
    if a > b && matches!(answer, Answer::Value(_)) {
        notes.push("From is larger than To, so the sign of the integral is reversed. The total area stays positive.".into());
    }
    if f.odd_root.get() && p.ast.any(&|a| matches!(a, Ast::Pow(_, b) if b.fraction().is_some_and(|q| q.1 != 1))) {
        notes.push("Odd roots of negative numbers are real here: (-8)^(1/3) = -2.".into());
    }
    let sign = if a > b { -1.0 } else { 1.0 };
    let (mut report, window) = match &answer {
        Answer::Value(v) => (value_report(v, sign, &mut notes), v.window),
        Answer::Diverges(places, more) => (diverges(places, *more, sign, &var, size, &mut notes), (lo.max(hi.min(0.0) - 10.0), hi.min(lo.max(0.0) + 10.0))),
    };
    report += &format!("\n\n{read_as}");
    if let Answer::Value(v) = &answer {
        report += &format!("\nf was calculated at {} points. A peak that is much narrower than the gaps between them can be missed; enter its place as a break point.", gizza_ai_number_text::group(&v.points.to_string()));
    }
    // Ten of many periods can be seen in the picture, thousands cannot
    let shown = match &answer {
        Answer::Value(Value { period: Some(t), .. }) => {
            let n = ((hi - lo) / t).floor();
            let plot = if n >= 20.0 { format!("; the plot shows only the first 10 of {} periods", number(n)) } else { String::new() };
            notes.push(format!("f repeats itself every {}. One period was calculated and multiplied{plot}.", number(*t)));
            if n >= 20.0 { (lo, lo + 10.0 * t) } else { (lo, hi) }
        }
        _ => (lo, hi),
    };
    add_notes(&mut report, &notes);
    let (lo, hi) = shown;
    // Infinite sides end a little after most of the area
    let wide = (window.1 - window.0).max(1e-9 * size);
    let (x0, x1) = (if lo.is_finite() { lo } else { window.0 - 0.15 * wide }, if hi.is_finite() { hi } else { window.1 + 0.15 * wide });
    let margin = 0.05 * (x1 - x0);
    let (mut x0, mut x1) = (if lo.is_finite() { x0 - margin } else { x0 }, if hi.is_finite() { x1 + margin } else { x1 });
    let mut curve = sample(&f, x0, x1, Some(window));
    // Waves towards infinity: fewer of them, so that they can be seen
    let fixed = if lo.is_finite() { lo } else if hi.is_finite() { hi } else { 0f64.clamp(x0, x1) };
    for _ in 0..40 {
        if lo.is_finite() && hi.is_finite() || plot::turns(&curve) <= 30 {
            break;
        }
        (x0, x1) = (fixed + (x0 - fixed) * 0.6, fixed + (x1 - fixed) * 0.6);
        curve = sample(&f, x0, x1, None);
    }
    for e in [lo, hi] {
        let v = f.at(e).v;
        if e.is_finite() && v.is_finite() {
            let i = curve.partition_point(|q| q.0 < e);
            curve.insert(i, (e, v));
        }
    }
    let marks: Vec<f64> = [lo, hi].into_iter().chain(inside).collect();
    let svg = plot::svg(&Picture { title: &title, curve: &curve, shaded: (lo, hi), dots: false, marks: &marks });
    Ok(Solution { report, svg })
}

fn sample(f: &Func, x0: f64, x1: f64, window: Option<(f64, f64)>) -> Vec<(f64, f64)> {
    let even = |a: f64, b: f64, n: usize| (0..=n).map(move |i| a + (b - a) * i as f64 / n as f64);
    let mut xs: Vec<f64> = even(x0, x1, 900).collect();
    if let Some((a, b)) = window.filter(|(a, b)| b > a) {
        xs.extend(even(a, b, 400).filter(|x| *x > x0 && *x < x1));
    }
    xs.sort_by(f64::total_cmp);
    xs.into_iter().map(|x| (x, f.at(x).v)).collect()
}

/// The signed integral. 0 only if nothing but rounding is left of the area.
fn sum_text(signed: f64, err: f64, area: f64) -> String {
    if signed.abs() <= err && err > 1e-9 * area { format!("0 ± {}", show::error(err)) } else { value(signed, err) }
}

/// Both readings of "area", if they differ.
fn areas(name: &str, signed: f64, err: f64, above: f64, below: f64, area: f64, area_err: f64) -> String {
    if above > area_err && below > area_err {
        format!(
            "{name} (signed): {}\nTotal area (unsigned): {}\n  above the x-axis: {}\n  below the x-axis: {}",
            sum_text(signed, err, area), value(area, area_err), value(above, area_err), value(below, area_err)
        )
    } else if below > area_err {
        format!("{name} (signed): {}\nTotal area (unsigned): {}\nAll of it is below the x-axis.", sum_text(signed, err, area), value(area, area_err))
    } else if below > 1e-6 * area && area_err > 1e-6 * area {
        format!("{name} (signed): {}\nTotal area (unsigned): {}\nThe part below the x-axis is smaller than this error.", sum_text(signed, err, area), value(area, area_err))
    } else {
        format!("{name} (signed): {}\nTotal area: the same, because nothing is below the x-axis", sum_text(signed, err, area))
    }
}

fn value_report(v: &Value, sign: f64, notes: &mut Vec<String>) -> String {
    let signed = sign * v.signed;
    let mut out = if v.area.is_infinite() {
        notes.push("The integral converges only because the parts above and below the x-axis cancel more and more. Each of them alone is infinite.".into());
        format!("Integral (signed): {}\nTotal area (unsigned): infinite", sum_text(signed, v.err, 0.0))
    } else if v.area.is_nan() {
        notes.push("It is not clear whether the total area is finite, because f changes its sign without end.".into());
        format!("Integral (signed): {}\nTotal area (unsigned): not clear", sum_text(signed, v.err, 0.0))
    } else if v.area == 0.0 {
        notes.push("f was 0 at every point that was checked. If it has a narrow peak, enter its place as a break point.".into());
        // Only rounding errors: 1 - cos(x) next to 0
        let sure = if v.err > 1e-290 { format!(" ± {}", show::error(v.err)) } else { String::new() };
        format!("Integral (signed): 0{sure}\nTotal area: 0{sure}")
    } else if sign < 0.0 {
        format!("Integral (signed): {}\nTotal area (unsigned): {}", sum_text(signed, v.err, v.area), value(v.area, v.area_err))
    } else {
        let (above, below) = ((v.area + v.signed) / 2.0, (v.area - v.signed) / 2.0);
        areas("Integral", signed, v.err, above, below, v.area, v.area_err)
    };
    let size = if v.area.is_finite() { v.area } else { v.signed.abs() };
    if size > 0.0 {
        out += &format!("\nError estimate: {}", show::error(v.err));
    }
    if size > 0.0 && v.err > 1e-6 * size {
        out += if v.rounding {
            "\nWARNING: this result is only known to the error behind the ±. A computer keeps about 16 digits of x and f, and too few are left here: next to a pole, far away from 0, or where nearly equal numbers are subtracted."
        } else {
            "\nWARNING: this result is not sure, because f changes too fast or its tail is too long. Enter break points where f has peaks or corners, or split the interval."
        };
    } else if size > 0.0 && v.area.is_finite() && v.area_err > 1e-6 * size {
        notes.push("The total area is known less exactly than the integral, because f crosses the x-axis too often to follow every crossing.".into());
    }
    out
}

fn diverges(places: &[Place], more: bool, sign: f64, var: &str, size: f64, notes: &mut Vec<String>) -> String {
    let signs: Vec<f64> = places.iter().flat_map(|p| [p.left, p.right]).flatten().collect();
    let first = signs.first().copied().unwrap_or(0.0);
    let same = first != 0.0 && signs.iter().all(|s| *s == first);
    let mut out = format!("The integral diverges: {}.\nTotal area (unsigned): infinite", if same { format!("it is {}", if first * sign > 0.0 { "+infinity" } else { "-infinity" }) } else { "it has no value".into() });
    if same && sign < 0.0 {
        notes.push("From is larger than To, so the sign is reversed.".into());
    }
    let word = |s: f64| if s > 0.0 { "+infinity" } else { "-infinity" };
    for p in places.iter().take(5) {
        out += &format!("\n- {}", match (p.x.is_infinite(), p.left.or(p.right)) {
            (true, Some(0.0)) => format!("towards {var} = {}: f keeps swinging and the sum does not settle", place(p.x, size)),
            (true, s) => format!("towards {var} = {}: the area {} the x-axis grows without limit", place(p.x, size), if s.unwrap_or(1.0) > 0.0 { "above" } else { "below" }),
            (false, _) => {
                let side = |s: Option<f64>, n: &str| s.map(|s| if s == 0.0 { format!("it is not clear how f goes on the {n}") } else { format!("f goes to {} on the {n}, too fast for a finite area", word(s)) });
                let both: Vec<String> = [side(p.left, "left"), side(p.right, "right")].into_iter().flatten().collect();
                format!("at {var} = {}: {}", place(p.x, size), both.join("; "))
            }
        });
    }
    if places.len() > 5 {
        out += &format!("\n- and at {} more places", places.len() - 5);
    }
    if more {
        out += "\n- f has more places of this kind. Only some of them are shown.";
    }
    if places.iter().any(|p| matches!((p.left, p.right), (Some(a), Some(b)) if a * b < 0.0)) {
        notes.push("The two sides of such a place do not cancel. Programs that give a number here show the Cauchy principal value, or are wrong.".into());
    }
    out
}

fn problem(e: Problem, ast: &Ast, var: &str, size: f64) -> String {
    match e {
        Problem::Outside(a, b) => {
            let root = ast.any(&|a| matches!(a, Ast::Pow(x, b) if x.has_x() && !b.has_x() && b.fraction().is_none()));
            format!(
                "f({var}) has no real value from {var} = {} to {var} = {}. Choose limits where it has one.{}",
                place(a, size),
                place(b, size),
                if root { " A decimal power needs a positive base; for the real odd root write a fraction, such as x^(1/5)." } else { "" }
            )
        }
        Problem::TooLarge(x) => format!("f({var}) gets larger than a computer can store (1e308) near {var} = {}. Choose closer limits.", gizza_ai_number_text::plain(x, 4)),
        Problem::Lost => format!("f({var}) cannot be calculated between these limits: it subtracts numbers that are nearly equal, and no sure digit is left. Write the formula without this subtraction, such as 2*sin(x/2)^2 for 1 - cos(x) or 1/(sqrt(x^2+1)+x) for sqrt(x^2+1) - x, or choose limits further away from that place."),
        Problem::Steep(x) => format!("f({var}) changes so fast near {var} = {} that the numbers a computer can store there (16 digits) are too far apart to follow it. Choose limits that leave this place out, or put a new variable into the formula that is 0 there.", place(x, size)),
        Problem::Waves(n, most) => format!("f({var}) goes up and down {} times or more between the limits. At most about {} waves of this formula can be followed. Choose limits that are closer together.", gizza_ai_number_text::group(&write_round(n)), gizza_ai_number_text::group(&write_round(most))),
        Problem::Unclear(x, false) if x.is_infinite() => format!("It is not clear whether the integral converges towards {var} = {}, because f falls only a little faster or slower than 1/{var}. Enter a large number as the limit instead.", place(x, size)),
        Problem::Unclear(x, false) => format!("It is not clear whether the integral converges at {var} = {}, because there are too few sure digits of f next to it, or because f grows about as fast as 1/{var} does at 0. Choose a limit a little away from it.", place(x, size)),
        Problem::Unclear(x, true) if x.is_infinite() => format!("It is not clear whether the integral converges towards {var} = {}, because f swings there. Enter a large number as the limit instead.", place(x, size)),
        Problem::Unclear(x, true) => format!("It is not clear whether the integral converges at {var} = {}, because f swings faster and faster there. Choose a limit a little away from it.", place(x, size)),
        Problem::TooMany => "There are too many places where f could go to infinity or jump. Choose a shorter interval.".into(),
        Problem::Inaccurate => "This is too much work for a reliable result: f changes too fast or has too many special places. Choose a shorter interval, or enter break points where f has its peaks.".into(),
    }
}

/// Two digits of a count.
fn write_round(n: f64) -> String {
    gizza_ai_number_text::plain(n, 2)
}

fn points(text: &str) -> Result<Solution, String> {
    let data::Points { p, mut notes } = data::parse(text).map_err(|e| format!("Data: {e}"))?;
    let t = data::trapezoid(&p);
    let size = t.above + t.below;
    let tiny = 1e-14 * size;
    if !size.is_finite() {
        return Err("Data: the area is larger than a computer can store.".into());
    }
    let clean = |v: f64| if v.abs() <= tiny { 0.0 } else { v };
    let mut report = if size == 0.0 { "Integral (signed): 0\nTotal area: 0".into() } else { areas("Integral", clean(t.signed), 0.0, t.above, t.below, size, tiny) };
    report = report.replacen("Integral (signed)", "Integral (signed), trapezoid rule", 1);
    let (first, last) = (p[0], p[p.len() - 1]);
    let mut spacing = String::new();
    report += "\nIntegral (signed), Simpson's rule: ";
    match data::simpson(&p) {
        data::Simpson::No(why) => report += &format!("none, {why}"),
        data::Simpson::Value { value, even, odd_end, uneven_pair } => {
            report += &number(clean(value));
            if even {
                spacing = format!(", evenly spaced by {}", number((last.0 - first.0) / (p.len() - 1) as f64));
            } else {
                spacing = ", unevenly spaced".into();
                notes.push("Simpson's rule was used in its form for uneven spacing: a parabola through each three points.".into());
            }
            if odd_end {
                notes.push("Simpson's rule needs an odd number of points. For the last interval the parabola through the last three points was used, as in SciPy.".into());
            }
            if uneven_pair {
                notes.push("Neighboring distances differ by more than a factor of 2. Simpson's rule can be far off there; the trapezoid rule is safer.".into());
            }
        }
    }
    if t.above > tiny && t.below > tiny {
        notes.push("The total area uses straight lines between the points, also where they cross the x-axis.".into());
    }
    report += &format!("\n\nRead as: {} points{spacing}, from ({}, {}) to ({}, {})", p.len(), number(first.0), number(first.1), number(last.0), number(last.1));
    add_notes(&mut report, &notes);
    let curve = plot::thin(&p);
    let title = format!("{} points, trapezoid rule", p.len());
    let svg = plot::svg(&Picture { title: &title, curve: &curve, shaded: (f64::NEG_INFINITY, f64::INFINITY), dots: p.len() <= 60, marks: &[] });
    Ok(Solution { report, svg })
}
