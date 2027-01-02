//! Several equal forms of an expression, of which the shortest is shown: with like terms
//! collected, multiplied out, over one denominator, and with trigonometric identities.
use crate::ast::{Ast, F};
use crate::ex::{add_all, broken, burn, fun, int, make, mul, mul_all, optional, pow, ratio, scale, spare, Ex, Node, Trouble, Q};
use num_integer::Integer;
use num_traits::{One, ToPrimitive, Zero};
use std::collections::{BTreeMap, BTreeSet};

/// More terms than this are not multiplied out.
const MAX_TERMS: usize = 400;
/// Work for one form.
const FUEL: u64 = 60_000;

fn terms(e: &Ex) -> Vec<Ex> {
    match e.node() {
        Node::Add(ts, k) => {
            let mut out: Vec<Ex> = ts.iter().map(|(q, t)| scale(q, t)).collect();
            if !k.is_zero() {
                out.push(Ex::num(k.clone()));
            }
            out
        }
        _ => vec![e.clone()],
    }
}

fn sum(parts: Vec<Ex>) -> Ex {
    add_all(parts.into_iter().map(|e| (Q::one(), e)).collect())
}

#[derive(Clone, Copy, PartialEq)]
enum Depth {
    /// From the outside in, so that a sum in a term can still cancel.
    Outside,
    Products,
    /// Also whole powers of sums.
    Powers,
}

/// Products of sums multiplied out.
fn expand(e: &Ex, depth: Depth) -> Ex {
    if !burn(1) {
        return Ex::zero();
    }
    match e.node() {
        Node::Add(ts, k) => {
            let mut parts: Vec<(Q, Ex)> = ts.iter().map(|(q, t)| (q.clone(), expand(t, depth))).collect();
            parts.push((k.clone(), Ex::one()));
            add_all(parts)
        }
        Node::Mul(..) | Node::Pow(..) => {
            let (c, _) = e.split();
            let mut plain = Vec::new();
            let mut sums: Vec<Vec<Ex>> = Vec::new();
            for f in e.factors() {
                let (b, x) = f.base_exponent();
                let times = x.as_num().filter(|q| q.is_integer() && q.is_positive()).and_then(|q| q.numer().to_usize());
                match (b.node(), times) {
                    (Node::Add(..), Some(1)) => sums.push(terms(&if depth == Depth::Outside { b } else { expand(&b, depth) })),
                    (Node::Add(ts, _), Some(n)) if depth == Depth::Powers && n <= 12 && (ts.len() as f64 + 1.0).powi(n as i32) < 1e5 => sums.extend(std::iter::repeat_n(terms(&b), n)),
                    // 2^(x+1) = 2*2^x
                    (Node::Num(_) | Node::E, _) => match x.node() {
                        Node::Add(ts, k) if !k.is_zero() && k.is_integer() => {
                            let rest = add_all(ts.clone());
                            plain.push(pow(&b, &Ex::num(k.clone())));
                            plain.push(pow(&b, &rest));
                        }
                        _ => plain.push(f),
                    },
                    _ => plain.push(f),
                }
            }
            plain.push(Ex::num(c));
            let start = mul_all(plain);
            if sums.is_empty() {
                return start;
            }
            let mut out = vec![start];
            for s in sums {
                if out.len() * s.len() > MAX_TERMS * 4 {
                    burn(usize::MAX >> 1);
                    return Ex::zero();
                }
                let mut next = Vec::with_capacity(out.len() * s.len());
                for a in &out {
                    for b in &s {
                        next.push(mul(a, b));
                    }
                }
                out = terms(&sum(next));
                if out.len() > MAX_TERMS || broken() {
                    burn(usize::MAX >> 1);
                    return Ex::zero();
                }
            }
            // A term can have another sum, that was inside the first.
            expand(&sum(out), depth)
        }
        _ => e.clone(),
    }
}

