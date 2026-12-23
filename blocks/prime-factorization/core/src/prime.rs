//! Primality of a u128. Below PROVEN_BELOW the answer is proven; above it, it is the
//! Baillie-PSW test plus Miller-Rabin to 13 bases. No number is known to fool that.
use crate::modular::Modulus;

const BASES: [u128; 13] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41];
/// No composite below this passes Miller-Rabin for all 13 bases: Sorenson and
/// Webster, Math. Comp. 86 (2017), 985-1003; OEIS A014233(13).
pub const PROVEN_BELOW: u128 = 3_317_044_064_679_887_385_961_981;

pub fn is_prime(n: u128) -> bool {
    if n < 2 {
        return false;
    }
    for p in BASES {
        if n % p == 0 {
            return n == p;
        }
    }
    let m = Modulus::new(n);
    let twos = (n - 1).trailing_zeros();
    let odd = (n - 1) >> twos;
    let minus_one = m.sub(0, m.one);
    let passes = |base: u128| {
        let mut x = m.pow(m.enter(base), odd);
        if x == m.one || x == minus_one {
            return true;
        }
        for _ in 1..twos {
            x = m.mul(x, x);
            if x == minus_one {
                return true;
            }
        }
        false
    };
    BASES.into_iter().all(passes) && (n < PROVEN_BELOW || strong_lucas(&m))
}

/// Jacobi symbol (a/n) for odd n.
fn jacobi(mut a: u128, mut n: u128) -> i8 {
    let mut sign = 1;
    a %= n;
    while a != 0 {
        let twos = a.trailing_zeros();
        a >>= twos;
        if twos % 2 == 1 && matches!(n % 8, 3 | 5) {
            sign = -sign;
        }
        if a % 4 == 3 && n % 4 == 3 {
            sign = -sign;
        }
        (a, n) = (n % a, a);
    }
    if n == 1 {
        sign
    } else {
        0
    }
}

pub fn is_square(n: u128) -> bool {
    let mut root = (n as f64).sqrt() as u128;
    // The estimate is good to about 53 bits; Newton steps settle the rest.
    for _ in 0..3 {
        if root == 0 {
            return n == 0;
        }
        root = (root + n / root) / 2;
    }
    (root.saturating_sub(1)..=root.saturating_add(1)).any(|r| r.checked_mul(r) == Some(n))
}

/// Strong Lucas probable-prime test with Selfridge's parameters P = 1, Q = (1 - D)/4.
pub fn strong_lucas(m: &Modulus) -> bool {
    let n = m.n;
    // A square has no D with symbol -1, so the search below would not end.
    if is_square(n) {
        return false;
    }
    let mut size = 5u128;
    let mut negative = false;
    loop {
        match jacobi(if negative { n - size } else { size }, n) {
            -1 => break,
            0 => return false,
            _ => {}
        }
        size += 2;
        negative = !negative;
    }
    let signed = |size: u128, negative: bool| {
        let x = m.enter(size);
        if negative {
            m.sub(0, x)
        } else {
            x
        }
    };
    let d = signed(size, negative);
    let q = if negative { signed((size + 1) / 4, false) } else { signed((size - 1) / 4, true) };

    // n + 1 = odd · 2^twos. n = 2^128 - 1 is divisible by 3 and never gets here.
    let twos = (n + 1).trailing_zeros();
    let odd = (n + 1) >> twos;
    let (mut u, mut v, mut qk) = (m.one, m.one, q);
    for bit in (0..odd.ilog2()).rev() {
        u = m.mul(u, v);
        v = m.sub(m.mul(v, v), m.add(qk, qk));
        qk = m.mul(qk, qk);
        if odd >> bit & 1 == 1 {
            (u, v) = (m.half(m.add(u, v)), m.half(m.add(m.mul(d, u), v)));
            qk = m.mul(qk, q);
        }
    }
    if u == 0 || v == 0 {
        return true;
    }
    for _ in 1..twos {
        v = m.sub(m.mul(v, v), m.add(qk, qk));
        qk = m.mul(qk, qk);
        if v == 0 {
            return true;
        }
    }
    false
}
