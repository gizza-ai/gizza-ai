//! Writes exact numbers, points and equations as text.
use crate::{Line, Point, DECIMAL_DIGITS};
use gizza_ai_fraction_calculator_core::{calculate, Outcome};
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// "5/3" or "2".
pub fn fraction(q: &Q) -> String {
    if q.is_integer() {
        q.numer().to_string()
    } else {
        format!("{}/{}", q.numer(), q.denom())
    }
}

/// The decimal with DECIMAL_DIGITS significant digits, and whether it is exact.
pub fn decimal_and_exact(q: &Q) -> (String, bool) {
    match calculate(&fraction(q), Some(f64::from(DECIMAL_DIGITS))).map(|s| s.outcome) {
        Ok(Outcome::Value(v)) => (v.decimal, v.decimal_exact),
        _ => (fraction(q), true),
    }
}

pub fn decimal(q: &Q) -> String {
    decimal_and_exact(q).0
}

/// "1/3 ≈ 0.3333333333", "1/2 = 0.5" or "2".
pub fn with_decimal(q: &Q) -> String {
    let (text, exact) = decimal_and_exact(q);
    match (q.is_integer(), exact) {
        (true, _) => text,
        (_, true) => format!("{} = {text}", fraction(q)),
        _ => format!("{} ≈ {text}", fraction(q)),
    }
}

/// An angle with DECIMAL_DIGITS significant digits, without 45.00000000000001. Exact values and
/// roots are written by `decimal`.
pub fn float(x: f64) -> String {
    let rounded: f64 = format!("{x:.*e}", DECIMAL_DIGITS as usize - 1).parse().unwrap_or(x);
    if rounded == 0.0 {
        "0".into()
    } else if (1e-6..1e15).contains(&rounded.abs()) {
        rounded.to_string()
    } else {
        format!("{rounded:e}")
    }
}

pub fn point(p: &Point) -> String {
    format!("({}, {})", fraction(&p.x), fraction(&p.y))
}

pub fn point_decimal(p: &Point) -> String {
    format!("({}, {})", decimal(&p.x), decimal(&p.y))
}

/// "(5/2, 1) = (2.5, 1)"; only "(1, 2)" for whole numbers.
pub fn point_with_decimal(p: &Point) -> String {
    if p.x.is_integer() && p.y.is_integer() {
        return point(p);
    }
    let sign = if decimal_and_exact(&p.x).1 && decimal_and_exact(&p.y).1 { "=" } else { "≈" };
    format!("{} {sign} {}", point(p), point_decimal(p))
}

/// A factor in front of x or a parenthesis: "", "-", "3", "(1/3)" or "-(1/3)".
fn factor(q: &Q, number: &dyn Fn(&Q) -> String) -> String {
    if q.abs().is_one() {
        return if q.is_negative() { "-" } else { "" }.into();
    }
    let text = number(&q.abs());
    let sign = if q.is_negative() { "-" } else { "" };
    if text.contains(['/', 'e']) {
        format!("{sign}({text})")
    } else {
        format!("{sign}{text}")
    }
}

/// " + 3", " - 3" or "".
fn added(q: &Q, number: &dyn Fn(&Q) -> String) -> String {
    if q.is_zero() {
        return String::new();
    }
    format!(" {} {}", if q.is_negative() { '-' } else { '+' }, number(&q.abs()))
}

/// y = mx + b, or x = c.
pub fn equation(line: &Line, number: &dyn Fn(&Q) -> String) -> String {
    match line {
        Line::Vertical { x } => format!("x = {}", number(x)),
        Line::Sloped { m, b } if m.is_zero() => format!("y = {}", number(b)),
        Line::Sloped { m, b } => format!("y = {}x{}", factor(m, number), added(b, number)),
    }
}

/// The equation with decimals, if the exact one has a fraction, with "≈" if a value is rounded.
pub fn equation_decimal(line: &Line) -> Option<String> {
    let values: Vec<&Q> = match line {
        Line::Vertical { x } => vec![x],
        Line::Sloped { m, b } => vec![m, b],
    };
    if values.iter().all(|q| q.is_integer()) {
        return None;
    }
    let exact = values.iter().all(|q| decimal_and_exact(q).1);
    let text = equation(line, &decimal);
    Some(if exact { text } else { text.replacen('=', "≈", 1) })
}