/// Uses A² + B² = 1 or A² - B² = 1 on the terms of a sum.
fn pythagoras(e: &Ex) -> Ex {
    let Node::Add(ts, k) = e.node() else { return e.clone() };
    let mut map: BTreeMap<Ex, Q> = ts.iter().map(|(q, t)| (t.clone(), q.clone())).collect();
    if !k.is_zero() {
        map.insert(Ex::one(), k.clone());
    }
    let mut changed = false;
    'again: while burn(map.len()) {
        for (t, c) in &map {
            for f in t.factors() {
                let (b, x) = f.base_exponent();
                let Node::Fun(g, u) = b.node() else { continue };
                if !x.as_num().is_some_and(|q| q.is_integer() && *q >= int(2)) {
                    continue;
                }
                let same = |f: F| pow(&fun(f, u), &Ex::int(2));
                let rest = mul(t, &pow(&b, &Ex::int(-2)));
                // The partner h with g² = sign*h² + 1 or g² = 1 - h²; and what c*g² + d gives if d = needed*c.
                let (partner, partner_sign, needed, gives) = match g {
                    F::Sin => (F::Cos, 1, -1, F::Cos),
                    F::Cos => (F::Sin, 1, -1, F::Sin),
                    F::Cosh => (F::Sinh, -1, -1, F::Sinh),
                    F::Sinh => (F::Cosh, -1, 1, F::Cosh),
                    F::Sec => (F::Tan, -1, -1, F::Tan),
                    F::Tan => (F::Sec, -1, 1, F::Sec),
                    F::Csc => (F::Cot, -1, -1, F::Cot),
                    F::Cot => (F::Csc, -1, 1, F::Csc),
                    F::Tanh => (F::Sech, 1, -1, F::Sech),
                    F::Sech => (F::Tanh, 1, -1, F::Tanh),
                    _ => continue,
                };
                let other = mul(&rest, &same(partner));
                let mut take = |map: &mut BTreeMap<Ex, Q>, parts: Vec<(Ex, Q)>| {
                    for (e, q) in parts {
                        let (n, e) = e.split();
                        let sum = map.entry(e).or_insert_with(Q::zero);
                        *sum += q * n;
                    }
                    map.retain(|_, q| !q.is_zero());
                    changed = true;
                };
                if let Some(d) = map.get(&other) {
                    // c*R*g² + d*R*h² with d = ±c is ±c*R.
                    if *d == c * int(partner_sign) {
                        // sinh² - cosh² = -1, but cosh² - sinh² = 1.
                        let one = if matches!(g, F::Sinh | F::Tan | F::Cot) { -c } else { c.clone() };
                        let (t, c, d) = (t.clone(), c.clone(), d.clone());
                        take(&mut map, vec![(t, -c), (other, -d), (rest, one)]);
                        continue 'again;
                    }
                    // 3*sin² + 2*cos² = sin² + 2
                    if matches!(g, F::Sin | F::Cos) && c.is_positive() == d.is_positive() && c.abs() > d.abs() {
                        let (t, d) = (t.clone(), d.clone());
                        take(&mut map, vec![(t, -d.clone()), (other, -d.clone()), (rest, d)]);
                        continue 'again;
                    }
                }
                if let Some(d) = map.get(&rest) {
                    if *d == c * int(needed) {
                        // 1 - sin² = cos², 1 + tan² = sec², sec² - 1 = tan²
                        let sign = if matches!(g, F::Sin | F::Cos | F::Tanh | F::Sech) { -c } else { c.clone() };
                        let (t, c, d) = (t.clone(), c.clone(), d.clone());
                        let new = mul(&rest, &same(gives));
                        take(&mut map, vec![(t, -c), (rest, -d), (new, sign)]);
                        continue 'again;
                    }
                }
            }
        }
        break;
    }
    if !changed {
        return e.clone();
    }
    add_all(map.into_iter().map(|(t, q)| (q, t)).collect())
}

