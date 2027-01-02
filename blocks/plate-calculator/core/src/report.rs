//! The result as text.
use crate::{AtHand, Load, Outcome, Steps};
use gizza_ai_number_text::plain;

fn side(load: &Load) -> String {
    if load.each_side.is_empty() {
        return "Each side: no plates, only the bar".into();
    }
    let plates: u32 = load.each_side.iter().map(|s| s.count).sum();
    let parts: Vec<String> = load
        .each_side
        .iter()
        .flat_map(|s| {
            let weight = plain(s.weight, 12);
            // 25 + 25 + 10, as on the bar; a long row is easier to count as 12 × 25.
            if plates <= 8 { vec![weight; s.count as usize] } else if s.count == 1 { vec![weight] } else { vec![format!("{} × {weight}", s.count)] }
        })
        .collect();
    format!("Each side: {} {}", parts.join(" + "), load.plate_unit)
}

fn total(o: &Outcome, total: Steps) -> String {
    format!("{} ({})", total.show(o.main), total.show(o.main.other()))
}

fn base(o: &Outcome) -> String {
    let default = if o.default_bar { " (standard, as none was given)" } else { "" };
    let bar = if o.bar.exact.milli == 0 { "No bar weight".to_string() } else { format!("Bar {}{default}", o.bar.exact.show()) };
    if o.collar_each.exact.milli == 0 { bar } else { format!("{bar} + 2 collars of {}", o.collar_each.exact.show()) }
}

fn with_plates(o: &Outcome, load: &Load) -> String {
    if load.side.milli == 0 { base(o) } else { format!("{} + 2 × {} of plates", base(o), load.side.show()) }
}

fn at_hand(set: &[AtHand]) -> String {
    let join = |parts: Vec<String>| match &parts[..] {
        [rest @ .., last] if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => parts.concat(),
    };
    let unit = set.first().map_or("", |p| p.unit);
    if set.iter().all(|p| p.pairs.is_none()) {
        return format!("Plates to choose from: any number of {} {unit}", join(set.iter().map(|p| plain(p.weight, 12)).collect()));
    }
    let pairs = set.iter().map(|p| {
        let n = p.pairs.unwrap_or(0);
        format!("{n} {} of {}", if n == 1 { "pair" } else { "pairs" }, plain(p.weight, 12))
    });
    format!("Plates to choose from: {} {unit}", join(pairs.collect()))
}

pub fn text(o: &Outcome) -> String {
    let mut blocks = Vec::new();
    if let Some(load) = &o.load {
        blocks.push(format!("{}\nTotal: {}", side(load), total(o, load.total)));
        blocks.push(with_plates(o, load));
    } else if let Some(target) = o.target {
        blocks.push(format!("{} cannot be loaded exactly with these plates.", target.exact.show()));
        let off = |load: &Load, word: &str| format!("{} {word}", Steps(load.off.0.abs()).show(o.main));
        if let Some(load) = &o.nearest_below {
            blocks.push(format!("Nearest below: {}, {}\n{}", total(o, load.total), off(load, "less"), side(load)));
        }
        blocks.push(match &o.nearest_above {
            Some(load) => format!("Nearest above: {}, {}\n{}", total(o, load.total), off(load, "more"), side(load)),
            None => "Nearest above: none, because all the plates are on the bar already.".into(),
        });
        blocks.push(base(o));
    }
    if !o.plates_at_hand.is_empty() {
        let last = blocks.pop().unwrap_or_default();
        blocks.push(format!("{last}\n{}", at_hand(&o.plates_at_hand)));
    }
    if !o.notes.is_empty() {
        blocks.push(format!("Notes\n{}", o.notes.iter().map(|n| format!("- {n}")).collect::<Vec<_>>().join("\n")));
    }
    blocks.join("\n\n")
}
