//! E12 and E24 standard resistor values (IEC 60063).

pub const NAMES: [&str; 2] = ["E12", "E24"];
const E24: [u32; 24] = [10, 11, 12, 13, 15, 16, 18, 20, 22, 24, 27, 30, 33, 36, 39, 43, 47, 51, 56, 62, 68, 75, 82, 91];

/// The name as it is written, and every how many values of E24 the series has one.
pub fn find(name: &str) -> Result<(&'static str, usize), String> {
    match name.trim().to_ascii_uppercase().as_str() {
        "E12" => Ok(("E12", 2)),
        "" | "E24" => Ok(("E24", 1)),
        _ => Err(format!("Standard values: \"{}\" is not available. Choose E12 or E24.", gizza_ai_number_text::shorten(name, 40))),
    }
}

/// The standard value nearest in ohms; the higher one of two that are equally near.
/// `ohms` is from 1 Ω to 100 MΩ.
pub fn nearest(step: usize, ohms: f64) -> f64 {
    let mut best = 1.0;
    for power in 0..9 {
        for value in E24.iter().step_by(step) {
            // Whole numbers up to 9.1e9 are exact, and one division by 10 is rounded correctly.
            let value = f64::from(value * 10u32.pow(power.min(7))) * if power > 7 { 10.0 } else { 1.0 } / 10.0;
            // The small allowance makes 1050 ± rounding noise a tie.
            if (value - ohms).abs() <= (best - ohms).abs() * (1.0 + 1e-9) {
                best = value;
            }
        }
    }
    best
}