/// The factors with their numeric powers. e^(2*x) is (e^x)^2, x^(n+1) is x^n * x.
fn powers(t: &Ex) -> BTreeMap<Ex, Q> {
    let mut out: BTreeMap<Ex, Q> = BTreeMap::new();
    let factors = t.factors();
    burn(factors.len());
    for f in factors {
        let (b, x) = f.base_exponent();
        let mut put = |key: Ex, q: Q| *out.entry(key).or_insert_with(Q::zero) += q;
        match x.node() {
            // sqrt(2) as a whole, or its power could leave the range from 0 to 1.
            Node::Num(_) if matches!(b.node(), Node::Num(_)) => put(f, Q::one()),
            Node::Num(q) => put(b, q.clone()),
            Node::Add(ts, k) if !k.is_zero() && !matches!(b.node(), Node::Num(_) | Node::E) => {
                put(b.clone(), k.clone());
                put(make(Node::Pow(b, add_all(ts.clone()))), Q::one());
            }
            Node::Mul(c, _) if c.is_integer() => {
                let (_, m) = x.split();
                put(make(Node::Pow(b, m)), c.clone());
            }
            _ => put(f, Q::one()),
        }
    }
    out
}

fn power_of(key: &Ex, q: &Q) -> Ex {
    pow(key, &Ex::num(q.clone()))
}

/// The common number of all terms, so that the rest has whole numbers without a common factor.
fn content(e: &Ex) -> Q {
    let Node::Add(ts, k) = e.node() else { return Q::one() };
    let numbers = || ts.iter().map(|(q, _)| q).chain((!k.is_zero()).then_some(k));
    let up = numbers().fold(num_bigint::BigInt::zero(), |g, q| g.gcd(&q.numer()));
    let down = numbers().fold(num_bigint::BigInt::one(), |l, q| l.lcm(&q.denom()));
    if up.is_zero() {
        return Q::one();
    }
    let minus = numbers().filter(|q| q.is_negative()).count() * 2 > numbers().count();
    let c = Q::new(up, down);
    if minus { -c } else { c }
}

/// A sum as one product: common factors in front, everything over one denominator, and the
/// denominator cancelled where it divides the rest.
fn factor(e: &Ex, out: Depth, depth: usize) -> Ex {
    if !burn(1) {
        return Ex::zero();
    }
    match e.node() {
        Node::Mul(c, fs) => {
            let mut parts = vec![Ex::num(c.clone())];
            parts.extend(fs.iter().map(|f| if matches!(f.node(), Node::Add(..)) { factor(f, out, depth) } else { f.clone() }));
            return cancel(&mul_all(parts));
        }
        Node::Add(..) => {}
        _ => return e.clone(),
    }
    let all: Vec<(Q, BTreeMap<Ex, Q>)> = terms(e).iter().map(|t| (t.split().0, powers(t))).collect();
    let keys: BTreeSet<Ex> = all.iter().flat_map(|(_, m)| m.keys().cloned()).collect();
    burn(3 * keys.len() * all.len());
    let mut front = Vec::new();
    let mut lowest: BTreeMap<Ex, Q> = BTreeMap::new();
    for k in keys {
        let low = all.iter().map(|(_, m)| m.get(&k).cloned().unwrap_or_else(Q::zero)).min().unwrap_or_else(Q::zero);
        if !low.is_zero() {
            front.push(power_of(&k, &low));
        }
        lowest.insert(k, low);
    }
    let rest = sum(all
        .into_iter()
        .map(|(c, m)| {
            let mut fs = vec![Ex::num(c)];
            fs.extend(lowest.iter().map(|(k, low)| power_of(k, &(m.get(k).cloned().unwrap_or_else(Q::zero) - low))));
            mul_all(fs)
        })
        .collect());
    let rest = pythagoras(&expand(&rest, out));
    if broken() {
        return Ex::zero();
    }
    if !matches!(rest.node(), Node::Add(..)) {
        front.push(rest);
        return mul_all(front);
    }
    let c = content(&rest);
    let rest = match rest.node() {
        Node::Add(ts, k) => {
            let mut parts: Vec<(Q, Ex)> = ts.iter().map(|(q, t)| (q / &c, t.clone())).collect();
            parts.push((k / &c, Ex::one()));
            add_all(parts)
        }
        _ => rest,
    };
    // Multiplying out may have left a common factor, such as x in x^2 + x.
    let again = depth > 0 && {
        let mut maps = terms(&rest).into_iter().map(|t| powers(&t));
        let first = maps.next().unwrap_or_default();
        let common: Vec<Ex> = maps.fold(first.into_keys().collect(), |keys, m| keys.into_iter().filter(|k| m.contains_key(k)).collect());
        !common.is_empty() || terms(&rest).iter().any(|t| powers(t).values().any(Q::is_negative))
    };
    front.push(if again { factor(&rest, out, depth - 1) } else { rest });
    front.push(Ex::num(c));
    cancel(&mul_all(front))
}

