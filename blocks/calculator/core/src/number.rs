//! The arithmetic. Typed decimals and + - * / % ^ are worked out as exact
//! fractions, so nothing is lost when an expression mixes numbers of very
//! different size. Only values that have no exact form (pi, sin, sqrt(2), ...)
//! are `f64`, and those carry a bound on their own rounding error.

use std::cmp::Ordering;

use meval::shunting_yard::to_rpn;
use meval::tokenizer::{Operation, Token};
use meval::{Context, ContextProvider};
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{Pow, Signed, ToPrimitive, Zero};

use crate::explain;

/// Fractions with more bits than this become `f64`, which keeps every step fast.
/// 1e308 and 1e-308 still fit.
const MAX_BITS: u64 = 1200;
/// How far a function of the standard library can be off, relative to its result.
const FUNCTION_ERROR: f64 = 4.0 * f64::EPSILON;

#[derive(Clone)]
pub enum Number {
    Exact(BigRational),
    /// The true value is within `error` of `value`.
    Approx {
        value: f64,
        error: f64,
    },
}

use Number::{Approx, Exact};

impl Number {
    /// A value that `value` is the nearest `f64` to.
    fn nearest(value: f64) -> Number {
        rounded(value, 0.0)
    }

    /// Exactly `value`, unless it is infinite or NaN.
    fn exactly(value: f64) -> Number {
        BigRational::from_float(value).map_or_else(|| rounded(value, 0.0), Exact)
    }

    /// The value and how far it can be off.
    fn parts(&self) -> (f64, f64) {
        match self {
            Approx { value, error } => (*value, *error),
            Exact(r) => {
                let value = to_f64(r);
                let same = r.denom().magnitude().count_ones() == 1
                    && BigRational::from_float(value).is_some_and(|v| v == *r);
                (value, if same { 0.0 } else { half_step(value) })
            }
        }
    }

    /// What was lost by taking an exact number as `value`.
    fn lost(&self, value: f64) -> f64 {
        match (self, BigRational::from_float(value)) {
            (Exact(r), Some(v)) => {
                // r - v, without the cost of reducing the fraction.
                let top = r.numer() * v.denom() - v.numer() * r.denom();
                to_f64(&BigRational::new_raw(top, r.denom() * v.denom()))
            }
            _ => 0.0,
        }
    }

    /// The part of the error that is not known.
    fn unknown(&self) -> f64 {
        match self {
            Exact(_) => 0.0,
            Approx { error, .. } => *error,
        }
    }

    /// Whether this is zero, or rounding noise around zero such as sin(pi).
    fn may_be_zero(&self) -> bool {
        match self {
            Exact(r) => r.is_zero(),
            Approx { value, error } => value.abs() <= *error,
        }
    }

    fn is_finite(&self) -> bool {
        !matches!(self, Approx { value, .. } if !value.is_finite())
    }

    /// The decimal behind the rounding noise, if there clearly is one.
    fn cleaned(&self) -> Number {
        match self {
            Approx { value, error } => match shortest(*value, *error) {
                Some((short, true)) => exact_decimal(short).map_or_else(|| self.clone(), Exact),
                _ => self.clone(),
            },
            Exact(_) => self.clone(),
        }
    }

    /// The value with its rounding noise removed.
    fn settled(&self) -> Number {
        match self {
            Exact(_) => self.clone(),
            Approx { value, error } => Number::exactly(settle(*value, *error)),
        }
    }
}

pub fn to_f64(r: &BigRational) -> f64 {
    r.to_f64().unwrap_or(f64::NAN)
}

/// At least half the distance from `value` to the next `f64`.
fn half_step(value: f64) -> f64 {
    value.abs() * (f64::EPSILON / 2.0)
}

/// `value`, off by `error` from its operands and by the rounding of this step.
fn rounded(value: f64, error: f64) -> Number {
    if value.is_finite() && error.is_finite() {
        Approx {
            value,
            error: error + half_step(value),
        }
    } else {
        Approx { value, error: 0.0 }
    }
}

fn bits(r: &BigRational) -> u64 {
    r.numer().bits().max(r.denom().bits())
}

fn fraction(r: BigRational) -> Number {
    if bits(&r) > MAX_BITS {
        Number::nearest(to_f64(&r))
    } else {
        Exact(r)
    }
}

/// Remove rounding noise. Without a clean decimal behind the noise, the digits that
/// are lost are dropped, but only once there are more than a few.
pub fn settle(value: f64, error: f64) -> f64 {
    match shortest(value, error) {
        Some((short, clean)) if clean || error > 1e-13 * value.abs() => short,
        _ => value,
    }
}

