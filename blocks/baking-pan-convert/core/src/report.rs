//! The result as text.
use crate::amounts::Line;
use crate::number::{handy, show};
use crate::pan::Pan;
use crate::words::Unit;
use crate::{rounded, AS_IS};
use gizza_ai_number_text::{group, plain};

/// Of a factor: 1.0874, 0.54701
pub const DIGITS: usize = 5;

pub fn as_is(factor: f64) -> bool {
    (factor - 1.0).abs() <= AS_IS + 1e-9
}

fn tidy(value: f64, decimals: usize) -> String {
    group(&plain(rounded(value, decimals), 12))
}

/// `3.5% more`
fn difference(ratio: f64) -> String {
    let percent = (ratio - 1.0) * 100.0;
    let size = tidy(percent.abs(), 1);
    match (size.as_str(), percent > 0.0) {
        ("0", _) => "less than 0.1% off".into(),
        (_, true) => format!("{size}% more"),
        _ => format!("{size}% less"),
    }
}

fn headline(factor: f64) -> String {
    let shown = show(factor, DIGITS);
    if (factor - 1.0).abs() < 1e-9 {
        return "Use the recipe as it is\nBoth are the same size.".into();
    }
    if as_is(factor) {
        return format!("Use the recipe as it is\nThe exact factor is {shown} ({}).", difference(factor));
    }
    let fraction = handy(factor).map(|(text, near)| {
        if (near / factor - 1.0).abs() < 1e-9 {
            if text == shown { String::new() } else { format!("\nThat is {text}.") }
        } else {
            format!("\nAbout {text}, which is {}.", difference(near / factor))
        }
    });
    format!("Multiply by {shown}{}", fraction.unwrap_or_default())
}

fn describe(pan: &Pan) -> String {
    let shape = match pan.shape_name() {
        "round" => "round (diameter)",
        other => other,
    };
    let depth = pan.depth.map(|(d, u)| format!(", {} {} deep", show(d, 6), u.name())).unwrap_or_default();
    let pans = if pan.count > 1 { format!("{} pans, each ", pan.count) } else { String::new() };
    let times = |one: f64, all: f64, unit: &str| {
        if pan.count > 1 { format!("{} × {} = {} {unit}", pan.count, tidy(one, 2), tidy(all, 2)) } else { format!("{} {unit}", tidy(all, 2)) }
    };
    let (one, all) = (pan.area(), pan.total_area());
    let area = if pan.unit == Unit::In {
        format!("{} ({} cm²)", times(one / 6.4516, all / 6.4516, "sq in"), tidy(all, 1))
    } else {
        format!("{} ({} sq in)", times(one, all, "cm²"), tidy(all / 6.4516, 1))
    };
    let volume = pan.volume().map(|v| format!("\n  Volume to the rim: {} cu in ({} ml)", tidy(v / 16.387064, 1), tidy(v, 0))).unwrap_or_default();
    format!("{pans}{} {shape}{depth}\n  Area: {area}{volume}", pan.size())
}

pub fn text(from: &Pan, to: &Pan, area: f64, volume: Option<f64>, lines: &[Option<Line>], notes: &mut Vec<String>) -> String {
    let factor = volume.unwrap_or(area);
    let mut out = vec![headline(factor), String::new()];
    out.push(format!("Recipe pan: {}", describe(from)));
    out.push(format!("Your pan: {}", describe(to)));
    let metric = from.unit != Unit::In && to.unit != Unit::In;
    let (size, unit) = if metric { (1.0, "cm²") } else { (6.4516, "sq in") };
    out.push(format!("Factor by area: {} ÷ {} {unit} = {}", tidy(to.total_area() / size, 2), tidy(from.total_area() / size, 2), show(area, DIGITS)));
    if let (Some(v), Some(t), Some(f)) = (volume, to.volume(), from.volume()) {
        let (size, unit, digits) = if metric { (1.0, "ml", 0) } else { (16.387064, "cu in", 1) };
        out.push(format!("Factor by volume (used): {} ÷ {} {unit} = {}", tidy(t / size, digits), tidy(f / size, digits), show(v, DIGITS)));
    }
    if lines.iter().flatten().next().is_some() {
        out.extend([String::new(), format!("Amounts × {}:", show(factor, DIGITS))]);
        out.extend(lines.iter().map(|line| match line {
            None => String::new(),
            Some(l) => match &l.note {
                Some(note) if l.scaled => format!("{}  [{note}]", l.output),
                Some(note) => format!("{}  [not scaled: {note}]", l.output),
                None => l.output.clone(),
            },
        }));
    }
    add_notes(from, to, volume.is_some(), lines, notes);
    out.extend([String::new(), "Notes:".into()]);
    out.extend(notes.iter().map(|n| format!("- {n}")));
    out.join("\n")
}

fn add_notes(from: &Pan, to: &Pan, by_volume: bool, lines: &[Option<Line>], notes: &mut Vec<String>) {
    let lines = || lines.iter().flatten();
    let skipped = lines().filter(|l| !l.scaled).count();
    if skipped > 0 {
        notes.push(format!("Not scaled: {skipped} of {} lines in the list. The reason is next to each one.", lines().count()));
    }
    if lines().any(|l| l.egg) {
        notes.push("Eggs are not rounded. For a part of an egg, beat it and weigh or measure the part you need; a large egg without its shell is about 50 g.".into());
    }
    match (from.depth_cm(), to.depth_cm()) {
        (Some(f), Some(t)) if by_volume => {
            let same = (t / f - 1.0).abs() < 1e-9;
            notes.push(if same {
                "Both pans are equally deep, so area and volume give the same factor and the batter is as deep as before.".into()
            } else {
                format!("Scaled by volume, so your pan gets as full as the recipe pan and the batter is {} times as deep. To keep the batter as deep as before, leave both depths out.", show(t / f, 3))
            });
        }
        (None, None) => notes.push("Scaled by area, so the batter is as deep as before. Check that your pan is deep enough.".into()),
        _ => notes.push("Scaled by area, so the batter is as deep as before. Only one pan has a depth, so it was not used; to scale by volume, give both.".into()),
    }
    notes.push("The baking time is not calculated. Start checking early, as it can change with the pan.".into());
}
