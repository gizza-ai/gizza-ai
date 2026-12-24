//! Ground-state electron configurations of atoms and ions of one atom.
//!
//! Atoms follow the Madelung order. Positive ions follow the textbook rule: outer s
//! and p electrons leave first, then d, then f. `exceptions` holds every atom and ion
//! for which NIST lists something else. Ions with charge 1- follow a review of
//! negative ions: Ning and Lu, J. Phys. Chem. Ref. Data 51, 021502 (2022), Table 3.
mod elements;
mod exceptions;
mod parse;
#[cfg(test)]
mod tests;

pub use parse::MAX_CHARS;

/// Subshells in the Madelung order: n + l, then n.
const FILLING: [(usize, usize); 19] = [
    (1, 0), (2, 0), (2, 1), (3, 0), (3, 1), (4, 0), (3, 2), (4, 1), (5, 0), (4, 2),
    (5, 1), (6, 0), (4, 3), (5, 2), (6, 1), (7, 0), (5, 3), (6, 2), (7, 1),
];
const LETTERS: [char; 4] = ['s', 'p', 'd', 'f'];
const NOBLE: [u8; 7] = [2, 10, 18, 36, 54, 86, 118];
/// Most electrons that can be added to a nonmetal or metal of the p block.
const MAX_NEGATIVE: i32 = 4;

/// Electrons per subshell, by n and l.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Config([[u8; 4]; 8]);

impl Config {
    /// The first `electrons` places of the Madelung order.
    fn filled(electrons: u8) -> Self {
        let mut c = Self::default();
        let mut left = electrons;
        for (n, l) in FILLING {
            let k = left.min(room(l));
            c.0[n][l] = k;
            left -= k;
        }
        c
    }

    /// The textbook rule for positive ions: valence electrons leave from the highest n
    /// first, and there from the highest l. None if they do not suffice; textbooks have
    /// no rule for the core. A full f subshell below d or p electrons counts as core.
    fn without_valence(mut self, z: u8, mut count: u8) -> Option<Self> {
        let core = Self::filled(NOBLE.into_iter().rev().find(|g| *g < z).unwrap_or(0));
        let atom = self;
        for n in (1..self.0.len()).rev() {
            for l in (0..LETTERS.len()).rev() {
                let full_f = l == 3 && atom.0[n][l] == room(l) && (atom.0[n + 1][2] > 0 || atom.0[n + 2][1] > 0);
                if core.0[n][l] == 0 && !full_f {
                    let taken = count.min(self.0[n][l]);
                    self.0[n][l] -= taken;
                    count -= taken;
                }
            }
        }
        (count == 0).then_some(self)
    }

    /// Take electrons from the highest n, and there from the highest l, also from the
    /// core. Not a textbook rule; it only keeps the table of exceptions short.
    fn without(mut self, mut count: u8) -> Self {
        for k in self.0.iter_mut().rev().flat_map(|shell| shell.iter_mut().rev()) {
            let taken = count.min(*k);
            *k -= taken;
            count -= taken;
        }
        self
    }

    /// NIST notation, such as `[Ar].3d5.4s`.
    fn from_nist(text: &str) -> Self {
        let mut c = Self::default();
        for part in text.split('.') {
            match part {
                "[Cd]" | "[Hg]" => {
                    c = Self::filled(if part == "[Cd]" { 48 } else { 80 });
                }
                _ if part.starts_with('[') => {
                    let core = NOBLE.iter().find(|z| part.trim_matches(['[', ']']) == symbol(**z));
                    c = Self::filled(core.copied().unwrap_or(0));
                }
                _ => {
                    let mut chars = part.chars();
                    let n = chars.next().and_then(|n| n.to_digit(10)).unwrap_or(0) as usize;
                    let l = chars.next().and_then(|l| LETTERS.iter().position(|x| *x == l)).unwrap_or(0);
                    c.0[n][l] = chars.as_str().parse().unwrap_or(1);
                }
            }
        }
        c
    }

    fn subshells(&self, order: Order) -> Vec<Subshell> {
        let mut places = FILLING.to_vec();
        if order == Order::Shell {
            places.sort_unstable();
        }
        places.into_iter().map(|(n, l)| Subshell { n, l, electrons: self.0[n][l] }).filter(|s| s.electrons > 0).collect()
    }

    /// The largest noble gas inside; for a neutral noble gas the one before it.
    fn core(&self, z: u8, charge: i32) -> Option<u8> {
        NOBLE.into_iter().rev().filter(|g| charge != 0 || *g < z).find(|g| {
            let gas = Self::filled(*g);
            gas.0.iter().flatten().zip(self.0.iter().flatten()).all(|(a, b)| *a == 0 || a == b)
        })
    }
}

