//! Checks, notes and the text version of the result.
use crate::*;

pub const NN_METHOD: &str = "nearest neighbor, SantaLucia 1998 table and salt correction";
pub const GC_METHOD: &str = "81.5 + 0.41 × %GC − 675 ÷ length + 16.6 × log10[Na+]";
pub const WALLACE_METHOD: &str = "2 °C × (A+T) + 4 °C × (G+C)";

fn span(s: Span, unit: &str) -> String {
    if s.min == s.max {
        format!("{}{unit}", s.min)
    } else {
        format!("{} to {}{unit}", s.min, s.max)
    }
}

/// `gc` is not rounded: 60.04% is above 60%.
pub fn judge(o: &mut Outcome, gc: Span) {
    let n = o.length;
    let (min, max) = USUAL_BASES;
    let text = format!("Length: {n} bases, ");
    if n < min {
        o.warnings.push(format!("{text}shorter than the usual {min} to {max} for a PCR primer."));
    } else if n > max {
        o.warnings.push(format!("{text}longer than the usual {min} to {max} for a PCR primer."));
    } else {
        o.checks.push(format!("{text}within the usual {min} to {max} for a PCR primer."));
    }

    let (min, max) = USUAL_GC;
    let text = format!("GC content: {}, ", span(o.gc_percent, "%"));
    if gc.min >= min && gc.max <= max {
        o.checks.push(format!("{text}within the usual {min} to {max}%."));
    } else if gc.max < min {
        o.warnings.push(format!("{text}below the usual {min} to {max}%."));
    } else if gc.min > max {
        o.warnings.push(format!("{text}above the usual {min} to {max}%."));
    } else {
        o.warnings.push(format!("{text}partly outside the usual {min} to {max}%."));
    }

    let (longest, k) = (o.stretch.len(), &o.stretch);
    let some = if o.variants > 1 { " In at least one of the variants." } else { "" };
    if o.self_complementary == 1 && o.variants == 1 {
        o.warnings.push("Self-complementary: the whole primer is its own reverse complement, so two copies pair with each other. The nearest-neighbor Tm is for that pair.".into());
    } else if o.self_complementary > 0 {
        o.warnings.push(format!("Self-complementary: {} of the {} variants are their own reverse complement, so two copies pair with each other. Their nearest-neighbor Tm is for that pair.", o.self_complementary, o.variants));
    } else if o.stretch_3 >= STRETCH_3 {
        let at = o.stretch_3;
        let more = if longest > at { format!(" The longest stretch anywhere is {longest} bases ({k}).") } else { String::new() };
        o.warnings.push(format!("Self-complementary 3' end: the last {at} bases can pair with a second copy of the primer, which can lead to primer dimers.{more}{some}"));
    } else if longest >= STRETCH {
        o.warnings.push(format!("Self-complementary stretch of {longest} bases ({k}), which can pair with a second copy of the primer.{some}"));
    } else {
        o.checks.push(format!("Self-complementary stretch: at most {longest} bases in a row, less than the {STRETCH} (or {STRETCH_3} at the 3' end) that get a warning."));
    }

    if o.variants > 1 {
        o.notes.push(format!("Lowest and highest value of the {} variants, each calculated as if it had the whole primer concentration.", o.variants));
    }
    if n > WALLACE_MAX {
        o.notes.push(format!("Do not use the Wallace value here: the rule is for short primers, up to about {WALLACE_MAX} bases, and is far too high for longer ones."));
    }
    if n < GC_FORMULA_MIN {
        o.notes.push(format!("Do not use the GC formula value here: the formula is for primers of about {GC_FORMULA_MIN} bases or more."));
    }
    let c = &o.conditions;
    if c.dntp > 0.0 {
        let effect = if c.magnesium == 0.0 {
            "They have no effect here, because no Mg2+ was entered."
        } else if c.dntp >= c.magnesium {
            "They bind all the Mg2+, so it was not counted."
        } else {
            "They bind the same amount of Mg2+, and only the rest was counted."
        };
        o.notes.push(format!("{} mM was read as all four dNTPs together (0.2 mM of each is 0.8 mM). {effect}", c.dntp));
    }
    if o.sodium_equivalent > 1000.0 {
        o.notes.push("The salts add up to more than 1 M Na+, the concentration the table was measured at, so the values are less certain.".into());
    }
}