/// y - y1 = m(x - x1)
pub fn point_slope(m: &Q, p: &Point) -> String {
    let left = format!("y{}", added(&-&p.y, &fraction));
    if m.is_zero() {
        return format!("{left} = 0");
    }
    let run = format!("x{}", added(&-&p.x, &fraction));
    let factor = factor(m, &fraction);
    if p.x.is_zero() || factor.is_empty() {
        format!("{left} = {factor}{run}")
    } else {
        format!("{left} = {factor}({run})")
    }
}

/// The smallest number that makes every number of y = mx + b or x = c whole.
pub fn common_denominator(line: &Line) -> BigInt {
    match line {
        Line::Vertical { x } => x.denom().clone(),
        Line::Sloped { m, b } => m.denom().lcm(b.denom()),
    }
}

/// Whole a, b, c without a common factor, with a > 0, or a = 0 and b > 0.
fn whole_coefficients(line: &Line) -> (BigInt, BigInt, BigInt) {
    match line {
        Line::Vertical { x } => (x.denom().clone(), BigInt::zero(), x.numer().clone()),
        Line::Sloped { m, b } => {
            let k = common_denominator(line);
            let times = |q: &Q| q.numer() * (&k / q.denom());
            // k*y = k*m*x + k*b
            let (a, b, c) = (-times(m), k.clone(), times(b));
            if a.is_negative() { (-a, -b, -c) } else { (a, b, c) }
        }
    }
}

/// Ax + By = C
pub fn standard(line: &Line) -> String {
    let (a, b, c) = whole_coefficients(line);
    let times = |n: &BigInt, letter: char| if n.is_one() { letter.to_string() } else { format!("{n}{letter}") };
    let left = match (a.is_zero(), b.is_zero()) {
        (false, true) => times(&a, 'x'),
        (true, _) => times(&b, 'y'),
        _ => format!("{} {} {}", times(&a, 'x'), if b.is_negative() { '-' } else { '+' }, times(&b.abs(), 'y')),
    };
    format!("{left} = {c}")
}

/// n = square² * rest with rest free of squares; None if that cannot be made sure quickly.
fn square_part(n: &BigInt) -> Option<(BigInt, BigInt)> {
    const LARGEST: u32 = 10_000;
    let (mut left, mut square, mut rest) = (n.clone(), BigInt::one(), BigInt::one());
    for p in (2..=LARGEST).filter(|p| *p == 2 || p % 2 == 1) {
        if left.is_one() {
            break;
        }
        let mut odd = false;
        while (&left % p).is_zero() {
            left /= p;
            if odd {
                square *= p;
            }
            odd = !odd;
        }
        if odd {
            rest *= p;
        }
    }
    let root = left.sqrt();
    if &root * &root == left {
        return Some((square * root, rest));
    }
    // Every prime factor is above LARGEST, so below its cube there are at most two.
    (left < BigInt::from(LARGEST).pow(3)).then(|| (square, rest * left))
}

/// The square root of a q that is not a square, written like every other decimal.
fn root_decimal(q: &Q) -> String {
    // The smallest root is above 1e-40, so this leaves at least 20 significant digits.
    const PLACES: u32 = 60;
    let cut = (q.numer() * BigInt::from(10).pow(2 * PLACES) / q.denom()).sqrt();
    // The root goes on after the cut, so it never ends exactly between two roundings.
    decimal(&Q::new(cut * 10 + 1, BigInt::from(10).pow(PLACES + 1)))
}

/// The square root of q: exact, such as "(3√5)/2", if it can be simplified for sure; and decimal.
pub fn square_root(q: &Q) -> (Option<String>, String) {
    let (Some((a, r)), Some((b, s))) = (square_part(q.numer()), square_part(q.denom())) else {
        return (None, root_decimal(q));
    };
    // √(a²r / b²s) = a√(rs) / bs
    let (under, below) = (&r * &s, &b * &s);
    if under.is_one() {
        let root = Q::new(a, below);
        return (Some(fraction(&root)), decimal(&root));
    }
    let front = if a.is_one() { String::new() } else { a.to_string() };
    let top = format!("{front}√{under}");
    // Without parentheses, √5/2 could also be the root of 5/2.
    (Some(if below.is_one() { top } else { format!("({top})/{below}") }), root_decimal(q))
}
