//! One-rep max (1RM) from a set of several reps, with a table of percentages of it.
//! A formula multiplies the weight by a factor that depends only on the reps, so the
//! unit of the weight does not matter.
mod parse;
#[cfg(test)]
mod tests;

pub use parse::{MAX_CHARS, MAX_PERCENT, MAX_PERCENTAGES, MAX_REPS, MAX_ROUND_TO, MAX_WEIGHT, MIN_PERCENT, MIN_ROUND_TO, MIN_WEIGHT};

/// Exact since 1959.
const KG_PER_LB: f64 = 0.453_592_37;
/// Above this the formulas drift apart, and studies advise against it.
pub const RELIABLE_REPS: u32 = 10;
/// The rep-max table goes from 1 to this many reps.
pub const TABLE_REPS: u32 = 12;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Unit {
    Kg,
    Lb,
}

impl Unit {
    pub fn name(self) -> &'static str {
        match self {
            Unit::Kg => "kg",
            Unit::Lb => "lb",
        }
    }
}

/// The equations as listed in Mayhew et al., J Strength Cond Res 22(5):1570-1577, 2008,
/// table 2. Epley is listed there as Welday, with 0.0333 for 1/30. Brzycki has 36/(37 - r)
/// in his book, of which 1.0278 - 0.0278 r is the rounded form.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Formula {
    Epley,
    Brzycki,
    Lombardi,
    Mayhew,
    OConner,
    Wathen,
    Lander,
}

impl Formula {
    pub const ALL: [Formula; 7] = [Formula::Epley, Formula::Brzycki, Formula::Lombardi, Formula::Mayhew, Formula::OConner, Formula::Wathen, Formula::Lander];
    pub const KEYS: [&'static str; 7] = ["epley", "brzycki", "lombardi", "mayhew", "oconner", "wathen", "lander"];

    pub fn key(self) -> &'static str {
        Self::KEYS[self as usize]
    }

    pub fn name(self) -> &'static str {
        ["Epley", "Brzycki", "Lombardi", "Mayhew", "O'Conner", "Wathen", "Lander"][self as usize]
    }

    /// 1RM ÷ weight. A single is the 1RM by definition, although only Brzycki and
    /// Lombardi give 1 there.
    fn factor(self, reps: u32) -> f64 {
        if reps == 1 {
            return 1.0;
        }
        let r = f64::from(reps);
        match self {
            Formula::Epley => 1.0 + r / 30.0,
            Formula::Brzycki => 36.0 / (37.0 - r),
            Formula::Lombardi => r.powf(0.1),
            Formula::Mayhew => 1.0 / (0.522 + 0.419 * (-0.055 * r).exp()),
            Formula::OConner => 1.0 + 0.025 * r,
            Formula::Wathen => 1.0 / (0.488 + 0.538 * (-0.075 * r).exp()),
            Formula::Lander => 1.0 / (1.013 - 0.026_712_3 * r),
        }
    }

    /// Reps possible at a percentage of the 1RM, to the nearest whole rep. None above
    /// 100% and where the formula gives more than MAX_REPS.
    fn reps_at(self, percent: f64) -> Option<u32> {
        if percent > 100.0 {
            return None;
        }
        if percent == 100.0 {
            return Some(1);
        }
        let share = percent / 100.0;
        let r = match self {
            Formula::Epley => 30.0 * (1.0 / share - 1.0),
            Formula::Brzycki => 37.0 - 36.0 * share,
            Formula::Lombardi => share.powf(-10.0),
            Formula::Mayhew => ((share - 0.522) / 0.419).ln() / -0.055,
            Formula::OConner => 40.0 * (1.0 / share - 1.0),
            Formula::Wathen => ((share - 0.488) / 0.538).ln() / -0.075,
            Formula::Lander => (1.013 - share) / 0.026_712_3,
        };
        // NaN and infinity: a load so light that the curve never reaches it.
        let r = round(r, 1.0);
        (r <= f64::from(MAX_REPS)).then_some(r.max(1.0) as u32)
    }

    fn calculation(self, weight: &str, reps: u32) -> String {
        match self {
            Formula::Epley => format!("{weight} × (1 + {reps} ÷ 30)"),
            Formula::Brzycki => format!("{weight} × 36 ÷ (37 − {reps})"),
            Formula::Lombardi => format!("{weight} × {reps}^0.1"),
            Formula::Mayhew => format!("{weight} ÷ (0.522 + 0.419 × e^(−0.055 × {reps}))"),
            Formula::OConner => format!("{weight} × (1 + 0.025 × {reps})"),
            Formula::Wathen => format!("{weight} ÷ (0.488 + 0.538 × e^(−0.075 × {reps}))"),
            Formula::Lander => format!("{weight} ÷ (1.013 − 0.0267123 × {reps})"),
        }
    }
}

/// All fields as text, blank for the default.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub weight: &'a str,
    /// The weight was a number and not text, so 1.125 cannot be 1125 with a thousands point.
    pub weight_is_number: bool,
    pub reps: &'a str,
    pub formula: &'a str,
    pub round_to: &'a str,
    pub percentages: &'a str,
}

/// Weights are in the unit of the input, rounded for display.
#[derive(Debug)]
pub struct Row {
    pub percent: f64,
    pub weight: f64,
    /// To the nearest multiple of round_to.
    pub rounded: Option<f64>,
    pub reps: Option<u32>,
}

#[derive(Debug)]
pub struct OneRepMax {
    /// One line with the answer.
    pub summary: String,
    pub formula: Formula,
    pub one_rep_max: f64,
    pub unit: Option<Unit>,
    /// The 1RM in the other unit.
    pub converted: Option<(f64, Unit)>,
    pub calculation: String,
    pub estimates: Vec<(Formula, f64)>,
    pub percentages: Vec<Row>,
    pub rep_maxes: Vec<Row>,
    pub notes: Vec<String>,
    round_to: Option<f64>,
}

