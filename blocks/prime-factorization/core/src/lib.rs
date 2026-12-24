//! prime-factorization core: the prime powers of a whole number and the divisors that
//! follow from them. All arithmetic is exact, for every size up to 2^128 - 1.
mod factor;
mod modular;
mod parse;
mod prime;
#[cfg(test)]
mod tests;

pub use prime::PROVEN_BELOW;

pub const MAX_CHARS: usize = 200;
pub const DEFAULT_DIVISORS: f64 = 1000.0;
pub const MAX_DIVISORS: usize = 10_000;

#[derive(Debug)]
pub struct Factorization {
    pub negative: bool,
    /// The number without its sign.
    pub size: u128,
    /// Primes with exponents, smallest prime first. Empty for 1 and -1.
    pub powers: Vec<(u128, u32)>,
    pub is_prime: bool,
    pub divisor_count: u64,
    /// Decimal digits: the sum can be larger than a u128.
    pub divisor_sum: String,
    /// The sum without the number itself (the aliquot sum).
    pub proper_divisor_sum: String,
    pub totient: u128,
    /// The smallest divisors, in order, as many as asked for.
    pub divisors: Vec<u128>,
    pub notes: Vec<String>,
}

pub fn factorize(text: &str, max_divisors: f64) -> Result<Factorization, String> {
    if !(1.0..=MAX_DIVISORS as f64).contains(&max_divisors) || max_divisors.fract() != 0.0 {
        return Err(format!("The number of divisors to list must be a whole number from 1 to {MAX_DIVISORS}."));
    }
    let limit = max_divisors as usize;
    let parse::Whole { negative, size, note } = parse::parse(text)?;
    if size == 0 {
        return Err("0 has no prime factorization, and every whole number except 0 divides it. \
                    Enter a whole number other than 0."
            .to_string());
    }
    let powers = factor::factor(size).map_err(|u| unfinished(size, &u))?;
    let divisor_count = powers.iter().map(|(_, e)| u64::from(*e) + 1).product();
    let divisors = smallest_divisors(&powers, limit);

    let mut notes: Vec<String> = note.into_iter().collect();
    if size == 1 {
        notes.push("1 has no prime factors. It is neither prime nor composite.".to_string());
    }
    if negative {
        notes.push(format!(
            "A prime factorization covers positive numbers, so the minus sign is the separate factor -1. \
             The divisors, their sum and the totient are those of {size}."
        ));
    }
    if (divisors.len() as u64) < divisor_count {
        notes.push(format!(
            "Only the smallest {} of {divisor_count} divisors are listed. The largest ones are {size} divided by these.",
            divisors.len()
        ));
    }
    if powers.iter().any(|(p, _)| *p >= PROVEN_BELOW) {
        notes.push(
            "The largest prime passed the Baillie-PSW test, which no composite number is known to pass. \
             This is not a proof."
                .to_string(),
        );
    }
    Ok(Factorization {
        negative,
        size,
        is_prime: !negative && matches!(powers[..], [(_, 1)]),
        divisor_count,
        divisor_sum: decimal(&divisor_sum(&powers)),
        proper_divisor_sum: decimal(&subtract(divisor_sum(&powers), size)),
        totient: powers.iter().fold(size, |t, (p, _)| t / p * (p - 1)),
        powers,
        divisors,
        notes,
    })
}

/// The work limit was reached: what is known, and how to get the rest. No input is known
/// to get here; 1000 curves are about 25 times what the hardest numbers need on average.
fn unfinished(size: u128, u: &factor::Unfinished) -> String {
    let rest = u.rest;
    let (known, next) = if u.found.is_empty() {
        (format!("{size} is not prime, but its prime factors"), String::new())
    } else {
        let found = join(u.found.iter().map(|(p, e)| if *e == 1 { p.to_string() } else { format!("{p}^{e}") }), " × ");
        (format!("{size} = {found} × {rest}, but the prime factors of {rest}"), format!(" The factors before {rest} are prime."))
    };
    format!(
        "{known} could not be found within this tool's work limit. The result is the same every time, so \
         trying again does not help. Factor {rest} with a program that has no work limit, such as GNU factor \
         (factor {rest}).{next}"
    )
}

/// The `limit` smallest divisors. A divisor that is not among the smallest at one step
/// cannot lead to one that is later, so the list never has to grow beyond the limit.
fn smallest_divisors(powers: &[(u128, u32)], limit: usize) -> Vec<u128> {
    let mut divisors = vec![1];
    for &(p, exponent) in powers {
        let mut multiples = divisors.clone();
        for _ in 0..exponent {
            multiples.iter_mut().for_each(|d| *d *= p);
            divisors.extend(&multiples);
            // Two sorted runs: this is a merge.
            divisors.sort();
            divisors.truncate(limit);
            match divisors.last() {
                Some(largest) if divisors.len() == limit => multiples.retain(|d| d <= largest),
                _ => {}
            }
        }
    }
    divisors
}

