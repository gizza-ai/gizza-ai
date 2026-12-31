//! How much paint a room or some walls need.
mod parse;
#[cfg(test)]
mod tests;

pub use parse::{MAX_CHARS, MAX_COUNT, MAX_COVERAGE, MAX_ITEMS, MAX_LENGTH, MAX_LIST_CHARS, MIN_COVERAGE, MIN_LENGTH};
use parse::{short, Can, Coverage, Item, Kind, Measurement, SQUARE_FOOT, US_GALLON};
use serde::Serialize;

pub const SURFACES: [&str; 2] = ["room", "walls"];
pub const CEILINGS: [&str; 3] = ["none", "same_paint", "separate_paint"];
pub const DEFAULT_COATS: f64 = 2.0;
pub const MAX_COATS: f64 = 10.0;
pub const MAX_EXTRA: f64 = 50.0;
/// Square metres of wall, or of ceiling, for everything together.
pub const MAX_AREA: f64 = 1e6;
/// Square feet: 3 x 7 ft and 3 x 5 ft, as at calculatorsoup.com and almanac.com.
pub const DOOR: f64 = 21.0;
pub const WINDOW: f64 = 15.0;
/// Square feet per US gallon. Sherwin-Williams, data sheet for Emerald Interior Latex
/// (11/2023): 350 - 400 sq. ft. per gallon. This is the safe end.
pub const COVERAGE_US: f64 = 350.0;
/// Square metres per litre. Valspar UK, Classic Walls & Ceilings: 10 m² per litre.
pub const COVERAGE_METRIC: f64 = 10.0;

#[derive(Default)]
pub struct Input<'a> {
    pub surface: &'a str,
    pub size: &'a str,
    pub doors: &'a str,
    pub windows: &'a str,
    pub ceiling: &'a str,
    /// Not a number (NaN) stands for text that is none.
    pub coats: Option<f64>,
    pub coverage: &'a str,
    pub can_size: &'a str,
    pub extra_percent: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Cans {
    pub can_size: String,
    pub count: u64,
}

