//! One typed number: whole, decimal, fraction or scientific, kept exact.
use num_bigint::{BigInt, Sign};
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::cmp::Ordering;

pub const MAX_CHARS: usize = 100;
const MAX_EXPONENT: i64 = 100;

/// num / (den × 10^scale). Either den or scale is trivial: decimals keep their scale so
/// that they are written as decimals, and `den` is only used for typed fractions.
#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub num: BigInt,
    pub den: BigInt,
    pub scale: usize,
}

pub fn pow10(n: usize) -> BigInt {
    BigInt::from(10).pow(n as u32)
}

/// Greatest common divisor where `small` is short and `big` may have thousands of digits.
pub fn gcd(big: &BigInt, small: &BigInt) -> BigInt {
    (big % small).gcd(small)
}

impl Number {
    pub fn whole(n: impl Into<BigInt>) -> Self {
        Number { num: n.into(), den: BigInt::one(), scale: 0 }
    }

    /// A fraction in lowest terms with a positive denominator.
    pub fn fraction(num: BigInt, den: BigInt) -> Self {
        let mut g = num.gcd(&den);
        if den.is_negative() {
            g = -g;
        }
        Number { num: num / &g, den: den / g, scale: 0 }
    }

    pub fn is_fraction(&self) -> bool {
        !self.den.is_one()
    }

    /// The same value without a decimal scale.
    pub fn as_fraction(&self) -> Self {
        Self::fraction(self.num.clone(), &self.den * pow10(self.scale))
    }

    /// The same value as a whole number of 10^-scale, for a scale that is large enough.
    pub fn units(&self, scale: usize) -> BigInt {
        &self.num * pow10(scale - self.scale)
    }

    /// self × ratio^n for a positive ratio, only to compare with a typed number: written out it can
    /// have millions of digits, so the powers are rounded to multiples of 2^-4096. Typed numbers are
    /// at least 10^-200, so that rounding does not add up to anything.
    pub fn times_power(&self, ratio: &Self, mut n: usize) -> Self {
        const PLACES: usize = 4096;
        let mut square = (&ratio.num << PLACES) / (&ratio.den * pow10(ratio.scale));
        let mut power = BigInt::one() << PLACES;
        while n > 0 {
            if n % 2 == 1 {
                power = (power * &square) >> PLACES;
            }
            n /= 2;
            if n > 0 {
                square = (&square * &square) >> PLACES;
            }
        }
        Number { num: &self.num * power, den: &self.den << PLACES, scale: self.scale }
    }

    pub fn compare(&self, other: &Self) -> Ordering {
        let left = &self.num * &other.den * pow10(other.scale);
        left.cmp(&(&other.num * &self.den * pow10(self.scale)))
    }
}

