//! The equations of motion, in SI units.
//!
//! v = u + at, s = ut + ½at², v² = u² + 2as, s = ½(u + v)t, s = vt − ½at².

use crate::read::{float, Exact, Quantity::{self, *}};
use crate::show::{number, precise};
use num_traits::{Signed, Zero};

/// s, u, v, a, t, in the order of `Quantity::ALL`.
pub type Motion = [f64; 5];

#[derive(Debug, Clone, PartialEq)]
pub struct Solution {
    pub motion: Motion,
    /// The two equations with the numbers filled in.
    pub steps: [String; 2],
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Solved {
    /// One or two, the shortest time first.
    pub solutions: Vec<Solution>,
    /// Negative times that were left out.
    pub before_start: Vec<Motion>,
}

/// In brackets if it is negative.
fn bracket(x: f64) -> String {
    let t = number(x);
    if t.starts_with('-') { format!("({t})") } else { t }
}

fn n(x: &Exact) -> String {
    bracket(float(x))
}

/// The result of an equation.
fn end(x: &Exact) -> String {
    number(float(x))
}

fn err<T>(text: &str) -> Result<T, String> {
    Err(text.into())
}

fn one(motion: [&Exact; 5], steps: [String; 2]) -> Result<Solved, String> {
    Ok(Solved { solutions: vec![Solution { motion: motion.map(float), steps }], before_start: vec![] })
}

const NO_TIME: &str = "With a time of 0 the acceleration cannot be calculated. Enter a time above 0.";

/// `given` must hold exactly three values.
pub fn solve(given: &[Option<Exact>; 5]) -> Result<Solved, String> {
    let two = &Exact::from_integer(2.into());
    match given {
        [None, Some(u), Some(v), Some(a), None] => {
            if a.is_zero() {
                return if u == v {
                    err("With a constant velocity (acceleration 0), the displacement and the time can have any value. Enter the displacement or the time too, and leave out one of the velocities.")
                } else {
                    err("With an acceleration of 0 the velocity does not change, but the initial and final velocity are different.")
                };
            }
            let t = (v - u) / a;
            if t.is_negative() {
                return Err(format!(
                    "These values need a negative time, t = {} s: with this acceleration the velocity was {} m/s before it was {} m/s. Check the signs: braking needs an acceleration with the opposite sign of the velocity, such as 20 m/s with -5 m/s².",
                    end(&t), end(v), end(u)
                ));
            }
            let s = (v - u) * (u + v) / (two * a);
            one([&s, u, v, a, &t], [
                format!("v = u + at, so t = (v − u) ÷ a = ({} − {}) ÷ {} = {} s", n(v), n(u), n(a), end(&t)),
                format!("v² = u² + 2as, so s = (v² − u²) ÷ 2a = ({}² − {}²) ÷ (2 × {}) = {} m", n(v), n(u), n(a), end(&s)),
            ])
        }
        [None, Some(u), Some(v), None, Some(t)] => {
            if t.is_zero() {
                return err(NO_TIME);
            }
            let (a, s) = ((v - u) / t, (u + v) / two * t);
            one([&s, u, v, &a, t], [
                format!("v = u + at, so a = (v − u) ÷ t = ({} − {}) ÷ {} = {} m/s²", n(v), n(u), n(t), end(&a)),
                format!("s = ½(u + v)t = ½ × ({} + {}) × {} = {} m", n(u), n(v), n(t), end(&s)),
            ])
        }
        [Some(s), Some(u), Some(v), None, None] => {
            let sum = &(u + v);
            if u.is_zero() && v.is_zero() {
                return if s.is_zero() {
                    err("The object does not move: both velocities and the displacement are 0. So the acceleration and the time cannot be calculated. Enter other values.")
                } else {
                    err("Both velocities are 0. With a constant acceleration, an object that starts and ends at rest has not moved, so it cannot have this displacement. Split the motion into speeding up and slowing down.")
                };
            }
            if sum.is_zero() {
                return if s.is_zero() {
                    err("The object comes back to its start with the opposite velocity. That fits any acceleration, so enter the acceleration or the time too, and leave out the final velocity.")
                } else {
                    err("The final velocity is the opposite of the initial velocity. With a constant acceleration, the object is then back at its start, so the displacement must be 0.")
                };
            }
            if s.is_zero() {
                return if u == v {
                    err("With a displacement of 0 and equal velocities, no time has passed, so the acceleration cannot be calculated. Enter another displacement.")
                } else {
                    err("The displacement is 0, but the velocity changes. With a constant acceleration, an object is at its start again only with the opposite velocity.")
                };
            }
            let a = (v - u) * sum / (two * s);
            let t = two * s / sum;
            if t.is_negative() {
                return Err(format!("These values need a negative time, t = {} s: the displacement and the average of the two velocities have opposite signs. Check the signs: forwards is positive and backwards is negative, for all values.", end(&t)));
            }
            one([s, u, v, &a, &t], [
                format!("v² = u² + 2as, so a = (v² − u²) ÷ 2s = ({}² − {}²) ÷ (2 × {}) = {} m/s²", n(v), n(u), n(s), end(&a)),
                format!("s = ½(u + v)t, so t = 2s ÷ (u + v) = 2 × {} ÷ ({} + {}) = {} s", n(s), n(u), n(v), end(&t)),
            ])
        }
        [None, Some(u), None, Some(a), Some(t)] => {
            let v = u + a * t;
            let s = u * t + a * t * t / two;
            one([&s, u, &v, a, t], [
                format!("v = u + at = {} + {} × {} = {} m/s", n(u), n(a), n(t), end(&v)),
                format!("s = ut + ½at² = {} × {} + ½ × {} × {}² = {} m", n(u), n(t), n(a), n(t), end(&s)),
            ])
        }
        [Some(s), Some(u), None, None, Some(t)] => {
            if t.is_zero() {
                return err(NO_TIME);
            }
            let a = two * (s - u * t) / (t * t);
            let v = two * s / t - u;
            one([s, u, &v, &a, t], [
                format!("s = ut + ½at², so a = 2(s − ut) ÷ t² = 2 × ({} − {} × {}) ÷ {}² = {} m/s²", n(s), n(u), n(t), n(t), end(&a)),
                format!("s = ½(u + v)t, so v = 2s ÷ t − u = 2 × {} ÷ {} − {} = {} m/s", n(s), n(t), n(u), end(&v)),
            ])
        }
        [None, None, Some(v), Some(a), Some(t)] => {
            let u = v - a * t;
            let s = v * t - a * t * t / two;
            one([&s, &u, v, a, t], [
                format!("v = u + at, so u = v − at = {} − {} × {} = {} m/s", n(v), n(a), n(t), end(&u)),
                format!("s = vt − ½at² = {} × {} − ½ × {} × {}² = {} m", n(v), n(t), n(a), n(t), end(&s)),
            ])
        }
        [Some(s), None, Some(v), None, Some(t)] => {
            if t.is_zero() {
                return err(NO_TIME);
            }
            let a = two * (v * t - s) / (t * t);
            let u = two * s / t - v;
            one([s, &u, v, &a, t], [
                format!("s = vt − ½at², so a = 2(vt − s) ÷ t² = 2 × ({} × {} − {}) ÷ {}² = {} m/s²", n(v), n(t), n(s), n(t), end(&a)),
                format!("s = ½(u + v)t, so u = 2s ÷ t − v = 2 × {} ÷ {} − {} = {} m/s", n(s), n(t), n(v), end(&u)),
            ])
        }
        [Some(s), None, None, Some(a), Some(t)] => {
            if t.is_zero() {
                return err("With a time of 0 the velocities cannot be calculated. Enter a time above 0.");
            }
            let (mean, half) = (&(s / t), &(a * t / two));
            let (u, v) = (mean - half, mean + half);
            one([s, &u, &v, a, t], [
                format!("s = ut + ½at², so u = s ÷ t − ½at = {} ÷ {} − ½ × {} × {} = {} m/s", n(s), n(t), n(a), n(t), end(&u)),
                format!("s = vt − ½at², so v = s ÷ t + ½at = {} ÷ {} + ½ × {} × {} = {} m/s", n(s), n(t), n(a), n(t), end(&v)),
            ])
        }
        [Some(s), Some(u), None, Some(a), None] => place(s, u, a, Initial),
        [Some(s), None, Some(v), Some(a), None] => place(s, v, a, Final),
        _ => err("Enter exactly three of the five values."),
    }
}

/// From the displacement, the acceleration and one velocity `w`. These are the cases with a root.
fn place(s: &Exact, w: &Exact, a: &Exact, known: Quantity) -> Result<Solved, String> {
    let first = known == Initial;
    let (x, y, sign) = if first { ("u", "v", "+") } else { ("v", "u", "−") };
    if a.is_zero() {
        if w.is_zero() {
            return if s.is_zero() {
                err("The object does not move: velocity, acceleration and displacement are 0. So the time cannot be calculated.")
            } else {
                err("The velocity and the acceleration are 0, so the object never moves and cannot have this displacement.")
            };
        }
        let t = s / w;
        if t.is_negative() {
            return err("The velocity is constant (acceleration 0) and has the opposite sign of the displacement, so the object never gets there. Check the signs.");
        }
        return one([s, w, w, a, &t], [
            format!("v = u + at with a = 0, so {y} = {x} = {} m/s", end(w)),
            format!("s = ut with a = 0, so t = s ÷ u = {} ÷ {} = {} s", n(s), n(w), end(&t)),
        ]);
    }
    let twice = &(a * s * Exact::from_integer(2.into()));
    let square = if first { w * w + twice } else { w * w - twice };
    // Only the root itself needs floating point.
    let (s, w, a, twice) = (float(s), float(w), float(a), float(twice));
    if square.is_negative() {
        return Err(if !first {
            format!(
                "No initial velocity fits: u² = v² − 2as would be negative. After {} m with this acceleration, the speed is at least √(2as) = {} m/s. Check the signs.",
                precise(s), precise(twice.sqrt())
            )
        } else if w * a < 0.0 {
            format!(
                "The object never gets to s = {} m: v² = u² + 2as would be negative. It stops at {} m after {} s, and then goes back.",
                precise(s), precise(-w * w / (2.0 * a)), precise(-w / a)
            )
        } else {
            format!("The object never gets to s = {} m: v² = u² + 2as would be negative. It moves the other way. Check the signs of the displacement and the acceleration.", precise(s))
        });
    }
    // The root with the same sign as w, and the other one without loss of digits.
    let root = float(&square).sqrt();
    let same = if w < 0.0 { -root } else { root };
    let sum = w + same;
    // The time at which the other velocity is -same, and the time at which it is +same.
    let mut ends = if first { vec![(-same, -sum / a)] } else { vec![(-same, sum / a)] };
    if !square.is_zero() {
        ends.push((same, 2.0 * s / sum));
    }
    let mut solved = Solved::default();
    ends.sort_by(|p, q| p.1.total_cmp(&q.1));
    for (other, t) in ends {
        let (u, v) = if first { (w, other) } else { (other, w) };
        let motion = [s, u, v, a, t].map(|x| x + 0.0);
        if motion[4] < 0.0 {
            solved.before_start.push(motion);
            continue;
        }
        let pm = if other < 0.0 { "−" } else { "" };
        solved.solutions.push(Solution {
            motion,
            steps: [
                format!("v² = u² + 2as, so {y} = {pm}√({x}² {sign} 2as) = {pm}√({}² {sign} 2 × {} × {}) = {} m/s", bracket(w), bracket(a), bracket(s), number(other)),
                format!("v = u + at, so t = (v − u) ÷ a = ({} − {}) ÷ {} = {} s", bracket(v), bracket(u), bracket(a), number(t)),
            ],
        });
    }
    if solved.solutions.is_empty() {
        return Err(format!("The object never gets to s = {} m after the start: the time would be negative. It moves the other way. Check the signs of the displacement, the velocity and the acceleration.", precise(s)));
    }
    Ok(solved)
}
