//! The two-phase simplex method on whole numbers, without any rounding.
//!
//! Every entry of the tableau is a whole number over one common denominator, the last
//! pivot (Edmonds' integer pivoting), so all divisions are exact.
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// Most work for one problem, as counted by `Tableau::count`.
pub const MAX_WORK: u64 = 100_000_000;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Relation {
    Le,
    Ge,
    Eq,
}

/// coefficients * x, relation, right-hand side
pub struct Row {
    pub coefficients: Vec<Q>,
    pub relation: Relation,
    pub rhs: Q,
}

pub enum Outcome {
    /// Rows that cannot all hold together, given that the listed variables are >= 0.
    Infeasible { rows: Vec<usize>, nonnegative: Vec<usize> },
    /// From the point, each step in the direction stays allowed and improves the objective.
    Unbounded { point: Vec<Q>, direction: Vec<Q> },
    Optimal {
        point: Vec<Q>,
        /// Another point with the same objective value, if there is one.
        other: Option<Vec<Q>>,
        /// Left out if more rows than needed meet in the point: they may not be unique.
        prices: Option<Prices>,
    },
}

/// Changes of the largest objective value.
pub struct Prices {
    /// Per unit added to the right-hand side of a row.
    pub rows: Vec<Q>,
    /// Per unit by which the lower limit 0 of a variable is raised.
    pub limits: Vec<Q>,
}

#[derive(Clone, Copy, PartialEq)]
enum Basic {
    /// A temporary variable that must become zero.
    Artificial,
    Column(usize),
    /// A variable without limits. Its row only gives its value.
    Free(usize),
    /// The row follows from the others.
    Redundant,
}

enum Step {
    Done,
    /// This column can grow without limit.
    Unlimited(usize),
}

struct Tableau {
    /// One row per constraint, then the objective rows. Columns: the variables, one
    /// extra column per constraint, the right-hand side.
    rows: Vec<Vec<BigInt>>,
    denominator: BigInt,
    basis: Vec<Basic>,
    /// Columns that may enter: no free variables and no extra columns of equations.
    allowed: Vec<bool>,
    variables: usize,
    work: u64,
}

/// Whole numbers without a common divisor, and the factor that gives them.
pub fn whole(row: &[Q]) -> (Vec<BigInt>, Q) {
    let lcm = row.iter().fold(BigInt::one(), |l, q| l.lcm(q.denom()));
    let mut out: Vec<BigInt> = row.iter().map(|q| q.numer() * (&lcm / q.denom())).collect();
    let gcd = out.iter().fold(BigInt::zero(), |g, v| g.gcd(v));
    if gcd.is_zero() {
        return (out, Q::one());
    }
    out.iter_mut().for_each(|v| *v /= &gcd);
    (out, Q::new(lcm, gcd))
}