/// To the nearest multiple of `step`, half up. The small extra makes 1.005 / 0.01, which
/// is stored just below 100.5, count as a half.
fn round(v: f64, step: f64) -> f64 {
    (v / step + 0.5 + 1e-9).floor() * step
}

/// Rounded to `decimals`, without the noise of a multiplication by 0.1.
fn round_decimals(v: f64, decimals: usize) -> f64 {
    let scale = 10_f64.powi(decimals as i32);
    (v * scale + 0.5 + 1e-9).floor() / scale
}

/// Up to 4 decimals, without zeros at the end.
fn plain(v: f64) -> String {
    round_decimals(v, 4).to_string()
}

/// Weights below 10 get a second decimal, so that light dumbbells still differ.
fn decimals_for(one_rep_max: f64) -> usize {
    if one_rep_max < 10.0 {
        2
    } else {
        1
    }
}

pub fn calculate(input: &Input) -> Result<OneRepMax, String> {
    let mut notes = Vec::new();
    let (weight, unit) = parse::weight(input.weight, input.weight_is_number, &mut notes)?;
    let reps = parse::reps(input.reps)?;
    let formula = parse::formula(input.formula)?;
    let round_to = parse::round_to(input.round_to, weight)?;
    let percentages = parse::percentages(input.percentages, &mut notes)?;

    let exact = weight * formula.factor(reps);
    let decimals = decimals_for(exact);
    let shown = |v: f64| round_decimals(v, decimals);
    let row = |percent: f64, weight: f64, reps| Row {
        percent: round_decimals(percent, 4),
        weight: shown(weight),
        rounded: round_to.map(|step| round_decimals(round(weight, step), 4)),
        reps,
    };
    let with_unit = |v: f64| match unit {
        Some(u) => format!("{} {}", plain(v), u.name()),
        None => plain(v),
    };

    let one_rep_max = shown(exact);
    let converted = unit.map(|u| match u {
        Unit::Kg => (exact / KG_PER_LB, Unit::Lb),
        Unit::Lb => (exact * KG_PER_LB, Unit::Kg),
    });
    let converted = converted.map(|(v, u)| (round_decimals(v, decimals_for(v)), u));
    let also = converted.map_or(String::new(), |(v, u)| format!(" ({} {})", plain(v), u.name()));
    let calculation = match reps {
        1 => format!("{} for 1 rep is the one-rep max itself; no formula is needed.", with_unit(weight)),
        _ => format!("{} = {}", formula.calculation(&with_unit(weight), reps), with_unit(one_rep_max)),
    };
    let summary = match reps {
        1 => format!("One-rep max: {}{also}, as lifted.", with_unit(one_rep_max)),
        _ => format!("Estimated one-rep max: {}{also}, from {} for {reps} reps with the {} formula.", with_unit(one_rep_max), with_unit(weight), formula.name()),
    };
    if reps > RELIABLE_REPS {
        notes.push(format!("Estimates from more than {RELIABLE_REPS} reps are unreliable, and the formulas differ more. A heavier set of 2 to {RELIABLE_REPS} reps gives a better one."));
    }
    Ok(OneRepMax {
        summary,
        formula,
        one_rep_max,
        unit,
        converted,
        calculation,
        estimates: Formula::ALL.iter().map(|f| (*f, shown(weight * f.factor(reps)))).collect(),
        percentages: percentages.iter().map(|p| row(*p, exact * p / 100.0, formula.reps_at(*p))).collect(),
        rep_maxes: (1..=TABLE_REPS)
            .map(|n| {
                let share = 1.0 / formula.factor(n);
                Row { percent: round_decimals(share * 100.0, 1), ..row(0.0, exact * share, Some(n)) }
            })
            .collect(),
        notes,
        round_to,
    })
}

impl OneRepMax {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let decimals = decimals_for(self.one_rep_max);
        let unit = self.unit.map_or("weight", Unit::name);
        let mut lines = vec![self.summary.clone(), String::new(), self.calculation.clone()];
        lines.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        // 32 columns fit on a phone. No weight is wider than 7, such as 25714.3.
        let weights = |r: &Row| match r.rounded {
            Some(v) => format!("{:>8.decimals$}{:>8}", r.weight, plain(v)),
            None => format!("{:>8.decimals$}", r.weight),
        };
        let head = match self.round_to {
            Some(step) => format!("{unit:>8}{:>8}", format!("to {}", plain(step))),
            None => format!("{unit:>8}"),
        };
        lines.extend([String::new(), format!("% of max{head}   ~reps")]);
        for r in &self.percentages {
            let reps = match r.reps {
                Some(n) => n.to_string(),
                None if r.percent > 100.0 => "-".into(),
                None => format!(">{MAX_REPS}"),
            };
            lines.push(format!("{:>8}{}{reps:>8}", format!("{}%", plain(r.percent)), weights(r)));
        }
        lines.extend([String::new(), format!("Max for {head}   % max")]);
        for r in &self.rep_maxes {
            let n = r.reps.unwrap_or_default();
            lines.push(format!("{:>8}{}{:>8}", format!("{n} rep{}", if n == 1 { " " } else { "s" }), weights(r), format!("{:.1}%", r.percent)));
        }
        if self.estimates.iter().any(|(_, v)| *v != self.one_rep_max) {
            lines.extend([String::new(), format!("Formula {unit:>8}")]);
            lines.extend(self.estimates.iter().map(|(f, v)| format!("{:<8}{v:>8.decimals$}", f.name())));
        }
        lines.join("\n")
    }
}
