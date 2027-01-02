//! Copy of blocks/polynomial-roots/core/src/num.rs, which is private there, with from_q, to_q, C::zero and C::add added.
//! Two number types for the root finder: `F`, a binary float with any precision,
//! and `X`, a complex f64 with a separate exponent, so that nothing overflows.
use num_bigint::BigInt;
use num_rational::BigRational as Q;
use num_traits::{Signed, ToPrimitive, Zero};

/// m * 2^e. Operations keep `prec` bits, with a relative error below 2^(1-prec).
#[derive(Clone, Debug)]
pub struct F {
    pub m: BigInt,
    pub e: i64,
}

impl F {
    pub fn zero() -> F {
        F { m: BigInt::zero(), e: 0 }
    }

    pub fn round(m: BigInt, e: i64, prec: u64) -> F {
        let bits = m.bits();
        if bits > prec {
            let cut = bits - prec;
            F { m: m >> cut, e: e + cut as i64 }
        } else {
            F { m, e }
        }
    }

    fn top(&self) -> i64 {
        self.e + self.m.bits() as i64
    }

    pub fn add(&self, o: &F, prec: u64) -> F {
        if self.m.is_zero() {
            return F::round(o.m.clone(), o.e, prec);
        }
        if o.m.is_zero() {
            return F::round(self.m.clone(), self.e, prec);
        }
        let (a, b) = if self.top() >= o.top() { (self, o) } else { (o, self) };
        if a.top() - b.top() > prec as i64 + 4 {
            return F::round(a.m.clone(), a.e, prec);
        }
        let e = a.e.min(b.e);
        F::round((&a.m << (a.e - e) as u64) + (&b.m << (b.e - e) as u64), e, prec)
    }

    pub fn neg(&self) -> F {
        F { m: -&self.m, e: self.e }
    }

    pub fn mul(&self, o: &F, prec: u64) -> F {
        F::round(&self.m * &o.m, self.e + o.e, prec)
    }

    pub fn div(&self, o: &F, prec: u64) -> F {
        let shift = (prec + 2 + o.m.bits()).saturating_sub(self.m.bits());
        F::round((&self.m << shift) / &o.m, self.e - o.e - shift as i64, prec)
    }

    pub fn sqrt(&self, prec: u64) -> F {
        let mut shift = (2 * prec + 2).saturating_sub(self.m.bits()) as i64;
        shift += (self.e - shift).rem_euclid(2);
        F::round((&self.m << shift as u64).sqrt(), (self.e - shift) / 2, prec)
    }

    pub fn from_q(q: &Q, prec: u64) -> F {
        let shift = (prec + 2 + q.denom().bits()).saturating_sub(q.numer().bits());
        F::round((q.numer() << shift) / q.denom(), -(shift as i64), prec)
    }

    pub fn to_q(&self) -> Q {
        let scale = BigInt::from(1) << self.e.unsigned_abs();
        if self.e < 0 { Q::new(self.m.clone(), scale) } else { Q::from(&self.m * scale) }
    }

    pub fn to_x(&self) -> X {
        let cut = self.m.bits().saturating_sub(60);
        X::new((&self.m >> cut).to_f64().unwrap_or(0.0), 0.0, self.e + cut as i64)
    }

    /// The nearest integer.
    pub fn nearest(&self) -> BigInt {
        if self.e >= 0 {
            return &self.m << self.e as u64;
        }
        let s = (-self.e) as u64;
        ((&self.m >> (s - 1)) + 1) >> 1u32
    }
}

/// A complex number made of two `F`.
#[derive(Clone, Debug)]
pub struct C {
    pub re: F,
    pub im: F,
}

impl C {
    pub fn zero() -> C {
        C { re: F::zero(), im: F::zero() }
    }

    pub fn add(&self, o: &C, p: u64) -> C {
        C { re: self.re.add(&o.re, p), im: self.im.add(&o.im, p) }
    }

    pub fn sub(&self, o: &C, p: u64) -> C {
        C { re: self.re.add(&o.re.neg(), p), im: self.im.add(&o.im.neg(), p) }
    }

    pub fn mul(&self, o: &C, p: u64) -> C {
        // Exact products; only the sums are rounded.
        let product = |a: &F, b: &F| F { m: &a.m * &b.m, e: a.e + b.e };
        C {
            re: product(&self.re, &o.re).add(&product(&self.im, &o.im).neg(), p),
            im: product(&self.re, &o.im).add(&product(&self.im, &o.re), p),
        }
    }

