//! The sequences: their names, numbering and rules, and a generator of exact terms.
use crate::number::{gcd, Number};
use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Zero};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Fibonacci,
    Arithmetic,
    Geometric,
    Primes,
    Triangular,
    Squares,
    Cubes,
    Factorials,
    Lucas,
    Tribonacci,
    Pell,
    Catalan,
    Pentagonal,
    Hexagonal,
}
use Kind::*;

pub const KINDS: [(&str, Kind); 14] = [
    ("fibonacci", Fibonacci),
    ("arithmetic", Arithmetic),
    ("geometric", Geometric),
    ("primes", Primes),
    ("triangular", Triangular),
    ("squares", Squares),
    ("cubes", Cubes),
    ("factorials", Factorials),
    ("lucas", Lucas),
    ("tribonacci", Tribonacci),
    ("pell", Pell),
    ("catalan", Catalan),
    ("pentagonal", Pentagonal),
    ("hexagonal", Hexagonal),
];

impl Kind {
    /// Also accepts "Prime numbers" or "square". Only the names that are plurals have a singular.
    pub fn parse(text: &str) -> Result<Kind, String> {
        let lower = text.trim().to_lowercase();
        let word = lower.strip_suffix(" numbers").or_else(|| lower.strip_suffix(" sequence")).unwrap_or(&lower);
        let singular = |name: &str, kind: Kind| match kind {
            Primes | Squares | Cubes | Factorials => name.strip_suffix('s') == Some(word),
            _ => false,
        };
        KINDS.iter().find(|(name, k)| *name == word || singular(name, *k)).map(|(_, k)| *k).ok_or_else(|| {
            let names: Vec<&str> = KINDS.iter().map(|(name, _)| *name).collect();
            format!(
                "type must be one of: {}. For even numbers use arithmetic with first_term 2 and difference 2; \
                 for powers of 2 use geometric with first_term 1 and ratio 2.",
                names.join(", ")
            )
        })
    }

    pub fn name(self) -> &'static str {
        KINDS.iter().find(|(_, k)| *k == self).map_or("", |(name, _)| name)
    }

    /// The number of the first term that is listed when nothing else is asked for.
    pub fn default_index(self) -> usize {
        match self {
            Fibonacci | Lucas | Tribonacci | Pell | Catalan | Factorials => 0,
            _ => 1,
        }
    }

    /// The smallest number a term can have.
    pub fn lowest_index(self) -> usize {
        usize::from(matches!(self, Arithmetic | Geometric | Primes))
    }

    /// From this number on no term is smaller than the one before; true for the named sequences.
    pub fn rises_from(self) -> usize {
        usize::from(self == Lucas)
    }

    pub fn label(self, n: usize) -> String {
        match self {
            Arithmetic | Geometric => format!("a({n})"),
            Primes => format!("p({n})"),
            Squares => format!("{n}^2"),
            Cubes => format!("{n}^3"),
            Factorials => format!("{n}!"),
            Fibonacci => format!("F({n})"),
            Lucas => format!("L({n})"),
            Catalan => format!("C({n})"),
            Hexagonal => format!("H({n})"),
            Triangular | Tribonacci => format!("T({n})"),
            Pell | Pentagonal => format!("P({n})"),
        }
    }

    /// The rule, with the entry in the On-Line Encyclopedia of Integer Sequences.
    pub fn formula(self) -> &'static str {
        match self {
            Arithmetic | Geometric => "",
            Fibonacci => "F(n) = F(n-1) + F(n-2), with F(0) = 0 and F(1) = 1 (OEIS A000045)",
            Primes => "p(n) = the n-th prime number, with p(1) = 2 (OEIS A000040)",
            Triangular => "T(n) = n × (n + 1) / 2 (OEIS A000217)",
            Squares => "n^2 = n × n (OEIS A000290)",
            Cubes => "n^3 = n × n × n (OEIS A000578)",
            Factorials => "n! = 1 × 2 × ... × n, with 0! = 1 (OEIS A000142)",
            Lucas => "L(n) = L(n-1) + L(n-2), with L(0) = 2 and L(1) = 1 (OEIS A000032)",
            Tribonacci => "T(n) = T(n-1) + T(n-2) + T(n-3), with T(0) = 0, T(1) = 0 and T(2) = 1 (OEIS A000073)",
            Pell => "P(n) = 2 × P(n-1) + P(n-2), with P(0) = 0 and P(1) = 1 (OEIS A000129)",
            Catalan => "C(n) = (2n)! / (n! × (n + 1)!) (OEIS A000108)",
            Pentagonal => "P(n) = n × (3n - 1) / 2 (OEIS A000326)",
            Hexagonal => "H(n) = n × (2n - 1) (OEIS A000384)",
        }
    }

    /// Lists differ about where these start, so the result says which start was used.
    pub fn start_note(self) -> Option<&'static str> {
        Some(match self {
            Arithmetic | Geometric | Primes => return None,
            Fibonacci => "Starts at F(0) = 0. For 1, 1, 2, 3 set start_index to 1.",
            Lucas => "Starts at L(0) = 2. For 1, 3, 4, 7 set start_index to 1.",
            Tribonacci => "Starts at T(0) = 0 with 0, 0, 1. For 0, 1, 1, 2 set start_index to 1; for 1, 1, 2, 4 set it to 2.",
            Pell => "Starts at P(0) = 0. For 1, 2, 5, 12 set start_index to 1.",
            Catalan => "Starts at C(0) = 1 with 1, 1, 2. For 1, 2, 5, 14 set start_index to 1.",
            Factorials => "Starts at 0! = 1 with 1, 1, 2. For 1, 2, 6, 24 set start_index to 1.",
            Triangular | Squares | Cubes | Pentagonal | Hexagonal => {
                "Starts at n = 1. To include 0 as the first term set start_index to 0."
            }
        })
    }
}