type Poly = BTreeMap<Vec<u32>, Q>;

/// As a polynomial in `atoms`, which grows; None for other powers.
fn poly(e: &Ex, atoms: &mut Vec<Ex>) -> Option<Poly> {
    let mut out = Poly::new();
    for t in terms(e) {
        if !burn(8) {
            return None;
        }
        let mut key = vec![0; atoms.len()];
        for (b, q) in powers(&t) {
            let n = q.is_integer().then(|| q.numer().to_u32()).flatten().filter(|n| *n < 1000)?;
            let i = atoms.iter().position(|a| *a == b).unwrap_or_else(|| {
                atoms.push(b.clone());
                atoms.len() - 1
            });
            if key.len() <= i {
                key.resize(i + 1, 0);
            }
            key[i] = n;
        }
        *out.entry(key).or_insert_with(Q::zero) += t.split().0;
    }
    let width = atoms.len();
    let mut same = Poly::new();
    for (mut key, q) in out {
        key.resize(width, 0);
        if !q.is_zero() {
            same.insert(key, q);
        }
    }
    Some(same)
}

fn from_poly(p: &Poly, atoms: &[Ex]) -> Ex {
    sum(p.iter()
        .map(|(key, q)| {
            let mut fs = vec![Ex::num(q.clone())];
            fs.extend(key.iter().zip(atoms).filter(|(n, _)| **n > 0).map(|(n, a)| pow(a, &Ex::int(i64::from(*n)))));
            mul_all(fs)
        })
        .collect())
}

/// Quotient and remainder; stops at the first term that does not divide if `exact`.
fn divide(a: &Poly, b: &Poly, exact: bool) -> Option<(Poly, Poly)> {
    let (lead, lc) = b.last_key_value()?;
    let (mut rest, mut quotient) = (a.clone(), Poly::new());
    while let Some((top, tc)) = rest.last_key_value() {
        if !burn(b.len() * 6) {
            return None;
        }
        if top.iter().zip(lead).any(|(t, l)| t < l) {
            return if exact { None } else { Some((quotient, rest)) };
        }
        let key: Vec<u32> = top.iter().zip(lead).map(|(t, l)| t - l).collect();
        let c = tc / lc;
        if c.bits() > 600 {
            return None;
        }
        for (k, q) in b {
            let at: Vec<u32> = k.iter().zip(&key).map(|(x, y)| x + y).collect();
            let v = rest.entry(at.clone()).or_insert_with(Q::zero);
            *v -= q * &c;
            if v.is_zero() {
                rest.remove(&at);
            }
        }
        quotient.insert(key, c);
    }
    Some((quotient, rest))
}

/// The greatest common divisor of two polynomials in one atom, with first coefficient 1.
fn gcd(a: &Poly, b: &Poly) -> Option<Poly> {
    let (mut a, mut b) = (a.clone(), b.clone());
    while !b.is_empty() {
        let (_, rest) = divide(&a, &b, false)?;
        a = b;
        b = rest;
    }
    let c = a.last_key_value()?.1.clone();
    a.values_mut().for_each(|q| *q /= &c);
    Some(a)
}