/// The shortest decimal within `error` of `value`, or 0 if the error covers the
/// whole value; and whether it is so short that it cannot be chance, as for
/// 0.49999999999999994, which is 0.5.
fn shortest(value: f64, error: f64) -> Option<(f64, bool)> {
    if error == 0.0 || !value.is_finite() {
        return None;
    }
    if value.abs() <= error {
        return Some((0.0, error < 1e-9));
    }
    (0..15).find_map(|digits| {
        let short: f64 = format!("{value:.digits$e}").parse().ok()?;
        let chance = 2.0 * error / value.abs() * 10f64.powi(digits as i32);
        ((short - value).abs() <= error).then_some((short, chance < 1e-3))
    })
}

/// The numbers in `expr` as they were typed.
fn literals(expr: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = expr;
    while let Some(start) = rest.find(|c: char| c.is_ascii_alphanumeric() || c == '_') {
        rest = &rest[start..];
        let is_number = rest.starts_with(|c: char| c.is_ascii_digit());
        let end = if is_number {
            literal_length(rest)
        } else {
            rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .unwrap_or(rest.len())
        };
        if is_number {
            found.push(&rest[..end]);
        }
        rest = &rest[end..];
    }
    found
}

fn literal_length(s: &str) -> usize {
    let bytes = s.as_bytes();
    let digits_from = |from: usize| {
        bytes[from..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count()
    };
    let mut end = digits_from(0);
    if bytes.get(end) == Some(&b'.') {
        end += 1 + digits_from(end + 1);
    }
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(end + 1), Some(b'+' | b'-')));
        let power = digits_from(end + 1 + sign);
        if power > 0 {
            end += 1 + sign + power;
        }
    }
    end
}

/// The exact value of a decimal such as 12, 0.5 or 1.38e-23. `None` if it is too
/// long to keep as a fraction.
fn decimal(text: &str) -> Option<BigRational> {
    let (mantissa, power) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
    let (whole, part) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if whole.len() + part.len() > 400 {
        return None;
    }
    let digits: BigInt = format!("{whole}{part}").parse().ok()?;
    let power = power.parse::<i64>().ok()?.checked_sub(part.len() as i64)?;
    let scale = BigInt::from(10).pow(u32::try_from(power.abs()).ok().filter(|p| *p <= 800)?);
    let value = if power < 0 {
        // gcd(a, b) = gcd(a, b % a), which is much faster for a short number.
        let common = match digits.is_zero() {
            true => scale.clone(),
            false => digits.gcd(&(&scale % &digits)),
        };
        BigRational::new_raw(digits / &common, scale / &common)
    } else {
        BigRational::from(digits * scale)
    };
    (bits(&value) <= MAX_BITS).then_some(value)
}

/// The decimal that `value` is shown as: 1/10 for 0.1.
pub fn exact_decimal(value: f64) -> Option<BigRational> {
    let size = decimal(&format!("{:e}", value.abs()))?;
    Some(if value < 0.0 { -size } else { size })
}

/// Evaluate `tokens`, the tokens of `expr`. The error says why the result is not a
/// finite number.
pub fn evaluate(expr: &str, tokens: &[Token]) -> Result<Number, String> {
    // Reverse Polish notation keeps the numbers in the order they were typed.
    // meval's tokens hold rounded numbers, so read the digits again.
    let mut typed = literals(expr).into_iter();
    let context = Context::new();
    let mut stack: Vec<Number> = Vec::new();
    let mut reason = None;
    for token in to_rpn(tokens).map_err(|e| e.to_string())? {
        let count = match &token {
            Token::Number(_) | Token::Var(_) => 0,
            Token::Unary(_) => 1,
            Token::Func(_, count) => count.unwrap_or(1),
            _ => 2,
        };
        let args = stack.split_off(stack.len().saturating_sub(count));
        let result = match (&token, args.as_slice()) {
            (Token::Number(n), _) => typed
                .next()
                .and_then(decimal)
                .map_or_else(|| Number::nearest(*n), Exact),
            (Token::Var(name), _) => Number::nearest(context.get_var(name).unwrap_or(f64::NAN)),
            (Token::Unary(Operation::Minus), [a]) => negate(a),
            (Token::Unary(_), [a]) => a.clone(),
            (Token::Binary(op), [a, b]) => binary(*op, a, b),
            (Token::Func(name, _), args) => function(name, args, |xs| {
                context.eval_func(name, xs).unwrap_or(f64::NAN)
            }),
            _ => return Err("the expression is incomplete".into()),
        };
        if let (Approx { value, .. }, None) = (&result, &reason) {
            if !value.is_finite() && args.iter().all(Number::is_finite) {
                let why = explain::non_finite(*value, &token, args.last().is_some_and(|a| a.parts().0 == 0.0));
                // 1/(1/0) is not 0. A number that is only too large may still
                // end well, as in 1/(1+exp(1000)).
                if value.is_nan() || !overflows(&token, &args) {
                    return Err(why);
                }
                reason = Some(why);
            }
        }
        stack.push(result);
    }
    let result = stack.pop().ok_or("the expression is empty")?;
    let value = result.parts().0;
    if value.is_finite() {
        Ok(result)
    } else {
        Err(reason.unwrap_or_else(|| explain::undefined(value)))
    }
}