/// Counts in u32, not usize: wasm is 32-bit, so a square that does not fit there also does not
/// fit in the tests, which run on 64-bit.
fn primes(count: usize) -> Vec<u32> {
    // p(n) < n (ln n + ln ln n) for n >= 6.
    let n = count.max(6) as f64;
    let end = (n * (n.ln() + n.ln().ln())) as u32 + 1;
    let mut composite = vec![false; end as usize + 1];
    let mut found = Vec::new();
    for i in 2..=end {
        if !composite[i as usize] {
            found.push(i);
            // A square above u32::MAX is above `end` too, so there is nothing to mark.
            if let Some(square) = i.checked_mul(i) {
                (square..=end).step_by(i as usize).for_each(|m| composite[m as usize] = true);
            }
        }
    }
    found.truncate(count);
    found
}

/// Gives the terms in order, starting at any index.
#[derive(Clone)]
pub struct Terms {
    kind: Kind,
    index: usize,
    /// The next terms of a recurrence, or the current term of a product.
    state: Vec<BigInt>,
    primes: Vec<u32>,
    first: Number,
    step: Number,
    current: Number,
}

impl Terms {
    /// `last` is the largest index that will be asked for.
    pub fn new(kind: Kind, start: usize, last: usize, first: Number, step: Number) -> Self {
        let state = match kind {
            Fibonacci | Pell => vec![0, 1],
            Lucas => vec![2, 1],
            Tribonacci => vec![0, 0, 1],
            Catalan | Factorials => vec![1],
            _ => vec![],
        };
        let mut terms = Terms {
            kind,
            // These are counted up from their first term; the others are calculated directly.
            index: if state.is_empty() && kind != Geometric { start } else { kind.lowest_index() },
            state: state.into_iter().map(BigInt::from).collect(),
            primes: if kind == Primes { primes(last) } else { vec![] },
            current: first.clone(),
            first,
            step,
        };
        while terms.index < start && !terms.current().too_long() {
            terms.advance();
        }
        terms
    }

    pub fn index(&self) -> usize {
        self.index
    }

