//! Balance a chemical equation: the coefficients are the null space of the
//! element matrix, with charge as one more row, solved in exact arithmetic.
mod parse;
mod solve;
#[cfg(test)]
mod tests;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
pub use parse::MAX_ATOMS;
use parse::{Equation, Substance, Term};

pub const MAX_CHARS: usize = 2000;
pub const MAX_SUBSTANCES: usize = 30;
/// Largest whole number that JSON readers keep exact.
pub const MAX_COEFFICIENT: u64 = 9_007_199_254_740_991;
/// Substances with an unclear charge; every combination is tried.
const MAX_UNCLEAR: usize = 3;
/// Longest equation for which missing substances are looked for.
const MAX_SUGGEST: usize = 12;
const MAX_LISTED: usize = 6;

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub formula: String,
    pub pretty: String,
    pub coefficient: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Balanced {
    /// `2MnO4^- + ...`, which can be pasted back in.
    pub equation: String,
    /// The same with subscripts, superscripts and a real arrow.
    pub pretty: String,
    pub reactants: Vec<Item>,
    pub products: Vec<Item>,
    /// Atoms of each element, the same on both sides.
    pub atoms: Vec<(&'static str, f64)>,
    /// Total charge of each side, if there are ions.
    pub charge: Option<i64>,
    pub already_balanced: bool,
    pub notes: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Medium {
    AsWritten,
    Acidic,
    Basic,
}

/// Why one reading of the equation has no answer.
enum Failure {
    /// No coefficients balance it.
    Never(String),
    /// It balances, but not in one way only, or the numbers are too large.
    Other(String),
}
use Failure::{Never, Other};

pub fn balance(text: &str, medium: &str) -> Result<Balanced, String> {
    if text.trim().is_empty() {
        return Err("Enter an equation, for example Fe + O2 -> Fe2O3.".into());
    }
    if text.len() > MAX_CHARS && text.chars().count() > MAX_CHARS {
        return Err(format!("The equation is longer than {MAX_CHARS} characters. Enter one equation at a time."));
    }
    let medium = match medium.trim() {
        "" | "as-written" => Medium::AsWritten,
        "acidic" => Medium::Acidic,
        "basic" => Medium::Basic,
        _ => return Err("medium must be as-written, acidic or basic.".into()),
    };
    let equation = parse::equation(text)?;
    let terms: Vec<&Term> = equation.left.iter().chain(&equation.right).collect();
    if terms.len() > MAX_SUBSTANCES {
        return Err(format!("The equation has {} substances; the limit is {MAX_SUBSTANCES}.", terms.len()));
    }
    let unclear: Vec<usize> = (0..terms.len()).filter(|i| terms[*i].readings.len() > 1).collect();
    let explain = || {
        let each: Vec<String> = unclear
            .iter()
            .take(MAX_LISTED)
            .map(|i| {
                let r = &terms[*i].readings;
                format!("The charge in \"{}\" is unclear: write {} or {}.", terms[*i].text, r[0].plain, r[1].plain)
            })
            .collect();
        each.join(" ")
    };
    if unclear.len() > MAX_UNCLEAR {
        return Err(explain());
    }

    let mut answers = Vec::new();
    for choice in 0..1usize << unclear.len() {
        if answers.iter().filter(|(a, _)| !matches!(a, Err(Never(_)))).count() > 1 {
            break; // two readings balance: unclear
        }
        let substances: Vec<&Substance> = (0..terms.len())
            .map(|i| {
                let bit = unclear.iter().position(|u| *u == i).map_or(0, |k| choice >> k & 1);
                &terms[i].readings[bit]
            })
            .collect();
        answers.push((attempt(&equation, &substances, medium), substances));
    }
    if unclear.is_empty() {
        return match answers.remove(0).0 {
            Ok(b) => Ok(b),
            Err(Other(e)) => Err(e),
            Err(Never(e)) => {
                let hint = equation.hint.as_ref().filter(|_| terms.iter().any(|t| t.readings[0].charge != 0) || e.contains("charge"));
                Err(hint.map_or(e.clone(), |h| format!("{h} Otherwise: {e}")))
            }
        };
    }
    // An unclear charge is settled only if exactly one reading balances.
    answers.retain(|(a, _)| !matches!(a, Err(Never(_))));
    match answers.pop() {
        Some((Ok(mut b), substances)) if answers.is_empty() => {
            for i in unclear {
                b.notes.push(format!(
                    "\"{}\" was read as {}, because the equation does not balance with the other reading.",
                    terms[i].text, substances[i].pretty
                ));
            }
            Ok(b)
        }
        _ => Err(explain()),
    }
}

/// The columns of the element matrix: products count as negative.
struct Problem<'a> {
    substances: Vec<&'a Substance>,
    /// 1 for the left side, -1 for the right.
    signs: Vec<i8>,
    /// The first `given` are from the user; the rest may go on either side.
    given: usize,
    reversible: bool,
}

impl<'a> Problem<'a> {
    fn elements(&self) -> Vec<&'static str> {
        let mut found = Vec::new();
        for s in &self.substances {
            for e in s.atoms.keys().filter(|e| !found.contains(*e)).collect::<Vec<_>>() {
                found.push(*e);
            }
        }
        found
    }

    fn columns(&self) -> Vec<Vec<BigRational>> {
        let elements = self.elements();
        let whole = |n: i64| BigRational::from_integer(n.into());
        self.substances
            .iter()
            .zip(&self.signs)
            .map(|(s, sign)| {
                let mut c: Vec<_> = elements
                    .iter()
                    .map(|e| s.atoms.get(e).map_or_else(BigRational::zero, |n| n * whole(*sign as i64)))
                    .collect();
                c.push(whole(s.charge * *sign as i64));
                c
            })
            .collect()
    }

    fn with(&self, extra: &'a [Substance]) -> Problem<'a> {
        let mut p = Problem { substances: self.substances.clone(), signs: self.signs.clone(), ..*self };
        p.substances.extend(extra.iter().filter(|e| !self.substances.iter().any(|s| same(s, e))));
        p.signs.resize(p.substances.len(), 1);
        p
    }

    /// Substances with their coefficients, on the side where each is positive.
    fn sides(&self, x: &[BigInt]) -> [Vec<(&'a Substance, BigInt)>; 2] {
        let on = |side: i8| {
            (0..x.len())
                .filter(|j| !x[*j].is_zero() && (self.signs[*j] == side) == x[*j].is_positive())
                .map(|j| (self.substances[j], x[j].abs()))
                .collect()
        };
        [on(1), on(-1)]
    }

    fn write(&self, x: &[BigInt], pretty: bool) -> String {
        let [left, right] = self.sides(x).map(|side| {
            let terms: Vec<String> = side
                .iter()
                .map(|(s, n)| {
                    let n = if n.is_one() { String::new() } else { n.to_string() };
                    format!("{n}{}", if pretty { &s.pretty } else { &s.plain })
                })
                .collect();
            terms.join(" + ")
        });
        let arrow = match (pretty, self.reversible) {
            (true, true) => "⇌",
            (true, false) => "→",
            (false, true) => "<=>",
            (false, false) => "->",
        };
        format!("{left} {arrow} {right}")
    }

    /// The only solution, turned so that most given substances are positive.
    fn single(&self, basis: &[Vec<BigInt>]) -> Option<Vec<BigInt>> {
        let [x] = basis else { return None };
        let given = &x[..self.given];
        let negative = given.iter().filter(|v| v.is_negative()).count();
        let positive = given.iter().filter(|v| v.is_positive()).count();
        let flip = negative > positive || (negative == positive && given.iter().find(|v| !v.is_zero()).is_some_and(|v| v.is_negative()));
        Some(if flip { x.iter().map(|v| -v).collect() } else { x.clone() })
    }
}

fn helper(plain: &str, pretty: &str, atoms: &[(&'static str, i64)], charge: i64) -> Substance {
    Substance {
        plain: plain.into(),
        pretty: pretty.into(),
        atoms: atoms.iter().map(|(e, n)| (*e, BigRational::from_integer((*n).into()))).collect(),
        charge,
    }
}

/// H2O(l) is the same as H2O, whatever its state.
fn same(a: &Substance, b: &Substance) -> bool {
    a.atoms == b.atoms && a.charge == b.charge
}

fn names<S: AsRef<str>>(list: &[S]) -> String {
    match list {
        [] => String::new(),
        [one] => one.as_ref().into(),
        [most @ .., last] => {
            let most: Vec<&str> = most.iter().map(|s| s.as_ref()).collect();
            format!("{} and {}", most.join(", "), last.as_ref())
        }
    }
}

fn attempt(equation: &Equation, substances: &[&Substance], medium: Medium) -> Result<Balanced, Failure> {
    let water = helper("H2O", "H₂O", &[("H", 2), ("O", 1)], 0);
    let proton = helper("H^+", "H⁺", &[("H", 1)], 1);
    let hydroxide = helper("OH^-", "OH⁻", &[("O", 1), ("H", 1)], -1);
    let electron = helper("e^-", "e⁻", &[], -1);
    let oxygen = helper("O2", "O₂", &[("O", 2)], 0);

    let given = Problem {
        substances: substances.to_vec(),
        signs: (0..substances.len()).map(|i| if i < equation.left.len() { 1 } else { -1 }).collect(),
        given: substances.len(),
        reversible: equation.reversible,
    };
    let present = |h: &Substance| substances.iter().any(|s| same(s, h));
    let hydronium = helper("H3O^+", "", &[("H", 3), ("O", 1)], 1);
    let (extra, wrong): (Vec<Substance>, Vec<&Substance>) = match medium {
        Medium::AsWritten => (vec![], vec![]),
        Medium::Acidic if present(&hydronium) => (vec![water.clone()], vec![&hydroxide]),
        Medium::Acidic => (vec![water.clone(), proton.clone()], vec![&hydroxide]),
        Medium::Basic => (vec![water.clone(), hydroxide.clone()], vec![&proton, &hydronium]),
    };
    if let Some(w) = wrong.iter().find(|w| present(w)) {
        let (is, other) = if medium == Medium::Acidic { ("acidic", "basic") } else { ("basic", "acidic") };
        return Err(Other(format!("The equation contains {}, which does not fit an {is} solution. Set medium to {other} or as-written, or remove it.", w.plain).replace("an basic", "a basic")));
    }
    let extra: Vec<Substance> = extra.into_iter().filter(|e| !present(e)).collect();
    let problem = given.with(&extra);
    let basis = solve::null_space(&problem.columns());

    let entered: Vec<BigRational> = equation
        .left
        .iter()
        .chain(&equation.right)
        .map(|t| t.coefficient.clone().unwrap_or_else(BigRational::one))
        .collect();
    let columns = given.columns();
    let already_balanced = (0..columns[0].len())
        .all(|i| columns.iter().zip(&entered).map(|(c, n)| &c[i] * n).sum::<BigRational>().is_zero());

    let shared: Vec<&str> = (0..equation.left.len())
        .filter(|i| substances[equation.left.len()..].iter().any(|s| s.plain == substances[*i].plain))
        .map(|i| substances[i].plain.as_str())
        .collect();
    let cancels = || Other(format!("{} on both sides of the arrow, so any amount would balance. Remove from both sides what does not change.", if shared.len() == 1 { format!("{} is", shared[0]) } else { format!("{} are", names(&shared)) }));
    if let Some(x) = problem.single(&basis) {
        let user = &x[..problem.given];
        if user.iter().all(|v| v.is_positive()) {
            let mut b = finish(&problem, &x, already_balanced)?;
            let added: Vec<&str> =
                problem.substances.iter().zip(&x).skip(problem.given).filter(|(_, v)| !v.is_zero()).map(|(s, _)| s.pretty.as_str()).collect();
            if !added.is_empty() {
                b.notes.push(format!("Added {} for {} solution.", names(&added), if medium == Medium::Acidic { "acidic" } else { "basic" }));
            }
            let typed = equation.left.iter().chain(&equation.right).any(|t| t.coefficient.is_some());
            if typed && !already_balanced {
                b.notes.push("The coefficients you entered do not balance the equation. They were replaced.".into());
            } else if typed && entered.iter().zip(&x).any(|(e, v)| *e != BigRational::from_integer(v.clone())) {
                b.notes.push("The coefficients you entered balance the equation. They were changed to the smallest whole numbers.".into());
            }
            return Ok(b);
        }
        if !shared.is_empty() {
            return Err(cancels());
        }
        let pick = |test: fn(&BigInt) -> bool| -> Vec<&str> {
            user.iter().zip(substances).filter(|(v, _)| test(v)).map(|(_, s)| s.plain.as_str()).collect()
        };
        let (unused, moved) = (pick(BigInt::is_zero), pick(BigInt::is_negative));
        let mut fix = Vec::new();
        if !unused.is_empty() {
            fix.push(format!("{} removed", names(&unused)));
        }
        if !moved.is_empty() {
            fix.push(format!("{} moved to the other side of the arrow", names(&moved)));
        }
        return Err(Never(format!("This equation cannot be balanced as written. It balances only with {}: {}.", fix.join(" and "), problem.write(&x, false))));
    }
    if basis.is_empty() {
        return Err(Never(impossible(&problem, medium, &[electron, oxygen, water, proton, hydroxide])));
    }

    // More than one independent solution.
    if already_balanced {
        let mut b = finish(&given, &solve::smallest_integers(&entered), true)?;
        b.notes.push("The equation is balanced as entered, but other proportions balance it too.".into());
        return Ok(b);
    }
    if !shared.is_empty() {
        return Err(cancels());
    }
    if let Some(twice) = (1..substances.len()).find(|i| substances[..*i].iter().any(|s| s.plain == substances[*i].plain)) {
        return Err(Other(format!("{} is listed twice. Write each substance once.", substances[twice].plain)));
    }
    // Added substances can go on either side: one column for each.
    let mut split = problem.with(&[]);
    for j in problem.given..problem.substances.len() {
        split.substances.push(problem.substances[j]);
        split.signs.push(-1);
    }
    let reactions = solve::simplest_solutions(&split.columns()).map(|all| {
        all.into_iter().filter(|x| x[..split.given].iter().any(|v| !v.is_zero())).collect::<Vec<_>>()
    });
    let Some(reactions) = reactions else {
        return Err(Other("This equation can be balanced in many different proportions, because it combines several independent reactions. Enter those reactions one at a time.".into()));
    };
    if reactions.is_empty() {
        return Err(Never("This equation cannot be balanced as written: no positive coefficients work. Check that every substance is on the correct side of the arrow.".into()));
    }
    let mut list: Vec<String> = reactions.iter().take(MAX_LISTED).map(|x| split.write(x, false)).collect();
    if reactions.len() > MAX_LISTED {
        list.push(format!("and {} more", reactions.len() - MAX_LISTED));
    }
    let list = list.join("; ");
    let unused: Vec<&str> =
        (0..split.given).filter(|j| reactions.iter().all(|x| x[*j].is_zero())).map(|j| substances[j].plain.as_str()).collect();
    if !unused.is_empty() {
        return Err(Never(format!("This equation cannot be balanced as written: {} cannot take part. Without that, these balance: {list}.", names(&unused))));
    }
    Err(Other(format!("This equation has no single answer: it combines independent reactions, and any mixture of them balances. The simplest ones are: {list}. Enter the one you want, or enter all coefficients of your mixture to have them checked.")))
}

/// Explain why there is no solution, and look for one missing substance or pair.
fn impossible(problem: &Problem, medium: Medium, helpers: &[Substance; 5]) -> String {
    let mut parts = Vec::new();
    let on = |e: &str, sign: i8| {
        problem.substances.iter().zip(&problem.signs).enumerate().any(|(j, (s, g))| (j >= problem.given || *g == sign) && s.atoms.contains_key(e))
    };
    for (here, there) in [(1, "left"), (-1, "right")] {
        let only: Vec<&str> = problem.elements().into_iter().filter(|e| on(e, here) && !on(e, -here)).collect();
        if !only.is_empty() {
            parts.push(format!("{} {} only on the {there} side.", names(&only), if only.len() == 1 { "is" } else { "are" }));
        }
    }
    if parts.is_empty() {
        let ions = problem.substances.iter().any(|s| s.charge != 0);
        parts.push(format!("No coefficients make all atoms{} equal on both sides.", if ions { " and the charge" } else { "" }));
    }
    let [electron, oxygen, water, proton, hydroxide] = helpers;
    let try_with = |extra: &[&Substance]| -> Option<String> {
        if problem.given > MAX_SUGGEST {
            return None; // each try is a full solve
        }
        let extra: Vec<Substance> = extra.iter().map(|s| (*s).clone()).collect();
        let p = problem.with(&extra);
        let x = p.single(&solve::null_space(&p.columns()))?;
        x[..p.given].iter().all(|v| v.is_positive()).then(|| p.write(&x, false))
    };
    let suggestion = if let Some(e) = try_with(&[electron]) {
        format!("It balances as a half-reaction if you add e^-: {e}.")
    } else if medium != Medium::AsWritten {
        "Check the formulas, and add any missing substance.".into()
    } else if let Some(e) = try_with(&[water]) {
        format!("It balances if you add H2O: {e}.")
    } else if let Some(e) = try_with(&[oxygen]) {
        format!("It balances if you add O2: {e}.")
    } else if let Some(e) = try_with(&[water, proton]) {
        let basic = try_with(&[water, hydroxide]).map_or(String::new(), |b| format!(" In basic solution: {b} (set medium to basic)."));
        format!("In acidic solution it balances as {e} (set medium to acidic).{basic}")
    } else if let Some(e) = try_with(&[water, proton, electron]) {
        format!("In acidic solution it balances as a half-reaction: {e}.")
    } else {
        "Check the formulas, and add any missing substance.".into()
    };
    format!("This equation cannot be balanced as written. {} {suggestion}", parts.join(" "))
}

fn finish(problem: &Problem, x: &[BigInt], already_balanced: bool) -> Result<Balanced, Failure> {
    let too_large = || Other(format!("The smallest whole-number coefficients are larger than {MAX_COEFFICIENT}. Check the subscripts."));
    let limit = |n: f64| if n <= MAX_COEFFICIENT as f64 { Ok(n) } else { Err(too_large()) };
    let [left, right] = problem.sides(x);
    let mut atoms = Vec::new();
    for e in problem.elements() {
        let total: BigRational =
            left.iter().filter_map(|(s, n)| Some(s.atoms.get(e)? * BigRational::from_integer(n.clone()))).sum();
        if !total.is_zero() {
            atoms.push((e, limit(total.to_f64().unwrap_or(f64::MAX))?));
        }
    }
    let charge: BigInt = left.iter().map(|(s, n)| n * s.charge).sum();
    let charge = charge.to_i64().filter(|c| c.unsigned_abs() <= MAX_COEFFICIENT).ok_or_else(too_large)?;
    let items = |side: &[(&Substance, BigInt)]| {
        side.iter()
            .map(|(s, n)| {
                let coefficient = n.to_u64().filter(|n| *n <= MAX_COEFFICIENT).ok_or_else(too_large)?;
                Ok(Item { formula: s.plain.clone(), pretty: s.pretty.clone(), coefficient })
            })
            .collect::<Result<Vec<_>, Failure>>()
    };
    Ok(Balanced {
        equation: problem.write(x, false),
        pretty: problem.write(x, true),
        reactants: items(&left)?,
        products: items(&right)?,
        atoms,
        charge: problem.substances.iter().any(|s| s.charge != 0).then_some(charge),
        already_balanced,
        notes: Vec::new(),
    })
}

/// Plain-text result for the page.
pub fn report(b: &Balanced) -> String {
    let mut out = format!("{}\n", b.pretty);
    for (title, items) in [("Reactants", &b.reactants), ("Products", &b.products)] {
        out += &format!("\n{title}\n");
        for i in items {
            out += &format!("  {} {}\n", i.coefficient, i.pretty);
        }
    }
    out += "\nCheck: the same on both sides\n";
    for (e, n) in &b.atoms {
        out += &format!("  {e}: {n}\n");
    }
    if let Some(c) = b.charge {
        out += &format!("  charge: {}{c}\n", if c > 0 { "+" } else { "" });
    }
    if b.already_balanced && b.notes.is_empty() {
        out += "\nThe equation was already balanced as entered.\n";
    }
    for n in &b.notes {
        out += &format!("\n{n}\n");
    }
    out.trim_end().into()
}
