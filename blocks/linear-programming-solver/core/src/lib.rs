//! Linear programming with exact fractions: the largest or smallest value of a linear
//! objective under linear constraints.
mod expression;
mod format;
mod lex;
mod number;
mod parse;
mod simplex;
#[cfg(test)]
mod tests;

pub use format::report;
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};
use simplex::{Outcome, Relation, Row};

pub const MAX_CHARS: usize = 20_000;
pub const MAX_VARIABLES: usize = 20;
/// Not counting x >= 0.
pub const MAX_CONSTRAINTS: usize = 30;
/// Significant digits and power of ten of a number.
pub const MAX_DIGITS: usize = 20;
pub const MAX_EXPONENT: i64 = 30;
/// Significant digits of decimal values.
pub const OUT_DIGITS: usize = 10;
/// Exact values with more characters than this are left out.
pub const MAX_EXACT_CHARS: usize = 40;
/// Powers of ten that a JSON number can hold safely.
const MAX_OUT_EXPONENT: u32 = 300;

/// A number of the result.
#[derive(Clone)]
pub struct Amount {
    /// Rounded to OUT_DIGITS.
    pub decimal: String,
    /// A whole number or fraction, if it is short enough.
    pub exact: Option<String>,
    pub rounded: bool,
}

impl Amount {
    pub fn number(&self) -> f64 {
        // The text is a plain decimal number that fits into an f64.
        self.decimal.parse().unwrap_or(f64::NAN)
    }
}

pub struct Value {
    pub name: String,
    pub amount: Amount,
}

/// A constraint at the optimum.
pub struct Check {
    pub label: Option<String>,
    /// As it was read, with the variables on the left.
    pub text: String,
    pub left: Amount,
    /// The distance between the two sides, never negative.
    pub slack: Amount,
    pub binding: bool,
    /// The change of the optimum per unit added to the right-hand side.
    pub shadow_price: Option<Amount>,
}

pub enum Answer {
    Optimal {
        optimum: Amount,
        solution: Vec<Value>,
        /// Another point with the same objective value, if there is one.
        other: Option<Vec<Value>>,
        constraints: Vec<Check>,
    },
    Infeasible {
        /// Constraints that cannot all hold together.
        conflict: Vec<String>,
    },
    Unbounded {
        /// A point that meets all constraints.
        start: Vec<Value>,
        /// Any multiple of these changes keeps them and improves the objective.
        direction: Vec<Value>,
    },
}

pub struct Solved {
    pub maximize: bool,
    /// As it was read.
    pub objective: String,
    pub constraints: Vec<String>,
    /// Variables that were taken as >= 0 although the input does not say so.
    pub assumed: Vec<String>,
    /// Variables that can be negative as far as their own sign is concerned.
    pub free: Vec<String>,
    pub answer: Answer,
    /// Show decimals, because decimals were typed.
    pub decimals: bool,
    pub notes: Vec<String>,
}

/// The sum of a * b, for b as `simplex::whole` gives it. Adding whole numbers is much
/// faster than adding long fractions.
fn dot(a: &[Q], b: &(Vec<BigInt>, Q)) -> Q {
    let (a, scale) = simplex::whole(a);
    let sum: BigInt = a.iter().zip(&b.0).map(|(a, b)| a * b).sum();
    Q::from(sum) / (scale * &b.1)
}

