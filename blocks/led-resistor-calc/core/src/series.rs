//! Preferred resistor values of IEC 60063.

/// As two-digit numbers. Wikipedia, "E series of preferred numbers".
const E12: [u16; 12] = [10, 12, 15, 18, 22, 27, 33, 39, 47, 56, 68, 82];
const E24: [u16; 24] = [10, 11, 12, 13, 15, 16, 18, 20, 22, 24, 27, 30, 33, 36, 39, 43, 47, 51, 56, 62, 68, 75, 82, 91];

pub const NAMES: [&str; 4] = ["E12", "E24", "E48", "E96"];

/// The name of a series, its usual tolerance and its values from 100 to 976. Blank is E24.
pub fn find(name: &str) -> Result<(&'static str, &'static str, Vec<u16>), String> {
    // The official E48 and E96 values are the calculated ones.
    let calculated = |n: u16| (0..n).map(|i| (100.0 * 10f64.powf(f64::from(i) / f64::from(n))).round() as u16).collect();
    match name.trim().to_uppercase().as_str() {
        "E12" => Ok(("E12", "±10%", E12.iter().map(|v| v * 10).collect())),
        "" | "E24" => Ok(("E24", "±5%", E24.iter().map(|v| v * 10).collect())),
        "E48" => Ok(("E48", "±2%", calculated(48))),
        "E96" => Ok(("E96", "±1%", calculated(96))),
        _ => Err("e_series must be E12, E24, E48 or E96.".into()),
    }
}

/// The nearest value in ohms (the higher one if two are equally near), and the lowest
/// one that is not below `ohms`. `ohms` is from 0.1 to 10 million.
pub fn around(values: &[u16], ohms: f64) -> (f64, f64) {
    let mut below = 0.0;
    for decade in -1..=7 {
        for v in values {
            // Divided by a whole number, so that 0.15 and 8.2 have no rounding noise.
            let step = if decade < 0 { f64::from(*v) / 1000.0 } else { f64::from(*v) * 10f64.powi(decade) / 100.0 };
            if step >= ohms * (1.0 - 1e-9) {
                return (if ohms - below < (step - ohms) * (1.0 - 1e-9) { below } else { step }, step);
            }
            below = step;
        }
    }
    (below, below)
}