/// Cancels sums in the denominator against sums in the numerator.
fn cancel(e: &Ex) -> Ex {
    let (c, _) = e.split();
    let mut fs = e.factors();
    'again: while !broken() {
        for i in 0..fs.len() {
            let (up, n) = fs[i].base_exponent();
            if !matches!(up.node(), Node::Add(..)) || !n.as_num().is_some_and(|q| q.is_integer() && q.is_positive()) {
                continue;
            }
            for j in 0..fs.len() {
                let (down, m) = fs[j].base_exponent();
                let Some(m) = m.as_num().filter(|q| q.is_negative()).cloned() else { continue };
                if !matches!(down.node(), Node::Add(..)) || i == j {
                    continue;
                }
                let mut atoms = Vec::new();
                let (Some(a), Some(b)) = (poly(&up, &mut atoms), poly(&down, &mut atoms)) else { continue };
                // The second one can have added atoms.
                let a: Poly = a.into_iter().map(|(mut k, q)| {
                    k.resize(atoms.len(), 0);
                    (k, q)
                }).collect();
                if a.len() > MAX_TERMS || b.len() > 60 {
                    continue;
                }
                let less = |n: &Ex| Ex::num(n.as_num().cloned().unwrap_or_else(Q::one) - int(1));
                if let Some((quotient, _)) = divide(&a, &b, true) {
                    // up^n * down^m = quotient * up^(n-1) * down^(m+1)
                    fs[i] = pow(&up, &less(&n));
                    fs[j] = pow(&down, &Ex::num(m + int(1)));
                    fs.push(from_poly(&quotient, &atoms));
                    return scale(&c, &cancel(&mul_all(fs)));
                }
                if atoms.len() == 1 && m.is_integer() && a.keys().chain(b.keys()).all(|k| k[0] <= 24) {
                    let Some(g) = gcd(&a, &b).filter(|g| g.keys().any(|k| k[0] > 0)) else { continue };
                    let (Some((qa, _)), Some((qb, _))) = (divide(&a, &g, true), divide(&b, &g, true)) else { continue };
                    let g = from_poly(&g, &atoms);
                    fs[i] = pow(&up, &less(&n));
                    fs[j] = pow(&from_poly(&qb, &atoms), &Ex::num(m.clone()));
                    fs.push(from_poly(&qa, &atoms));
                    fs.push(pow(&g, &Ex::num(m + int(1))));
                    let all = mul_all(std::mem::take(&mut fs));
                    fs = all.factors();
                    fs.push(Ex::num(all.split().0));
                    continue 'again;
                }
            }
        }
        break;
    }
    fs.push(Ex::num(c));
    mul_all(fs)
}

/// 1/(1 + 1/x)^2 = x^2/(x + 1)^2: fractions inside a power.
fn flatten(e: &Ex) -> Ex {
    let has_fraction = |b: &Ex| terms(b).iter().any(|t| powers(t).values().any(Q::is_negative));
    let part = |f: &Ex| {
        let (b, x) = f.base_exponent();
        if matches!(b.node(), Node::Add(..)) && x.as_num().is_some_and(Q::is_integer) && !x.is_one() && has_fraction(&b) { pow(&factor(&flatten(&b), Depth::Products, 1), &x) } else { f.clone() }
    };
    let product = |t: &Ex| {
        let mut fs = vec![Ex::num(t.split().0)];
        fs.extend(t.factors().iter().map(&part));
        mul_all(fs)
    };
    match e.node() {
        Node::Add(ts, k) => {
            let mut parts: Vec<(Q, Ex)> = ts.iter().map(|(q, t)| (q.clone(), product(t))).collect();
            parts.push((k.clone(), Ex::one()));
            add_all(parts)
        }
        Node::Mul(..) | Node::Pow(..) => product(e),
        _ => e.clone(),
    }
}

/// 2/((x + 1)^2 + (x - 1)^2) = 1/(x^2 + 1): sums inside a power multiplied out.
fn plain_bases(e: &Ex) -> Ex {
    e.rebuild(&mut |x| {
        let (b, n) = x.base_exponent();
        if !matches!(b.node(), Node::Add(..)) || n.is_one() {
            return x;
        }
        let b = pythagoras(&expand(&b, Depth::Powers));
        let c = content(&b);
        if !n.as_num().is_some_and(Q::is_integer) || c.is_one() {
            return pow(&b, &n);
        }
        mul(&pow(&Ex::num(c.clone()), &n), &pow(&expand(&scale(&c.recip(), &b), Depth::Products), &n))
    })
}

