//! Exact fractions. Nearly all numbers here are small, and machine integers are many times
//! faster than big ones, which are used only when a result does not fit.
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// `Small` whenever both parts fit, so that equal numbers are equal values.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Q {
    /// In lowest terms, with a denominator above 0.
    Small(i64, i64),
    Big(Box<BigRational>),
}

/// Exact, because the parts of `Small` are below 2^63; only the sum can need one bit more.
fn small(p: i128, q: i128) -> Q {
    let g = p.unsigned_abs().gcd(&q.unsigned_abs()).max(1) as i128;
    let (p, q) = if q < 0 { (-p / g, -q / g) } else { (p / g, q / g) };
    match (i64::try_from(p), i64::try_from(q)) {
        (Ok(p), Ok(q)) => Q::Small(p, q),
        _ => Q::Big(Box::new(BigRational::new_raw(p.into(), q.into()))),
    }
}

fn big(r: BigRational) -> Q {
    match (r.numer().to_i64(), r.denom().to_i64()) {
        (Some(p), Some(q)) => Q::Small(p, q),
        _ => Q::Big(Box::new(r)),
    }
}

impl Q {
    pub fn new(p: BigInt, q: BigInt) -> Q {
        big(BigRational::new(p, q))
    }

    pub fn from_integer(p: BigInt) -> Q {
        big(BigRational::from_integer(p))
    }

    fn wide(&self) -> BigRational {
        match self {
            Q::Small(p, q) => BigRational::new_raw((*p).into(), (*q).into()),
            Q::Big(r) => (**r).clone(),
        }
    }

    pub fn numer(&self) -> BigInt {
        match self {
            Q::Small(p, _) => (*p).into(),
            Q::Big(r) => r.numer().clone(),
        }
    }

    pub fn denom(&self) -> BigInt {
        match self {
            Q::Small(_, q) => (*q).into(),
            Q::Big(r) => r.denom().clone(),
        }
    }

    /// The bits of the longer part.
    pub fn bits(&self) -> u64 {
        match self {
            Q::Small(..) => 64,
            Q::Big(r) => r.numer().bits().max(r.denom().bits()),
        }
    }

    pub fn is_integer(&self) -> bool {
        match self {
            Q::Small(_, q) => *q == 1,
            Q::Big(r) => r.is_integer(),
        }
    }

    pub fn is_negative(&self) -> bool {
        match self {
            Q::Small(p, _) => *p < 0,
            Q::Big(r) => r.is_negative(),
        }
    }

    pub fn is_positive(&self) -> bool {
        !self.is_negative() && !self.is_zero()
    }

    pub fn even_top(&self) -> bool {
        match self {
            Q::Small(p, _) => p % 2 == 0,
            Q::Big(r) => r.numer().is_even(),
        }
    }

    pub fn odd_bottom(&self) -> bool {
        match self {
            Q::Small(_, q) => q % 2 != 0,
            Q::Big(r) => r.denom().is_odd(),
        }
    }

    pub fn abs(&self) -> Q {
        if self.is_negative() { -self } else { self.clone() }
    }

    pub fn recip(&self) -> Q {
        Q::one() / self
    }

    pub fn floor(&self) -> Q {
        big(self.wide().floor())
    }

    pub fn to_f64(&self) -> Option<f64> {
        self.wide().to_f64()
    }
}

impl Zero for Q {
    fn zero() -> Q {
        Q::Small(0, 1)
    }

    fn is_zero(&self) -> bool {
        matches!(self, Q::Small(0, _))
    }
}

impl One for Q {
    fn one() -> Q {
        Q::Small(1, 1)
    }
}

impl Ord for Q {
    fn cmp(&self, other: &Q) -> Ordering {
        match (self, other) {
            (Q::Small(a, b), Q::Small(c, d)) => (i128::from(*a) * i128::from(*d)).cmp(&(i128::from(*c) * i128::from(*b))),
            _ => self.wide().cmp(&other.wide()),
        }
    }
}

impl PartialOrd for Q {
    fn partial_cmp(&self, other: &Q) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Q {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.wide().fmt(f)
    }
}

impl Neg for &Q {
    type Output = Q;
    fn neg(self) -> Q {
        match self {
            Q::Small(p, q) => small(-i128::from(*p), i128::from(*q)),
            Q::Big(r) => big(-(**r).clone()),
        }
    }
}

impl Neg for Q {
    type Output = Q;
    fn neg(self) -> Q {
        -&self
    }
}

macro_rules! operation {
    ($op:ident, $call:ident, $assign:ident, $assign_call:ident, |$a:ident, $b:ident, $c:ident, $d:ident| $fast:expr) => {
        impl $op<&Q> for &Q {
            type Output = Q;
            fn $call(self, other: &Q) -> Q {
                if let (Q::Small(a, b), Q::Small(c, d)) = (self, other) {
                    let ($a, $b, $c, $d) = (i128::from(*a), i128::from(*b), i128::from(*c), i128::from(*d));
                    let (p, q): (Option<i128>, i128) = $fast;
                    if let Some(p) = p.filter(|_| q != 0) {
                        return small(p, q);
                    }
                }
                big(self.wide().$call(other.wide()))
            }
        }
        impl $op<Q> for &Q {
            type Output = Q;
            fn $call(self, other: Q) -> Q {
                self.$call(&other)
            }
        }
        impl $op<&Q> for Q {
            type Output = Q;
            fn $call(self, other: &Q) -> Q {
                (&self).$call(other)
            }
        }
        impl $op<Q> for Q {
            type Output = Q;
            fn $call(self, other: Q) -> Q {
                (&self).$call(&other)
            }
        }
        impl $assign<&Q> for Q {
            fn $assign_call(&mut self, other: &Q) {
                *self = (&*self).$call(other);
            }
        }
        impl $assign<Q> for Q {
            fn $assign_call(&mut self, other: Q) {
                *self = (&*self).$call(&other);
            }
        }
    };
}

operation!(Add, add, AddAssign, add_assign, |a, b, c, d| if b == d { (Some(a + c), b) } else { ((a * d).checked_add(c * b), b * d) });
operation!(Sub, sub, SubAssign, sub_assign, |a, b, c, d| if b == d { (Some(a - c), b) } else { ((a * d).checked_sub(c * b), b * d) });
operation!(Mul, mul, MulAssign, mul_assign, |a, b, c, d| (Some(a * c), b * d));
operation!(Div, div, DivAssign, div_assign, |a, b, c, d| (Some(a * d), b * c));