/// One kind of paint.
#[derive(Debug, PartialEq, Serialize)]
pub struct Paint {
    /// "walls", "ceiling" or "walls and ceiling".
    pub used_for: &'static str,
    pub area_sq_ft: f64,
    pub area_sq_m: f64,
    /// For all coats, with the extra, not rounded.
    pub us_gallons: f64,
    pub liters: f64,
    pub cans: u64,
    pub other_can_sizes: Vec<Cans>,
    /// The common sizes that leave the least paint over. Empty if a can size was given.
    pub least_left_over: Vec<Cans>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Estimate {
    pub summary: String,
    pub size_read_as: String,
    pub doors_read_as: String,
    pub windows_read_as: String,
    /// Before doors and windows are subtracted.
    pub wall_area_sq_ft: f64,
    pub wall_area_sq_m: f64,
    pub openings_area_sq_ft: f64,
    pub openings_area_sq_m: f64,
    pub ceiling_area_sq_ft: f64,
    pub ceiling_area_sq_m: f64,
    /// Walls without openings, and the ceiling if it is included. One coat.
    pub area_to_paint_sq_ft: f64,
    pub area_to_paint_sq_m: f64,
    pub coats: u64,
    pub extra_percent: f64,
    pub coverage_sq_ft_per_us_gallon: f64,
    pub coverage_sq_m_per_liter: f64,
    /// All paints together.
    pub us_gallons: f64,
    pub liters: f64,
    pub can_size: String,
    pub cans: u64,
    pub paints: Vec<Paint>,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Estimate {
    pub fn report(&self) -> &str {
        &self.report
    }
}

/// To 12 significant digits, to drop floating-point noise.
fn twelve(v: f64) -> f64 {
    format!("{v:.11e}").parse().unwrap_or(v)
}

/// Rounds up, but not because of noise.
fn up(v: f64) -> f64 {
    (v * (1.0 - 1e-12)).ceil()
}

fn commas(digits: &str) -> String {
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let mut text = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(c);
    }
    if fraction.is_empty() { text } else { format!("{text}.{fraction}") }
}

/// An area or coverage: one decimal, or two of a value below 10.
fn one(v: f64) -> String {
    let places = if v < 10.0 { 2 } else { 1 };
    let step = 10_f64.powi(places);
    // The factor lifts values that floating point stores just below a half.
    let v = (twelve(v) * step * (1.0 + 2e-15)).round() / step;
    commas(&short(v))
}

/// An amount of paint, rounded up to two decimals so that it never looks like it fits in
/// fewer cans than it needs.
fn amount(v: f64) -> String {
    commas(&format!("{:.2}", up(v * 100.0) / 100.0))
}

fn plural(n: u64, word: &str) -> String {
    if n == 1 { word.to_string() } else { format!("{word}s") }
}

/// The least paint from common cans that covers `litres`, in the fewest cans.
fn least(litres: f64, is_us: bool) -> Vec<Cans> {
    // Sizes in steps: a US quart, or half a litre.
    let (step, sizes): (f64, &[(&str, u64)]) = if is_us { (US_GALLON / 4.0, &[("1 US gal", 4), ("1 US qt", 1)]) } else { (0.5, &[("10 L", 20), ("5 L", 10), ("2.5 L", 5), ("1 L", 2)]) };
    let mut steps = up(litres / step) as u64;
    // Half a litre and 1.5 L cannot be made of these.
    if !is_us && (steps == 1 || steps == 3) {
        steps += 1;
    }
    let largest = sizes[0].1;
    // Below two of the largest, try all; above, the largest are always best.
    let first = (steps / largest).saturating_sub(1);
    let left = (steps - first * largest) as usize;
    let mut best: Vec<Option<(u64, Vec<u64>)>> = vec![None; left + 1];
    best[0] = Some((0, vec![0; sizes.len()]));
    for total in 1..=left {
        for (i, (_, size)) in sizes.iter().enumerate() {
            let Some((n, counts)) = total.checked_sub(*size as usize).and_then(|t| best[t].clone()) else { continue };
            if best[total].as_ref().is_none_or(|b| n + 1 < b.0) {
                let mut counts = counts;
                counts[i] += 1;
                best[total] = Some((n + 1, counts));
            }
        }
    }
    let Some((_, mut counts)) = best.swap_remove(left) else { return Vec::new() };
    counts[0] += first;
    sizes.iter().zip(counts).filter(|(_, n)| *n > 0).map(|((name, _), count)| Cans { can_size: name.to_string(), count }).collect()
}

fn product(parts: &[Measurement]) -> f64 {
    parts.iter().map(|p| p.value).product()
}

fn times(count: u64) -> String {
    if count == 1 { String::new() } else { format!("{count} × ") }
}

/// At most five entries.
fn joined(entries: &[String]) -> String {
    let mut text = entries.iter().take(5).cloned().collect::<Vec<_>>().join("; ");
    if entries.len() > 5 {
        text += &format!("; and {} more", entries.len() - 5);
    }
    text
}

struct Openings {
    area: f64,
    largest: f64,
    read: String,
}

fn openings(field: &str, word: &str, text: &str, standard: f64, notes: &mut Vec<String>) -> Result<Openings, String> {
    let write = format!("how many standard {word}s there are, such as 2, or their sizes with units, such as 3 ft x 5 ft; 2 x 90 cm x 120 cm");
    let kind = Kind { field, wanted: 2, write: &write, allows_count: true };
    let lower = text.trim().to_lowercase();
    // "2 doors", "1 door", "none".
    let plain = [format!("{word}s"), word.to_string()].iter().find_map(|w| lower.strip_suffix(w.as_str()).map(|n| n.trim_end().to_string())).filter(|n| n.bytes().all(|b| b.is_ascii_digit()) && !n.is_empty());
    let text = plain.as_deref().unwrap_or(if matches!(lower.as_str(), "none" | "no") { "" } else { text });
    let list = parse::list(text, &kind, notes)?;
    if list.iter().filter(|(_, i)| i.parts.is_empty()).count() > 1 {
        return Err(format!("{field}: more than one number stands alone. Enter {write}."));
    }
    let (mut area, mut largest, mut read) = (0.0, 0.0_f64, Vec::new());
    for (shown, Item { count, parts }) in &list {
        let each = match &parts[..] {
            [] if *count == 0 => continue,
            [] => {
                read.push(format!("{count} standard {} of {standard} sq ft ({} m²)", plural(*count, word), one(standard * SQUARE_FOOT)));
                if *count > 10 {
                    notes.push(format!("{field}: {count} was read as the number of {word}s. If it is an area, write {count} sq ft."));
                }
                standard * SQUARE_FOOT
            }
            [a] if a.is_area => {
                read.push(format!("{}{}", times(*count), a.shown));
                a.value
            }
            [a, b] if !a.is_area && !b.is_area => {
                read.push(format!("{}{} × {}", times(*count), a.shown, b.shown));
                product(parts)
            }
            _ => return Err(format!("{field}: \"{shown}\" must be a width x height, or one area. Enter {write}.")),
        };
        area += each * *count as f64;
        largest = largest.max(each);
    }
    Ok(Openings { area, largest, read: if read.is_empty() { "none".into() } else { joined(&read) } })
}

/// Square metres.
struct Areas {
    walls: f64,
    /// Of one wall.
    largest: f64,
    ceiling: f64,
    read: String,
    is_metric: bool,
}

fn rooms(size: &str, notes: &mut Vec<String>) -> Result<Areas, String> {
    let write = "length x width x height of the room, such as 12 ft x 15 ft x 8 ft";
    let list = parse::list(size, &Kind { field: "size", wanted: 3, write, allows_count: false }, notes)?;
    if list.is_empty() {
        return Err(format!("size is missing. Enter {write}."));
    }
    let mut areas = Areas { walls: 0.0, largest: 0.0, ceiling: 0.0, read: String::new(), is_metric: true };
    let mut read = Vec::new();
    for (shown, Item { count, parts }) in &list {
        if parts.iter().any(|p| p.is_area) {
            return Err(format!("size: \"{shown}\" has an area, but the walls of a room cannot be worked out from its floor area. Enter {write}. If it is the area of the walls, set surface to walls."));
        }
        let [length, width, height] = &parts[..] else {
            let hint = match parts.len() {
                2 => " The height of the walls is missing. For single walls, set surface to walls.",
                1 => " Write 10 ft 6 in without a comma, and an x between measurements.",
                _ => " Put a semicolon between rooms.",
            };
            return Err(format!("size: \"{shown}\" has {} {}, but a room needs 3: {write}.{hint}", parts.len(), plural(parts.len() as u64, "measurement")));
        };
        if let Some(small) = parts.iter().find(|p| p.value < 0.5) {
            return Err(format!("size: {} is too small for a room in \"{shown}\". Each measurement must be at least 50 cm (20 in). Check the unit (' is feet, \" is inches).", small.shown));
        }
        let is_tallest = parts[..2].iter().all(|p| p.value < height.value);
        if height.value > 4.6 || is_tallest {
            notes.push(format!("The last measurement is the height, so this room is {} high. Check the order if that is not right.", height.shown));
        } else if height.value < 1.8 {
            notes.push(format!("The room is only {} high. Check the unit and the order: length x width x height.", height.shown));
        }
        let n = *count as f64;
        areas.walls += n * 2.0 * (length.value + width.value) * height.value;
        areas.ceiling += n * length.value * width.value;
        areas.largest = areas.largest.max(length.value.max(width.value) * height.value);
        areas.is_metric &= parts.iter().all(|p| p.is_metric);
        read.push(format!("{}{} long × {} wide × {} high", times(*count), length.shown, width.shown, height.shown));
    }
    areas.read = joined(&read);
    Ok(areas)
}

fn walls(size: &str, notes: &mut Vec<String>) -> Result<Areas, String> {
    let write = "length x height of each wall, such as 12 ft x 8 ft; 10 ft x 8 ft, or an area such as 400 sq ft";
    let list = parse::list(size, &Kind { field: "size", wanted: 2, write, allows_count: false }, notes)?;
    if list.is_empty() {
        return Err(format!("size is missing. Enter {write}."));
    }
    let mut areas = Areas { walls: 0.0, largest: 0.0, ceiling: 0.0, read: String::new(), is_metric: true };
    let mut read = Vec::new();
    for (shown, Item { count, parts }) in &list {
        let (area, text) = match &parts[..] {
            [a] if a.is_area => (a.value, a.shown.clone()),
            [a, b] if !a.is_area && !b.is_area => {
                if a.value.min(b.value) > 3.5 && a.value.max(b.value) < 10.0 {
                    notes.push(format!("\"{shown}\" was read as one wall. If it is the floor of a room, set surface to room and add the height."));
                }
                (product(parts), format!("{} × {}", a.shown, b.shown))
            }
            [_, _, _] => return Err(format!("size: \"{shown}\" has 3 measurements, but a wall has 2: {write}. For a whole room (length x width x height), set surface to room.")),
            [_] => return Err(format!("size: \"{shown}\" is one length. Enter {write}. Write 10 ft 6 in without a comma.")),
            _ => return Err(format!("size: \"{shown}\" is not a wall. Enter {write}.")),
        };
        if *count > 1 {
            notes.push(format!("\"{shown}\" was read as {count} equal walls of {text}."));
        }
        areas.walls += area * *count as f64;
        areas.largest = areas.largest.max(area);
        areas.is_metric &= parts.iter().all(|p| p.is_metric);
        read.push(format!("{}{text}", times(*count)));
    }
    areas.read = joined(&read);
    Ok(areas)
}

pub fn calculate(input: &Input) -> Result<Estimate, String> {
    let mut notes = Vec::new();
    let key = |s: &str| s.trim().chars().take(30).collect::<String>().to_lowercase().replace([' ', '-'], "_");
    let surface = key(input.surface);
    let areas = match surface.as_str() {
        "room" => rooms(input.size, &mut notes)?,
        "walls" => walls(input.size, &mut notes)?,
        "" => return Err("surface is missing. Use room (size is length x width x height) or walls (size is length x height of each wall, or an area).".into()),
        _ => return Err(format!("surface: \"{surface}\" is not possible. Use room or walls. For a ceiling alone, use walls with its length x width.")),
    };
    let ceiling = key(input.ceiling);
    if !ceiling.is_empty() && !CEILINGS.contains(&ceiling.as_str()) {
        return Err(format!("ceiling: \"{ceiling}\" is not possible. Use none, same_paint (as the walls) or separate_paint."));
    }
    let has_ceiling = matches!(ceiling.as_str(), "same_paint" | "separate_paint");
    if has_ceiling && surface == "walls" {
        return Err("ceiling: only a room has a ceiling to add. With surface walls, set ceiling to none and add the ceiling to size as length x width.".into());
    }
    let coats = input.coats.unwrap_or(DEFAULT_COATS);
    if !(1.0..=MAX_COATS).contains(&coats) || coats.fract() != 0.0 {
        return Err("coats must be a whole number from 1 to 10.".into());
    }
    let extra = input.extra_percent.unwrap_or(0.0);
    if !(0.0..=MAX_EXTRA).contains(&extra) {
        return Err("extra_percent must be a number from 0 to 50, such as 10 for 10% extra.".into());
    }
    if extra > 0.0 && extra < 1.0 {
        return Err(format!("extra_percent: {extra} could be {extra}% or {}%. Write 10 for 10%.", short(extra * 100.0)));
    }
    if extra > 1.0 && extra < 2.0 {
        return Err(format!("extra_percent: {extra} could be {extra}% or a factor of {extra}, which is {}% extra. Write 10 for 10%.", short((extra - 1.0) * 100.0)));
    }

    let is_metric = areas.is_metric;
    let area = |v: f64| {
        let (feet, metres) = (format!("{} sq ft", one(v / SQUARE_FOOT)), format!("{} m²", one(v)));
        if is_metric { (metres, feet) } else { (feet, metres) }
    };
    if areas.walls.max(areas.ceiling) > MAX_AREA * (1.0 + 1e-9) {
        return Err("size: the walls or ceilings are more than 1,000,000 m² (10,763,910 sq ft) in total, which is the limit. Check the units.".into());
    }
    let doors = openings("doors", "door", input.doors, DOOR, &mut notes)?;
    let windows = openings("windows", "window", input.windows, WINDOW, &mut notes)?;
    for (field, o) in [("doors", &doors), ("windows", &windows)] {
        if o.largest > areas.largest * (1.0 + 1e-9) {
            return Err(format!("{field}: one of {} is larger than the largest wall of {}. Check the sizes and units of both.", area(o.largest).0, area(areas.largest).0));
        }
    }
    let open = doors.area + windows.area;
    if open >= areas.walls * (1.0 - 1e-9) {
        return Err(format!("doors and windows: together they are {}, but the walls are only {}, so there is nothing left to paint. Check the sizes and units.", area(open).0, area(areas.walls).0));
    }
    if open > areas.walls / 2.0 {
        notes.push("Doors and windows are more than half of the walls. Check their sizes and units.".into());
    }

    let own = parse::coverage(input.coverage, &mut notes)?;
    let is_own = own.is_some();
    let coverage = own.unwrap_or_else(|| {
        if is_metric {
            Coverage { value: COVERAGE_METRIC, shown: format!("{COVERAGE_METRIC} m² per L"), is_us: false }
        } else {
            Coverage { value: COVERAGE_US * SQUARE_FOOT / US_GALLON, shown: format!("{COVERAGE_US} sq ft per US gal"), is_us: true }
        }
    });
    let own_can = parse::can(input.can_size, &mut notes)?;
    let is_auto = own_can.is_none();
    let can = own_can.unwrap_or_else(|| {
        if coverage.is_us { Can { litres: US_GALLON, shown: "1 US gal".into(), is_us: true } } else { Can { litres: 2.5, shown: "2.5 L".into(), is_us: false } }
    });

    let net = areas.walls - open;
    let ceiling_area = if has_ceiling { areas.ceiling } else { 0.0 };
    let jobs = match ceiling.as_str() {
        "same_paint" => vec![("walls and ceiling", net + ceiling_area)],
        "separate_paint" => vec![("walls", net), ("ceiling", ceiling_area)],
        _ => vec![("walls", net)],
    };
    let common: &[(&str, f64)] = if can.is_us { &[("1 US qt", US_GALLON / 4.0), ("1 US gal", US_GALLON), ("5 US gal", 5.0 * US_GALLON)] } else { &[("1 L", 1.0), ("2.5 L", 2.5), ("5 L", 5.0), ("10 L", 10.0)] };
    let litres = |v: f64| v * coats / coverage.value * (1.0 + extra / 100.0);
    let paints: Vec<Paint> = jobs
        .into_iter()
        .map(|(used_for, v)| {
            let l = litres(v);
            Paint {
                used_for,
                area_sq_ft: twelve(v / SQUARE_FOOT),
                area_sq_m: twelve(v),
                us_gallons: twelve(l / US_GALLON),
                liters: twelve(l),
                cans: up(l / can.litres) as u64,
                other_can_sizes: common.iter().filter(|c| c.0 != can.shown).map(|(name, size)| Cans { can_size: name.to_string(), count: up(l / size) as u64 }).collect(),
                least_left_over: if is_auto { least(l, can.is_us) } else { Vec::new() },
            }
        })
        .collect();

    let volume = |l: f64| {
        let (gallons, metric) = (format!("{} US gal", amount(l / US_GALLON)), format!("{} L", amount(l)));
        if can.is_us { format!("{gallons} ({metric})") } else { format!("{metric} ({gallons})") }
    };
    let cans = |n: u64| format!("{} {} of {}", commas(&n.to_string()), plural(n, "can"), can.shown);
    let listed = |list: &[Cans]| list.iter().map(|c| format!("{} × {}", commas(&c.count.to_string()), c.can_size)).collect::<Vec<_>>();
    let with_extra = if extra > 0.0 { format!(", with {}% extra", short(extra)) } else { String::new() };
    let for_coats = format!("for {coats} {}{with_extra}", plural(coats as u64, "coat"));
    let to_paint = area(net + ceiling_area);
    let what = if paints.len() == 1 { paints[0].used_for } else { "walls and ceiling" };

    let needs: Vec<String> = paints.iter().map(|p| {
        let on = if paints.len() > 1 { format!(" for the {}", p.used_for) } else { String::new() };
        format!("{}{on}, so buy {}", volume(p.liters), cans(p.cans))
    }).collect();
    let summary = format!(
        "You need {}. That is for {coats} {} on {} of {what}{with_extra}, at {} per coat{}. Size read as: {}. Doors: {}. Windows: {}.",
        needs.join("; and "), plural(coats as u64, "coat"), to_paint.0, coverage.shown, if is_own { "" } else { " (a usual value; check the label)" }, areas.read, doors.read, windows.read,
    );

    let mut report = String::new();
    for p in &paints {
        let on = if paints.len() > 1 { format!(" for the {}", p.used_for) } else { String::new() };
        report += &format!("Paint{on}: {} {for_coats}\nBuy: {}\n", volume(p.liters), cans(p.cans));
        let others = listed(&p.other_can_sizes);
        report += &format!("Or: {}\n", others.join(", or "));
        let bought: f64 = p.least_left_over.iter().filter_map(|c| common.iter().find(|s| s.0 == c.can_size).map(|s| s.1 * c.count as f64)).sum();
        if bought > 0.0 && bought < p.cans as f64 * can.litres * (1.0 - 1e-9) && p.least_left_over.len() > 1 {
            report += &format!("Least left over: {}\n", listed(&p.least_left_over).join(" + "));
        }
        report.push('\n');
    }
    let both = |v: f64| { let (a, b) = area(v); format!("{a} ({b})") };
    report += &format!("- {}: {}\n- Walls: {}", if surface == "room" { "Room" } else { "Size" }, areas.read, both(areas.walls));
    for (name, o) in [("Doors", &doors), ("Windows", &windows)] {
        if o.area > 0.0 {
            report += &format!("\n- {name}: minus {}, for {}", area(o.area).0, o.read);
        }
    }
    if open == 0.0 {
        report += "\n- Doors and windows: nothing subtracted";
    }
    if has_ceiling {
        report += &format!("\n- Ceiling: {}", both(ceiling_area));
    }
    report += &format!("\n- To paint: {}, each coat", both(net + ceiling_area));
    let (us, metric) = (coverage.value * US_GALLON / SQUARE_FOOT, coverage.value);
    let converted = if coverage.shown.starts_with(&format!("{} m² per L", short(metric))) { format!("{} sq ft per US gal", one(us)) } else { format!("{} m² per L", one(metric)) };
    report += &format!("\n- Coverage: {} ({converted}) per coat{}", coverage.shown, if is_own { "" } else { ", a usual value. Check the label of your paint" });
    let mut seen = Vec::new();
    notes.retain(|n| !seen.contains(n) && { seen.push(n.clone()); true });
    if notes.len() > 10 {
        let more = notes.len() - 10;
        notes.truncate(10);
        notes.push(format!("And {more} more notes like these."));
    }
    if !notes.is_empty() {
        report += "\n\nNotes";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }

    let feet = |v: f64| twelve(v / SQUARE_FOOT);
    let total: f64 = litres(net + ceiling_area);
    Ok(Estimate {
        summary,
        size_read_as: areas.read,
        doors_read_as: doors.read,
        windows_read_as: windows.read,
        wall_area_sq_ft: feet(areas.walls),
        wall_area_sq_m: twelve(areas.walls),
        openings_area_sq_ft: feet(open),
        openings_area_sq_m: twelve(open),
        ceiling_area_sq_ft: feet(ceiling_area),
        ceiling_area_sq_m: twelve(ceiling_area),
        area_to_paint_sq_ft: feet(net + ceiling_area),
        area_to_paint_sq_m: twelve(net + ceiling_area),
        coats: coats as u64,
        extra_percent: extra,
        coverage_sq_ft_per_us_gallon: twelve(us),
        coverage_sq_m_per_liter: twelve(metric),
        us_gallons: twelve(total / US_GALLON),
        liters: twelve(total),
        can_size: can.shown,
        cans: paints.iter().map(|p| p.cans).sum(),
        paints,
        notes,
        report,
    })
}

/// A plain number from text, with or without a percent sign: None if empty, NaN if it is none.
pub fn number(text: &str) -> Option<f64> {
    let text = text.trim();
    let text = text.strip_suffix('%').map_or(text, str::trim_end);
    let is_plain = text.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-'));
    (!text.is_empty()).then(|| text.parse().ok().filter(|_| is_plain).unwrap_or(f64::NAN))
}
