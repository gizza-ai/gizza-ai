//! Percentiles of VO2 peak measured on a treadmill, in ml/kg/min: Kaminsky LA et al. 2022,
//! "Updated Reference Standards for Cardiorespiratory Fitness Measured with
//! Cardiopulmonary Exercise Testing", Mayo Clin Proc 97(2):285-293, table 3.
use crate::{Percentile, Sex};

pub const SOURCE: &str = "treadmill tests of US adults aged 20 to 89 in the FRIEND registry, Kaminsky et al. 2022, Mayo Clin Proc 97:285-293";
pub const AGES: [u32; 2] = [20, 89];

/// From the 90th percentile down to the 10th; ages 20-29, 30-39, ... 80-89.
pub const MEN: [[f64; 7]; 9] = [
    [58.6, 55.5, 50.8, 43.4, 37.1, 29.4, 22.8],
    [54.5, 50.0, 45.2, 38.3, 32.0, 25.9, 21.4],
    [51.9, 46.4, 40.9, 34.3, 28.7, 23.8, 20.0],
    [49.0, 43.4, 37.9, 31.8, 26.5, 22.2, 18.4],
    [46.5, 39.7, 35.3, 29.2, 24.6, 20.6, 17.6],
    [43.6, 37.0, 32.4, 26.9, 22.8, 19.1, 16.6],
    [40.0, 33.5, 29.7, 24.5, 20.7, 17.3, 16.1],
    [35.2, 29.8, 26.7, 22.2, 18.5, 15.9, 14.8],
    [28.6, 24.9, 22.1, 18.6, 15.8, 13.6, 12.9],
];
pub const WOMEN: [[f64; 7]; 9] = [
    [49.0, 42.1, 37.8, 32.4, 27.3, 22.8, 20.8],
    [44.8, 37.0, 33.0, 28.4, 24.3, 20.8, 18.4],
    [41.8, 33.6, 30.0, 26.3, 22.4, 19.6, 17.3],
    [39.0, 31.0, 27.7, 24.6, 20.9, 18.3, 16.0],
    [36.6, 28.3, 25.7, 22.9, 19.6, 17.2, 15.4],
    [34.0, 26.4, 23.9, 21.5, 18.3, 16.2, 14.7],
    [30.8, 24.2, 21.8, 20.1, 17.0, 15.2, 13.7],
    [27.2, 21.9, 19.7, 18.5, 15.4, 14.0, 12.6],
    [22.5, 18.6, 17.2, 16.5, 13.4, 12.3, 11.4],
];

/// The published percentiles at or below and above a value. `exact` if it is one of them.
struct Band {
    from: Option<u8>,
    to: Option<u8>,
    exact: bool,
}

fn band(sex: Sex, column: usize, value: f64) -> Band {
    let rows = if sex == Sex::Male { &MEN } else { &WOMEN };
    let reached = rows.iter().filter(|row| value >= row[column]).count() as u8;
    Band {
        from: (reached > 0).then_some(reached * 10),
        to: (reached < 9).then_some(reached * 10 + 10),
        exact: rows.iter().any(|row| row[column] == value),
    }
}

/// None for an age outside the table.
pub fn percentile(sex: Sex, age: u32, value: f64, likely: [f64; 2]) -> Option<Percentile> {
    if !(AGES[0]..=AGES[1]).contains(&age) {
        return None;
    }
    let column = (age / 10 - 2) as usize;
    let b = band(sex, column, value);
    let text = match (b.from, b.to) {
        (Some(p), _) if b.exact => format!("at the {p}th percentile"),
        (Some(from), Some(to)) => format!("between the {from}th and {to}th percentile"),
        (Some(from), None) => format!("above the {from}th percentile"),
        (None, _) => "below the 10th percentile".into(),
    };
    let (low, high) = (band(sex, column, likely[0]), band(sex, column, likely[1]));
    let high_end = if high.exact { high.from } else { high.to };
    let with_error = match (low.from, high_end) {
        (Some(l), Some(h)) => format!("{l}th to {h}th"),
        (None, Some(h)) => format!("below the 10th up to the {h}th"),
        (Some(90), None) => "above the 90th".into(),
        (Some(l), None) => format!("{l}th to above the 90th"),
        (None, None) => "below the 10th to above the 90th".into(),
    };
    Some(Percentile { text, from: b.from, to: b.to, group: format!("{} aged {} to {}", sex.people(), age / 10 * 10, age / 10 * 10 + 9), with_error })
}
