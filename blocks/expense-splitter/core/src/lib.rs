//! Shared costs of a group: who paid what, everybody's equal share, the balances, and payments
//! that settle them. All money is counted in whole cents (or whole yen), never in floats.

use std::collections::{BTreeMap, HashMap};

mod amount;
mod names;
mod notes;
mod read;
mod report;
mod settle;

/// Longest input, in characters.
pub const MAX_CHARS: usize = 30_000;
/// Costs and repayments together.
pub const MAX_LINES: usize = 300;
pub const MAX_PEOPLE: usize = 50;
/// Characters in a name.
pub const MAX_NAME: usize = 40;
/// Largest single amount, in whole currency units.
pub const MAX_AMOUNT: i64 = 1_000_000_000;

/// How the amounts are written: the sign that was used, if any, and its decimals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Currency {
    pub sign: Option<&'static str>,
    /// 2, or 0 for a currency without cents.
    pub decimals: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub paid: i64,
    pub share: i64,
    /// Repayments handed over and received.
    pub gave: i64,
    pub received: i64,
}

impl Person {
    /// Above zero: gets money back. Below zero: owes.
    pub fn balance(&self) -> i64 {
        self.paid + self.gave - self.share - self.received
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cost {
    pub line: usize,
    /// Index in `Split::people`, as all persons below.
    pub payer: usize,
    pub amount: i64,
    /// Who shares it, and how much each of them.
    pub shares: Vec<(usize, i64)>,
    /// No names were given.
    pub everyone: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Payment {
    pub from: usize,
    pub to: usize,
    pub amount: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Split {
    pub currency: Currency,
    /// In the order in which they are first named.
    pub people: Vec<Person>,
    pub costs: Vec<Cost>,
    /// With their line numbers.
    pub repayments: Vec<(usize, Payment)>,
    /// What was bought, by line number, as far as it was written down.
    pub remarks: BTreeMap<usize, String>,
    /// What settles all balances.
    pub payments: Vec<Payment>,
    /// The sum of the costs, without repayments.
    pub total: i64,
    pub notes: Vec<String>,
}

/// Lines such as `Ann paid 90 for Ann, Bob, Cy`, `Ann paid 90 (dinner)` and `Bob gave Ann 20`, or a
/// CSV with the headings payer, amount, for and perhaps note.
pub fn split(text: &str) -> Result<Split, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The text is longer than {MAX_CHARS} characters. Split the expenses in smaller parts."));
    }
    let read = read::read(text)?;
    let names = read.people.names();
    if let [only] = names.as_slice() {
        return Err(format!("Only one person is named, {only}, so there is nobody to share with. Name the people who share, such as \"{only} paid 90 for {only}, {}\".", if *only == "Bob" { "Cy" } else { "Bob" }));
    }
    notes::check_people(&read)?;

    let mut people: Vec<Person> = names.iter().map(|n| Person { name: n.to_string(), paid: 0, share: 0, gave: 0, received: 0 }).collect();
    let mut costs = Vec::new();
    let mut repayments = Vec::new();
    for entry in &read.entries {
        match &entry.what {
            read::What::Cost(sharers) => {
                let everyone = sharers.is_none();
                let sharers = sharers.clone().unwrap_or_else(|| (0..people.len()).collect());
                let shares: Vec<(usize, i64)> = sharers.iter().copied().zip(equal_shares(entry.amount, sharers.len())).collect();
                people[entry.payer].paid += entry.amount;
                for (who, share) in &shares {
                    people[*who].share += share;
                }
                costs.push(Cost { line: entry.line, payer: entry.payer, amount: entry.amount, shares, everyone });
            }
            read::What::Repayment(to) => {
                people[entry.payer].gave += entry.amount;
                people[*to].received += entry.amount;
                repayments.push((entry.line, Payment { from: entry.payer, to: *to, amount: entry.amount }));
            }
        }
    }
    let (payments, fewest) = settle::settle(&people.iter().map(Person::balance).collect::<Vec<_>>());
    let total = costs.iter().map(|c| c.amount).sum();
    let notes = notes::notes(&read, &costs, fewest);
    let remarks = read.entries.into_iter().filter_map(|e| Some((e.line, e.remark?))).collect();
    Ok(Split { currency: read.currency, people, costs, repayments, remarks, payments, total, notes })
}

/// Shares that differ by one cent at most and add up to the amount: the first get the extra cents.
fn equal_shares(amount: i64, people: usize) -> impl Iterator<Item = i64> {
    let n = people.max(1) as i64;
    (0..n).map(move |i| amount / n + i64::from(i < amount % n))
}

/// The people in the order in which they are named, whatever the capitals.
#[derive(Default)]
struct People {
    /// For each person the spellings that were used, the first one being the name.
    spellings: Vec<Vec<String>>,
    /// For each person the lines that name them, each line once.
    lines: Vec<Vec<usize>>,
    by_key: HashMap<String, usize>,
}

impl People {
    fn add(&mut self, name: &str, line: usize) -> Result<usize, String> {
        let next = self.spellings.len();
        let id = *self.by_key.entry(names::key(name)).or_insert(next);
        if id == next {
            if next == MAX_PEOPLE {
                return Err(format!("There are more than {MAX_PEOPLE} people, and {MAX_PEOPLE} is the limit."));
            }
            self.spellings.push(Vec::new());
            self.lines.push(Vec::new());
        }
        if !self.spellings[id].iter().any(|s| s == name) {
            self.spellings[id].push(name.to_string());
        }
        if self.lines[id].last() != Some(&line) {
            self.lines[id].push(line);
        }
        Ok(id)
    }

    fn name(&self, id: usize) -> &str {
        &self.spellings[id][0]
    }

    fn names(&self) -> Vec<&str> {
        (0..self.spellings.len()).map(|i| self.name(i)).collect()
    }
}

#[cfg(test)]
mod tests;