/// Maximize objective * x under the rows, with x >= 0 where `nonnegative` says so.
pub fn maximize(objective: &[Q], rows: &[Row], nonnegative: &[bool]) -> Result<Outcome, String> {
    let (m, n) = (rows.len(), objective.len());
    let rhs = n + m;
    let mut scales = vec![];
    let mut table = vec![];
    for (i, row) in rows.iter().enumerate() {
        let all: Vec<Q> = row.coefficients.iter().chain([&row.rhs]).cloned().collect();
        let (mut line, scale) = whole(&all);
        let last = line.pop().unwrap_or_default();
        let sign = if row.relation == Relation::Ge { -1 } else { 1 };
        line.extend((0..m).map(|k| BigInt::from(if k == i { sign } else { 0 })));
        line.push(last);
        scales.push(scale);
        table.push(line);
    }
    let (costs, cost_scale) = whole(objective);
    table.push(costs.into_iter().map(|c| -c).chain((0..=m).map(|_| BigInt::zero())).collect());
    let cost = m;
    let allowed = nonnegative.iter().copied().chain(rows.iter().map(|r| r.relation != Relation::Eq)).collect();
    let mut t = Tableau { rows: table, denominator: BigInt::one(), basis: vec![Basic::Artificial; m], allowed, variables: n, work: 0 };

    // Free variables go into the basis for good. One without a row of its own can
    // move along a line on which all constraints stay the same.
    let mut loose = vec![];
    for j in (0..n).filter(|&j| !nonnegative[j]) {
        match (0..m).find(|&i| t.basis[i] == Basic::Artificial && !t.rows[i][j].is_zero()) {
            Some(i) => {
                t.pivot(i, j)?;
                t.basis[i] = Basic::Free(j);
            }
            None => loose.push(j),
        }
    }

    // Phase 1: make the right-hand sides positive, start with the slack where that
    // works, and bring the sum of the artificial variables to zero.
    let mut sum = vec![BigInt::zero(); rhs + 1];
    for i in 0..m {
        if t.basis[i] != Basic::Artificial {
            continue;
        }
        let slack = n + i;
        let flip = t.rows[i][rhs].is_negative() || (t.rows[i][rhs].is_zero() && t.rows[i][slack].is_negative());
        if flip {
            t.negate(i);
        }
        if t.allowed[slack] && t.rows[i][slack].is_positive() {
            t.basis[i] = Basic::Column(slack);
        } else {
            sum.iter_mut().zip(&t.rows[i]).for_each(|(s, v)| *s -= v);
        }
    }
    if t.basis.contains(&Basic::Artificial) {
        t.rows.push(sum);
        let phase1 = m + 1;
        // The sum cannot fall below zero, so this always ends at an optimum.
        t.optimize(phase1, m)?;
        let last = &t.rows[phase1];
        if !last[rhs].is_zero() {
            return Ok(Outcome::Infeasible {
                rows: (0..m).filter(|i| !last[n + i].is_zero()).collect(),
                nonnegative: (0..n).filter(|&j| !last[j].is_zero()).collect(),
            });
        }
        t.rows.pop();
        for i in (0..m).filter(|&i| t.basis[i] == Basic::Artificial).collect::<Vec<_>>() {
            match (0..rhs).find(|&j| t.allowed[j] && !t.rows[i][j].is_zero()) {
                Some(j) => {
                    t.pivot(i, j)?;
                    t.basis[i] = Basic::Column(j);
                }
                None => t.basis[i] = Basic::Redundant,
            }
        }
    }

    // Phase 2
    if let Some(&j) = loose.iter().find(|&&j| !t.rows[cost][j].is_zero()) {
        let mut direction = t.direction(j);
        if t.rows[cost][j].is_positive() {
            direction.iter_mut().for_each(|v| *v = -&*v);
        }
        return Ok(Outcome::Unbounded { point: t.point(), direction });
    }
    if let Step::Unlimited(j) = t.optimize(cost, m)? {
        return Ok(Outcome::Unbounded { point: t.point(), direction: t.direction(j) });
    }
    let point = t.point();
    let degenerate = (0..m).any(|i| match t.basis[i] {
        Basic::Free(_) => false,
        Basic::Redundant | Basic::Artificial => true,
        Basic::Column(_) => t.rows[i][rhs].is_zero(),
    });
    let prices = (!degenerate).then(|| {
        let per_unit = |v: &BigInt| Q::new(v.clone(), t.denominator.clone()) / &cost_scale;
        let row = |i: usize| {
            let price = per_unit(&t.rows[cost][n + i]) * &scales[i];
            if rows[i].relation == Relation::Ge { -price } else { price }
        };
        Prices { rows: (0..m).map(row).collect(), limits: (0..n).map(|j| -per_unit(&t.rows[cost][j])).collect() }
    });
    let other = match loose.first() {
        Some(&j) => Some(t.direction(j)),
        None => t.sideways(cost, m)?,
    };
    let other = other.map(|d| point.iter().zip(d).map(|(a, b)| a + b).collect());
    Ok(Outcome::Optimal { point, other, prices })
}

impl Tableau {
    fn rhs(&self) -> usize {
        self.allowed.len()
    }

    fn negate(&mut self, i: usize) {
        self.rows[i].iter_mut().for_each(|v| *v = -&*v);
    }

    /// Before each pass over the tableau. The time grows with the square of the
    /// length of the numbers.
    fn count(&mut self, bits: u64) -> Result<(), String> {
        let entries = (self.rows.len() * (self.rhs() + 1)) as u64;
        self.work += entries * (30 + bits / 8 + bits * bits / 2_500);
        if self.work > MAX_WORK {
            return Err("This problem takes too long to solve exactly. Use fewer variables or constraints, numbers with fewer digits, or units that bring the numbers closer to 1.".into());
        }
        Ok(())
    }

    /// Make column c the unit column of row r.
    fn pivot(&mut self, r: usize, c: usize) -> Result<(), String> {
        self.count(self.rows[r][c].bits().max(self.denominator.bits()))?;
        if self.rows[r][c].is_negative() {
            self.negate(r);
        }
        let pivot_row = self.rows[r].clone();
        let pivot = &pivot_row[c];
        for (_, row) in self.rows.iter_mut().enumerate().filter(|(i, _)| *i != r) {
            let factor = row[c].clone();
            for (v, p) in row.iter_mut().zip(&pivot_row) {
                if factor.is_zero() || p.is_zero() {
                    if !v.is_zero() {
                        *v = &*v * pivot / &self.denominator;
                    }
                } else {
                    *v = (&*v * pivot - &factor * p) / &self.denominator;
                }
            }
        }
        self.denominator = pivot.clone();
        Ok(())
    }

