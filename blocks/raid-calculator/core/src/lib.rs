//! Usable capacity and fault tolerance of RAID 0, 1, 5, 6, 10, 50 and 60.
//!
//! Every disk counts as the smallest one (the SNIA DDF specification wants extents of equal size).
//! Sizes are whole bytes, so the capacities are exact.
mod level;
mod parse;
mod show;

pub use level::Level;
pub use parse::{Batch, MAX_CHARS, MAX_DISKS};
use show::capacity;

pub const MAX_GROUPS: i64 = (MAX_DISKS / 3) as i64;

/// One level worked out for the disks.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub level: Level,
    /// 1 if the level has no groups. The pairs of RAID 10 are not groups here.
    pub groups: u64,
    pub disks_per_group: u64,
    pub usable: u128,
    /// Parity or mirror copies.
    pub redundancy: u128,
    /// Disks that may fail whichever they are, and with the best luck.
    pub guaranteed: u64,
    pub best_case: u64,
    pub may_fail: String,
    pub calculation: String,
    pub efficiency: f64,
}

#[derive(Clone, Debug)]
pub struct Array {
    pub disks: u64,
    /// `2 disks of 4 TB and 1 disk of 8 TB`
    pub description: String,
    pub smallest: u128,
    pub raw: u128,
    /// What the larger disks have above the smallest.
    pub unused: u128,
    mixed: bool,
}

/// A level in the comparison: possible, or the reason why not.
pub type Row = (Level, Result<Layout, String>);

pub enum Outcome {
    One(Layout),
    All(Vec<Row>),
}

pub struct Answer {
    pub array: Array,
    pub outcome: Outcome,
    pub notes: Vec<String>,
}

fn plural(n: u64, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

fn array(batches: &[Batch]) -> Array {
    let disks = batches.iter().map(|b| b.count).sum();
    let smallest = batches.iter().map(|b| b.bytes).min().unwrap_or(0);
    let raw = batches.iter().map(|b| b.bytes * u128::from(b.count)).sum();
    // A list of very many sizes would fill the screen.
    let mut parts: Vec<String> = batches.iter().take(8).map(|b| format!("{} of {}", plural(b.count, "disk"), b.size)).collect();
    if batches.len() > 8 {
        parts.push(plural(batches[8..].iter().map(|b| b.count).sum(), "other disk"));
    }
    let last = parts.pop().unwrap_or_default();
    let description = if parts.is_empty() { last } else { format!("{} and {last}", parts.join(", ")) };
    let unused = raw - smallest * u128::from(disks);
    Array { disks, description, smallest, raw, unused, mixed: unused > 0 }
}

/// The formula and its result for a valid layout.
fn layout(level: Level, a: &Array, groups: u64, size: &str) -> Layout {
    let n = a.disks;
    let (data, formula) = match level {
        Level::R0 => (n, format!("{n}")),
        Level::R1 => (1, "1".into()),
        Level::R5 => (n - 1, format!("({n} − 1)")),
        Level::R6 => (n - 2, format!("({n} − 2)")),
        Level::R10 => (n / 2, format!("{n} ÷ 2")),
        Level::R50 => (n - groups, format!("({n} − {groups})")),
        Level::R60 => (n - 2 * groups, format!("({n} − 2 × {groups})")),
    };
    let (guaranteed, best_case) = match level {
        Level::R0 => (0, 0),
        Level::R1 => (n - 1, n - 1),
        Level::R5 => (1, 1),
        Level::R6 => (2, 2),
        Level::R10 => (1, n / 2),
        Level::R50 => (1, groups),
        Level::R60 => (2, 2 * groups),
    };
    let may_fail = match level {
        Level::R0 => "none: if one disk fails, all data is lost".into(),
        Level::R1 | Level::R5 | Level::R6 => format!("any {}", plural(guaranteed, "disk")),
        Level::R10 => format!("any 1 disk, and at best {best_case} (one in each pair)"),
        Level::R50 => format!("any 1 disk, and at best {best_case} (one in each group)"),
        Level::R60 => format!("any 2 disks, and at best {best_case} (two in each group)"),
    };
    let usable = a.smallest * u128::from(data);
    Layout {
        level,
        groups,
        disks_per_group: n / groups,
        usable,
        redundancy: a.smallest * u128::from(n - data),
        guaranteed,
        best_case,
        may_fail,
        calculation: format!("{formula} × {size} = {}", capacity(usable)),
        efficiency: show::percent(usable, a.raw),
    }
}

/// The groups to use, or why the layout is not possible.
fn check(level: Level, n: u64, groups: Option<u64>) -> Result<u64, String> {
    let Some(per_group) = level.per_group() else {
        let min = level.min_disks();
        if n < min {
            return Err(format!("needs at least {min} disks; there {} {n}", if n == 1 { "is" } else { "are" }));
        }
        if level == Level::R10 && n % 2 == 1 {
            return Err(format!("needs an even number of disks for its mirrored pairs; there are {n}. Use {} or {}", n - 1, n + 1));
        }
        return Ok(1);
    };
    let Some(g) = groups else {
        return level.splits(n).next().ok_or_else(|| {
            let min = level.min_disks();
            if n < min {
                return format!("needs at least {min} disks (2 groups of {per_group}); there {} {n}", if n == 1 { "is" } else { "are" });
            }
            let fits = |m: &u64| level.splits(*m).next().is_some();
            let below = (min..n).rev().find(fits);
            let above = (n + 1..n + 4).find(fits);
            let near: Vec<String> = below.into_iter().chain(above).map(|m| m.to_string()).collect();
            format!("needs equal groups of at least {per_group} disks, and {n} disks cannot be divided like that. Use {} disks", near.join(" or "))
        });
    };
    if level.splits(n).any(|s| s == g) {
        return Ok(g);
    }
    let problem = if g < 2 {
        format!("needs at least 2 groups; with one group it is RAID {}", if level == Level::R50 { 5 } else { 6 })
    } else if n < g * per_group {
        format!("needs at least {per_group} disks in each group: {} for {g} groups; there {} {n}", g * per_group, if n == 1 { "is" } else { "are" })
    } else {
        format!("needs groups of equal size, and {n} disks cannot be divided into {g} groups")
    };
    let options: Vec<String> = level.splits(n).take(6).map(|s| s.to_string()).collect();
    Err(if options.is_empty() { problem } else { format!("{problem}. Possible with {n} disks: {} groups", options.join(", ")) })
}

/// The groups as text, empty for none.
pub fn read_groups(text: &str) -> Result<Option<i64>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let wrong = || format!("groups: \"{}\" is not a whole number. Write for example 2, or leave it empty.", gizza_ai_number_text::shorten(text, 40));
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(wrong());
    }
    text.parse().map(Some).map_err(|_| wrong())
}

