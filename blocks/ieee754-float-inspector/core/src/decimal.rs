//! Exact decimal numbers as digit strings: enough to print a float exactly and to subtract
//! what was typed from what is stored.

/// ± digits × 10^exp, without leading or trailing zeros. Zero has no digits.
#[derive(Clone, Debug, PartialEq)]
pub struct Decimal {
    pub negative: bool,
    digits: Vec<u8>,
    exp: i64,
}

impl Decimal {
    /// Reads "[-+]12.34[e[-+]56]". The caller has checked the syntax.
    pub fn parse(text: &str) -> Self {
        let negative = text.starts_with('-');
        let unsigned = text.trim_start_matches(['-', '+']);
        let (mantissa, exp) = unsigned.split_once(['e', 'E']).unwrap_or((unsigned, "0"));
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        // Exponents too long for i64 are far outside the range of any float.
        let far = if exp.starts_with('-') { -1_000_000_000 } else { 1_000_000_000 };
        let exp = exp.parse::<i64>().unwrap_or(far).clamp(-1_000_000_000, 1_000_000_000);
        let digits = whole.bytes().chain(fraction.bytes()).map(|b| b.wrapping_sub(b'0')).collect();
        Self::tidy(negative, digits, exp - fraction.len() as i64)
    }

    fn tidy(negative: bool, mut digits: Vec<u8>, mut exp: i64) -> Self {
        while digits.last() == Some(&0) {
            digits.pop();
            exp += 1;
        }
        let zeros = digits.iter().take_while(|d| **d == 0).count();
        digits.drain(..zeros);
        if digits.is_empty() {
            exp = 0;
        }
        Decimal { negative, digits, exp }
    }

    pub fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    /// |self| − |other|. Both must be within the range of a float, so that few zeros are needed.
    pub fn minus_magnitude(&self, other: &Self) -> Self {
        let low = self.exp.min(other.exp);
        let top = |d: &Self| d.exp + d.digits.len() as i64;
        let len = (top(self).max(top(other)) - low) as usize;
        let align = |d: &Self| {
            let mut v = vec![0u8; len - (top(d) - low) as usize];
            v.extend(&d.digits);
            v.resize(len, 0);
            v
        };
        let (mut a, mut b) = (align(self), align(other));
        let negative = a < b;
        if negative {
            std::mem::swap(&mut a, &mut b);
        }
        let mut borrow = 0;
        for (x, y) in a.iter_mut().zip(&b).rev() {
            let take = y + borrow;
            borrow = u8::from(*x < take);
            *x = *x + 10 * borrow - take;
        }
        Self::tidy(negative, a, low)
    }

    /// Rounded half up to this many digits.
    pub fn rounded(&self, count: usize) -> Self {
        if self.digits.len() <= count {
            return self.clone();
        }
        let mut digits = vec![0];
        digits.extend(&self.digits[..count]);
        if self.digits[count] >= 5 {
            let mut i = count;
            while digits[i] == 9 {
                digits[i] = 0;
                i -= 1;
            }
            digits[i] += 1;
        }
        Self::tidy(self.negative, digits, self.exp + (self.digits.len() - count) as i64)
    }

    fn sign(&self) -> &'static str {
        if self.negative { "-" } else { "" }
    }

    fn text(&self) -> String {
        self.digits.iter().map(|d| char::from(b'0' + d)).collect()
    }

    pub fn plain(&self) -> String {
        let (sign, digits) = (self.sign(), self.text());
        if self.is_zero() {
            return format!("{sign}0");
        }
        let point = digits.len() as i64 + self.exp;
        if self.exp >= 0 {
            format!("{sign}{digits}{}", "0".repeat(self.exp as usize))
        } else if point > 0 {
            let (whole, fraction) = digits.split_at(point as usize);
            format!("{sign}{whole}.{fraction}")
        } else {
            format!("{sign}0.{}{digits}", "0".repeat(-point as usize))
        }
    }

    pub fn scientific(&self) -> String {
        let digits = self.text();
        match digits.split_at_checked(1) {
            None => format!("{}0", self.sign()),
            Some((first, rest)) => {
                let dot = if rest.is_empty() { "" } else { "." };
                format!("{}{first}{dot}{rest}e{}", self.sign(), self.exp + rest.len() as i64)
            }
        }
    }

    /// Plain from 1e-6 up to 1e21, as in JavaScript, otherwise with an exponent.
    pub fn short(&self) -> String {
        let point = self.digits.len() as i64 + self.exp;
        if self.is_zero() || (-5..=21).contains(&point) { self.plain() } else { self.scientific() }
    }

    /// Every digit: plain, unless that is long and an exponent makes it shorter.
    pub fn full(&self) -> String {
        let (plain, scientific) = (self.plain(), self.scientific());
        if plain.len() <= 60 || plain.len() <= scientific.len() { plain } else { scientific }
    }
}
