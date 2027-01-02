//! Numbers for people, and the result as text.
use crate::{Basis, Estimate, Ffmi, Outcome, Sex};
use gizza_ai_number_text::{fixed, plain};

/// Always two decimals, halves away from zero: `21.30`.
pub fn fixed2(v: f64) -> String {
    fixed(v, 2)
}

/// The same value as `fixed2` shows, for the JSON fields.
pub fn round2(v: f64) -> f64 {
    fixed2(v).parse().unwrap_or(v)
}

/// As entered, without noise or zeros at the end.
pub fn trimmed(v: f64) -> String {
    plain(v, 12)
}

/// 12.3 and not 12.299999999999999.
pub fn tidy(v: f64) -> f64 {
    trimmed(v).parse().unwrap_or(v)
}

/// For the steps of a calculation: four decimals, without zeros at the end.
fn step(v: f64) -> String {
    let text = fixed(v, 4);
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

impl Outcome {
    /// A mass in kg, after lb if the weight was given in lb.
    pub fn mass(&self, kg: f64) -> String {
        match self.in_lb {
            true => format!("{} lb ({} kg)", fixed2(kg / crate::KG_PER_LB), fixed2(kg)),
            false => format!("{} kg", fixed2(kg)),
        }
    }

    /// One line with the answer.
    pub fn summary(&self) -> String {
        match &self.basis {
            Basis::BodyFat(f) => format!("FFMI {} kg/m², normalized FFMI {} kg/m², lean body mass {}.", fixed2(f.ffmi), fixed2(f.normalized), self.mass(f.lean_kg)),
            Basis::Estimates(all) => {
                let ranges: Vec<String> = by_sex(all).map(|(sex, all)| self.range(sex, all)).collect();
                format!("Estimated lean body mass: {}.", ranges.join("; "))
            }
        }
    }

    fn range(&self, sex: Sex, all: &[Estimate]) -> String {
        let values = || all.iter().filter_map(|e| e.lean_kg.as_ref().ok().copied());
        let (low, high) = (values().fold(f64::INFINITY, f64::min), values().fold(0.0, f64::max));
        match values().count() {
            1 => format!("{} for {} (one formula)", self.mass(low), sex.people()),
            n => format!("{} to {} for {} ({n} formulas)", self.mass(low), self.mass(high), sex.people()),
        }
    }

    /// The result as text for the page.
    pub fn report(&self) -> String {
        let mut lines = match &self.basis {
            Basis::BodyFat(f) => self.ffmi_lines(f),
            Basis::Estimates(all) => self.estimate_lines(all),
        };
        if !self.notes.is_empty() {
            lines.push(String::new());
            lines.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        }
        lines.join("\n")
    }

    fn read_as(&self) -> String {
        let weight = if self.in_lb { format!("{} lb ({} kg)", trimmed(self.weight_entered), fixed2(self.weight_kg)) } else { format!("{} kg", trimmed(self.weight_kg)) };
        let height = if self.height_entered.ends_with("cm") { self.height_entered.clone() } else { format!("{} ({} cm)", self.height_entered, fixed2(self.height_cm)) };
        format!("weight {weight}, height {height}")
    }

    fn ffmi_lines(&self, f: &Ffmi) -> Vec<String> {
        let m = self.height_cm / 100.0;
        let mut lines = vec![
            format!("FFMI: {} kg/m²", fixed2(f.ffmi)),
            format!("Normalized FFMI: {} kg/m² (for a height of 1.80 m, with the factor 6.3)", fixed2(f.normalized)),
            format!("Lean body mass: {}", self.mass(f.lean_kg)),
            format!("Fat mass: {}", self.mass(f.fat_kg)),
            String::new(),
            "If the body-fat figure is 3 points off:".into(),
        ];
        lines.extend(f.nearby.iter().map(|n| format!("{}% body fat: FFMI {}, normalized {}", trimmed(n.body_fat), fixed2(n.ffmi), fixed2(n.normalized))));
        lines.extend([
            String::new(),
            format!("Read as: {}, body fat {}%.", self.read_as(), trimmed(f.body_fat)),
            format!("Lean mass = {} × (1 − {} ÷ 100) = {} kg", step(self.weight_kg), trimmed(f.body_fat), step(f.lean_kg)),
            format!("FFMI = {} ÷ {}² = {}", step(f.lean_kg), step(m), step(f.ffmi)),
            format!("Normalized = {} + 6.3 × (1.8 − {}) = {}", step(f.ffmi), step(m), step(f.normalized)),
        ]);
        lines
    }

    fn estimate_lines(&self, all: &[Estimate]) -> Vec<String> {
        let mut lines = vec![self.summary()];
        for (sex, all) in by_sex(all) {
            lines.extend([String::new(), format!("Formulas for {}:", sex.people())]);
            lines.extend(all.iter().map(|e| match &e.lean_kg {
                Ok(kg) => format!("{} ({}): {}", e.formula.name(), e.formula.year(), self.mass(*kg)),
                Err(why) => format!("{} ({}): no value. {why}", e.formula.name(), e.formula.year()),
            }));
        }
        lines.extend([String::new(), format!("Read as: {}, BMI {}.", self.read_as(), fixed2(self.bmi))]);
        lines
    }
}

fn by_sex(all: &[Estimate]) -> impl Iterator<Item = (Sex, &[Estimate])> {
    all.chunk_by(|a, b| a.sex == b.sex).map(|group| (group[0].sex, group))
}