/// `level` is a name such as `6`, `RAID 10` or `all`. `groups` counts for RAID 50 and 60 only.
pub fn calculate(level: &str, disks: &str, groups: Option<i64>) -> Result<Answer, String> {
    let level = Level::read(level)?;
    let parse::Disks { batches, mut notes } = parse::disks(disks)?;
    let groups = match groups {
        Some(g) if !(1..=MAX_GROUPS).contains(&g) => {
            return Err(format!("groups: {g} is not possible. Give the number of RAID 5 or RAID 6 groups in RAID 50 or 60, from 2 to {MAX_GROUPS}."))
        }
        g => g.map(|g| g as u64),
    };
    let a = array(&batches);
    let size = batches.iter().min_by_key(|b| b.bytes).map_or("", |b| &b.size);
    let outcome = match level {
        Some(level) => {
            let g = check(level, a.disks, groups).map_err(|e| {
                let hint = if a.disks == 1 { " \"6x4TB\" is 6 disks of 4 TB." } else { "" };
                format!("Not a valid layout: {} {e}.{hint}", level.name())
            })?;
            let l = layout(level, &a, g, size);
            advise(&l, &a, groups, size, &mut notes);
            Outcome::One(l)
        }
        None if a.disks == 1 => {
            return Err(format!("disks: \"{size}\" is one disk, and every RAID level needs at least 2. Write for example \"6x{size}\" for 6 disks."))
        }
        None => {
            let rows = Level::ALL.map(|level| (level, check(level, a.disks, groups).map(|g| layout(level, &a, g, size))));
            if groups.is_none() && rows.iter().any(|(_, r)| r.as_ref().is_ok_and(|l| l.groups > 1)) {
                notes.push("RAID 50 and RAID 60 are shown with the fewest groups possible. Set the number of groups to see others.".into());
            }
            Outcome::All(rows.into())
        }
    };
    mixed_notes(&a, level, size, &mut notes);
    notes.push("1 TB is 1000⁴ bytes, as on the box; 1 TiB is 1024⁴ bytes. Windows counts in TiB but writes TB, so a 4 TB disk shows as 3.64 there.".into());
    notes.push("Hot spares are not part of the array: leave them out. The real space is a little smaller, because the controller and the file system use some.".into());
    notes.push("Synology SHR, ZFS RAID-Z and Unraid use rules of their own and can give other numbers.".into());
    Ok(Answer { array: a, outcome, notes })
}