/// Everything with sin, cos, sinh and cosh.
fn basic_functions(e: &Ex) -> Ex {
    e.rebuild(&mut |x| {
        let Node::Fun(f, u) = x.node() else { return x };
        let u = |f: F, n: i64| pow(&fun(f, u), &Ex::int(n));
        match f {
            F::Tan => mul(&u(F::Sin, 1), &u(F::Cos, -1)),
            F::Cot => mul(&u(F::Cos, 1), &u(F::Sin, -1)),
            F::Sec => u(F::Cos, -1),
            F::Csc => u(F::Sin, -1),
            F::Tanh => mul(&u(F::Sinh, 1), &u(F::Cosh, -1)),
            F::Coth => mul(&u(F::Cosh, 1), &u(F::Sinh, -1)),
            F::Sech => u(F::Cosh, -1),
            F::Csch => u(F::Sinh, -1),
            _ => x.clone(),
        }
    })
}

/// sin/cos = tan and 1/cos = sec, in every product.
fn short_functions(e: &Ex) -> Ex {
    e.rebuild(&mut |x| {
        if !matches!(x.node(), Node::Mul(..) | Node::Pow(..)) {
            return x;
        }
        let mut map = powers(&x);
        for group in [[F::Sin, F::Cos, F::Tan, F::Cot, F::Sec, F::Csc], [F::Sinh, F::Cosh, F::Tanh, F::Coth, F::Sech, F::Csch]] {
            let angles: BTreeSet<Ex> = map.keys().filter_map(|b| if let Node::Fun(f, u) = b.node() { group.contains(f).then(|| u.clone()) } else { None }).collect();
            for u in angles {
                let key = |f: F| make(Node::Fun(f, u.clone()));
                // tan(x)^(pi - 1) stays.
                if map.keys().any(|k| matches!(k.node(), Node::Pow(b, _) if group.iter().any(|f| *b == key(*f)))) {
                    continue;
                }
                let old: Vec<Q> = group.iter().map(|f| map.get(&key(*f)).filter(|q| q.is_integer()).cloned().unwrap_or_else(Q::zero)).collect();
                // As powers of sin and cos.
                let a = &old[0] + &old[2] - &old[3] - &old[5];
                let b = &old[1] - &old[2] + &old[3] - &old[4];
                let least = |a: &Q, b: &Q| if a.is_positive() && b.is_negative() { a.clone().min(-b) } else { Q::zero() };
                let (tan, cot) = (least(&a, &b), least(&b, &a));
                let (sin, cos) = (&a - &tan + &cot, &b + &tan - &cot);
                let zero = Q::zero();
                let new = [sin.clone().max(zero.clone()), cos.clone().max(zero.clone()), tan, cot, (-cos).max(zero.clone()), (-sin).max(zero)];
                for ((f, old), new) in group.iter().zip(old).zip(new) {
                    if old != new {
                        *map.entry(key(*f)).or_insert_with(Q::zero) += new - old;
                    }
                }
            }
        }
        let mut fs = vec![Ex::num(x.split().0)];
        fs.extend(map.iter().map(|(k, q)| power_of(k, q)));
        mul_all(fs)
    })
}

/// Readers expect 3*x^2 + 6*x and not 3*x*(x + 2), so a factor in front has to save more.
fn habit(e: &Ex) -> usize {
    let (c, _) = e.split();
    let fs = e.factors();
    let power = |f: &Ex| f.base_exponent().1.as_num().cloned();
    if fs.iter().any(|f| power(f).is_some_and(|q| q.is_negative())) || !fs.iter().any(|f| matches!(f.node(), Node::Add(..))) {
        return 0;
    }
    if fs.iter().any(|f| matches!(f.base_exponent().0.node(), Node::Var(_)) && power(f).is_some()) { 6 } else { 2 * usize::from(!c.abs().is_one()) }
}

/// How a result is written.
#[derive(Clone, Copy)]
pub struct Style<'a> {
    pub variable: &'a str,
    pub decimals: bool,
}

