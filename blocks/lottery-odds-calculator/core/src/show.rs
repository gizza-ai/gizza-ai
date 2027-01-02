//! Rounded numbers and the text of the page. Rounding is exact: long division, halves up.
use crate::{Bonus, Odds, Tier};
use gizza_ai_number_text::group;

/// num / den with this many decimals. den × 10 must fit, which holds up to 3.4e37.
fn divide(num: u128, den: u128, decimals: usize) -> String {
    let mut whole = num / den;
    let mut rest = num % den;
    let mut digits = Vec::with_capacity(decimals);
    for _ in 0..decimals {
        rest *= 10;
        digits.push((rest / den) as u8);
        rest %= den;
    }
    if rest * 2 >= den {
        match digits.iter().rposition(|d| *d < 9) {
            Some(i) => {
                digits[i] += 1;
                digits[i + 1..].fill(0);
            }
            None => {
                digits.fill(0);
                whole += 1;
            }
        }
    }
    let fraction: String = digits.iter().map(|d| char::from(b'0' + d)).collect();
    if decimals == 0 { whole.to_string() } else { format!("{whole}.{fraction}") }
}

/// N of "1 in N", without separators: whole if it is exact, else with 2 decimals, or 4
/// below 10.
pub fn one_in(ways: u128, total: u128) -> String {
    let decimals = match total / ways {
        _ if total % ways == 0 => 0,
        0..=9 => 4,
        _ => 2,
    };
    divide(total, ways, decimals)
}

/// Zeros after the point before the first other digit. num must be above 0 and below den.
fn zeros(mut num: u128, den: u128) -> usize {
    let mut count = 0;
    while num * 10 < den {
        num *= 10;
        count += 1;
    }
    count
}

/// Four significant digits, but near 100% enough to see the difference from it. Below
/// 0.000000001% with an exponent.
pub fn percent(ways: u128, total: u128) -> String {
    if ways == total {
        return "100%".into();
    }
    let num = ways * 100;
    if num < total {
        let decimals = zeros(num, total) + 4;
        if decimals > 13 {
            return exponent(&divide(num, total, decimals), decimals);
        }
        return trimmed(num, total, decimals);
    }
    let missing = (total - ways) * 100;
    let near = if missing < total { zeros(missing, total) + 2 } else { 0 };
    if near > 13 {
        return "over 99.99999999999%".into();
    }
    trimmed(num, total, near.max(if num / total >= 10 { 2 } else { 3 }))
}

fn trimmed(num: u128, den: u128, decimals: usize) -> String {
    format!("{}%", divide(num, den, decimals).trim_end_matches('0').trim_end_matches('.'))
}

/// `0.00000000001076` as `1.076e-11%`.
fn exponent(text: &str, decimals: usize) -> String {
    let digits = text.replace('.', "");
    let digits = digits.trim_start_matches('0');
    let (first, rest) = digits.split_at(1);
    let rest = rest.trim_end_matches('0');
    format!("{first}{}{rest}e-{}%", if rest.is_empty() { "" } else { "." }, decimals + 1 - digits.len())
}

/// Columns with two spaces between them; page/custom.js splits them there.
fn table(rows: &[Vec<String>]) -> String {
    let width = |i: usize| rows.iter().filter_map(|r| r.get(i)).map(|c| c.chars().count()).max().unwrap_or(0).min(80);
    let line = |r: &Vec<String>| {
        let cells: Vec<String> = r
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let w = width(i);
                if i == 0 || i == 4 { format!("{c:<w$}") } else { format!("{c:>w$}") }
            })
            .collect();
        cells.join("  ").trim_end().to_string()
    };
    rows.iter().map(line).collect::<Vec<_>>().join("\n")
}

impl Odds {
    /// `5 + 1`, or `6` in a format without a bonus.
    pub fn label(&self, t: &Tier) -> String {
        if self.bonus == Bonus::None { t.main.to_string() } else { format!("{} + {}", t.main, t.bonus) }
    }

    pub fn format_text(&self) -> String {
        let s = |n: u32| if n == 1 { "" } else { "s" };
        let (k, n) = (self.main.pick, self.main.size);
        let main = format!("you pick {k} number{} from {n}, and {k} {} drawn", s(k), if k == 1 { "is" } else { "are" });
        match self.bonus {
            Bonus::None => format!("{main}; no bonus ball"),
            Bonus::Second(p) => format!("{main}; the same with {} from a second pool of {}", p.pick, p.size),
            Bonus::Same(b) => format!("{main}; then {b} bonus ball{} from the other {}", s(b), n - k),
        }
    }

    /// The answer in one or two lines.
    pub fn headline(&self) -> String {
        let n = group(&self.total.to_string());
        let against = group(&(self.total - 1).to_string());
        let mut text = format!("Jackpot: 1 in {n} (odds of {against} to 1 against)");
        if let Some(ways) = self.any_prize {
            text += &format!("\nAny prize: 1 in {} ({})", group(&one_in(ways, self.total)), percent(ways, self.total));
        }
        text
    }

    pub fn report(&self) -> String {
        let row = |label: String, ways: u128| {
            vec![label, group(&one_in(ways, self.total)), percent(ways, self.total), group(&ways.to_string())]
        };
        let head = |first: &str| [first, "1 in", "Chance", "Ways"].map(String::from).to_vec();
        let mut rows = vec![head("Match")];
        for t in &self.tiers {
            let mut r = row(self.label(t), t.ways);
            if t.pays {
                r.push("pays".into());
            }
            rows.push(r);
        }
        let exact = if self.bonus == Bonus::None { "Exactly this many numbers:" } else { "Exactly this many main + bonus numbers:" };
        let mut blocks = vec![
            self.headline(),
            format!("Format: {}.\nPossible tickets: {}", self.format_text(), group(&self.total.to_string())),
            format!("{exact}\n{}", table(&rows)),
        ];
        if !self.main_only.is_empty() {
            let mut rows = vec![head("Main")];
            rows.extend(self.main_only.iter().map(|(m, ways)| row(m.to_string(), *ways)));
            blocks.push(format!("Exactly this many main numbers, with or without the bonus:\n{}", table(&rows)));
        }
        let mut notes: Vec<String> = self.notes.iter().map(|n| format!("Note: {n}")).collect();
        if self.any_prize.is_none() {
            notes.push("For the chance of any prize, list the tiers that pay.".into());
        }
        if !notes.is_empty() {
            blocks.push(notes.join("\n"));
        }
        blocks.join("\n\n")
    }
}