/// What someone could have meant instead.
fn advise(l: &Layout, a: &Array, groups: Option<u64>, size: &str, notes: &mut Vec<String>) {
    let n = a.disks;
    match (l.level.per_group(), groups) {
        (Some(_), None) => {
            let mut note = format!("The number of groups was not given, so the fewest possible was used: {} of {} disks.", plural(l.groups, "group"), l.disks_per_group);
            let others: Vec<String> = l.level.splits(n).skip(1).take(4)
                .map(|g| format!("{g} groups of {}: {}", n / g, capacity(layout(l.level, a, g, size).usable)))
                .collect();
            if !others.is_empty() {
                note += &format!(" Others: {}.", others.join("; "));
            }
            notes.push(note);
        }
        (None, Some(g)) => notes.push(format!("groups = {g} was not used: it only counts for RAID 50 and RAID 60.")),
        _ => {}
    }
    if l.level == Level::R1 && n >= 4 && n % 2 == 0 {
        notes.push(format!(
            "RAID 1 keeps the same data on all {n} disks. For mirrored pairs, choose RAID 10: {}.",
            capacity(layout(Level::R10, a, 1, size).usable)
        ));
    }
}

fn mixed_notes(a: &Array, level: Option<Level>, size: &str, notes: &mut Vec<String>) {
    if !a.mixed {
        return;
    }
    notes.push(format!("The disks differ in size, so each counts as the smallest, {size}. Not used: {}.", capacity(a.unused)));
    if matches!(level, None | Some(Level::R0)) {
        notes.push(format!("Linux software RAID 0 (md) also uses the rest of the larger disks, and gives up to {}.", capacity(a.raw)));
    }
    if matches!(level, None | Some(Level::R10 | Level::R50 | Level::R60)) {
        notes.push("Some controllers look for the smallest disk in each pair or group instead of the whole array, which can give more space.".into());
    }
}

/// Capacities for the fields of the result, in TB and TiB.
pub fn tb(bytes: u128) -> f64 {
    show::tb(bytes)
}

pub fn tib(bytes: u128) -> f64 {
    show::tib(bytes)
}

impl Answer {
    /// The result as text. Its first line is the answer.
    pub fn report(&self) -> String {
        let a = &self.array;
        let mut out = match &self.outcome {
            Outcome::One(l) => {
                let groups = if l.groups > 1 { format!(", in {} groups of {}", l.groups, l.disks_per_group) } else { String::new() };
                let copies = if matches!(l.level, Level::R1 | Level::R10) { "Mirror copies" } else { "Parity" };
                let mut lines = vec![
                    format!("Usable capacity: {}", capacity(l.usable)),
                    String::new(),
                    format!("Layout: {} with {}{groups} (valid)", l.level.name(), a.description),
                    format!("Disks that may fail: {}", l.may_fail),
                    format!("Raw capacity: {}", capacity(a.raw)),
                ];
                if l.redundancy > 0 {
                    lines.push(format!("{copies}: {}", capacity(l.redundancy)));
                }
                if a.unused > 0 {
                    lines.push(format!("Not used on larger disks: {}", capacity(a.unused)));
                }
                lines.push(format!("Usable part: {}% of raw", l.efficiency));
                lines.push(format!("Calculation: {}", l.calculation));
                lines.join("\n")
            }
            Outcome::All(rows) => {
                let mut lines = vec![format!("RAID levels for {}", a.description), format!("Raw capacity: {}", capacity(a.raw))];
                for (level, row) in rows {
                    lines.push(String::new());
                    match row {
                        Ok(l) => {
                            let groups = if l.groups > 1 { format!(" ({} groups of {})", l.groups, l.disks_per_group) } else { String::new() };
                            lines.push(format!("{}{groups}: {}", level.name(), capacity(l.usable)));
                            lines.push(format!("  May fail: {}", l.may_fail));
                        }
                        Err(why) => lines.push(format!("{}: not possible, {why}.", level.name())),
                    }
                }
                lines.join("\n")
            }
        };
        out += "\n\nNotes";
        for note in &self.notes {
            out += "\n- ";
            out += note;
        }
        out
    }
}

#[cfg(test)]
mod tests;