const BASE: u128 = 1_000_000_000;

/// Base 10^9 digits, lowest first, with every digit below BASE.
fn carry(sum: Vec<u128>) -> Vec<u128> {
    let mut out = Vec::with_capacity(sum.len() + 1);
    let mut rest = 0;
    for digit in sum {
        rest += digit;
        out.push(rest % BASE);
        rest /= BASE;
    }
    while rest > 0 {
        out.push(rest % BASE);
        rest /= BASE;
    }
    out
}

/// Product of 1 + p + … + p^e. It can pass 2^128, so it is kept in base 10^9 digits.
fn divisor_sum(powers: &[(u128, u32)]) -> Vec<u128> {
    let mut total = vec![1];
    for &(p, exponent) in powers {
        let p = carry(vec![p]);
        let mut term = total.clone();
        for _ in 0..exponent {
            let mut product = vec![0; term.len() + p.len()];
            for (i, a) in term.iter().enumerate() {
                for (j, b) in p.iter().enumerate() {
                    product[i + j] += a * b;
                }
            }
            term = carry(product);
            total.resize(term.len().max(total.len()), 0);
            total.iter_mut().zip(&term).for_each(|(t, d)| *t += d);
            total = carry(total);
        }
    }
    total
}

/// a - b, for a >= b.
fn subtract(mut a: Vec<u128>, b: u128) -> Vec<u128> {
    let b = carry(vec![b]);
    let mut borrow = 0;
    for (i, digit) in a.iter_mut().enumerate() {
        let take = b.get(i).copied().unwrap_or(0) + borrow;
        borrow = u128::from(*digit < take);
        *digit = *digit + borrow * BASE - take;
    }
    a
}

fn decimal(digits: &[u128]) -> String {
    let mut digits = digits.to_vec();
    while digits.len() > 1 && digits.last() == Some(&0) {
        digits.pop();
    }
    let mut text = String::new();
    for (i, digit) in digits.iter().rev().enumerate() {
        text += &if i == 0 { digit.to_string() } else { format!("{digit:09}") };
    }
    text
}

fn join<T: ToString>(items: impl IntoIterator<Item = T>, separator: &str) -> String {
    items.into_iter().map(|i| i.to_string()).collect::<Vec<_>>().join(separator)
}

fn superscript(n: u32) -> String {
    n.to_string().bytes().filter_map(|b| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(usize::from(b - b'0'))).collect()
}

impl Factorization {
    pub fn number(&self) -> String {
        format!("{}{}", if self.negative { "-" } else { "" }, self.size)
    }

    fn product(&self, power: impl Fn(u128, u32) -> String) -> String {
        let sign = (self.negative || self.size == 1).then(|| if self.negative { "-1" } else { "1" }.to_string());
        join(sign.into_iter().chain(self.powers.iter().map(|(p, e)| power(*p, *e))), " × ")
    }

    /// "2^3 × 3^2 × 5"
    pub fn plain(&self) -> String {
        self.product(|p, e| if e == 1 { p.to_string() } else { format!("{p}^{e}") })
    }

    /// The text shown on the page.
    pub fn report(&self) -> String {
        let number = self.number();
        let mut out = if self.is_prime {
            format!("{number} is a prime number.\n")
        } else {
            format!("{number} = {}\n", self.product(|p, e| if e == 1 { p.to_string() } else { format!("{p}{}", superscript(e)) }))
        };
        if self.powers.iter().any(|(_, e)| *e > 1) {
            out += &format!("{number} = {}\n", self.product(|p, e| join((0..e).map(|_| p), " × ")));
        }
        for note in &self.notes {
            out += &format!("Note: {note}\n");
        }
        let shown = if (self.divisors.len() as u64) < self.divisor_count {
            format!("first {} of {}", self.divisors.len(), self.divisor_count)
        } else {
            self.divisor_count.to_string()
        };
        out += &format!("\nDivisors ({shown}): {}\n", join(&self.divisors, ", "));
        out += &format!(
            "Sum of divisors: {}, or {} without {} itself\n",
            self.divisor_sum, self.proper_divisor_sum, self.size
        );
        out += &format!("Euler's totient φ({}): {}", self.size, self.totient);
        if self.powers.iter().map(|(_, e)| e).sum::<u32>() > 1 {
            out += "\n\nDivision by the smallest prime, step by step:";
            let mut rest = self.size;
            for &(p, exponent) in &self.powers {
                for _ in 0..exponent {
                    out += &format!("\n{rest} ÷ {p} = {}", rest / p);
                    rest /= p;
                }
            }
        }
        out
    }
}