/// The shortest of the equal forms.
pub fn simplify(e: &Ex, style: Style) -> Ex {
    if spare() == 0 {
        return e.clone();
    }
    let score = |e: &Ex| {
        // Writing it down also takes time.
        let _ = optional(u64::MAX, || burn(6 * e.size()));
        present(e, style).score() + habit(e)
    };
    let mut best = (e.clone(), score(e));
    // 1/(x + 1) + 1/(x + 2): every term by itself.
    let mut terms = None;
    if let Node::Add(ts, k) = e.node() {
        if ts.iter().any(|(_, t)| matches!(t.node(), Node::Mul(_, fs) if fs.iter().any(|f| matches!(f.node(), Node::Add(..))))) {
            let mut parts: Vec<(Q, Ex)> = ts.iter().map(|(q, t)| (q.clone(), simplify(t, style))).collect();
            parts.push((k.clone(), Ex::one()));
            terms = optional(FUEL, || add_all(parts)).ok();
        }
    }
    let start = [Ok(e.clone()), terms.ok_or(Trouble::TooBig), optional(FUEL, || e.rebuild(&mut |x| pythagoras(&x))), optional(FUEL, || flatten(e)), optional(FUEL, || plain_bases(&flatten(e)))];
    let mut seen: Vec<Ex> = Vec::new();
    for from in start.into_iter().flatten() {
        if seen.contains(&from) {
            continue;
        }
        let mut forms = vec![from.clone()];
        forms.extend(optional(FUEL, || pythagoras(&from)));
        for powers in [Depth::Outside, Depth::Products, Depth::Powers] {
            if let Ok(x) = optional(FUEL, || expand(&from, powers)) {
                forms.extend(optional(FUEL, || pythagoras(&x)));
                forms.extend(optional(FUEL, || factor(&x, powers, 2)));
                forms.push(x);
            }
            forms.extend(optional(FUEL, || factor(&from, powers, 2)));
        }
        let trig = has_trig(&from);
        if trig {
            for powers in [Depth::Products, Depth::Powers] {
                if let Ok(x) = optional(FUEL, || expand(&basic_functions(&from), powers)) {
                    forms.extend(optional(FUEL, || factor(&x, powers, 2)));
                    forms.extend(optional(FUEL, || pythagoras(&x)));
                }
            }
        }
        for form in forms {
            if seen.contains(&form) {
                continue;
            }
            let short = if trig { optional(FUEL, || short_functions(&form)).ok() } else { None };
            for x in [Some(form), short].into_iter().flatten() {
                if seen.contains(&x) || (spare() == 0 && x.size() > e.size()) {
                    continue;
                }
                let score = score(&x);
                if score < best.1 {
                    best = (x.clone(), score);
                }
                seen.push(x);
            }
        }
    }
    best.0
}

fn has_trig(e: &Ex) -> bool {
    match e.node() {
        Node::Fun(f, _) => !matches!(f, F::Ln | F::Abs),
        Node::Pow(b, _) => has_trig(b),
        Node::Mul(_, fs) => fs.iter().any(has_trig),
        Node::Add(ts, _) => ts.iter().any(|(_, t)| has_trig(t)),
        _ => false,
    }
}

/// The highest power of the variable, not counting functions of it.
fn degree(t: &Ex, variable: &str) -> f64 {
    t.factors().iter().map(|f| f.base_exponent()).filter(|(b, _)| matches!(b.node(), Node::Var(v) if &**v == variable)).filter_map(|(_, x)| x.as_num().and_then(Q::to_f64)).fold(0.0, |a, b| a + b)
}

fn total_degree(t: &Ex) -> f64 {
    t.factors().iter().map(|f| f.base_exponent()).filter(|(b, _)| matches!(b.node(), Node::Var(_))).filter_map(|(_, x)| x.as_num().and_then(Q::to_f64)).fold(0.0, |a, b| a + b)
}

/// In the order and with the fractions, roots and minus signs a reader expects.
pub fn present(e: &Ex, style: Style) -> Ast {
    match e.node() {
        Node::Num(q) => number(q, style),
        Node::Pi => Ast::Pi,
        Node::E => Ast::E,
        Node::Var(v) => Ast::Var(v.clone()),
        Node::Fun(f, u) => Ast::Call(*f, Box::new(present(u, style))),
        Node::Pow(..) | Node::Mul(..) => product(e, style),
        Node::Add(ts, k) => {
            let mut parts: Vec<(f64, f64, String, bool, Ast)> = ts
                .iter()
                .map(|(q, t)| {
                    let shown = present(&scale(&q.abs(), t), style);
                    (degree(t, style.variable), total_degree(t), shown.text(), q.is_negative(), shown)
                })
                .collect();
            if !k.is_zero() {
                parts.push((0.0, f64::MIN, String::new(), k.is_negative(), number(&k.abs(), style)));
            }
            parts.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.total_cmp(&a.1)).then(a.3.cmp(&b.3)).then_with(|| a.2.cmp(&b.2)));
            // 1 - x^2 instead of -x^2 + 1
            if parts.len() == 2 && parts[0].3 && !parts[1].3 {
                parts.swap(0, 1);
            }
            Ast::Sum(parts.into_iter().map(|p| (p.3, p.4)).collect())
        }
    }
}

