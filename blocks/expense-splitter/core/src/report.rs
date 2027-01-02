//! The result as text.

use crate::{Cost, Payment, Split, MAX_NAME};

impl Split {
    pub fn name(&self, id: usize) -> &str {
        &self.people[id].name
    }

    /// `Cy pays Ann 40.00`
    pub fn payment(&self, p: &Payment) -> String {
        format!("{} pays {} {}", self.name(p.from), self.name(p.to), self.currency.money(p.amount))
    }

    /// The payments, joined by this.
    pub fn answer(&self, between: &str) -> String {
        if self.payments.is_empty() {
            return "Nobody owes anything".into();
        }
        self.payments.iter().map(|p| self.payment(p)).collect::<Vec<_>>().join(between)
    }

    fn cost(&self, c: &Cost) -> String {
        let money = |v| self.currency.money(v);
        let start = format!("{} paid {}", self.name(c.payer), money(c.amount));
        if c.amount == 0 {
            return start;
        }
        let who = if c.everyone { format!("everyone ({} people)", c.shares.len()) } else { c.shares.iter().map(|(id, _)| self.name(*id)).collect::<Vec<_>>().join(", ") };
        let (high, low) = (c.shares[0].1, c.shares[c.shares.len() - 1].1);
        let first = c.shares.iter().filter(|s| s.1 == high).count();
        let each = match c.shares.len() {
            1 => String::new(),
            _ if high == low => format!(": {} each", money(high)),
            _ if first == 1 => format!(": {} for {}, {} for each other person", money(high), self.name(c.shares[0].0), money(low)),
            _ => format!(": {} for each of the first {first}, {} for each other person", money(high), money(low)),
        };
        format!("{start}, shared by {who}{each}")
    }

    fn table(&self) -> Vec<String> {
        let repaid = !self.repayments.is_empty();
        let plain = |v| self.currency.plain(v);
        let signed = |v: i64| if v > 0 { format!("+{}", plain(v)) } else { plain(v) };
        let row = |name: &str, paid, share, gave, received, balance| {
            let mut row = vec![name.to_string(), signed(balance), plain(paid), plain(share)];
            if repaid {
                row.extend([plain(gave), plain(received)]);
            }
            row
        };
        let mut heading = vec!["Person", "Balance", "Paid", "Share"];
        if repaid {
            heading.extend(["Gave", "Received"]);
        }
        let mut rows = vec![heading.into_iter().map(String::from).collect::<Vec<_>>()];
        rows.extend(self.people.iter().map(|p| row(&p.name, p.paid, p.share, p.gave, p.received, p.balance())));
        let sum = |f: fn(&crate::Person) -> i64| self.people.iter().map(f).sum::<i64>();
        rows.push(row("Total", sum(|p| p.paid), sum(|p| p.share), sum(|p| p.gave), sum(|p| p.received), sum(|p| p.balance())));
        let widths: Vec<usize> = (0..rows[0].len()).map(|i| rows.iter().map(|r| r[i].chars().count()).max().unwrap_or(0).min(MAX_NAME)).collect();
        rows.iter()
            .map(|r| r.iter().zip(&widths).enumerate().map(|(i, (cell, w))| if i == 0 { format!("{cell:<w$}") } else { format!("  {cell:>w$}") }).collect())
            .collect()
    }

    pub fn report(&self) -> String {
        let mut out = vec![self.answer("\n"), String::new()];
        out.extend(self.table());
        out.push("Balance: + gets money back, - owes".into());
        out.extend([String::new(), format!("Total spent: {}", self.currency.money(self.total)), String::new(), "How each line was read".into()]);
        let mut read: Vec<(usize, String)> = self.costs.iter().map(|c| (c.line, self.cost(c))).collect();
        read.extend(self.repayments.iter().map(|(line, p)| (*line, format!("{} gave {} {} (repayment)", self.name(p.from), self.name(p.to), self.currency.money(p.amount)))));
        read.sort_by_key(|(line, _)| *line);
        out.extend(read.into_iter().map(|(line, text)| match self.remarks.get(&line) {
            Some(remark) => format!("Line {line} ({remark}): {text}"),
            None => format!("Line {line}: {text}"),
        }));
        if !self.notes.is_empty() {
            out.extend([String::new(), "Notes".into()]);
            out.extend(self.notes.iter().map(|n| format!("- {n}")));
        }
        out.join("\n")
    }
}
