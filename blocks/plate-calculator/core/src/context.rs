//! Puts the fields together. Mostly about units: a number without one is either clear from the
//! other fields, and then a note says so, or it is refused.
use crate::field::{self, Raw, Target};
use crate::list::{self, List};
use crate::units::{thousandths, Unit, Weight};
use crate::{limit, Input, MAX_TOTAL_KG, MAX_TOTAL_LB};

pub struct Setup {
    pub target: Option<Weight>,
    pub bar: Weight,
    pub default_bar: bool,
    pub collar: Weight,
    /// Weight in thousandths and how many: on one side, or pairs at hand (None: any number).
    pub items: Vec<(i64, Option<u32>)>,
    pub plate_unit: Unit,
    pub notes: Vec<String>,
}

const KG_PLATES: [i64; 7] = [25_000, 20_000, 15_000, 10_000, 5_000, 2_500, 1_250];
const LB_PLATES: [i64; 6] = [45_000, 35_000, 25_000, 10_000, 5_000, 2_500];

fn which(field: &str, number: i64, why: &str) -> String {
    let n = thousandths(number);
    format!("{field}: is {n} in kg or in lb? {why} Write {n} kg or {n} lb.")
}

/// Only in gyms with plates in lb, or only in those with plates in kg.
fn typical(milli: i64) -> Option<Unit> {
    match milli {
        35_000 | 45_000 | 55_000 | 100_000 => Some(Unit::Lb),
        15_000 | 20_000 => Some(Unit::Kg),
        _ => None,
    }
}

fn bar_hint(milli: i64) -> Option<Unit> {
    match milli {
        0 => None,
        1..=25_000 => Some(Unit::Kg),
        _ => Some(Unit::Lb),
    }
}