    /// The square root with a positive real part, or a positive imaginary part if
    /// the real part is zero. Both parts keep their relative precision.
    pub fn sqrt(&self, p: u64) -> C {
        let size = self.re.mul(&self.re, 2 * p).add(&self.im.mul(&self.im, 2 * p), 2 * p).sqrt(p);
        let abs = F { m: self.re.m.abs(), e: self.re.e };
        let mut large = size.add(&abs, p);
        large.e -= 1;
        let large = large.sqrt(p);
        let mut small = if self.im.m.is_zero() { F::zero() } else { self.im.div(&large, p) };
        small.e -= 1;
        if !self.re.m.is_negative() {
            C { re: large, im: small }
        } else if small.m.is_negative() {
            C { re: small.neg(), im: large.neg() }
        } else {
            C { re: small, im: large }
        }
    }

    pub fn div(&self, o: &C, p: u64) -> C {
        let n = o.re.mul(&o.re, p).add(&o.im.mul(&o.im, p), p);
        let t = self.mul(&C { re: o.re.clone(), im: o.im.neg() }, p);
        C { re: t.re.div(&n, p), im: t.im.div(&n, p) }
    }

    pub fn conj(&self) -> C {
        C { re: self.re.clone(), im: self.im.neg() }
    }

    pub fn is_zero(&self) -> bool {
        self.re.m.is_zero() && self.im.m.is_zero()
    }

    pub fn to_x(&self) -> X {
        let (a, b) = (self.re.to_x(), self.im.to_x());
        a.add(X { re: 0.0, im: b.re, e: b.e })
    }
}

/// (re + im*i) * 2^e, scaled so that the larger part is in [1, 2).
#[derive(Clone, Copy, Debug)]
pub struct X {
    pub re: f64,
    pub im: f64,
    pub e: i64,
}

/// 2^k, for k in the normal range of f64.
fn pow2(k: i64) -> f64 {
    f64::from_bits(((k + 1023) as u64) << 52)
}

impl X {
    pub const ZERO: X = X { re: 0.0, im: 0.0, e: 0 };
    pub const ONE: X = X { re: 1.0, im: 0.0, e: 0 };

    /// The parts must be zero or in the normal range of f64.
    pub fn new(re: f64, im: f64, e: i64) -> X {
        let big = re.abs().max(im.abs());
        if big == 0.0 {
            return X::ZERO;
        }
        let k = ((big.to_bits() >> 52) & 0x7ff) as i64 - 1023;
        let s = pow2(-k);
        X { re: re * s, im: im * s, e: e + k }
    }

    /// 2^t for a real t.
    pub fn exp2(t: f64) -> X {
        X::new((t - t.floor()).exp2(), 0.0, t.floor() as i64)
    }

    pub fn from_int(m: &BigInt) -> X {
        F { m: m.clone(), e: 0 }.to_x()
    }

    pub fn is_zero(self) -> bool {
        self.re == 0.0 && self.im == 0.0
    }

    pub fn add(self, o: X) -> X {
        if self.is_zero() {
            return o;
        }
        if o.is_zero() {
            return self;
        }
        let (a, b) = if self.e >= o.e { (self, o) } else { (o, self) };
        let d = a.e - b.e;
        if d > 200 {
            return a;
        }
        let s = pow2(-d);
        X::new(a.re + b.re * s, a.im + b.im * s, a.e)
    }

    pub fn neg(self) -> X {
        X { re: -self.re, im: -self.im, e: self.e }
    }

    pub fn mul(self, o: X) -> X {
        X::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re, self.e + o.e)
    }

    pub fn div(self, o: X) -> X {
        let n = o.re * o.re + o.im * o.im;
        X::new((self.re * o.re + self.im * o.im) / n, (self.im * o.re - self.re * o.im) / n, self.e - o.e)
    }

    /// The absolute value, as a real `X`.
    pub fn abs(self) -> X {
        X::new(self.re.hypot(self.im), 0.0, self.e)
    }

    /// self < o, for real values that are not negative.
    pub fn less(self, o: X) -> bool {
        if self.is_zero() || o.is_zero() {
            return !o.is_zero();
        }
        (self.e, self.re) < (o.e, o.re)
    }

    pub fn scale2(self, k: i64) -> X {
        X { e: self.e + k, ..self }
    }

    pub fn to_c(self) -> C {
        let part = |v: f64| {
            let bits = v.abs().to_bits();
            if v == 0.0 {
                return F::zero();
            }
            let m = BigInt::from((bits & ((1 << 52) - 1)) | (1 << 52));
            F { m: if v < 0.0 { -m } else { m }, e: self.e + (bits >> 52) as i64 - 1075 }
        };
        C { re: part(self.re), im: part(self.im) }
    }
}

/// log2 |m| for m != 0.
pub fn log2(m: &BigInt) -> f64 {
    let cut = m.bits().saturating_sub(60);
    (m.abs() >> cut).to_f64().unwrap_or(1.0).log2() + cut as f64
}