    /// The row that limits column c: the smallest ratio of right-hand side and entry,
    /// and on a tie the smallest basic variable, artificial ones first.
    fn limit(&self, c: usize, m: usize) -> Option<usize> {
        let rhs = self.rhs();
        let order = |i: usize| match self.basis[i] {
            Basic::Column(j) => j + 1,
            _ => 0,
        };
        let mut best: Option<usize> = None;
        for i in (0..m).filter(|&i| matches!(self.basis[i], Basic::Artificial | Basic::Column(_)) && self.rows[i][c].is_positive()) {
            let better = best.map_or(true, |b| {
                let (new, old) = (&self.rows[i][rhs] * &self.rows[b][c], &self.rows[b][rhs] * &self.rows[i][c]);
                new < old || (new == old && order(i) < order(b))
            });
            if better {
                best = Some(i);
            }
        }
        best
    }

    /// Simplex steps until the objective in row `cost` is as large as possible. Takes
    /// the column with the largest gain. If no column gains anything, the point is
    /// degenerate, and Bland's rule (the first column) prevents a cycle.
    fn optimize(&mut self, cost: usize, m: usize) -> Result<Step, String> {
        let rhs = self.rhs();
        loop {
            self.count(self.denominator.bits())?;
            let mut first = None;
            let mut best: Option<(usize, usize, BigInt, BigInt)> = None;
            for c in (0..rhs).filter(|&c| self.allowed[c] && self.rows[cost][c].is_negative()) {
                let Some(r) = self.limit(c, m) else { return Ok(Step::Unlimited(c)) };
                first = first.or(Some((r, c)));
                let gain = self.rows[cost][c].abs() * &self.rows[r][rhs];
                let per = self.rows[r][c].clone();
                if !gain.is_zero() && best.as_ref().map_or(true, |(_, _, g, p)| &gain * p > g * &per) {
                    best = Some((r, c, gain, per));
                }
            }
            let Some((r, c)) = best.map(|(r, c, ..)| (r, c)).or(first) else { return Ok(Step::Done) };
            self.pivot(r, c)?;
            self.basis[r] = Basic::Column(c);
        }
    }

    /// At an optimum: a move to another optimum, if there is one. Columns with a cost
    /// must stay zero. The others can grow together if and only if their largest sum
    /// is above zero, which is found with Bland's rule from here.
    fn sideways(&mut self, cost: usize, m: usize) -> Result<Option<Vec<Q>>, String> {
        let rhs = self.rhs();
        for c in 0..rhs {
            self.allowed[c] &= self.rows[cost][c].is_zero();
        }
        let sum = (0..=rhs).map(|c| if c < rhs && self.allowed[c] && !self.basis.contains(&Basic::Column(c)) { -&self.denominator } else { BigInt::zero() });
        let sum = sum.collect();
        self.rows.push(sum);
        let last = self.rows.len() - 1;
        loop {
            self.count(self.denominator.bits())?;
            let mut first = None;
            for c in (0..rhs).filter(|&c| self.allowed[c] && self.rows[last][c].is_negative()) {
                let step = match self.limit(c, m) {
                    None => Q::one(),
                    Some(r) => {
                        first = first.or(Some((r, c)));
                        Q::new(self.rows[r][rhs].clone(), self.rows[r][c].clone())
                    }
                };
                if !step.is_zero() {
                    return Ok(Some(self.direction(c).iter().map(|v| v * &step).collect()));
                }
            }
            let Some((r, c)) = first else { return Ok(None) };
            self.pivot(r, c)?;
            self.basis[r] = Basic::Column(c);
        }
    }

    /// The values of the variables.
    fn point(&self) -> Vec<Q> {
        self.read(|row| Q::new(row[self.rhs()].clone(), self.denominator.clone()))
    }

    /// How the variables change if column c grows by 1.
    fn direction(&self, c: usize) -> Vec<Q> {
        let mut out = self.read(|row| -Q::new(row[c].clone(), self.denominator.clone()));
        if let Some(v) = out.get_mut(c) {
            *v = Q::one();
        }
        out
    }

    fn read(&self, value: impl Fn(&[BigInt]) -> Q) -> Vec<Q> {
        let mut out = vec![Q::zero(); self.variables];
        for (b, row) in self.basis.iter().zip(&self.rows) {
            if let Basic::Free(j) | Basic::Column(j) = b {
                if let Some(v) = out.get_mut(*j) {
                    *v = value(row);
                }
            }
        }
        out
    }
}