pub fn read(input: &Input) -> Result<Setup, String> {
    let mut notes = Vec::new();
    for (name, text) in [("Target", input.target), ("Bar", input.bar), ("Collars", input.collars)] {
        if text.chars().count() > field::MAX_FIELD {
            return Err(format!("{name}: the text is longer than {} characters. Write one weight, such as 20 kg.", field::MAX_FIELD));
        }
    }
    for (name, text) in [("Loaded", input.loaded), ("Plates", input.plates)] {
        if text.chars().count() > list::MAX_LIST {
            return Err(format!("{name}: the list is longer than {} characters. Write each size once, such as 2x20, 1x10.", list::MAX_LIST));
        }
    }
    let mut target_text = field::tidy(input.target, &["target", "target weight", "weight"], &mut notes);
    let mut loaded_text = field::tidy(input.loaded, &["loaded", "plates", "plates per side", "plates on each side", "per side", "each side"], &mut notes);
    let bar_text = field::tidy(input.bar, &["bar", "bar weight"], &mut notes);
    let collar_text = field::tidy(input.collars, &["collars", "collar"], &mut notes);
    let plates_text = field::tidy(input.plates, &["plates", "plates at hand", "pairs"], &mut notes);

    for text in [&mut target_text, &mut loaded_text] {
        if text.eq_ignore_ascii_case("none") {
            text.clear();
        }
    }
    if target_text.is_empty() == loaded_text.is_empty() {
        return Err(if target_text.is_empty() {
            "Enter a target weight, such as 100 kg, or the plates that are loaded on one side, such as 25, 15 kg.".into()
        } else {
            "Fill in target or loaded, not both. Target gives the plates for a weight; loaded gives the weight of the plates on one side.".into()
        });
    }
    if !loaded_text.is_empty() && !plates_text.is_empty() {
        return Err("Plates at hand are only used with a target. Leave them empty to add up what is loaded on the bar.".into());
    }

    let target = if target_text.is_empty() { None } else { Some(field::target(&target_text, &mut notes)?) };
    let bar = if bar_text.is_empty() { None } else { Some(field::bar(&bar_text, &mut notes)?) };
    let collar = if collar_text.is_empty() { None } else { Some(field::collar(&collar_text, &mut notes)?) };
    let list = if !loaded_text.is_empty() {
        // "25 + 10 per side" says what the field is for anyway.
        let lower = loaded_text.to_lowercase();
        let end = [" on each side", " per side", " each side", " a side"].iter().find_map(|s| lower.strip_suffix(s)).map(str::to_string);
        Some(list::read(&end.unwrap_or(loaded_text), "Loaded", false, &mut notes)?)
    } else if !plates_text.is_empty() {
        let list = list::read(&plates_text, "Plates", true, &mut notes)?;
        list::check_set(&list, "Plates")?;
        Some(list)
    } else {
        None
    };

    let target_unit = match &target {
        Some(Target::Weight(raw)) => raw.unit,
        _ => None,
    };
    let list_unit = list.as_ref().and_then(|l| l.unit);
    let collar_unit = collar.and_then(|c| c.0.unit);
    // A number without a unit takes that of the bar, then that of the other fields.
    let unit = bar
        .and_then(|b| b.unit)
        .or(target_unit)
        .or(list_unit)
        .or(collar_unit)
        .or(bar.and_then(|b| bar_hint(b.milli)))
        .or(list.as_ref().filter(|l| l.items.iter().any(|i| typical(i.milli) == Some(Unit::Lb))).map(|_| Unit::Lb))
        .unwrap_or(Unit::Kg);
    let mut bare: Vec<&str> = Vec::new();

    let target = match target {
        None => None,
        Some(Target::Plates(n)) => Some(plates_target(n, &target_text, unit, bar, collar.map(|c| c.0), &mut notes)?),
        Some(Target::Weight(raw)) => Some(target_weight(raw, unit, &mut bare)?),
    };

    let default_bar = bar.is_none();
    let bar = match bar {
        None => {
            if let (Some(t), Some(l)) = (target_unit, list_unit) {
                if t != l {
                    return Err(format!("The target is in {} and the plates are in {}, so the bar is not clear. Write its weight: 20 kg or 45 lb for a standard bar.", t.name(), l.name()));
                }
            }
            Weight { milli: unit.pick(20_000, 45_000), unit }
        }
        Some(raw) => {
            if raw.unit.is_none() && raw.milli > 0 {
                if bar_hint(raw.milli) != Some(unit) {
                    return Err(which("Bar", raw.milli, &format!("The other numbers are in {}.", unit.name())));
                }
                bare.push("bar");
            }
            ranged(raw, unit, (0, 0), (100, 220), "Bar")?
        }
    };

    let collar = match collar {
        None => Weight { milli: 0, unit },
        Some((raw, each)) => {
            if raw.unit.is_none() && raw.milli > 0 {
                if raw.milli == 2_500 && unit == Unit::Lb {
                    return Err(which("Collars", raw.milli, "Competition collars are 2.5 kg each, and the other numbers are in lb."));
                }
                bare.push("collars");
            }
            let weight = ranged(raw, unit, (0, 0), (10, 22), "Collars")?;
            if !each && weight.steps() > (Weight { milli: 2_500, unit: Unit::Kg }).steps() {
                let half = Weight { milli: weight.milli / 2, unit: weight.unit };
                return Err(format!("Collars: is {0} one collar or the pair? Write \"{0} each\", or {1} if the pair is {0}.", weight.show(), half.show()));
            }
            weight
        }
    };

    let (items, plate_unit) = match &list {
        None => {
            let sizes: &[i64] = if bar.unit == Unit::Kg { &KG_PLATES } else { &LB_PLATES };
            (sizes.iter().map(|w| (*w, None)).collect(), bar.unit)
        }
        Some(list) => plates(list, unit, &mut bare, &input_name(input))?,
    };
    if !bare.is_empty() {
        let names = match &bare[..] {
            [one] => format!("The {one}"),
            [rest @ .., last] => format!("The {} and the {last}", rest.join(", the ")),
            [] => String::new(),
        };
        let other = unit.other();
        let verb = if bare.len() == 1 && !matches!(bare[0], "collars" | "plates") { "has no unit and was" } else { "have no unit and were" };
        notes.push(format!("{names} {verb} read in {}. If you mean {1}, write {1} after the number.", unit.name(), other.name()));
    }
    Ok(Setup { target, bar, default_bar, collar, items, plate_unit, notes })
}