/// Solve a problem such as "max 3x + 5y; x + 2y <= 14; x - y <= 2". `variables` says
/// what holds for variables without a sign condition: "nonnegative" (also if empty) or "free".
pub fn solve(problem: &str, variables: &str) -> Result<Solved, String> {
    let all_free = match variables.trim() {
        "" | "nonnegative" => false,
        "free" => true,
        _ => return Err("variables must be nonnegative or free.".into()),
    };
    let p = parse::parse(problem, all_free)?;
    let mut notes = p.notes;
    let n = p.names.len();
    let objective: Vec<Q> = p.objective.iter().map(|c| if p.maximize { c.clone() } else { -c }).collect();
    let listed: Vec<usize> = (0..p.constraints.len()).filter(|&i| p.constraints[i].sign_of.is_none()).collect();
    let row = |&i: &usize| {
        let c = &p.constraints[i];
        Row { coefficients: c.factors.clone(), relation: c.relation, rhs: c.rhs.clone() }
    };
    let rows: Vec<Row> = listed.iter().map(row).collect();
    let outcome = simplex::maximize(&objective, &rows, &p.nonnegative)?;

    let (mut too_large, mut left_out) = (false, false);
    let largest = Q::from(BigInt::from(10).pow(MAX_OUT_EXPONENT));
    let mut amount = |q: &Q| {
        too_large |= !q.is_zero() && (q.abs() > largest || q.abs().recip() > largest);
        let (decimal, same) = number::decimal(q, OUT_DIGITS);
        let exact = Some(q.to_string()).filter(|t| t.len() <= MAX_EXACT_CHARS);
        left_out |= exact.is_none();
        Amount { decimal, exact, rounded: !same }
    };
    let mut values = |point: &[Q]| -> Vec<Value> { p.names.iter().zip(point).map(|(name, q)| Value { name: name.clone(), amount: amount(q) }).collect() };
    let text = |i: usize| format::constraint(&p.constraints[i], &p.names, p.decimals);
    let assumed: Vec<String> = (0..n).filter(|&j| p.assumed[j]).map(|j| p.names[j].clone()).collect();

    let answer = match outcome {
        Outcome::Infeasible { rows, nonnegative } => {
            let mut conflict: Vec<String> = rows.iter().map(|&k| text(listed[k])).collect();
            conflict.extend(nonnegative.iter().map(|&j| format!("{} >= 0{}", p.names[j], if p.assumed[j] { " (assumed)" } else { "" })));
            let signs: Vec<&str> = nonnegative.iter().filter(|&&j| p.assumed[j]).map(|&j| p.names[j].as_str()).collect();
            if !signs.is_empty() {
                notes.push(format!("The conflict uses the assumption that variables are >= 0. If they can be negative, add \"{} free\".", signs.join(", ")));
            }
            Answer::Infeasible { conflict }
        }
        Outcome::Unbounded { point, direction } => {
            // The smallest whole numbers.
            let lcm = direction.iter().fold(BigInt::one(), |l, q| l.lcm(q.denom()));
            let gcd = direction.iter().fold(BigInt::zero(), |g, q| g.gcd(&(q.numer() * (&lcm / q.denom()))));
            let scale = Q::new(lcm, gcd.max(BigInt::one()));
            let direction: Vec<Q> = direction.iter().map(|q| q * &scale).collect();
            Answer::Unbounded { start: values(&point), direction: values(&direction) }
        }
        Outcome::Optimal { point, other, prices } => {
            let solution = values(&point);
            let other = other.map(|o| values(&o));
            let prices = prices.map(|prices| {
                // Of the largest value of the objective, or of minus the objective.
                let mut all = vec![Q::zero(); p.constraints.len()];
                listed.iter().zip(prices.rows).for_each(|(&i, v)| all[i] = v);
                for (c, v) in p.constraints.iter().zip(&mut all) {
                    if let Some(j) = c.sign_of {
                        *v = &prices.limits[j] / &c.factors[j];
                    }
                    if !p.maximize {
                        *v = -&*v;
                    }
                }
                all
            });
            if prices.is_none() && !p.constraints.is_empty() {
                notes.push("Shadow prices are left out, because more limits than necessary meet at this point, so the prices might not be unique.".into());
            }
            let mut on_strict = false;
            let mut constraints = vec![];
            let whole = simplex::whole(&point);
            for (i, c) in p.constraints.iter().enumerate() {
                let left = dot(&c.factors, &whole);
                let slack = (&left - &c.rhs).abs();
                let binding = slack.is_zero();
                on_strict |= binding && c.strict;
                let shadow_price = prices.as_ref().map(|all| amount(&all[i]));
                constraints.push(Check { label: c.label.clone(), text: text(i), left: amount(&left), slack: amount(&slack), binding, shadow_price });
            }
            if on_strict {
                notes.push("This point lies on the limit of a constraint that was typed with < or >. If the limit itself is not allowed, the point can only be approached, not reached.".into());
            }
            if point.iter().any(|q| !q.is_integer()) {
                notes.push("Fractions are allowed for all variables. If you need whole numbers, rounding this solution does not always give the best one.".into());
            }
            Answer::Optimal { optimum: amount(&(dot(&p.objective, &whole) + &p.constant)), solution, other, constraints }
        }
    };
    if too_large {
        return Err(format!("The result has values beyond 1e{MAX_OUT_EXPONENT} or below 1e-{MAX_OUT_EXPONENT} in size, which are not supported. Use units that bring the numbers closer to 1."));
    }
    if left_out {
        notes.push(format!("Exact fractions with more than {MAX_EXACT_CHARS} characters are left out. Their decimal values are rounded to {OUT_DIGITS} significant digits."));
    }
    Ok(Solved {
        maximize: p.maximize,
        objective: format::expression(&p.objective, &p.constant, &p.names, p.decimals),
        constraints: (0..p.constraints.len()).map(text).collect(),
        assumed,
        free: (0..n).filter(|&j| !p.nonnegative[j]).map(|j| p.names[j].clone()).collect(),
        answer,
        decimals: p.decimals,
        notes,
    })
}

/// The sign of a relation.
fn sign(relation: Relation) -> &'static str {
    match relation {
        Relation::Le => "<=",
        Relation::Ge => ">=",
        Relation::Eq => "=",
    }
}
