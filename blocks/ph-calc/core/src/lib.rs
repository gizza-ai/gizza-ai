//! pH, pOH, [H+] and [OH-] in water at 25 °C, from one of them or from the concentration of
//! a strong or weak acid or base.
mod parse;
mod show;
#[cfg(test)]
mod tests;

use parse::KW;
pub use parse::{MAX_CHARS, MAX_CONC, MAX_ION, MAX_K, MAX_PH, MIN_CONC, MIN_ION, MIN_K, MIN_PH};
use show::{molar, number, ph, round, round3};

/// What the value is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Ph,
    Poh,
    H,
    Oh,
    StrongAcid,
    StrongBase,
    WeakAcid,
    WeakBase,
}
use Mode::*;

pub const MODES: [Mode; 8] = [Ph, Poh, H, Oh, StrongAcid, StrongBase, WeakAcid, WeakBase];
pub const IDS: [&str; 8] = ["ph", "poh", "h", "oh", "strong_acid", "strong_base", "weak_acid", "weak_base"];

impl Mode {
    pub fn id(self) -> &'static str {
        IDS[self as usize]
    }

    pub fn title(self) -> &'static str {
        ["pH", "pOH", "[H+]", "[OH-]", "strong acid", "strong base", "weak acid", "weak base"][self as usize]
    }

    /// For messages: works for the select on the page and for the parameter.
    fn choose(self, sentence: bool) -> String {
        format!("{}hoose {} (from: {})", if sentence { "C" } else { "c" }, self.title(), self.id())
    }

    /// Also reads "pH", "[H+]", "Strong acid".
    fn parse(text: &str) -> Result<Mode, String> {
        let key = |s: &str| s.chars().filter(|c| c.is_ascii_alphanumeric()).take(20).collect::<String>().to_lowercase();
        let wanted = key(text);
        MODES.into_iter().find(|m| key(m.id()) == wanted).ok_or_else(|| format!("from must be one of {}. It says what the value is.", IDS.join(", ")))
    }
}

/// All fields as text. `constant` may be blank or "none", `ions` blank.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub from: &'a str,
    pub value: &'a str,
    pub constant: &'a str,
    pub ions: &'a str,
}

/// pH and pOH with 3 decimals, concentrations with 4 significant digits.
#[derive(Debug)]
pub struct Solution {
    pub result: String,
    pub ph: f64,
    pub poh: f64,
    /// In M.
    pub h: f64,
    pub oh: f64,
    /// "acidic", "neutral" or "basic".
    pub character: &'static str,
    /// Weak acids and bases only.
    pub percent_ionized: Option<f64>,
    pub given: String,
    pub calculation: Vec<String>,
    pub notes: Vec<String>,
}

impl Solution {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let mut report = format!("pH: {}\npOH: {}\n[H+]: {}\n[OH-]: {}\nSolution: {}", ph(self.ph), ph(self.poh), molar(self.h), molar(self.oh), self.character);
        if let Some(p) = self.percent_ionized {
            report += &format!("\nIonized: {}%", number(p, 4));
        }
        report += &format!("\n\nGiven: {}\n\nCalculation:", self.given);
        for line in &self.calculation {
            report += &format!("\n- {line}");
        }
        if !self.notes.is_empty() {
            report += "\n\nNotes:";
            for note in &self.notes {
                report += &format!("\n- {note}");
            }
        }
        report
    }
}

/// [H+] of an acid (or [OH-] of a base) with the ions of water, from the charge balance
/// x = C × K ÷ (K + x) + Kw ÷ x. The difference of the sides grows with x, so there is one
/// solution, between 1e-7 and C + 1e-7.
fn weak(c: f64, k: f64) -> f64 {
    let (mut low, mut high) = (1e-7f64, c + 1e-7);
    for _ in 0..200 {
        let x = (low * high).sqrt();
        if x - KW / x - c * k / (k + x) < 0.0 {
            low = x;
        } else {
            high = x;
        }
    }
    (low * high).sqrt()
}

/// Below this concentration of released ions the water counts in the 4th digit.
const DILUTE: f64 = 1e-5;