/// Whether an infinite result of `token` is just too large, not undefined.
fn overflows(token: &Token, args: &[Number]) -> bool {
    match token {
        Token::Func(name, _) => matches!(name.as_str(), "exp" | "sinh" | "cosh"),
        Token::Binary(Operation::Div) => !args[1].may_be_zero(),
        Token::Binary(Operation::Pow) => !args[0].may_be_zero(),
        _ => true,
    }
}

fn negate(a: &Number) -> Number {
    match a {
        Exact(r) => Exact(-r),
        Approx { value, error } => Approx {
            value: -value,
            error: *error,
        },
    }
}

fn binary(op: Operation, a: &Number, b: &Number) -> Number {
    if let (Exact(x), Exact(y)) = (a, b) {
        match op {
            Operation::Plus => return fraction(x + y),
            Operation::Minus => return fraction(x - y),
            Operation::Times => return fraction(x * y),
            Operation::Div if !y.is_zero() => return fraction(x / y),
            Operation::Rem if !y.is_zero() => return fraction(x % y),
            Operation::Pow => {
                if let Some(power) = exact_power(x, y) {
                    return fraction(power);
                }
            }
            _ => {}
        }
    }
    let ((x, dx), (y, dy)) = (a.parts(), b.parts());
    match op {
        Operation::Plus => rounded(x + y, dx + dy),
        Operation::Minus => rounded(x - y, dx + dy),
        Operation::Times => rounded(x * y, x.abs() * dy + y.abs() * dx + dx * dy),
        Operation::Div => {
            // cos(pi/2) is only noise around zero.
            if b.may_be_zero() {
                return rounded(if a.may_be_zero() { f64::NAN } else { f64::INFINITY }, 0.0);
            }
            let q = x / y;
            // Above zero, unless y is so small that it has lost its digits.
            let smallest = y.abs() - dy;
            let error = if smallest > 0.0 {
                (dx + q.abs() * dy) / smallest
            } else {
                0.0
            };
            rounded(q, error)
        }
        Operation::Rem => {
            let error = dx + (x / y).trunc().abs() * dy;
            // sqrt(3)^2 % 3 is 0, although sqrt(3)^2 is just under 3 in f64.
            let from_multiple = (x - (x / y).round() * y).abs();
            if error >= y.abs() / 2.0 {
                // exp(50) is not known to the unit, so neither is exp(50) % 7.
                rounded(f64::NAN, 0.0)
            } else if from_multiple <= error {
                Exact(BigRational::zero())
            } else {
                rounded(x % y, error)
            }
        }
        Operation::Pow if y < 0.0 && a.may_be_zero() => rounded(f64::INFINITY, 0.0),
        Operation::Pow => {
            // A large power magnifies what x and y lost as f64, so put it back:
            // (x + dx)^(y + dy) = x^y * exp(y*dx/x + ln(x)*dy).
            let shift = y * (a.lost(x) / x) + x.abs().ln() * b.lost(y);
            let shift = if shift.is_finite() { shift } else { 0.0 };
            let value = x.powf(y) * shift.exp();
            let (dx, dy) = (a.unknown(), b.unknown());
            let relative = y.abs() * (dx / x.abs()) + x.abs().ln().abs() * dy + FUNCTION_ERROR;
            rounded(value, value.abs() * relative.min(0.5))
        }
    }
}

fn exact_power(base: &BigRational, power: &BigRational) -> Option<BigRational> {
    if !power.is_integer() || (base.is_zero() && power.is_negative()) {
        return None;
    }
    let n = power.numer().abs();
    let n = match n.to_u32() {
        // 0, 1 and -1 stay small whatever the power is.
        _ if bits(base) == 1 && !n.is_zero() => 1 + u32::from(n.is_even()),
        n => n?,
    };
    if bits(base).checked_mul(u64::from(n))? > 2 * MAX_BITS {
        return None;
    }
    // A reduced fraction stays reduced, so there is no need to reduce it again.
    let (top, bottom) = (Pow::pow(base.numer(), n), Pow::pow(base.denom(), n));
    Some(match power.is_negative() {
        true => BigRational::new_raw(top, bottom).recip(),
        false => BigRational::new_raw(top, bottom),
    })
}

