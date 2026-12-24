//! Preferred resistor values of IEC 60063.

/// As two-digit numbers. Wikipedia, "E series of preferred numbers".
const E24: [u16; 24] = [10, 11, 12, 13, 15, 16, 18, 20, 22, 24, 27, 30, 33, 36, 39, 43, 47, 51, 56, 62, 68, 75, 82, 91];

/// The name of a series, its usual tolerance and its values from 100 to 976.
pub fn all() -> [(&'static str, &'static str, Vec<u16>); 2] {
    [
        ("E24", "±5%", E24.iter().map(|v| v * 10).collect()),
        // The official E96 values are the calculated ones.
        ("E96", "±1%", (0..96).map(|i| (100.0 * 10f64.powf(f64::from(i) / 96.0)).round() as u16).collect()),
    ]
}

/// The values at or directly below, and directly above. `ohms` is from 1 to 10 million.
pub fn around(values: &[u16], ohms: f64) -> [f64; 2] {
    let mut below = 1.0;
    for decade in 0..=8 {
        for v in values {
            // Exact for whole ohms, and the closest number for the others.
            let step = f64::from(*v) * 10f64.powi(decade) / 100.0;
            if step > ohms * (1.0 + 1e-12) {
                return [below, step];
            }
            below = step;
        }
    }
    [below, below]
}