impl Outcome {
    pub fn conditions_text(&self) -> String {
        let c = &self.conditions;
        let mut text = format!("{} nM primer, {} mM Na+", c.primer, c.sodium);
        if c.magnesium > 0.0 {
            text += &format!(", {} mM Mg2+", c.magnesium);
        }
        if c.dntp > 0.0 {
            text += &format!(", {} mM dNTPs", c.dntp);
        }
        if self.sodium_equivalent != c.sodium {
            text += &format!(" (together like {} mM Na+)", self.sodium_equivalent);
        }
        text
    }

    /// The nearest-neighbor formula with its numbers.
    pub fn calculation(&self) -> Option<String> {
        let (h, s) = self.thermodynamics?;
        let k = if self.self_complementary > 0 { "ln(C)" } else { "ln(C ÷ 4)" };
        Some(format!(
            "Tm = 1000 × ΔH ÷ (ΔS + 0.368 × {} × ln[Na+] + 1.987 × {k}) − 273.15, with ΔH = {} kcal/mol, ΔS = {} cal/(mol·K), [Na+] = {} M, C = {} × 10^-9 M",
            self.length - 1,
            minus(h),
            minus(s),
            (self.sodium_equivalent * 10.0).round() / 10_000.0,
            self.conditions.primer,
        ))
    }

    pub fn excess_differs(&self) -> bool {
        self.nearest_neighbor_excess != self.nearest_neighbor
    }

    pub fn report(&self) -> String {
        let mut lines = vec![
            format!("Tm, nearest neighbor: {} (best estimate)", span(self.nearest_neighbor, " °C")),
            format!("Tm, GC formula: {}{}", span(self.gc_formula, " °C"), if self.length < GC_FORMULA_MIN { " (do not use: primer too short)" } else { " (rough)" }),
            format!("Tm, Wallace rule: {}{}", span(self.wallace, " °C"), if self.length > WALLACE_MAX { " (do not use: primer too long)" } else { " (rough)" }),
            String::new(),
            format!("Primer: 5'-{}-3'", self.sequence),
            format!("Length: {} bases", self.length),
            format!("GC content: {}", span(self.gc_percent, "%")),
        ];
        if self.variants > 1 {
            lines.push(format!("Variants: {}", self.variants));
        }
        lines.push(format!("Conditions: {}", self.conditions_text()));
        for (title, items) in [("Warnings", &self.warnings), ("Checks passed", &self.checks), ("Notes", &self.notes)] {
            if !items.is_empty() {
                lines.push(String::new());
                lines.push(format!("{title}:"));
                lines.extend(items.iter().map(|i| format!("- {i}")));
            }
        }
        lines.push(String::new());
        lines.push("Methods:".into());
        lines.push(format!("- Nearest neighbor: SantaLucia 1998 table and salt correction, primer concentration counted as {}.", self.concentration_term()));
        if self.excess_differs() {
            lines.push(format!("- With C instead of C ÷ 4, for a primer in large excess over its target: {}.", span(self.nearest_neighbor_excess, " °C")));
        }
        if let Some(c) = self.calculation() {
            lines.push(format!("- {c}."));
        }
        lines.push(format!("- GC formula: {GC_METHOD}."));
        lines.push(format!("- Wallace rule: {WALLACE_METHOD}, without salt or concentration."));
        lines.join("\n")
    }

    pub fn concentration_term(&self) -> &'static str {
        match self.self_complementary {
            0 => "C ÷ 4",
            n if n == self.variants => "C, because the primer pairs with itself",
            _ => "C ÷ 4, or C for the self-complementary variants",
        }
    }
}

fn minus(v: f64) -> String {
    format!("{v}").replace('-', "−")
}