fn input_name(input: &Input) -> &'static str {
    if input.loaded.trim().is_empty() { "Plates" } else { "Loaded" }
}

fn ranged(raw: Raw, unit: Unit, min: (i64, i64), max: (i64, i64), name: &str) -> Result<Weight, String> {
    let weight = Weight { milli: raw.milli, unit: raw.unit.unwrap_or(unit) };
    if weight.milli < weight.unit.pick(min.0, min.1) || weight.milli > 1000 * weight.unit.pick(max.0, max.1) {
        let least = thousandths(weight.unit.pick(min.0, min.1));
        return Err(format!("{name}: {} is out of range. It can be {least} to {} kg or {least} to {} lb.", weight.show(), max.0, max.1));
    }
    Ok(weight)
}

fn target_weight(raw: Raw, unit: Unit, bare: &mut Vec<&str>) -> Result<Weight, String> {
    if raw.unit.is_none() {
        // 135, 185, 225 and so on are what 45 lb and 25 lb plates give. In kg few people lift over 200.
        if unit == Unit::Kg && (raw.milli > 200_000 || matches!(raw.milli, 135_000 | 185_000)) {
            return Err(which("Target", raw.milli, "Without a unit, a number like this is mostly in lb."));
        }
        bare.push("target");
    }
    let weight = Weight { milli: raw.milli, unit: raw.unit.unwrap_or(unit) };
    if weight.milli > limit(weight.unit).milli {
        return Err(format!("Target: {} is more than the limit of {MAX_TOTAL_KG} kg or {MAX_TOTAL_LB} lb.", weight.show()));
    }
    Ok(weight)
}

/// Gym talk: so many of the big plates on each side of a standard bar.
fn plates_target(n: u32, text: &str, unit: Unit, bar: Option<Raw>, collar: Option<Raw>, notes: &mut Vec<String>) -> Result<Weight, String> {
    let weight = |u: Unit| Weight { milli: u.pick(20_000, 45_000) * (1 + 2 * i64::from(n)), unit: u };
    let (here, there) = (weight(unit), weight(unit.other()));
    if bar.is_some_and(|b| b.milli != unit.pick(20_000, 45_000)) || collar.is_some_and(|c| c.milli > 0) {
        return Err(format!("Target: \"{text}\" means {} or {} on a standard bar without collars. With your bar or collars it is not clear, so write the weight.", weight(Unit::Lb).show(), weight(Unit::Kg).show()));
    }
    let (big, name) = (unit.pick(20, 45), unit.name());
    let plates = if n == 1 { "one plate".to_string() } else { format!("{n} plates") };
    notes.push(format!("\"{text}\" was read as {}: {plates} of {big} {name} on each side of a {big} {name} bar. In {} gyms it means {}; write that if you mean it.", here.show(), unit.other().name(), there.show()));
    Ok(here)
}

type Items = (Vec<(i64, Option<u32>)>, Unit);

fn plates(list: &List, unit: Unit, bare: &mut Vec<&str>, name: &str) -> Result<Items, String> {
    if list.unit.is_none() {
        if let Some(odd) = list.items.iter().find(|i| typical(i.milli).is_some_and(|u| u != unit)) {
            let n = thousandths(odd.milli);
            return Err(format!("{name}: is {n} in kg or in lb? The other numbers are in {}. Write the unit at the end of the list, such as {n} kg or {n} lb.", unit.name()));
        }
        bare.push("plates");
    }
    let mut items = Vec::new();
    for (item, raw) in list.items.iter().zip(list.raw()) {
        items.push((ranged(raw, unit, (100, 100), (100, 220), name)?.milli, item.count));
    }
    if name == "Plates" {
        items.sort_by_key(|i| std::cmp::Reverse(i.0));
    }
    Ok((items, list.unit.unwrap_or(unit)))
}
