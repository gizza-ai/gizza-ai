//! Exact algebra. Every expression is built with `add_all`, `mul_all`, `pow` and `fun`, which
//! collect like terms and cancel, so equal simple expressions get equal trees.
//!
//! Everything is real: x^(1/3) is the real cube root, also of a negative number, and
//! sqrt(x^2) is |x|.
use crate::ast::F;
use num_bigint::BigInt;
pub use crate::q::Q;
use num_traits::{One, ToPrimitive, Zero};
use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

/// Numbers in an expression have at most this many bits.
const MAX_BITS: u64 = 2_000;
/// An expression has at most this many parts.
const MAX_SIZE: u32 = 60_000;

pub fn int(n: i64) -> Q {
    Q::Small(n, 1)
}

/// In lowest terms.
pub fn ratio(p: i64, q: i64) -> Q {
    Q::Small(p, q)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Trouble {
    /// Too many steps, too many parts or a number that is too long.
    TooBig,
    /// A division by zero or an even root of a negative number.
    Undefined,
}

thread_local! {
    static FUEL: Cell<u64> = const { Cell::new(0) };
    static TROUBLE: Cell<Option<Trouble>> = const { Cell::new(None) };
    /// What is left for looking for shorter forms, in the whole calculation.
    static SPARE: Cell<u64> = const { Cell::new(0) };
}

/// Sets the limit for all `optional` work together, so that the time has a limit too.
pub fn set_spare(fuel: u64) {
    SPARE.set(fuel);
}

pub fn spare() -> u64 {
    SPARE.get()
}

/// Like `attempt`, for work that only makes the result shorter.
pub fn optional<T>(fuel: u64, f: impl FnOnce() -> T) -> Result<T, Trouble> {
    let limit = fuel.min(SPARE.get());
    let mut left = 0;
    let out = attempt(limit, || {
        let out = f();
        left = FUEL.get();
        out
    });
    SPARE.set(SPARE.get() - (limit - left.min(limit)));
    out
}

/// A short hash function: the standard one takes a large part of the time in an interpreter.
struct Mix(u64);

impl Hasher for Mix {
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }

    fn write(&mut self, bytes: &[u8]) {
        for b in bytes.chunks(8) {
            self.write_u64(b.iter().fold(0, |v, b| v << 8 | u64::from(*b)));
        }
    }

    fn write_u8(&mut self, v: u8) {
        self.write_u64(u64::from(v));
    }

    fn write_u32(&mut self, v: u32) {
        self.write_u64(u64::from(v));
    }

    fn write_u64(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(23) ^ v).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.0 ^= self.0 >> 32;
    }

    fn write_usize(&mut self, v: usize) {
        self.write_u64(v as u64);
    }
}

/// Runs `f` with a limit on the work. Inside, a failed step gives 0 and the rest runs on
/// quickly, so the code there needs no error handling.
pub fn attempt<T>(fuel: u64, f: impl FnOnce() -> T) -> Result<T, Trouble> {
    let outer = (FUEL.get(), TROUBLE.get());
    FUEL.set(fuel);
    TROUBLE.set(None);
    let out = f();
    let trouble = TROUBLE.get();
    FUEL.set(outer.0);
    TROUBLE.set(outer.1);
    match trouble {
        Some(t) => Err(t),
        None => Ok(out),
    }
}

fn fail(t: Trouble) -> Ex {
    if TROUBLE.get().is_none() {
        TROUBLE.set(Some(t));
    }
    Ex::zero()
}

/// True if the current attempt has already failed.
pub fn broken() -> bool {
    TROUBLE.get().is_some()
}