impl std::fmt::Display for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.is_fraction() {
            return write!(f, "{}/{}", self.num, self.den);
        }
        if self.scale == 0 {
            return write!(f, "{}", self.num);
        }
        // Only ASCII digits, so the byte positions are safe.
        let digits = self.num.magnitude().to_string();
        let zeros = (self.scale + 1).saturating_sub(digits.len());
        let digits = "0".repeat(zeros) + &digits;
        let (whole, part) = digits.split_at(digits.len() - self.scale);
        let part = part.trim_end_matches('0');
        let sign = if self.num.sign() == Sign::Minus { "-" } else { "" };
        write!(f, "{sign}{whole}{}{part}", if part.is_empty() { "" } else { "." })
    }
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Reads a number typed for the parameter `name`. The second value says which reading was
/// used where another one was possible.
pub fn parse(name: &str, text: &str) -> Result<(Number, Option<String>), String> {
    let text = text.trim();
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{name} is too long: at most {MAX_CHARS} characters."));
    }
    let bad = |why: &str| Err(format!("{name}: \"{}\" {why}", text.escape_debug()));
    const FORMS: &str = "is not one number this tool can read. Write one number such as 5, -2.5, 1/3 or 1e6.";
    let plain: String =
        text.chars().map(|c| if c == '\u{2212}' { '-' } else if c.is_whitespace() { ' ' } else { c }).collect();
    if plain.contains('%') {
        return bad(match name {
            "ratio" => "is a percentage, which could mean two things. Growth of 50% per term is the ratio 1.5; keeping 50% of each term is 0.5.",
            _ => "is a percentage. Write it as a plain number, such as 0.05 for 5%.",
        });
    }
    let (negative, body) = match plain.strip_prefix('-') {
        Some(rest) => (true, rest.trim_start()),
        None => (false, plain.strip_prefix('+').unwrap_or(&plain)),
    };
    let signed = |n: BigInt| if negative { -n } else { n };

    if let Some((over, under)) = body.split_once('/') {
        let (over, under) = (over.trim(), under.trim());
        if !digits(over) || !digits(under) {
            return bad("is not a fraction this tool can read. Write two whole numbers without separators, such as 3/2 (not 1 1/2).");
        }
        let den: BigInt = under.parse().map_err(|_| FORMS)?;
        if den.is_zero() {
            return bad("divides by zero.");
        }
        return Ok((Number::fraction(signed(over.parse().map_err(|_| FORMS)?), den), None));
    }

    let (mantissa, exponent) = match body.split_once(['e', 'E']) {
        None => (body, 0),
        Some((m, e)) => {
            let size = e.strip_prefix(['+', '-']).unwrap_or(e);
            match e.parse::<i64>() {
                Ok(n) if digits(size) && n.abs() <= MAX_EXPONENT => (m, n),
                _ if digits(size) => return bad("has an exponent outside -100 to 100."),
                _ => return bad(FORMS),
            }
        }
    };
    let (whole, part) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if !(part.is_empty() || digits(part)) || (whole.is_empty() && part.is_empty()) {
        return bad(FORMS);
    }
    let mut note = None;
    let mut joined = whole.to_string();
    if let Some(mark) = whole.chars().find(|c| matches!(c, ',' | ' ')) {
        let groups: Vec<&str> = whole.split(mark).collect();
        let grouped = groups.iter().all(|g| digits(g))
            && groups[0].len() <= 3
            && !groups[0].starts_with('0')
            && groups[1..].iter().all(|g| g.len() == 3);
        if !grouped || exponent != 0 {
            return if mark == ',' && groups.len() == 2 && groups.iter().all(|g| digits(g)) && !mantissa.contains('.') {
                // The suggestion keeps everything else that was typed: the sign and the exponent.
                let (sign, power) = (if negative { "-" } else { "" }, &body[mantissa.len()..]);
                let decimal = format!("{sign}{}.{}{power}", groups[0], groups[1]);
                bad(&if grouped {
                    format!("could mean two things. Write {decimal} if the comma is a decimal mark, or {sign}{}{power} if it is between thousands.", groups.concat())
                } else {
                    format!("could be a decimal or two numbers. Write one number, with a point for decimals: {decimal}")
                })
            } else {
                bad(FORMS)
            };
        }
        joined = groups.concat();
        let mark = if mark == ',' { "commas" } else { "spaces" };
        note = Some(format!(
            "{name}: {text} was read as {}{joined}{}{part}, with {mark} between thousands. Use a point for decimals.",
            if negative { "-" } else { "" },
            if part.is_empty() { "" } else { "." },
        ));
    } else if !(whole.is_empty() || digits(whole)) {
        return bad(FORMS);
    } else if exponent == 0 && part.len() == 3 && part.ends_with('0') && (1..=3).contains(&whole.len()) && !whole.starts_with('0') {
        // 1.500 is how 1500 is written in many countries, and few write a decimal with a zero at the end.
        let short = part.trim_end_matches('0');
        note = Some(format!(
            "{name}: {text} was read as {}{whole}{}{short}, with a decimal point. If you mean {whole}{part}, leave out the point.",
            if negative { "-" } else { "" },
            if short.is_empty() { "" } else { "." },
        ));
    }
    let part = part.trim_end_matches('0');
    let mut num: BigInt = format!("0{joined}{part}").parse().map_err(|_| FORMS)?;
    let mut scale = part.len() as i64 - exponent;
    if scale < 0 {
        num *= pow10(-scale as usize);
        scale = 0;
    }
    while scale > 0 && (&num % 10u8).to_u8() == Some(0) {
        num /= 10u8;
        scale -= 1;
        if num.is_zero() {
            scale = 0;
        }
    }
    Ok((Number { num: signed(num), den: BigInt::one(), scale: scale as usize }, note))
}
