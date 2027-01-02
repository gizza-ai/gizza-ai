//! Functions that repeat themselves: one period is enough, however many there are.
use crate::eval::Func;
use crate::integrate::{integrate, Answer, Place, Value};
use crate::period::Period;

/// A function that repeats itself up to infinity, unless it is 0: the sum grows, or it never settles.
pub fn endless(f: &Func, p: &Period, a: f64, b: f64) -> Option<Answer> {
    let Ok(Answer::Value(v)) = integrate(f, 0.0, p.length.0, &[]) else { return None };
    if v.area <= 1e-9 * p.length.0 || v.area <= 10.0 * v.area_err {
        return None;
    }
    let sign = if p.cancels || v.signed.abs() <= 100.0 * v.err { 0.0 } else { v.signed.signum() };
    let places = [a, b].into_iter().filter(|x| x.is_infinite()).map(|x| Place { x, left: Some(sign).filter(|_| x > 0.0), right: Some(sign).filter(|_| x < 0.0) });
    Some(Answer::Diverges(places.collect(), false))
}

/// Many periods: one of them, and what is left.
pub fn repeated(f: &Func, p: &Period, a: f64, b: f64) -> Option<Answer> {
    let (n, rest) = p.fit(a, b);
    // A larger count is not exact
    if n > 4e15 || a.abs() / p.length.0 > 4e15 {
        return None;
    }
    // The distance from the last whole period below a
    let from = if a >= 0.0 { p.fit(0.0, a).1 } else { p.length.0 - p.fit(a, 0.0).1 };
    let get = |a: f64, b: f64| if b > a { integrate(f, a, b, &[]).ok() } else { None };
    let one = match get(0.0, p.length.0)? {
        Answer::Value(v) => v,
        // The same places after a
        Answer::Diverges(places, _) => {
            let mut out: Vec<Place> = Vec::new();
            for q in places {
                let way = q.x - from;
                let x = a + if way < -1e-9 * p.length.0 { way + p.length.0 } else { way.max(0.0) };
                // The ends of a period are one place
                match out.iter_mut().find(|o| (o.x - x).abs() < 1e-9 * p.length.0 + 4.0 * f64::EPSILON * x.abs()) {
                    Some(o) => (o.left, o.right) = (o.left.or(q.left), o.right.or(q.right)),
                    None => out.push(Place { x, ..q }),
                }
            }
            out.sort_by(|a, b| a.x.total_cmp(&b.x));
            // Before a there is nothing
            out.iter_mut().filter(|o| o.x == a).for_each(|o| o.left = None);
            return Some(Answer::Diverges(out, true));
        }
    };
    let part = if rest > 1e-15 * p.length.0 {
        let Some(Answer::Value(v)) = get(from, from + rest) else { return None };
        v
    } else {
        Value { signed: 0.0, area: 0.0, err: 1e-15 * one.area, area_err: 1e-15 * one.area, ..one }
    };
    let (each, each_err) = if p.cancels { (0.0, 0.0) } else { (one.signed, one.err) };
    // The phase at the end, if the length of a period is rounded
    let phase = if p.exact { 0.0 } else { 4.0 * f64::EPSILON * (a.abs() + b.abs()) * one.area / p.length.0 };
    let (signed, area) = (n * each + part.signed, n * one.area + part.area);
    Some(Answer::Value(Value {
        signed,
        area,
        err: n * each_err + part.err + phase + f64::EPSILON * signed.abs(),
        area_err: n * one.area_err + part.area_err + phase + f64::EPSILON * area,
        points: f.points.get(),
        window: (a, b),
        rounding: one.rounding || part.rounding,
        period: Some(p.length.0),
    }))
}