pub fn burn(n: usize) -> bool {
    let left = FUEL.get();
    if left < n as u64 {
        fail(Trouble::TooBig);
        return false;
    }
    FUEL.set(left - n as u64);
    !broken()
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Node {
    Num(Q),
    Pi,
    E,
    Var(Rc<str>),
    Fun(F, Ex),
    Pow(Ex, Ex),
    /// A number times sorted factors, none of which is a number or a product.
    Mul(Q, Vec<Ex>),
    /// Sorted terms, each with its number, and the constant.
    Add(Vec<(Q, Ex)>, Q),
}

#[derive(Debug)]
struct Inner {
    hash: u64,
    size: u32,
    node: Node,
}

#[derive(Clone, Debug)]
pub struct Ex(Rc<Inner>);

impl PartialEq for Ex {
    fn eq(&self, other: &Ex) -> bool {
        Rc::ptr_eq(&self.0, &other.0) || (self.0.hash == other.0.hash && self.0.node == other.0.node)
    }
}

impl Eq for Ex {}

impl PartialOrd for Ex {
    fn partial_cmp(&self, other: &Ex) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Not an order for readers, only a fast one that is always the same.
impl Ord for Ex {
    fn cmp(&self, other: &Ex) -> Ordering {
        if Rc::ptr_eq(&self.0, &other.0) {
            return Ordering::Equal;
        }
        self.0.hash.cmp(&other.0.hash).then_with(|| self.0.node.cmp(&other.0.node))
    }
}

fn hash_q(h: &mut Mix, q: &Q) {
    match q {
        Q::Small(p, q) => {
            h.write_u64(p.unsigned_abs() << 1 | u64::from(*p < 0));
            h.write_u64(q.unsigned_abs());
        }
        Q::Big(r) => r.hash(h),
    }
}

pub fn make(node: Node) -> Ex {
    let mut h = Mix(0);
    let mut size: u32 = 1;
    let mut part = |h: &mut Mix, e: &Ex| {
        h.write_u64(e.0.hash);
        size = size.saturating_add(e.0.size);
    };
    match &node {
        Node::Num(q) => {
            h.write_u8(0);
            hash_q(&mut h, q);
        }
        Node::Pi => h.write_u8(1),
        Node::E => h.write_u8(2),
        Node::Var(v) => {
            h.write_u8(3);
            v.hash(&mut h);
        }
        Node::Fun(f, u) => {
            h.write_u8(4);
            f.hash(&mut h);
            part(&mut h, u);
        }
        Node::Pow(b, e) => {
            h.write_u8(5);
            part(&mut h, b);
            part(&mut h, e);
        }
        Node::Mul(q, fs) => {
            h.write_u8(6);
            hash_q(&mut h, q);
            fs.iter().for_each(|f| part(&mut h, f));
        }
        Node::Add(ts, k) => {
            h.write_u8(7);
            hash_q(&mut h, k);
            for (q, t) in ts {
                hash_q(&mut h, q);
                part(&mut h, t);
            }
        }
    }
    if size > MAX_SIZE {
        return fail(Trouble::TooBig);
    }
    Ex(Rc::new(Inner { hash: h.finish(), size, node }))
}

impl Ex {
    pub fn node(&self) -> &Node {
        &self.0.node
    }

    pub fn size(&self) -> usize {
        self.0.size as usize
    }

    pub fn num(q: Q) -> Ex {
        if q.bits() > MAX_BITS {
            return fail(Trouble::TooBig);
        }
        make(Node::Num(q))
    }

    pub fn int(n: i64) -> Ex {
        Ex::num(int(n))
    }

    pub fn zero() -> Ex {
        make(Node::Num(Q::zero()))
    }

    pub fn one() -> Ex {
        Ex::int(1)
    }

    pub fn var(name: &str) -> Ex {
        make(Node::Var(name.into()))
    }

    pub fn as_num(&self) -> Option<&Q> {
        match self.node() {
            Node::Num(q) => Some(q),
            _ => None,
        }
    }

    pub fn is_zero(&self) -> bool {
        self.as_num().is_some_and(Zero::is_zero)
    }

    pub fn is_one(&self) -> bool {
        self.as_num().is_some_and(One::is_one)
    }


    pub fn is_constant(&self) -> bool {
        match self.node() {
            Node::Num(_) | Node::Pi | Node::E => true,
            Node::Var(_) => false,
            Node::Fun(_, u) => u.is_constant(),
            Node::Pow(b, e) => b.is_constant() && e.is_constant(),
            Node::Mul(_, fs) => fs.iter().all(Ex::is_constant),
            Node::Add(ts, _) => ts.iter().all(|(_, t)| t.is_constant()),
        }
    }

    /// The number in front and the rest.
    pub fn split(&self) -> (Q, Ex) {
        match self.node() {
            Node::Num(q) => (q.clone(), Ex::one()),
            Node::Mul(q, fs) => (q.clone(), product_of(fs.clone())),
            _ => (Q::one(), self.clone()),
        }
    }

    /// The factors without the number.
    pub fn factors(&self) -> Vec<Ex> {
        match self.node() {
            Node::Num(_) => vec![],
            Node::Mul(_, fs) => fs.clone(),
            _ => vec![self.clone()],
        }
    }

    pub fn base_exponent(&self) -> (Ex, Ex) {
        match self.node() {
            Node::Pow(b, e) => (b.clone(), e.clone()),
            _ => (self.clone(), Ex::one()),
        }
    }

    /// The same tree with `f` applied to every part, the smallest first.
    pub fn rebuild(&self, f: &mut dyn FnMut(Ex) -> Ex) -> Ex {
        if !burn(1) {
            return Ex::zero();
        }
        let out = match self.node() {
            Node::Num(_) | Node::Pi | Node::E | Node::Var(_) => self.clone(),
            Node::Fun(g, u) => fun(*g, &u.rebuild(f)),
            Node::Pow(b, e) => pow(&b.rebuild(f), &e.rebuild(f)),
            Node::Mul(q, fs) => {
                let mut parts = vec![Ex::num(q.clone())];
                parts.extend(fs.iter().map(|x| x.rebuild(f)));
                mul_all(parts)
            }
            Node::Add(ts, k) => {
                let mut parts: Vec<(Q, Ex)> = ts.iter().map(|(q, t)| (q.clone(), t.rebuild(f))).collect();
                parts.push((k.clone(), Ex::one()));
                add_all(parts)
            }
        };
        f(out)
    }
}

/// Sorted factors without a number in front.
fn product_of(mut fs: Vec<Ex>) -> Ex {
    match fs.len() {
        0 => Ex::one(),
        1 => fs.remove(0),
        _ => make(Node::Mul(Q::one(), fs)),
    }
}

pub fn scale(c: &Q, e: &Ex) -> Ex {
    if c.is_zero() {
        return Ex::zero();
    }
    if c.is_one() {
        return e.clone();
    }
    match e.node() {
        Node::Num(q) => Ex::num(c * q),
        Node::Mul(q, fs) => {
            let q = c * q;
            if q.is_one() {
                product_of(fs.clone())
            } else {
                number_fits(&q, || make(Node::Mul(q.clone(), fs.clone())))
            }
        }
        _ => number_fits(c, || make(Node::Mul(c.clone(), vec![e.clone()]))),
    }
}

fn number_fits(q: &Q, build: impl Fn() -> Ex) -> Ex {
    if q.bits() > MAX_BITS {
        return fail(Trouble::TooBig);
    }
    build()
}

pub fn neg(e: &Ex) -> Ex {
    scale(&int(-1), e)
}

pub fn add(a: &Ex, b: &Ex) -> Ex {
    add_all(vec![(Q::one(), a.clone()), (Q::one(), b.clone())])
}

pub fn sub(a: &Ex, b: &Ex) -> Ex {
    add_all(vec![(Q::one(), a.clone()), (int(-1), b.clone())])
}

pub fn add_all(parts: Vec<(Q, Ex)>) -> Ex {
    if !burn(parts.len() + 1) {
        return Ex::zero();
    }
    let mut map: BTreeMap<Ex, Q> = BTreeMap::new();
    let mut constant = Q::zero();
    for (c, e) in parts {
        put(&mut map, &mut constant, c, e);
    }
    map.retain(|_, c| !c.is_zero());
    if map.is_empty() {
        return Ex::num(constant);
    }
    if map.len() == 1 && constant.is_zero() {
        return map.pop_first().map_or_else(Ex::zero, |(e, c)| scale(&c, &e));
    }
    if map.values().any(|c| c.bits() > MAX_BITS) {
        return fail(Trouble::TooBig);
    }
    make(Node::Add(map.into_iter().map(|(e, c)| (c, e)).collect(), constant))
}

fn put(map: &mut BTreeMap<Ex, Q>, constant: &mut Q, c: Q, e: Ex) {
    match e.node() {
        Node::Num(q) => *constant += c * q,
        Node::Add(ts, k) => {
            if !burn(ts.len()) {
                return;
            }
            *constant += &c * k;
            for (q, t) in ts {
                *map.entry(t.clone()).or_insert_with(Q::zero) += &c * q;
            }
        }
        Node::Mul(q, fs) if !q.is_one() => put(map, constant, c * q, product_of(fs.clone())),
        _ => *map.entry(e).or_insert_with(Q::zero) += c,
    }
}

pub fn mul(a: &Ex, b: &Ex) -> Ex {
    mul_all(vec![a.clone(), b.clone()])
}

pub fn div(a: &Ex, b: &Ex) -> Ex {
    mul(a, &pow(b, &Ex::int(-1)))
}

pub fn mul_all(mut queue: Vec<Ex>) -> Ex {
    let mut c = Q::one();
    // For every base the exponents, and the factors as they came.
    let mut map: BTreeMap<Ex, Vec<(Q, Ex)>> = BTreeMap::new();
    let mut whole: BTreeMap<Ex, Ex> = BTreeMap::new();
    while let Some(e) = queue.pop() {
        if !burn(1) {
            return Ex::zero();
        }
        match e.node() {
            Node::Num(q) if q.is_zero() => return Ex::zero(),
            Node::Num(q) => c *= q,
            Node::Mul(q, fs) => {
                c *= q;
                queue.extend(fs.iter().cloned());
            }
            _ => {
                let (b, x) = e.base_exponent();
                if matches!(e.node(), Node::Pow(..)) {
                    whole.insert(b.clone(), e.clone());
                }
                map.entry(b).or_default().push((Q::one(), x));
            }
        }
    }
    let mut powers: BTreeMap<Ex, Ex> = map.into_iter().map(|(b, xs)| (b, if xs.len() == 1 { xs[0].1.clone() } else { add_all(xs) })).collect();
    if !burn(powers.len()) {
        return Ex::zero();
    }
    trig_pairs(&mut powers);
    let mut factors = Vec::with_capacity(powers.len());
    let mut loose = Vec::new();
    for (b, x) in &powers {
        // Most factors do not change.
        let same = if x.is_one() { Some(b) } else { whole.get(b).filter(|f| matches!(f.node(), Node::Pow(_, y) if y == x)) };
        if let Some(f) = same.filter(|f| x.is_one() == !matches!(f.node(), Node::Pow(..))) {
            factors.push(f.clone());
            continue;
        }
        let f = pow(b, x);
        let again = match f.node() {
            Node::Num(_) | Node::Mul(..) => true,
            _ => {
                let (b2, x2) = f.base_exponent();
                b2 != *b || x2 != *x
            }
        };
        if again { loose.push(f) } else { factors.push(f) }
    }
    if !loose.is_empty() {
        // sqrt(2)*sqrt(2) became a number, or (x^2)^(1/2) became |x|.
        loose.extend(factors);
        loose.push(Ex::num(c));
        return mul_all(loose);
    }
    factors.sort();
    scale(&c, &product_of(factors))
}

/// sec*cos = 1, tan*cos = sin and the like, for the same angle.
fn trig_pairs(map: &mut BTreeMap<Ex, Ex>) {
    let found: Vec<(F, Ex)> = map
        .keys()
        .filter_map(|b| match b.node() {
            Node::Fun(f @ (F::Sec | F::Csc | F::Tan | F::Cot | F::Sech | F::Csch | F::Tanh | F::Coth), u) => Some((*f, u.clone())),
            _ => None,
        })
        .collect();
    for (f, u) in found {
        let key = |f: F| make(Node::Fun(f, u.clone()));
        // A missing factor has the power 0; None if the power is not a whole number.
        let power = |map: &BTreeMap<Ex, Ex>, f: F| map.get(&key(f)).map_or(Some(Q::zero()), |e| e.as_num().filter(|q| q.is_integer()).cloned());
        let set = |map: &mut BTreeMap<Ex, Ex>, f: F, q: Q| {
            if q.is_zero() {
                map.remove(&key(f));
            } else {
                map.insert(key(f), Ex::num(q));
            }
        };
        let (inverse, others) = match f {
            F::Sec => (F::Cos, None),
            F::Csc => (F::Sin, None),
            F::Sech => (F::Cosh, None),
            F::Csch => (F::Sinh, None),
            F::Tan => (F::Cot, Some((F::Cos, F::Sin))),
            F::Cot => (F::Tan, Some((F::Sin, F::Cos))),
            F::Tanh => (F::Coth, Some((F::Cosh, F::Sinh))),
            _ => (F::Tanh, Some((F::Sinh, F::Cosh))),
        };
        let (Some(a), Some(b)) = (power(map, f), power(map, inverse)) else { continue };
        if !a.is_zero() && !b.is_zero() {
            set(map, f, Q::zero());
            set(map, inverse, b - a);
            continue;
        }
        let Some((times, gives)) = others else { continue };
        if let (Some(b), Some(g)) = (power(map, times), power(map, gives)) {
            if a.is_positive() && b.is_positive() {
                let m = a.clone().min(b.clone());
                set(map, f, a - &m);
                set(map, times, b - &m);
                set(map, gives, g + m);
            }
        }
    }
}

/// True if the expression cannot be negative where it has a value.
pub fn nonnegative(e: &Ex) -> bool {
    match e.node() {
        Node::Num(q) => !q.is_negative(),
        Node::Pi | Node::E => true,
        Node::Var(_) => false,
        Node::Fun(f, u) => matches!(f, F::Abs | F::Cosh | F::Sech | F::Acos | F::Acot | F::Asec | F::Acosh | F::Asech) || (*f == F::Atan && nonnegative(u)),
        Node::Pow(b, x) => nonnegative(b) || x.as_num().is_some_and(|q| q.even_top() || !q.odd_bottom()),
        Node::Mul(q, fs) => !q.is_negative() && fs.iter().all(nonnegative),
        Node::Add(ts, k) => !k.is_negative() && ts.iter().all(|(q, t)| !q.is_negative() && nonnegative(t)),
    }
}

/// Never 0 and never negative.
fn positive_base(e: &Ex) -> bool {
    match e.node() {
        Node::Num(q) => q.is_positive(),
        Node::Pi | Node::E => true,
        Node::Pow(b, _) => positive_base(b),
        _ => false,
    }
}

/// Every term is negative.
fn all_negative(e: &Ex) -> bool {
    match e.node() {
        Node::Num(q) => q.is_negative(),
        Node::Mul(q, _) => q.is_negative(),
        Node::Add(ts, k) => !k.is_positive() && ts.iter().all(|(q, _)| q.is_negative()),
        _ => false,
    }
}

pub fn pow(b: &Ex, x: &Ex) -> Ex {
    if !burn(1) {
        return Ex::zero();
    }
    if x.is_zero() {
        return Ex::one();
    }
    if x.is_one() || b.is_one() {
        return b.clone();
    }
    let raw = || make(Node::Pow(b.clone(), x.clone()));
    if b.is_zero() {
        return match x.as_num() {
            Some(q) if q.is_positive() => Ex::zero(),
            Some(_) => fail(Trouble::Undefined),
            None => raw(),
        };
    }
    if let (Node::Num(n), Some(q)) = (b.node(), x.as_num()) {
        return power_of_number(n, q);
    }
    if matches!(b.node(), Node::E) {
        // e^(v*ln(u)) = u^v
        let (c, m) = x.split();
        let fs = m.factors();
        let logs: Vec<usize> = (0..fs.len()).filter(|i| matches!(fs[*i].node(), Node::Fun(F::Ln, _))).collect();
        if let [i] = logs[..] {
            if let Node::Fun(_, u) = fs[i].node() {
                let mut rest: Vec<Ex> = fs.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, f)| f.clone()).collect();
                rest.push(Ex::num(c));
                return pow(u, &mul_all(rest));
            }
        }
    }
    let Some(q) = x.as_num() else {
        return match b.node() {
            Node::Pow(b2, x2) if positive_base(b2) => pow(b2, &mul(x2, x)),
            _ => raw(),
        };
    };
    let (whole, odd_root) = (q.is_integer(), q.odd_bottom());
    match b.node() {
        Node::Pow(b2, x2) => {
            let y = mul(x2, x);
            if whole || positive_base(b2) {
                return pow(b2, &y);
            }
            let (Some(p), Some(y)) = (x2.as_num(), y.as_num()) else { return raw() };
            if p.even_top() && !y.even_top() {
                // sqrt(x^2) = |x|
                return pow(&fun(F::Abs, b2), &Ex::num(y.clone()));
            }
            pow(b2, &Ex::num(y.clone()))
        }
        Node::Mul(c, fs) if whole || odd_root => {
            let mut parts = vec![pow(&Ex::num(c.clone()), x)];
            parts.extend(fs.iter().map(|f| pow(f, x)));
            mul_all(parts)
        }
        // An even root: only what cannot be negative may leave it.
        Node::Mul(c, fs) => {
            let (out, mut inside): (Vec<Ex>, Vec<Ex>) = fs.iter().cloned().partition(nonnegative);
            let size = c.abs();
            if out.is_empty() && size.is_one() {
                return raw();
            }
            if inside.is_empty() && c.is_negative() {
                inside.push(Ex::int(-1));
            } else if c.is_negative() {
                inside = vec![neg(&mul_all(inside))];
            }
            let mut parts = vec![pow(&Ex::num(size), x)];
            parts.extend(out.iter().map(|f| pow(f, x)));
            let inside = mul_all(inside);
            if inside.as_num().is_some_and(Q::is_negative) {
                // Such as sqrt(-e): an even root of something negative.
                return raw();
            }
            // Without this a product with only a sign would come back here forever.
            parts.push(if matches!(inside.node(), Node::Mul(..)) { make(Node::Pow(inside, x.clone())) } else { pow(&inside, x) });
            mul_all(parts)
        }
        Node::Add(..) if (whole || odd_root) && all_negative(b) => {
            let sign = if q.even_top() { int(1) } else { int(-1) };
            scale(&sign, &pow(&neg_sum(b), x))
        }
        Node::Fun(F::Abs, u) if whole => {
            if q.even_top() {
                pow(u, x)
            } else if q.is_one() {
                b.clone()
            } else {
                // |u|^n = u^(n-1) * |u|
                mul_all(vec![pow(u, &Ex::num(q - int(1))), b.clone()])
            }
        }
        // 1/tan = cot, but 1/cos stays.
        Node::Fun(f @ (F::Tan | F::Cot | F::Sec | F::Csc | F::Tanh | F::Coth | F::Sech | F::Csch), u) if whole && q.is_negative() => {
            let g = match f {
                F::Tan => F::Cot,
                F::Cot => F::Tan,
                F::Sec => F::Cos,
                F::Csc => F::Sin,
                F::Tanh => F::Coth,
                F::Coth => F::Tanh,
                F::Sech => F::Cosh,
                _ => F::Sinh,
            };
            pow(&make(Node::Fun(g, u.clone())), &Ex::num(-q))
        }
        _ => raw(),
    }
}

