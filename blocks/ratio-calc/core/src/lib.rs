//! Exact ratio arithmetic: simplify, solve a proportion, split an amount, scale to a value.
//!
//! `parse` reads the text, this file calculates with big-integer fractions, `report` writes the
//! page text. Numbers are read and turned into decimals by the fraction calculator's core.
mod parse;
mod report;

pub use report::report;

use gizza_ai_fraction_calculator_core::{calculate, Outcome};
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, ToPrimitive, Zero};
use parse::Term;
use serde::Serialize;

pub const MAX_CHARS: usize = 2000;
pub const MAX_TERMS: usize = 20;
/// Digits of a typed number, also of its numerator and denominator.
pub const MAX_NUMBER_DIGITS: usize = 40;
/// Decimal places for the shares of a split.
pub const MAX_DECIMALS: u32 = 10;
/// Significant digits of rounded values.
pub const DIGITS: u32 = 12;
pub const PERCENT_DIGITS: u32 = 6;

#[derive(Debug, Clone, Default)]
pub struct Request<'a> {
    pub ratio: &'a str,
    pub split: Option<&'a str>,
    pub decimals: Option<f64>,
    pub scale_to: Option<&'a str>,
    pub scale_term: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Number {
    /// A whole number, a decimal that ends, or a fraction such as "7/3".
    pub exact: String,
    pub decimal: String,
    /// Whether `decimal` is rounded.
    pub rounded: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TermInfo {
    pub entered: String,
    pub simplified: String,
    /// Percent of the sum of all terms. None if positive and negative terms are mixed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percent: Option<Number>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Unknown {
    pub name: String,
    /// "left" or "right" of the equals sign.
    pub side: &'static str,
    /// Position in that ratio, from 1.
    pub term: usize,
    pub value: Number,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Split {
    pub amount: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decimals: Option<u32>,
    pub shares: Vec<Number>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Scaled {
    pub ratio: String,
    pub terms: Vec<Number>,
    pub total: Number,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Solution {
    /// "ratio", "proportion" (with an unknown) or "comparison" (two known ratios).
    pub kind: &'static str,
    pub read_as: String,
    /// The ratio in lowest terms. For a comparison, of the left side.
    pub simplified: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unknowns: Vec<Unknown>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub solved: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equal: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub right_simplified: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub terms: Vec<TermInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub one_to_n: Option<Number>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n_to_one: Option<Number>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split: Option<Split>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scaled: Option<Scaled>,
    pub steps: Vec<String>,
    pub notes: Vec<String>,
}

pub(crate) fn too_long(field: &str) -> String {
    format!("{field} is longer than {MAX_CHARS} characters.")
}

pub fn solve(request: &Request) -> Result<Solution, String> {
    let filled = |s: Option<&'_ str>| s.is_some_and(|s| !s.trim().is_empty());
    let input = parse::ratio(request.ratio)?;
    if let Some(right) = &input.right {
        if filled(request.split) || filled(request.scale_to) {
            return Err("split and scale_to need one ratio without “=”, such as 2:3. Solve the proportion first, then use its result.".into());
        }
        return proportion(&input.left, right, input.notes);
    }
    let mut out = single(&input.left, input.notes)?;
    let values: Vec<Q> = input.left.iter().filter_map(|t| t.value().cloned()).collect();
    if let Some(text) = request.split.filter(|s| !s.trim().is_empty()) {
        out.split = Some(split(&values, text, request.decimals, &mut out.steps, &mut out.notes)?);
    }
    if let Some(text) = request.scale_to.filter(|s| !s.trim().is_empty()) {
        out.scaled = Some(scale(&values, text, request.scale_term, &mut out.steps, &mut out.notes)?);
    }
    Ok(out)
}

// ---- numbers as text ----

fn fraction(q: &Q) -> String {
    if q.is_integer() {
        q.numer().to_string()
    } else {
        format!("{}/{}", q.numer(), q.denom())
    }
}

fn decimal(q: &Q, digits: u32) -> Result<(String, bool), String> {
    if q.is_integer() {
        return Ok((q.numer().to_string(), true));
    }
    match calculate(&fraction(q), Some(f64::from(digits)))?.outcome {
        Outcome::Value(v) => Ok((v.decimal, v.decimal_exact)),
        Outcome::Comparison(_) => Err("The result could not be written as a decimal.".into()),
    }
}

fn number(q: &Q, digits: u32) -> Result<Number, String> {
    let (decimal, exact) = decimal(q, digits)?;
    Ok(Number { exact: if exact { decimal.clone() } else { fraction(q) }, decimal, rounded: !exact })
}

fn exact(q: &Q) -> Result<String, String> {
    Ok(number(q, DIGITS)?.exact)
}

fn exact_ratio(values: &[Q]) -> Result<String, String> {
    Ok(values.iter().map(exact).collect::<Result<Vec<_>, _>>()?.join(":"))
}

fn whole_ratio(values: &[BigInt]) -> String {
    values.iter().map(BigInt::to_string).collect::<Vec<_>>().join(":")
}

/// In a product or quotient, negative numbers and fractions need parentheses.
fn factor(q: &Q) -> Result<String, String> {
    let text = exact(q)?;
    Ok(if q.is_negative() || text.contains('/') { format!("({text})") } else { text })
}

// ---- one ratio ----

/// The smallest whole numbers in the same ratio. Common factors are removed, and all signs if
/// every sign is a minus.
fn simplify(values: &[Q], steps: &mut Vec<String>) -> Result<Vec<BigInt>, String> {
    let lcm = values.iter().fold(BigInt::one(), |l, q| l.lcm(q.denom()));
    let whole: Vec<BigInt> = values.iter().map(|q| q.numer() * (&lcm / q.denom())).collect();
    let mut gcd = whole.iter().fold(BigInt::zero(), |g, n| g.gcd(n));
    if gcd.is_zero() {
        return Err("All terms are 0, and a ratio of zeros has no value. At least one term must be another number.".into());
    }
    if !whole.iter().any(Signed::is_positive) {
        gcd = -gcd;
    }
    if !lcm.is_one() {
        steps.push(format!("Multiply each term by {lcm}: {} becomes {}", exact_ratio(values)?, whole_ratio(&whole)));
    }
    let small: Vec<BigInt> = whole.iter().map(|n| n / &gcd).collect();
    if !gcd.is_one() {
        steps.push(format!("Divide each term by {gcd}: {} becomes {}", whole_ratio(&whole), whole_ratio(&small)));
    }
    Ok(small)
}

fn single(terms: &[Term], mut notes: Vec<String>) -> Result<Solution, String> {
    if let Some(name) = terms.iter().find_map(|t| t.value().is_none().then(|| t.text())) {
        return Err(format!("There is an unknown ({name}) but no second ratio. Add “=” and a ratio to compare with, as in 3:4 = 9:{name}."));
    }
    let values: Vec<Q> = terms.iter().filter_map(|t| t.value().cloned()).collect();
    let mut steps = Vec::new();
    let small = simplify(&values, &mut steps)?;
    if steps.is_empty() {
        steps.push("The terms are whole numbers without a common factor, so the ratio is in lowest terms.".into());
    }
    let mixed_signs = small.iter().any(Signed::is_negative);
    if mixed_signs {
        notes.push("The terms have different signs, so there are no percentages of the total.".into());
    } else if values.iter().any(Signed::is_negative) {
        notes.push("All terms are negative or 0, so the minus signs cancel.".into());
    }
    let sum: BigInt = small.iter().sum();
    let mut infos = Vec::new();
    for (term, n) in terms.iter().zip(&small) {
        let percent = if mixed_signs { None } else { Some(number(&Q::new(n * 100, sum.clone()), PERCENT_DIGITS)?) };
        infos.push(TermInfo { entered: term.text().to_string(), simplified: n.to_string(), percent });
    }
    let (first, last) = (&small[0], &small[small.len() - 1]);
    if first.is_zero() {
        notes.push("The first term is 0, so there is no form 1:n.".into());
    }
    if last.is_zero() {
        notes.push("The last term is 0, so there is no form n:1.".into());
    }
    Ok(Solution {
        kind: "ratio",
        read_as: spaced(terms),
        simplified: whole_ratio(&small),
        unknowns: Vec::new(),
        solved: None,
        equal: None,
        right_simplified: None,
        terms: infos,
        one_to_n: relative_to(&small, first)?,
        n_to_one: relative_to(&small, last)?,
        split: None,
        scaled: None,
        steps,
        notes,
    })
}

/// The ratio with one term equal to 1.
fn relative_to(small: &[BigInt], one: &BigInt) -> Result<Option<Number>, String> {
    if one.is_zero() {
        return Ok(None);
    }
    let parts: Vec<Number> = small.iter().map(|n| number(&Q::new(n.clone(), one.clone()), DIGITS)).collect::<Result<_, _>>()?;
    let join = |f: fn(&Number) -> &str| parts.iter().map(f).collect::<Vec<_>>().join(":");
    Ok(Some(Number { exact: join(|n| &n.exact), decimal: join(|n| &n.decimal), rounded: parts.iter().any(|n| n.rounded) }))
}

fn spaced(terms: &[Term]) -> String {
    terms.iter().map(Term::text).collect::<Vec<_>>().join(" : ")
}

// ---- split and scale ----

fn split(values: &[Q], text: &str, decimals: Option<f64>, steps: &mut Vec<String>, notes: &mut Vec<String>) -> Result<Split, String> {
    let mut decimals = match decimals {
        None => None,
        Some(d) if d.fract() == 0.0 && (0.0..=f64::from(MAX_DECIMALS)).contains(&d) => Some(d as u32),
        Some(_) => return Err(format!("decimals must be a whole number from 0 to {MAX_DECIMALS}, such as 2 for cents.")),
    };
    let (amount, currency) = parse::amount("split", text, notes)?;
    if let (None, Some(sign)) = (decimals, currency) {
        let places = match sign {
            '¥' | '₩' | '¢' => 0,
            '₿' => 8,
            _ => 2,
        };
        decimals = Some(places);
        notes.push(format!("“{sign}” is money, so the shares are rounded to {}. Set decimals to change this.", fixed(&BigInt::one(), places)));
    }
    let small = simplify(values, &mut Vec::new())?;
    if small.iter().any(Signed::is_negative) {
        return Err("An amount cannot be split by a ratio with positive and negative terms. Use terms that are 0 or more.".into());
    }
    let parts: BigInt = small.iter().sum();
    let one = &amount / Q::from_integer(parts.clone());
    let sum: Vec<String> = small.iter().map(BigInt::to_string).collect();
    steps.push(format!("{} = {parts} parts, and one part is {} ÷ {parts} = {}", sum.join(" + "), exact(&amount)?, exact(&one)?));
    let mut shares: Vec<Number> = small.iter().map(|n| number(&(&one * Q::from_integer(n.clone())), DIGITS)).collect::<Result<_, _>>()?;
    for (n, share) in small.iter().zip(&shares) {
        steps.push(format!("{n} × {} = {}", factor(&one)?, share.exact));
    }
    let shown = exact(&amount)?;
    if let Some(places) = decimals {
        round_shares(&small, &parts, &amount, places, &mut shares, notes)?;
    } else if shares.iter().any(|s| s.rounded) {
        notes.push("Some shares have no exact decimal value. Set decimals, such as 2 for money, to get rounded shares that add up to the amount.".into());
    }
    Ok(Split { amount: shown, decimals, shares })
}

/// Largest remainder method: round every share down (toward 0), then give the units that are
/// left to the shares that lost most. For equal losses, the first terms get them.
fn round_shares(small: &[BigInt], parts: &BigInt, amount: &Q, places: u32, shares: &mut [Number], notes: &mut Vec<String>) -> Result<(), String> {
    let units = amount * Q::from_integer(BigInt::from(10).pow(places));
    if !units.is_integer() {
        return Err(format!(
            "The amount {} is not a whole number of units of {}, so shares with decimals set to {places} cannot add up to it. Round the amount or change decimals.",
            exact(amount)?,
            fixed(&BigInt::one(), places)
        ));
    }
    let units = units.to_integer();
    let sign = if units.is_negative() { "-" } else { "" };
    let mut rounded: Vec<(BigInt, BigInt)> = small.iter().map(|n| (units.abs() * n).div_rem(parts)).collect();
    let left = units.abs() - rounded.iter().map(|(whole, _)| whole).sum::<BigInt>();
    let mut order: Vec<usize> = (0..rounded.len()).collect();
    order.sort_by(|a, b| rounded[*b].1.cmp(&rounded[*a].1)); // stable: first terms first
    let left = left.to_usize().unwrap_or(0);
    for i in &order[..left] {
        rounded[*i].0 += 1;
    }
    let any = rounded.iter().any(|(_, rest)| !rest.is_zero());
    for (share, (whole, rest)) in shares.iter_mut().zip(&rounded) {
        let text = fixed(whole, places);
        share.decimal = if whole.is_zero() { text } else { format!("{sign}{text}") };
        share.rounded = !rest.is_zero();
    }
    if any {
        let mut up: Vec<usize> = order[..left].iter().map(|i| i + 1).collect();
        up.sort_unstable();
        let up: Vec<String> = up.iter().map(usize::to_string).collect();
        notes.push(format!(
            "Shares are rounded to {0} and still add up to {1}. They are rounded down, then term{2} {3} got {0} more: the largest remainders, first terms first if equal.",
            fixed(&BigInt::one(), places),
            exact(amount)?,
            if left == 1 { "" } else { "s" },
            up.join(", ")
        ));
    }
    Ok(())
}

/// 3334 units with 2 places is 33.34.
fn fixed(units: &BigInt, places: u32) -> String {
    let places = places as usize;
    let digits = format!("{:0>width$}", units.to_string(), width = places + 1);
    let (whole, part) = digits.split_at(digits.len() - places);
    if part.is_empty() { whole.to_string() } else { format!("{whole}.{part}") }
}

fn scale(values: &[Q], text: &str, term: Option<f64>, steps: &mut Vec<String>, notes: &mut Vec<String>) -> Result<Scaled, String> {
    let count = values.len();
    let term = term.unwrap_or(1.0);
    if term.fract() != 0.0 || !(1.0..=count as f64).contains(&term) {
        return Err(format!("scale_term must be a whole number from 1 to {count}, because the ratio has {count} terms."));
    }
    let term = term as usize;
    let (target, _) = parse::amount("scale_to", text, notes)?;
    let from = &values[term - 1];
    if from.is_zero() {
        return Err(format!("Term {term} is 0, and no factor changes that. Choose another scale_term."));
    }
    if target.is_zero() {
        return Err("scale_to is 0, which would make every term 0. Enter another value.".into());
    }
    let by = &target / from;
    let scaled: Vec<Q> = values.iter().map(|q| q * &by).collect();
    steps.push(format!("Term {term} goes from {} to {}, so multiply each term by {} ÷ {} = {}", exact(from)?, exact(&target)?, factor(&target)?, factor(from)?, exact(&by)?));
    Ok(Scaled {
        ratio: exact_ratio(&scaled)?,
        terms: scaled.iter().map(|q| number(q, DIGITS)).collect::<Result<_, _>>()?,
        total: number(&scaled.iter().sum(), DIGITS)?,
    })
}

// ---- two ratios ----

fn proportion(left: &[Term], right: &[Term], mut notes: Vec<String>) -> Result<Solution, String> {
    if left.len() != right.len() {
        return Err(format!("The left ratio has {} terms and the right one has {}. Both need the same number of terms.", left.len(), right.len()));
    }
    let names = unknown_names(left, right)?;
    let read_as = format!("{} = {}", spaced(left), spaced(right));
    let mut steps = Vec::new();
    if names.is_empty() {
        return compare(left, right, read_as, notes);
    }
    let joined = names.join(" and ");
    let none = |why: String| format!("No value of {joined} makes the ratios equal: {why}");

    // right = left × k in every position.
    let mut k: Option<(usize, Q)> = None;
    for (i, (l, r)) in left.iter().zip(right).enumerate() {
        let (Some(l), Some(r)) = (l.value(), r.value()) else { continue };
        if l.is_zero() && r.is_zero() {
            continue;
        }
        if l.is_zero() || r.is_zero() {
            return Err(none(format!("term {} is 0 in only one of them.", i + 1)));
        }
        let here = r / l;
        match &k {
            Some((first, k)) if *k != here => {
                return Err(none(format!("term {} is multiplied by {}, but term {} by {}.", first + 1, exact(k)?, i + 1, exact(&here)?)));
            }
            Some(_) => {}
            None => k = Some((i, here)),
        }
    }
    let same_place = left.iter().zip(right).any(|(l, r)| l.value().is_none() && r.value().is_none());
    let Some((known, k)) = k.filter(|_| !same_place) else {
        return Err(format!(
            "There is not enough information to find {joined}. One position must have a number that is not 0 in both ratios, and no position may be unknown in both, as in 3:4 = 9:x."
        ));
    };
    let mut full = [Vec::new(), Vec::new()];
    let mut unknowns = Vec::new();
    for (i, (l, r)) in left.iter().zip(right).enumerate() {
        let (a, b) = match (l.value(), r.value()) {
            (Some(l), Some(r)) => (l.clone(), r.clone()),
            (Some(l), None) => (l.clone(), l * &k),
            (None, Some(r)) => (r / &k, r.clone()),
            (None, None) => continue,
        };
        for (term, side, value) in [(l, "left", &a), (r, "right", &b)] {
            if let Term::Unknown(name) = term {
                unknowns.push(Unknown { name: name.clone(), side, term: i + 1, value: number(value, DIGITS)? });
            }
        }
        if left.len() == 2 && i != known {
            let other = [&left[known], &right[known]].map(Term::value);
            if let [Some(p), Some(q)] = other {
                // Terms p:v = q:w (or v:p = w:q) have the cross products p × w = v × q.
                let text = |t: &Term, v: &Q| if t.value().is_none() { Ok(t.text().to_string()) } else { factor(v) };
                steps.push(format!("Cross products: {} × {} = {} × {}", factor(p)?, text(r, &b)?, text(l, &a)?, factor(q)?));
                let (name, product, by, value) = if r.value().is_none() { (r.text(), &a * q, p, &b) } else { (l.text(), &b * p, q, &a) };
                steps.push(format!("{name} = {} ÷ {} = {}", factor(&product)?, factor(by)?, exact(value)?));
            }
        }
        full[0].push(a);
        full[1].push(b);
    }
    if left.len() > 2 {
        let (l, r) = (&full[0][known], &full[1][known]);
        steps.push(format!("Term {} goes from {} to {}, so left × {} = right", known + 1, exact(l)?, exact(r)?, factor(&k)?));
        for u in &unknowns {
            let (from, sign) = if u.side == "right" { (&full[0][u.term - 1], '×') } else { (&full[1][u.term - 1], '÷') };
            steps.push(format!("{} = {} {sign} {} = {}", u.name, factor(from)?, factor(&k)?, u.value.exact));
        }
    }
    let small = simplify(&full[0], &mut Vec::new())?;
    if unknowns.iter().any(|u| u.value.exact == "0") {
        notes.push("The unknown is 0, because the term it is compared with is 0.".into());
    }
    Ok(Solution {
        kind: "proportion",
        read_as,
        simplified: whole_ratio(&small),
        unknowns,
        solved: Some(format!("{} = {}", exact_ratio(&full[0])?, exact_ratio(&full[1])?)),
        equal: None,
        right_simplified: None,
        terms: Vec::new(),
        one_to_n: None,
        n_to_one: None,
        split: None,
        scaled: None,
        steps,
        notes,
    })
}

fn unknown_names(left: &[Term], right: &[Term]) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = Vec::new();
    for term in left.iter().chain(right) {
        let Term::Unknown(name) = term else { continue };
        if name == "?" {
            if !names.contains(name) {
                names.push(name.clone());
            }
            continue;
        }
        if names.iter().any(|n| n.to_lowercase() == name.to_lowercase()) {
            return Err(format!(
                "{name} is in two places. Each unknown needs its own letter, as in 1:2:3 = x:8:y. For a mean proportional such as 4:x = x:9, x is the square root of 4 × 9, which this tool does not calculate."
            ));
        }
        names.push(name.clone());
    }
    Ok(names)
}

fn compare(left: &[Term], right: &[Term], read_as: String, notes: Vec<String>) -> Result<Solution, String> {
    let known = |side: &[Term]| -> Vec<Q> { side.iter().filter_map(|t| t.value().cloned()).collect() };
    let (l, r) = (known(left), known(right));
    let (small_l, small_r) = (simplify(&l, &mut Vec::new())?, simplify(&r, &mut Vec::new())?);
    // Lowest terms are the same or differ by the sign of every term: -1:2 = 1:-2.
    let flipped: Vec<BigInt> = small_r.iter().map(|n| -n).collect();
    let equal = small_l == small_r || small_l == flipped;
    let mut steps = Vec::new();
    if let ([a, b], [c, d]) = (&l[..], &r[..]) {
        let (p, q) = (a * d, b * c);
        steps.push(format!(
            "Cross products: {} × {} = {} and {} × {} = {}, which are {}",
            factor(a)?, factor(d)?, exact(&p)?, factor(b)?, factor(c)?, exact(&q)?,
            if p == q { "equal" } else { "different" }
        ));
    } else {
        steps.push(format!("In lowest terms the ratios are {} and {}", whole_ratio(&small_l), whole_ratio(&small_r)));
    }
    Ok(Solution {
        kind: "comparison",
        read_as,
        simplified: whole_ratio(&small_l),
        unknowns: Vec::new(),
        solved: None,
        equal: Some(equal),
        right_simplified: Some(whole_ratio(&small_r)),
        terms: Vec::new(),
        one_to_n: None,
        n_to_one: None,
        split: None,
        scaled: None,
        steps,
        notes,
    })
}

#[cfg(test)]
mod tests;
