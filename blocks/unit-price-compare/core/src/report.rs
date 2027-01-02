//! The result as text: the answer first, then a table for each kind, then the notes.
use crate::units::Currency;
use crate::{Group, Outcome, Ranked};

pub fn money(amount: &str, currency: Option<Currency>) -> String {
    match currency {
        None => amount.to_string(),
        Some(c) if c.is_sign() => format!("{}{amount}", c.shown),
        Some(c) => format!("{amount} {}", c.shown),
    }
}

fn title(offer: &Ranked) -> String {
    match &offer.name {
        Some(name) => format!("{name}: {}", offer.read_as),
        None => offer.read_as.clone(),
    }
}

fn and(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

fn answer(group: &Group, currency: Option<Currency>, several: bool) -> String {
    let price = |o: &Ranked| format!("{} per {}", money(&o.shown_unit_price, currency), group.per);
    let best = &group.offers[0];
    let by = if several { format!(" by {}", kind(group)) } else { String::new() };
    if group.offers.len() == 1 {
        return format!("Only one offer{by}: {}, {}. There is nothing to compare it with.", title(best), price(best));
    }
    let ties = group.best.len();
    let mut text = if ties > 1 {
        // The same words twice do not say which offers they are.
        let names: Vec<String> = group.offers[..ties].iter().map(|o| format!("offer {} ({})", o.offer, title(o))).collect();
        format!("Tie{by}: {} cost the same, {}.", and(&names), price(best))
    } else {
        format!("Best price{by}: {}, {}.", title(best), price(best))
    };
    let rest = &group.offers[ties..];
    if let Some(next) = rest.first() {
        text += &format!("\nThat is {}% cheaper than {}, {}", next.shown_percent, title(next), price(next));
        match rest.last() {
            Some(last) if last.rank != next.rank => text += &format!(", and {}% cheaper than the most expensive.", last.shown_percent),
            _ => text.push('.'),
        }
    }
    text
}

fn kind(group: &Group) -> String {
    match group.kind {
        "weight" | "volume" => group.kind.to_string(),
        things => format!("number of {things}"),
    }
}

fn table(group: &Group, currency: Option<Currency>) -> String {
    let mut rows = vec![["Rank".to_string(), "Offer".into(), format!("Per {}", group.per), "Best is cheaper by".into()]];
    for o in &group.offers {
        let percent = if o.rank == 1 { "best".into() } else { format!("{}%", o.shown_percent) };
        rows.push([o.rank.to_string(), title(o), money(&o.shown_unit_price, currency), percent]);
    }
    let width = |c: usize| rows.iter().map(|r| r[c].chars().count()).max().unwrap_or(0).min(150);
    let widths = [width(0), width(1), width(2)];
    let line = |r: &[String; 4]| format!("{:<a$}  {:<b$}  {:<c$}  {}", r[0], r[1], r[2], r[3], a = widths[0], b = widths[1], c = widths[2]);
    rows.iter().map(line).collect::<Vec<_>>().join("\n")
}

pub fn text(outcome: &Outcome, currency: Option<Currency>) -> String {
    let several = outcome.groups.len() > 1;
    let answers: Vec<String> = outcome.groups.iter().map(|g| answer(g, currency, several)).collect();
    let mut blocks = vec![answers.join("\n")];
    blocks.extend(outcome.groups.iter().filter(|g| g.offers.len() > 1).map(|g| table(g, currency)));
    if !outcome.notes.is_empty() {
        blocks.push(format!("Notes\n{}", outcome.notes.iter().map(|n| format!("- {n}")).collect::<Vec<_>>().join("\n")));
    }
    blocks.join("\n\n")
}