/// -(a - b) as a sum and not as a product with -1.
fn neg_sum(e: &Ex) -> Ex {
    match e.node() {
        Node::Add(ts, k) => {
            let mut parts: Vec<(Q, Ex)> = ts.iter().map(|(q, t)| (-q, t.clone())).collect();
            parts.push((-k, Ex::one()));
            add_all(parts)
        }
        _ => neg(e),
    }
}

fn power_of_number(n: &Q, x: &Q) -> Ex {
    if x.is_integer() {
        let Some(k) = x.numer().to_i64().filter(|k| k.unsigned_abs().saturating_mul(n.numer().bits().max(n.denom().bits())) <= 2 * MAX_BITS) else {
            // 1^k was handled before; (-1)^k is the only other short one.
            if (-n).is_one() {
                return Ex::int(if x.even_top() { 1 } else { -1 });
            }
            return fail(Trouble::TooBig);
        };
        return Ex::num(num_traits::pow(if k < 0 { n.recip() } else { n.clone() }, k.unsigned_abs() as usize));
    }
    if n.is_negative() {
        if !x.odd_bottom() {
            return fail(Trouble::Undefined);
        }
        let sign = if x.even_top() { 1 } else { -1 };
        return scale(&int(sign), &power_of_number(&-n, x));
    }
    if !burn(50) {
        return Ex::zero();
    }
    // Prime factors, so that sqrt(2)*sqrt(3) equals sqrt(6) and sqrt(8) is 2*sqrt(2).
    let mut coefficient = Q::one();
    let mut parts = Vec::new();
    for (number, x) in [(n.numer(), x.clone()), (n.denom(), -x)] {
        for (p, k) in prime_factors(&number, &x.denom()) {
            let y = &x * Q::from_integer(k);
            let whole = y.floor();
            let rest = &y - &whole;
            let base = Q::from_integer(p);
            let Some(w) = whole.numer().to_i64().filter(|w| w.unsigned_abs().saturating_mul(base.numer().bits()) <= 2 * MAX_BITS) else {
                return fail(Trouble::TooBig);
            };
            coefficient *= num_traits::pow(if w < 0 { base.recip() } else { base.clone() }, w.unsigned_abs() as usize);
            if !rest.is_zero() {
                parts.push(make(Node::Pow(Ex::num(base), Ex::num(rest))));
            }
        }
    }
    if parts.is_empty() {
        return Ex::num(coefficient);
    }
    parts.sort();
    scale(&coefficient, &product_of(parts))
}

