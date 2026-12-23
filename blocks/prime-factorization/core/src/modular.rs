//! Arithmetic modulo an odd u128 in Montgomery form (a·2^128 mod n), so that no
//! step needs a 256-bit division.

#[derive(Clone, Copy)]
pub struct Modulus {
    pub n: u128,
    inverse: u128,
    r_squared: u128,
    pub one: u128,
}

/// The 128-bit product of two u64. wasm has no such instruction and would call a
/// general 128-bit routine, which is several times slower when interpreted.
#[cfg(target_arch = "wasm32")]
#[inline]
fn mul64(a: u64, b: u64) -> (u64, u64) {
    const LOW: u64 = u32::MAX as u64;
    let (a1, a0, b1, b0) = (a >> 32, a & LOW, b >> 32, b & LOW);
    let (p00, p01, p10) = (a0 * b0, a0 * b1, a1 * b0);
    let mid = (p00 >> 32) + (p01 & LOW) + (p10 & LOW);
    (a1 * b1 + (p01 >> 32) + (p10 >> 32) + (mid >> 32), (mid << 32) | (p00 & LOW))
}

#[cfg(not(target_arch = "wasm32"))]
#[inline]
fn mul64(a: u64, b: u64) -> (u64, u64) {
    let p = u128::from(a) * u128::from(b);
    ((p >> 64) as u64, p as u64)
}

#[inline]
fn join(high: u64, low: u64) -> u128 {
    u128::from(high) << 64 | u128::from(low)
}

/// The full product as (high, low) halves.
#[inline]
fn wide_mul(a: u128, b: u128) -> (u128, u128) {
    let (a1, a0, b1, b0) = ((a >> 64) as u64, a as u64, (b >> 64) as u64, b as u64);
    let (h00, l00) = mul64(a0, b0);
    let (h01, l01) = mul64(a0, b1);
    let (h10, l10) = mul64(a1, b0);
    let (h11, l11) = mul64(a1, b1);
    // Column 1 and its carries into column 2.
    let (c1, carry_a) = h00.overflowing_add(l01);
    let (c1, carry_b) = c1.overflowing_add(l10);
    let middle = u128::from(h01) + u128::from(h10) + u128::from(l11) + u128::from(carry_a) + u128::from(carry_b);
    let high = join(h11, 0) + middle;
    (high, join(c1, l00))
}

/// The low 128 bits of a·b.
#[inline]
fn low_mul(a: u128, b: u128) -> u128 {
    let (a1, a0, b1, b0) = ((a >> 64) as u64, a as u64, (b >> 64) as u64, b as u64);
    let (h, l) = mul64(a0, b0);
    let cross = mul64(a0, b1).1.wrapping_add(mul64(a1, b0).1);
    join(h.wrapping_add(cross), l)
}

impl Modulus {
    /// `n` must be odd and at least 3.
    pub fn new(n: u128) -> Self {
        debug_assert!(n % 2 == 1 && n >= 3);
        // Newton's iteration doubles the correct low bits: 3, 6, 12, … 192.
        let mut inverse = n;
        for _ in 0..6 {
            inverse = inverse.wrapping_mul(2u128.wrapping_sub(n.wrapping_mul(inverse)));
        }
        let mut m = Modulus { n, inverse, r_squared: 0, one: u128::MAX % n + 1 };
        if m.one == n {
            m.one = 0;
        }
        let mut r = m.one;
        for _ in 0..128 {
            r = m.add(r, r);
        }
        m.r_squared = r;
        m
    }

    #[inline]
    pub fn mul(&self, a: u128, b: u128) -> u128 {
        let (high, low) = wide_mul(a, b);
        let (reduce, _) = wide_mul(low_mul(low, self.inverse), self.n);
        if high >= reduce {
            high - reduce
        } else {
            high.wrapping_sub(reduce).wrapping_add(self.n)
        }
    }

    #[inline]
    pub fn add(&self, a: u128, b: u128) -> u128 {
        if a >= self.n - b {
            a.wrapping_sub(self.n - b)
        } else {
            a + b
        }
    }

    #[inline]
    pub fn sub(&self, a: u128, b: u128) -> u128 {
        if a >= b {
            a - b
        } else {
            a.wrapping_sub(b).wrapping_add(self.n)
        }
    }

    /// Half of a, that is x with 2x = a.
    pub fn half(&self, a: u128) -> u128 {
        if a % 2 == 0 {
            a / 2
        } else {
            a / 2 + self.n / 2 + 1
        }
    }

    pub fn enter(&self, a: u128) -> u128 {
        self.mul(a % self.n, self.r_squared)
    }

    pub fn leave(&self, a: u128) -> u128 {
        self.mul(a, 1)
    }

    pub fn pow(&self, base: u128, mut exponent: u128) -> u128 {
        let (mut result, mut square) = (self.one, base);
        while exponent > 0 {
            if exponent % 2 == 1 {
                result = self.mul(result, square);
            }
            square = self.mul(square, square);
            exponent /= 2;
        }
        result
    }

    /// The inverse of a, or the common factor of a and n if there is none.
    pub fn invert(&self, a: u128) -> Result<u128, u128> {
        let a = self.leave(a);
        // Coefficients of a, reduced modulo n: r = t·a (mod n).
        let (mut r0, mut r1) = (self.n, a);
        let (mut t0, mut t1) = (0, self.one);
        while r1 != 0 {
            let q = r0 / r1;
            (r0, r1) = (r1, r0 % r1);
            (t0, t1) = (t1, self.sub(t0, self.mul(self.enter(q), t1)));
        }
        if r0 == 1 {
            Ok(t0)
        } else {
            Err(r0)
        }
    }
}

#[cfg(test)]
#[test]
fn products_match_u128() {
    let mut x = 0x9E37_79B9_7F4A_7C15_F39C_C060_5CED_C834u128;
    for _ in 0..100_000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let (a, b) = (x, x.rotate_left(41) >> (x % 128));
        assert_eq!(low_mul(a, b), a.wrapping_mul(b));
        let (a1, a0, b1, b0) = (a >> 64, a & u64::MAX as u128, b >> 64, b & u64::MAX as u128);
        let mid = a1 * b0 + (a0 * b0 >> 64);
        let mid2 = a0 * b1 + (mid & u64::MAX as u128);
        assert_eq!(wide_mul(a, b), (a1 * b1 + (mid >> 64) + (mid2 >> 64), (mid2 << 64) | (a0 * b0 & u64::MAX as u128)));
    }
}

pub fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