pub fn calculate(input: &Input) -> Result<Solution, String> {
    let mode = Mode::parse(input.from)?;
    let mut notes = Vec::new();
    let is_weak = matches!(mode, WeakAcid | WeakBase);
    let acid = matches!(mode, Ph | H | StrongAcid | WeakAcid);
    let value = match mode {
        Ph | Poh => parse::ph(mode, input.value, &mut notes)?,
        _ => parse::concentration(mode, input.value, &mut notes)?,
    };
    let k = if is_weak {
        Some(parse::constant(acid, input.constant, &mut notes)?)
    } else if parse::is_none(input.constant) {
        None
    } else {
        return Err(format!("constant is used only for weak acids and bases, but {} is chosen (from: {}). Empty constant or write none, or choose weak acid or weak base.", mode.title(), mode.id()));
    };
    let ions = parse::ions(input.ions)?;
    if ions != 1 && !matches!(mode, StrongAcid | StrongBase) {
        return Err(format!("ions is used only for strong acids and bases, but {} is chosen (from: {}). Set ions to 1. For a weak acid or base with several steps, enter the constant of the first step.", mode.title(), mode.id()));
    }

    // x is the concentration of the ion that the value is about, and y of the other one.
    let (own, other, p, q) = if acid { ("[H+]", "[OH-]", "pH", "pOH") } else { ("[OH-]", "[H+]", "pOH", "pH") };
    let ion = if acid { "H+" } else { "OH-" };
    let kind = if acid { "acid" } else { "base" };
    let mut calculation = Vec::new();
    let mut percent_ionized = None;
    let (x, given) = match (mode, k) {
        (Ph | Poh, _) => {
            let x = 10f64.powf(-value);
            calculation.push(format!("{own} = 10^−{p} = {}", molar(x)));
            (x, format!("{p} {}", number(value, 6)))
        }
        (_, Some(k)) => {
            let x = weak(value, k);
            let ka = if acid { "Ka" } else { "Kb" };
            let (ct, kt) = (number(value, 6), number(k, 4));
            // Without the water: x² = K × (C − x), written without a difference of close numbers.
            let simple = 2.0 * k * value / (k + (k * k + 4.0 * k * value).sqrt());
            if (simple / x - 1.0).abs() < 1e-4 {
                calculation.push(format!("{ka} = x² ÷ (C − x), with C = {ct} M and x = {own}"));
                calculation.push(format!("x = (−{ka} + √({ka}² + 4 × {ka} × C)) ÷ 2 = {}", molar(x)));
            } else {
                calculation.push(format!("{own} = C × {ka} ÷ ({ka} + {own}) + 10⁻¹⁴ ÷ {own}, with C = {ct} M"));
                calculation.push(format!("Solved for {own}: {}", molar(x)));
                if ph(-simple.log10()) != ph(-x.log10()) {
                    notes.push(format!("The {kind} releases so few ions that the {ion} from water itself counts. It is included."));
                }
            }
            let percent = 100.0 * k / (k + x);
            if percent > 5.0 {
                notes.push(format!("{}% of the {kind} is ionized. That is more than 5%, so the textbook shortcut {own} = √({ka} × C) is not accurate here. It would give {p} {}.", number(percent, 3), ph(-(k * value).sqrt().log10())));
            }
            percent_ionized = Some(round(percent, 4));
            (x, format!("weak {kind}, {ct} M, {ka} {kt} (p{ka} {})", ph(-k.log10())))
        }
        (StrongAcid | StrongBase, _) => {
            let c = value * f64::from(ions);
            let ct = number(value, 6);
            let released = if ions == 1 { format!("{ct} M") } else { format!("2 × {ct} M") };
            let x = if c < DILUTE {
                let x = (c + (c * c + 4.0 * KW).sqrt()) / 2.0;
                calculation.push(format!("{own} = (c + √(c² + 4 × 10⁻¹⁴)) ÷ 2, with c = {released}, = {}", molar(x)));
                let (without, with) = (ph(-c.log10()), ph(-x.log10()));
                if without != with {
                    notes.push(format!("The solution is so dilute that the {ion} from water itself counts. It is included. Without it, {p} would be {without}."));
                }
                x
            } else {
                calculation.push(format!("{own} = {released} = {}, because a strong {kind} releases all its {ion}", molar(c)));
                c
            };
            if ions == 2 && acid {
                notes.push("Both H+ are counted as fully released. Sulfuric acid releases the second one only partly, except when very dilute, so its real pH is higher, by up to 0.3.".into());
            }
            (x, format!("strong {kind}, {ct} M{}", if ions == 2 { format!(", 2 {ion} per formula unit") } else { String::new() }))
        }
        _ => (value, format!("{own} {} M", number(value, 6))),
    };
    if !matches!(mode, Ph | Poh) {
        calculation.push(format!("{p} = −log10({own}) = {}", ph(-x.log10())));
    }
    let y = KW / x;
    // The pair always adds up to 14, also after rounding.
    let own_p = round3(-x.log10());
    let other_p = round3(14.0 - own_p);
    calculation.push(format!("{q} = 14 − {p} = {}", ph(other_p)));
    calculation.push(format!("{other} = 10⁻¹⁴ ÷ {own} = {}", molar(y)));
    if x.max(y).max(if k.is_some() { value } else { 0.0 }) >= 1.0 {
        notes.push("From about 1 M, a measured pH can differ clearly from the calculated one, because crowded ions influence each other (activity). This tool uses concentrations, as textbooks do.".into());
    }
    let (ph_value, poh_value, h, oh) = if acid { (own_p, other_p, x, y) } else { (other_p, own_p, y, x) };
    let character = if ph_value < 7.0 {
        "acidic"
    } else if ph_value > 7.0 {
        "basic"
    } else {
        "neutral"
    };
    Ok(Solution {
        result: format!("pH {}, pOH {}, [H+] {}, [OH-] {} ({character})", ph(ph_value), ph(poh_value), molar(h), molar(oh)),
        ph: ph_value,
        poh: poh_value,
        h: round(h, 4),
        oh: round(oh, 4),
        character,
        percent_ionized,
        given,
        calculation,
        notes,
    })
}
