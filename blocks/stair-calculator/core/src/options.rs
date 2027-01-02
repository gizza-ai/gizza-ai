//! Only the total rise is known: the numbers of risers to choose from.
use crate::show::{right, shown, System};
use crate::{int, whole, Rat, CODE, COMFORT_MM, MAX_RISERS, MIN_RISERS};

/// Risers that are listed, in mm. Most stairs are in this range; it is not a code limit.
pub const LISTED_MM: (i64, i64) = (150, 200);

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub risers: i64,
    pub riser_height: f64,
    /// The goings for which 2 × riser + going is 600 and 640 mm.
    pub going_from: f64,
    pub going_to: f64,
}

/// Lengths are in `unit`.
#[derive(Clone, Debug)]
pub struct Options {
    pub unit: &'static str,
    pub total_rise: f64,
    pub choices: Vec<Choice>,
    pub notes: Vec<String>,
    pub report: String,
}

/// None if no number of risers fits the range.
pub(crate) fn options(rise: &Rat, s: System, mut notes: Vec<String>) -> Option<Options> {
    let fewest = whole((rise / int(LISTED_MM.1)).ceil()).max(MIN_RISERS);
    let most = whole((rise / int(LISTED_MM.0)).floor()).min(MAX_RISERS);
    let number = |mm: &Rat| shown(&s.number(mm));
    let choices: Vec<Choice> = (fewest..=most)
        .map(|risers| {
            let riser = rise / int(risers);
            let going = |sum: i64| number(&(int(sum) - int(2) * &riser));
            Choice { risers, riser_height: number(&riser), going_from: going(COMFORT_MM.0), going_to: going(COMFORT_MM.1) }
        })
        .collect();
    if choices.is_empty() {
        return None;
    }
    notes.push("Only the total rise is known, so this is a list to choose from. For the whole staircase add max_riser or risers, and going or run.".into());
    notes.push(format!("Listed are risers from {} to {}, which is usual for stairs, each with the going for which 2 × riser + going is {} to {} mm, a rule of thumb.", s.length(&int(LISTED_MM.0)), s.length(&int(LISTED_MM.1)), COMFORT_MM.0, COMFORT_MM.1));
    notes.push(CODE.into());
    let mut out = vec![format!("Total rise: {}", s.long(rise)), String::new(), format!("Possible numbers of risers (lengths in {})", s.unit()), "Risers  Riser height  Going from       to".into()];
    out.extend(choices.iter().map(|c| [(c.risers.to_string(), 6), (c.riser_height.to_string(), 12), (c.going_from.to_string(), 10), (c.going_to.to_string(), 7)].map(|(t, w)| right(&t, w)).join("  ")));
    out.extend([String::new(), "Notes".into()]);
    out.extend(notes.iter().map(|n| format!("- {n}")));
    Some(Options { unit: s.unit(), total_rise: number(rise), choices, notes, report: out.join("\n") })
}