fn number(q: &Q, style: Style) -> Ast {
    if q.is_negative() {
        return Ast::Neg(Box::new(number(&-q, style)));
    }
    if style.decimals && crate::ast::decimal(q).is_some() || q.is_integer() {
        return Ast::Num(q.clone(), style.decimals);
    }
    Ast::Prod(vec![(false, Ast::Num(Q::from_integer(q.numer()), false)), (true, Ast::Num(Q::from_integer(q.denom()), false))])
}

/// Numbers, letters, powers, functions, sums, and at last ln(2) and the like.
fn rank(b: &Ex, x: &Ex) -> u8 {
    match b.node() {
        Node::Num(_) if x.is_constant() => 0,
        Node::Pi | Node::E if x.is_constant() => 1,
        Node::Var(_) if x.as_num().is_some() => 2,
        Node::Fun(..) if b.is_constant() => 7,
        Node::Add(..) => 6,
        Node::Fun(F::Abs, _) => 4,
        Node::Fun(..) => 5,
        _ => 3,
    }
}

fn product(e: &Ex, style: Style) -> Ast {
    let c = e.split().0;
    let mut up: Vec<(u8, String, Ast)> = Vec::new();
    let mut down: Vec<(u8, String, Ast)> = Vec::new();
    // sqrt(2)*sqrt(3) is written as sqrt(6).
    let mut roots: BTreeMap<Q, Q> = BTreeMap::new();
    for f in e.factors() {
        let (b, x) = f.base_exponent();
        if let (Node::Num(n), Node::Num(q)) = (b.node(), x.node()) {
            *roots.entry(q.clone()).or_insert_with(Q::one) *= n;
            continue;
        }
        let under = x.as_num().is_some_and(Q::is_negative);
        let size = if under { x.as_num().map(|q| Ex::num(-q)).unwrap_or_else(Ex::one) } else { x.clone() };
        let shown = raised(&b, &size, style);
        (if under { &mut down } else { &mut up }).push((rank(&b, &x), shown.text(), shown));
    }
    for (q, n) in roots {
        up.push((0, String::new(), raised(&Ex::num(n), &Ex::num(q), style)));
    }
    for side in [&mut up, &mut down] {
        side.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    }
    let size = c.abs();
    let whole = style.decimals && crate::ast::decimal(&size).is_some();
    let (n, d) = if whole { (size, Q::one()) } else { (Q::from_integer(size.numer()), Q::from_integer(size.denom())) };
    if !n.is_one() || up.is_empty() {
        up.insert(0, (0, String::new(), Ast::Num(n, style.decimals)));
    }
    if !d.is_one() {
        down.insert(0, (0, String::new(), Ast::Num(d, style.decimals)));
    }
    let mut parts: Vec<(bool, Ast)> = up.into_iter().map(|p| (false, p.2)).collect();
    match down.len() {
        0 => {}
        1 => parts.extend(down.into_iter().map(|p| (true, p.2))),
        _ => parts.push((true, Ast::Prod(down.into_iter().map(|p| (false, p.2)).collect()))),
    }
    let out = if parts.len() == 1 { parts.remove(0).1 } else { Ast::Prod(parts) };
    if c.is_negative() { Ast::Neg(Box::new(out)) } else { out }
}

fn raised(b: &Ex, x: &Ex, style: Style) -> Ast {
    if x.is_one() {
        return present(b, style);
    }
    if x.as_num().is_some_and(|q| *q == ratio(1, 2)) {
        return Ast::Call(F::Sqrt, Box::new(present(b, style)));
    }
    Ast::Pow(Box::new(present(b, style)), Box::new(present(x, style)))
}