/// Call the function `name`; `f` is its `f64` version.
fn function(name: &str, args: &[Number], f: impl Fn(&[f64]) -> f64) -> Number {
    let step = |change: fn(&BigRational) -> BigRational| match args[0].settled() {
        Exact(r) => Exact(change(&r)),
        other => Number::exactly(f(&[other.parts().0])),
    };
    match name {
        "floor" => return step(BigRational::floor),
        "ceil" => return step(BigRational::ceil),
        "round" => return step(BigRational::round),
        // f64::signum has no zero: it gives 1 for 0 and -1 for -0.
        "signum" => return step(BigRational::signum),
        "abs" => {
            return match &args[0] {
                Exact(r) => Exact(r.abs()),
                Approx { value, error } => Approx {
                    value: value.abs(),
                    error: *error,
                },
            }
        }
        "min" => return pick(args, Ordering::Less),
        "max" => return pick(args, Ordering::Greater),
        "sqrt" => {
            if let Exact(r) = &args[0] {
                if let Some(root) = exact_root(r) {
                    return Exact(root);
                }
            }
        }
        _ => {}
    }
    // sin(pi/2) is 1, so asin(sin(pi/2)) must not suffer from the noise in it.
    let args: Vec<Number> = args.iter().map(Number::cleaned).collect();
    if let ("tan", Approx { value, error }) = (name, &args[0]) {
        if value.cos().abs() <= *error {
            return rounded(f64::INFINITY, 0.0); // pi/2 itself
        }
    }
    let parts: Vec<(f64, f64)> = args.iter().map(Number::parts).collect();
    let mut at: Vec<f64> = parts.iter().map(|p| p.0).collect();
    let plain = f(&at);
    let lost = match (name, &args[0]) {
        ("sin" | "cos" | "tan" | "exp" | "ln", Exact(_)) if parts[0].1 > 0.0 => args[0].lost(at[0]),
        _ => 0.0,
    };
    let (value, corrected) = match shifted(name, plain, at[0], lost) {
        Some(value) if value.is_finite() => (value, true),
        _ => (plain, false),
    };
    let mut error = (value.abs() + plain.abs()) / 2.0 * FUNCTION_ERROR;
    for (i, (x, dx)) in parts.iter().copied().enumerate() {
        let dx = if corrected { args[i].unknown() } else { dx };
        if dx == 0.0 {
            continue;
        }
        // How much the result moves when this argument moves by its error.
        let step = dx.max(x.abs() * f64::EPSILON);
        let mut moved = 0.0f64;
        for near in [x - step, x + step] {
            at[i] = near;
            moved = moved.max((f(&at) - plain).abs()); // max ignores NaN
        }
        at[i] = x;
        // Next to a pole the change says nothing.
        if moved < plain.abs().max(1.0) {
            error += moved;
        }
    }
    let known = parts.iter().all(|p| p.1 == 0.0);
    let at_zero = at.iter().all(|x| *x == 0.0);
    if known && (value == 0.0 || (at_zero && value == 1.0)) {
        return Number::exactly(value); // sin(0), ln(1), cos(0)
    }
    rounded(value, error)
}

/// The function at `x + lost`, given its `value` at `x`, for the functions that
/// magnify the part of a number that `f64` cannot hold: sin(147.9), exp(200.3).
fn shifted(name: &str, value: f64, x: f64, lost: f64) -> Option<f64> {
    if lost == 0.0 {
        return None;
    }
    Some(match name {
        "sin" => value * lost.cos() + x.cos() * lost.sin(),
        "cos" => value * lost.cos() - x.sin() * lost.sin(),
        "tan" => (value + lost.tan()) / (1.0 - value * lost.tan()),
        "exp" => value * lost.exp(),
        "ln" => value + (lost / x).ln_1p(),
        _ => return None,
    })
}

/// The smallest (`Less`) or largest (`Greater`) argument. Like `f64::max`, it
/// passes over NaN.
fn pick(args: &[Number], wanted: Ordering) -> Number {
    let mut best = &args[0];
    for next in &args[1..] {
        let order = match (next, best) {
            (Exact(a), Exact(b)) => Some(a.cmp(b)),
            _ => next.parts().0.partial_cmp(&best.parts().0),
        };
        if order == Some(wanted) || best.parts().0.is_nan() {
            best = next;
        }
    }
    best.clone()
}

/// The square root of `r`, if it is a fraction too: sqrt(16), sqrt(0.01).
fn exact_root(r: &BigRational) -> Option<BigRational> {
    if r.is_negative() {
        return None;
    }
    let (top, bottom) = (r.numer().sqrt(), r.denom().sqrt());
    (&top * &top == *r.numer() && &bottom * &bottom == *r.denom())
        .then(|| BigRational::new_raw(top, bottom))
}