/// Primes up to 1000; a larger rest stays together, but its exact roots are found.
fn prime_factors(n: &BigInt, root: &BigInt) -> Vec<(BigInt, BigInt)> {
    let mut out = Vec::new();
    let mut n = n.clone();
    let mut p = 2u32;
    while p < 1000 && !n.is_one() {
        if (2..p).take_while(|d| d * d <= p).all(|d| p % d != 0) {
            let mut k = 0;
            while (&n % p).is_zero() && burn(1) {
                n /= p;
                k += 1;
            }
            if k > 0 {
                out.push((BigInt::from(p), BigInt::from(k)));
            }
        }
        p += 1;
    }
    if !n.is_one() {
        let r = root.to_u32().filter(|r| *r < 1000).map(|r| (n.nth_root(r), r)).filter(|(s, r)| num_traits::pow(s.clone(), *r as usize) == n);
        out.push(r.map_or((n, BigInt::one()), |(s, r)| (s, BigInt::from(r))));
    }
    out
}

/// sin, cos or tan of q*pi for the angles with short values.
fn special_angle(f: F, q: &Q) -> Option<Ex> {
    let turn = q - (q / int(2)).floor() * int(2);
    let twelfths = &turn * int(12);
    let sin = |k: i64| {
        let k = k.rem_euclid(24);
        let (sign, k) = if k >= 12 { (-1, k - 12) } else { (1, k) };
        let k = k.min(12 - k);
        let size = match k {
            0 => Ex::zero(),
            2 => Ex::num(ratio(1, 2)),
            3 => scale(&ratio(1, 2), &pow(&Ex::int(2), &Ex::num(ratio(1, 2)))),
            4 => scale(&ratio(1, 2), &pow(&Ex::int(3), &Ex::num(ratio(1, 2)))),
            6 => Ex::one(),
            _ => return None,
        };
        Some(scale(&int(sign), &size))
    };
    if !twelfths.is_integer() {
        return None;
    }
    let k = twelfths.numer().to_i64()?;
    let quotient = |a: Option<Ex>, b: Option<Ex>| Some(div(&a?, &b?));
    match f {
        F::Sin => sin(k),
        F::Cos => sin(k + 6),
        F::Tan => quotient(sin(k), sin(k + 6)),
        F::Cot => quotient(sin(k + 6), sin(k)),
        F::Sec => quotient(Some(Ex::one()), sin(k + 6)),
        F::Csc => quotient(Some(Ex::one()), sin(k)),
        _ => None,
    }
}