const fn room(l: usize) -> u8 {
    4 * l as u8 + 2
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Order {
    /// 3d before 4s
    Shell,
    /// 4s before 3d
    Filling,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Subshell {
    n: usize,
    l: usize,
    pub electrons: u8,
}

impl Subshell {
    /// `3d`
    pub fn label(&self) -> String {
        format!("{}{}", self.n, LETTERS[self.l])
    }
    fn plain(&self) -> String {
        format!("{}{}", self.label(), self.electrons)
    }
    fn pretty(&self) -> String {
        format!("{}{}", self.label(), superscript(&self.electrons.to_string()))
    }
    /// Hund's rule: one electron in each orbital before any pair.
    fn unpaired(&self) -> u8 {
        self.electrons.min(room(self.l) - self.electrons)
    }
    fn boxes(&self) -> String {
        let orbitals = room(self.l) / 2;
        (0..orbitals)
            .map(|i| match (i < self.electrons, i + orbitals < self.electrons) {
                (_, true) => "[↑↓]",
                (true, _) => "[↑ ]",
                _ => "[  ]",
            })
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub z: u8,
    pub symbol: &'static str,
    pub name: &'static str,
    pub charge: i32,
    pub electrons: u8,
    pub subshells: Vec<Subshell>,
    pub core: Option<u8>,
    /// Subshells outside the noble-gas core.
    pub outside: Vec<Subshell>,
    /// Electrons in n = 1, 2, ... up to the outermost shell.
    pub shells: Vec<u8>,
    pub unpaired: u8,
    pub notes: Vec<String>,
}

pub fn symbol(z: u8) -> &'static str {
    elements::ELEMENTS[usize::from(z) - 1].0
}

pub fn name(z: u8) -> &'static str {
    elements::ELEMENTS[usize::from(z) - 1].1
}

fn superscript(text: &str) -> String {
    let digits = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    text.chars()
        .map(|c| match c {
            '+' => '⁺',
            '-' => '⁻',
            c => c.to_digit(10).map_or(c, |d| digits[d as usize]),
        })
        .collect()
}

fn charge_text(charge: i32) -> String {
    let sign = if charge < 0 { "-" } else { "+" };
    match charge.abs() {
        0 => String::new(),
        1 => sign.into(),
        n => format!("{n}{sign}"),
    }
}

/// `Fe^3+`, which can be typed in again.
pub fn ion_plain(z: u8, charge: i32) -> String {
    format!("{}{}{}", symbol(z), if charge == 0 { "" } else { "^" }, charge_text(charge))
}

/// `Fe³⁺`
pub fn ion_text(z: u8, charge: i32) -> String {
    format!("{}{}", symbol(z), superscript(&charge_text(charge)))
}

fn join(parts: &[Subshell], pretty: bool) -> String {
    parts.iter().map(|s| if pretty { s.pretty() } else { s.plain() }).collect::<Vec<_>>().join(" ")
}

fn short(core: Option<u8>, outside: &[Subshell], pretty: bool) -> String {
    let core = core.map(|z| format!("[{}]", symbol(z)));
    let rest = (!outside.is_empty()).then(|| join(outside, pretty));
    core.into_iter().chain(rest).collect::<Vec<_>>().join(" ")
}

fn shorthand(config: &Config, z: u8, charge: i32, order: Order) -> (Option<u8>, Vec<Subshell>) {
    let core = config.core(z, charge);
    let inner = core.map_or(Config::default(), Config::filled);
    (core, config.subshells(order).into_iter().filter(|s| inner.0[s.n][s.l] == 0).collect())
}

/// The table entry for an atom (charge 0) or positive ion.
fn exception(z: u8, charge: i32) -> Option<Config> {
    let row = exceptions::NIST.iter().find(|e| e.0 == z)?.1;
    row.split(' ').filter_map(|e| e.split_once(':')).find(|e| e.0.parse() == Ok(charge)).map(|e| Config::from_nist(e.1))
}

/// Positive ions for which NIST has no entry; the rules are not reliable there.
fn unlisted(z: u8, charge: i32) -> bool {
    let k = i32::from(z) - 104;
    match z {
        _ if charge < 1 || charge >= i32::from(z) => false,
        0..=103 => false,
        104..=108 => (15 + k..=25 + k).contains(&charge),
        109 | 110 => charge <= k - 2 || (15 + k..=25 + k).contains(&charge),
        _ => true,
    }
}

/// The configuration of an ion with `n` extra electrons, and a remark.
fn anion(z: u8, n: i32) -> Result<(Config, Option<String>), String> {
    let (s, ion) = (symbol(z), ion_text(z, -n));
    let p_block = matches!(z, 5..=9 | 13..=17 | 31..=35 | 49..=53 | 81..=85);
    let gas = NOBLE.into_iter().find(|g| *g >= z).unwrap_or(118);
    let free = i32::from(gas - z);
    if free == 0 {
        return Err(format!("{ion} does not exist as a stable ion: {} already has full shells. For the atom enter {s}.", name(z)));
    }
    if matches!(z, 4 | 12 | 25 | 30 | 48 | 80) {
        return Err(format!("{ion} is not a stable ion, so it has no ground-state configuration: a free {} atom does not bind another electron. For the atom enter {s}, for the usual ion {s}^2+.", name(z)));
    }
    if matches!(z, 58..=71 | 87..) {
        return Err(format!("{ion} is not supported. Negative ions are supported for hydrogen to lanthanum and hafnium to astatine."));
    }
    if p_block && n > free.min(MAX_NEGATIVE) {
        let most = free.min(MAX_NEGATIVE);
        return Err(format!("{ion} is not possible: {} can take at most {most} more electron{}, giving {}.", name(z), if most == 1 { "" } else { "s" }, ion_text(z, -most)));
    }
    if !p_block && n > 1 {
        return Err(format!("{ion} is not supported. For {} the only negative ion with a known configuration is {}.", name(z), ion_text(z, -1)));
    }
    let config = |text: &str| Config::from_nist(text);
    if z == 7 && n == 1 {
        return Ok((Config::filled(8), Some(format!("{ion} is not a stable ion: a free nitrogen atom does not bind another electron. The configuration shown only follows the filling order. The usual ion is {}.", ion_text(z, -3)))));
    }
    // Ning and Lu, J. Phys. Chem. Ref. Data 51, 021502 (2022), Table 3
    let other = match z {
        20 => config("[Ar].4s2.4p"),
        21 => config("[Ar].3d.4s2.4p"),
        38 => config("[Kr].5s2.5p"),
        39 => config("[Kr].4d.5s2.5p"),
        46 => config("[Kr].4d10.5s"),
        56 => config("[Xe].6s2.6p"),
        57 => config("[Xe].5d2.6s2"),
        72 => config("[Xe].4f14.5d2.6s2.6p"),
        _ => return Ok((Config::filled(z + n as u8), None)),
    };
    let rule = shorthand(&Config::filled(z + 1), z, -n, Order::Shell);
    Ok((other, Some(format!("Exception: the filling order alone would give {}. The configuration shown is from a review of measured negative ions.", short(rule.0, &rule.1, true)))))
}

fn impossible(z: u8, what: &str) -> String {
    format!("{what} is not possible: {} has only {z} electron{}, so the charge cannot be above {z}+.", name(z), if z == 1 { "" } else { "s" })
}

fn ground_state(z: u8, charge: i32, notes: &mut Vec<String>) -> Result<Config, String> {
    if charge > i32::from(z) {
        return Err(impossible(z, &ion_text(z, charge)));
    }
    if charge < 0 {
        // Compare without overflow for any i32
        let (config, note) = anion(z, charge.checked_neg().unwrap_or(i32::MAX))?;
        notes.extend(note);
        return Ok(config);
    }
    if unlisted(z, charge) {
        return Err(format!("NIST lists no configuration for {}, and the usual rules are not reliable for an element this heavy. For the atom enter {}.", ion_text(z, charge), symbol(z)));
    }
    let table = exception(z, charge);
    let atom = exception(z, 0).unwrap_or(Config::filled(z));
    let textbook = if charge == 0 { Some(Config::filled(z)) } else { atom.without_valence(z, charge as u8) };
    if let (Some(_), Some(rule)) = (table, textbook) {
        let (core, outside) = shorthand(&rule, z, charge, Order::Shell);
        let rule = short(core, &outside, true);
        notes.push(if charge == 0 {
            format!("Exception: the Madelung (Aufbau) order alone would give {rule}.")
        } else {
            format!("Exception: the textbook rule (outer s and p electrons leave first, then d, then f) would give {rule}. NIST lists the configuration shown.")
        });
    }
    if z == 103 && charge == 0 {
        notes.push("Some periodic tables still show 6d¹ 7s² instead of 7s² 7p¹ for lawrencium.".into());
    }
    if z >= 104 && charge < i32::from(z) {
        notes.push("Calculated, not measured: elements from 104 on are too short-lived for a full measurement.".into());
    }
    Ok(table.or(textbook).unwrap_or(atom.without(charge as u8)))
}

/// A remark if the spin of the ground term is lower than Hund's rule suggests.
fn low_spin(z: u8, charge: i32, electrons: u8, unpaired: u8) -> Option<String> {
    let (.., multiplicity, letter) = exceptions::LOW_SPIN.iter().find(|t| (t.0..=t.1).contains(&z) && t.2 == electrons)?;
    let spin = match multiplicity - 1 {
        0 => "so their spins cancel and the total spin is zero".into(),
        1 => "so the total spin is that of only 1 unpaired electron".to_string(),
        n => format!("so the total spin is that of only {n} unpaired electrons"),
    };
    Some(format!("Hund's rule, applied to each subshell, gives {unpaired} unpaired electrons. The ground term of {} is {}{letter}, {spin}.", ion_text(z, charge), superscript(&multiplicity.to_string())))
}

/// `element` may contain the charge; `charge` and `order` may be empty.
pub fn configure(element: &str, charge: &str, order: &str) -> Result<Answer, String> {
    let order = match order.trim() {
        "" | "shell" => Order::Shell,
        "filling" => Order::Filling,
        _ => return Err("order must be shell (3d before 4s) or filling (4s before 3d).".into()),
    };
    let parse::Atom { z, charge: mut q, mut notes } = parse::atom(element)?;
    let written = q != 0;
    if let Some(c) = parse::charge(charge, &mut notes)? {
        if written && c != q {
            return Err(format!("The element already has the charge of {}, but the separate charge is {}. Remove one of them.", ion_text(z, q), if c == 0 { "0".into() } else { charge_text(c) }));
        }
        q = c;
    }
    let config = ground_state(z, q, &mut notes).map_err(|e| if notes.is_empty() { e } else { format!("{e} {}", notes.join(" ")) })?;
    let subshells = config.subshells(order);
    let (core, outside) = shorthand(&config, z, q, order);
    let mut shells: Vec<u8> = config.0.iter().skip(1).map(|s| s.iter().sum()).collect();
    while shells.last() == Some(&0) {
        shells.pop();
    }
    let electrons = subshells.iter().map(|s| s.electrons).sum();
    let unpaired = subshells.iter().map(Subshell::unpaired).sum();
    notes.extend(low_spin(z, q, electrons, unpaired));
    Ok(Answer {
        z,
        symbol: symbol(z),
        name: name(z),
        charge: q,
        electrons,
        unpaired,
        subshells,
        core,
        outside,
        shells,
        notes,
    })
}

impl Answer {
    pub fn full(&self, pretty: bool) -> String {
        join(&self.subshells, pretty)
    }

    pub fn short(&self, pretty: bool) -> String {
        short(self.core, &self.outside, pretty)
    }

    /// Orbital boxes for the electrons outside the noble-gas core; for a noble-gas
    /// configuration those of the outermost shell.
    pub fn orbital_diagram(&self) -> String {
        let last = self.shells.len();
        let shown: Vec<_> = if self.outside.is_empty() { self.subshells.iter().filter(|s| s.n == last).collect() } else { self.outside.iter().collect() };
        shown.iter().map(|s| format!("{} {}", s.label(), s.boxes())).collect::<Vec<_>>().join("\n")
    }

    /// One line per shell (K is n = 1) with a dot for each electron.
    pub fn shell_diagram(&self) -> String {
        let line = |(i, k): (usize, &u8)| {
            format!("{} {k:>2} {}", char::from(b'K' + i as u8), "●".repeat(usize::from(*k)))
        };
        self.shells.iter().enumerate().map(line).collect::<Vec<_>>().join("\n")
    }

    pub fn report(&self) -> String {
        let ion = ion_text(self.z, self.charge);
        let mut out = format!("{} {} ({ion})\n", capital(self.name), if self.charge == 0 { "atom" } else { "ion" });
        out += &format!("Atomic number {}, {} electron{}\n", self.z, self.electrons, if self.electrons == 1 { "" } else { "s" });
        if self.electrons == 0 {
            out += "\nConfiguration: none. This ion is a bare nucleus without electrons.\n";
        } else {
            let shells = self.shells.iter().map(u8::to_string).collect::<Vec<_>>().join(", ");
            out += &format!("\nShorthand: {}\nFull: {}\n", self.short(true), self.full(true));
            out += &format!("\nShells: {shells}\n{}\n", self.shell_diagram());
            out += &format!("\nOrbitals:\n{}\n", self.orbital_diagram());
            out += &format!("\nUnpaired electrons: {}{}\n", self.unpaired, if self.unpaired == 0 { " (diamagnetic)" } else { " (paramagnetic)" });
        }
        for note in &self.notes {
            out += &format!("\nNote: {note}");
        }
        out.trim_end().into()
    }
}

fn capital(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map(|c| c.to_ascii_uppercase()).into_iter().chain(chars).collect()
}