    /// The term at `index()`, not yet in lowest terms for an arithmetic sequence of fractions.
    pub fn current(&self) -> Number {
        let n = self.index as u64;
        Number::whole(match self.kind {
            Geometric => return self.current.clone(),
            Arithmetic => {
                let (a, d, k) = (&self.first, &self.step, n - 1);
                if a.is_fraction() || d.is_fraction() {
                    return Number::fraction(&a.num * &d.den + &d.num * &a.den * k, &a.den * &d.den);
                }
                let scale = a.scale.max(d.scale);
                return Number { num: a.units(scale) + d.units(scale) * k, den: BigInt::one(), scale };
            }
            Primes => BigInt::from(self.primes[self.index - 1]),
            Triangular => BigInt::from(n * (n + 1) / 2),
            Squares => BigInt::from(n * n),
            Cubes => BigInt::from(n * n * n),
            Pentagonal => BigInt::from((3 * n * n - n) / 2),
            Hexagonal => BigInt::from(2 * n * n - n),
            _ => self.state[0].clone(),
        })
    }

    /// Whether term number `index`, and so every term before it, is not past the limit. Only for
    /// terms that keep rising or falling, which is what up_to needs.
    pub fn stays_within(mut self, index: usize, is_past: impl Fn(&Number) -> bool) -> bool {
        match self.kind {
            Arithmetic => self.index = index,
            Geometric => return !is_past(&self.first.times_power(&self.step, index - 1)),
            _ => {
                while self.index < index && !is_past(&self.current()) {
                    self.advance();
                }
            }
        }
        !is_past(&self.current())
    }

    pub fn advance(&mut self) {
        self.index += 1;
        let n = self.index as u64;
        match self.kind {
            Fibonacci | Lucas | Tribonacci | Pell => {
                let next = match self.kind {
                    Pell => &self.state[1] * 2u8 + &self.state[0],
                    _ => self.state.iter().sum(),
                };
                self.state.remove(0);
                self.state.push(next);
            }
            Factorials => self.state[0] *= n,
            // C(n) = C(n-1) × 2(2n - 1) / (n + 1), always a whole number.
            Catalan => self.state[0] = &self.state[0] * (2 * (2 * n - 1)) / (n + 1),
            Geometric => {
                // Common factors are removed before multiplying, while one side is still short.
                let (c, r) = (&mut self.current, &self.step);
                if c.is_fraction() || r.is_fraction() {
                    let across = gcd(&c.num, &r.den);
                    let down = gcd(&c.den, &r.num);
                    c.num = (&c.num / &across) * (&r.num / &down);
                    c.den = (&c.den / down) * (&r.den / across);
                } else {
                    c.num *= &r.num;
                }
                c.scale += r.scale;
            }
            _ => {}
        }
    }
}

/// The exact sum of consecutive terms.
#[derive(Default)]
pub struct Sum {
    units: BigInt,
    scale: usize,
}

impl Sum {
    /// Whole numbers and decimals only.
    pub fn add(&mut self, term: &Number) {
        if term.scale > self.scale {
            self.units *= crate::number::pow10(term.scale - self.scale);
            self.scale = term.scale;
        }
        self.units += term.units(self.scale);
    }

    pub fn total(self) -> Number {
        Number { num: self.units, den: BigInt::one(), scale: self.scale }
    }
}

/// The sum of `count` terms of a sequence of fractions, from its first and last term.
pub fn fraction_sum(kind: Kind, first: &Number, last: &Number, step: &Number, count: usize) -> Number {
    let (a, b, r) = (first, last, step);
    if kind == Arithmetic {
        return Number::fraction((&a.num * &b.den + &b.num * &a.den) * count, &a.den * &b.den * 2u8);
    }
    let excess = &r.num - &r.den;
    if excess.is_zero() {
        return Number::fraction(&a.num * count, a.den.clone());
    }
    // (last × ratio - first) / (ratio - 1), over the common denominator of both terms.
    let common = a.den.lcm(&b.den);
    let over = &b.num * (&common / &b.den) * &r.num - &a.num * (&common / &a.den) * &r.den;
    Number::fraction(over, common * excess)
}