pub fn fun(f: F, u: &Ex) -> Ex {
    if !burn(1) {
        return Ex::zero();
    }
    let root = |q: Q| Ex::num(q);
    match f {
        F::Sqrt => return pow(u, &root(ratio(1, 2))),
        F::Cbrt => return pow(u, &root(ratio(1, 3))),
        F::Exp => return pow(&make(Node::E), u),
        F::Log10 => return div(&fun(F::Ln, u), &fun(F::Ln, &Ex::int(10))),
        F::Log2 => return div(&fun(F::Ln, u), &fun(F::Ln, &Ex::int(2))),
        F::Abs => return absolute(u),
        _ => {}
    }
    let raw = |u: &Ex| make(Node::Fun(f, u.clone()));
    let (c, m) = u.split();
    if matches!(m.node(), Node::Pi) || u.is_zero() {
        let q = if u.is_zero() { Q::zero() } else { c.clone() };
        if let Some(v) = special_angle(f, &q) {
            return v;
        }
    }
    let pi = |p: i64, q: i64| scale(&ratio(p, q), &make(Node::Pi));
    match (f, u.as_num()) {
        (F::Ln, Some(q)) if !q.is_positive() => return fail(Trouble::Undefined),
        (F::Ln, Some(q)) if q.is_one() => return Ex::zero(),
        (F::Ln, Some(q)) if q.numer().is_one() => return neg(&raw(&Ex::num(q.recip()))),
        (F::Sinh | F::Tanh | F::Asin | F::Atan | F::Asinh | F::Atanh, Some(q)) if q.is_zero() => return Ex::zero(),
        (F::Cosh | F::Sech, Some(q)) if q.is_zero() => return Ex::one(),
        (F::Acosh | F::Asech | F::Acos | F::Asec, Some(q)) if q.is_one() => return Ex::zero(),
        (F::Asin | F::Acsc, Some(q)) if q.is_one() => return pi(1, 2),
        (F::Acos, Some(q)) if q.is_zero() => return pi(1, 2),
        (F::Acot, Some(q)) if q.is_zero() => return pi(1, 2),
        (F::Acos | F::Asec, Some(q)) if (-q).is_one() => return make(Node::Pi),
        (F::Atan | F::Acot, Some(q)) if q.is_one() => return pi(1, 4),
        (F::Asin, Some(q)) if *q == ratio(1, 2) => return pi(1, 6),
        (F::Acos, Some(q)) if *q == ratio(1, 2) => return pi(1, 3),
        _ => {}
    }
    match (f, u.node()) {
        (F::Ln, Node::E) => return Ex::one(),
        (F::Ln, Node::Pow(b, x)) if matches!(b.node(), Node::E) => return x.clone(),
        (F::Sin, Node::Fun(F::Asin, v)) | (F::Cos, Node::Fun(F::Acos, v)) | (F::Tan, Node::Fun(F::Atan, v)) | (F::Sinh, Node::Fun(F::Asinh, v)) | (F::Cosh, Node::Fun(F::Acosh, v)) | (F::Tanh, Node::Fun(F::Atanh, v)) => return v.clone(),
        _ => {}
    }
    if all_negative(u) {
        let v = neg_sum(u);
        match f {
            F::Cos | F::Sec | F::Cosh | F::Sech => return fun(f, &v),
            F::Sin | F::Tan | F::Csc | F::Cot | F::Asin | F::Atan | F::Acsc | F::Sinh | F::Tanh | F::Csch | F::Coth | F::Asinh | F::Atanh | F::Acsch | F::Acoth => return neg(&fun(f, &v)),
            _ => {}
        }
    }
    raw(u)
}

fn absolute(u: &Ex) -> Ex {
    if nonnegative(u) {
        return u.clone();
    }
    match u.node() {
        Node::Num(q) => Ex::num(q.abs()),
        Node::Mul(q, fs) => {
            let mut parts = vec![Ex::num(q.abs())];
            parts.extend(fs.iter().map(absolute));
            mul_all(parts)
        }
        // Not non-negative, so p and q are both odd.
        Node::Pow(b, x) if x.as_num().is_some() => pow(&absolute(b), x),
        Node::Add(..) if all_negative(u) => absolute(&neg_sum(u)),
        _ => make(Node::Fun(F::Abs, u.clone())),
    }
}
