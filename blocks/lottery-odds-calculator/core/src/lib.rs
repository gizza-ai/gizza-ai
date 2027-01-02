//! Odds of every result of a lottery ticket, from the format of the lottery. Exact: all
//! counts are whole numbers (u128), and only the displayed numbers are rounded.
mod read;
mod show;
#[cfg(test)]
mod tests;

pub use read::{filled, MAX_CHARS, MAX_PAYING_CHARS};
pub use show::{one_in, percent};

pub const MAX_SIZE: u32 = 100;
pub const MAX_MAIN: u32 = 20;
/// For the picks from a second pool and for bonus balls from the main pool. With it the
/// largest count, C(100, 20) × C(100, 10) = 9.3e33, leaves room in a u128.
pub const MAX_EXTRA: u32 = 10;

/// Pick this many numbers out of 1 to `size`. Just as many are drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pool {
    pub pick: u32,
    pub size: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bonus {
    None,
    /// The player also picks numbers from a second pool.
    Second(Pool),
    /// This many extra balls are drawn from what is left of the main pool.
    Same(u32),
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    /// A field that is still needed. The page does not show this as an error.
    Missing(String),
    Invalid(String),
}

impl Problem {
    pub fn message(self) -> String {
        match self {
            Problem::Missing(m) | Problem::Invalid(m) => m,
        }
    }
}

/// Exactly `main` main numbers and exactly `bonus` bonus numbers match.
#[derive(Clone, Debug, PartialEq)]
pub struct Tier {
    pub main: u32,
    pub bonus: u32,
    pub ways: u128,
    pub pays: bool,
}

#[derive(Debug)]
pub struct Odds {
    pub main: Pool,
    pub bonus: Bonus,
    /// All tickets that can be filled in.
    pub total: u128,
    /// Every possible result, best first. The ways add up to `total`.
    pub tiers: Vec<Tier>,
    /// Exactly this many main numbers, whatever the bonus does. Empty without a bonus.
    pub main_only: Vec<(u32, u128)>,
    /// Ways of all paying tiers together, if the user listed them.
    pub any_prize: Option<u128>,
    pub notes: Vec<String>,
}

/// C(n, k), exact. Every step is itself a binomial coefficient, so the division is too.
fn choose(n: u32, k: u32) -> u128 {
    if k > n {
        return 0;
    }
    (0..k.min(n - k)).fold(1, |c, i| c * u128::from(n - i) / u128::from(i + 1))
}

/// Tickets with exactly `hits` of the `pick` drawn numbers.
fn hits(pool: Pool, hits: u32) -> u128 {
    choose(pool.pick, hits) * choose(pool.size - pool.pick, pool.pick - hits)
}

impl Bonus {
    /// Most bonus numbers that can match.
    fn most(self) -> u32 {
        match self {
            Bonus::None => 0,
            Bonus::Second(pool) => pool.pick,
            Bonus::Same(balls) => balls,
        }
    }
}

fn ways(main: Pool, bonus: Bonus, m: u32, b: u32) -> u128 {
    match bonus {
        Bonus::None => hits(main, m),
        Bonus::Second(pool) => hits(main, m) * hits(pool, b),
        // The other numbers of the ticket hit a bonus ball or one that was not drawn.
        Bonus::Same(balls) => {
            let rest = main.pick - m;
            if b > rest {
                return 0;
            }
            choose(main.pick, m) * choose(balls, b) * choose(main.size - main.pick - balls, rest - b)
        }
    }
}

pub fn calculate(main: &str, bonus: &str, extra: &str, paying: &str) -> Result<Odds, Problem> {
    let main = read::main(main)?;
    let mut notes = Vec::new();
    let bonus = read::bonus(bonus, extra, main, &mut notes)?;
    let total = choose(main.size, main.pick)
        * match bonus {
            Bonus::Second(pool) => choose(pool.size, pool.pick),
            _ => 1,
        };
    let mut tiers = Vec::new();
    for m in (0..=main.pick).rev() {
        for b in (0..=bonus.most()).rev() {
            let ways = ways(main, bonus, m, b);
            if ways > 0 {
                tiers.push(Tier { main: m, bonus: b, ways, pays: false });
            }
        }
    }
    let main_only = match bonus {
        Bonus::None => Vec::new(),
        _ => (0..=main.pick)
            .rev()
            .map(|m| (m, tiers.iter().filter(|t| t.main == m).map(|t| t.ways).sum()))
            .filter(|(_, ways)| *ways > 0)
            .collect(),
    };
    let any_prize = read::mark_paying(paying, main, bonus, &mut tiers, &mut notes)?
        .then(|| tiers.iter().filter(|t| t.pays).map(|t| t.ways).sum());
    Ok(Odds { main, bonus, total, tiers, main_only, any_prize, notes })
}
